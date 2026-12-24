//! Two private cards on their own.

use poker_unfolded::Help;
use poker_words as words;

use super::support::{table_of, view_of};

/// Everything the window says about two private cards before the flop.
fn said(own: &str) -> String {
    let evening = table_of(
        [200, 200, 200, 200],
        [own, "7♣ 2♦", "4♣ 5♣", "8♣ T♦"],
        "3♠ 4♠ 5♠ J♠ K♠",
    );
    let help = Help::of(&view_of(&evening));
    let parts = [
        words::hand_name(&help),
        words::hand_line(&help),
        words::your_hand(&help),
        words::could_change(&help)
            .expect("a board is still to come")
            .join(" "),
    ];
    parts.join(" ").to_lowercase()
}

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
}

#[test]
fn a_pair_is_called_a_pair_and_no_five_card_hand() {
    let said = said("9♣ 9♦");
    assert!(said.contains("pair of nines"), "{said}");
    assert!(!said.contains("not a pair"), "{said}");
    assert!(said.contains("three of a kind"), "{said}");
    assert!(said.contains("no made hand"), "{said}");
}

#[test]
fn two_hearts_are_said_to_be_hearts_and_no_flush_yet() {
    let said = said("Q♥ 6♥");
    assert!(said.contains("both hearts"), "{said}");
    assert!(!said.contains("two suits"), "{said}");
    assert!(said.contains("three more hearts"), "{said}");
    assert!(said.contains("no made hand"), "{said}");
}
