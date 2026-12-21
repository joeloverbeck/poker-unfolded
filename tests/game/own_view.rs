//! Each member's own view, at every moment of the answer key's staged hand and fold branch: what
//! it holds, what it never holds, and that it reads the same later.

use std::collections::BTreeMap;

use poker_unfolded::{
    Action, Award, AwardReason, AwardedPot, BestFive, BettingRound, Category, Choice, ClosedBy,
    Comparison, Difference, Event, Moment, Pot, PotName, Seat, Settlement, Status, View,
};

use crate::detector::{Detector, twins};
use crate::key_hands::{
    PlayedHand, a_calls, a_folds, deal_with_b_changed, deal_with_d_changed, key_deals, key_hands,
    start,
};
use crate::support::{
    SEATS, call_for, cards, cost, everything_readable, key_deal, view, view_after, views,
};

/// The view the member at `seat` had at `moment`, read after the settlement.
fn view_at(hand: &PlayedHand, seat: Seat, moment: Moment) -> View {
    hand.evening.view_at(seat, moment).expect("a past moment")
}

/// The same moment read later, with everything that has happened since, is the same view.
#[test]
fn an_earlier_view_reads_later_as_it_did_at_the_time() {
    for hand in key_hands() {
        let mut evening = start(&hand.deal);
        let mut at_the_time = Vec::new();
        for submission in &hand.submissions {
            at_the_time.extend(views(&evening));
            // `everything_readable` goes from the first moment on, so the readings so far
            // must be the beginning of all later ones.
            let earlier = everything_readable(&evening);
            evening.submit(*submission).unwrap();
            assert_eq!(everything_readable(&evening)[..earlier.len()], earlier);
        }
        assert!(view(&evening, Seat::A).settlement.is_some());
        assert_eq!(at_the_time.len(), 4 * hand.submissions.len());
        for view in at_the_time {
            assert_eq!(evening.view_at(view.seat, view.moment), Some(view));
        }
    }
}

/// Key, "Complete diagnostic deal": "Preserve all public actions and the board", and "The hand
/// as each member can see it": "Only B's own private input changes until the reveal."
#[test]
fn with_bs_cards_changed_nobody_else_sees_a_difference_before_the_reveal() {
    let (original, changed) = (a_calls(key_deal()), a_calls(deal_with_b_changed()));
    let reveal = original.before_the_reveal();
    assert_eq!(changed.before_the_reveal(), reveal);
    // Key, "Turn order and amounts": two blinds, eleven legal actions, the return, and the
    // flop, turn and river.
    assert_eq!(reveal.position, 2 + 11 + 1 + 3);

    for moment in original.moments().take_while(|moment| *moment <= reveal) {
        for seat in [Seat::A, Seat::C, Seat::D] {
            let expected = view_at(&original, seat, moment);
            assert_eq!(view_at(&changed, seat, moment), expected);
        }
        let mut b = view_at(&changed, Seat::B, moment);
        let expected = view_at(&original, Seat::B, moment);
        // The blinds come before the cards.
        let dealt = moment.position >= 2;
        assert_eq!(b.private_cards, dealt.then(|| cards("Q♥ 5♥")));
        b.private_cards = expected.private_cards;
        assert_eq!(b, expected);
    }
}

/// Key, "Settlement": "In the alternate B deal, B's single pair loses to both A and C, so they
/// split 98 for 49 each in addition to the side-pot awards", and the column "Alternate B final".
#[test]
fn with_bs_cards_changed_a_and_c_split_the_main_pot() {
    let hand = a_calls(deal_with_b_changed());
    for seat in SEATS {
        let settlement = view(&hand.evening, seat).settlement.unwrap();
        let awards: Vec<_> = settlement
            .pots
            .iter()
            .map(|awarded| {
                let awards = awarded
                    .awards
                    .iter()
                    .map(|award| (award.seat, award.amount));
                (awarded.pot.name, awarded.pot.amount, awards.collect())
            })
            .collect();
        let each = |chips| vec![(Seat::A, chips), (Seat::C, chips)];
        let expected = [
            (PotName::Side(1), 136, each(68)),
            (PotName::Main, 98, each(49)),
        ];
        assert_eq!(awards, expected);
        assert_eq!(settlement.closing_stacks, stacks([217, 0, 117, 198]));
    }

    let settlement = view(&hand.evening, Seat::A).settlement.unwrap();
    for award in &settlement.pots[1].awards {
        let AwardReason::StrongestBestFive { against, .. } = &award.reason else {
            panic!("three members showed their cards for the main pot");
        };
        let b = against.iter().find(|other| other.rival == Seat::B).unwrap();
        let two_pair_over_one = Difference::Category {
            stronger: Category::TwoPair,
            weaker: Category::OnePair,
        };
        assert_eq!(b.first_difference, Some(two_pair_over_one));
        // The key gives B "pair 6 6 A K Q at the river".
        assert_eq!(b.best_five, pair_of_sixes());
    }
}

/// Key, "The hand as each member can see it": "Varying D's hidden cards leaves the settlement
/// and public history identical as well." Both are part of every view.
#[test]
fn with_ds_cards_changed_nobody_else_ever_sees_a_difference() {
    for play in [a_calls, a_folds] {
        let (original, changed) = (play(key_deal()), play(deal_with_d_changed()));
        assert_eq!(
            view(&changed.evening, Seat::A).moment,
            view(&original.evening, Seat::A).moment
        );
        for moment in original.moments() {
            for seat in [Seat::A, Seat::B, Seat::C] {
                let expected = view_at(&original, seat, moment);
                assert_eq!(view_at(&changed, seat, moment), expected);
            }
            let mut d = view_at(&changed, Seat::D, moment);
            let expected = view_at(&original, Seat::D, moment);
            let dealt = moment.position >= 2;
            assert_eq!(d.private_cards, dealt.then(|| cards("Q♣ T♣")));
            d.private_cards = expected.private_cards;
            assert_eq!(d, expected);
        }
    }
}

/// The closing stacks of A, B, C and D.
fn stacks(chips: [u32; 4]) -> BTreeMap<Seat, u32> {
    let stacks: BTreeMap<Seat, u32> = SEATS.into_iter().zip(chips).collect();
    assert_eq!(stacks.values().sum::<u32>(), 532);
    stacks
}

/// Key, "The hand as each member can see it": B's river hand with Q♥ 5♥. The board's sixes,
/// ace and king are those of the "Complete diagnostic deal".
fn pair_of_sixes() -> BestFive {
    BestFive {
        category: Category::OnePair,
        cards: cards("6♣ 6♠ A♥ K♦ Q♥"),
    }
}

/// Key, "If A folds instead": A faces 10 more with 20 in and 178 behind, and folds.
fn as_fold() -> Event {
    Event::Acted {
        seat: Seat::A,
        action: Action::Fold,
        cost: cost(20, 0, 20, 178),
    }
}

/// A's view at the four moments of the key's fold branch: before folding, right after it, on
/// the turn and on the river before the reveal.
///
/// One submission carries the hand from the fold to the last award, so the last three moments
/// cannot be read before the settlement exists.
fn key_moments(hand: &PlayedHand) -> [View; 4] {
    let dealt = |round, card| Event::BoardDealt {
        round,
        cards: cards::<1>(card).to_vec(),
    };
    let after = |event| view_after(&hand.evening, Seat::A, &event);
    let folded = after(as_fold());
    let deciding = Moment {
        position: folded.moment.position - 1,
        ..folded.moment
    };
    let river = after(dealt(BettingRound::River, "6♠"));
    assert_eq!(river.moment, hand.before_the_reveal());
    [
        view_at(hand, Seat::A, deciding),
        folded,
        after(dealt(BettingRound::Turn, "K♦")),
        river,
    ]
}

/// Key, "If A folds instead", the table of moments: "in all three deals".
#[test]
fn when_a_folds_a_sees_the_same_in_all_three_deals_at_the_keys_four_moments() {
    let expected = key_moments(&a_folds(key_deal()));
    for hand in key_deals().map(a_folds) {
        // The first moment is also a decision, so it can be read before the fold.
        let mut evening = start(&hand.deal);
        let (fold, before) = hand.submissions.split_last().unwrap();
        for submission in before {
            evening.submit(*submission).unwrap();
        }
        assert_eq!(view(&evening, Seat::A), expected[0]);

        evening.submit(*fold).unwrap();
        for expected in &expected {
            let read_first = evening.view_at(Seat::A, expected.moment);
            assert_eq!(read_first.as_ref(), Some(expected));
        }
        assert_eq!(
            everything_readable(&evening),
            everything_readable(&hand.evening)
        );
        assert_eq!(key_moments(&hand), expected);
    }
}

/// Key, "If A folds instead", the table of moments and the column "Stack after fold".
#[test]
fn when_a_folds_as_view_holds_what_the_key_gives_at_its_four_moments() {
    let [deciding, folded, turn, river] = key_moments(&a_folds(key_deal()));

    let choices = deciding.choices.unwrap();
    assert_eq!(choices.fold, cost(20, 0, 20, 178));
    assert_eq!(choices.call, call_for(cost(20, 10, 30, 168)));
    let not_reopened = ClosedBy::NotReopened {
        risen_by: 10,
        full_increment: 20,
    };
    assert_eq!(choices.raise, Choice::Closed(not_reopened));
    assert_eq!(deciding.members[&Seat::A].status, Status::In);
    assert_eq!(deciding.pot.total(), 88);
    assert_eq!(deciding.board, cards::<3>("A♥ J♠ 6♣"));

    assert_eq!(folded.board, deciding.board);
    assert_eq!(turn.board, cards::<4>("A♥ J♠ 6♣ K♦"));
    assert_eq!(river.board, cards::<5>("A♥ J♠ 6♣ K♦ 6♠"));
    for view in [folded, turn, river] {
        let stacks = view.members.values().map(|member| member.stack);
        assert_eq!(stacks.collect::<Vec<_>>(), [178, 0, 68, 198]);
        assert_eq!(view.pot.total(), 88);
        // "The award is still unknown."
        assert_eq!(view.settlement, None);
    }
}

/// Key, "If A folds instead": A "has no wagering choices or eligibility, and can watch", and
/// "Only A sees A's private cards". This holds from the fold until after the settlement.
#[test]
fn after_folding_a_keeps_their_own_cards_and_can_win_no_pot() {
    for hand in key_deals().map(a_folds) {
        let folded = view_after(&hand.evening, Seat::A, &as_fold()).moment;
        for moment in hand.moments().filter(|moment| *moment >= folded) {
            let view = view_at(&hand, Seat::A, moment);
            assert_eq!(view.private_cards, Some(cards("A♣ 9♦")));
            assert_eq!(view.choices, None);
            assert_eq!(view.members[&Seat::A].status, Status::Folded);

            let settled = view.settlement.iter().flat_map(|settled| &settled.pots);
            let pots: Vec<&Pot> = view.pots.iter().chain(settled.map(|p| &p.pot)).collect();
            let [pot] = pots[..] else {
                panic!("there is one pot, before and after its award");
            };
            assert_eq!(pot.eligible, [Seat::B, Seat::C]);
        }
    }
}

/// Key, "If A folds instead": "no further betting decision is needed. Deal K♦ and then 6♠ and
/// reveal B and C together."
#[test]
fn when_a_folds_nobody_decides_again_and_b_and_c_show_together() {
    let hand = a_folds(key_deal());
    let folded = view_after(&hand.evening, Seat::A, &as_fold());
    let fold = folded.moment.position - 1;
    let dealt = |round, card| Event::BoardDealt {
        round,
        cards: cards::<1>(card).to_vec(),
    };
    let shown = BTreeMap::from([(Seat::B, cards("6♥ 5♥")), (Seat::C, cards("A♦ 8♣"))]);
    for seat in SEATS {
        let last = view(&hand.evening, seat);
        let [then @ .., Event::PotAwarded(_)] = &last.history[fold..] else {
            panic!("the hand ends with an award");
        };
        let expected = [
            as_fold(),
            dealt(BettingRound::Turn, "K♦"),
            dealt(BettingRound::River, "6♠"),
            Event::Showdown {
                private_cards: shown.clone(),
            },
        ];
        assert_eq!(then, expected);

        let reveal = hand.before_the_reveal();
        for moment in hand.moments().filter(|moment| *moment >= folded.moment) {
            let view = view_at(&hand, seat, moment);
            assert_eq!(view.decision, None);
            assert_eq!(view.choices, None);
            for (other, member) in &view.members {
                let public = shown.get(other).filter(|_| moment > reveal);
                assert_eq!(member.revealed_cards.as_ref(), public);
            }
        }
    }
}

/// Key, "If A folds instead": the table of stacks and awards, "forming one pot of 88", "There is
/// no unmatched excess", and "B wins with three sixes against C's two pair. With B's alternate
/// Q♥ 5♥, C wins all 88 with two pair against one pair."
#[test]
fn when_a_folds_one_pot_of_88_goes_to_b_or_with_bs_cards_changed_to_c() {
    let trips = BestFive {
        category: Category::ThreeOfAKind,
        cards: cards("6♥ 6♣ 6♠ A♥ K♦"),
    };
    let two_pair = BestFive {
        category: Category::TwoPair,
        cards: cards("A♦ A♥ 6♣ 6♠ K♦"),
    };
    let settled = |winner, best_five: BestFive, rival, theirs: BestFive, closing| Settlement {
        returns: vec![],
        pots: vec![AwardedPot {
            pot: Pot {
                name: PotName::Main,
                amount: 88,
                contributions: BTreeMap::from([
                    (Seat::A, 22),
                    (Seat::B, 32),
                    (Seat::C, 32),
                    (Seat::D, 2),
                ]),
                eligible: vec![Seat::B, Seat::C],
            },
            awards: vec![Award {
                seat: winner,
                amount: 88,
                reason: AwardReason::StrongestBestFive {
                    best_five,
                    against: vec![Comparison {
                        rival,
                        best_five: theirs,
                        first_difference: Some(Difference::Category {
                            stronger: best_five.category,
                            weaker: theirs.category,
                        }),
                    }],
                },
            }],
        }],
        closing_stacks: stacks(closing),
    };
    let to_b = settled(Seat::B, trips, Seat::C, two_pair, [178, 88, 68, 198]);
    let to_c = settled(
        Seat::C,
        two_pair,
        Seat::B,
        pair_of_sixes(),
        [178, 0, 156, 198],
    );
    for (deal, expected) in [
        (key_deal(), &to_b),
        (deal_with_b_changed(), &to_c),
        (deal_with_d_changed(), &to_b),
    ] {
        let hand = a_folds(deal);
        for seat in SEATS {
            assert_eq!(
                view(&hand.evening, seat).settlement.as_ref(),
                Some(expected)
            );
        }
    }
}

/// The key's six hands, and one that everybody folds to B. Author-derived from "an uncontested
/// winner's cards stay private" in the rules: that one shows nobody's cards.
fn every_hand() -> Vec<PlayedHand> {
    let folds = [Seat::C, Seat::D, Seat::A].map(|seat| (seat, Action::Fold));
    let mut hands = key_hands();
    hands.push(PlayedHand::new(key_deal(), &folds));
    hands
}

/// Key, "The hand as each member can see it" and "If A folds instead", and "House information
/// boundary" in the rules. The detector's own tests show that it can object.
#[test]
fn every_view_holds_what_its_member_may_know_and_nothing_concealed() {
    for hand in every_hand() {
        let detector = Detector::of(&hand);
        for moment in hand.moments() {
            for seat in SEATS {
                let view = view_at(&hand, seat, moment);
                assert_eq!(detector.objections(seat, moment, &view), [], "{view:#?}");
            }
        }
    }
}

/// "House information boundary" in the rules: "Concealed cards of other members, burn cards,
/// deck order, opponent notes and future events cannot affect it". The printed form is compared
/// as well, so that neither equality nor printing can hide a difference.
#[test]
fn no_concealed_card_changes_a_view_in_any_way() {
    for hand in every_hand() {
        for moment in hand.moments() {
            for seat in SEATS {
                let expected = view_at(&hand, seat, moment);
                let printed = format!("{expected:?}");
                for twin in twins(&hand, seat, moment) {
                    let view = twin.view_at(seat, moment).unwrap();
                    assert_eq!(view, expected);
                    assert_eq!(format!("{view:?}"), printed);
                }
            }
        }
    }
}

/// Two evenings with the same submissions. In one, everything is read twice at every decision.
/// In the other, nothing is read before the end.
#[test]
fn reading_views_changes_nothing() {
    for hand in key_hands() {
        let (mut read, mut unread) = (start(&hand.deal), start(&hand.deal));
        for submission in &hand.submissions {
            let first = everything_readable(&read);
            assert_eq!(everything_readable(&read), first);
            assert_eq!(read.submit(*submission), unread.submit(*submission));
        }
        assert_eq!(everything_readable(&read), everything_readable(&unread));
    }
}
