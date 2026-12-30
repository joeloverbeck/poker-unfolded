//! Everything that was done and said, in the order it happened.
//!
//! Issue #181: "Every public event and every line that the owner has read is in it, back to the
//! beginning of the evening."

use poker_unfolded::{Action, Event, Moment, Seat, Seed};
use running_evening::{
    Asks, Entry, Expression, HandSoFar, Line, Question, RunningEvening, To, WaitsFor,
};

use crate::support::{
    Scripted, act, all_in, calls, dealt, diagnostic_deal, seconds, sit_down, the_hall, until,
};

fn line(words: &str) -> Option<Line> {
    Some(Line {
        to: To::Table,
        words: words.to_owned(),
        expression: Expression::Amused,
    })
}

/// One entry in short, such as `C calls: "Quiet tonight."`.
fn told(entry: &Entry) -> String {
    let (event, words) = match entry {
        Entry::Done { event, words } => (event, words),
        Entry::Said(said) => return format!("{:?}: {:?}", said.by, said.words),
        Entry::Ended => return "the hand ended".to_owned(),
    };
    let done = match event {
        Event::BlindPosted { seat, .. } => format!("{seat:?} posts"),
        Event::Acted { seat, action, .. } => match action {
            Action::Check => format!("{seat:?} checks"),
            Action::Call => format!("{seat:?} calls"),
            other => format!("{seat:?} {other:?}"),
        },
        Event::BoardDealt { round, .. } => format!("{round:?}"),
        Event::Showdown { .. } => "the cards are shown".to_owned(),
        Event::PotAwarded(_) => "the pot is awarded".to_owned(),
        Event::Rebought { seat, .. } => format!("{seat:?} buys in"),
        other => panic!("not in these hands: {other:?}"),
    };
    match words {
        Some(said) => format!("{done}: {:?}", said.words),
        None => done,
    }
}

fn all(hands: &[HandSoFar]) -> Vec<(u32, String)> {
    let entries = hands
        .iter()
        .flat_map(|hand| hand.entries.iter().map(|it| (hand.view.moment.hand, it)));
    entries.map(|(hand, it)| (hand, told(it))).collect()
}

fn now_so_far(evening: &RunningEvening) -> Vec<(u32, String)> {
    all(&evening.so_far(evening.view().moment))
}

/// Everybody calls and checks. C speaks as they call, and B once they have won.
fn talks(question: &Question) -> Option<Line> {
    match (question.seat, question.asks) {
        (Seat::C, Asks::Decide(moment)) if moment.position == 2 => line("Quiet tonight."),
        (Seat::B, Asks::Speak) if question.view.settlement.is_some() => line("Sixes!"),
        _ => None,
    }
}

/// Every event and every line of a hand and of the one after it, with the words below the action
/// that they came with, and by themselves where they came with none.
#[test]
fn everything_done_and_said_stands_in_the_order_it_happened() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, calls);
    seats.says = talks;
    let mut now = seconds(0.0);
    let unread = |evening: &RunningEvening, _: &Scripted| evening.unread().is_some();
    until(&mut evening, &mut seats, &mut now, unread);

    // A line that waits is not in it. What it came with is.
    let first = ["A posts", "B posts", "C calls"].map(|it| (1, it.to_owned()));
    assert_eq!(now_so_far(&evening), first);
    let number = evening.unread().expect("a line").number;
    evening.say("Is it?", Some(number)).expect("it may be said");
    let mut expected: Vec<(u32, String)> = first[..2].to_vec();
    expected.push((1, "C calls: \"Quiet tonight.\"".to_owned()));
    expected.push((1, "A: \"Is it?\"".to_owned()));
    assert_eq!(now_so_far(&evening), expected);

    while !evening.between_hands() {
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.between_hands() || evening.waits_for() == WaitsFor::YourDecision
        });
        if evening.waits_for() == WaitsFor::YourDecision {
            act(&mut evening, calls);
        }
    }
    until(&mut evening, &mut seats, &mut now, unread);
    let number = evening.unread().expect("a line").number;
    evening.read(number);
    assert!(evening.deal(1, Seed::recorded(7)));
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().moment
            == Moment {
                hand: 2,
                position: 1,
            }
    });
    let checks = ["A checks", "B checks", "C checks", "D checks"];
    let rest = ["D calls", "A calls", "B checks", "Flop"].into_iter();
    let rest = rest.chain(checks).chain(["Turn"]).chain(checks);
    let rest = rest.chain(["River"]).chain(checks);
    let rest = rest.chain([
        "the cards are shown",
        "the pot is awarded",
        "the hand ended",
    ]);
    let rest = rest.chain(["B: \"Sixes!\""]);
    expected.extend(rest.map(|it| (1, it.to_owned())));
    // The button has moved on from D to A, so B posts the small blind.
    expected.push((2, "B posts".to_owned()));
    assert_eq!(now_so_far(&evening), expected);

    // At an earlier moment, what was done and said by then, and nothing later.
    let two_blinds = evening.so_far(Moment {
        hand: 1,
        position: 2,
    });
    assert_eq!(all(&two_blinds), first[..2]);
    assert_eq!(two_blinds[0].view.moment.position, 2);
}

/// What is said before the first hand begins the list, and what somebody says as they buy in again
/// stands below that.
#[test]
fn it_begins_before_the_first_hand_and_goes_on_after_a_hand() {
    let mut evening = sit_down(the_hall());
    assert_eq!(all(&evening.so_far(evening.view().moment)), []);
    evening.say("Good evening.", None).expect("it may be said");
    let greeted = [(1, "A: \"Good evening.\"".to_owned())];
    assert_eq!(now_so_far(&evening), greeted);

    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, all_in);
    seats.says = |question| match question.asks {
        Asks::BuyInOrLeave { .. } => line("Again."),
        _ => None,
    };
    let mut now = seconds(0.0);
    while !evening.between_hands() {
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.between_hands() || evening.waits_for() == WaitsFor::YourDecision
        });
        if evening.waits_for() == WaitsFor::YourDecision {
            act(&mut evening, all_in);
        }
    }
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    let number = evening.unread().expect("a line").number;
    evening.read(number);
    let so_far = now_so_far(&evening);
    let end = so_far.iter().rposition(|(_, it)| it == "the hand ended");
    let after = &so_far[end.expect("the end of the hand") + 1..];
    let name = after[0].1.chars().next().expect("a seat");
    assert_eq!(after, [(1, format!("{name} buys in: \"Again.\""))]);
}
