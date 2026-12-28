//! Looking back at earlier moments of the hand, after it is over, and only at what A knew then.

use poker_unfolded::{Action, Moment, Refusal, Seat};
use staged_hand::{Next, StagedHand};

use super::support::{at_your_decision, cost, go_on, stacks, submit, to_your_decision};

/// Key, "If A folds instead": "Revisiting the flop decision, the moment just after folding or
/// the river before reveal uses the facts and statuses from that moment". Every earlier moment
/// looks as it looked when it was on show, also once the cards are shown and the pot awarded.
#[test]
fn an_earlier_moment_looks_as_it_did_then() {
    let mut hand = at_your_decision();
    let mut seen = vec![hand.view().clone()];
    let keep = |hand: &mut StagedHand, seen: &mut Vec<_>| {
        while hand.next() == Next::Continue {
            hand.go_on();
            seen.push(hand.view().clone());
        }
    };
    submit(&mut hand, Action::Call).expect("a call");
    seen.push(hand.view().clone());
    keep(&mut hand, &mut seen);
    submit(&mut hand, Action::Bet { to: 20 }).expect("a bet");
    seen.push(hand.view().clone());
    keep(&mut hand, &mut seen);
    submit(&mut hand, Action::Fold).expect("a fold");
    seen.push(hand.view().clone());
    keep(&mut hand, &mut seen);
    assert_eq!(hand.next(), Next::HandOver);
    // Key: Bram wins the 88, and A keeps 178.
    assert_eq!(stacks(hand.view()), [178, 88, 68, 198]);

    for then in &seen {
        assert_eq!(hand.view_then(then.moment).as_ref(), Some(then));
    }
    let opening = Moment {
        position: 0,
        ..hand.view().moment
    };
    let start = hand.view_then(opening).expect("the start of the hand");
    assert_eq!(
        stacks(&start),
        [200, 32, 100, 200],
        "the key's opening stacks"
    );
    assert_eq!(start.private_cards, None, "no cards before the blinds");
}

/// Nothing later than the moment on show, even where the game has already reached it: after A's
/// call at 88 the turn is dealt before anyone has continued to it.
#[test]
fn nothing_later_than_the_moment_on_show() {
    let mut hand = at_your_decision();
    submit(&mut hand, Action::Call).expect("a call");
    go_on(&mut hand);
    submit(&mut hand, Action::Bet { to: 20 }).expect("a bet");
    go_on(&mut hand);
    submit(&mut hand, Action::Call).expect("the call at 88");
    let shown = hand.view().moment;
    let next = Moment {
        position: shown.position + 1,
        ..shown
    };
    assert_eq!(hand.view_then(next), None, "the turn is not on show yet");
    let another_hand = Moment { hand: 2, ..shown };
    assert_eq!(hand.view_then(another_hand), None);
}

/// Key, "Turn order and amounts": at 88 "A may call 10 more, leaving 168, or fold. [...] A
/// cannot raise". Once the hand is over nothing can be asked of that decision, and its moment is
/// still the one it was.
#[test]
fn an_answered_decision_is_past_and_its_moment_stays() {
    let mut hand = at_your_decision();
    submit(&mut hand, Action::Call).expect("a call");
    to_your_decision(&mut hand);
    submit(&mut hand, Action::Bet { to: 20 }).expect("a bet");
    to_your_decision(&mut hand);
    let at_88 = hand.view().decision.expect("A decides at 88").moment;
    let call = hand.preview(at_88, Action::Call).expect("a call");
    assert_eq!(call.cost, cost(20, 10, 30, 168));
    submit(&mut hand, Action::Fold).expect("a fold");
    go_on(&mut hand);
    assert_eq!(hand.next(), Next::HandOver);

    assert_eq!(
        hand.preview(at_88, Action::Call),
        Err(Refusal::BetweenHands)
    );
    let bram = hand.view_then(at_88).expect("the moment at 88").members[&Seat::B].stack;
    assert_eq!(bram, 0, "Bram is all-in then, whatever he won later");
}
