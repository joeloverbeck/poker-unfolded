//! What the mouse and the keyboard send, handed on so that each press meets what it was made on.
//!
//! A slow frame can hold several presses. Bevy then looks only once, at the end, where the pointer
//! is and which modifiers are held, and the window takes in what was typed only after it has done
//! what was clicked and drawn the table. So each frame is given a share of what came, in the order
//! it came: one click at most, or one run of keys. The rest waits for the next frame, and a click
//! after keys for one more, which draws what came of them.
//!
//! Enter and Space are the exception, for the click can take the keyboard from a field and bring up
//! another balloon. While a field has the keyboard, Enter goes with the click before it, and sends
//! the reply that was typed. While none has, Space does, and reads the balloon that was on show.
//!
//! What waits still counts for the balloon that was on show when it came.

use std::collections::VecDeque;

use bevy::ecs::message::{MessageCursor, MessageUpdateSystems};
use bevy::ecs::system::SystemParam;
use bevy::input::keyboard::{Key, KeyboardFocusLost, KeyboardInput};
use bevy::input::mouse::{MouseButtonInput, MouseWheel};
use bevy::input::touch::TouchInput;
use bevy::input_focus::InputFocus;
use bevy::picking::PickingSystems;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::window::{Ime, PrimaryWindow, RequestRedraw, WindowEvent};
use bevy::winit::RawWinitWindowEvent;
use bevy::winit::converters::convert_keyboard_input;
use winit::event::WindowEvent as WinitEvent;

use crate::play::Shown;
use crate::talk::Talk;

/// A key that went down or up, with what Bevy's own message of it leaves out.
#[derive(Message, Clone)]
pub struct Keyed {
    pub input: KeyboardInput,
    /// Shift, Control, Alt or Super was held.
    pub modified: bool,
    /// Winit made this up for a key that was held while the window got or lost the keyboard. Bevy
    /// tells nobody of it.
    pub made_up: bool,
}

enum Arrival {
    Keyed(Keyed),
    Other(WindowEvent),
}

impl Arrival {
    fn is_press(&self) -> bool {
        match self {
            Arrival::Keyed(key) => !key.made_up && key.input.state.is_pressed(),
            Arrival::Other(WindowEvent::MouseButtonInput(button)) => button.state.is_pressed(),
            Arrival::Other(_) => false,
        }
    }
}

/// What has come and waits for its frame, in the order it came.
#[derive(Resource, Default)]
pub struct Arrivals {
    /// Each with the balloon that was on show when it came.
    waiting: VecDeque<(Arrival, Shown)>,
    /// The balloon on show for what comes now.
    on_show: Shown,
    /// Something was typed in the last frame, and what came of it is not drawn yet.
    typed: bool,
    modified: bool,
}

impl Arrivals {
    /// Whether some of what has come is left for the next frame.
    #[cfg(any(test, feature = "undrawn"))]
    pub fn wait(&self) -> bool {
        !self.waiting.is_empty()
    }
}

pub fn add(app: &mut App) {
    app.init_resource::<Arrivals>();
    app.add_message::<Keyed>();
    let hand_on = hand_on.after(MessageUpdateSystems);
    app.add_systems(First, hand_on.before(PickingSystems::Input));
}

/// Takes the messages of input that came since the last frame, and hands on this frame's share.
pub fn hand_on(
    (mut arrivals, mut talk): (ResMut<Arrivals>, ResMut<Talk>),
    (mut input, mut keyed): (Input, MessageWriter<Keyed>),
    mut taken: Local<MessageCursor<WindowEvent>>,
    mut winits: MessageReader<RawWinitWindowEvent>,
    (focus, fields): (Res<InputFocus>, Query<(), With<EditableText>>),
    window: Single<Entity, With<PrimaryWindow>>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let came = taken.read(&input.all).cloned().collect();
    arrivals.on_show = talk.drawn();
    arrivals.take_in(came, winits.read(), *window);
    input.clear();
    let typing = focus.get().is_some_and(|it| fields.contains(it));
    let (share, on_show) = arrivals.share(typing);
    // It changes nothing on show, so the table is not drawn again for it.
    talk.bypass_change_detection().presses_are_for(on_show);
    for arrival in share {
        let event = match arrival {
            Arrival::Other(event) => event,
            Arrival::Keyed(key) => {
                let mut input = key.input.clone();
                // Bevy's field takes a letter while Shift is held, but no Space. Shift can still be
                // down from the capital before it, so a field gets Space as a letter.
                if typing && input.logical_key == Key::Space {
                    input.logical_key = Key::Character(" ".into());
                }
                let event = (!key.made_up).then_some(WindowEvent::KeyboardInput(input));
                keyed.write(key);
                let Some(event) = event else { continue };
                event
            }
        };
        input.write(event);
    }
    taken.clear(&input.all);
    if !arrivals.waiting.is_empty() {
        redraw.write(RequestRedraw);
    }
}

/// Input as Bevy tells it: all of it in order, and the kinds that press, type or scroll once more
/// by themselves, with the loss of the keyboard. The other kinds, such as the moves of the pointer,
/// are left as Bevy wrote them, so by themselves they come at once and not with the frame's share.
#[derive(SystemParam)]
pub struct Input<'w> {
    all: ResMut<'w, Messages<WindowEvent>>,
    keys: ResMut<'w, Messages<KeyboardInput>>,
    keyboard_lost: ResMut<'w, Messages<KeyboardFocusLost>>,
    composed: ResMut<'w, Messages<Ime>>,
    buttons: ResMut<'w, Messages<MouseButtonInput>>,
    wheel: ResMut<'w, Messages<MouseWheel>>,
    touches: ResMut<'w, Messages<TouchInput>>,
}

impl Input<'_> {
    fn clear(&mut self) {
        self.all.clear();
        self.keys.clear();
        self.keyboard_lost.clear();
        self.composed.clear();
        self.buttons.clear();
        self.wheel.clear();
        self.touches.clear();
    }

    fn write(&mut self, event: WindowEvent) {
        match event.clone() {
            WindowEvent::KeyboardInput(it) => drop(self.keys.write(it)),
            WindowEvent::KeyboardFocusLost(it) => drop(self.keyboard_lost.write(it)),
            WindowEvent::Ime(it) => drop(self.composed.write(it)),
            WindowEvent::MouseButtonInput(it) => drop(self.buttons.write(it)),
            WindowEvent::MouseWheel(it) => drop(self.wheel.write(it)),
            WindowEvent::TouchInput(it) => drop(self.touches.write(it)),
            _ => {}
        }
        self.all.write(event);
    }
}

impl Arrivals {
    /// Adds `events`, which Bevy made of winit's own, and what only those tell of the keys.
    fn take_in<'a>(
        &mut self,
        events: Vec<WindowEvent>,
        winits: impl Iterator<Item = &'a RawWinitWindowEvent>,
        window: Entity,
    ) {
        let mut events = VecDeque::from(events);
        for winits in winits {
            match &winits.event {
                WinitEvent::ModifiersChanged(now) => self.modified = !now.state().is_empty(),
                // The presses that winit makes up come after this one. Before it Bevy can have let
                // go of the same keys, at the end of the last frame.
                WinitEvent::Focused(now) => self.add_up_to(
                    &mut events,
                    |it| matches!(it, WindowEvent::WindowFocused(it) if it.focused == *now),
                ),
                WinitEvent::KeyboardInput {
                    event,
                    is_synthetic,
                    ..
                } => {
                    let input = convert_keyboard_input(event, window);
                    if *is_synthetic {
                        self.add_key(input, true);
                    } else {
                        let this = WindowEvent::KeyboardInput(input);
                        self.add_up_to(&mut events, |it| *it == this);
                    }
                }
                _ => {}
            }
        }
        for event in events {
            self.add(event);
        }
    }

    /// Adds the events up to the one that Bevy made of winit's own, if it made any.
    fn add_up_to(&mut self, events: &mut VecDeque<WindowEvent>, is: impl Fn(&WindowEvent) -> bool) {
        let count = events.iter().position(is).map_or(0, |it| it + 1);
        for event in events.drain(..count) {
            self.add(event);
        }
    }

    fn add(&mut self, event: WindowEvent) {
        match event {
            WindowEvent::KeyboardInput(input) => self.add_key(input, false),
            event => self
                .waiting
                .push_back((Arrival::Other(event), self.on_show)),
        }
    }

    fn add_key(&mut self, input: KeyboardInput, made_up: bool) {
        let key = Keyed {
            input,
            modified: self.modified,
            made_up,
        };
        self.waiting.push_back((Arrival::Keyed(key), self.on_show));
    }

    /// This frame's share, and the balloon that was on show when its presses came. A field has the
    /// keyboard as the frame begins if `typing`.
    fn share(&mut self, typing: bool) -> (Vec<Arrival>, Shown) {
        let mut given = Given {
            typing,
            undrawn: self.typed,
            ..default()
        };
        let rest = self.waiting.iter().position(|next| !given.try_take(next));
        let share = self.waiting.drain(..rest.unwrap_or(self.waiting.len()));
        let share = share.map(|(arrival, _)| arrival).collect();
        self.typed = given.typed;
        (share, given.on_show.unwrap_or(self.on_show))
    }
}

/// What a frame has been given so far.
#[derive(Default)]
struct Given {
    /// A field had the keyboard as the frame began.
    typing: bool,
    /// What was typed in the last frame is not drawn yet.
    undrawn: bool,
    /// The balloon that was on show when the presses came.
    on_show: Option<Shown>,
    /// A button of the mouse went down or up.
    click: bool,
    /// Bevy gives a wheel turn to the last thing under the pointer in the frame.
    wheel: bool,
    /// Something was typed.
    typed: bool,
    /// An input method or a dead key composed some of it. Bevy adds that after the frame's keys.
    composed: bool,
    /// Enter was pressed, which sends what is typed, or Escape, which leaves the field.
    ended: bool,
}

impl Given {
    /// Takes `next` as well, if the frame can then handle all of it as if it came one at a time.
    fn try_take(&mut self, (next, on_show): &(Arrival, Shown)) -> bool {
        let takes = match next {
            Arrival::Other(WindowEvent::CursorMoved(_)) => return !self.click && !self.wheel,
            Arrival::Other(WindowEvent::MouseWheel(_)) => {
                self.wheel = true;
                return true;
            }
            Arrival::Keyed(key) if modifies(&key.input) => return !self.click && !self.typed,
            Arrival::Other(WindowEvent::MouseButtonInput(button)) => {
                let second = self.click && button.state.is_pressed();
                !second && !self.typed && !self.undrawn
            }
            // Bevy does not say whether it adds what is composed before or after a click moves the
            // keyboard.
            Arrival::Other(WindowEvent::Ime(_)) => !self.click && !self.ended,
            Arrival::Keyed(key) if next.is_press() => {
                let with_a_click = match key.input.logical_key {
                    Key::Enter => self.typing,
                    Key::Space => !self.typing,
                    _ => false,
                };
                !self.composed && !self.ended && (!self.click || with_a_click)
            }
            _ => return true,
        };
        if !takes || self.on_show.is_some_and(|it| it != *on_show) {
            return false;
        }
        self.on_show = Some(*on_show);
        match next {
            Arrival::Keyed(Keyed { input, .. }) => {
                self.typed = true;
                self.ended = matches!(input.logical_key, Key::Enter | Key::Escape) && !input.repeat;
            }
            Arrival::Other(WindowEvent::Ime(_)) => {
                self.typed = true;
                self.composed = true;
            }
            Arrival::Other(_) => self.click = true,
        }
        true
    }
}

fn modifies(key: &KeyboardInput) -> bool {
    use KeyCode::*;
    matches!(
        key.key_code,
        ShiftLeft
            | ShiftRight
            | ControlLeft
            | ControlRight
            | AltLeft
            | AltRight
            | SuperLeft
            | SuperRight
    )
}
