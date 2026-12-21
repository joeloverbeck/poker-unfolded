//! The answer key's six short cases that happen inside one hand.
//!
//! The key gives most of them as one betting round. Each is reached here by legal play from
//! opening stacks chosen for it, with the arithmetic beside them, and is then played to the
//! last award. What the key does not state is labelled author-derived.

use std::collections::BTreeMap;

use poker_unfolded::{
    Action, Award, AwardReason, AwardedPot, BestFive, BettingRound, Blind, Category, Choice,
    ClosedBy, Comparison, Difference, Evening, Event, Pot, PotName, PotTotal, Rank, Refusal,
    Return, Seat, StagedDeal, StagedMember, StagedTable,
};

use crate::support::{
    act, answer, call_for, cards, cost, deciding, everything_readable, from_to, view, view_after,
};

/// A staged hand. Each member has a seat, an opening stack and two private cards.
fn staged(button: Seat, members: &[(Seat, u32, &str)], board: &str) -> Evening {
    let member = |seat: Seat, stack| StagedMember {
        name: format!("Member {seat:?}"),
        stack,
    };
    let table = StagedTable {
        members: members
            .iter()
            .map(|(seat, stack, _)| (*seat, member(*seat, *stack)))
            .collect(),
        button,
    };
    let deal = StagedDeal {
        private_cards: members
            .iter()
            .map(|(seat, _, private_cards)| (*seat, cards(private_cards)))
            .collect(),
        board: cards(board),
    };
    Evening::staged(table, deal).expect("a legal staged hand")
}

/// Four members with these opening stacks, and D with the button, so that A posts the small
/// blind, B the big blind, and A acts first after the flop.
///
/// The cards are author-chosen: B's three kings beat D's three nines, which beat the high
/// cards of A and C.
fn four_members([a, b, c, d]: [u32; 4]) -> Evening {
    let members = [
        (Seat::A, a, "A♣ Q♦"),
        (Seat::B, b, "K♥ K♦"),
        (Seat::C, c, "J♥ T♦"),
        (Seat::D, d, "9♣ 9♠"),
    ];
    staged(Seat::D, &members, "K♠ 9♥ 7♦ 4♣ 2♠")
}

/// The same four on a fresh flop, each with 2 in: C and D call, A adds 1 and B checks.
fn four_members_on_the_flop(opening_stacks: [u32; 4]) -> Evening {
    let mut evening = four_members(opening_stacks);
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Call);
    act(&mut evening, Seat::A, Action::Call);
    act(&mut evening, Seat::B, Action::Check);
    let eight_in = PotTotal {
        earlier_rounds: 8,
        this_round: 0,
    };
    assert_eq!(view(&evening, Seat::A).pot, eight_in);
    evening
}

/// Every stack now, clockwise from seat A.
fn stacks(evening: &Evening) -> Vec<u32> {
    let members = view(evening, Seat::A).members;
    members.values().map(|member| member.stack).collect()
}

/// Every decision left in the hand is a check.
fn check_to_the_showdown(evening: &mut Evening) {
    while let Some(seat) = deciding(evening) {
        act(evening, seat, Action::Check);
    }
}

/// One pot as it was settled: the amount, who could win it, and the awards.
type SettledPot = (u32, Vec<Seat>, Vec<(Seat, u32)>);

/// The pots in the order they were settled.
fn settled_pots(evening: &Evening) -> Vec<SettledPot> {
    let settlement = view(evening, Seat::A).settlement.expect("the hand is over");
    settlement
        .pots
        .into_iter()
        .map(|settled| {
            let awards = settled.awards.iter().map(|a| (a.seat, a.amount)).collect();
            (settled.pot.amount, settled.pot.eligible, awards)
        })
        .collect()
}

/// The hand is over with these closing stacks. They total the opening stacks, and so did all
/// the chips at every moment on the way.
fn assert_closes(evening: &Evening, opening_stacks: &[u32], closing_stacks: &[(Seat, u32)]) {
    let opening_total: u32 = opening_stacks.iter().sum();
    let closing_total: u32 = closing_stacks.iter().map(|(_, stack)| stack).sum();
    assert_eq!(closing_total, opening_total);

    let settlement = view(evening, Seat::A).settlement.expect("the hand is over");
    let expected: BTreeMap<Seat, u32> = closing_stacks.iter().copied().collect();
    assert_eq!(settlement.closing_stacks, expected);
    for view in everything_readable(evening) {
        let stacks: u32 = view.members.values().map(|member| member.stack).sum();
        assert_eq!(stacks + view.pot.total(), opening_total);
    }
}

/// Key, "Short cases", "Cumulative increases".
///
/// The key's fresh round has 100, 30, 100 and 40 behind. With 2 each in before the flop, the
/// opening stacks are 102, 32, 102 and 42.
#[test]
fn several_short_all_ins_together_reopen_a_raise() {
    let opening_stacks = [102, 32, 102, 42];
    let mut evening = four_members_on_the_flop(opening_stacks);
    assert_eq!(stacks(&evening), [100, 30, 100, 40]);

    act(&mut evening, Seat::A, Action::Bet { to: 20 });
    act(&mut evening, Seat::B, Action::Raise { to: 30 });
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Raise { to: 40 });

    // "A faces 20 more since acting, a full original increment."
    assert_eq!(deciding(&evening), Some(Seat::A));
    let choices = view(&evening, Seat::A).choices.unwrap();
    assert_eq!(choices.fold, cost(20, 0, 20, 80));
    assert_eq!(choices.call, call_for(cost(20, 20, 40, 60)));
    assert_eq!(
        choices.raise,
        from_to(cost(20, 40, 60, 40), cost(20, 80, 100, 0))
    );

    // "If A calls, C owes 10 [...] and may not raise."
    act(&mut evening, Seat::A, Action::Call);
    assert_eq!(deciding(&evening), Some(Seat::C));
    let choices = view(&evening, Seat::C).choices.unwrap();
    assert_eq!(choices.fold, cost(30, 0, 30, 70));
    assert_eq!(choices.call, call_for(cost(30, 10, 40, 60)));
    let not_reopened = ClosedBy::NotReopened {
        risen_by: 10,
        full_increment: 20,
    };
    assert_eq!(choices.raise, Choice::Closed(not_reopened));

    // "After both call, new chips total 150": 120 in the first layer and 30 in the next. The
    // first layer joins the 8 from before the flop in the main pot, 2 + 30 from each member.
    act(&mut evening, Seat::C, Action::Call);
    let last_call = Event::Acted {
        seat: Seat::C,
        action: Action::Call,
        cost: cost(30, 10, 40, 60),
    };
    let called = view_after(&evening, Seat::A, &last_call);
    let new_chips = PotTotal {
        earlier_rounds: 8,
        this_round: 150,
    };
    assert_eq!(called.pot, new_chips);
    let everyone = vec![Seat::A, Seat::B, Seat::C, Seat::D];
    let main_pot = Pot {
        name: PotName::Main,
        amount: 8 + 120,
        contributions: everyone.iter().map(|seat| (*seat, 2 + 30)).collect(),
        eligible: everyone.clone(),
    };
    let without_b = vec![Seat::A, Seat::C, Seat::D];
    let side_pot = Pot {
        name: PotName::Side(1),
        amount: 30,
        contributions: without_b.iter().map(|seat| (*seat, 10)).collect(),
        eligible: without_b.clone(),
    };
    assert_eq!(called.pots, [main_pot, side_pot]);

    // Author-derived from "Ending the hand" in the rules: B is all-in for 32 in the hand and
    // can win no more than the main pot, and D's nines take the side pot.
    check_to_the_showdown(&mut evening);
    let side = (30, without_b, vec![(Seat::D, 30)]);
    let main = (128, everyone, vec![(Seat::B, 128)]);
    assert_eq!(settled_pots(&evening), [side, main]);
    let closing_stacks = [(Seat::A, 60), (Seat::B, 128), (Seat::C, 60), (Seat::D, 30)];
    assert_closes(&evening, &opening_stacks, &closing_stacks);
}

/// Key, "Short cases", "Cumulative increases", the variant: "If D instead has 39 and goes
/// all-in, A owes 19 and has no raise; C owes 9 after A calls. The new chips total 147."
///
/// D's opening stack is 41: 2 before the flop and 39 on it.
#[test]
fn short_all_ins_one_chip_under_the_full_increment_leave_a_raise_closed() {
    let opening_stacks = [102, 32, 102, 41];
    let mut evening = four_members_on_the_flop(opening_stacks);
    assert_eq!(stacks(&evening), [100, 30, 100, 39]);

    act(&mut evening, Seat::A, Action::Bet { to: 20 });
    act(&mut evening, Seat::B, Action::Raise { to: 30 });
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Raise { to: 39 });

    let choices = view(&evening, Seat::A).choices.unwrap();
    assert_eq!(choices.fold, cost(20, 0, 20, 80));
    assert_eq!(choices.call, call_for(cost(20, 19, 39, 61)));
    let not_reopened = |risen_by| {
        Choice::Closed(ClosedBy::NotReopened {
            risen_by,
            full_increment: 20,
        })
    };
    assert_eq!(choices.raise, not_reopened(19));

    act(&mut evening, Seat::A, Action::Call);
    let choices = view(&evening, Seat::C).choices.unwrap();
    assert_eq!(choices.fold, cost(30, 0, 30, 70));
    assert_eq!(choices.call, call_for(cost(30, 9, 39, 61)));
    assert_eq!(choices.raise, not_reopened(9));

    act(&mut evening, Seat::C, Action::Call);
    let last_call = Event::Acted {
        seat: Seat::C,
        action: Action::Call,
        cost: cost(30, 9, 39, 61),
    };
    let called = view_after(&evening, Seat::A, &last_call);
    assert_eq!(called.pot.this_round, 147);

    // The key: "147 (120 + 27)". Author-derived from "Ending the hand" in the rules: the 8
    // from before the flop join the 120, and the same hands win as with 40.
    check_to_the_showdown(&mut evening);
    let side = (27, vec![Seat::A, Seat::C, Seat::D], vec![(Seat::D, 27)]);
    let everyone = vec![Seat::A, Seat::B, Seat::C, Seat::D];
    let main = (128, everyone, vec![(Seat::B, 128)]);
    assert_eq!(settled_pots(&evening), [side, main]);
    let closing_stacks = [(Seat::A, 61), (Seat::B, 128), (Seat::C, 61), (Seat::D, 27)];
    assert_closes(&evening, &opening_stacks, &closing_stacks);
}

/// The key's incomplete opening has 50 behind for A, C and D, and 1 for B. With 2 each in
/// before the flop, the opening stacks are 52, 3, 52 and 52.
const INCOMPLETE_OPENING: [u32; 4] = [52, 3, 52, 52];

/// Key, "Short cases", "Incomplete opening": "A checks, B has only 1 and opens all-in for 1".
fn b_opens_all_in_for_1() -> Evening {
    let mut evening = four_members_on_the_flop(INCOMPLETE_OPENING);
    assert_eq!(stacks(&evening), [50, 1, 50, 50]);
    act(&mut evening, Seat::A, Action::Check);
    let choices = view(&evening, Seat::B).choices.unwrap();
    assert_eq!(choices.bet, from_to(cost(0, 1, 1, 0), cost(0, 1, 1, 0)));
    act(&mut evening, Seat::B, Action::Bet { to: 1 });
    evening
}

/// Key, "Short cases", "Incomplete opening": the call of a short opening bet.
#[test]
fn a_short_opening_bet_is_called_for_its_amount_and_reopens_no_raise() {
    let mut evening = b_opens_all_in_for_1();

    // "C may call 1 (49 left), fold or raise to 3–50."
    assert_eq!(deciding(&evening), Some(Seat::C));
    let choices = view(&evening, Seat::C).choices.unwrap();
    assert_eq!(choices.fold, cost(0, 0, 0, 50));
    assert_eq!(choices.call, call_for(cost(0, 1, 1, 49)));
    assert_eq!(
        choices.raise,
        from_to(cost(0, 3, 3, 47), cost(0, 50, 50, 0))
    );

    // "A cannot complete the short opener to 2 as a non-all-in raise", and neither can C.
    let before = everything_readable(&evening);
    let to_2 = answer(&evening, Seat::C, Action::Raise { to: 2 });
    let below = Refusal::BelowTheLeast { least: 3 };
    assert_eq!(evening.submit(to_2), Err(below));
    assert_eq!(everything_readable(&evening), before);

    // "A call followed by D's call leaves A facing 1 [...] A may call 1 or fold, with no
    // raise."
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Call);
    assert_eq!(deciding(&evening), Some(Seat::A));
    let choices = view(&evening, Seat::A).choices.unwrap();
    assert_eq!(choices.fold, cost(0, 0, 0, 50));
    assert_eq!(choices.call, call_for(cost(0, 1, 1, 49)));
    let not_reopened = ClosedBy::NotReopened {
        risen_by: 1,
        full_increment: 2,
    };
    assert_eq!(choices.raise, Choice::Closed(not_reopened));
    let to_2 = answer(&evening, Seat::A, Action::Raise { to: 2 });
    let closed = Refusal::ClosedAction(not_reopened);
    assert_eq!(evening.submit(to_2), Err(closed));

    // Author-derived from "Ending the hand" in the rules: all four have 2 + 1 in, one pot of
    // 12, and B's kings win it.
    act(&mut evening, Seat::A, Action::Call);
    check_to_the_showdown(&mut evening);
    let everyone = vec![Seat::A, Seat::B, Seat::C, Seat::D];
    let main = (12, everyone, vec![(Seat::B, 12)]);
    assert_eq!(settled_pots(&evening), [main]);
    let closing_stacks = [(Seat::A, 49), (Seat::B, 12), (Seat::C, 49), (Seat::D, 49)];
    assert_closes(&evening, &INCOMPLETE_OPENING, &closing_stacks);
}

/// Key, "Short cases", "Incomplete opening": the raise of a short opening bet.
#[test]
fn a_full_raise_of_a_short_opening_bet_reopens_the_raise_of_a_member_who_checked() {
    let mut evening = b_opens_all_in_for_1();

    // "If C raises to 3 and D calls, A may fold, call for 3 (47 left) or raise to 5–50."
    act(&mut evening, Seat::C, Action::Raise { to: 3 });
    act(&mut evening, Seat::D, Action::Call);
    assert_eq!(deciding(&evening), Some(Seat::A));
    let choices = view(&evening, Seat::A).choices.unwrap();
    assert_eq!(choices.fold, cost(0, 0, 0, 50));
    assert_eq!(choices.call, call_for(cost(0, 3, 3, 47)));
    assert_eq!(
        choices.raise,
        from_to(cost(0, 5, 5, 45), cost(0, 50, 50, 0))
    );

    // Author-derived from "Ending the hand" in the rules: B's 2 + 1 cap the main pot at 3
    // each, and A, C and D have 2 more each in a side pot, which D's nines take.
    act(&mut evening, Seat::A, Action::Call);
    check_to_the_showdown(&mut evening);
    let side = (6, vec![Seat::A, Seat::C, Seat::D], vec![(Seat::D, 6)]);
    let everyone = vec![Seat::A, Seat::B, Seat::C, Seat::D];
    let main = (12, everyone, vec![(Seat::B, 12)]);
    assert_eq!(settled_pots(&evening), [side, main]);
    let closing_stacks = [(Seat::A, 47), (Seat::B, 12), (Seat::C, 47), (Seat::D, 53)];
    assert_closes(&evening, &INCOMPLETE_OPENING, &closing_stacks);
}

/// Key, "Short cases", "Short big blind": "With button D, A has 20, B has 1, C and D have 20."
#[test]
fn a_short_big_blind_leaves_the_target_at_2_and_is_asked_for_no_decision() {
    let opening_stacks = [20, 1, 20, 20];
    let mut evening = four_members(opening_stacks);
    // "A posts 1 and B posts the available 1."
    assert_eq!(stacks(&evening), [19, 0, 20, 20]);

    // "C's call is still 2 and its legal full raise is to 4–20."
    assert_eq!(deciding(&evening), Some(Seat::C));
    let facing = view(&evening, Seat::C);
    assert_eq!(facing.target, 2);
    let choices = facing.choices.unwrap();
    assert_eq!(choices.fold, cost(0, 0, 0, 20));
    assert_eq!(choices.call, call_for(cost(0, 2, 2, 18)));
    assert_eq!(
        choices.raise,
        from_to(cost(0, 4, 4, 16), cost(0, 20, 20, 0))
    );

    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Call);
    let a_adds_1 = Event::Acted {
        seat: Seat::A,
        action: Action::Call,
        cost: cost(1, 1, 2, 18),
    };
    act(&mut evening, Seat::A, Action::Call);

    // "Total 7: one chip each into the first 4, one additional chip apiece from A, C, D into
    // a pool of 3 that they alone may win."
    let called = view_after(&evening, Seat::A, &a_adds_1);
    let stacks_now: Vec<u32> = called.members.values().map(|m| m.stack).collect();
    assert_eq!(stacks_now, [18, 0, 18, 18]);
    assert_eq!(called.pot.total(), 7);
    let everyone = vec![Seat::A, Seat::B, Seat::C, Seat::D];
    let without_b = vec![Seat::A, Seat::C, Seat::D];
    let one_each = |seats: &[Seat]| seats.iter().map(|seat| (*seat, 1)).collect();
    let main_pot = Pot {
        name: PotName::Main,
        amount: 4,
        contributions: one_each(&everyone),
        eligible: everyone.clone(),
    };
    let side_pot = Pot {
        name: PotName::Side(1),
        amount: 3,
        contributions: one_each(&without_b),
        eligible: without_b.clone(),
    };
    assert_eq!(called.pots, [main_pot, side_pot]);

    // "B has no turn and remains all-in": the flop follows A's call, and B never acts.
    assert_eq!(called.decision, None);
    assert_eq!(view(&evening, Seat::A).round, BettingRound::Flop);
    check_to_the_showdown(&mut evening);
    let history = view(&evening, Seat::A).history;
    let by_b = |event: &&Event| matches!(event, Event::Acted { seat: Seat::B, .. });
    assert_eq!(history.iter().filter(by_b).count(), 0);

    // Author-derived from "Ending the hand" in the rules: B's kings win the 4 and D's nines
    // the 3.
    let side = (3, without_b, vec![(Seat::D, 3)]);
    let main = (4, everyone, vec![(Seat::B, 4)]);
    assert_eq!(settled_pots(&evening), [side, main]);
    let closing_stacks = [(Seat::A, 18), (Seat::B, 4), (Seat::C, 18), (Seat::D, 21)];
    assert_closes(&evening, &opening_stacks, &closing_stacks);
}

/// Author-derived from "Betting decisions" in the rules: "If only one funded contestant
/// remains with all other contestants all-in, settle any outstanding call or fold against the
/// actual opposing commitments (no further raise or bet); if no call is owed, finish the
/// board". Both blinds have 1 chip, so once C folds D owes 1 and not 2.
#[test]
fn the_last_funded_member_answers_only_the_chips_a_short_big_blind_put_in() {
    let opening_stacks = [1, 1, 20, 20];
    let mut evening = four_members(opening_stacks);
    act(&mut evening, Seat::C, Action::Fold);

    assert_eq!(deciding(&evening), Some(Seat::D));
    let choices = view(&evening, Seat::D).choices.unwrap();
    assert_eq!(choices.fold, cost(0, 0, 0, 20));
    assert_eq!(choices.call, call_for(cost(0, 1, 1, 19)));
    let no_rival = Choice::Closed(ClosedBy::NoRivalCanRespond);
    assert_eq!(choices.raise, no_rival);

    act(&mut evening, Seat::D, Action::Call);
    assert_eq!(deciding(&evening), None);
    let main = (3, vec![Seat::A, Seat::B, Seat::D], vec![(Seat::B, 3)]);
    assert_eq!(settled_pots(&evening), [main]);
    let closing_stacks = [(Seat::A, 0), (Seat::B, 3), (Seat::C, 20), (Seat::D, 19)];
    assert_closes(&evening, &opening_stacks, &closing_stacks);
}

/// Author-derived from the same rule: A's small blind already matches the 1 that B could
/// post, so once C and D fold nobody owes a call and the board is finished.
#[test]
fn a_small_blind_that_matches_a_short_big_blind_owes_nothing_once_the_others_fold() {
    let opening_stacks = [20, 1, 20, 20];
    let mut evening = four_members(opening_stacks);
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Fold);

    assert_eq!(deciding(&evening), None);
    assert_eq!(view(&evening, Seat::A).board.len(), 5);
    let main = (2, vec![Seat::A, Seat::B], vec![(Seat::B, 2)]);
    assert_eq!(settled_pots(&evening), [main]);
    let closing_stacks = [(Seat::A, 19), (Seat::B, 2), (Seat::C, 20), (Seat::D, 20)];
    assert_closes(&evening, &opening_stacks, &closing_stacks);
}

/// A and B with 20 each, A on the button, commit 2 each and check to the showdown.
fn a_and_b_check_down(a: &str, b: &str, board: &str) -> Evening {
    let members = [(Seat::A, 20, a), (Seat::B, 20, b)];
    let mut evening = staged(Seat::A, &members, board);
    act(&mut evening, Seat::A, Action::Call);
    check_to_the_showdown(&mut evening);
    evening
}

/// Key, "Short cases", "Ace-low versus six-high": "A makes 5 4 3 2 A, B makes 6 5 4 3 2. B
/// wins despite A's ace."
#[test]
fn an_ace_low_straight_loses_to_a_six_high_straight() {
    let evening = a_and_b_check_down("5♦ 9♥", "5♣ 6♥", "A♠ 2♦ 3♥ 4♣ K♦");
    let straight = |five| BestFive {
        category: Category::Straight,
        cards: cards(five),
    };
    let six_over_five = Difference::Rank {
        position: 0,
        stronger: Rank::Six,
        weaker: Rank::Five,
    };
    let to_b = AwardedPot {
        pot: Pot {
            name: PotName::Main,
            amount: 4,
            contributions: BTreeMap::from([(Seat::A, 2), (Seat::B, 2)]),
            eligible: vec![Seat::A, Seat::B],
        },
        awards: vec![Award {
            seat: Seat::B,
            amount: 4,
            reason: AwardReason::StrongestBestFive {
                best_five: straight("6♥ 5♣ 4♣ 3♥ 2♦"),
                against: vec![Comparison {
                    rival: Seat::A,
                    best_five: straight("5♦ 4♣ 3♥ 2♦ A♠"),
                    first_difference: Some(six_over_five),
                }],
            },
        }],
    };
    let settlement = view(&evening, Seat::A).settlement.unwrap();
    assert_eq!(settlement.returns, []);
    assert_eq!(settlement.pots, [to_b]);
    assert_closes(&evening, &[20, 20], &[(Seat::A, 18), (Seat::B, 22)]);
}

/// Author-derived from "High-hand order" in the rules: an ace "cannot wrap between king and
/// two", so A's Q K A 2 3 is only ace high and loses to a pair of eights.
#[test]
fn an_ace_does_not_wrap_between_king_and_two() {
    let evening = a_and_b_check_down("Q♣ 9♥", "8♦ 5♣", "A♠ 2♦ 3♥ K♦ 8♣");
    let main = (4, vec![Seat::A, Seat::B], vec![(Seat::B, 4)]);
    assert_eq!(settled_pots(&evening), [main]);
}

/// Key, "Short cases", "Board alone and odd split": "Three members A, B, C clockwise, C
/// button, starting 20 each."
#[test]
fn when_the_board_plays_the_pot_is_split_and_the_odd_chip_goes_clockwise_after_the_button() {
    let members = [
        (Seat::A, 20, "2♥ 3♦"),
        (Seat::B, 20, "4♥ 5♣"),
        (Seat::C, 20, "6♦ 7♥"),
    ];
    let mut evening = staged(Seat::C, &members, "A♠ K♠ Q♠ J♠ T♠");
    // "A posts 1 and B 2; C raises to 5, both call."
    assert_eq!(stacks(&evening), [19, 18, 20]);
    act(&mut evening, Seat::C, Action::Raise { to: 5 });
    act(&mut evening, Seat::A, Action::Call);
    act(&mut evening, Seat::B, Action::Call);
    assert_eq!(stacks(&evening), [15, 15, 15]);

    // "Flop A♠ K♠ Q♠, A checks, B checks, C folds." C's check is free all the same.
    act(&mut evening, Seat::A, Action::Check);
    act(&mut evening, Seat::B, Action::Check);
    let choices = view(&evening, Seat::C).choices.unwrap();
    assert_eq!(choices.check, Choice::Offered(cost(0, 0, 0, 15)));
    assert_eq!(choices.fold, cost(0, 0, 0, 15));
    act(&mut evening, Seat::C, Action::Fold);

    // "A and B check through J♠ and T♠."
    for _turn_and_river in 0..2 {
        act(&mut evening, Seat::A, Action::Check);
        act(&mut evening, Seat::B, Action::Check);
    }

    // "Both reveal at showdown even though the board alone supplies the winning cards", and
    // C's cards are shown to nobody.
    for seat in [Seat::A, Seat::B, Seat::C] {
        let members = view(&evening, seat).members;
        assert_eq!(members[&Seat::A].revealed_cards, Some(cards("2♥ 3♦")));
        assert_eq!(members[&Seat::B].revealed_cards, Some(cards("4♥ 5♣")));
        assert_eq!(members[&Seat::C].revealed_cards, None);
    }

    // "Each receives 7 from the pot of 15, with the remaining 1 going to A clockwise after
    // C."
    let royal_flush = BestFive {
        category: Category::StraightFlush,
        cards: cards("A♠ K♠ Q♠ J♠ T♠"),
    };
    let half = |seat, amount, rival| Award {
        seat,
        amount,
        reason: AwardReason::StrongestBestFive {
            best_five: royal_flush,
            against: vec![Comparison {
                rival,
                best_five: royal_flush,
                first_difference: None,
            }],
        },
    };
    let split = AwardedPot {
        pot: Pot {
            name: PotName::Main,
            amount: 15,
            contributions: BTreeMap::from([(Seat::A, 5), (Seat::B, 5), (Seat::C, 5)]),
            eligible: vec![Seat::A, Seat::B],
        },
        awards: vec![half(Seat::A, 8, Seat::B), half(Seat::B, 7, Seat::A)],
    };
    let settlement = view(&evening, Seat::A).settlement.unwrap();
    assert_eq!(settlement.returns, []);
    assert_eq!(settlement.pots, [split]);
    let closing_stacks = [(Seat::A, 23), (Seat::B, 22), (Seat::C, 15)];
    assert_closes(&evening, &[20, 20, 20], &closing_stacks);
}

/// Author-derived from "Ending the hand" in the rules: leftovers go "one apiece to tied
/// winners clockwise after the button (counted separately in each pot)".
///
/// B has the button, so the order is C, D, A, B and not that of the seats. A has 5 and is
/// all-in, the others put in 6, D folds, and the board plays for A, B and C. The main pot is
/// 4 × 5 = 20: 6 each and one more for C and for A. The side pot is 3 × 1 = 3 for B and C: 1
/// each and one more for C.
#[test]
fn odd_chips_go_one_apiece_clockwise_after_the_button_in_each_pot() {
    let members = [
        (Seat::A, 5, "2♥ 3♦"),
        (Seat::B, 20, "4♥ 5♣"),
        (Seat::C, 20, "6♦ 7♥"),
        (Seat::D, 20, "8♦ 9♥"),
    ];
    let mut evening = staged(Seat::B, &members, "A♠ K♠ Q♠ J♠ T♠");
    act(&mut evening, Seat::A, Action::Call);
    act(&mut evening, Seat::B, Action::Call);
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Check);
    act(&mut evening, Seat::C, Action::Bet { to: 4 });
    act(&mut evening, Seat::D, Action::Call);
    act(&mut evening, Seat::A, Action::Call);
    act(&mut evening, Seat::B, Action::Call);
    act(&mut evening, Seat::C, Action::Check);
    act(&mut evening, Seat::D, Action::Fold);
    check_to_the_showdown(&mut evening);

    let side = (3, vec![Seat::B, Seat::C], vec![(Seat::C, 2), (Seat::B, 1)]);
    let tied = vec![Seat::A, Seat::B, Seat::C];
    let main = (20, tied, vec![(Seat::C, 7), (Seat::A, 7), (Seat::B, 6)]);
    assert_eq!(settled_pots(&evening), [side, main]);
    let closing_stacks = [(Seat::A, 7), (Seat::B, 21), (Seat::C, 23), (Seat::D, 14)];
    assert_closes(&evening, &[5, 20, 20, 20], &closing_stacks);
}

/// Key, "Short cases", "Fold win": "Heads-up A button posts 1 from 20 and B posts 2 from 20.
/// A folds. B's unmatched chip comes back; matched contributions make 2 awarded to B. B does
/// not show and no card comparison occurs. [...] No flop is dealt."
#[test]
fn a_win_by_folds_returns_the_unmatched_chip_and_shows_no_cards() {
    let members = [(Seat::A, 20, "A♣ Q♦"), (Seat::B, 20, "K♥ K♦")];
    let mut evening = staged(Seat::A, &members, "K♠ 9♥ 7♦ 4♣ 2♠");
    act(&mut evening, Seat::A, Action::Fold);

    let blind = |seat, blind, amount| Event::BlindPosted {
        seat,
        blind,
        amount,
    };
    let to_b = AwardedPot {
        pot: Pot {
            name: PotName::Main,
            amount: 2,
            contributions: BTreeMap::from([(Seat::A, 1), (Seat::B, 1)]),
            eligible: vec![Seat::B],
        },
        awards: vec![Award {
            seat: Seat::B,
            amount: 2,
            reason: AwardReason::EveryoneElseFolded,
        }],
    };
    // The whole hand, so there was no flop and no showdown.
    let everything_that_happened = [
        blind(Seat::A, Blind::Small, 1),
        blind(Seat::B, Blind::Big, 2),
        Event::Acted {
            seat: Seat::A,
            action: Action::Fold,
            cost: cost(1, 0, 1, 19),
        },
        Event::Returned(Return {
            seat: Seat::B,
            amount: 1,
        }),
        Event::PotAwarded(to_b),
    ];
    for seat in [Seat::A, Seat::B] {
        let view = view(&evening, seat);
        assert_eq!(view.history, everything_that_happened);
        assert_eq!(view.board, []);
        assert!(view.members.values().all(|m| m.revealed_cards.is_none()));
        assert!(view.members[&Seat::B].holds_concealed_cards);
    }
    assert_closes(&evening, &[20, 20], &[(Seat::A, 19), (Seat::B, 21)]);
}

/// Key, "Short cases", "Button movement": "With funded stacks of 20 each, after posting B has
/// 19, A 18, pot 3. B acts first preflop and the other way round after the flop." The other
/// button is author-derived from "The button and deal" in the rules.
#[test]
fn with_two_members_the_button_posts_the_small_blind_and_acts_first_only_before_the_flop() {
    for (button, other) in [(Seat::B, Seat::A), (Seat::A, Seat::B)] {
        let members = [(Seat::A, 20, "A♣ Q♦"), (Seat::B, 20, "K♥ K♦")];
        let mut evening = staged(button, &members, "K♠ 9♥ 7♦ 4♣ 2♠");
        let posted = view(&evening, button);
        assert_eq!(posted.small_blind, Some(button));
        assert_eq!(posted.big_blind, Some(other));
        assert_eq!(posted.members[&button].stack, 19);
        assert_eq!(posted.members[&other].stack, 18);
        assert_eq!(posted.pot.total(), 3);

        act(&mut evening, button, Action::Call);
        act(&mut evening, other, Action::Check);
        for round in [BettingRound::Flop, BettingRound::Turn, BettingRound::River] {
            assert_eq!(view(&evening, button).round, round);
            act(&mut evening, other, Action::Check);
            act(&mut evening, button, Action::Check);
        }
        assert_eq!(deciding(&evening), None);
    }
}
