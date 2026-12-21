//! Help comes from one view and from nothing else: no concealed card changes it, it reads the
//! same later, and asking for it changes nothing.

use std::collections::BTreeSet;

use poker_unfolded::{Action, BettingRound, Help, Moment, Seat, View};

use crate::detector::{Detector, twins};
use crate::help::help_on;
use crate::key_hands::{PlayedHand, a_calls, a_folds, key_deals, key_hands, start};
use crate::support::{SEATS, everything_readable, key_deal, views};

fn help_at(hand: &PlayedHand, seat: Seat, moment: Moment) -> Help {
    Help::of(&hand.evening.view_at(seat, moment).expect("a past moment"))
}

/// Each way to play the key's table: to the showdown, to a showdown A has folded before, and to
/// B's uncontested win. Author-derived from "an uncontested winner's cards stay private": the
/// last one shows nobody's cards.
fn every_line_of_play() -> [PlayedHand; 3] {
    let folds = [Seat::C, Seat::D, Seat::A].map(|seat| (seat, Action::Fold));
    [
        a_calls(key_deal()),
        a_folds(key_deal()),
        PlayedHand::new(key_deal(), &folds),
    ]
}

/// "House information boundary" in the rules: "Concealed cards of other members, burn cards,
/// deck order, opponent notes and future events cannot affect it, including on a revisit after
/// folding or later in the hand". Every member asks at every moment, over every set of
/// concealed cards.
#[test]
fn no_concealed_card_changes_anyones_help_at_any_moment() {
    for hand in every_line_of_play() {
        for moment in hand.moments() {
            for seat in SEATS {
                let expected = help_at(&hand, seat, moment);
                let printed = format!("{expected:?}");
                for twin in twins(&hand, seat, moment) {
                    let help = Help::of(&twin.view_at(seat, moment).unwrap());
                    assert_eq!(help, expected);
                    assert_eq!(format!("{help:?}"), printed);
                }
            }
        }
    }
}

/// Key, "The hand as each member can see it": "A's stages, including a revisit of the flop after
/// settlement, use the same own cards, then-visible board, actions and statuses in each deal."
#[test]
fn as_help_is_the_same_in_the_keys_three_deals_until_the_reveal() {
    for play in [a_calls, a_folds] {
        let [original, b_changed, d_changed] = key_deals().map(play);
        for moment in original.moments() {
            let expected = help_at(&original, Seat::A, moment);
            // "Folded D's hand is never revealed."
            assert_eq!(help_at(&d_changed, Seat::A, moment), expected);
            if moment <= original.before_the_reveal() {
                assert_eq!(help_at(&b_changed, Seat::A, moment), expected);
            }
        }
    }
}

/// Key, "The hand as each member can see it" and "If A folds instead": revisiting the flop after
/// settlement gives "the same corresponding explanation across all three deals".
#[test]
fn help_for_an_earlier_decision_reads_as_it_did_then() {
    let mut on_the_flop = Vec::new();
    for hand in key_hands() {
        let mut evening = start(&hand.deal);
        let mut at_the_time = Vec::new();
        for submission in &hand.submissions {
            at_the_time.extend(views(&evening).iter().map(|v| (v.clone(), Help::of(v))));
            evening.submit(*submission).unwrap();
        }
        for (view, help) in at_the_time {
            let again: View = evening.view_at(view.seat, view.moment).unwrap();
            assert_eq!(Help::of(&again), help);
        }
        on_the_flop.push(help_on(&hand, Seat::A, BettingRound::Flop));
    }
    on_the_flop.dedup();
    assert_eq!(on_the_flop.len(), 1);
}

/// "Reading help [...] cannot commit a bet, fold or advance the turn." Two evenings with the same
/// submissions: in one, every member asks for help at every decision.
#[test]
fn asking_for_help_changes_nothing() {
    for hand in key_hands() {
        let (mut asked, mut unasked) = (start(&hand.deal), start(&hand.deal));
        for submission in &hand.submissions {
            let before = everything_readable(&asked);
            for view in &before {
                assert_eq!(Help::of(view), Help::of(view));
            }
            assert_eq!(everything_readable(&asked), before);
            assert_eq!(asked.submit(*submission), unasked.submit(*submission));
        }
        assert_eq!(everything_readable(&asked), everything_readable(&unasked));
    }
}

/// "House information boundary" in the rules. The lists of possibilities name unseen cards on
/// purpose, and `every_name_stands_for_a_card_that_is_unseen` covers them. Nothing else in help
/// may name a card its member cannot know.
#[test]
fn help_names_no_concealed_card_outside_its_possibilities() {
    for hand in key_hands() {
        let detector = Detector::of(&hand);
        for moment in hand.moments() {
            for seat in SEATS {
                let mut help = help_at(&hand, seat, moment);
                if let Some(made) = &mut help.made_hand {
                    made.improved_by = None;
                    made.beaten_by = None;
                }
                assert_eq!(detector.concealed_in(seat, moment, &help), []);
            }
        }
    }
}

/// Help "holds no odds, percentages, counts of cards or holdings, grades, suggested actions or
/// suggested sizes" (#22, from "There are no odds, grades, strategic bet sizes or recommended
/// actions" in the rules). What help says of cards holds no number at all, and every other
/// number in it is one its view shows. A new field has to be added here before this compiles.
#[test]
fn help_holds_no_number_of_its_own() {
    for hand in key_hands() {
        for moment in hand.moments() {
            for seat in SEATS {
                let view = hand.evening.view_at(seat, moment).unwrap();
                let Help {
                    seat: _,
                    names: _,
                    round: _,
                    board,
                    private_cards,
                    made_hand,
                    order_of_hands,
                    answering,
                    pot,
                    commitment,
                    stacks,
                    standing,
                    returns,
                    awarded,
                    shown,
                } = Help::of(&view);
                let cards = format!("{board:?} {private_cards:?} {made_hand:?} {order_of_hands:?}");
                assert_eq!(numbers_in(&cards), BTreeSet::new(), "{cards}");
                let chips = format!(
                    "{answering:?} {pot:?} {commitment:?} {stacks:?} {standing:?} {returns:?} \
                     {awarded:?}"
                );
                let seen = numbers_in(&format!("{view:?}"));
                assert!(numbers_in(&chips).is_subset(&seen), "{chips}");
                // A comparison says at which of the five cards it stopped.
                let places: BTreeSet<u32> = (0..5).collect();
                assert!(numbers_in(&format!("{shown:?}")).is_subset(&places));
            }
        }
    }
}

fn numbers_in(text: &str) -> BTreeSet<u32> {
    let digits = text.split(|c: char| !c.is_ascii_digit());
    digits.filter_map(|digits| digits.parse().ok()).collect()
}
