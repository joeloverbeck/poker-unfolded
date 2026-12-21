//! The worked deal of `docs/rules/worked-answers.md`, "Complete diagnostic deal".

use poker_unfolded::{Card, Rank, Seat, StagedDeal, StagedMember, StagedTable, Suit};

/// Mid-evening stacks, with the button at Dorn. The owner is A, and the others sit clockwise
/// from there as at the chosen table: Bram on the left, Calla across, Dorn on the right.
pub fn table() -> StagedTable {
    let member = |name: &str, stack| StagedMember {
        name: name.to_owned(),
        stack,
    };
    StagedTable {
        members: [
            (Seat::A, member("You", 200)),
            (Seat::B, member("Bram", 32)),
            (Seat::C, member("Calla", 100)),
            (Seat::D, member("Dorn", 200)),
        ]
        .into(),
        human: Seat::A,
        button: Seat::D,
        previous_big_blind: None,
    }
}

/// Only the thirteen dealt cards are chosen. The burn cards are nobody's to know.
pub fn cards() -> StagedDeal {
    use Rank::*;
    use Suit::*;
    let card = |rank, suit| Card { rank, suit };
    StagedDeal {
        private_cards: [
            (Seat::A, [card(Ace, Clubs), card(Nine, Diamonds)]),
            (Seat::B, [card(Six, Hearts), card(Five, Hearts)]),
            (Seat::C, [card(Ace, Diamonds), card(Eight, Clubs)]),
            (Seat::D, [card(Seven, Clubs), card(Two, Spades)]),
        ]
        .into(),
        board: [
            card(Ace, Hearts),
            card(Jack, Spades),
            card(Six, Clubs),
            card(King, Diamonds),
            card(Six, Spades),
        ],
    }
}
