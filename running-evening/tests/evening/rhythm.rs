//! When things come on show, and who is asked when.

use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Blind, Event, Seat, Seed, View};
use running_evening::{Afterwards, RunningEvening, WaitsFor};

use crate::support::{
    Says, Scripted, act, calls, dealt, diagnostic_deal, evening, everybody_always_talks, folds,
    seconds, until, until_you, varies,
};

/// Spec #85, stories 18 and 20: each action appears by itself once its member commits it, and
/// every event stays long enough to follow. With the button at D, A posts the small blind and B
/// the big one, C and D act, and then A decides.
#[test]
fn actions_appear_by_themselves_until_your_decision() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    let shown = until_you(&mut evening, &mut seats, &mut now);

    let by: Vec<_> = shown
        .iter()
        .map(|(at, view)| match view.history.last() {
            Some(Event::BlindPosted { seat, .. } | Event::Acted { seat, .. }) => (*at, *seat),
            other => panic!("no blind and no action: {other:?}"),
        })
        .collect();
    // C is asked as soon as the big blind is on show, and D once C's call is.
    let expected = [
        (seconds(1.0), Seat::A),
        (seconds(2.0), Seat::B),
        (seconds(6.0), Seat::C),
        (seconds(10.0), Seat::D),
    ];
    assert_eq!(by, expected);
    assert_eq!(evening.waits_for(), WaitsFor::YourDecision);
    assert_eq!(evening.view().decision.map(|it| it.seat), Some(Seat::A));
}

/// Issue #86: "An action stays for at least one second and new cards for at least two before the
/// next event. The moment before the cards are shown is one of them." A goes all-in, everyone
/// calls, and the rest follows from the last call alone.
#[test]
fn what_follows_from_one_action_appears_one_event_after_another() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    let decision = evening.view().decision.expect("A decides").moment;
    let all_in = Action::Raise { to: 200 };
    evening.submit(decision, all_in).expect("A can go all-in");
    let shown = until_you(&mut evening, &mut seats, &mut now);

    let last_call = shown.iter().position(|(_, view)| view.board.len() == 3);
    let from = last_call.expect("the flop came") - 1;
    let what = |view: &View| match view.history.last().expect("an event") {
        Event::Acted { seat, .. } => format!("{seat:?} acts"),
        Event::BoardDealt { round, .. } => format!("{round:?}"),
        Event::Showdown { .. } => "Showdown".to_owned(),
        Event::PotAwarded(_) => "award".to_owned(),
        Event::Rebought { seat, .. } => format!("{seat:?} buys in"),
        other => panic!("{other:?}"),
    };
    let start = shown[from].0;
    let since: Vec<_> = shown[from..]
        .iter()
        .map(|(at, view)| ((*at - start).as_secs_f32(), what(view)))
        .collect();
    let expected = [
        (0.0, "D acts"),
        (1.0, "Flop"),
        (3.0, "Turn"),
        (5.0, "River"),
        (7.0, "Showdown"),
        (9.0, "award"),
        // Those who lost everything are asked once the award is on show, clockwise from A.
        (13.0, "C buys in"),
        (17.0, "D buys in"),
    ];
    assert_eq!(since, expected.map(|(at, what)| (at, what.to_owned())));
    let before = &shown[from + 3].1;
    assert!(
        before
            .members
            .values()
            .all(|it| it.revealed_cards.is_none())
    );
}

/// Issue #86: "While Help is open [...] an arriving answer is neither lost nor shown, and nobody
/// after it is asked. What came meanwhile then appears one event after another."
#[test]
fn an_answer_that_comes_while_play_is_held_waits_and_counts() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    for now in [0.0, 1.0, 2.0] {
        evening.pass(seconds(now), &mut seats);
    }
    assert_eq!(seats.last().seat, Seat::C);
    let shown = evening.view().clone();
    evening.hold(true);
    for now in 3..60 {
        evening.pass(seconds(now as f32), &mut seats);
        assert_eq!(evening.view(), &shown, "nothing moved at {now} s");
    }
    assert_eq!(seats.asked.len(), 1, "D was not asked meanwhile");
    assert_eq!(seats.refused, []);
    assert_eq!(evening.waits_for(), WaitsFor::Time);
    let nobody = Scripted::new(4.0, calls);
    assert_eq!(
        evening.due(&nobody),
        None,
        "nothing is due while it is held"
    );

    evening.hold(false);
    evening.pass(seconds(60.0), &mut seats);
    let acted = evening.view().history.last();
    assert!(
        matches!(acted, Some(Event::Acted { seat: Seat::C, .. })),
        "{acted:?}"
    );
    assert_eq!(seats.last().seat, Seat::D, "and now D is asked");
    assert_eq!(seats.asked.len(), 2);
}

/// Issue #86: "new cards for at least two before the next event". The owner's two cards come with
/// the big blind, and the award of a pot turns other cards gold. The members answer at once.
#[test]
fn your_two_cards_and_an_awarded_pot_stay_as_long_as_the_board() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(0.0, calls);
    let mut now = seconds(0.0);
    let mut shown = until_you(&mut evening, &mut seats, &mut now);
    let decision = evening.view().decision.expect("A decides").moment;
    let all = Action::Raise { to: 200 };
    evening.submit(decision, all).expect("all-in");
    shown.extend(until_you(&mut evening, &mut seats, &mut now));
    let stayed = |which: fn(&Event) -> bool| {
        let from = shown
            .iter()
            .position(|(_, view)| which(view.history.last().expect("an event")));
        let from = from.expect("it came");
        shown[from + 1].0 - shown[from].0
    };
    let your_cards = stayed(|it| {
        matches!(
            it,
            Event::BlindPosted {
                blind: Blind::Big,
                ..
            }
        )
    });
    let first_pot = stayed(|it| matches!(it, Event::PotAwarded(_)));
    let small_blind = stayed(|it| {
        matches!(
            it,
            Event::BlindPosted {
                blind: Blind::Small,
                ..
            }
        )
    });
    assert_eq!(
        [your_cards, first_pot, small_blind],
        [2.0, 2.0, 1.0].map(seconds)
    );
}

/// The same with several events on the way: each still gets its time once play goes on.
#[test]
fn events_that_were_held_back_come_one_at_a_time() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(0.0, calls);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    let decision = evening.view().decision.expect("A decides").moment;
    evening
        .submit(decision, Action::Raise { to: 200 })
        .expect("all-in");
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().board.len() == 3
    });
    evening.hold(true);
    now += seconds(300.0);
    evening.pass(now, &mut seats);
    assert_eq!(evening.view().board.len(), 3);
    evening.hold(false);
    for (after, board) in [(0.0, 4), (1.9, 4), (2.0, 5), (3.9, 5)] {
        evening.pass(now + seconds(after), &mut seats);
        assert_eq!(evening.view().board.len(), board, "after {after} s");
    }
}

/// A window that sleeps lets no time pass while the owner thinks. Their own action still gets its
/// full second, counted from when time passes again. Here the owner's check ends the betting, so
/// the flop follows from it.
#[test]
fn an_action_after_a_long_think_stays_as_long_as_any_other() {
    let mut evening = evening(Seat::C, 1);
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    // The button is at C, so D and A have the blinds. B and C call, then D, and A checks.
    until_you(&mut evening, &mut seats, &mut now);
    now += seconds(600.0);
    act(&mut evening, calls);
    let yours = evening.view().moment;
    let acted = evening.view().history.last();
    assert!(
        matches!(acted, Some(Event::Acted { seat: Seat::A, .. })),
        "{acted:?}"
    );
    for after in [0.0, 0.9] {
        evening.pass(now + seconds(after), &mut seats);
        assert_eq!(evening.view().moment, yours, "after {after} s");
    }
    assert_eq!(evening.due(&seats), Some(now + seconds(1.0)));
    evening.pass(now + seconds(1.0), &mut seats);
    assert_eq!(evening.view().board.len(), 3);
}

/// The window sleeps until [`RunningEvening::due`] says that something follows. Waking only then
/// must show the same events and lines at the same times as looking ten times a second. The owner
/// goes on from every line at once and lets everybody finish.
#[test]
fn waking_only_when_something_is_due_misses_nothing() {
    // The quickest answers come before what is on show has had its time.
    for (wait, says, lines) in [
        (4.0, (|_| None) as Says, 0),
        (4.0, everybody_always_talks, 60),
        (0.3, everybody_always_talks, 60),
    ] {
        waking_misses_nothing(wait, says, lines);
    }
}

fn waking_misses_nothing(wait: f32, says: Says, lines: usize) {
    let play = |step: &dyn Fn(&RunningEvening, &Scripted, Duration) -> Duration| {
        let (mut evening, mut seats) = (evening(Seat::B, 5), Scripted::new(wait, varies));
        seats.means = |_| Some(Afterwards::TopUp);
        seats.says = says;
        let (mut now, mut shown) = (seconds(0.0), Vec::new());
        for _ in 0..20_000 {
            if evening.view().moment.hand == 6 {
                break;
            }
            evening.pass(now, &mut seats);
            shown.push((now, (evening.view().moment, evening.said().len())));
            if let Some(line) = evening.unread().map(|it| it.number) {
                evening.read(line);
                continue;
            }
            match evening.waits_for() {
                _ if evening.looks_for_words().is_some() => now = step(&evening, &seats, now),
                WaitsFor::YourDecision => act(&mut evening, varies),
                WaitsFor::YourBuyIn => {
                    let hand = evening.view().moment.hand;
                    evening.choose(hand, BetweenHands::Rebuy).expect("at zero");
                }
                WaitsFor::Deal => {
                    let hand = evening.view().moment.hand;
                    assert!(evening.deal(hand, Seed::recorded(u64::from(hand))));
                }
                _ => now = step(&evening, &seats, now),
            }
        }
        assert_eq!(evening.view().moment.hand, 6, "five hands are over");
        assert!(evening.said().len() >= lines);
        shown.dedup_by_key(|(_, on_show)| *on_show);
        shown
    };
    let often = play(&|_, _, now| now + Duration::from_millis(100));
    let asleep = play(&|evening, seats, now| {
        let due = evening
            .due(seats)
            .expect("something is due while nobody is asked for a press");
        assert!(due > now, "at {now:?} it was already due");
        due
    });
    assert!(often.len() > 60);
    assert_eq!(asleep, often);
}

/// Issue #235: "The next event comes once everything has come to rest, and no sooner than today.
/// Members are asked as early as today." A folds, which moves for so long, and B checks at once.
#[test]
fn the_next_event_waits_for_what_moves() {
    // How long the fold moves, when the owner finishes that early if they do, and when B's check
    // follows.
    for (moves, finished, follows) in [
        (0.9, None, 1.0),
        (2.5, None, 2.5),
        (2.5, Some(0.3), 1.0),
        (2.5, Some(1.7), 1.7),
    ] {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(0.0, calls);
        let mut now = seconds(0.0);
        until_you(&mut evening, &mut seats, &mut now);
        act(&mut evening, folds);
        let folded = now;
        evening.moves_until(folded + seconds(moves));
        evening.pass(now, &mut seats);
        assert_eq!(seats.last().seat, Seat::B, "asked at once");
        evening.pass(now, &mut seats);
        let fold = evening.view().moment;

        if let Some(finished) = finished {
            now = folded + seconds(finished);
            evening.pass(now, &mut seats);
            assert_eq!(evening.view().moment, fold, "it still moves");
            evening.moves_until(Duration::ZERO);
        }
        let due = evening.due(&seats).expect("B has checked").max(now);
        assert_eq!(due, folded + seconds(follows), "after {moves} s");
        if due > now {
            evening.pass(due - Duration::from_millis(1), &mut seats);
            assert_eq!(evening.view().moment, fold, "too soon after {moves} s");
        }
        evening.pass(due, &mut seats);
        let acted = evening.view().history.last();
        assert!(
            matches!(acted, Some(Event::Acted { seat: Seat::B, .. })),
            "after {moves} s: {acted:?}"
        );
        // Nothing moves then, and the flop follows as soon as today.
        assert_eq!(evening.due(&seats), Some(due + seconds(1.0)));
    }
}
