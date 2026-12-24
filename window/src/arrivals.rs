//! What the mouse and the keyboard send, handed on so that each press meets what it was made on.
//!
//! A slow frame can hold several presses. Bevy then looks only once, at the end, where the pointer
//! is and which modifiers are held, and the window takes in what was typed only after it has done
//! what was clicked and drawn the table. So each frame is given a share of what came, in the order
//! it came: one click at most, or one run of keys. The rest waits for the next frame, and after
//! keys for one more, which draws what came of them.
//!
//! Space and Enter are the exception. One that comes after a click goes with it: Enter sends the
//! reply that was typed before, and Space at the table reads the sentence that was on show. While a
//! field has the keyboard, Space waits as well, for the click takes the keyboard from the field.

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
    waiting: VecDeque<Arrival>,
    /// What was typed in the last frame is not drawn yet, so this one is given nothing.
    only_draws: bool,
    modified: bool,
}

pub fn add(app: &mut App) {
    app.init_resource::<Arrivals>();
    app.add_message::<Keyed>();
    let hand_on = hand_on.after(MessageUpdateSystems);
    app.add_systems(First, hand_on.before(PickingSystems::Input));
}

/// Whether nothing waits, as a frame begins: what comes in it was then made on what is drawn.
pub fn none_wait(arrivals: Res<Arrivals>) -> bool {
    arrivals.waiting.is_empty()
}

/// Takes the messages of input that came since the last frame, and hands on this frame's share.
pub fn hand_on(
    mut arrivals: ResMut<Arrivals>,
    (mut input, mut keyed): (Input, MessageWriter<Keyed>),
    mut taken: Local<MessageCursor<WindowEvent>>,
    mut winits: MessageReader<RawWinitWindowEvent>,
    (focus, fields): (Res<InputFocus>, Query<(), With<EditableText>>),
    window: Single<Entity, With<PrimaryWindow>>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let came = taken.read(&input.all).cloned().collect();
    arrivals.take_in(came, winits.read(), *window);
    input.clear();
    let typing = focus.get().is_some_and(|it| fields.contains(it));
    for arrival in arrivals.share(typing) {
        let event = match arrival {
            Arrival::Other(event) => event,
            Arrival::Keyed(key) => {
                let event = (!key.made_up).then(|| WindowEvent::KeyboardInput(key.input.clone()));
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

/// Input as Bevy tells it: all of it in order, and each kind once more by itself. A kind that nobody
/// reads by itself, such as the moves of the pointer, is left out.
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
                        self.waiting.push_back(Arrival::Keyed(Keyed {
                            input,
                            modified: self.modified,
                            made_up: true,
                        }));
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
        self.waiting.push_back(match event {
            WindowEvent::KeyboardInput(input) => Arrival::Keyed(Keyed {
                input,
                modified: self.modified,
                made_up: false,
            }),
            event => Arrival::Other(event),
        });
    }

    /// This frame's share. A field has the keyboard as the frame begins if `typing`.
    fn share(&mut self, typing: bool) -> Vec<Arrival> {
        if std::mem::take(&mut self.only_draws) {
            return Vec::new();
        }
        let mut given = Given {
            typing,
            ..default()
        };
        let rest = self.waiting.iter().position(|next| !given.takes(next));
        let share = self.waiting.drain(..rest.unwrap_or(self.waiting.len()));
        let share = share.collect();
        self.only_draws = given.typed && !self.waiting.is_empty();
        share
    }

    /// Drops the presses that wait. Whatever is let go, and where the pointer went, is still told.
    pub fn forget_presses(&mut self) {
        self.waiting.retain(|it| !it.is_press());
    }
}

/// What a frame has been given so far.
#[derive(Default)]
struct Given {
    /// A field had the keyboard as the frame began.
    typing: bool,
    /// A button of the mouse went down or up.
    click: bool,
    /// Something was typed.
    typed: bool,
    /// Enter was pressed, which sends what is typed, or Escape, which leaves the field.
    ended: bool,
}

impl Given {
    /// Whether the frame can take `next` as well, and handle all of it as if it came one at a time.
    fn takes(&mut self, next: &Arrival) -> bool {
        let key = match next {
            Arrival::Other(WindowEvent::CursorMoved(_)) => return !self.click,
            Arrival::Other(WindowEvent::MouseButtonInput(button)) => {
                let second = self.click && button.state.is_pressed();
                self.click = true;
                return !second && !self.typed;
            }
            Arrival::Other(WindowEvent::Ime(_)) => None,
            Arrival::Keyed(key) if modifies(&key.input) => return !self.typed,
            Arrival::Keyed(key) if next.is_press() => Some(&key.input),
            _ => return true,
        };
        let is = |these: &[Key]| key.is_some_and(|it| these.contains(&it.logical_key));
        // One of these counts for what was there before the click. A click takes the keyboard from a
        // field, so Space is no letter of its text any more, and waits until the field has lost it.
        let before_the_click = is(&[Key::Enter]) || (is(&[Key::Space]) && !self.typing);
        if self.ended || (self.click && !before_the_click) {
            return false;
        }
        self.typed = true;
        self.ended = is(&[Key::Enter, Key::Escape]) && key.is_some_and(|it| !it.repeat);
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

#[cfg(test)]
mod tests {
    use bevy::input::ButtonState::{Pressed, Released};
    use bevy::input::keyboard::Key;
    use bevy::prelude::*;
    use poker_unfolded::{Action, Event};
    use staged_hand::{Next, YOU};

    use crate::play::Press;
    use crate::played::Played;

    // What each of them says first after the bet of 20.
    const BRAM: &str = "All of it, then.";
    const CALLA: &str = "I\u{2019}ll look.";
    const DORN: &str = "I threw away a six, and now the board shows me its twin.";

    /// The owner's decision on the flop, where 2 is the least bet and stands in the amount field.
    fn to_bet() -> Played {
        let mut hand = Played::dealt();
        hand.go_on();
        hand.act(Action::Call);
        hand.go_on();
        assert_eq!(hand.table().amount, "2");
        hand
    }

    /// Bram on show, and Calla held behind him.
    fn calla_held() -> Played {
        let mut hand = Played::bet_on_the_flop();
        hand.clicks(Press::Continue, 1);
        hand.clicks(Press::Continue, 1);
        hand
    }

    /// Bram on show, Dorn held behind him, and the owner's decision at 88.
    fn dorn_held() -> Played {
        let mut hand = calla_held();
        hand.clicks(Press::Continue, 1);
        assert_eq!(hand.table().next(), Next::YourDecision);
        hand
    }

    /// The owner's own actions so far, the last one first.
    fn your_actions(hand: &Played) -> Vec<Action> {
        let history = hand.table().live_view().history.iter().rev();
        let yours = history.filter_map(|event| match event {
            Event::Acted {
                seat: YOU, action, ..
            } => Some(*action),
            _ => None,
        });
        yours.collect()
    }

    fn talk(hand: &Played) -> (Vec<&str>, Option<&str>, Option<&str>) {
        hand.talk().told()
    }

    #[test]
    fn more_and_then_bet_in_one_frame_bet_what_more_set() {
        let mut hand = to_bet();
        hand.click("more");
        hand.click("bet");
        hand.next();
        assert_eq!(your_actions(&hand)[0], Action::Bet { to: 3 });
    }

    #[test]
    fn next_and_then_continue_in_one_frame_both_count() {
        let mut hand = calla_held();
        hand.click("next");
        hand.click("continue");
        hand.next();
        assert_eq!(talk(&hand), (vec![BRAM], Some(CALLA), Some(DORN)));
    }

    // Both clicks were made on the same sentence, and the next one was not on show yet.
    #[test]
    fn a_double_click_on_next_reads_one_sentence() {
        let mut hand = dorn_held();
        hand.click("next");
        hand.next();
        assert_eq!(talk(&hand).1, Some(DORN));
        // Dorn goes on, and Next stays where it is.
        hand.click("next");
        hand.click("next");
        hand.next();
        assert_eq!(talk(&hand).0, [BRAM, DORN]);
    }

    #[test]
    fn a_call_and_then_next_in_one_frame_both_count() {
        let mut hand = dorn_held();
        hand.click("call");
        hand.click("next");
        hand.next();
        assert_eq!(your_actions(&hand)[0], Action::Call);
        assert_eq!(talk(&hand), (vec![BRAM], Some(DORN), None));
    }

    #[test]
    fn a_double_click_on_call_calls_once() {
        let mut hand = dorn_held();
        hand.click("call");
        hand.click("call");
        hand.next();
        assert_eq!(
            your_actions(&hand),
            [Action::Call, Action::Bet { to: 20 }, Action::Call]
        );
        let said = hand.table().refusal.as_deref();
        assert!(
            said.is_some_and(|it| it.starts_with("Already placed.")),
            "{said:?}"
        );
    }

    #[test]
    fn a_double_click_on_continue_goes_on_twice() {
        let mut hand = Played::bet_on_the_flop();
        let before = hand.table().view().moment.position;
        hand.click("continue");
        hand.click("continue");
        hand.next();
        assert_eq!(hand.table().view().moment.position, before + 2);
    }

    #[test]
    fn a_double_click_on_more_adds_two() {
        let mut hand = to_bet();
        hand.click("more");
        hand.click("more");
        hand.next();
        assert_eq!(hand.table().amount, "4");
    }

    #[test]
    fn a_press_that_slides_off_its_control_does_nothing() {
        let mut hand = to_bet();
        hand.point("more");
        hand.button(Pressed);
        hand.next();
        hand.point("bet");
        hand.button(Released);
        hand.next();
        assert_eq!(hand.table().amount, "2");
        assert_eq!(your_actions(&hand), [Action::Call]);
    }

    #[test]
    fn text_typed_in_one_frame_arrives_whole() {
        let mut hand = to_bet();
        hand.click("reply");
        hand.next();
        hand.keys("Well folded, My friend");
        hand.next();
        assert_eq!(hand.typed_in("reply"), "Well folded, My friend");
        hand.fill("amount", "");
        hand.keys("1234");
        hand.next();
        assert_eq!(hand.typed_in("amount"), "1234");
        assert_eq!(hand.table().amount, "1234");
    }

    // Bevy's field drops a space when Shift is down by the end of its frame.
    #[test]
    fn a_space_stays_when_the_frame_ends_with_shift_down() {
        let mut hand = to_bet();
        hand.click("reply");
        hand.next();
        hand.keys("my ");
        hand.key(KeyCode::ShiftLeft, Key::Shift, Pressed);
        hand.next();
        hand.key(KeyCode::KeyF, Key::Character("F".into()), Pressed);
        hand.next();
        assert_eq!(hand.typed_in("reply"), "my F");
    }

    #[test]
    fn text_typed_with_the_click_on_its_field_arrives_whole() {
        let mut hand = to_bet();
        hand.click("reply");
        hand.keys("Fine");
        hand.next();
        assert_eq!(hand.typed_in("reply"), "Fine");
    }

    #[test]
    fn two_replies_in_one_frame_are_two() {
        let mut hand = to_bet();
        hand.click("reply");
        hand.next();
        hand.keys("fine\ngood\nand");
        hand.next();
        assert_eq!(talk(&hand), (vec!["fine", "good"], None, None));
        assert_eq!(hand.typed_in("reply"), "and");
    }

    #[test]
    fn an_amount_typed_and_then_bet_in_one_frame_is_what_is_bet() {
        let mut hand = to_bet();
        hand.fill("amount", "");
        hand.next();
        hand.keys("15");
        hand.click("bet");
        hand.next();
        assert_eq!(your_actions(&hand)[0], Action::Bet { to: 15 });
    }

    #[test]
    fn more_adds_to_an_amount_typed_in_the_same_frame() {
        let mut hand = to_bet();
        hand.fill("amount", "");
        hand.next();
        hand.keys("15");
        hand.click("more");
        hand.next();
        assert_eq!(hand.table().amount, "16");
    }

    #[test]
    fn a_fresh_try_takes_no_click_from_the_last_one() {
        let mut hand = Played::bet_on_the_flop();
        hand.go_on();
        hand.act(Action::Fold);
        hand.go_on();
        assert_eq!(hand.table().next(), Next::HandOver);
        hand.click("play again");
        hand.click("play again");
        hand.click("leave");
        hand.next();
        assert_eq!(hand.table().tries, 1);
        assert_eq!(hand.table().view().moment.position, 0);
        assert!(!hand.table().leaving);
    }

    #[test]
    fn space_with_a_click_on_continue_reads_what_was_on_show() {
        let mut hand = calla_held();
        hand.click("continue");
        hand.keys(" ");
        hand.next();
        assert_eq!(talk(&hand), (vec![BRAM], Some(CALLA), Some(DORN)));
    }

    #[test]
    fn space_reads_nothing_that_was_not_on_show_when_it_was_pressed() {
        for in_the_next_frame in [false, true] {
            let mut hand = calla_held();
            hand.fill("reply", "Fine");
            hand.next();
            hand.enter();
            hand.click("continue");
            if in_the_next_frame {
                hand.frame();
            }
            hand.keys(" ");
            hand.next();
            assert_eq!(talk(&hand), (vec![BRAM, "Fine"], Some(CALLA), Some(DORN)));
            // The click took the keyboard from the field, so nothing is typed there.
            assert_eq!(
                hand.typed_in("reply"),
                "",
                "next frame: {in_the_next_frame}"
            );
        }
    }

    #[test]
    fn a_reply_and_a_click_on_continue_in_one_frame_both_count() {
        let mut hand = calla_held();
        hand.fill("reply", "Fine");
        hand.enter();
        hand.click("continue");
        hand.next();
        assert_eq!(talk(&hand), (vec![BRAM, "Fine"], Some(CALLA), Some(DORN)));
        let mut hand = calla_held();
        hand.fill("reply", "Fine");
        hand.click("continue");
        hand.enter();
        hand.next();
        assert_eq!(talk(&hand), (vec![BRAM, "Fine"], Some(CALLA), Some(DORN)));
    }
}
