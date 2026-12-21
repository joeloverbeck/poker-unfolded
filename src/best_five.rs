use std::cmp::Reverse;

use crate::cards::{Card, Rank};

/// The strongest five cards a member can make from their private cards and the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BestFive {
    pub category: Category,
    /// The five in the order they are compared: matching ranks before side cards, and an ace
    /// last when it is the low end of a straight.
    pub cards: [Card; 5],
}

/// The nine categories of hands, ordered from the weakest to the strongest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Category {
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    Straight,
    Flush,
    FullHouse,
    FourOfAKind,
    StraightFlush,
}

/// Where the comparison of two best fives stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difference {
    Category {
        stronger: Category,
        weaker: Category,
    },
    /// Both are of one category, and their cards match in rank up to `position`, counted from
    /// 0 in [`BestFive::cards`].
    Rank {
        position: usize,
        stronger: Rank,
        weaker: Rank,
    },
}

impl BestFive {
    /// Works out the best five, or nothing before the flop. Among equally good choices it
    /// takes private cards first, then the board in the order it was dealt.
    pub(crate) fn of(private_cards: [Card; 2], board: &[Card]) -> Option<BestFive> {
        let available = [&private_cards, board].concat();
        choices_of_five(&available)
            .map(BestFive::from_five)
            .reduce(|best, next| {
                if next.strength() > best.strength() {
                    next
                } else {
                    best
                }
            })
    }

    fn from_five(mut cards: [Card; 5]) -> BestFive {
        let five = cards;
        let alike = |rank: Rank| five.iter().filter(|card| card.rank == rank).count();
        cards.sort_by_key(|card| Reverse((alike(card.rank), card.rank)));

        let ranks = cards.map(|card| card.rank);
        let ace_low = ranks == [Rank::Ace, Rank::Five, Rank::Four, Rank::Three, Rank::Two];
        let consecutive = ranks
            .windows(2)
            .all(|pair| pair[0] as u8 == pair[1] as u8 + 1);
        let straight = ace_low || consecutive;
        if ace_low {
            cards.rotate_left(1);
        }

        let flush = cards.iter().all(|card| card.suit == cards[0].suit);
        let first = alike(ranks[0]);
        let second = alike(ranks[first]);
        let category = match (first, second) {
            _ if straight && flush => Category::StraightFlush,
            (4, _) => Category::FourOfAKind,
            (3, 2) => Category::FullHouse,
            _ if flush => Category::Flush,
            _ if straight => Category::Straight,
            (3, _) => Category::ThreeOfAKind,
            (2, 2) => Category::TwoPair,
            (2, _) => Category::OnePair,
            _ => Category::HighCard,
        };
        BestFive { category, cards }
    }

    /// Orders best fives as the rules do. Suits have no part in it.
    pub(crate) fn strength(&self) -> (Category, [Rank; 5]) {
        (self.category, self.cards.map(|card| card.rank))
    }

    /// What decides between this best five and another, or nothing when all five tie.
    pub(crate) fn first_difference(&self, other: &BestFive) -> Option<Difference> {
        if self.category != other.category {
            return Some(Difference::Category {
                stronger: self.category.max(other.category),
                weaker: self.category.min(other.category),
            });
        }
        let (ours, theirs) = (self.strength().1, other.strength().1);
        let position = (0..5).find(|&place| ours[place] != theirs[place])?;
        Some(Difference::Rank {
            position,
            stronger: ours[position].max(theirs[position]),
            weaker: ours[position].min(theirs[position]),
        })
    }
}

/// Every way to choose five of the cards, each in the order given.
fn choices_of_five(cards: &[Card]) -> impl Iterator<Item = [Card; 5]> {
    (0..1u32 << cards.len())
        .filter(|chosen| chosen.count_ones() == 5)
        .map(|chosen| {
            let mut five = (0..cards.len())
                .filter(|index| chosen & (1 << index) != 0)
                .map(|index| cards[index]);
            std::array::from_fn(|_| five.next().expect("five cards are chosen"))
        })
}
