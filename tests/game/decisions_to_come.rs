//! Who still has a decision in the betting round, with their rights as things stand, and where
//! the betting would stand after each choice of the deciding member.

use poker_unfolded::{
    Action, Betting, BettingRound, Call, Choice, ClosedBy, Cost, Evening, Event, Moment, Preview,
    Refusal, Seat, Sizes, Submission,
};

use crate::evenings::four_members;
use crate::support::{
    act, answer, cost, everything_readable, from_to, key_hand, view, view_after, views,
};

/// What an offered call adds and leaves.
fn call_cost(call: &Choice<Call>) -> Option<Cost> {
    match call {
        Choice::Offered(call) => Some(call.cost),
        Choice::Closed(_) => None,
    }
}

/// The key's hand on the flop, after A bets 20 and B goes all-in to 30: C's decision.
fn bram_all_in_on_the_flop() -> Evening {
    let mut evening = key_hand();
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Call);
    act(&mut evening, Seat::A, Action::Call);
    act(&mut evening, Seat::B, Action::Check);
    act(&mut evening, Seat::A, Action::Bet { to: 20 });
    act(&mut evening, Seat::B, Action::Raise { to: 30 });
    evening
}

/// Where the betting stands, as every member's view has it.
fn betting(evening: &Evening) -> Betting {
    let all: Vec<_> = views(evening)
        .into_iter()
        .map(|view| view.betting)
        .collect();
    assert!(all.iter().all(|betting| *betting == all[0]), "{all:?}");
    all[0].clone().expect("the hand is being played")
}

/// Each member with a decision to come, and whether and how far they could raise.
fn raising(betting: &Betting) -> Vec<(Seat, Choice<Sizes>)> {
    let Betting::Decisions(outstanding) = betting else {
        panic!("nobody has a decision: {betting:?}");
    };
    let rights = outstanding.iter();
    rights.map(|it| (it.seat, it.choices.raise)).collect()
}

/// What `action` of the member at `seat` would lead to. It must change nothing.
fn preview(evening: &Evening, seat: Seat, action: Action) -> Result<Preview, Refusal> {
    let before = views(evening);
    let preview = evening.preview(answer(evening, seat, action));
    assert_eq!(views(evening), before, "a preview changes nothing");
    preview
}

fn not_reopened(risen_by: u32) -> Choice<Sizes> {
    Choice::Closed(ClosedBy::NotReopened {
        risen_by,
        full_increment: 20,
    })
}

/// Key, "Turn order and amounts", third bullet: "C may fold, call 30 (68 left), or raise to
/// 50–98 [...] D likewise has 198 behind and can fold, call 30 or raise to 50–198. After D folds,
/// A faces a total of 30 against the 20 A already put in. A may call 10 more [...] A cannot
/// raise [...] Folded D and all-in B have no action. The flop closes when A calls."
#[test]
fn after_bram_raises_to_30_calla_and_dorn_can_raise_and_you_can_only_call_or_fold() {
    let mut evening = bram_all_in_on_the_flop();
    let calla = from_to(cost(0, 50, 50, 48), cost(0, 98, 98, 0));
    let dorn = from_to(cost(0, 50, 50, 148), cost(0, 198, 198, 0));
    assert_eq!(
        raising(&betting(&evening)),
        [
            (Seat::C, calla),
            (Seat::D, dorn),
            (Seat::A, not_reopened(10))
        ]
    );

    // `house-rules.md`, "Raise": "with a target of 30 [...] raising by 20 means raising to 50".
    let raised = preview(&evening, Seat::C, Action::Raise { to: 50 }).unwrap();
    assert_eq!(raised.raises_target_by, Some(20));
    // Calla's call leaves Dorn and A, as A waits.
    let called = preview(&evening, Seat::C, Action::Call).unwrap();
    assert_eq!(called.raises_target_by, None);
    act(&mut evening, Seat::C, Action::Call);
    assert_eq!(called.betting, betting(&evening));
    assert_eq!(
        raising(&betting(&evening)),
        [(Seat::D, dorn), (Seat::A, not_reopened(10))]
    );
    let Betting::Decisions(outstanding) = betting(&evening) else {
        unreachable!()
    };
    let yours = &outstanding[1].choices;
    assert_eq!(yours.fold, cost(20, 0, 20, 178));
    assert_eq!(call_cost(&yours.call), Some(cost(20, 10, 30, 168)));

    act(&mut evening, Seat::D, Action::Fold);
    assert_eq!(raising(&betting(&evening)), [(Seat::A, not_reopened(10))]);

    // A raise to 50 is refused before and after; a call closes the flop.
    let raise = preview(&evening, Seat::A, Action::Raise { to: 50 });
    let closed = ClosedBy::NotReopened {
        risen_by: 10,
        full_increment: 20,
    };
    assert_eq!(raise, Err(Refusal::ClosedAction(closed)));
    let turn = Betting::RoundOver {
        next: BettingRound::Turn,
    };
    // Key, "If A folds instead": "no further betting decision is needed. Deal K♦ and then 6♠
    // and reveal B and C together."
    let fold = preview(&evening, Seat::A, Action::Fold).unwrap();
    assert_eq!(fold.betting, Betting::Over);
    let call = preview(&evening, Seat::A, Action::Call).unwrap();
    assert_eq!(call.cost, cost(20, 10, 30, 168));
    assert_eq!(call.betting, turn);
    act(&mut evening, Seat::A, Action::Call);
    let flop_called = view(&evening, Seat::A).history.len() - 1;
    let readable = everything_readable(&evening);
    let at_the_call = readable
        .iter()
        .filter(|view| view.moment.position == flop_called);
    for view in at_the_call {
        assert_eq!(view.betting, Some(turn.clone()), "{:?}", view.seat);
    }
}

/// Key, "Turn order and amounts", last bullet: "A can check, fold or open for 2–168 while C can
/// respond. The 80 bet leaves A 88. C has only 68 and may call all-in for 68 or fold, with no
/// raise available [...] Nobody has an outstanding response."
///
/// Against 20, author-derived from "Betting decisions" in the rules: the opening of 20 sets the
/// full increment to 20, so C may raise to 40, the target plus the full increment, up to 68.
#[test]
fn on_the_turn_calla_can_raise_against_20_but_only_call_all_in_or_fold_against_80() {
    let mut evening = bram_all_in_on_the_flop();
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Call);

    let Betting::Decisions(outstanding) = betting(&evening) else {
        panic!("A decides on the turn")
    };
    let seats: Vec<Seat> = outstanding.iter().map(|it| it.seat).collect();
    assert_eq!(seats, [Seat::A, Seat::C]);
    let open = from_to(cost(0, 2, 2, 166), cost(0, 168, 168, 0));
    assert_eq!(outstanding[0].choices.bet, open);

    let twenty = preview(&evening, Seat::A, Action::Bet { to: 20 }).unwrap();
    let calla = from_to(cost(0, 40, 40, 28), cost(0, 68, 68, 0));
    assert_eq!(raising(&twenty.betting), [(Seat::C, calla)]);

    let eighty = preview(&evening, Seat::A, Action::Bet { to: 80 }).unwrap();
    let within = ClosedBy::StackWithinTarget {
        whole_stack_to: 68,
        target: 80,
    };
    assert_eq!(
        raising(&eighty.betting),
        [(Seat::C, Choice::Closed(within))]
    );
    let Betting::Decisions(answer_to_80) = &eighty.betting else {
        unreachable!()
    };
    let call = call_cost(&answer_to_80[0].choices.call);
    assert_eq!(call, Some(cost(0, 68, 68, 0)));

    // A check leaves Calla free to open; a fold leaves nobody to bet.
    let check = preview(&evening, Seat::A, Action::Check).unwrap();
    let Betting::Decisions(after_check) = &check.betting else {
        panic!("Calla decides after a check")
    };
    let calla_opens = from_to(cost(0, 2, 2, 66), cost(0, 68, 68, 0));
    assert_eq!(after_check[0].choices.bet, calla_opens);
    let fold = preview(&evening, Seat::A, Action::Fold).unwrap();
    assert_eq!(fold.betting, Betting::Over);

    // The preview was what the bet then gives.
    act(&mut evening, Seat::A, Action::Bet { to: 80 });
    assert_eq!(betting(&evening), eighty.betting);
    let called = preview(&evening, Seat::C, Action::Call).unwrap();
    assert_eq!(called.betting, Betting::Over);
    act(&mut evening, Seat::C, Action::Call);
    let settled = view(&evening, Seat::A);
    assert!(settled.settlement.is_some());
    assert_eq!(settled.betting, None);
}

/// Every member reads the same answer at every moment of the key's hand.
#[test]
fn every_member_reads_the_same_betting_at_every_moment() {
    let mut evening = bram_all_in_on_the_flop();
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Call);
    act(&mut evening, Seat::A, Action::Bet { to: 80 });
    act(&mut evening, Seat::C, Action::Call);
    let readable = everything_readable(&evening);
    for view in &readable {
        let others = readable.iter().filter(|other| other.moment == view.moment);
        for other in others {
            assert_eq!(other.betting, view.betting, "{:?}", view.moment);
        }
        // The pending decision is the first of the list.
        let first = match &view.betting {
            Some(Betting::Decisions(outstanding)) => outstanding.first().map(|it| it.seat),
            _ => None,
        };
        assert_eq!(first, view.decision.map(|decision| decision.seat));
    }
    // Before the blinds nobody has a decision, and the hand starts with Calla's.
    assert_eq!(readable[0].betting, None);
}

/// The key's fresh round of "Cumulative increases" (100, 30, 100 and 40 behind, 2 each in
/// before the flop): "A faces 20 more since acting, a full original increment. A may fold, call
/// 20 [...] or raise to 60–100 [...] If A calls, C owes 10, can call for 10 (40 total, 60 left)
/// or fold, and may not raise." With 39 for D: "A owes 19 and has no raise; C owes 9 after A
/// calls."
#[test]
fn several_short_all_ins_reopen_your_raise_and_leave_callas_closed_before_and_after_you_call() {
    for (d, a_raises, a_owes, c_owes) in [
        (
            42,
            from_to(cost(20, 40, 60, 40), cost(20, 80, 100, 0)),
            20,
            10,
        ),
        (41, not_reopened(19), 19, 9),
    ] {
        let mut evening = four_members(Seat::A, [102, 32, 102, d]);
        for (seat, action) in [
            (Seat::C, Action::Call),
            (Seat::D, Action::Call),
            (Seat::A, Action::Call),
            (Seat::B, Action::Check),
            (Seat::A, Action::Bet { to: 20 }),
            (Seat::B, Action::Raise { to: 30 }),
            (Seat::C, Action::Call),
            (Seat::D, Action::Raise { to: d - 2 }),
        ] {
            act(&mut evening, seat, action);
        }
        let calla_closed = not_reopened(c_owes);
        assert_eq!(
            raising(&betting(&evening)),
            [(Seat::A, a_raises), (Seat::C, calla_closed)]
        );

        let call = preview(&evening, Seat::A, Action::Call).unwrap();
        assert_eq!(call.cost, cost(20, a_owes, 20 + a_owes, 80 - a_owes));
        assert_eq!(raising(&call.betting), [(Seat::C, calla_closed)]);
        let Betting::Decisions(after) = &call.betting else {
            unreachable!()
        };
        let calla_calls = cost(30, c_owes, 30 + c_owes, 70 - c_owes);
        assert_eq!(call_cost(&after[0].choices.call), Some(calla_calls));

        act(&mut evening, Seat::A, Action::Call);
        assert_eq!(betting(&evening), call.betting);
    }
}

/// Author-derived from "Betting decisions" in the rules and the documentation of
/// `WholeStackCall::can_still_add`. With 20, 20, 2 and 20 and the button at D, C's call of 2 is
/// the whole stack. D and A can still add to C's pot. The big blind B has the 2 already, so
/// adds nothing to it, yet still has a decision: "A big blind whose wager still matches the
/// preflop price has this option". Once D and A fold, B is the only funded member and "If only
/// one funded contestant remains [...] no further raise or bet": B is asked nothing.
#[test]
fn a_member_can_have_a_decision_without_adding_to_a_short_callers_pot() {
    let mut evening = four_members(Seat::A, [20, 20, 2, 20]);
    let choices = view(&evening, Seat::C).choices.unwrap();
    let Choice::Offered(call) = choices.call else {
        panic!("C can call")
    };
    let all_in = call.whole_stack.expect("the call takes C's whole stack");
    assert_eq!(all_in.can_still_add, [Seat::D, Seat::A]);

    let called = preview(&evening, Seat::C, Action::Call).unwrap();
    let Betting::Decisions(outstanding) = &called.betting else {
        panic!("others decide after C")
    };
    let seats: Vec<Seat> = outstanding.iter().map(|it| it.seat).collect();
    assert_eq!(seats, [Seat::D, Seat::A, Seat::B]);

    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Fold);
    let fold = preview(&evening, Seat::A, Action::Fold).unwrap();
    assert_eq!(fold.betting, Betting::Over);
    act(&mut evening, Seat::A, Action::Fold);
    let folded = Event::Acted {
        seat: Seat::A,
        action: Action::Fold,
        cost: cost(1, 0, 1, 19),
    };
    let after = view_after(&evening, Seat::B, &folded);
    assert_eq!(after.decision, None);
    assert_eq!(after.betting, Some(Betting::Over));
}

/// Author-derived from "Betting decisions": when everyone else folds to the big blind, B
/// takes the chips at once.
#[test]
fn a_fold_that_leaves_one_member_ends_the_betting_without_a_response() {
    let evening = key_hand();
    let mut evening = evening;
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Fold);
    let fold = preview(&evening, Seat::A, Action::Fold).unwrap();
    assert_eq!(fold.betting, Betting::Uncontested { seat: Seat::B });
    let call = preview(&evening, Seat::A, Action::Call).unwrap();
    assert_eq!(raising(&call.betting).len(), 1, "B keeps the option");
}

/// Issue #40: an earlier moment, revisited after the hand, tells only what was known then,
/// "including #29's Help, costs, dangers and rights as they were then". The expected values are
/// the key's, as above: on the turn Calla can raise to 40–68 against a bet of 20, and against 80
/// she can only call all-in for 68 or fold. At 88 A's raise to 50 is closed: "only 10 of the
/// required 20 has come back around". Each decision is long answered when it is asked about.
#[test]
fn an_answered_decision_previews_as_it_did_then() {
    let mut evening = bram_all_in_on_the_flop();
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Fold);
    let at_88 = answer(&evening, Seat::A, Action::Call);
    act(&mut evening, Seat::A, Action::Call);
    let on_the_turn = |to| answer(&evening, Seat::A, Action::Bet { to });
    let then = [on_the_turn(20), on_the_turn(80)].map(|bet| {
        let preview = preview(&evening, Seat::A, bet.action);
        (bet, preview.expect("the bet is legal"))
    });
    act(&mut evening, Seat::A, Action::Bet { to: 80 });
    act(&mut evening, Seat::C, Action::Call);
    assert!(
        view(&evening, Seat::A).settlement.is_some(),
        "the hand is over"
    );

    let before = views(&evening);
    for (bet, preview) in &then {
        assert_eq!(evening.preview_at(*bet).as_ref(), Ok(preview));
    }
    let twenty = evening.preview_at(then[0].0).expect("legal then");
    let calla = from_to(cost(0, 40, 40, 28), cost(0, 68, 68, 0));
    assert_eq!(raising(&twenty.betting), [(Seat::C, calla)]);
    let raise = Submission {
        action: Action::Raise { to: 50 },
        ..at_88
    };
    let closed = ClosedBy::NotReopened {
        risen_by: 10,
        full_increment: 20,
    };
    assert_eq!(
        evening.preview_at(raise),
        Err(Refusal::ClosedAction(closed))
    );
    let call = evening.preview_at(at_88).expect("the call was legal");
    assert_eq!(call.cost, cost(20, 10, 30, 168));

    // Nobody else had that decision, and a moment without one has nothing to preview.
    let calla = Submission {
        seat: Seat::C,
        ..at_88
    };
    let deciding = Refusal::NotThisMembersDecision { deciding: Seat::A };
    assert_eq!(evening.preview_at(calla), Err(deciding));
    let none = Submission {
        decision: Moment {
            position: at_88.decision.position + 1,
            ..at_88.decision
        },
        ..at_88
    };
    let none = evening.preview_at(none);
    assert_eq!(none, Err(Refusal::NotThePendingDecision));
    assert_eq!(views(&evening), before, "a preview changes nothing");
}
