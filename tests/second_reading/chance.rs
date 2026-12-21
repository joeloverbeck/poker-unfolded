//! Random numbers and decks of the test's own. One number always gives the same evening.

use poker_unfolded::{Card, Seat, StagedDeal};

use crate::rules::{RANKS, SUITS, rank};

pub struct Chance(pub u64);

impl Chance {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// A number from 0 up to and without `end`.
    pub fn below(&mut self, end: u32) -> u32 {
        u32::try_from(self.next() % u64::from(end)).expect("it is below a u32")
    }

    pub fn one_of<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.below(all.len() as u32) as usize]
    }

    /// Two private cards for each of `seats`, and a board.
    pub fn deal(&mut self, seats: &[Seat]) -> StagedDeal {
        let mut deck = self.deck().into_iter();
        let mut card = || deck.next().expect("the shortest deck serves four members");
        StagedDeal {
            private_cards: seats.iter().map(|seat| (*seat, [card(), card()])).collect(),
            board: [(); 5].map(|()| card()),
        }
    }

    /// Some decks hold six ranks or two suits only, which brings flushes, straights and paired
    /// boards more often.
    fn deck(&mut self) -> Vec<Card> {
        let mut deck = every_card();
        if self.below(3) == 0 {
            let lowest = self.below(8) + 2;
            deck.retain(|card| (lowest..lowest + 6).contains(&rank(card.rank)));
        } else if self.below(4) == 0 {
            deck.retain(|card| SUITS[..2].contains(&card.suit));
        }
        for last in (1..deck.len()).rev() {
            let other = self.below(last as u32 + 1) as usize;
            deck.swap(last, other);
        }
        deck
    }
}

pub fn every_card() -> Vec<Card> {
    let of_rank = |rank| SUITS.map(|suit| Card { rank, suit });
    RANKS.into_iter().flat_map(of_rank).collect()
}
