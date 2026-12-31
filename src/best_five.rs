use std::cmp::{Ordering, Reverse};

use crate::cards::{Card, Rank};

/// The strongest five cards a member can make from their private cards and the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BestFive {
    pub category: Category,
    /// The five in the order they are compared: matching ranks before side cards, and an ace
    /// last when it is the low end of a straight.
    pub cards: [Card; 5],
}

/// The nine categories of made hands, ordered from the weakest to the strongest.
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

impl Category {
    /// The order of hands, as the rules list it.
    pub(crate) const STRONGEST_FIRST: [Category; 9] = [
        Category::StraightFlush,
        Category::FourOfAKind,
        Category::FullHouse,
        Category::Flush,
        Category::Straight,
        Category::ThreeOfAKind,
        Category::TwoPair,
        Category::OnePair,
        Category::HighCard,
    ];
}

/// What a made hand is called. Side cards are no part of it, so two best fives of one name can
/// still differ.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HandName {
    pub category: Category,
    /// The ranks that match, in the order they are compared: aces and sixes for two pair, sixes
    /// and aces for three sixes with two aces. When nothing matches, the highest rank alone.
    pub ranks: Vec<Rank>,
}

impl HandName {
    /// The ranks of a straight or a straight flush of this name, the highest first. An ace can be
    /// at the bottom of a five-high one. Other hands have none, and neither has a name without a
    /// rank.
    pub fn in_a_row(&self) -> Vec<Rank> {
        use Rank::*;
        let down = [
            Ace, King, Queen, Jack, Ten, Nine, Eight, Seven, Six, Five, Four, Three, Two, Ace,
        ];
        match (self.category, &self.ranks[..]) {
            (Category::Straight | Category::StraightFlush, [top]) => {
                let from_the_top = down.into_iter().skip_while(|rank| rank != top);
                from_the_top.take(5).collect()
            }
            _ => Vec::new(),
        }
    }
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
        BestFive::every(private_cards, board).into_iter().next()
    }

    /// Every choice of five that no other choice beats. They differ in their cards and not in
    /// their ranks. The first is the one [`Self::of`] gives, and before the flop there is none.
    pub(crate) fn every(private_cards: [Card; 2], board: &[Card]) -> Vec<BestFive> {
        let available = [&private_cards, board].concat();
        let mut strongest: Vec<BestFive> = Vec::new();
        for five in choices_of_five(&available).map(BestFive::from_five) {
            let beats = |best: &BestFive| five.strength().cmp(&best.strength());
            match strongest.first().map(beats) {
                Some(Ordering::Less) => {}
                Some(Ordering::Equal) => strongest.push(five),
                Some(Ordering::Greater) | None => strongest = vec![five],
            }
        }
        strongest
    }

    /// What the made hand is called, such as "two pair, aces and sixes".
    pub fn name(&self) -> HandName {
        let mut ranks = self.matching_ranks();
        if ranks.is_empty() {
            ranks.push(self.cards[0].rank);
        }
        HandName {
            category: self.category,
            ranks,
        }
    }

    /// The ranks that [`Self::name`] has, of which there are two at most. Help compares thousands of made
    /// hands by them, and a name takes memory of its own.
    pub(crate) fn named_by(&self) -> [Option<Rank>; 2] {
        let second = match self.category {
            Category::TwoPair => Some(2),
            Category::FullHouse => Some(3),
            _ => None,
        };
        [Some(0), second].map(|place| Some(self.cards[place?].rank))
    }

    /// The side cards that can break a tie once the matching ranks are compared. A hand
    /// without matching ranks has none.
    pub fn kickers(&self) -> &[Card] {
        match self.matching() {
            0 => &[],
            matching => &self.cards[matching..],
        }
    }

    /// The last card that can still decide against a hand of the same name: the lowest side card, or the lowest
    /// card of a flush or of a hand without a match. A straight and a full house have none, because two of the
    /// same name always tie.
    pub fn last_to_decide(&self) -> Option<Card> {
        match self.category {
            Category::Straight | Category::StraightFlush | Category::FullHouse => None,
            _ => self.cards.last().copied(),
        }
    }

    /// The ranks of the pairs, threes and fours, in the order they are compared.
    pub(crate) fn matching_ranks(&self) -> Vec<Rank> {
        let matching = self.cards[..self.matching()].iter();
        let mut ranks: Vec<Rank> = matching.map(|card| card.rank).collect();
        ranks.dedup();
        ranks
    }

    /// Where the cards that match another in rank end.
    fn matching(&self) -> usize {
        match self.category {
            Category::OnePair => 2,
            Category::ThreeOfAKind => 3,
            Category::TwoPair | Category::FourOfAKind => 4,
            Category::FullHouse => 5,
            Category::HighCard | Category::Straight | Category::Flush | Category::StraightFlush => {
                0
            }
        }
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
