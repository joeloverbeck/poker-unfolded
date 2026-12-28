//! Names for the two cards that a rival could hold, from which the examples of a next card choose
//! the widest that is true.

use std::cmp::Reverse;

use crate::cards::{Card, Rank, Suit};

use super::possibilities::{Holding, Unseen};

/// What two cards have to be, besides what [`Holding`] says of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Only {
    /// They are of different suits.
    OfDifferentSuits,
    /// Neither of them is of this suit.
    NotOf(Suit),
    /// One of them is of this card's suit and higher than it. The member sees this card.
    HigherThan(Card),
}

/// A name for holdings a rival could have.
pub(super) struct Name {
    pub(super) holding: Holding,
    pub(super) only: Option<Only>,
    /// Every two unseen cards that it covers.
    pub(super) pairs: Vec<[usize; 2]>,
}

impl Name {
    fn of(holding: Holding, only: Option<Only>, unseen: &[Card]) -> Name {
        let is_meant = |pair: &[Card; 2]| {
            holding.is_in(pair)
                && match only {
                    None => true,
                    Some(Only::OfDifferentSuits) => pair[0].suit != pair[1].suit,
                    Some(Only::NotOf(suit)) => pair.iter().all(|card| card.suit != suit),
                    Some(Only::HigherThan(than)) => pair
                        .iter()
                        .any(|card| card.suit == than.suit && card.rank > than.rank),
                }
        };
        // Of a name for both cards, only the cards that it can mean are worth pairing.
        let can_be_meant = |place: &usize| match holding {
            Holding::One(_) => true,
            Holding::Two(one, other) => {
                one.stands_for(&unseen[*place]) || other.stands_for(&unseen[*place])
            }
        };
        let places: Vec<usize> = (0..unseen.len()).filter(can_be_meant).collect();
        let mut pairs = Vec::new();
        for (after, one) in places.iter().enumerate() {
            for other in &places[after + 1..] {
                if is_meant(&[unseen[*one], unseen[*other]]) {
                    pairs.push([*one, *other]);
                }
            }
        }
        Name {
            holding,
            only,
            pairs,
        }
    }

    pub(super) fn is(&self, other: &Name) -> bool {
        (self.holding, self.only) == (other.holding, other.only)
    }

    /// Whether nobody it covers is left once this unseen card is dealt.
    pub(super) fn needs(&self, card: usize) -> bool {
        self.pairs.iter().all(|pair| pair.contains(&card))
    }

    /// The widest names first, and among names alike the lower ranks first: whether something else
    /// is said of the cards, whether it names one card or both, and how closely.
    pub(super) fn width(&self) -> ([u8; 3], Rank, Rank) {
        let close = |unseen: Unseen| match unseen {
            Unseen::Suit(_) => 0,
            Unseen::Rank(_) => 1,
            Unseen::Card(_) => 2,
        };
        let rank = |unseen: Unseen| match unseen {
            Unseen::Rank(rank) => rank,
            Unseen::Card(card) => card.rank,
            Unseen::Suit(_) => Rank::Two,
        };
        let limited = match self.only {
            None | Some(Only::HigherThan(_)) => 0,
            Some(Only::OfDifferentSuits) => 1,
            Some(Only::NotOf(_)) => 2,
        };
        match self.holding {
            Holding::One(one) => ([limited, 1, close(one)], rank(one), rank(one)),
            Holding::Two(one, other) => {
                let (high, low) = (rank(one).max(rank(other)), rank(one).min(rank(other)));
                ([limited, 2, close(one) + close(other)], high, low)
            }
        }
    }
}

/// Every name for holdings by one rank or two, each before any narrower one that it covers. One that
/// leaves out the flushes of `suits` comes after the same ranks without that.
pub(super) fn names_by_rank(unseen: &[Card], suits: &[Suit]) -> Vec<Name> {
    let mut ranks: Vec<Rank> = unseen.iter().map(|card| card.rank).collect();
    ranks.dedup();
    let mut limits = vec![None];
    if !suits.is_empty() {
        limits.push(Some(Only::OfDifferentSuits));
        limits.extend(suits.iter().map(|suit| Some(Only::NotOf(*suit))));
    }
    let ones = ranks.iter().map(|rank| Holding::One(Unseen::Rank(*rank)));
    let mut names: Vec<Name> = ones.map(|one| Name::of(one, None, unseen)).collect();
    for only in limits {
        for (place, low) in ranks.iter().enumerate() {
            for high in &ranks[place..] {
                let both = Holding::Two(Unseen::Rank(*high), Unseen::Rank(*low));
                names.push(Name::of(both, only, unseen));
            }
        }
    }
    names.retain(|name| !name.pairs.is_empty());
    names
}

/// Every name for holdings with one card or two of `suit`. Of two that cover the same, the one that
/// says more of why comes first.
pub(super) fn names_by_suit(
    unseen: &[Card],
    own: [Card; 2],
    board: &[Card],
    suit: Suit,
) -> Vec<Name> {
    let any = Unseen::Suit(suit);
    let of_suit = |cards: &[Card]| -> Vec<Card> {
        let cards = cards.iter().copied();
        cards.filter(|card| card.suit == suit).collect()
    };
    let cards = of_suit(unseen);
    let own = of_suit(&own);
    // Cards that the member sees, each with another number of unseen cards above it. The member's
    // own come first. A card of the board says something only above all of those, because no rival
    // wins by being higher than a card that the member beats too.
    let mut seen = of_suit(board);
    seen.retain(|card| own.iter().all(|own| own.rank < card.rank));
    seen.extend(&own);
    seen.sort_by_key(|card| Reverse((own.contains(card), card.rank)));
    let above = |than: &Card| cards.iter().filter(|card| card.rank > than.rank).count();
    let mut limits: Vec<Card> = Vec::new();
    for card in seen {
        // The only card above has a name of its own.
        if above(&card) > 1 && !limits.iter().any(|it| above(it) == above(&card)) {
            limits.push(card);
        }
    }

    let (own, board): (Vec<Card>, Vec<Card>) = limits.iter().partition(|it| own.contains(it));
    let higher_than = |cards: Vec<Card>| cards.into_iter().map(|it| Some(Only::HigherThan(it)));
    let limits = higher_than(own).chain([None]).chain(higher_than(board));

    let mut names = Vec::new();
    let mut add = |holding, only| names.push(Name::of(holding, only, unseen));
    for only in limits {
        add(Holding::One(any), only);
        add(Holding::Two(any, any), only);
    }
    let mut ranks: Vec<Rank> = unseen.iter().map(|card| card.rank).collect();
    ranks.dedup();
    for only in [None, Some(Only::OfDifferentSuits)] {
        for rank in &ranks {
            add(Holding::Two(any, Unseen::Rank(*rank)), only);
        }
    }
    for (place, card) in cards.iter().enumerate() {
        let this = Unseen::Card(*card);
        add(Holding::One(this), None);
        add(Holding::Two(this, any), None);
        for only in [None, Some(Only::OfDifferentSuits)] {
            for rank in &ranks {
                add(Holding::Two(this, Unseen::Rank(*rank)), only);
            }
        }
        for lower in &cards[..place] {
            add(Holding::Two(this, Unseen::Card(*lower)), None);
        }
    }
    names.retain(|name| !name.pairs.is_empty());
    names
}
