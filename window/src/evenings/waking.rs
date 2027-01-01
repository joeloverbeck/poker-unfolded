//! Who dozes off, how the owner wakes them, and how the evening goes on without them.
//!
//! The quotes are from issue #97.

use running_evening::{Asks, TurnedAway, Wake};

use super::in_the_hall::{a_folder, tonight_of};
use super::*;

const NOTHING_WRONG: Vec<String> = Vec::new();

/// More words than there is room for at a member's place.
const WHY: &str = "Their client has said that it reached the limit of what it may use today, and \
                   it told nothing else. So nobody plays them now.";
const REMEDY: &str = "Wait until it is allowed to go on, which its own window tells, and then wake \
                      them again.";

type Woken = Option<(Duration, Result<(), TurnedAway>)>;

/// Their own session cannot be woken, which is known after three seconds. A fresh one can.
pub fn only_by_a_fresh_session(_: Seat, how: Wake) -> Woken {
    let away = TurnedAway {
        why: WHY.to_owned(),
        remedy: REMEDY.to_owned(),
    };
    Some(match how {
        Wake::SameSession => (3 * SECOND, Err(away)),
        Wake::FreshSession(_) => (3 * SECOND, Ok(())),
    })
}

/// Calla's first session ends over her first decision. She decides first in the hand.
pub fn calla_ends_deciding(question: &Question) -> Option<Duration> {
    let decides = matches!(question.asks, Asks::Decide(_)) && question.session == 1;
    (question.seat == Seat::C && decides).then_some(SECOND)
}

/// Calla's first session ends when she looks for something to say after the hand.
pub fn calla_ends_after_the_hand(question: &Question) -> Option<Duration> {
    let speaks = question.asks == Asks::Speak && question.view.settlement.is_some();
    (question.seat == Seat::C && speaks && question.session == 1).then_some(SECOND)
}

impl Played {
    pub fn until_it_says(&mut self, words: &str) {
        for _ in 0..FOR_EVER {
            if self.says(words) {
                return;
            }
            self.until_due();
        }
        panic!("it never says {words:?}: {:#?}", self.words());
    }
}

/// "The window's fast tests (which open no window): wake a member at the table [...], see an attempt
/// fail". It holds the hand at her decision, the attempt shows while it runs, and what comes of it
/// is told at her place.
#[test]
fn a_member_is_woken_at_the_table() {
    let members = Answers::of(slowly, |_| None);
    let members = members.who_doze(calla_ends_deciding, only_by_a_fresh_session);
    let mut hand = first_dealt(staged_hand::cards(), members);
    assert!(!hand.on_show("wake"));
    hand.until_it_says("Calla has dozed off.");
    let waits = "Play waits for Calla, and nobody answers for them. You can wake them, or end the \
                 evening.";
    assert!(hand.says("Dozed off") && hand.says(waits) && hand.on_show("wake"));
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    hand.is_painted("while somebody sleeps");

    hand.clicks(Press::Wake(Seat::C), 1);
    assert!(hand.says("Waking\u{2026}") && hand.on_show("waking") && !hand.on_show("wake"));
    assert!(hand.says("Calla is being woken."));
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    hand.is_painted("while somebody is woken");
    hand.later(3 * SECOND);
    assert!(hand.says(WHY) && hand.says(REMEDY) && hand.on_show("not woken scrollbar"));
    assert!(hand.says("Dozed off") && hand.on_show("wake"));
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    hand.is_painted("once nobody has opened");
    hand.later(3600 * SECOND);
    assert!(hand.on_show("wake"), "nothing is tried by itself");

    hand.presses(Press::Wake(Seat::C));
    assert!(!hand.says(WHY));
    hand.until_it_says("Coming back");
    assert!(!hand.on_show("wake") && !hand.on_show("end the evening"));
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    hand.is_painted("while somebody comes back");
    hand.until_it_says("Deciding");
    while hand.table().choices().is_none() {
        hand.until_due();
    }
    assert!(!hand.says("dozed off"));
}

/// "During a hand the owner can wake them again or end the evening." To end it asks first, as
/// everywhere.
#[test]
fn a_hand_that_is_held_up_can_be_ended() {
    let members = Answers::of(slowly, |_| None).who_doze(calla_ends_deciding, |_, _| None);
    let mut hand = first_dealt(staged_hand::cards(), members);
    assert!(!hand.on_show("end the evening"));
    hand.until_it_says("Calla has dozed off.");
    assert!(
        hand.on_show("leave"),
        "to leave after the hand is as it was"
    );
    let [end, back] = ["end the evening", "leave"].map(|name| hand.area_of(name));
    assert!(end.max.x < back.min.x, "{end:?} {back:?}");
    hand.click("end the evening");
    hand.later(crate::JUST_NOW);
    assert!(hand.says("End the evening for everyone?"));
    hand.presses(Press::Stay);
    assert!(hand.says("Calla has dozed off."));
    hand.click("end the evening");
    hand.later(crate::JUST_NOW);
    hand.presses(Press::EndIt);
    assert!(hand.table().has_ended() && hand.says("THE EVENING IS OVER"));
}

/// Whoever is refused at once has "Wake" back at once, and the second click of two is no second
/// attempt.
#[test]
fn two_clicks_are_one_attempt() {
    let members = Answers::of(slowly, |_| None).who_doze(calla_ends_deciding, |_, how| {
        let why = match how {
            Wake::SameSession => "Nobody opens.",
            Wake::FreshSession(_) => "Still nobody opens.",
        };
        let away = TurnedAway {
            why: why.to_owned(),
            remedy: "Try again.".to_owned(),
        };
        Some((Duration::ZERO, Err(away)))
    });
    let mut hand = first_dealt(staged_hand::cards(), members);
    hand.until_it_says("Calla has dozed off.");
    hand.clicks(Press::Wake(Seat::C), 2);
    hand.later(crate::JUST_NOW);
    assert!(hand.says("Nobody opens. Try again."));
    assert!(!hand.on_show("not woken scrollbar"), "it has room for this");
    hand.presses(Press::Wake(Seat::C));
    assert!(hand.says("Still nobody opens. Try again."));
}

/// "Nothing is pulled away. Help, Look back, Pause and typed text stay as they are while somebody
/// dozes off, is woken or comes back."
#[test]
fn nothing_is_pulled_away_while_somebody_sleeps() {
    // Calla has called when her session ends, and it is the owner who decides then.
    let ends: crate::answers::Ends = |question| {
        let first = matches!(question.asks, Asks::Decide(_)) && question.view.board.is_empty();
        (question.seat == Seat::C && first).then_some(20 * SECOND)
    };
    let members = || Answers::of(slowly, |_| None).who_doze(ends, |_, _| Some((SECOND, Ok(()))));
    let at_your_decision = || {
        let mut hand = first_dealt(staged_hand::cards(), members());
        while hand.table().choices().is_none() {
            hand.until_due();
        }
        assert!(!hand.says("Dozed off"));
        hand.fill("reply", "Calla, are y");
        hand.fill("amount", "37");
        hand
    };
    let as_it_was = |hand: &mut Played| {
        assert_eq!(hand.typed_in("reply"), "Calla, are y");
        assert_eq!(hand.typed_in("amount"), "37");
    };

    let mut hand = at_your_decision();
    hand.later(20 * SECOND);
    assert!(hand.says("Dozed off") && hand.on_show("wake") && !hand.on_show("end the evening"));
    assert!(hand.table().choices().is_some());
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    as_it_was(&mut hand);
    hand.presses(Press::Wake(Seat::C));
    hand.until_it_says("Coming back");
    as_it_was(&mut hand);
    hand.later(4 * SECOND);
    assert!(!hand.says("Coming back"));
    as_it_was(&mut hand);

    // The same behind Help, an earlier moment and a pause, which nothing but the owner ends.
    let opened = [
        (Press::OpenHelp, Press::CloseHelp),
        (Press::Earlier, Press::BackToNow),
        (Press::Pause, Press::Resume),
    ];
    for (opens, closes) in opened {
        let mut hand = at_your_decision();
        hand.presses(opens);
        let before = hand.words();
        hand.later(20 * SECOND);
        assert_eq!(hand.words(), before, "behind {opens:?}");
        hand.presses(closes);
        assert!(hand.says("Dozed off") && hand.on_show("wake"));
        as_it_was(&mut hand);
        hand.presses(Press::Wake(Seat::C));
        hand.presses(opens);
        hand.later(20 * SECOND);
        hand.presses(closes);
        hand.until_it_says("Coming back");
        as_it_was(&mut hand);
    }
}

/// The hand is over, and Calla's session has ended. The owner is at the sheet.
fn asleep_at_the_sheet(wakes: crate::answers::Wakes) -> Played {
    let members = Answers::of(slowly, |_| None).who_doze(calla_ends_after_the_hand, wakes);
    let mut hand = first_dealt(staged_hand::cards(), members);
    hand.plays_up_to_the_sheet(calls);
    hand.until_it_says("DOZED OFF");
    hand
}

/// "'Wake' stands [...] on their row between hands as direction M draws it". "'Deal' waits for a
/// member who has to be woken, names them, can be taken back until the hand starts."
#[test]
fn a_member_is_woken_on_the_sheet() {
    let mut hand = asleep_at_the_sheet(only_by_a_fresh_session);
    let row = [
        "their session has ended",
        "Wake Calla",
        "Go on without them",
        "starts once Calla is ready",
    ];
    hand.says_all(&row);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    let [wake, go_on] = ["wake", "go on without"].map(|name| hand.area_of(name));
    hand.presses(Press::Deal { after: 1 });
    hand.says_all(&["waits for Calla. Press to take it back."]);
    hand.presses(Press::TakeBackTheDeal { after: 1 });
    assert!(hand.on_show("deal"));
    hand.presses(Press::Deal { after: 1 });

    hand.clicks(Press::Wake(Seat::C), 1);
    hand.says_all(&["being woken", "Waking Calla\u{2026}", "DOZED OFF"]);
    assert!(!hand.on_show("wake"));
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    hand.later(3 * SECOND);
    hand.says_all(&["couldn\u{2019}t be woken", WHY, REMEDY]);
    assert!(hand.on_show("not woken scrollbar"));
    let there = ["wake", "go on without"].map(|name| hand.area_of(name));
    assert_eq!(
        there,
        [wake, go_on],
        "no button has moved under the pointer"
    );
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    assert_eq!(hand.hand(), 1, "the deal waits");

    hand.presses(Press::Wake(Seat::C));
    hand.until_it_says("coming back to their seat");
    hand.says_all(&["waits for Calla. Press to take it back."]);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    while hand.hand() == 1 {
        hand.until_due();
    }
}

/// "Between hands the owner can go on without them: the member leaves with their whole stack as
/// anyone who leaves does, their place stays empty, the totals count them."
#[test]
fn the_owner_goes_on_without_a_member() {
    let mut hand = asleep_at_the_sheet(|_, _| None);
    // The worked hand has cost her 2 of her 200 chips.
    assert_eq!(hand.stack(Seat::C), 198);
    hand.fill("reply", "Sleep well");
    let after = 1;
    let seat = Seat::C;
    hand.presses(Press::GoOnWithout { after, seat });
    hand.says_all(&["left after hand 1", "LEFT", "everyone is ready"]);
    assert!(!hand.on_show("wake") && !hand.on_show("go on without"));
    assert_eq!(hand.typed_in("reply"), "Sleep well");
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    hand.presses(Press::Deal { after });
    while hand.hand() == after {
        hand.until_due();
    }
    assert!(!hand.table().view().members.contains_key(&seat));
    // A click just after a change does nothing.
    hand.later(crate::JUST_NOW);
    hand.presses(Press::LeaveAfter { hand: 2 });
    while !hand.table().has_ended() {
        match hand.table().choices().is_some() {
            true => hand.act(calls(hand.table().view())),
            false => hand.until_due(),
        }
    }
    let ending = hand.table().evening().and_then(RunningEvening::ending);
    let ending = ending.expect("the owner has left");
    assert_eq!(ending.accounts[&seat].taken_away, Some(198));
    assert_eq!(ending.left[&seat], 1);
}

/// Before the first hand a member who has taken their seat is woken as well, and it waits for them.
/// Nobody is left behind yet.
#[test]
fn a_member_is_woken_before_the_first_hand() {
    let place = a_folder();
    // It ends a second after he has sat down.
    let ends: crate::answers::Ends = |question| {
        let sits = question.asks == Asks::TakeSeat && question.seat == Seat::B;
        sits.then_some(5 * SECOND)
    };
    let members = Answers::of(slowly, |_| None).who_doze(ends, |_, _| Some((SECOND, Ok(()))));
    let mut table = Played::in_the_hall(tonight_of(place.path(), members).0);
    table.writes("your name", "Robin");
    table.chooses("sit down");
    table.until_it_says("Dozed off");
    table.until_it_says("The first hand waits for Bram.");
    assert!(table.says("Bram has dozed off. You can wake them, or leave."));
    assert!(table.on_show("wake") && !table.on_show("go on without"));
    assert_eq!(table.unreadable(), NOTHING_WRONG);
    table.later(3600 * SECOND);
    assert!(table.table().is_arriving());
    table.presses(Press::Wake(Seat::B));
    while table.table().is_arriving() {
        table.until_due();
    }
}
