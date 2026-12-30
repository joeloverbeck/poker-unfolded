//! Several presses in one slow frame. `arrivals` hands them on so that each meets what it was made
//! on, as if they had come one at a time.

use bevy::input::ButtonState::{Pressed, Released};
use bevy::input::keyboard::Key;
use bevy::prelude::KeyCode;
use poker_words::YOU;
use running_evening::Said;

use super::talking::{STORY, dorn_tells, who_say};
use super::*;

/// The owner's decision on the flop, where 2 is the least bet and stands in the amount field.
fn to_bet() -> Played {
    let mut hand = known(slowly);
    hand.watch();
    hand.act(Action::Call);
    hand.watch();
    assert_eq!(hand.table().amount, "2");
    hand
}

/// The owner's first decision, and nobody has said anything.
fn to_call() -> Played {
    let mut hand = known(slowly);
    hand.watch();
    hand
}

/// The same decision, with the first of the three balloons of Dorn's story on show.
fn dorn_waits() -> Played {
    let mut hand = who_say(dorn_tells);
    hand.watch();
    hand.has_come_to(0);
    hand
}

impl Played {
    /// The owner's own actions so far, the last one first.
    fn your_actions(&self) -> Vec<Action> {
        let history = self.table().live_view().history.iter().rev();
        let yours = history.filter_map(|event| match event {
            Event::Acted {
                seat: YOU, action, ..
            } => Some(*action),
            _ => None,
        });
        yours.collect()
    }

    /// What has been said and read, or was said by the owner, oldest first.
    fn has_been_said(&self) -> Vec<String> {
        let evening = self.table().evening().expect("an evening");
        let waits = evening.unread().map(|it| it.number);
        let read = |it: &&Said| Some(it.number) != waits;
        let said = evening.said().iter().filter(read);
        said.map(|it| it.words.clone()).collect()
    }

    fn says_that_it_is_placed(&self) -> bool {
        let refusal = self.table().refusal.as_deref();
        refusal.is_some_and(|it| it.starts_with("Already placed."))
    }
}

// ---- Clicks ----

#[test]
fn more_and_then_bet_in_one_frame_bet_what_more_set() {
    let mut hand = to_bet();
    hand.click("more");
    hand.click("bet");
    hand.next();
    assert_eq!(hand.your_actions()[0], Action::Bet { to: 3 });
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
    assert_eq!(hand.your_actions(), [Action::Call]);
}

/// Both clicks were made on the same balloon, and the next one was not on show yet.
#[test]
fn a_double_click_on_next_goes_on_once_when_it_is_let_go_later() {
    for frames in [1, 2] {
        let mut hand = dorn_waits();
        hand.click("next");
        hand.button(Pressed);
        for _ in 0..frames {
            hand.frame();
        }
        hand.button(Released);
        hand.next();
        hand.has_come_to(1);
    }
}

/// The line waits as the first call comes, so that does nothing. The second comes after the last
/// balloon has been read.
#[test]
fn a_call_and_next_in_one_frame_come_in_their_order() {
    let mut hand = dorn_waits();
    hand.click("call");
    hand.click("next");
    hand.next();
    assert!(hand.your_actions().is_empty());
    hand.has_come_to(1);

    hand.read();
    hand.click("next");
    hand.click("call");
    hand.next();
    assert_eq!(hand.has_been_said(), [STORY.join(" ")]);
    assert_eq!(hand.your_actions(), [Action::Call]);
}

#[test]
fn a_double_click_on_call_calls_once() {
    let mut hand = to_call();
    hand.click("call");
    hand.click("call");
    hand.next();
    assert_eq!(hand.your_actions(), [Action::Call]);
    assert!(hand.says_that_it_is_placed(), "{:?}", hand.table().refusal);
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
        assert_eq!(hand.your_actions(), [Action::Call]);
        let refusal = &hand.table().refusal;
        assert!(
            hand.says_that_it_is_placed(),
            "let go {frames} later: {refusal:?}"
        );
    }
}

#[test]
fn a_click_counts_though_a_move_after_the_last_one_still_waits() {
    let mut hand = dorn_waits();
    hand.click("next");
    hand.point("call");
    hand.frame();
    hand.click("next");
    hand.next();
    hand.has_come_to(2);
}

/// Space comes once the second balloon is on show, while the call that was made on the first still
/// waits. The call does nothing, since the line has to be read first, and Space reads one balloon.
#[test]
fn each_press_counts_for_what_was_on_show_when_it_came() {
    let mut hand = dorn_waits();
    hand.click("next");
    hand.click("call");
    hand.frame();
    hand.has_come_to(1);
    hand.keys(" ");
    hand.next();
    assert!(hand.your_actions().is_empty());
    hand.has_come_to(2);
}

/// Issue #118: "A press on a closed button [...] places nothing". It does so too when Space reads
/// the last balloon in the same frame, or before the button of the mouse is let go.
#[test]
fn a_press_on_a_closed_call_places_nothing_once_space_has_read() {
    for let_go_later in [false, true] {
        let mut hand = dorn_waits();
        (0..2).for_each(|_| hand.read());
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
        assert!(!hand.on_show("balloon"), "Space reads the last balloon");
        assert!(hand.your_actions().is_empty());
        hand.click("call");
        hand.next();
        assert_eq!(hand.your_actions(), [Action::Call]);
    }
}

// ---- Space and Enter with a click ----

/// #191: the owner started writing before Dorn spoke. A click followed by Space can
/// read his last balloon, but it takes another click to send the words with a raise.
#[test]
fn a_raise_made_before_space_reads_a_newer_line_is_refused() {
    for held in [false, true] {
        let mut hand = who_say(dorn_tells);
        hand.writes("reply", "Here goes.");
        hand.listen();
        hand.read();
        hand.read();
        hand.has_come_to(2);
        hand.point("raise");
        hand.button(Pressed);
        if !held {
            hand.button(Released);
        }
        hand.keys(" ");
        hand.next();
        if held {
            hand.button(Released);
            hand.next();
        }
        assert!(!hand.on_show("balloon"));
        assert!(hand.your_actions().is_empty());
        assert_eq!(hand.typed_in("reply"), "Here goes.");
        hand.click("raise");
        hand.next();
        assert!(matches!(hand.your_actions()[..], [Action::Raise { .. }]));
        assert_eq!(hand.typed_in("reply"), "");
    }
}

/// #177, answer 2: the fold cannot take the words past a newer line, but Enter
/// still says them alone and leaves that line unread.
#[test]
fn enter_after_a_refused_fold_says_the_words_alone() {
    let mut hand = who_say(dorn_tells);
    hand.writes("reply", "Here goes.");
    hand.listen();
    hand.click("fold");
    hand.enter();
    hand.next();
    assert!(hand.your_actions().is_empty());
    hand.has_come_to(0);
    assert_eq!(hand.has_been_said(), ["Here goes."]);
    assert_eq!(hand.typed_in("reply"), "");
}

#[test]
fn space_with_a_click_reads_what_was_on_show() {
    let mut hand = dorn_waits();
    hand.click("balloon");
    hand.keys(" ");
    hand.next();
    hand.has_come_to(1);
}

#[test]
fn space_reads_nothing_that_was_not_on_show_when_it_was_pressed() {
    let mut hand = dorn_waits();
    hand.click("next");
    hand.keys(" ");
    hand.next();
    hand.has_come_to(1);

    // After a reply no line waits. The click took the keyboard from the field, so nothing is
    // typed there.
    for in_the_next_frame in [false, true] {
        let mut hand = dorn_waits();
        hand.fill("reply", "Fine");
        hand.next();
        hand.enter();
        hand.click("balloon");
        if in_the_next_frame {
            hand.frame();
        }
        hand.keys(" ");
        hand.next();
        assert_eq!(hand.has_been_said(), [&STORY.join(" "), "Fine"]);
        assert_eq!(
            hand.typed_in("reply"),
            "",
            "next frame: {in_the_next_frame}"
        );
    }
}

#[test]
fn space_after_escape_is_no_letter_of_the_reply() {
    let mut hand = dorn_waits();
    hand.fill("reply", "Fine");
    hand.next();
    hand.key(KeyCode::Escape, Key::Escape, Pressed);
    hand.keys(" ");
    hand.next();
    assert_eq!(hand.typed_in("reply"), "Fine");
    hand.has_come_to(1);
}

/// Whichever of the two comes first, the reply answers the whole line and is said after it.
#[test]
fn next_and_enter_in_one_frame_read_the_line_and_send_the_reply() {
    for enter_first in [false, true] {
        let mut hand = dorn_waits();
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
            hand.has_been_said(),
            [&STORY.join(" "), "Fine"],
            "Enter first: {enter_first}"
        );
        assert!(!hand.on_show("balloon"));
    }
}

/// As it is when they come one at a time: the reply reads the line, and that opens the button.
#[test]
fn a_reply_and_then_a_call_in_one_frame_both_count() {
    let mut hand = dorn_waits();
    hand.fill("reply", "Fine");
    hand.enter();
    hand.click("call");
    hand.next();
    assert_eq!(hand.has_been_said(), [&STORY.join(" "), "Fine"]);
    assert_eq!(hand.your_actions(), [Action::Call]);
}

#[test]
fn enter_after_a_click_elsewhere_sends_the_reply() {
    let mut hand = dorn_waits();
    hand.fill("reply", "Fine");
    hand.click("balloon");
    hand.enter();
    hand.next();
    assert_eq!(hand.has_been_said(), [&STORY.join(" "), "Fine"]);
}

#[test]
fn enter_after_a_click_on_the_reply_sends_it() {
    let mut hand = to_bet();
    hand.fill("reply", "Fine");
    hand.next();
    hand.click("open so far");
    hand.next();
    hand.click("reply");
    hand.enter();
    hand.next();
    assert_eq!(hand.has_been_said(), ["Fine"]);
}

// ---- What is typed ----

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

/// Bevy's field drops a space when Shift is down by the end of its frame.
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

/// As a quick hand types it: Shift for the capital is let go only after the space.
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
    assert_eq!(hand.has_been_said(), ["fine", "good"]);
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
    assert_eq!(hand.your_actions()[0], Action::Bet { to: 15 });
}

#[test]
fn more_adds_to_an_amount_typed_in_the_same_frame_or_the_one_before() {
    for in_the_next_frame in [false, true] {
        let mut hand = to_bet();
        hand.fill("amount", "");
        hand.next();
        hand.keys("15");
        if in_the_next_frame {
            hand.frame();
        }
        hand.click("more");
        hand.next();
        assert_eq!(hand.table().amount, "16", "next frame: {in_the_next_frame}");
    }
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
    assert_eq!(hand.has_been_said(), ["\u{e9}"]);
    assert_eq!(hand.typed_in("reply"), "\u{e0}");
}

/// With Shift down a click selects up to its place, and the letter would replace all of it.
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
