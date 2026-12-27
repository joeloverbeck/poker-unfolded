//! What the mouse and the keyboard send, handed on so that each press meets what it was made on.
//!
//! A slow frame can hold several presses. Bevy then looks only once, at the end, where the pointer
//! is and which modifiers are held, and the window takes in what was typed only after it has done
//! what was clicked and drawn the table. So each frame is given a share of what came, in the order
//! it came: one click at most, or one run of keys. The rest waits for the next frame, and a click
//! after keys for one more, which draws what came of them.
//!
//! Enter and Space are the exception, for the click can take the keyboard from a field and bring up
//! another sentence. While a field has the keyboard, Enter goes with the click before it, and sends
//! the reply that was typed. While none has, Space does, and reads the sentence that was on show.
//!
//! What waits still counts for the sentence that was on show when it came.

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
    /// Each with the sentence that was on show when it came.
    waiting: VecDeque<(Arrival, Shown)>,
    /// The sentence on show for what comes now.
    on_show: Shown,
    /// Something was typed in the last frame, and what came of it is not drawn yet.
    typed: bool,
    modified: bool,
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

    /// This frame's share, and the sentence that was on show when its presses came. A field has the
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

    /// Drops the presses that wait. Whatever is let go, and where the pointer went, is still told.
    pub fn forget_presses(&mut self) {
        self.waiting.retain(|(it, _)| !it.is_press());
    }
}

/// What a frame has been given so far.
#[derive(Default)]
struct Given {
    /// A field had the keyboard as the frame began.
    typing: bool,
    /// What was typed in the last frame is not drawn yet.
    undrawn: bool,
    /// The sentence that was on show when the presses came.
    on_show: Option<Shown>,
    /// A button of the mouse went down or up.
    click: bool,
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
            Arrival::Other(WindowEvent::CursorMoved(_)) => return !self.click,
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

#[cfg(test)]
mod tests {
    use bevy::input::ButtonState::{Pressed, Released};
    use bevy::input::keyboard::Key;
    use bevy::prelude::*;
    use poker_unfolded::{Action, Event};
    use staged_hand::{Next, YOU};

    use crate::play::Press;
    use crate::played::{BRAM, CALLA, DORN, Played};

    /// The owner's decision on the flop.
    fn to_bet() -> Played {
        let mut hand = Played::dealt();
        hand.reach_the_bet();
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

    /// The owner's decision at 88, once everything that was said has been read.
    fn to_call() -> Played {
        let mut hand = dorn_held();
        hand.read_everything();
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
    fn a_double_click_on_next_reads_one_sentence_when_it_is_let_go_later() {
        for frames in [1, 2] {
            let mut hand = dorn_held();
            hand.click("next");
            hand.next();
            hand.click("next");
            hand.button(Pressed);
            for _ in 0..frames {
                hand.frame();
            }
            hand.button(Released);
            hand.next();
            assert_eq!(talk(&hand).0, [BRAM, DORN], "let go {frames} later");
        }
    }

    /// A sentence waits as the first call comes, so it does nothing. The second comes after the last
    /// sentence has been read.
    #[test]
    fn a_call_and_next_in_one_frame_come_in_their_order() {
        let mut hand = dorn_held();
        hand.click("call");
        hand.click("next");
        hand.next();
        assert_eq!(your_actions(&hand)[0], Action::Bet { to: 20 });
        assert_eq!(talk(&hand), (vec![BRAM], Some(DORN), None));

        hand.read();
        hand.read();
        hand.click("next");
        hand.click("call");
        hand.next();
        assert!(!hand.talk().waits());
        assert_eq!(your_actions(&hand)[0], Action::Call);
    }

    #[test]
    fn a_double_click_on_call_calls_once() {
        let mut hand = to_call();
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

    /// The first click puts another button in Call's place, and the second is let go over that.
    #[test]
    fn a_double_click_on_call_calls_once_when_it_is_let_go_later() {
        for frames in [1, 2] {
            let mut hand = to_call();
            hand.click("call");
            hand.button(Pressed);
            for _ in 0..frames {
                hand.frame();
            }
            hand.button(Released);
            hand.next();
            assert_eq!(
                your_actions(&hand),
                [Action::Call, Action::Bet { to: 20 }, Action::Call]
            );
            let said = hand.table().refusal.as_deref();
            assert!(
                said.is_some_and(|it| it.starts_with("Already placed.")),
                "let go {frames} later: {said:?}"
            );
        }
    }

    /// Dorn's line comes on show in Bram's place, and is not lost to the reply.
    #[test]
    fn next_and_enter_in_one_frame_lose_no_line() {
        for enter_first in [false, true] {
            let mut hand = dorn_held();
            hand.fill("reply", "Fine");
            hand.next();
            if enter_first {
                hand.enter();
            }
            hand.click("next");
            if !enter_first {
                hand.enter();
            }
            hand.next();
            assert_eq!(
                talk(&hand),
                (vec![BRAM, "Fine"], Some(DORN), None),
                "Enter first: {enter_first}"
            );
        }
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

    // As a quick hand types it: Shift for the capital is let go only after the space.
    #[test]
    fn a_space_typed_with_shift_still_down_is_kept() {
        let mut hand = to_bet();
        hand.click("reply");
        hand.next();
        hand.key(KeyCode::ShiftLeft, Key::Shift, Pressed);
        hand.next();
        hand.key(KeyCode::KeyI, Key::Character("I".into()), Pressed);
        hand.key(KeyCode::Space, Key::Space, Pressed);
        hand.next();
        hand.key(KeyCode::ShiftLeft, Key::Shift, Released);
        hand.keys("am");
        hand.next();
        assert_eq!(hand.typed_in("reply"), "I am");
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
        hand.read_everything();
        hand.act(Action::Fold);
        hand.go_on();
        assert_eq!(hand.table().next(), Next::HandOver);
        hand.click("play again");
        hand.click("play again");
        hand.click("leave");
        hand.next();
        assert_eq!(hand.table().tries, 1);
        assert_eq!(hand.table().view().moment.position, 0);
        assert!(!hand.table().leaving());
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
    fn a_click_counts_though_a_move_after_the_last_one_still_waits() {
        let mut hand = dorn_held();
        hand.click("next");
        hand.point("call");
        hand.frame();
        hand.click("next");
        hand.next();
        assert_eq!(talk(&hand).0, [BRAM, DORN]);
    }

    // Space comes once Dorn is on show, while the call that was made on Bram's line still waits.
    // The call does nothing, since Dorn has to be read first, and Space reads one sentence.
    #[test]
    fn each_press_counts_for_what_was_on_show_when_it_came() {
        let mut hand = dorn_held();
        hand.click("next");
        hand.click("call");
        hand.frame();
        assert_eq!(talk(&hand).1, Some(DORN));
        hand.keys(" ");
        hand.next();
        assert_eq!(your_actions(&hand)[0], Action::Bet { to: 20 });
        assert_eq!(talk(&hand).0, [BRAM, DORN]);
        assert!(hand.talk().waits());
    }

    /// Issue #118: "A press on a closed button [...] places nothing". It does so too when Space reads
    /// the last sentence in the same frame, or before the button of the mouse is let go.
    #[test]
    fn a_press_on_a_closed_call_places_nothing_once_space_has_read() {
        for let_go_later in [false, true] {
            let mut hand = dorn_held();
            (0..3).for_each(|_| hand.read());
            hand.click("call");
            if let_go_later {
                hand.next();
                hand.button(Pressed);
                hand.next();
            }
            hand.keys(" ");
            hand.next();
            if let_go_later {
                hand.button(Released);
                hand.next();
            }
            assert!(!hand.talk().waits(), "Space reads the last sentence");
            assert_eq!(your_actions(&hand)[0], Action::Bet { to: 20 });
            hand.click("call");
            hand.next();
            assert_eq!(your_actions(&hand)[0], Action::Call);
        }
    }

    #[test]
    fn more_adds_to_an_amount_typed_in_the_frame_before() {
        let mut hand = to_bet();
        hand.fill("amount", "");
        hand.next();
        hand.keys("15");
        hand.frame();
        hand.click("more");
        hand.next();
        assert_eq!(hand.table().amount, "16");
    }

    #[test]
    fn a_composed_letter_keeps_its_place() {
        let mut hand = to_bet();
        hand.click("reply");
        hand.next();
        hand.keys("caf");
        hand.compose("\u{e9}");
        hand.keys(" con");
        hand.next();
        assert_eq!(hand.typed_in("reply"), "caf\u{e9} con");
    }

    #[test]
    fn a_composed_letter_after_a_click_or_enter_arrives_whole() {
        let mut hand = to_bet();
        hand.click("reply");
        hand.compose("\u{e9}");
        hand.enter();
        hand.compose("\u{e0}");
        hand.next();
        assert_eq!(talk(&hand).0, ["\u{e9}"]);
        assert_eq!(hand.typed_in("reply"), "\u{e0}");
    }

    // With Shift down a click selects up to its place, and the letter would replace all of it.
    #[test]
    fn shift_after_a_click_leaves_the_click_alone() {
        let mut hand = to_bet();
        hand.fill("reply", "fine");
        hand.key(KeyCode::Home, Key::Home, Pressed);
        hand.next();
        hand.click("reply");
        hand.keys("M");
        hand.next();
        assert_eq!(hand.typed_in("reply"), "fineM");
    }

    #[test]
    fn enter_after_a_click_on_the_reply_sends_it() {
        let mut hand = to_bet();
        hand.fill("reply", "Fine");
        hand.next();
        hand.click("so far");
        hand.next();
        hand.click("reply");
        hand.enter();
        hand.next();
        assert_eq!(talk(&hand).0, ["Fine"]);
    }

    #[test]
    fn space_after_escape_is_no_letter_of_the_reply() {
        let mut hand = calla_held();
        hand.fill("reply", "Fine");
        hand.next();
        hand.key(KeyCode::Escape, Key::Escape, Pressed);
        hand.keys(" ");
        hand.next();
        assert_eq!(hand.typed_in("reply"), "Fine");
        assert_eq!(talk(&hand), (vec![BRAM], Some(CALLA), None));
    }

    #[test]
    fn enter_after_a_click_on_continue_sends_the_reply() {
        let mut hand = calla_held();
        hand.fill("reply", "Fine");
        hand.click("continue");
        hand.enter();
        hand.next();
        assert_eq!(talk(&hand), (vec![BRAM, "Fine"], Some(CALLA), Some(DORN)));
    }
}
