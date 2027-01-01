//! How a button answers the pointer: under the pointer, pressed, and closed. What a press does is in `in_one_frame`,
//! and in the file of whatever it belongs to.
//!
//! The quotes are from issue #239, and the times from `art/rounds/08-pot-and-movement`. Time passes only as a test
//! says, so a button stands still at each of these times.

use bevy::input::ButtonState::{Pressed, Released};
use bevy::prelude::{Alpha, Vec2};

use super::another_member::eight_at_the_left;
use super::in_the_hall::{a_folder, nobody_at_first};
use super::moving::seconds;
use super::to_the_winner::until_it_goes;
use super::waking::{calla_ends_after_the_hand, calla_ends_deciding, only_by_a_fresh_session};
use super::*;
use crate::{Wall, WallMember};

/// How long a button takes to lift or to spring back, and to go down.
const LIFTS: f32 = 0.34;
const GOES_DOWN: f32 = 0.07;

/// The portraits on the wall and the owner's mirror, which open a page. They are pictures and no buttons.
const PICTURES: [&str; 4] = ["left ", "across ", "right ", "your page"];

/// The owner's first decision.
fn to_decide() -> Played {
    let mut hand = known(slowly);
    hand.watch();
    hand
}

impl Played {
    /// The button of the mouse goes down where the pointer is, or up.
    pub fn mouse(&mut self, state: ButtonState) {
        self.button(state);
        self.next();
    }

    /// Takes the pointer off every button, and lets them come to rest.
    pub fn lets_go_of_the_buttons(&mut self) {
        self.move_to(Vec2::ONE);
        self.next();
        // One that has just been pressed goes down first.
        self.later(seconds(GOES_DOWN));
        self.later(seconds(LIFTS));
    }

    /// Each of these buttons is on show and answers the pointer, and nothing else here can be pressed but pictures.
    pub fn each_answers(&mut self, when: &str, buttons: &[&str]) {
        for picture in self.pressed_without_a_button() {
            let is_one = PICTURES.iter().any(|it| picture.starts_with(it));
            assert!(is_one, "{when}: {picture}");
        }
        for name in buttons {
            let places = self.buttons_of(name).len();
            assert!(places > 0, "{when}: no {name}");
            for place in 0..places {
                self.answers(&format!("{when}, {name} {place}"), name, place);
            }
        }
    }

    /// It is pressed, but let go elsewhere, so it does nothing.
    fn answers(&mut self, when: &str, name: &str, place: usize) {
        self.lets_go_of_the_buttons();
        self.later(crate::JUST_NOW);
        let rest = self.buttons_of(name)[place];
        assert_eq!((rest.up, rest.aside), (0.0, 0.0), "{when}");
        self.move_to(rest.area.center());
        self.next();
        self.later(seconds(LIFTS));
        let under = self.buttons_of(name)[place];
        self.mouse(Pressed);
        self.later(seconds(GOES_DOWN));
        let pressed = self.buttons_of(name)[place];
        match rest.is_closed {
            true => assert!(under == rest && pressed.aside < -5.0, "{when}: {pressed:?}"),
            false => assert_eq!((under.up, pressed.up), (8.0, -5.0), "{when}"),
        }
        assert_eq!(pressed.area, rest.area, "{when}");
        self.move_to(Vec2::ONE);
        self.mouse(Released);
    }

    /// The pointer moves onto a control and stays there for so long.
    fn rest_on(&mut self, control: &str, time: f32) {
        self.point(control);
        self.next();
        self.later(seconds(time));
    }
}

/// "A button under the pointer lifts by 8 with a larger shadow, goes down by 5 when it is pressed and springs back."
/// And: "The area that can be pressed stays where it is."
#[test]
fn a_button_lifts_under_the_pointer_and_goes_down_when_it_is_pressed() {
    let mut hand = to_decide();
    let rest = hand.button_of("more");
    assert_eq!((rest.up, rest.aside), (0.0, 0.0));

    hand.rest_on("more", 0.1);
    let on_its_way = hand.button_of("more");
    assert!(on_its_way.up > 2.0 && on_its_way.shadow > rest.shadow);
    hand.later(seconds(LIFTS - 0.1));
    let lifted = hand.button_of("more");
    assert_eq!((lifted.up, lifted.area), (8.0, rest.area));
    assert!(lifted.shadow > rest.shadow + 8.0, "{rest:?} {lifted:?}");

    hand.mouse(Pressed);
    assert_eq!(hand.button_of("more").up, 8.0, "it goes down from there");
    hand.later(seconds(GOES_DOWN));
    let down = hand.button_of("more");
    assert_eq!(down.up, -5.0);
    assert!(down.shadow < lifted.shadow);
    hand.mouse(Released);
    hand.later(seconds(0.5 * LIFTS));
    let springs = hand.button_of("more").up;
    assert!((8.5..12.0).contains(&springs), "it springs: {springs}");
    hand.later(seconds(0.5 * LIFTS));
    assert_eq!(hand.button_of("more"), lifted);

    hand.point("amount");
    hand.next();
    hand.later(seconds(LIFTS));
    assert_eq!(hand.button_of("more"), rest);
}

/// "A closed button doesn't lift. It shakes sideways when it is pressed, and the reason shows as today."
#[test]
fn a_closed_button_shakes_and_says_why_it_is_closed() {
    let mut hand = known(slowly);
    while !hand.on_show("fold, not now") {
        hand.until_due();
    }
    let rest = hand.button_of("fold, not now");
    hand.rest_on("fold, not now", LIFTS);
    assert_eq!(hand.button_of("fold, not now"), rest, "it doesn't lift");

    hand.mouse(Pressed);
    let mut sides = Vec::new();
    for _ in 0..13 {
        hand.later(seconds(0.02));
        let shaken = hand.button_of("fold, not now");
        assert_eq!((shaken.up, shaken.shadow), (0.0, rest.shadow));
        sides.push(shaken.aside);
    }
    let (left, right) = (
        sides.iter().copied().reduce(f32::min),
        sides.iter().copied().reduce(f32::max),
    );
    assert!(left < Some(-5.0) && right > Some(4.0), "{sides:?}");
    assert_eq!(sides.last(), Some(&0.0), "after 0.26 seconds: {sides:?}");
    let says_why = |hand: &mut Played| hand.words().iter().any(|it| it.starts_with("Not placed"));
    assert!(!says_why(&mut hand));
    hand.stop_within(Duration::ZERO);
    hand.mouse(Released);
    assert!(says_why(&mut hand));
    assert_eq!(hand.button_of("fold, not now"), rest, "once for a press");
}

/// "A pointer at a button's lower edge doesn't make it lift and fall again and again."
#[test]
fn a_button_stays_up_over_a_pointer_at_its_lower_edge() {
    let mut hand = to_decide();
    let area = hand.area_of("call");
    hand.move_to(Vec2::new(area.center().x, area.max.y - 12.0));
    hand.next();
    hand.later(seconds(LIFTS));
    for _ in 0..10 {
        assert_eq!(hand.button_of("call").up, 8.0);
        hand.move_a_little();
        hand.later(seconds(0.05));
    }
    assert!(!hand.draws_on(), "it stands still");
    hand.button(Pressed);
    hand.button(Released);
    hand.next();
    assert!(hand.on_show("placed"), "it can be pressed there");
}

/// Both halves of a quick click can come in one frame.
#[test]
fn a_quick_click_is_seen_to_press_the_button() {
    let mut hand = to_decide();
    hand.rest_on("more", LIFTS);
    hand.click("more");
    hand.next();
    assert_eq!(hand.table().amount, "5", "it does its work at once");
    hand.later(seconds(GOES_DOWN));
    assert_eq!(hand.button_of("more").up, -5.0);
    hand.later(seconds(LIFTS));
    assert_eq!(hand.button_of("more").up, 8.0);
}

/// "Drawn afresh while it is held down", it stays down, and letting go there counts. Off it, it doesn't.
#[test]
fn a_button_that_is_drawn_afresh_while_it_is_held_stays_down() {
    for lets_go_on_it in [true, false] {
        let mut hand = to_decide();
        hand.rest_on("call", LIFTS);
        hand.mouse(Pressed);
        hand.later(seconds(GOES_DOWN));
        // The quotes on the actions come with the first word.
        hand.writes("reply", "Good luck.");
        assert!(hand.says("\u{201c}"));
        assert_eq!(hand.button_of("call").up, -5.0);
        if !lets_go_on_it {
            hand.rest_on("amount", LIFTS);
            assert_eq!(hand.button_of("call").up, 0.0);
            hand.rest_on("call", GOES_DOWN);
            assert_eq!(
                hand.button_of("call").up,
                -5.0,
                "it can still be let go here"
            );
            hand.point("amount");
        }
        hand.mouse(Released);
        assert_eq!(hand.on_show("placed"), lets_go_on_it);
    }
}

/// What is pressed can be closed by that, and still springs back. It neither lifts any more nor shakes.
#[test]
fn a_button_that_closes_when_it_is_pressed_springs_back() {
    let mut hand = to_decide();
    hand.rest_on("call", LIFTS);
    hand.mouse(Pressed);
    hand.later(seconds(GOES_DOWN));
    // The chips of the call fly meanwhile.
    hand.stop_within(Duration::ZERO);
    hand.mouse(Released);
    assert_eq!(hand.button_of("placed").up, -5.0);
    hand.on_to(seconds(0.5 * LIFTS));
    let springs = hand.button_of("placed");
    assert!(springs.up > 0.5 && springs.aside == 0.0, "{springs:?}");
    hand.on_to(seconds(LIFTS));
    assert_eq!(hand.button_of("placed").up, 0.0);
}

/// "A button that comes under a resting pointer" lifts there, and can be pressed as before. One that "goes away
/// under it" is at rest when it comes again.
#[test]
fn a_button_lifts_when_it_comes_under_a_resting_pointer() {
    let mut hand = to_decide();
    hand.rest_on("pause", LIFTS);
    hand.click("pause");
    hand.next();
    let resume = hand.area_of("resume").center();
    hand.click("resume");
    hand.next();
    hand.later(crate::JUST_NOW);
    hand.does(Press::Pause);
    hand.later(seconds(LIFTS));
    assert_eq!(hand.button_of("resume").up, 8.0);
    assert!(!hand.draws_on());
    hand.click_at(resume);
    hand.next();
    assert!(!hand.on_show("resume"), "a press counts there");
    hand.does(Press::Pause);
    assert_eq!(hand.button_of("resume").up, 0.0);
}

/// A button goes back to its place when the pointer leaves the window over it, or another window covers it.
#[test]
fn no_button_stays_up_once_the_pointer_has_left_the_window() {
    let mut hand = to_decide();
    hand.rest_on("pause", LIFTS);
    assert_eq!(hand.button_of("pause").up, 8.0);
    hand.leaves_the_window();
    hand.later(seconds(LIFTS));
    assert_eq!(hand.button_of("pause").up, 0.0);
    hand.move_a_little();
    hand.next();
    hand.later(seconds(LIFTS));
    assert_eq!(hand.button_of("pause").up, 8.0);
}

/// The window sleeps only once each button has come to rest, however fast it is pressed.
#[test]
fn a_button_pressed_twice_in_a_moment_does_not_stay_down() {
    let mut hand = to_decide();
    hand.presses(Press::Earlier);
    hand.rest_on("earlier", LIFTS);
    for _ in 0..2 {
        hand.click("earlier");
        hand.later(seconds(0.04));
    }
    let mut time = 0.0;
    while hand.draws_on() {
        assert!(time < 1.0, "it never rests");
        hand.later(seconds(0.01));
        time += 0.01;
    }
    assert_eq!(hand.button_of("earlier").up, 8.0);
}

/// "Continue" can be pressed before it is seen. What is seen of it then lifts, with a shadow as faint as itself.
#[test]
fn a_button_that_comes_softly_lifts_with_a_faint_shadow() {
    let mut hand = to_decide();
    until_it_goes(&mut hand, 1, calls);
    hand.point("continue");
    let mut shadows = Vec::new();
    let mut time = 0.0;
    while hand.moves() {
        time += 0.05;
        hand.on_to(seconds(time));
        let button = hand.button_of("continue");
        if time > LIFTS + 0.1 {
            assert_eq!(button.up, 8.0, "after {time} s");
            shadows.push(button.dark);
        }
    }
    assert_eq!(shadows[0], 0.0, "nothing is seen of it yet");
    assert!(shadows.is_sorted(), "{shadows:?}");
    let whole = shadows[shadows.len() - 1];
    let in_part = |it: &&f32| (0.1 * whole..0.9 * whole).contains(*it);
    assert!(shadows.iter().filter(in_part).count() > 1, "{shadows:?}");
}

/// "This holds for every button in the hall".
#[test]
fn every_button_in_the_hall_answers_the_pointer() {
    let place = a_folder();
    let (mut tonight, _) = eight_at_the_left(place.path(), nobody_at_first);
    tonight.draws = Box::new(|| {
        let new = |member| WallMember {
            member,
            evenings: 0,
        };
        let rows = [(0..8).map(new).collect(), vec![new(0)], vec![new(0)]];
        let again = Box::new(|_| Some([4, 0, 0]));
        ([0, 0, 0], Some(Wall { rows, again }))
    });
    let mut hall = Played::in_the_hall(tonight);
    hall.each_answers("without a name", &["not tonight", "sit down", "draw again"]);
    hall.writes("your name", "Robin");
    hall.each_answers("with a name", &["sit down"]);
    hall.chooses("left 2");
    hall.each_answers("who isn't asked", &["ask tonight"]);
    hall.chooses("right 1");
    hall.each_answers("who can't come", &["call again"]);
}

/// "At the table, in Help [...] and on the boards that ask something."
#[test]
fn every_button_at_the_table_answers_the_pointer() {
    let mut hand = to_decide();
    let at_the_table = [
        "help",
        "pause",
        "leave",
        "look back",
        "open so far",
        "say, closed",
    ];
    hand.each_answers("the table", &at_the_table);
    hand.each_answers("a decision", &["fold", "call", "raise"]);
    hand.each_answers("the amount", &["least", "less", "more", "most"]);
    hand.writes("reply", "Not this time.");
    hand.each_answers("with words", &["say"]);
    hand.writes("reply", "");
    hand.presses(Press::OpenSoFar);
    hand.each_answers("So far", &["close so far"]);
    hand.presses(Press::CloseSoFar);
    hand.presses(Press::Earlier);
    hand.presses(Press::Earlier);
    hand.each_answers(
        "looking back",
        &["earlier", "later", "to now", "back to now"],
    );
    hand.presses(Press::BackToNow);
    hand.presses(Press::OpenHelp);
    hand.each_answers("Help", &["close help"]);
    hand.presses(Press::CloseHelp);
    hand.presses(Press::Pause);
    hand.each_answers("the paused board", &["resume"]);
    hand.presses(Press::Resume);
    hand.asks_to_close();
    hand.later(crate::JUST_NOW);
    hand.each_answers("the question", &["end it", "stay"]);
    hand.presses(Press::Stay);
    hand.act(Action::Call);
    hand.each_answers("once it is placed", &["placed", "fold, not now"]);
    hand.play_to_the_end(calls);
    hand.each_answers("after the hand", &["continue"]);
}

/// "On the sheet between hands".
#[test]
fn every_button_between_hands_answers_the_pointer() {
    let members = Answers::of(slowly, |_| None);
    let members = members.who_doze(calla_ends_after_the_hand, only_by_a_fresh_session);
    let mut hand = first_dealt(staged_hand::cards(), members);
    hand.plays_up_to_the_sheet(calls);
    while !hand.says("DOZED OFF") {
        hand.until_due();
    }
    let sheet = [
        "see the table",
        "leave",
        "top up",
        "wake",
        "go on without",
        "deal",
    ];
    hand.each_answers("the sheet", &sheet);
    hand.presses(Press::Deal { after: 1 });
    hand.each_answers("while the deal waits", &["take back"]);
    hand.presses(Press::ToTheTable { after: 1 });
    hand.each_answers("the table from the sheet", &["back"]);
    hand.asks_to_close();
    hand.later(crate::JUST_NOW);
    hand.presses(Press::EndIt);
    hand.each_answers("the end of the evening", &["close"]);

    let deal = cards(["5♣ 4♦", "A♥ 3♥", "J♣ 9♣", "T♣ 8♦"], "K♠ K♦ 6♠ 6♥ 2♣");
    let mut hand = dealt(deal, all_in);
    hand.plays_up_to_the_sheet(most);
    hand.each_answers("without chips", &["buy in", "deal, closed"]);
}

/// The same while a hand waits for somebody who sleeps.
#[test]
fn every_button_of_a_hand_that_is_held_up_answers_the_pointer() {
    let members = Answers::of(slowly, |_| None).who_doze(calla_ends_deciding, |_, _| None);
    let mut hand = first_dealt(staged_hand::cards(), members);
    hand.until_it_says("Calla has dozed off.");
    hand.each_answers("the table", &["wake", "end the evening", "leave", "pause"]);
}

// ---- The amount ----

/// "The amount rolls to its new number in 0.15 to 0.42 seconds", the longer the further it goes.
#[test]
fn the_amount_rolls_to_its_new_number() {
    for (button, still_rolls, has_come, number) in
        [("more", 0.15, 0.17, 5), ("most", 0.41, 0.42, 200)]
    {
        let mut hand = to_decide();
        assert_eq!(
            (hand.typed_in("amount").as_str(), hand.rolls()),
            ("4", None)
        );
        hand.click(button);
        hand.next();
        let mut before = 4;
        for hundredth in 0..43 {
            let time = 0.01 * hundredth as f32;
            let rolls = hand.rolls();
            assert!(
                rolls.is_some() || time > still_rolls,
                "{button} after {time}"
            );
            assert!(rolls.is_none() || time < has_come, "{button} after {time}");
            if let Some((seen, ink)) = rolls {
                assert!(
                    (before..=number).contains(&seen),
                    "{button}: {before}, {seen}"
                );
                before = seen;
                assert!(ink > 0.5 && hand.ink_in("amount").alpha() == 0.0);
            }
            hand.later(seconds(0.01));
        }
        assert_eq!(hand.typed_in("amount"), number.to_string());
        assert_eq!(hand.ink_in("amount").alpha(), 1.0);
        assert!(!hand.draws_on());
    }
}

/// "\"Raise\" says the new amount from the first moment, and ten quick presses on \"+\" end at the right one."
#[test]
fn ten_quick_presses_end_at_the_right_amount() {
    let mut hand = to_decide();
    for press in 1..=10 {
        hand.click("more");
        hand.next();
        let amount = 4 + press;
        assert!(hand.rolls().is_some());
        assert_eq!(hand.table().amount, amount.to_string());
        assert!(
            hand.says(&format!("to {amount} \u{b7}")),
            "{:?}",
            hand.words()
        );
        hand.later(seconds(0.06));
    }
    hand.later(seconds(0.42));
    assert_eq!(
        (hand.typed_in("amount").as_str(), hand.rolls()),
        ("14", None)
    );
    hand.click("raise");
    hand.next();
    assert!(hand.says("14") && hand.on_show("placed"));
}

/// "What is typed doesn't roll", and typing ends a roll at the number that it goes on from.
#[test]
fn what_is_typed_does_not_roll() {
    let mut hand = to_decide();
    hand.writes("amount", "35");
    assert_eq!(
        (hand.typed_in("amount").as_str(), hand.rolls()),
        ("35", None)
    );
    assert_eq!(hand.table().amount, "35");
    hand.click("most");
    hand.next();
    assert!(hand.rolls().is_some());
    hand.writes("amount", "7");
    assert_eq!(
        (hand.typed_in("amount").as_str(), hand.rolls()),
        ("7", None)
    );
    assert_eq!(hand.ink_in("amount").alpha(), 1.0);
}
