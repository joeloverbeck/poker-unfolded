//! Help as plain text. No test here compares a sentence: the wording is the window's to settle.
//! These read the text for what it must never hold.

use std::collections::BTreeSet;

use poker_unfolded::{Action, BettingRound, Help, Seat, View};

use crate::help::{a_holding, help_on};
use crate::key_hands::{PlayedHand, key_hands};
use crate::support::{SEATS, everything_readable, key_deal};

/// Every view of the key's hands, and of one that everybody folds to B.
fn every_view() -> Vec<View> {
    let folds = [Seat::C, Seat::D, Seat::A].map(|seat| (seat, Action::Fold));
    let mut hands = key_hands();
    hands.push(PlayedHand::new(key_deal(), &folds));
    let views = hands.iter().map(|hand| everything_readable(&hand.evening));
    views.flatten().collect()
}

/// The numbers in `text`, apart from the ranks of cards such as "9♦" and "10♣".
fn numbers_in(text: &str) -> BTreeSet<u32> {
    let mut numbers = BTreeSet::new();
    let mut digits = String::new();
    for letter in text.chars().chain([' ']) {
        if letter.is_ascii_digit() {
            digits.push(letter);
            continue;
        }
        if !"♣♦♥♠".contains(letter) {
            numbers.extend(digits.parse::<u32>());
        }
        digits.clear();
    }
    numbers
}

/// #22: help holds no "counts of cards or holdings". The text about the cards has no number in
/// it at all.
#[test]
fn the_text_about_the_cards_holds_no_number() {
    let own_and_board = [
        ("A♥ 9♥", "K♥ 4♥ 7♠ 2♣ 2♦"),
        ("9♥ 4♣", "K♥ 8♥ 3♥ 2♥ 9♣"),
        ("A♣ Q♦", "A♥ K♠ K♣ 2♦ Q♥"),
        ("2♥ 3♦", "A♠ K♠ Q♠ J♠ T♠"),
    ];
    let mut helps: Vec<Help> = every_view().iter().map(Help::of).collect();
    for (own, board) in own_and_board {
        let hand = a_holding(own, board);
        for round in [BettingRound::Flop, BettingRound::Turn, BettingRound::River] {
            helps.extend(SEATS.map(|seat| help_on(&hand, seat, round)));
        }
    }
    for help in helps {
        let private_cards = help.private_cards.iter().map(ToString::to_string);
        let made_hand = help.made_hand.iter().map(ToString::to_string);
        for text in private_cards.chain(made_hand) {
            assert_eq!(numbers_in(&text), BTreeSet::new(), "{text}");
        }
        assert_eq!(
            numbers_in(&help.order_of_hands.to_string()),
            BTreeSet::new()
        );
    }
}

/// Every other number in the text is a number of chips that the member's view shows.
#[test]
fn the_text_holds_no_number_that_the_view_does_not_show() {
    for view in every_view() {
        let text = Help::of(&view).to_string();
        let mut shown = numbers_in(&format!("{view:?}"));
        shown.insert(view.pot.total());
        assert!(numbers_in(&text).is_subset(&shown), "{text}");
    }
}

/// #22: "no odds, percentages, [...] grades, suggested actions or suggested sizes". A list of
/// words cannot prove that. It only catches the plainest ways to break it.
#[test]
fn the_text_uses_no_word_of_odds_or_advice() {
    let never = [
        "%",
        "percent",
        "odds",
        "chance",
        "probab",
        "likely",
        "outs",
        "should",
        "recommend",
        "advise",
        "suggest",
        "try ",
    ];
    for view in every_view() {
        let text = Help::of(&view).to_string().to_lowercase();
        for word in never {
            assert!(!text.contains(word), "{word:?} in {text}");
        }
    }
}
