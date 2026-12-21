use std::cmp::Ordering;

use crate::best_five::{BestFive, Category};
use crate::cards::{Card, Rank};
use crate::view::View;

/// The private, factual account of one member's cards, choices and costs at one moment.
///
/// [`Help::of`] works it out from that member's [`View`] and is given nothing else, so two
/// moments that look alike to the member get the same help, whatever the concealed cards are.
///
/// Everything here is a fact or, where it says so, a possibility. Possibilities are grouped by
/// the hand they would make. They are never counted, weighed or turned into advice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Help {
    /// The member's private cards, once they are dealt.
    pub private_cards: Option<PrivateCards>,
    /// The member's cards against the board, from the flop on.
    pub made_hand: Option<MadeHand>,
    pub order_of_hands: OrderOfHands,
}

/// Two private cards on their own. No hand is made of them before the flop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrivateCards {
    pub cards: [Card; 2],
    /// Both are of one rank.
    pub pair: bool,
    /// Both are of one suit.
    pub one_suit: bool,
}

/// A member's cards against the board so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MadeHand {
    pub best_five: BestFive,
    /// The other choices of five that are exactly as good. They differ from the best five only
    /// in suits, which never break a tie.
    pub equally_good: Vec<BestFive>,
    /// Each private card, and whether it counts.
    pub private_cards: [PrivateCard; 2],
    /// The five board cards alone are as good as anything the private cards add.
    pub board_alone: bool,
    /// The pairs, threes and fours in the best five, in the order they are compared.
    pub matching_ranks: Vec<MatchingRank>,
    /// What the last card dealt changed. The flop makes the first best five, so there is
    /// nothing for it to change.
    pub change: Option<Change>,
}

/// How one pair, three or four of the best five stands on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatchingRank {
    pub rank: Rank,
    pub place: PlaceOnBoard,
    /// The board alone holds all the cards of this rank that the best five uses, so everyone
    /// can use them.
    pub shared: bool,
}

/// A rank beside the ranks on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceOnBoard {
    /// Higher than every rank on the board.
    Above,
    /// The highest rank on the board.
    Highest,
    /// Lower than some rank on the board.
    Lower,
}

/// What the last card dealt did to the best five. A card plays when at least one of the equally
/// good choices of five uses it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub latest: Card,
    /// The cards that play now and did not before.
    pub came_in: Vec<Card>,
    /// The cards that played before and do not now.
    pub dropped_out: Vec<Card>,
    /// The category before the latest card, when that card changed it.
    pub category_before: Option<Category>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrivateCard {
    pub card: Card,
    pub part: Part,
}

/// The part a private card has in the best five.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// It is in every equally good choice of five.
    Plays,
    /// It is in some of the equally good choices. In the others a card of its rank takes its
    /// place.
    Interchangeable,
    SitsOut,
}

/// The nine categories of hands, and the one the member has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderOfHands {
    pub strongest_first: [Category; 9],
    /// The member's category, from the flop on. Before it there is no best five to place.
    pub current: Option<Category>,
}

impl Help {
    /// Works out help from a view, which is all it is ever given.
    pub fn of(view: &View) -> Help {
        let made_hand = view
            .private_cards
            .and_then(|own| MadeHand::of(own, &view.board));
        Help {
            private_cards: view.private_cards.map(PrivateCards::of),
            order_of_hands: OrderOfHands {
                strongest_first: Category::STRONGEST_FIRST,
                current: made_hand.as_ref().map(|made| made.best_five.category),
            },
            made_hand,
        }
    }
}

impl PrivateCards {
    fn of(cards: [Card; 2]) -> PrivateCards {
        let [one, other] = cards;
        PrivateCards {
            cards,
            pair: one.rank == other.rank,
            one_suit: one.suit == other.suit,
        }
    }
}

impl MadeHand {
    /// Nothing before the flop, when there are no five cards to choose.
    fn of(own: [Card; 2], board: &[Card]) -> Option<MadeHand> {
        let every = BestFive::every(own, board);
        let (best_five, equally_good) = every.split_first()?;
        Some(MadeHand {
            best_five: *best_five,
            equally_good: equally_good.to_vec(),
            private_cards: own.map(|card| PrivateCard {
                card,
                part: Part::of(card, &every),
            }),
            board_alone: every
                .iter()
                .any(|five| five.cards.iter().all(|card| board.contains(card))),
            matching_ranks: MatchingRank::all(best_five, board),
            change: Change::of(own, board, &every),
        })
    }
}

impl MatchingRank {
    fn all(best_five: &BestFive, board: &[Card]) -> Vec<MatchingRank> {
        let highest = board.iter().map(|card| card.rank).max();
        best_five
            .matching_ranks()
            .into_iter()
            .map(|rank| MatchingRank {
                rank,
                place: match Some(rank).cmp(&highest) {
                    Ordering::Greater => PlaceOnBoard::Above,
                    Ordering::Equal => PlaceOnBoard::Highest,
                    Ordering::Less => PlaceOnBoard::Lower,
                },
                shared: is_shared(rank, best_five, board),
            })
            .collect()
    }
}

/// Whether the board alone holds all the cards of `rank` that the best five uses.
fn is_shared(rank: Rank, best_five: &BestFive, board: &[Card]) -> bool {
    let of_rank = |cards: &[Card]| cards.iter().filter(|card| card.rank == rank).count();
    of_rank(board) >= of_rank(&best_five.cards)
}

impl Change {
    fn of(own: [Card; 2], board: &[Card], every: &[BestFive]) -> Option<Change> {
        let (latest, earlier) = board.split_last()?;
        let before = BestFive::every(own, earlier);
        let category = before.first()?.category;
        Some(Change {
            latest: *latest,
            came_in: only_in(every, &before),
            dropped_out: only_in(&before, every),
            category_before: (category != every[0].category).then_some(category),
        })
    }
}

/// The cards that play in some of `these` choices of five and in none of the `others`.
fn only_in(these: &[BestFive], others: &[BestFive]) -> Vec<Card> {
    let mut found = Vec::new();
    for card in these.iter().flat_map(|five| five.cards) {
        if !found.contains(&card) && !others.iter().any(|five| five.cards.contains(&card)) {
            found.push(card);
        }
    }
    found
}

impl Part {
    fn of(card: Card, every: &[BestFive]) -> Part {
        let plays = |five: &BestFive| five.cards.contains(&card);
        if every.iter().all(plays) {
            Part::Plays
        } else if every.iter().any(plays) {
            Part::Interchangeable
        } else {
            Part::SitsOut
        }
    }
}
