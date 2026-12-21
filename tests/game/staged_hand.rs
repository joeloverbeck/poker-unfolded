//! The answer key's staged hand, from the blinds to the last award.

use poker_unfolded::{Action, Choice, ClosedBy, Evening, Refusal, Seat};

use crate::support::{
    act, answer, call_for, cost, deciding, everything_readable, from_to, key_hand, view,
};

/// The key's hand with C, D and A calling and B checking: A's first flop decision.
fn on_the_flop() -> Evening {
    let mut evening = key_hand();
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Call);
    act(&mut evening, Seat::A, Action::Call);
    act(&mut evening, Seat::B, Action::Check);
    evening
}

/// The key's hand after A bets 20, B goes all-in to 30, C calls and D folds: A faces 10 more.
fn back_to_a() -> Evening {
    let mut evening = on_the_flop();
    act(&mut evening, Seat::A, Action::Bet { to: 20 });
    act(&mut evening, Seat::B, Action::Raise { to: 30 });
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Fold);
    evening
}

/// Key, "Turn order and amounts", first bullet. The key gives what each choice adds and
/// leaves; the closed choices are author-derived from "Betting decisions" in the rules.
#[test]
fn before_the_flop_each_deciding_member_sees_the_keys_choices() {
    let mut evening = key_hand();

    assert_eq!(deciding(&evening), Some(Seat::C));
    let choices = view(&evening, Seat::C).choices.unwrap();
    assert_eq!(choices.fold, cost(0, 0, 0, 100));
    assert_eq!(choices.call, call_for(cost(0, 2, 2, 98)));
    assert_eq!(
        choices.raise,
        from_to(cost(0, 4, 4, 96), cost(0, 100, 100, 0))
    );
    let to_match = ClosedBy::TargetToMatch {
        target: 2,
        already_in: 0,
    };
    assert_eq!(choices.check, Choice::Closed(to_match));
    let already_open = ClosedBy::RoundAlreadyOpen { target: 2 };
    assert_eq!(choices.bet, Choice::Closed(already_open));

    act(&mut evening, Seat::C, Action::Call);
    let choices = view(&evening, Seat::D).choices.unwrap();
    assert_eq!(choices.fold, cost(0, 0, 0, 200));
    assert_eq!(choices.call, call_for(cost(0, 2, 2, 198)));
    assert_eq!(
        choices.raise,
        from_to(cost(0, 4, 4, 196), cost(0, 200, 200, 0))
    );

    act(&mut evening, Seat::D, Action::Call);
    let choices = view(&evening, Seat::A).choices.unwrap();
    assert_eq!(choices.fold, cost(1, 0, 1, 199));
    assert_eq!(choices.call, call_for(cost(1, 1, 2, 198)));
    assert_eq!(
        choices.raise,
        from_to(cost(1, 3, 4, 196), cost(1, 199, 200, 0))
    );

    act(&mut evening, Seat::A, Action::Call);
    // "Posting does not consume B's option."
    assert_eq!(deciding(&evening), Some(Seat::B));
    let choices = view(&evening, Seat::B).choices.unwrap();
    assert_eq!(choices.fold, cost(2, 0, 2, 30));
    assert_eq!(choices.check, Choice::Offered(cost(2, 0, 2, 30)));
    assert_eq!(
        choices.raise,
        from_to(cost(2, 2, 4, 28), cost(2, 30, 32, 0))
    );
    let matched = ClosedBy::NothingToCall { target: 2 };
    assert_eq!(choices.call, Choice::Closed(matched));
}

/// Key, "Turn order and amounts", second and third bullets.
#[test]
fn on_the_flop_each_deciding_member_sees_the_keys_choices() {
    let mut evening = on_the_flop();

    assert_eq!(deciding(&evening), Some(Seat::A));
    let choices = view(&evening, Seat::A).choices.unwrap();
    assert_eq!(choices.fold, cost(0, 0, 0, 198));
    assert_eq!(choices.check, Choice::Offered(cost(0, 0, 0, 198)));
    assert_eq!(
        choices.bet,
        from_to(cost(0, 2, 2, 196), cost(0, 198, 198, 0))
    );
    let nothing_in = ClosedBy::NothingToCall { target: 0 };
    assert_eq!(choices.call, Choice::Closed(nothing_in));
    assert_eq!(choices.raise, Choice::Closed(ClosedBy::NothingToRaise));

    // "A full raise would require 40. B's raise of just 10 is permitted solely because it
    // exhausts the stack."
    act(&mut evening, Seat::A, Action::Bet { to: 20 });
    let choices = view(&evening, Seat::B).choices.unwrap();
    assert_eq!(choices.fold, cost(0, 0, 0, 30));
    assert_eq!(choices.call, call_for(cost(0, 20, 20, 10)));
    assert_eq!(
        choices.raise,
        from_to(cost(0, 30, 30, 0), cost(0, 30, 30, 0))
    );

    act(&mut evening, Seat::B, Action::Raise { to: 30 });
    let choices = view(&evening, Seat::C).choices.unwrap();
    assert_eq!(choices.fold, cost(0, 0, 0, 98));
    assert_eq!(choices.call, call_for(cost(0, 30, 30, 68)));
    assert_eq!(
        choices.raise,
        from_to(cost(0, 50, 50, 48), cost(0, 98, 98, 0))
    );

    act(&mut evening, Seat::C, Action::Call);
    let choices = view(&evening, Seat::D).choices.unwrap();
    assert_eq!(choices.fold, cost(0, 0, 0, 198));
    assert_eq!(choices.call, call_for(cost(0, 30, 30, 168)));
    assert_eq!(
        choices.raise,
        from_to(cost(0, 50, 50, 148), cost(0, 198, 198, 0))
    );
}

/// Key, "Turn order and amounts", third bullet: "Since only 10 of the required 20 has come
/// back around, A cannot raise, even though C can still respond."
#[test]
fn a_short_all_in_does_not_reopen_the_raise_of_a_member_who_has_acted() {
    let evening = back_to_a();

    let choices = view(&evening, Seat::A).choices.unwrap();
    assert_eq!(choices.fold, cost(20, 0, 20, 178));
    assert_eq!(choices.call, call_for(cost(20, 10, 30, 168)));
    let not_reopened = ClosedBy::NotReopened {
        risen_by: 10,
        full_increment: 20,
    };
    assert_eq!(choices.raise, Choice::Closed(not_reopened));
}

/// Key, "Turn order and amounts": the rejected raise to 50, and "An all-in would also be an
/// illegal raise". The key's third bullet lists what must stay intact: "A's turn, 178-stack
/// and 88 committed".
#[test]
fn refusals_checks_and_readings_leave_everything_as_it_was() {
    let mut evening = back_to_a();
    let before = everything_readable(&evening);

    let not_reopened = Refusal::ClosedAction(ClosedBy::NotReopened {
        risen_by: 10,
        full_increment: 20,
    });
    let already_open = Refusal::ClosedAction(ClosedBy::RoundAlreadyOpen { target: 30 });
    let not_theirs = Refusal::NotThisMembersDecision { deciding: Seat::A };
    let refused = [
        (Seat::A, Action::Raise { to: 50 }, not_reopened),
        // A's whole stack: 20 already in and 178 behind.
        (Seat::A, Action::Raise { to: 198 }, not_reopened),
        (Seat::A, Action::Bet { to: 198 }, already_open),
        (Seat::B, Action::Check, not_theirs),
        (Seat::C, Action::Raise { to: 50 }, not_theirs),
        (Seat::D, Action::Call, not_theirs),
    ];
    for (seat, action, refusal) in refused {
        let submission = answer(&evening, seat, action);
        assert_eq!(evening.check(submission), Err(refusal));
        assert_eq!(evening.submit(submission), Err(refusal));
        assert_eq!(everything_readable(&evening), before);
    }

    let call = answer(&evening, Seat::A, Action::Call);
    assert_eq!(evening.check(call), Ok(cost(20, 10, 30, 168)));
    assert_eq!(everything_readable(&evening), before);

    let after = view(&evening, Seat::A);
    assert_eq!(deciding(&evening), Some(Seat::A));
    assert_eq!(after.members[&Seat::A].stack, 178);
    assert_eq!(after.pot.total(), 88);
}

/// Key, "Turn order and amounts", third bullet: "after a valid call, repeating it cannot
/// subtract 10 again". The table gives 168 left and a pot of 98.
#[test]
fn the_same_call_sent_again_takes_no_chips() {
    let mut evening = back_to_a();
    let call = answer(&evening, Seat::A, Action::Call);
    assert_eq!(evening.submit(call), Ok(cost(20, 10, 30, 168)));

    let before = everything_readable(&evening);
    assert_eq!(evening.submit(call), Err(Refusal::NotThePendingDecision));
    assert_eq!(everything_readable(&evening), before);

    let after = view(&evening, Seat::A);
    assert_eq!(after.members[&Seat::A].stack, 168);
    assert_eq!(after.pot.total(), 98);
}

/// Key, "Turn order and amounts": A may bet 2–198 on the flop, and C facing 30 may raise to
/// 50–98. One chip outside either end is refused.
#[test]
fn an_amount_outside_the_offered_sizes_is_refused() {
    let mut evening = on_the_flop();
    let before = everything_readable(&evening);
    let too_little = answer(&evening, Seat::A, Action::Bet { to: 1 });
    let below = Refusal::BelowTheLeast { least: 2 };
    assert_eq!(evening.submit(too_little), Err(below));
    let too_much = answer(&evening, Seat::A, Action::Bet { to: 199 });
    let above = Refusal::AboveTheStack { most: 198 };
    assert_eq!(evening.submit(too_much), Err(above));
    assert_eq!(everything_readable(&evening), before);

    act(&mut evening, Seat::A, Action::Bet { to: 20 });
    act(&mut evening, Seat::B, Action::Raise { to: 30 });
    let before = everything_readable(&evening);
    let too_little = answer(&evening, Seat::C, Action::Raise { to: 49 });
    let below = Refusal::BelowTheLeast { least: 50 };
    assert_eq!(evening.submit(too_little), Err(below));
    let too_much = answer(&evening, Seat::C, Action::Raise { to: 99 });
    let above = Refusal::AboveTheStack { most: 98 };
    assert_eq!(evening.submit(too_much), Err(above));
    assert_eq!(everything_readable(&evening), before);
    let least = answer(&evening, Seat::C, Action::Raise { to: 50 });
    assert_eq!(evening.check(least), Ok(cost(0, 50, 50, 48)));
}
