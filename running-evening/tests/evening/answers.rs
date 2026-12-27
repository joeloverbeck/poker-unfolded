//! Which answers count, and what becomes of the others.

use poker_unfolded::{Action, BetweenHands, Event, Seat};
use running_evening::{Answer, Refused, Reply, RunningEvening, State, WaitsFor};

use crate::support::{Scripted, calls, evening, seconds, to};

/// An evening in which C has been asked at 2 seconds and nobody ever answers.
fn asking_calla() -> (RunningEvening, Scripted) {
    let mut evening = evening(Seat::D, 1);
    let mut silent = Scripted::new(0.0, calls);
    silent.wait = None;
    for now in [0.0, 1.0, 2.0] {
        evening.pass(seconds(now), &mut silent);
    }
    assert_eq!(
        evening.waits_for(),
        WaitsFor::Answer(Seat::C, State::Thinking)
    );
    assert_eq!(silent.last().number, 1);
    (evening, silent)
}

fn call(question: u32, seat: Seat) -> Answer {
    Answer {
        question,
        seat,
        session: 1,
        reply: Reply::Act(Action::Call),
        line: None,
        afterwards: None,
    }
}

/// Spec #85, story 27: "an answer that is illegal, late, repeated or out of turn to change
/// nothing". C owes 2 and may raise to 4 at the least.
#[test]
fn an_answer_that_does_not_count_changes_nothing() {
    let illegal = |action| Answer {
        reply: Reply::Act(action),
        ..call(1, Seat::C)
    };
    let between_hands = Answer {
        reply: Reply::BetweenHands(BetweenHands::Leave),
        ..call(1, Seat::C)
    };
    type Expected = fn(&Refused) -> bool;
    let by_the_game: Expected = |why| matches!(why, Refused::ByTheGame(_));
    let cases: [(&str, Answer, Expected); 7] = [
        (
            "a check that is not free",
            illegal(Action::Check),
            by_the_game,
        ),
        (
            "a raise that is too small",
            illegal(Action::Raise { to: 3 }),
            by_the_game,
        ),
        (
            "more than the stack",
            illegal(Action::Raise { to: 201 }),
            by_the_game,
        ),
        ("a departure during the hand", between_hands, |why| {
            *why == Refused::NotWhatWasAsked
        }),
        ("somebody else's answer", call(1, Seat::D), |why| {
            *why == Refused::NotAskedOfYou
        }),
        ("no question of that number", call(0, Seat::C), |why| {
            *why == Refused::NotOpen
        }),
        ("a question still to come", call(2, Seat::D), |why| {
            *why == Refused::NotOpen
        }),
    ];
    let wrong = cases.into_iter().filter_map(|(what, answer, expected)| {
        let (mut evening, mut seats) = asking_calla();
        let shown = evening.view().clone();
        seats.coming.push((seconds(3.0), answer.clone()));
        for now in [3.0, 10.0] {
            evening.pass(seconds(now), &mut seats);
        }
        let refused = matches!(&seats.refused[..], [(it, why)] if *it == answer && expected(why));
        let unchanged = evening.view() == &shown
            && evening.waits_for() == WaitsFor::Answer(Seat::C, State::Thinking);

        // The question is still open for an answer that counts.
        seats.coming.push((seconds(11.0), call(1, Seat::C)));
        evening.pass(seconds(11.0), &mut seats);
        let called = evening.view().history.last();
        let counted = matches!(called, Some(Event::Acted { seat: Seat::C, .. }));
        (!(refused && unchanged && counted)).then(|| {
            let refusals = &seats.refused;
            format!("{what}: {refusals:?}, unchanged {unchanged}, the next one counts {counted}")
        })
    });
    let wrong: Vec<String> = wrong.collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The same answer twice, at once and again after the next member has been asked.
#[test]
fn an_answer_counts_once() {
    let (mut evening, mut seats) = asking_calla();
    for at in [3.0, 3.0, 5.0] {
        seats.coming.push((seconds(at), call(1, Seat::C)));
    }
    for now in [3.0, 4.0, 5.0, 6.0] {
        evening.pass(seconds(now), &mut seats);
    }
    let twice = (call(1, Seat::C), Refused::NotOpen);
    assert_eq!(seats.refused, [twice.clone(), twice]);
    let actions = evening.view().history.iter();
    let actions = actions.filter(|event| matches!(event, Event::Acted { .. }));
    assert_eq!(actions.count(), 1);
    assert_eq!(
        evening.waits_for(),
        WaitsFor::Answer(Seat::D, State::Thinking)
    );
}

/// Issue #86: "After two minutes without an answer [...] they are seen to have dozed off, play is
/// held, and nobody acts for them. An answer that still comes to an open question counts". Spec
/// #85, story 28: "no clock and no forced fold for anyone".
#[test]
fn a_silent_member_dozes_off_and_nobody_acts_for_them() {
    let (mut evening, mut seats) = asking_calla();
    let shown = evening.view().clone();
    assert_eq!(evening.due(&seats), Some(seconds(122.0)));
    evening.pass(seconds(121.9), &mut seats);
    assert_eq!(
        evening.waits_for(),
        WaitsFor::Answer(Seat::C, State::Thinking)
    );
    for now in [122.0, 4000.0] {
        evening.pass(seconds(now), &mut seats);
        assert_eq!(
            evening.waits_for(),
            WaitsFor::Answer(Seat::C, State::DozedOff)
        );
        assert_eq!(evening.view(), &shown, "nothing happened by {now} s");
        assert_eq!(evening.due(&seats), None);
    }
    assert_eq!(seats.asked.len(), 1);

    seats.coming.push((seconds(4001.0), call(1, Seat::C)));
    evening.pass(seconds(4001.0), &mut seats);
    assert_eq!(
        evening.waits_for(),
        WaitsFor::Answer(Seat::D, State::Thinking)
    );
    assert_eq!(seats.refused, []);
}

/// "or three refusals in a row". Answers to no open question are nobody's failed tries.
#[test]
fn three_refused_answers_make_a_member_doze_off() {
    let (mut evening, mut seats) = asking_calla();
    let check = to(seats.last(), Reply::Act(Action::Check));
    let stray = call(0, Seat::C);
    for (at, answer, state) in [
        (3.0, check.clone(), State::Thinking),
        (4.0, stray, State::Thinking),
        (5.0, check.clone(), State::Thinking),
        (6.0, call(1, Seat::B), State::Thinking),
        (7.0, check, State::DozedOff),
    ] {
        seats.coming.push((seconds(at), answer));
        evening.pass(seconds(at), &mut seats);
        assert_eq!(
            evening.waits_for(),
            WaitsFor::Answer(Seat::C, state),
            "{at} s"
        );
    }
    seats.coming.push((seconds(8.0), call(1, Seat::C)));
    evening.pass(seconds(8.0), &mut seats);
    assert_eq!(
        evening.waits_for(),
        WaitsFor::Answer(Seat::D, State::Thinking)
    );
}

/// Nobody answers a decision they have not been shown, the owner included.
#[test]
fn the_owner_answers_only_their_own_decision_on_show() {
    let (mut evening, mut seats) = asking_calla();
    let decision = evening.view().decision.expect("C decides").moment;
    let early = evening.submit(decision, Action::Call);
    assert!(early.is_err(), "{early:?}");
    // C's and D's calls are in, and only C's is on show.
    seats.coming.push((seconds(4.0), call(1, Seat::C)));
    evening.pass(seconds(4.0), &mut seats);
    evening.hold(true);
    seats.coming.push((seconds(4.5), call(2, Seat::D)));
    evening.pass(seconds(4.5), &mut seats);
    let next = evening.view().moment.position + 1;
    let unseen = poker_unfolded::Moment {
        hand: 1,
        position: next,
    };
    assert!(evening.submit(unseen, Action::Call).is_err());
    assert_eq!(evening.view_then(unseen), None);
    assert!(evening.preview_then(unseen, Action::Call).is_err());
    evening.hold(false);
    evening.pass(seconds(5.0), &mut seats);
    assert_eq!(evening.waits_for(), WaitsFor::YourDecision);
    assert!(evening.submit(unseen, Action::Call).is_ok());
}
