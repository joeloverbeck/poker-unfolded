//! What one more board card could do: to the member's best five, and to how it stands against
//! each holding a rival could have. Like the other possibilities, nothing here is counted or
//! weighed. The examples come in an order that the rules of help choose, never by likelihood.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{HashMap, VecDeque};

use crate::best_five::{BestFive, HandName};
use crate::cards::{Card, Rank, Suit, deck};

use super::only_in;
use super::possibilities::{Holding, Unseen, UnseenCards, helps_everyone};

/// How the member's best five stands against a holding's on one board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Footing {
    Lead,
    Tie,
    Loss,
}

/// Holdings that one next card would move against the member, all in the same way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Against {
    /// How the member stands against each of them now.
    pub from: Footing,
    /// How the member would stand after the card: always worse than `from`.
    pub to: Footing,
    /// The least that each of them would make with the card.
    pub makes: HandName,
    /// The holdings, the widest first, and the lower ranks first among names alike.
    pub holdings: Vec<Holding>,
}

/// What one possible next card would do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextCard {
    /// The card, or every unseen card of its rank when all of them would do the same.
    pub card: Unseen,
    /// The member's best five with it.
    pub best_five: BestFive,
    /// The card would make the best five stronger: it is an improvement.
    pub improves: bool,
    /// The improvement would help everyone alike, as [`super::Improvement`] says.
    pub everyone_can_use: bool,
    /// The member's private cards that play now and would not with it.
    pub dropped_out: Vec<Card>,
    /// What the card would do against holdings that do not beat the member now. It is a danger
    /// when this is not empty. A lead lost comes before a tie lost, and a loss before a tie.
    pub dangers: Vec<Against>,
}

/// The next cards that would change something, as examples in the order help offers them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextCards {
    /// What help says first, read together. One card when a single card both improves the best
    /// five and is a danger. Otherwise an improvement and a danger, each where there is one.
    pub lead: Vec<NextCard>,
    /// Every other card that would improve the best five or is a danger, by rank where it can
    /// be, for the member to read at their own pace.
    pub others: Vec<NextCard>,
}

impl NextCard {
    /// The card is a danger to some holding that the member leads now, turning that lead into a
    /// loss, and to another, turning it into a tie.
    fn loses_and_ties(&self) -> bool {
        let lead_to = |to| {
            let mut dangers = self.dangers.iter();
            dangers.any(|against| against.from == Footing::Lead && against.to == to)
        };
        lead_to(Footing::Loss) && lead_to(Footing::Tie)
    }

    fn is_danger(&self) -> bool {
        !self.dangers.is_empty()
    }

    /// Earlier examples are preferred: a card that does both, then the lower rank.
    fn preference(&self) -> (u8, Rank, bool, Option<Suit>) {
        let class = match (self.improves, self.is_danger()) {
            (true, true) if self.loses_and_ties() => 0,
            (true, true) => 1,
            _ => 2,
        };
        let (rank, suit) = match self.card {
            Unseen::Card(card) => (card.rank, Some(card.suit)),
            Unseen::Rank(rank) => (rank, None),
            Unseen::Suit(_) => unreachable!("a next card is named by rank or as a card"),
        };
        (class, rank, suit.is_some(), suit)
    }
}

thread_local! {
    /// The latest answers. Every view of a hand asks again with the same cards, and the answer
    /// depends on them alone.
    static LATELY: RefCell<VecDeque<(Asked, NextCards)>> =
        const { RefCell::new(VecDeque::new()) };
}

/// The member's own cards and the board.
type Asked = ([Card; 2], Vec<Card>);

/// How many answers [`LATELY`] keeps.
const KEPT: usize = 8;

/// Every next card that would improve `best_five` or is a danger, as examples in order.
pub(super) fn next_cards(every: &[BestFive], own: [Card; 2], board: &[Card]) -> NextCards {
    let cards = (own, board.to_vec());
    let found = LATELY.with_borrow(|lately| {
        let mut found = lately.iter().filter(|(asked, _)| *asked == cards);
        found.next().map(|(_, answer)| answer.clone())
    });
    if let Some(answer) = found {
        return answer;
    }
    let answer = worked_out(every, own, board);
    LATELY.with_borrow_mut(|lately| {
        if lately.len() == KEPT {
            lately.pop_front();
        }
        lately.push_back((cards, answer.clone()));
    });
    answer
}

fn worked_out(every: &[BestFive], own: [Card; 2], board: &[Card]) -> NextCards {
    let unseen: Vec<Card> = deck()
        .filter(|card| !own.contains(card) && !board.contains(card))
        .collect();
    // A card's suit matters only where the board would then hold three of it.
    let suit_matters = |suit: Suit| board.iter().filter(|card| card.suit == suit).count() >= 2;
    let kind = |card: &Card| (card.rank, suit_matters(card.suit).then_some(card.suit));
    let mut kinds: Vec<Vec<Card>> = Vec::new();
    for card in &unseen {
        match kinds.iter_mut().find(|like| kind(&like[0]) == kind(card)) {
            Some(like) => like.push(*card),
            None => kinds.push(vec![*card]),
        }
    }

    // How the member stands against each holding now, which no next card changes.
    let mut before = HashMap::new();
    let mut examples: Vec<NextCard> = Vec::new();
    let mut ranks: Vec<Rank> = kinds.iter().map(|like| like[0].rank).collect();
    ranks.dedup();
    for rank in ranks {
        let of_rank = kinds.iter().filter(|like| like[0].rank == rank);
        let done: Vec<(NextCard, bool)> = of_rank
            .map(|like| what_it_does(like[0], every, own, board, &mut before))
            .collect();
        let (first, _) = &done[0];
        let alike = done.iter().all(|(example, by_rank)| {
            *by_rank
                && NextCard {
                    card: first.card,
                    ..example.clone()
                } == *first
        });
        if alike {
            examples.push(NextCard {
                card: Unseen::Rank(rank),
                ..first.clone()
            });
        } else {
            examples.extend(done.into_iter().map(|(example, _)| example));
        }
    }
    examples.retain(|example| example.improves || example.is_danger());
    examples.sort_by_key(NextCard::preference);

    let lead: Vec<NextCard> = match examples.first() {
        Some(first) if first.improves && first.is_danger() => vec![first.clone()],
        _ => {
            let improvement = examples.iter().find(|it| it.improves);
            let danger = examples.iter().find(|it| it.is_danger());
            [improvement, danger]
                .into_iter()
                .flatten()
                .cloned()
                .collect()
        }
    };
    examples.retain(|it| !lead.contains(it));
    NextCards {
        lead,
        others: examples,
    }
}

/// What the next card `next` would do, and whether every name it uses holds for every unseen
/// card of its kind.
fn what_it_does(
    next: Card,
    every: &[BestFive],
    own: [Card; 2],
    board: &[Card],
    before: &mut HashMap<[Card; 2], Footing>,
) -> (NextCard, bool) {
    let best_five = &every[0];
    let with: Vec<Card> = [board, &[next]].concat();
    let after = BestFive::every(own, &with);
    let improves = after[0].strength() > best_five.strength();
    let dropped_out = only_in(every, &after)
        .into_iter()
        .filter(|card| own.contains(card))
        .collect();

    // A rival adds two cards to the board, so a third card of a suit on it puts a flush within
    // reach.
    let flush_suit = |cards: &[Card]| {
        let of = |suit| cards.iter().filter(|card| card.suit == suit).count();
        cards
            .iter()
            .map(|card| card.suit)
            .find(|suit| of(*suit) >= 3)
    };
    let unseen = UnseenCards::beside_also(own, board, next, flush_suit(&with));
    let footing = |own: &BestFive, theirs: &BestFive| match own.strength().cmp(&theirs.strength()) {
        Ordering::Greater => Footing::Lead,
        Ordering::Equal => Footing::Tie,
        Ordering::Less => Footing::Loss,
    };
    let outcomes: Vec<Outcome> = unseen
        .pairs()
        .into_iter()
        .map(|pair| {
            let mut sorted = pair;
            sorted.sort();
            let from = *before.entry(sorted).or_insert_with(|| {
                footing(
                    best_five,
                    &BestFive::of(pair, board).expect("from the flop on"),
                )
            });
            // A holding that beats the member now is no part of any danger.
            if from == Footing::Loss {
                let makes = *best_five;
                let to = Footing::Loss;
                return Outcome {
                    pair,
                    from,
                    to,
                    makes,
                };
            }
            let then = BestFive::of(pair, &with).expect("from the flop on");
            Outcome {
                pair,
                from,
                to: footing(&after[0], &then),
                makes: then,
            }
        })
        .collect();

    let (named, explicit) = name(&outcomes, &unseen);
    let mut dangers: Vec<Against> = Vec::new();
    {
        for (from, to, holding, makes) in named {
            match dangers
                .iter_mut()
                .find(|against| against.from == from && against.to == to && against.makes == makes)
            {
                Some(against) => against.holdings.push(holding),
                None => dangers.push(Against {
                    from,
                    to,
                    makes,
                    holdings: vec![holding],
                }),
            }
        }
    }
    for against in &mut dangers {
        against.holdings.sort_by_key(widest_and_lowest);
    }
    // A lead lost before a tie lost, a loss before a tie, then the strongest made hand first.
    dangers.sort_by(|one, other| {
        let key = |it: &Against| (it.from, std::cmp::Reverse(it.to));
        key(one).cmp(&key(other)).then_with(|| {
            let strength = |it: &Against| (it.makes.category, it.makes.ranks.clone());
            strength(other).cmp(&strength(one))
        })
    });
    let example = NextCard {
        card: Unseen::Card(next),
        best_five: after[0],
        improves,
        everyone_can_use: improves && helps_everyone(next, own, &with),
        dropped_out,
        dangers,
    };
    (example, !explicit)
}

/// Two unseen cards against the member, before and after the next card.
struct Outcome {
    pair: [Card; 2],
    from: Footing,
    to: Footing,
    makes: BestFive,
}

impl Outcome {
    fn is_danger(&self) -> bool {
        self.to > self.from
    }
}

/// Names for the holdings that a next card would move against the member, each with how it
/// moves them and the least that it makes. A name is used only when everything it stands for
/// moves the same way. Whatever no name of `unseen` covers alone is named by every two cards
/// that its pair stands for, and the second value says so.
fn name(outcomes: &[Outcome], unseen: &UnseenCards) -> (Vec<Named>, bool) {
    let names = unseen.holdings();
    let mut named = Vec::new();
    if !outcomes.iter().any(Outcome::is_danger) {
        return (named, false);
    }
    let mut told = vec![false; outcomes.len()];
    'names: for name in &names {
        let mut meant = Vec::new();
        let mut way = None;
        for (place, outcome) in outcomes.iter().enumerate() {
            if !name.is_in(&outcome.pair) {
                continue;
            }
            let goes = (outcome.from, outcome.to);
            if !outcome.is_danger() || way.is_some_and(|way| way != goes) {
                continue 'names;
            }
            way = Some(goes);
            meant.push(place);
        }
        let Some((from, to)) = way else {
            continue;
        };
        // A wider name already said all of this.
        if meant.iter().all(|place| told[*place]) {
            continue;
        }
        let makes = meant.iter().map(|place| &outcomes[*place].makes);
        let weakest = makes.min_by_key(|five| five.strength()).expect("not empty");
        for place in &meant {
            told[*place] = true;
        }
        named.push((from, to, *name, weakest.name()));
    }
    let mut explicit = false;
    for (place, outcome) in outcomes.iter().enumerate() {
        if outcome.is_danger() && !told[place] {
            for pair in unseen.stood_for(outcome.pair) {
                let [one, other] = pair.map(Unseen::Card);
                let holding = Holding::Two(one, other);
                named.push((outcome.from, outcome.to, holding, outcome.makes.name()));
            }
            explicit = true;
        }
    }
    (named, explicit)
}

/// A name for holdings that a next card would move from one footing to another.
type Named = (Footing, Footing, Holding, HandName);

/// Orders holdings from the widest name to the narrowest, and among names alike the lower
/// ranks first.
fn widest_and_lowest(holding: &Holding) -> (u8, Rank, Rank) {
    let width = |unseen: &Unseen| match unseen {
        Unseen::Suit(_) => 0,
        Unseen::Rank(_) => 1,
        Unseen::Card(_) => 2,
    };
    let rank = |unseen: &Unseen| match unseen {
        Unseen::Rank(rank) => *rank,
        Unseen::Card(card) => card.rank,
        Unseen::Suit(_) => Rank::Two,
    };
    match holding {
        Holding::One(one) => (width(one), rank(one), rank(one)),
        Holding::Two(one, other) => {
            let (high, low) = (rank(one).max(rank(other)), rank(one).min(rank(other)));
            (3 + width(one) + width(other), high, low)
        }
    }
}
