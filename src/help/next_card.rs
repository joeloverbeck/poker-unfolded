//! What one more board card could do: to the member's best five, and to how it stands against
//! each holding a rival could have. Like the other possibilities, nothing here is counted or
//! weighed. The examples come in an order that the rules of help choose, never by likelihood.

use std::cmp::Ordering;
use std::collections::HashMap;

use crate::best_five::BestFive;
use crate::cards::{Card, Rank, Suit, deck};

use super::only_in;
use super::possibilities::{
    Holding, Reason, Unseen, UnseenCards, flush_suit, helps_everyone, kinds,
};

/// How the member's best five stands against a holding's on one board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Footing {
    Lead,
    Tie,
    Loss,
}

/// Holdings that one next card would move against the member, all in the same way and for the
/// same reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Against {
    /// How the member stands against each of them now.
    pub from: Footing,
    /// How the member would stand after the card: always worse than `from`.
    pub to: Footing,
    /// What each of them would make with the card, beside the member's best five with it.
    pub reason: Reason,
    /// The holdings, the widest first, and the lower ranks first among names alike.
    pub holdings: Vec<Holding>,
}

/// What one possible next card would do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextCard {
    /// The card, or every unseen card of its rank when all of them would do the same. They do
    /// the same too when some holdings could make more with one suit than with another, and then
    /// the reason says that some make more.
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

/// Every next card that would improve `best_five` or is a danger, as examples in order.
pub(super) fn next_cards(every: &[BestFive], own: [Card; 2], board: &[Card]) -> NextCards {
    let unseen = deck().filter(|card| !own.contains(card) && !board.contains(card));
    // A card's suit matters only where the board would then hold three of it.
    let suit_matters = |suit: Suit| board.iter().filter(|card| card.suit == suit).count() >= 2;
    let kinds = kinds(unseen, |card| {
        (card.rank, suit_matters(card.suit).then_some(card.suit))
    });

    // How the member stands against each holding now, which no next card changes.
    let mut before = HashMap::new();
    let mut examples: Vec<NextCard> = Vec::new();
    let mut ranks: Vec<Rank> = kinds.iter().map(|like| like[0].rank).collect();
    ranks.dedup();
    for rank in ranks {
        let of_rank = kinds.iter().filter(|like| like[0].rank == rank);
        let mut done: Vec<Effect> = of_rank
            .map(|like| what_it_does(like[0], every, own, board, &mut before))
            .collect();
        if done.iter().all(|it| it.by_rank && it.does_as(&done[0])) {
            let mut all = done.swap_remove(0);
            for (place, moved) in all.moved.iter_mut().enumerate() {
                for other in &done {
                    moved.reason.join(&other.moved[place].reason);
                }
            }
            all.example.card = Unseen::Rank(rank);
            examples.push(all.told());
        } else {
            examples.extend(done.into_iter().map(Effect::told));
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

/// What one next card would do, before the holdings that it moves alike are told together.
struct Effect {
    /// The example without its dangers.
    example: NextCard,
    /// Every holding that it would move against the member, by name.
    moved: Vec<Moved>,
    /// Every name in it holds for every unseen card of its kind.
    by_rank: bool,
}

/// A name for holdings that a next card would move from one footing to another, and why.
struct Moved {
    from: Footing,
    to: Footing,
    holding: Holding,
    reason: Reason,
}

impl Effect {
    /// Whether another card of the rank does the same. In one suit some holdings can make more
    /// than in another, such as a straight flush, and that alone makes no other example.
    fn does_as(&self, other: &Effect) -> bool {
        let does = |it: &Moved| {
            let reason = Reason {
                some_make_more: false,
                ..it.reason.clone()
            };
            (it.from, it.to, it.holding, reason)
        };
        let example = NextCard {
            card: other.example.card,
            ..self.example.clone()
        };
        example == other.example && self.moved.iter().map(does).eq(other.moved.iter().map(does))
    }

    /// The example with its dangers, each the holdings that move and win alike.
    fn told(self) -> NextCard {
        let mut dangers: Vec<Against> = Vec::new();
        for it in self.moved {
            let alike = |against: &&mut Against| {
                (against.from, against.to) == (it.from, it.to) && against.reason == it.reason
            };
            match dangers.iter_mut().find(alike) {
                Some(against) => against.holdings.push(it.holding),
                None => dangers.push(Against {
                    from: it.from,
                    to: it.to,
                    reason: it.reason,
                    holdings: vec![it.holding],
                }),
            }
        }
        for against in &mut dangers {
            against.holdings.sort_by_key(widest_and_lowest);
        }
        // A lead lost before a tie lost, a loss before a tie, then the strongest made hand first,
        // and of one made hand the holdings that come first.
        dangers.sort_by(|one, other| {
            let key = |it: &Against| (it.from, std::cmp::Reverse(it.to));
            let strength = |it: &Against| {
                let makes = &it.reason.makes;
                (makes.category, makes.ranks.clone())
            };
            let first = |it: &Against| widest_and_lowest(&it.holdings[0]);
            key(one)
                .cmp(&key(other))
                .then_with(|| strength(other).cmp(&strength(one)))
                .then_with(|| first(one).cmp(&first(other)))
        });
        NextCard {
            dangers,
            ..self.example
        }
    }
}

/// What the next card `next` would do.
fn what_it_does(
    next: Card,
    every: &[BestFive],
    own: [Card; 2],
    board: &[Card],
    before: &mut HashMap<[Card; 2], Footing>,
) -> Effect {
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
    let unseen = UnseenCards::beside_also(own, board, next, flush_suit(&with, 3));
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

    let (moved, explicit) = name(&outcomes, &unseen, &after[0]);
    Effect {
        example: NextCard {
            card: Unseen::Card(next),
            best_five: after[0],
            improves,
            everyone_can_use: improves && helps_everyone(next, own, &with),
            dropped_out,
            dangers: Vec::new(),
        },
        moved,
        by_rank: !explicit,
    }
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
/// moves them and why, beside `own`, the member's best five with the card. A name is used only
/// when everything it stands for moves the same way. Whatever no name of `unseen` covers alone
/// is named by every two cards that its pair stands for, and the second value says so.
fn name(outcomes: &[Outcome], unseen: &UnseenCards, own: &BestFive) -> (Vec<Moved>, bool) {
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
        let makes: Vec<BestFive> = meant.iter().map(|place| outcomes[*place].makes).collect();
        for place in &meant {
            told[*place] = true;
        }
        named.push(Moved {
            from,
            to,
            holding: *name,
            reason: Reason::of(&makes, own),
        });
    }
    let mut explicit = false;
    for (place, outcome) in outcomes.iter().enumerate() {
        if outcome.is_danger() && !told[place] {
            for pair in unseen.stood_for(outcome.pair) {
                let [one, other] = pair.map(Unseen::Card);
                named.push(Moved {
                    from: outcome.from,
                    to: outcome.to,
                    holding: Holding::Two(one, other),
                    reason: Reason::of(&[outcome.makes], own),
                });
            }
            explicit = true;
        }
    }
    (named, explicit)
}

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
