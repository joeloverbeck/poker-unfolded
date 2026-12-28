//! Two private cards on their own.

use poker_unfolded::{Evening, Help};
use poker_words as words;
use words::Side;

use super::support::{expect, table_of, view_of, views};

/// A hand in which A holds these cards, before anyone acts.
fn dealt(own: &str) -> Evening {
    let private_cards = [own, "7♣ 2♦", "4♣ 5♣", "8♣ T♦"];
    table_of([200; 4], private_cards, "3♠ 4♠ 5♠ J♠ K♠")
}

/// Everything the window says about two private cards before the flop.
fn said(own: &str) -> String {
    let help = Help::of(&view_of(&dealt(own)));
    let [Side::Empty, Side::BoardCouldGive(could_give)] = words::sides(&help) else {
        panic!("only what the board could give");
    };
    let parts = [
        words::hand_name(&help),
        words::hand_line(&help),
        words::your_hand(&help),
        could_give,
    ];
    parts.join(" ").to_lowercase()
}

/// Key, "The hand as each member can see it": before the flop A has "Ace and nine, mixed suits".
/// Author-derived from `house-rules.md`, "High-hand order": a pair is two matching ranks, so
/// another ace or nine makes one.
#[test]
fn two_ranks_in_two_suits_are_neither_a_pair_nor_suited() {
    let said = said("A♣ 9♦");
    for fact in [
        "ace",
        "nine",
        "clubs",
        "diamonds",
        "not a pair",
        "two suits",
    ] {
        assert!(said.contains(fact), "{fact:?} is missing: {said}");
    }
    assert!(!said.contains("flush"), "{said}");
    assert!(said.contains("no made hand"), "{said}");
    expect(&said, &["they are not a pair", "their suits differ"]);
    let pair = "an ace or a nine on the board would give you a pair";
    expect(&said, &[pair]);
}

/// Author-derived from `house-rules.md`, "Cards and explanations": "Before the flop, describe the
/// private ranks, pair if present, or suits", and "there is no made five-card hand yet".
#[test]
fn a_pair_is_called_a_pair_and_no_five_card_hand() {
    let said = said("9♣ 9♦");
    assert!(said.contains("pair of nines"), "{said}");
    assert!(!said.contains("not a pair"), "{said}");
    expect(&said, &["already a pair", "they are a pair of nines"]);
    assert!(said.contains("three of a kind"), "{said}");
    assert!(said.contains("no made hand"), "{said}");
}

/// Author-derived from the same place, and from "High-hand order": a flush is "Five cards of one
/// suit", so two hearts lack three.
#[test]
fn two_hearts_are_said_to_be_hearts_and_no_flush_yet() {
    let said = said("Q♥ 6♥");
    assert!(said.contains("both hearts"), "{said}");
    assert!(said.contains("both are hearts"), "{said}");
    assert!(!said.contains("two suits"), "{said}");
    assert!(said.contains("three more hearts"), "{said}");
    assert!(said.contains("no made hand"), "{said}");
}

/// Author-derived from `house-rules.md`, "The button and deal": "Post blinds before exposing
/// private cards."
#[test]
fn until_both_blinds_are_posted_you_are_told_that_your_cards_come_then() {
    let views = views(&dealt("A♣ 9♦"));
    let [no_blind, small_blind, _both] = &views[..] else {
        panic!("two blinds: {views:#?}");
    };
    for view in [no_blind, small_blind] {
        let help = Help::of(view);
        expect(&words::hand_line(&help), &["both blinds are posted first"]);
        expect(
            &words::your_hand(&help),
            &["two cards come once both blinds are posted"],
        );
    }
}
