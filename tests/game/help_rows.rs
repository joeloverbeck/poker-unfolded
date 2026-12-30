//! What help says of each category of the order of hands: whether a rival could have it now, and
//! whether it would beat the member then. Issue #216: "The rows count every kind that could beat the
//! owner, also those that no panel shows." The hands are those of the ticket, and what each of them can
//! meet is author-derived from "High-hand order" in the rules.

use poker_unfolded::{BettingRound, Category, Help, InARivalsHand, Seat};

use crate::key_hands::{a_calls, a_folds, a_holding, everyone_folds_to_b, help_on, made};
use crate::support::{cards, key_deal, view};

use BettingRound::{Flop, River, Turn};
use Category::*;

/// The categories that are a threat, and those that a rival could have and lose with, each from the
/// strongest down. Every other is impossible.
fn rows(help: &Help) -> [Vec<Category>; 2] {
    let rows = made(help).in_a_rivals_hand.as_ref();
    let rows = rows.expect("a rival holds concealed cards");
    assert_eq!(rows.len(), 9, "{rows:?}");
    [InARivalsHand::Threat, InARivalsHand::NoThreat].map(|wanted| {
        let such = rows.iter().rev().filter(|(_, it)| **it == wanted);
        such.map(|(category, _)| *category).collect()
    })
}

/// The ticket's table. On 4♣ J♦ 7♠ J♣ Q♥ the board has a pair, so nobody has high card, and no four of
/// its ranks lie within five. K♥ Q♦ is ace high on each of its two boards, and the 3♠ makes 5 4 3 2 A
/// possible for a four and a two.
#[test]
fn every_category_is_a_threat_or_none_or_impossible() {
    let hands = [
        (
            "T♦ 4♦",
            "4♣ J♦ 7♠ J♣ Q♥",
            River,
            [
                vec![FourOfAKind, FullHouse, ThreeOfAKind, TwoPair],
                vec![OnePair],
            ],
        ),
        (
            "8♦ 4♠",
            "8♣ Q♥ A♦ 9♣ 2♥",
            River,
            [
                vec![Straight, ThreeOfAKind, TwoPair, OnePair],
                vec![HighCard],
            ],
        ),
        (
            "K♥ Q♦",
            "A♣ T♣ 6♣ 5♦ 3♠",
            River,
            [
                vec![Flush, Straight, ThreeOfAKind, TwoPair, OnePair],
                vec![HighCard],
            ],
        ),
        (
            "K♥ Q♦",
            "A♣ T♣ 6♣ 5♦ 3♠",
            Turn,
            [vec![Flush, ThreeOfAKind, TwoPair, OnePair], vec![HighCard]],
        ),
        (
            "K♠ 6♠",
            "8♥ J♥ A♠ 2♦ 2♣",
            Flop,
            [vec![ThreeOfAKind, TwoPair, OnePair, HighCard], vec![]],
        ),
    ];
    for (own, board, round, expected) in hands {
        let help = help_on(&a_holding(own, board), Seat::A, round);
        assert_eq!(rows(&help), expected, "{own} on {board}, {round:?}");
    }
}

/// What the words of a panel can say of pairs, such as "a pair, 10s or higher", is true of "every pair that a
/// rival could hold, also for one that makes more than the panel's name". The first three hands are those of
/// the table. There jacks and fours beat J J 4 4 because they match the board, and twos and eights beat a
/// pair of eights so. In the last hand nobody can have two nines, since the board has three, and two sevens
/// make the full house that A has.
#[test]
fn every_pair_that_a_rival_could_hold_beats_you_or_does_not() {
    let hands = [
        ("T♦ 4♦", "4♣ J♦ 7♠ J♣ Q♥", "456789TJQKA", "23"),
        ("8♦ 4♠", "8♣ Q♥ A♦ 9♣ 2♥", "289TJQKA", "34567"),
        ("K♥ Q♦", "A♣ T♣ 6♣ 5♦ 3♠", "23456789TJQKA", ""),
        ("7♥ 6♠", "9♦ 9♠ 7♠ Q♥ 9♣", "8TJQKA", "234567"),
    ];
    for (own, board, beat, do_not) in hands {
        let help = help_on(&a_holding(own, board), Seat::A, River);
        let pairs = made(&help).pairs_of_a_rival.as_ref();
        let pairs = pairs.expect("a rival holds concealed cards");
        let that = |wanted: bool| {
            let such = pairs.iter().filter(|(_, beats)| **beats == wanted);
            such.map(|(rank, _)| *rank).collect::<Vec<_>>()
        };
        let ranks = |of: &str| {
            let of_spades = of
                .chars()
                .map(|rank| cards::<1>(&format!("{rank}♠"))[0].rank);
            of_spades.collect::<Vec<_>>()
        };
        assert_eq!(that(true), ranks(beat), "{own} on {board}");
        assert_eq!(that(false), ranks(do_not), "{own} on {board}");
    }
}

/// "After a fold" the cards are still the member's, so the rows stay: the fold on the flop of the key's
/// hand changes nothing about what a rival could have on it.
#[test]
fn the_rows_are_the_same_after_a_fold() {
    let [calls, folds] = [a_calls(key_deal()), a_folds(key_deal())];
    for round in [Turn, River] {
        let [called, folded] = [&calls, &folds].map(|hand| rows(&help_on(hand, Seat::A, round)));
        assert_eq!(called, folded, "{round:?}");
    }
}

/// "Before the flop, and where no rival holds concealed cards, no row is marked or faint."
#[test]
fn there_is_none_before_the_flop_or_once_nobody_conceals_a_card() {
    let shown = Help::of(&view(&a_calls(key_deal()).evening, Seat::A));
    assert_eq!(made(&shown).in_a_rivals_hand, None);
    assert_eq!(made(&shown).pairs_of_a_rival, None);
    let before_the_flop = Help::of(&view(&everyone_folds_to_b().evening, Seat::A));
    assert_eq!(before_the_flop.made_hand, None);
}
