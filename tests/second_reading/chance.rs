//! Random numbers and decks for the comparison. One number always gives the same evening.

use poker_unfolded::{Card, Seat, StagedDeal};
use unfolded_random::SeededRandom;

use crate::rules::{RANKS, SUITS, rank};

pub struct Chance(SeededRandom);

impl Chance {
    pub fn new(number: u64) -> Self {
        Chance(SeededRandom::new(number))
    }

    /// A number from 0 up to and without `end`.
    pub fn below(&mut self, end: u32) -> u32 {
        self.0.index(end as usize) as u32
    }

    pub fn one_of<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.0.index(all.len())]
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
        self.0.shuffle(&mut deck);
        deck
    }
}

pub fn every_card() -> Vec<Card> {
    let of_rank = |rank| SUITS.map(|suit| Card { rank, suit });
    RANKS.into_iter().flat_map(of_rank).collect()
}
