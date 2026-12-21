//! What help says about chips: the member's choices and costs, what folding leaves them, and
//! who took each pot and why.

use std::collections::BTreeMap;

use poker_unfolded::{
    Ahead, AwardReason, BestFive, BettingRound, Category, Choice, ClosedBy, Compared, Difference,
    Event, Help, Moment, Pot, PotName, Rank, Return, Seat, Standing, TargetSetter, View, Wager,
};

use crate::help::{help_on, made, name};
use crate::key_hands::{
    PlayedHand, a_calls, a_folds, deal_with_b_changed, deal_with_d_changed, key_deals, key_hands,
};
use crate::support::{SEATS, call_for, cards, cost, key_deal, view};

fn help_now(hand: &PlayedHand, seat: Seat) -> Help {
    Help::of(&view(&hand.evening, seat))
}

fn decision_view(hand: &PlayedHand, place: usize) -> View {
    let submission = hand.submissions[place];
    let view = hand.evening.view_at(submission.seat, submission.decision);
    view.expect("the decision was made")
}

/// #22: "Help repeats the choices and costs of the view." The view's own numbers are checked
/// against the key in `staged_hand`.
#[test]
fn help_repeats_the_choices_and_costs_of_the_view_at_every_decision() {
    for hand in key_hands() {
        for place in 0..hand.submissions.len() {
            let view = decision_view(&hand, place);
            let help = Help::of(&view);
            assert!(view.choices.is_some());
            let choices = view.choices.clone();
            assert_eq!(help.standing, Standing::InTheHand { choices });
            assert_eq!(help.answering, view.target_set_by);
            assert_eq!(help.pot, view.pot);
            let own = &view.members[&view.seat];
            assert_eq!(help.commitment, own.commitment);
            assert_eq!(help.stacks[&view.seat], own.stack);
        }
    }
}

/// Key, "Turn order and amounts": on the turn "C has only 68 and may call all-in for 68", which
/// keeps C "eligible for the main and side; only 12 of A's total goes unmatched". The pots are
/// those under "Settlement".
#[test]
fn a_call_for_the_whole_stack_names_the_pots_and_the_return() {
    let hand = a_calls(key_deal());
    let help = Help::of(&decision_view(&hand, 10));
    assert_eq!(help.seat, Seat::C);
    let Standing::InTheHand {
        choices: Some(choices),
    } = help.standing
    else {
        panic!("C decides");
    };
    let Choice::Offered(call) = choices.call else {
        panic!("C can call");
    };
    assert_eq!(call.cost, cost(0, 68, 68, 0));
    let whole_stack = call.whole_stack.unwrap();
    let pots = whole_stack.can_win.iter().map(|pot| (pot.name, pot.amount));
    let expected = [(PotName::Main, 98), (PotName::Side(1), 136)];
    assert_eq!(pots.collect::<Vec<_>>(), expected);
    let to_a = Return {
        seat: Seat::A,
        amount: 12,
    };
    assert_eq!(whole_stack.returned, Some(to_a));
}

/// A's help at the four moments of the key's fold branch.
fn fold_branch(hand: &PlayedHand) -> [Help; 4] {
    let deciding = hand.submissions[8].decision;
    let folded = Moment {
        position: deciding.position + 1,
        ..deciding
    };
    let at = |moment| Help::of(&hand.evening.view_at(Seat::A, moment).unwrap());
    [
        at(deciding),
        at(folded),
        help_on(hand, Seat::A, BettingRound::Turn),
        help_on(hand, Seat::A, BettingRound::River),
    ]
}

/// Key, "If A folds instead", the table of moments, in all three deals and read after the
/// settlement.
#[test]
fn in_the_fold_branch_as_help_is_what_the_key_gives_at_its_four_moments() {
    let expected = fold_branch(&a_folds(key_deal()));
    for hand in key_deals().map(a_folds) {
        assert_eq!(fold_branch(&hand), expected);
    }
    let [deciding, folded, turn, river] = expected;

    // "20 committed this round, pot 88, call for 10 leaving 168 or fold keeping 178, no raising
    // right." B's all-in raise set the target.
    assert_eq!((deciding.commitment, deciding.pot.total()), (20, 88));
    let Standing::InTheHand {
        choices: Some(choices),
    } = &deciding.standing
    else {
        panic!("A decides");
    };
    assert_eq!(choices.call, call_for(cost(20, 10, 30, 168)));
    assert_eq!(choices.fold, cost(20, 0, 20, 178));
    let not_reopened = ClosedBy::NotReopened {
        risen_by: 10,
        full_increment: 20,
    };
    assert_eq!(choices.raise, Choice::Closed(not_reopened));
    let bs_raise = TargetSetter {
        seat: Seat::B,
        by: Wager::Raise,
        total: 30,
        all_in: true,
    };
    assert_eq!(deciding.answering, Some(bs_raise));

    // "A has folded, has no wagering choices or eligibility, and can watch." "Pot 88 and stacks
    // 178/0/68/198", on every later moment too.
    for help in [&folded, &turn, &river] {
        assert_eq!(help.standing, Standing::Folded);
        assert_eq!(help.pot.total(), 88);
        assert_eq!(help.stacks, stacks([178, 0, 68, 198]));
        // "The award is still unknown."
        assert_eq!(help.awarded, []);
        assert_eq!(help.shown, []);
    }

    // The best fives of the table, beside the cards that dropped out.
    let five = |help: &Help| made(help).best_five;
    let pair = |five: &str| BestFive {
        category: Category::OnePair,
        cards: cards(five),
    };
    assert_eq!(five(&deciding), pair("A♣ A♥ J♠ 9♦ 6♣"));
    assert_eq!(folded.made_hand, deciding.made_hand);
    assert_eq!(five(&turn), pair("A♣ A♥ K♦ J♠ 9♦"));
    let dropped = |help: &Help| made(help).change.clone().unwrap().dropped_out;
    assert_eq!(dropped(&turn), cards::<1>("6♣"));
    let two_pair = BestFive {
        category: Category::TwoPair,
        cards: cards("A♣ A♥ 6♣ 6♠ K♦"),
    };
    assert_eq!(five(&river), two_pair);
    assert_eq!(dropped(&river), cards::<2>("J♠ 9♦"));
    // "Everyone can use the sixes."
    assert!(made(&river).matching_ranks[1].shared);
}

/// Author-derived from "Fold gives up eligibility for every pot and all later decisions on that
/// hand": folding changes what a member may still do and win, and nothing about their cards.
#[test]
fn folding_changes_nothing_that_help_says_about_the_cards() {
    let (folds, calls) = (a_folds(key_deal()), a_calls(key_deal()));
    for round in [BettingRound::Turn, BettingRound::River] {
        let (folded, in_the_hand) = (
            help_on(&folds, Seat::A, round),
            help_on(&calls, Seat::A, round),
        );
        assert_eq!(folded.made_hand, in_the_hand.made_hand);
        assert_eq!(folded.standing, Standing::Folded);
    }
}

fn stacks(chips: [u32; 4]) -> BTreeMap<Seat, u32> {
    SEATS.into_iter().zip(chips).collect()
}

fn five(category: Category, five: &str) -> BestFive {
    BestFive {
        category,
        cards: cards(five),
    }
}

fn category_decides(stronger: Category, weaker: Category) -> Option<Difference> {
    Some(Difference::Category { stronger, weaker })
}

/// Key, "Settlement": the table of pools, "The side-pot tie is exact", "B's 6♥ 6♣ 6♠ A♥ K♦ wins
/// the main; trips rank above two pair", and the unmatched 12 as a return "not an award".
#[test]
fn after_the_reveal_help_accounts_for_each_pot_and_lists_returns_apart() {
    use Category::{ThreeOfAKind, TwoPair};
    let hand = a_calls(key_deal());
    let to_a = Return {
        seat: Seat::A,
        amount: 12,
    };
    let paid = |chips: &[(Seat, u32)]| chips.iter().copied().collect::<BTreeMap<_, _>>();
    let side = Pot {
        name: PotName::Side(1),
        amount: 136,
        contributions: paid(&[(Seat::A, 68), (Seat::C, 68)]),
        eligible: vec![Seat::A, Seat::C],
    };
    let main = Pot {
        name: PotName::Main,
        amount: 98,
        contributions: paid(&[(Seat::A, 32), (Seat::B, 32), (Seat::C, 32), (Seat::D, 2)]),
        eligible: vec![Seat::A, Seat::B, Seat::C],
    };
    let as_two_pair = five(TwoPair, "A♣ A♥ 6♣ 6♠ K♦");
    let cs_two_pair = five(TwoPair, "A♦ A♥ 6♣ 6♠ K♦");
    let bs_sixes = five(ThreeOfAKind, "6♥ 6♣ 6♠ A♥ K♦");
    for seat in SEATS {
        let help = help_now(&hand, seat);
        assert_eq!(help.returns, [to_a]);
        let pots: Vec<&Pot> = help.awarded.iter().map(|awarded| &awarded.pot).collect();
        assert_eq!(pots, [&side, &main]);

        // Who was awarded what, with which five, against whom, and what decided it.
        let mut awards = Vec::new();
        for awarded in &help.awarded {
            for award in &awarded.awards {
                let AwardReason::StrongestBestFive { best_five, against } = &award.reason else {
                    panic!("both pots went to the strongest cards");
                };
                let against: Vec<_> = against
                    .iter()
                    .map(|other| (other.rival, other.best_five, other.first_difference))
                    .collect();
                awards.push((award.seat, award.amount, *best_five, against));
            }
        }
        let over_two_pair = category_decides(ThreeOfAKind, TwoPair);
        let expected = [
            (Seat::A, 68, as_two_pair, vec![(Seat::C, cs_two_pair, None)]),
            (Seat::C, 68, cs_two_pair, vec![(Seat::A, as_two_pair, None)]),
            (
                Seat::B,
                98,
                bs_sixes,
                vec![
                    (Seat::A, as_two_pair, over_two_pair),
                    (Seat::C, cs_two_pair, over_two_pair),
                ],
            ),
        ];
        assert_eq!(awards, expected);
        assert_eq!(help.stacks, stacks([168, 98, 68, 198]));
    }
}

/// Each pot is in help once it is awarded, and the return as soon as it is made.
#[test]
fn returns_and_awards_appear_in_help_when_they_happen() {
    let hand = a_calls(key_deal());
    let history = view(&hand.evening, Seat::A).history;
    for moment in hand.moments() {
        let help = Help::of(&hand.evening.view_at(Seat::A, moment).unwrap());
        let so_far = &history[..moment.position];
        let returns = so_far.iter().filter(|e| matches!(e, Event::Returned(_)));
        let awards = so_far.iter().filter(|e| matches!(e, Event::PotAwarded(_)));
        assert_eq!(help.returns.len(), returns.count());
        assert_eq!(help.awarded.len(), awards.count());
    }
}

/// Key, "Settlement": "On the turn the private nine and eight were the first difference after the
/// aces, king and jack. The river removes that difference." On the flop the same two cards are
/// the first difference after the aces and the jack.
#[test]
fn help_compares_a_and_c_on_the_board_as_it_lay_on_the_turn() {
    let hand = a_calls(key_deal());
    let help = help_now(&hand, Seat::A);
    let c = help
        .shown
        .iter()
        .find(|shown| shown.seat == Seat::C)
        .unwrap();
    assert_eq!(c.private_cards, cards("A♦ 8♣"));
    let nine_over_eight = |position| {
        Some(Ahead {
            seat: Seat::A,
            by: Difference::Rank {
                position,
                stronger: Rank::Nine,
                weaker: Rank::Eight,
            },
        })
    };
    let expected = [
        Compared {
            round: BettingRound::Flop,
            own: five(Category::OnePair, "A♣ A♥ J♠ 9♦ 6♣"),
            theirs: five(Category::OnePair, "A♦ A♥ J♠ 8♣ 6♣"),
            ahead: nine_over_eight(3),
        },
        Compared {
            round: BettingRound::Turn,
            own: five(Category::OnePair, "A♣ A♥ K♦ J♠ 9♦"),
            theirs: five(Category::OnePair, "A♦ A♥ K♦ J♠ 8♣"),
            ahead: nine_over_eight(4),
        },
        Compared {
            round: BettingRound::River,
            own: five(Category::TwoPair, "A♣ A♥ 6♣ 6♠ K♦"),
            theirs: five(Category::TwoPair, "A♦ A♥ 6♣ 6♠ K♦"),
            ahead: None,
        },
    ];
    assert_eq!(c.boards, expected);
    // B fell behind until the third six. D's cards stay concealed, so nothing compares them.
    let seats: Vec<Seat> = help.shown.iter().map(|shown| shown.seat).collect();
    assert_eq!(seats, [Seat::B, Seat::C]);
    let ahead: Vec<Option<Seat>> = help.shown[0]
        .boards
        .iter()
        .map(|compared| compared.ahead.map(|ahead| ahead.seat))
        .collect();
    assert_eq!(ahead, [Some(Seat::A), Some(Seat::A), Some(Seat::B)]);
}

/// Key, "If A folds instead": "A's current help can explain B's win in the original deal or C's
/// win in the alternate B deal", and with D's cards changed it "is identical to that of the
/// original deal".
#[test]
fn after_folding_as_help_explains_who_took_the_pot() {
    use Category::{OnePair, ThreeOfAKind, TwoPair};
    let expected = [
        (key_deal(), Seat::B, Seat::C, ThreeOfAKind, TwoPair),
        (deal_with_b_changed(), Seat::C, Seat::B, TwoPair, OnePair),
        (
            deal_with_d_changed(),
            Seat::B,
            Seat::C,
            ThreeOfAKind,
            TwoPair,
        ),
    ];
    for (deal, winner, loser, stronger, weaker) in expected {
        let hand = a_folds(deal);
        let help = help_now(&hand, Seat::A);
        let [awarded] = &help.awarded[..] else {
            panic!("there is one pot");
        };
        assert_eq!(awarded.pot.amount, 88);
        assert_eq!(awarded.pot.eligible, [Seat::B, Seat::C]);
        let [award] = &awarded.awards[..] else {
            panic!("one member took it");
        };
        assert_eq!((award.seat, award.amount), (winner, 88));
        let AwardReason::StrongestBestFive { best_five, against } = &award.reason else {
            panic!("B and C compare their cards");
        };
        assert_eq!(best_five.category, stronger);
        assert_eq!(against[0].rival, loser);
        let decided = category_decides(stronger, weaker);
        assert_eq!(against[0].first_difference, decided);
        // A's own cards are still described, and still win nothing.
        assert_eq!(help.standing, Standing::Folded);
        let own = made(&help).best_five.name();
        assert_eq!(own, name(TwoPair, &[Rank::Ace, Rank::Six]));
    }
    let as_help = |deal| help_now(&a_folds(deal), Seat::A);
    assert_eq!(as_help(deal_with_d_changed()), as_help(key_deal()));
}
