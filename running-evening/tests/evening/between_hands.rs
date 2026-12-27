//! What the members do after a hand, as they said during it.
//!
//! Issue #87: "With any answer, a member may say what they mean to do after the hand: stay, top up
//! if below 200, or leave. Staying is the default. It takes effect after the settlement and shows
//! in their row. Only a member at zero must be asked, and may buy in again or go home."

use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Event, Seat, Seed, View};
use running_evening::{Afterwards, Answer, Asks, Doing, Reply, RunningEvening, WaitsFor};

use crate::support::{
    Means, Plays, Scripted, act, all_in, buy_in, calls, dealt, diagnostic_deal, evening, folds,
    let_them_talk, seconds, to, to_the_end, until, until_you,
};

/// The events since the last pot was awarded, each with when it came on show.
fn since_the_hand(shown: &[(Duration, View)]) -> Vec<(Duration, String)> {
    let since = shown.iter().filter_map(|(at, view)| {
        let what = match view.history.last()? {
            Event::ToppedUp { seat, amount } => format!("{seat:?} tops up by {amount}"),
            Event::Rebought { seat, amount } => format!("{seat:?} buys in for {amount}"),
            Event::Left { taken_away } => format!("left with {taken_away:?}"),
            _ => return None,
        };
        Some((*at, what))
    });
    since.collect()
}

/// When the last pot of the hand came on show.
fn settled_at(shown: &[(Duration, View)]) -> Duration {
    let awarded = shown.iter().rev();
    let mut awarded =
        awarded.filter(|(_, view)| matches!(view.history.last(), Some(Event::PotAwarded(_))));
    awarded.next().expect("the hand is over").0
}

/// Plays the first hand with members who say `means` with each answer. Where all of them only call
/// and check with the diagnostic deal, B wins 8 with three sixes: B has 206 and the others 198.
fn a_hand(
    mut evening: RunningEvening,
    you: Plays,
    plays: Plays,
    means: Means,
) -> (
    RunningEvening,
    Scripted,
    Duration,
    Vec<(Duration, String)>,
    Duration,
) {
    let mut seats = Scripted::new(4.0, plays);
    seats.means = means;
    let mut now = seconds(0.0);
    let shown = to_the_end(&mut evening, &mut seats, &mut now, you);
    let settled = settled_at(&shown);
    (evening, seats, now, since_the_hand(&shown), settled)
}

fn seated(evening: &RunningEvening) -> Vec<(Seat, u32)> {
    let members = evening.view().members.iter();
    members
        .map(|(seat, member)| (*seat, member.stack))
        .collect()
}

/// What each member said comes about once the end of the hand has been on show for its two
/// seconds: top-ups at once, and whoever goes home shows as going home and leaves once the talk
/// after the hand has ended. B has more than 200 and tops up nothing.
#[test]
fn what_members_said_comes_about_after_the_settlement() {
    let (mut evening, mut seats, mut now, since, settled) =
        a_hand(dealt(diagnostic_deal()), calls, calls, |view| {
            match view.seat {
                Seat::D => Some(Afterwards::Leave),
                _ => Some(Afterwards::TopUp),
            }
        });
    assert_eq!(
        since,
        [(settled + seconds(2.0), "C tops up by 2".to_owned())]
    );
    assert_eq!(evening.waits_for(), WaitsFor::Deal);
    assert_eq!(evening.standings()[&Seat::D].doing, Doing::GoingHome);
    assert!(evening.view().members.contains_key(&Seat::D));
    let_them_talk(&mut evening, &mut seats, &mut now);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.view().members.contains_key(&Seat::D)
    });
    let expected = [(Seat::A, 198), (Seat::B, 206), (Seat::C, 200)];
    assert_eq!(seated(&evening), expected);
    // Nobody was at zero, so nobody was asked anything after the hand.
    let asked = seats.asked.iter();
    let after = asked.filter(|it| matches!(it.asks, Asks::BuyInOrLeave { .. }));
    assert_eq!(after.count(), 0);
}

/// "Staying is the default."
#[test]
fn a_member_who_says_nothing_stays() {
    let (evening, _, _, since, _) = a_hand(dealt(diagnostic_deal()), calls, calls, |_| None);
    assert_eq!(since, []);
    let expected = [
        (Seat::A, 198),
        (Seat::B, 206),
        (Seat::C, 198),
        (Seat::D, 198),
    ];
    assert_eq!(seated(&evening), expected);
}

/// Said before the flop and not repeated, it still holds. Said otherwise later, that counts.
#[test]
fn what_a_member_said_last_holds() {
    let leaves_before_the_flop: Means = |view| match (view.seat, view.board.len()) {
        (Seat::C | Seat::D, 0) => Some(Afterwards::Leave),
        (Seat::C, 4) => Some(Afterwards::Stay),
        _ => None,
    };
    let (mut evening, mut seats, mut now, _, _) = a_hand(
        dealt(diagnostic_deal()),
        calls,
        calls,
        leaves_before_the_flop,
    );
    assert_eq!(evening.standings()[&Seat::D].doing, Doing::GoingHome);
    assert_eq!(evening.standings()[&Seat::C].doing, Doing::Staying);
    let_them_talk(&mut evening, &mut seats, &mut now);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.view().members.contains_key(&Seat::D)
    });
    assert!(evening.view().members.contains_key(&Seat::C));
    assert_eq!(
        evening.standings()[&Seat::D].doing,
        Doing::Left { after_hand: 1 }
    );
    assert_eq!(evening.standings()[&Seat::D].account.taken_away, Some(198));
}

/// It was said of one hand, so the next begins without it.
#[test]
fn what_a_member_said_is_for_one_hand() {
    let (mut evening, mut seats, mut now, since, _) =
        a_hand(dealt(diagnostic_deal()), calls, calls, |view| {
            (view.seat == Seat::C && view.moment.hand == 1).then_some(Afterwards::TopUp)
        });
    let since: Vec<_> = since.into_iter().map(|(_, what)| what).collect();
    assert_eq!(since, ["C tops up by 2"]);
    assert!(evening.deal(1, Seed::recorded(1)));
    let shown = to_the_end(&mut evening, &mut seats, &mut now, calls);
    assert_eq!(since_the_hand(&shown), []);
    let c = evening.view().members[&Seat::C].stack;
    assert_eq!(c, 198, "this deck lets C top up again");
}

/// An answer that does not count says nothing either.
#[test]
fn a_refused_answer_says_nothing_about_afterwards() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, folds);
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        !seats.asked.is_empty()
    });
    // C owes 2 and cannot check.
    let refused = Answer {
        afterwards: Some(Afterwards::Leave),
        ..to(seats.last(), Reply::Act(Action::Check))
    };
    assert_eq!(refused.seat, Seat::C);
    seats.coming.insert(0, (now, refused));
    until_you(&mut evening, &mut seats, &mut now);
    act(&mut evening, folds);
    until_you(&mut evening, &mut seats, &mut now);
    assert_eq!(seats.refused.len(), 1);
    assert_eq!(evening.waits_for(), WaitsFor::Deal);
    assert!(evening.view().members.contains_key(&Seat::C));
}

/// Everybody goes all-in and B wins the 800. C said to top up, which needs chips, so C is asked.
/// D said to leave, and leaves without any.
#[test]
fn at_zero_only_a_member_who_leaves_anyway_is_not_asked() {
    let (mut evening, mut seats, mut now, since, settled) =
        a_hand(dealt(diagnostic_deal()), all_in, calls, |view| {
            match view.seat {
                Seat::B => None,
                Seat::C => Some(Afterwards::TopUp),
                _ => Some(Afterwards::Leave),
            }
        });
    let asked = seats.asked.iter();
    let after = asked.filter(|it| matches!(it.asks, Asks::BuyInOrLeave { .. }));
    let after: Vec<_> = after.map(|it| it.seat).collect();
    assert_eq!(after, [Seat::C]);
    assert_eq!(evening.standings()[&Seat::D].doing, Doing::GoingHome);
    // C is asked once settlement has stood and D is marked going home, and takes four seconds.
    assert_eq!(
        since,
        [(settled + seconds(6.0), "C buys in for 200".to_owned())]
    );
    assert_eq!(evening.waits_for(), WaitsFor::YourBuyIn);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.view().members.contains_key(&Seat::D)
    });
    assert_eq!(evening.standings()[&Seat::D].account.taken_away, Some(0));
}

/// Two departures after one hand, C's and D's, as in the worked answers' "Button movement": "If C
/// and D leave, B had the most recent big blind and takes the button and small blind, A the big
/// blind. [...] B acts first preflop and the other way round after the flop."
#[test]
fn two_can_leave_after_one_hand() {
    let (mut evening, mut seats, mut now, _, _) =
        a_hand(dealt(diagnostic_deal()), calls, calls, |view| {
            (view.seat > Seat::B).then_some(Afterwards::Leave)
        });
    assert_eq!(evening.standings()[&Seat::C].doing, Doing::GoingHome);
    assert_eq!(evening.standings()[&Seat::D].doing, Doing::GoingHome);
    assert!(evening.deal(1, Seed::recorded(1)));
    assert_eq!(evening.standings()[&Seat::C].account.taken_away, Some(198));
    assert_eq!(evening.standings()[&Seat::D].account.taken_away, Some(198));
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().decision.is_some()
    });
    let view = evening.view();
    assert_eq!(view.button, Seat::B);
    assert_eq!(view.small_blind, Some(Seat::B));
    assert_eq!(view.big_blind, Some(Seat::A));
    assert_eq!(view.decision.map(|it| it.seat), Some(Seat::B));
    let expected = [(Seat::A, 196), (Seat::B, 205)];
    assert_eq!(seated(&evening), expected);
    until_you(&mut evening, &mut seats, &mut now);
    act(&mut evening, calls);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().board.len() == 3
    });
    assert_eq!(evening.view().decision.map(|it| it.seat), Some(Seat::A));
}

/// The same case with one departure. "If B leaves, C is due the big blind, B's former seat is the
/// missing small blind and A holds the button."; "If A leaves instead" is not for the owner's seat
/// here, as the evening ends then.
#[test]
fn a_small_blind_at_an_empty_seat_is_not_posted() {
    let (mut evening, mut seats, mut now, _, _) =
        a_hand(dealt(diagnostic_deal()), calls, calls, |view| {
            (view.seat == Seat::B).then_some(Afterwards::Leave)
        });
    assert!(evening.deal(1, Seed::recorded(1)));
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().decision.is_some()
    });
    let view = evening.view();
    let places = (view.button, view.small_blind, view.big_blind);
    assert_eq!(places, (Seat::A, None, Some(Seat::C)));
    assert_eq!(view.history.len(), 1, "one blind is posted");
    // D is the first after the big blind.
    assert_eq!(view.decision.map(|it| it.seat), Some(Seat::D));
}

/// One leaves while another is at zero and still thinks. With the diagnostic deal B wins A's and
/// C's 200. D has folded and said to leave.
#[test]
fn one_leaves_while_another_is_at_zero() {
    let (mut evening, mut seats, mut now, _, _) = a_hand(
        dealt(diagnostic_deal()),
        all_in,
        |view| match (view.seat, &view.choices) {
            (Seat::D, Some(_)) => folds(view),
            (Seat::C, None) => Reply::BetweenHands(BetweenHands::Leave),
            _ => calls(view),
        },
        |view| (view.seat == Seat::D).then_some(Afterwards::Leave),
    );
    assert_eq!(evening.standings()[&Seat::C].doing, Doing::GoingHome);
    assert_eq!(evening.standings()[&Seat::D].doing, Doing::GoingHome);
    assert_eq!(evening.waits_for(), WaitsFor::YourBuyIn);
    buy_in(&mut evening, &mut seats, &mut now);
    assert!(evening.deal(1, Seed::recorded(1)));
    assert_eq!(evening.standings()[&Seat::D].account.taken_away, Some(200));
    assert_eq!(evening.standings()[&Seat::C].account.taken_away, Some(0));
    assert_eq!(seated(&evening), [(Seat::A, 200), (Seat::B, 600)]);
}

/// Nothing comes about while the evening is held, and all of it afterwards.
#[test]
fn a_held_evening_lets_nobody_leave() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, folds);
    seats.means = |view| (view.seat == Seat::C).then_some(Afterwards::Leave);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    act(&mut evening, folds);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().settlement.is_some()
    });
    evening.hold(true);
    evening.pass(now + seconds(60.0), &mut seats);
    assert!(evening.view().members.contains_key(&Seat::C));
    assert_eq!(evening.standings()[&Seat::C].doing, Doing::Staying);
    evening.hold(false);
    now += seconds(60.0);
    evening.pass(now, &mut seats);
    assert_eq!(evening.standings()[&Seat::C].doing, Doing::GoingHome);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.view().members.contains_key(&Seat::C)
    });
    assert_eq!(evening.choose(1, BetweenHands::Leave), Ok(199));
    assert_eq!(
        evening.choose(1, BetweenHands::Leave),
        Err(poker_unfolded::Refusal::EveningOver)
    );
}
