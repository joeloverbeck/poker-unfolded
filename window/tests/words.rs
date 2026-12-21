//! What the window says about cards that the staged deal does not have. The staged deal's own
//! words are read in the real window. These tests look for the facts in a sentence, and never
//! for the whole of it.

use poker_unfolded::{
    Card, Evening, Help, Rank, Seat, StagedDeal, StagedMember, StagedTable, Suit,
};
use poker_window::words;

const fn card(rank: Rank, suit: Suit) -> Card {
    Card { rank, suit }
}

/// Help for the member at A, who holds these cards before the flop.
fn holding(own: [Card; 2]) -> Help {
    use Rank::*;
    let member = |name: &str| StagedMember {
        name: name.to_owned(),
        stack: 200,
    };
    let table = StagedTable {
        members: [(Seat::A, member("You")), (Seat::B, member("Bram"))].into(),
        human: Seat::A,
        button: Seat::B,
        previous_big_blind: None,
    };
    let deal = StagedDeal {
        private_cards: [
            (Seat::A, own),
            (
                Seat::B,
                [card(Seven, Suit::Clubs), card(Two, Suit::Diamonds)],
            ),
        ]
        .into(),
        board: [Three, Four, Five, Jack, King].map(|rank| card(rank, Suit::Spades)),
    };
    let evening = Evening::staged(table, deal).expect("a legal staged hand");
    Help::of(&evening.view(Seat::A).expect("A is seated"))
}

/// Everything the window says about two private cards on their own.
fn said(own: [Card; 2]) -> String {
    let help = holding(own);
    let parts = [
        words::hand_name(&help),
        words::hand_line(&help),
        words::your_hand(&help),
        words::could_change(&help).expect("a board is still to come"),
    ];
    parts.join(" ").to_lowercase()
}

#[test]
fn two_ranks_in_two_suits_are_neither_a_pair_nor_suited() {
    let said = said([
        card(Rank::Ace, Suit::Clubs),
        card(Rank::Nine, Suit::Diamonds),
    ]);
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
    let said = said([
        card(Rank::Nine, Suit::Clubs),
        card(Rank::Nine, Suit::Diamonds),
    ]);
    assert!(said.contains("pair of nines"), "{said}");
    assert!(!said.contains("not a pair"), "{said}");
    assert!(said.contains("three of a kind"), "{said}");
    assert!(said.contains("no made hand"), "{said}");
}

#[test]
fn two_hearts_are_said_to_be_hearts_and_no_flush_yet() {
    let said = said([
        card(Rank::Queen, Suit::Hearts),
        card(Rank::Six, Suit::Hearts),
    ]);
    assert!(said.contains("both hearts"), "{said}");
    assert!(!said.contains("two suits"), "{said}");
    assert!(said.contains("three more hearts"), "{said}");
    assert!(said.contains("no made hand"), "{said}");
}
