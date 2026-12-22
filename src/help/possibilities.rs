//! What cards that nobody has shown could still do. Nothing here is known, so nothing here is
//! counted or weighed: a possibility is named, together with the made hand it leads to.

use crate::best_five::{BestFive, Category, HandName};
use crate::cards::{Card, Rank, Suit, deck};

use super::{board_alone, is_shared};

/// Unseen cards, named by nothing more than what matters for the made hand they lead to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unseen {
    /// Any unseen card of this rank.
    Rank(Rank),
    /// Any unseen card of this suit.
    Suit(Suit),
    /// This card and no other.
    Card(Card),
}

/// Private cards a rival could have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holding {
    /// One card is enough, whatever the other is.
    One(Unseen),
    /// It takes both. Of two ranks the higher comes first.
    Two(Unseen, Unseen),
}

/// A made hand a rival could have on this board that beats the member's best five.
///
/// Any two cards the member cannot see are a possible holding. It beats the best five when the
/// strongest five it makes with the board as it lies is stronger in the order of hands. A
/// holding that only ties is left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RivalHand {
    /// The least that each of the holdings makes. A holding that can also make a stronger
    /// category is named again there.
    pub makes: HandName,
    pub holdings: Vec<Holding>,
}

/// Unseen cards, any one of which would make the best five stronger if it came next: a better
/// category, higher matching ranks or a higher side card. A card that would help everyone
/// alike counts too, because the best five would change, and it is marked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Improvement {
    /// The least that each of the cards would make. A card that can make a stronger category
    /// is named again there.
    pub makes: HandName,
    pub cards: Vec<Unseen>,
    /// The card would help everyone alike: it would match or stand beside cards of the board
    /// only, and no private card of the member has a part in what it adds.
    pub everyone_can_use: bool,
}

/// Every holding that would beat `best_five`, as [`RivalHand`] defines it, grouped by the made
/// hand it leads to, from the strongest to the weakest.
pub(super) fn beaten_by(best_five: &BestFive, own: [Card; 2], board: &[Card]) -> Vec<RivalHand> {
    // A rival adds two cards to the board.
    let unseen = UnseenCards::beside(own, board, flush_suit(board, 3));
    let outcomes = unseen
        .pairs()
        .into_iter()
        .map(|cards| Outcome::of(cards, BestFive::of(cards, board), best_five))
        .collect();
    let mut hands: Vec<RivalHand> = Vec::new();
    for (holding, weakest) in name_outcomes(outcomes, &unseen.holdings(), Holding::is_in) {
        let makes = weakest.best_five.name();
        match hands.iter_mut().find(|hand| hand.makes == makes) {
            Some(hand) => hand.holdings.push(holding),
            None => hands.push(RivalHand {
                makes,
                holdings: vec![holding],
            }),
        }
    }
    hands.sort_by(|one, other| strongest_first(&one.makes, &other.makes));
    hands
}

/// Every card that would improve `best_five` as the next card of the board, grouped by the made
/// hand it leads to, from the strongest to the weakest.
pub(super) fn improved_by(
    best_five: &BestFive,
    own: [Card; 2],
    board: &[Card],
) -> Vec<Improvement> {
    let with = |card: &Card| [board, &[*card]].concat();
    // The next card adds one to the member's cards and the board.
    let unseen = UnseenCards::beside(own, board, flush_suit(&[&own, board].concat(), 4));
    let outcomes = unseen
        .each()
        .into_iter()
        .map(|card| Outcome::of(card, BestFive::of(own, &with(&card)), best_five))
        .collect();
    let mut improvements: Vec<Improvement> = Vec::new();
    for (name, weakest) in name_outcomes(outcomes, &unseen.names(), Unseen::stands_for) {
        let makes = weakest.best_five.name();
        let everyone_can_use = helps_everyone(weakest.cards, own, &with(&weakest.cards));
        match improvements
            .iter_mut()
            .find(|better| better.makes == makes && better.everyone_can_use == everyone_can_use)
        {
            Some(better) => better.cards.push(name),
            None => improvements.push(Improvement {
                makes,
                cards: vec![name],
                everyone_can_use,
            }),
        }
    }
    improvements.sort_by(|one, other| strongest_first(&one.makes, &other.makes));
    improvements
}

/// Whether the last card of `board` improves the best five without the help of a private card.
pub(super) fn helps_everyone(latest: Card, own: [Card; 2], board: &[Card]) -> bool {
    let every = BestFive::every(own, board);
    match every[0].category {
        Category::Straight | Category::Flush | Category::StraightFlush => {
            board_alone(&every, board)
        }
        _ => is_shared(latest.rank, &every[0], board),
    }
}

fn strongest_first(one: &HandName, other: &HandName) -> std::cmp::Ordering {
    (other.category, &other.ranks).cmp(&(one.category, &one.ranks))
}

/// The suit of which `cards` holds at least `enough` to put a flush within reach. The numbers
/// asked for here leave room for one such suit only.
pub(super) fn flush_suit(cards: &[Card], enough: usize) -> Option<Suit> {
    let of_suit = |suit| cards.iter().filter(|card| card.suit == suit).count();
    let mut suits = cards.iter().map(|card| card.suit);
    suits.find(|suit| of_suit(*suit) >= enough)
}

/// `cards` in kinds, in the order the first card of each kind comes. Two cards are of one kind
/// when `kind` gives them the same.
pub(super) fn kinds<Kind: PartialEq>(
    cards: impl Iterator<Item = Card>,
    kind: impl Fn(&Card) -> Kind,
) -> Vec<Vec<Card>> {
    let mut kinds: Vec<Vec<Card>> = Vec::new();
    for card in cards {
        match kinds.iter_mut().find(|like| kind(&like[0]) == kind(&card)) {
            Some(like) => like.push(card),
            None => kinds.push(vec![card]),
        }
    }
    kinds
}

/// The cards a member cannot see: all but their own and the board.
///
/// Cards revealed at a showdown need no place here. The showdown reveals every rival still in
/// the hand, on a complete board, so afterwards there is no possibility left to name.
pub(super) struct UnseenCards {
    /// The cards in kinds, from the highest rank down. All cards of one kind make the same
    /// hands: they have one rank, and all of them or none of them are of the flush suit.
    kinds: Vec<Vec<Card>>,
    flush_suit: Option<Suit>,
}

impl UnseenCards {
    fn beside(own: [Card; 2], board: &[Card], flush_suit: Option<Suit>) -> UnseenCards {
        Self::without(&[&own, board].concat(), flush_suit)
    }

    /// The unseen cards once `next` is dealt as well.
    pub(super) fn beside_also(
        own: [Card; 2],
        board: &[Card],
        next: Card,
        flush_suit: Option<Suit>,
    ) -> UnseenCards {
        Self::without(&[&own, board, &[next]].concat(), flush_suit)
    }

    fn without(seen: &[Card], flush_suit: Option<Suit>) -> UnseenCards {
        let unseen = deck().filter(|card| !seen.contains(card));
        let kinds = kinds(unseen, |card| (card.rank, Some(card.suit) == flush_suit));
        UnseenCards { kinds, flush_suit }
    }

    /// One card of each kind.
    fn each(&self) -> Vec<Card> {
        self.kinds.iter().map(|like| like[0]).collect()
    }

    /// One pair of cards for each two kinds.
    pub(super) fn pairs(&self) -> Vec<[Card; 2]> {
        let mut pairs = Vec::new();
        for (place, one) in self.kinds.iter().enumerate() {
            pairs.extend(one.get(1).map(|second| [one[0], *second]));
            pairs.extend(
                self.kinds[place + 1..]
                    .iter()
                    .map(|other| [one[0], other[0]]),
            );
        }
        pairs
    }

    /// Every pair of cards that one of [`Self::pairs`] stands for: the same two kinds.
    pub(super) fn stood_for(&self, [one, other]: [Card; 2]) -> Vec<[Card; 2]> {
        let kind_of = |card: Card| {
            let mut kinds = self.kinds.iter();
            kinds
                .find(|like| like.contains(&card))
                .expect("an unseen card")
        };
        let (ones, others) = (kind_of(one), kind_of(other));
        let mut pairs = Vec::new();
        for (place, one) in ones.iter().enumerate() {
            if ones == others {
                pairs.extend(ones[place + 1..].iter().map(|other| [*one, *other]));
            } else {
                pairs.extend(others.iter().map(|other| [*one, *other]));
            }
        }
        pairs
    }

    fn ranks(&self) -> Vec<Unseen> {
        let mut ranks: Vec<Unseen> = self.each().iter().map(|c| Unseen::Rank(c.rank)).collect();
        ranks.dedup();
        ranks
    }

    fn of_flush_suit(&self) -> Vec<Unseen> {
        let cards = self.each().into_iter();
        cards
            .filter(|card| Some(card.suit) == self.flush_suit)
            .map(Unseen::Card)
            .collect()
    }

    /// The names of one card, from the widest to the narrowest.
    fn names(&self) -> Vec<Unseen> {
        let suit = self.flush_suit.map(Unseen::Suit).into_iter();
        suit.chain(self.ranks())
            .chain(self.of_flush_suit())
            .collect()
    }

    /// The names of a holding, from the widest to the narrowest. Two cards matter together
    /// through their ranks or as cards of the flush suit, so no name mixes the two.
    pub(super) fn holdings(&self) -> Vec<Holding> {
        let mut holdings: Vec<Holding> = self.names().into_iter().map(Holding::One).collect();
        let flush_cards = self.of_flush_suit();
        if let Some(suit) = self.flush_suit.map(Unseen::Suit) {
            holdings.push(Holding::Two(suit, suit));
            holdings.extend(flush_cards.iter().map(|card| Holding::Two(*card, suit)));
        }
        for names in [self.ranks(), flush_cards] {
            for (place, one) in names.iter().enumerate() {
                holdings.extend(
                    names[place..]
                        .iter()
                        .map(|other| Holding::Two(*one, *other)),
                );
            }
        }
        holdings
    }
}

impl Unseen {
    fn stands_for(&self, card: &Card) -> bool {
        match self {
            Unseen::Rank(rank) => card.rank == *rank,
            Unseen::Suit(suit) => card.suit == *suit,
            Unseen::Card(this) => card == this,
        }
    }
}

impl Holding {
    pub(super) fn is_in(&self, [one, other]: &[Card; 2]) -> bool {
        match self {
            Holding::One(name) => name.stands_for(one) || name.stands_for(other),
            Holding::Two(a, b) => {
                a.stands_for(one) && b.stands_for(other) || a.stands_for(other) && b.stands_for(one)
            }
        }
    }
}

/// What some unseen cards would make.
#[derive(Clone, Copy)]
struct Outcome<T> {
    cards: T,
    best_five: BestFive,
    /// Whether that is stronger than the member's best five.
    stronger: bool,
    /// The category that the names chosen so far say these cards make at least.
    told: Option<Category>,
}

impl<T> Outcome<T> {
    fn of(cards: T, makes: Option<BestFive>, than: &BestFive) -> Outcome<T> {
        let best_five = makes.expect("help speaks of possibilities from the flop on");
        Outcome {
            cards,
            stronger: best_five.strength() > than.strength(),
            best_five,
            told: None,
        }
    }
}

/// Picks from `names`, which go from wide to narrow, those that say which outcomes are stronger
/// and what each of them makes. Each comes with the weakest outcome it stands for.
///
/// A name will do only when everything it stands for is stronger. It is picked when it says
/// something new: that some cards make a category no earlier name has promised.
fn name_outcomes<T: Copy, N: Copy>(
    mut outcomes: Vec<Outcome<T>>,
    names: &[N],
    stands_for: impl Fn(&N, &T) -> bool,
) -> Vec<(N, Outcome<T>)> {
    let mut picked = Vec::new();
    for name in names {
        let meant = || {
            outcomes
                .iter()
                .filter(|outcome| stands_for(name, &outcome.cards))
        };
        let Some(weakest) = meant()
            .min_by_key(|outcome| outcome.best_five.strength())
            .copied()
        else {
            continue;
        };
        let promised = weakest.best_five.category;
        let is_new = |outcome: &Outcome<T>| {
            outcome.best_five.category == promised && outcome.told < Some(promised)
        };
        if !weakest.stronger || !meant().any(is_new) {
            continue;
        }
        for outcome in &mut outcomes {
            if stands_for(name, &outcome.cards) {
                outcome.told = outcome.told.max(Some(promised));
            }
        }
        picked.push((*name, weakest));
    }
    debug_assert!(outcomes.iter().all(|outcome| {
        let told = outcome.stronger.then_some(outcome.best_five.category);
        outcome.told == told
    }));
    picked
}
