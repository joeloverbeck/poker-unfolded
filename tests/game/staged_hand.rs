//! The answer key's staged hand, from the blinds to the last award.

use std::collections::BTreeMap;

use poker_unfolded::{
    Action, Award, AwardReason, AwardedPot, BettingRound, BetweenHands, Blinds, Call, Category,
    Choice, ClosedBy, Comparison, Difference, Evening, Event, Member, Moment, Pot, PotName,
    PotTotal, Refusal, Seat, Settlement, StagedDeal, StagedTable, StagingError, Status,
    TargetSetter, Unmatched, View, Wager, WholeStackCall,
};

use crate::evenings::{between_hands, deal_to, four_members, next_hand, stacks};
use crate::key_hands::{KEY_RETURN, key_main_pot, key_side_pot};
use crate::support::{
    SEATS, act, answer, assert_closes, best_five, by_seat, call_down, call_for, cards, cost,
    deciding, everything_readable, from_to, key_deal, key_hand, key_table, table_of, view,
    view_after,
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

/// The key's hand after A calls 10 and K♦ arrives: A's turn decision.
fn on_the_turn() -> Evening {
    let mut evening = back_to_a();
    act(&mut evening, Seat::A, Action::Call);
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
    // The key's row "Flop, A bets | 20 | 20 | 178": A's commitment is 20 and 178 chips stay
    // behind. Author-derived from that row: what B answers is that bet, with a total of 20,
    // and it is not all-in.
    let facing = view(&evening, Seat::B);
    let bet_of_20 = TargetSetter {
        seat: Seat::A,
        by: Wager::Bet,
        total: 20,
        all_in: false,
    };
    assert_eq!(facing.target, 20);
    assert_eq!(facing.target_set_by, Some(bet_of_20));
    let choices = facing.choices.unwrap();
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

/// Key, "Complete diagnostic deal": D has the button, A the small blind and B the big blind,
/// with stacks 200, 32, 100, 200. Key, "Turn order and amounts": the pot is 1, then 3.
/// Author-derived from "The button and deal" in the rules: the blinds are 1 and 2, and both
/// are posted before any private card is seen.
#[test]
fn a_staged_hand_posts_the_blinds_and_then_deals_the_private_cards() {
    let evening = key_hand();
    let now = view(&evening, Seat::A).moment;
    assert_eq!(now.hand, 1);

    let [before, small, big] = [0, 1, 2].map(|position| {
        let moment = Moment { position, ..now };
        evening.view_at(Seat::A, moment).unwrap()
    });
    let stacks = |view: &View| view.members.values().map(|m| m.stack).collect::<Vec<_>>();
    assert_eq!(stacks(&before), [200, 32, 100, 200]);
    assert_eq!((before.small_blind, before.big_blind), (None, None));
    assert_eq!(before.pot.total(), 0);

    assert_eq!(stacks(&small), [199, 32, 100, 200]);
    assert_eq!((small.small_blind, small.big_blind), (Some(Seat::A), None));
    assert_eq!(small.pot.total(), 1);

    assert_eq!(stacks(&big), [199, 30, 100, 200]);
    assert_eq!(big.big_blind, Some(Seat::B));
    assert_eq!(big.pot.total(), 3);

    for undealt in [before, small] {
        assert_eq!(undealt.private_cards, None);
        assert!(undealt.members.values().all(|m| !m.holds_concealed_cards));
        assert_eq!(undealt.decision, None);
    }
    assert_eq!(big.private_cards, Some(cards("A♣ 9♦")));
    assert!(big.members.values().all(|m| m.holds_concealed_cards));

    assert_eq!(big, view(&evening, Seat::A));
    assert_eq!(big.button, Seat::D);
    assert_eq!(big.blinds, Blinds { small: 1, big: 2 });
    assert_eq!(big.round, BettingRound::BeforeTheFlop);
    assert_eq!(big.board, []);
    let names: Vec<&str> = big.members.values().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["Member A", "Member B", "Member C", "Member D"]);
}

/// The table the owner selected shows A's flop decision. Key, "Turn order and amounts": the
/// pot is 8 before the flop and 88 now, and the stacks are 178, 0, 68 and 198. A hand's
/// contributions are each member's 2 before the flop and their commitment on it.
#[test]
fn the_view_carries_what_the_selected_table_shows() {
    let evening = back_to_a();
    let view = view(&evening, Seat::A);

    let pot = PotTotal {
        earlier_rounds: 8,
        this_round: 80,
    };
    assert_eq!(view.pot, pot);
    // Author-derived from "Ending the hand" in the rules: B's all-in stake caps the main pot
    // at 32 each, and A can still call, so nothing is a side pot yet.
    let main_pot = Pot {
        name: PotName::Main,
        amount: 88,
        contributions: BTreeMap::from([(Seat::A, 22), (Seat::B, 32), (Seat::C, 32), (Seat::D, 2)]),
        eligible: vec![Seat::A, Seat::B, Seat::C],
    };
    assert_eq!(view.pots, [main_pot]);
    assert_eq!(view.unmatched, None);
    assert_eq!(view.target, 30);
    assert_eq!(view.full_increment, 20);
    let all_in_to_30 = TargetSetter {
        seat: Seat::B,
        by: Wager::Raise,
        total: 30,
        all_in: true,
    };
    assert_eq!(view.target_set_by, Some(all_in_to_30));

    let place = |seat| {
        let m: &Member = &view.members[&seat];
        (
            m.stack,
            m.commitment,
            m.contribution,
            m.status,
            m.holds_concealed_cards,
        )
    };
    assert_eq!(place(Seat::A), (178, 20, 22, Status::In, true));
    assert_eq!(place(Seat::B), (0, 30, 32, Status::AllIn, true));
    assert_eq!(place(Seat::C), (68, 30, 32, Status::In, true));
    assert_eq!(place(Seat::D), (198, 0, 2, Status::Folded, false));
    assert_eq!(view.button, Seat::D);
    assert_eq!(view.round, BettingRound::Flop);
    assert_eq!(view.board, cards::<3>("A♥ J♠ 6♣"));
}

/// Key, "Turn order and amounts", third bullet: after D folds the decision is A's. Everyone
/// is told whose it is, and only A is told what A may do.
#[test]
fn only_the_deciding_member_sees_choices() {
    let evening = back_to_a();
    for seat in SEATS {
        let view = view(&evening, seat);
        assert_eq!(view.decision.unwrap().seat, Seat::A);
        assert_eq!(view.choices.is_some(), seat == Seat::A);
    }
}

/// Author-derived from "The target before the first preflop action is 2" in the rules: the
/// big blind is what the first member to act answers.
#[test]
fn before_any_raise_the_big_blind_sets_the_target() {
    let view = view(&key_hand(), Seat::C);
    let big_blind = TargetSetter {
        seat: Seat::B,
        by: Wager::BigBlind,
        total: 2,
        all_in: false,
    };
    assert_eq!(view.target_set_by, Some(big_blind));
    assert_eq!(view.target, 2);
}

/// Key, "Turn order and amounts", last bullet: "On the turn all round totals reset. A can
/// check, fold or open for 2–168".
#[test]
fn on_the_turn_the_commitments_start_again_from_zero() {
    let evening = on_the_turn();
    let view = view(&evening, Seat::A);

    assert_eq!(view.round, BettingRound::Turn);
    assert_eq!(view.board, cards::<4>("A♥ J♠ 6♣ K♦"));
    assert!(view.members.values().all(|m| m.commitment == 0));
    let pot = PotTotal {
        earlier_rounds: 98,
        this_round: 0,
    };
    assert_eq!(view.pot, pot);
    assert_eq!((view.target, view.target_set_by), (0, None));

    assert_eq!(deciding(&evening), Some(Seat::A));
    let choices = view.choices.unwrap();
    assert_eq!(choices.fold, cost(0, 0, 0, 168));
    assert_eq!(choices.check, Choice::Offered(cost(0, 0, 0, 168)));
    assert_eq!(
        choices.bet,
        from_to(cost(0, 2, 2, 166), cost(0, 168, 168, 0))
    );
}

/// Key, "Turn order and amounts", last bullet: C "may call all-in for 68 or fold, with no
/// raise available", and "only 12 of A's total goes unmatched". The pots are those of the
/// key's "Settlement".
#[test]
fn an_all_in_call_names_the_pots_it_can_win_and_the_chips_that_go_back() {
    let mut evening = on_the_turn();
    act(&mut evening, Seat::A, Action::Bet { to: 80 });

    assert_eq!(deciding(&evening), Some(Seat::C));
    let facing = view(&evening, Seat::C);
    let choices = facing.choices.unwrap();
    assert_eq!(choices.fold, cost(0, 0, 0, 68));
    let whole_stack = WholeStackCall {
        can_win: vec![key_main_pot(), key_side_pot()],
        // Nobody is left to answer: B is all-in, D has folded, and A made the bet.
        can_still_add: vec![],
        returned: Some(KEY_RETURN),
    };
    let all_in = Call {
        cost: cost(0, 68, 68, 0),
        whole_stack: Some(whole_stack),
    };
    assert_eq!(choices.call, Choice::Offered(all_in));
    let too_short = ClosedBy::StackWithinTarget {
        whole_stack_to: 68,
        target: 80,
    };
    assert_eq!(choices.raise, Choice::Closed(too_short));

    // Author-derived from "Ending the hand" in the rules: chips only one member has put in
    // are unmatched, and belong to no pot unless a rival matches them.
    assert_eq!(facing.pots, [key_main_pot()]);
    let unmatched = Unmatched {
        seat: Seat::A,
        amount: 80,
        eligible: vec![Seat::A, Seat::C],
    };
    assert_eq!(facing.unmatched, Some(unmatched));
}

/// Key, "Turn order and amounts": the rows for C's all-in call, A's unmatched 12 and the
/// river, and "No meaningless check by A on the river".
#[test]
fn the_unmatched_chips_go_back_and_the_river_asks_nobody() {
    let mut evening = on_the_turn();
    act(&mut evening, Seat::A, Action::Bet { to: 80 });
    let called = view(&evening, Seat::C).moment.position;
    act(&mut evening, Seat::C, Action::Call);

    let history = view(&evening, Seat::A).history;
    let call = Event::Acted {
        seat: Seat::C,
        action: Action::Call,
        cost: cost(0, 68, 68, 0),
    };
    let returned = Event::Returned(KEY_RETURN);
    let river = Event::BoardDealt {
        round: BettingRound::River,
        cards: cards::<1>("6♠").to_vec(),
    };
    assert_eq!(
        history[called..called + 3],
        [call.clone(), returned.clone(), river.clone()]
    );

    let before = view_after(&evening, Seat::A, &call);
    assert_eq!(before.members[&Seat::A].stack, 88);
    assert_eq!(before.pot.total(), 246);
    assert_eq!(before.decision, None);

    let after = view_after(&evening, Seat::A, &returned);
    let a = &after.members[&Seat::A];
    assert_eq!((a.stack, a.commitment, a.contribution), (100, 68, 100));
    assert_eq!(after.pot.total(), 234);
    assert_eq!(after.pots, [key_main_pot(), key_side_pot()]);
    assert_eq!(after.unmatched, None);
    assert_eq!(after.decision, None);

    let river = view_after(&evening, Seat::A, &river);
    assert_eq!(river.board, cards::<5>("A♥ J♠ 6♣ K♦ 6♠"));
    assert_eq!(river.pot.total(), 234);
    assert_eq!(river.decision, None);
    assert_eq!(deciding(&evening), None);
}

/// The key's staged hand played to the last award.
fn settled() -> Evening {
    let mut evening = on_the_turn();
    act(&mut evening, Seat::A, Action::Bet { to: 80 });
    act(&mut evening, Seat::C, Action::Call);
    evening
}

/// Key, "Turn order and amounts", last bullet: "finish the board and reveal A, B, C
/// simultaneously". The cards are those of the "Complete diagnostic deal".
#[test]
fn at_the_showdown_the_private_cards_of_a_b_and_c_become_public_together() {
    let evening = settled();
    let shown = BTreeMap::from([
        (Seat::A, cards("A♣ 9♦")),
        (Seat::B, cards("6♥ 5♥")),
        (Seat::C, cards("A♦ 8♣")),
    ]);
    let showdown = Event::Showdown {
        private_cards: shown.clone(),
    };
    for seat in SEATS {
        let after = view_after(&evening, seat, &showdown);
        let before = Moment {
            position: after.moment.position - 1,
            ..after.moment
        };
        let before = evening.view_at(seat, before).unwrap();
        // The river has been dealt, and the pots are still to be awarded.
        assert_eq!(before.board.len(), 5);
        assert_eq!(after.pot.total(), 234);
        for (other, member) in &before.members {
            assert_eq!(member.revealed_cards, None);
            assert_eq!(member.holds_concealed_cards, *other != Seat::D);
        }
        for (other, member) in &after.members {
            assert_eq!(member.revealed_cards, shown.get(other).copied());
            assert!(!member.holds_concealed_cards);
        }
    }
}

/// Key, "Settlement": the table of pools, the tied best fives card by card, "trips rank above
/// two pair", and the table of final stacks. The side pot is settled first.
#[test]
fn the_settlement_gives_the_keys_return_pots_awards_and_closing_stacks() {
    let evening = settled();
    let a = best_five(Category::TwoPair, "A♣ A♥ 6♣ 6♠ K♦");
    let b = best_five(Category::ThreeOfAKind, "6♥ 6♣ 6♠ A♥ K♦");
    let c = best_five(Category::TwoPair, "A♦ A♥ 6♣ 6♠ K♦");
    let against = |rival, best_five, first_difference| Comparison {
        rival,
        best_five,
        first_difference,
    };
    let trips_over_two_pair = Some(Difference::Category {
        stronger: Category::ThreeOfAKind,
        weaker: Category::TwoPair,
    });
    let side = AwardedPot {
        pot: key_side_pot(),
        awards: vec![
            Award {
                seat: Seat::A,
                amount: 68,
                reason: AwardReason::StrongestBestFive {
                    best_five: a,
                    against: vec![against(Seat::C, c, None)],
                },
            },
            Award {
                seat: Seat::C,
                amount: 68,
                reason: AwardReason::StrongestBestFive {
                    best_five: c,
                    against: vec![against(Seat::A, a, None)],
                },
            },
        ],
    };
    let main = AwardedPot {
        pot: key_main_pot(),
        awards: vec![Award {
            seat: Seat::B,
            amount: 98,
            reason: AwardReason::StrongestBestFive {
                best_five: b,
                against: vec![
                    against(Seat::A, a, trips_over_two_pair),
                    against(Seat::C, c, trips_over_two_pair),
                ],
            },
        }],
    };
    let expected = Settlement {
        returns: vec![KEY_RETURN],
        pots: vec![side, main],
        closing_stacks: by_seat([168, 98, 68, 198]).into(),
    };
    for seat in SEATS {
        let view = view(&evening, seat);
        assert_eq!(view.settlement.as_ref(), Some(&expected));
        assert_eq!(view.decision, None);
        assert_eq!(view.pot.total(), 0);
        assert_eq!(view.pots, []);
    }
    assert_eq!(expected.closing_stacks.values().sum::<u32>(), 532);
}

/// Key, "Turn order and amounts", the whole table: the member's round total and stack and
/// the pot, right after every blind, action and return. The refused raise has no entry.
#[test]
fn the_chips_match_the_keys_table_after_every_action() {
    let evening = settled();
    let last = view(&evening, Seat::A);
    let mut rows = Vec::new();
    for (index, event) in last.history.iter().enumerate() {
        let seat = match event {
            Event::BlindPosted { seat, .. } | Event::Acted { seat, .. } => *seat,
            Event::Returned(returned) => returned.seat,
            _ => continue,
        };
        let moment = Moment {
            position: index + 1,
            ..last.moment
        };
        let view = evening.view_at(Seat::A, moment).unwrap();
        let member = &view.members[&seat];
        rows.push((seat, member.commitment, member.stack, view.pot.total()));
    }
    let key = [
        (Seat::A, 1, 199, 1),
        (Seat::B, 2, 30, 3),
        (Seat::C, 2, 98, 5),
        (Seat::D, 2, 198, 7),
        (Seat::A, 2, 198, 8),
        (Seat::B, 2, 30, 8),
        (Seat::A, 20, 178, 28),
        (Seat::B, 30, 0, 58),
        (Seat::C, 30, 68, 88),
        (Seat::D, 0, 198, 88),
        (Seat::A, 30, 168, 98),
        (Seat::A, 80, 88, 178),
        (Seat::C, 68, 0, 246),
        (Seat::A, 68, 100, 234),
    ];
    assert_eq!(rows, key);
}

/// Key, "Settlement": 532 opening chips and 532 closing chips. Author-derived from "Finish by
/// reconciling" in the rules: no chip is missing in between either.
#[test]
fn every_chip_is_in_a_stack_or_in_the_middle_at_every_moment() {
    for view in everything_readable(&settled()) {
        let stacks: u32 = view.members.values().map(|m| m.stack).sum();
        assert_eq!(stacks + view.pot.total(), 532);
        let in_pots: u32 = view.pots.iter().map(|pot| pot.amount).sum();
        let unmatched = view.unmatched.map_or(0, |excess| excess.amount);
        assert_eq!(in_pots + unmatched, view.pot.total());
    }
}

/// Author-derived from "Sit down and leave" and "The button and deal" in the rules: a hand
/// needs two members with chips, a button in front of one of them, and distinct cards of one
/// deck, two for each member.
#[test]
fn an_impossible_staging_is_refused() {
    let refused = |change: fn(&mut StagedTable, &mut StagedDeal)| {
        let (mut table, mut deal) = (key_table(), key_deal());
        change(&mut table, &mut deal);
        Evening::staged(table, deal).err()
    };
    assert_eq!(refused(|_, _| ()), None);
    assert_eq!(
        refused(|table, deal| {
            table.members.retain(|seat, _| *seat == Seat::D);
            deal.private_cards.retain(|seat, _| *seat == Seat::D);
        }),
        Some(StagingError::TooFewMembers)
    );
    assert_eq!(
        refused(|table, _| table.members.get_mut(&Seat::B).unwrap().stack = 0),
        Some(StagingError::NoChips(Seat::B))
    );
    assert_eq!(
        refused(|table, deal| {
            table.members.remove(&Seat::D);
            deal.private_cards.remove(&Seat::D);
        }),
        Some(StagingError::ButtonAtEmptySeat)
    );
    assert_eq!(
        refused(|_, deal| {
            deal.private_cards.remove(&Seat::C);
        }),
        Some(StagingError::PrivateCardsDoNotMatchMembers)
    );
    let [ace_of_hearts] = cards("A♥");
    assert_eq!(
        refused(|_, deal| deal.private_cards.get_mut(&Seat::D).unwrap()[0] = cards::<1>("A♥")[0]),
        Some(StagingError::CardTwice(ace_of_hearts))
    );
}

/// Author-derived. The rules know no largest stack, but the game counts in whole numbers that
/// end at 4,294,967,295. So it takes 1,000,000,000 chips at a staged table and no more, also
/// when no single stack is above that.
#[test]
fn a_table_with_more_chips_than_the_game_can_count_is_refused() {
    let refused = |stacks: &[u32]| {
        let members: Vec<(Seat, u32)> = SEATS.into_iter().zip(stacks.iter().copied()).collect();
        let deal = deal_to(members.iter().map(|(seat, _)| *seat));
        Evening::staged(table_of(&members, Seat::A), deal).err()
    };
    let too_many = Some(StagingError::TooManyChips);
    assert_eq!(refused(&[3_000_000_000, 3_000_000_000]), too_many);
    assert_eq!(refused(&[3_000_000_000, 200]), too_many);
    assert_eq!(refused(&[u32::MAX; 4]), too_many);
    assert_eq!(refused(&[1_000_000_000, 1]), too_many);
    assert_eq!(
        refused(&[250_000_000, 250_000_000, 250_000_000, 250_000_001]),
        too_many
    );
    assert_eq!(refused(&[999_999_999, 1]), None);
    assert_eq!(refused(&[250_000_000; 4]), None);
}

/// Author-derived from "Ending the hand" in the rules: "Finish by reconciling all awards and
/// returns with the total chips committed and the opening/closing stacks." Each table has the
/// 1,000,000,000 chips that the game takes. A goes all-in and everyone calls. B's three kings
/// win what B is eligible for, and A's ace beats C's king.
#[test]
fn the_largest_table_plays_an_all_in_to_the_last_award_and_keeps_every_chip() {
    let all_in = |opening: [u32; 4], closing: [u32; 4]| {
        let mut evening = four_members(Seat::A, opening);
        act(&mut evening, Seat::C, Action::Call);
        act(&mut evening, Seat::D, Action::Call);
        // From here the target and the full increment are both at their largest.
        act(&mut evening, Seat::A, Action::Raise { to: opening[0] });
        call_down(&mut evening);
        assert_closes(&evening, &opening, &by_seat(closing));
        evening
    };
    // 200 from each of four go to B, and the rest of A's stack comes back.
    all_in([999_999_400, 200, 200, 200], [999_999_200, 800, 0, 0]);
    // B wins the main pot of 4 × 50,000,000 and the side pot of 3 × 50,000,000. A wins the one
    // of 2 × 50,000,000 against C, and gets back the 550,000,000 above C's stack.
    let mut evening = all_in(
        [700_000_000, 100_000_000, 150_000_000, 50_000_000],
        [650_000_000, 350_000_000, 0, 0],
    );

    // "Sit down and leave" in the rules: whoever has no chips may rebuy for 200, so this table
    // grows to 1,000,000,400. B wins 4 × 200 and 2 × 349,999,800, and A gets 300,000,000 back.
    between_hands(&mut evening, Seat::C, BetweenHands::Rebuy);
    between_hands(&mut evening, Seat::D, BetweenHands::Rebuy);
    next_hand(&mut evening);
    act(&mut evening, Seat::D, Action::Raise { to: 200 });
    act(&mut evening, Seat::A, Action::Raise { to: 650_000_000 });
    call_down(&mut evening);
    let closing = by_seat([300_000_000, 700_000_400, 0, 0]);
    assert_eq!(stacks(&evening), closing);
}
