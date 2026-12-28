//! What one more board card could do: to the member's best five, and to how it stands against
//! each holding a rival could have. Like the other possibilities, nothing here is counted or
//! weighed. The examples come in an order that the rules of help choose, never by likelihood.
//!
//! An example is of one next card and of one kind of rival, and names both as widely as is true.
//! What a card does by its rank is told of every unseen card of the rank. What it does by its suit,
//! such as a flush, is told of the suit where most cards of it do the same, and else of the card.

use std::cmp::{Ordering, Reverse};
use std::rc::Rc;

use crate::best_five::{BestFive, Category, HandName};
use crate::cards::{Card, Rank, Suit, deck};

use super::only_in;
use super::possibilities::{Holding, Reason, Unseen, UnseenCards, flush_suit, helps_everyone};

/// How the member's best five stands against a holding's on one board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Footing {
    Lead,
    Tie,
    Loss,
}

/// One kind of rival that a next card would move against the member.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Against {
    /// How the member stands against them now. When a lead would become a loss, some of the
    /// holdings that the name covers can tie or beat the member already. Otherwise all of them
    /// stand as this says.
    pub from: Footing,
    /// How the member would stand against every one of them after the card: always worse than
    /// `from`.
    pub to: Footing,
    /// What they hold, by the widest name that is true.
    pub holding: Holding,
    /// What else their two cards have to be, where the name alone says too much.
    pub only: Option<Only>,
    /// What they would make with the card, beside the member's best five with it.
    pub reason: Reason,
}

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

/// What one possible next card would do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextCard {
    /// The card, by the widest name that is true: all that is said here holds for every unseen card
    /// of that rank or suit, apart from those in `but`. A rival who is said to hold a card of the
    /// suit is one only while another card of it comes.
    pub card: Unseen,
    /// The unseen cards of that rank or suit that this does not speak of, the lowest first.
    pub but: Vec<Card>,
    /// The member's best five with it. Of a suit, whose cards make several, it is the weakest.
    pub best_five: BestFive,
    /// The card would make the best five stronger: it is an improvement. When some cards of a suit
    /// improve it and others do not, this says nothing of it, and each that does has an example of
    /// its own.
    pub improves: bool,
    /// The improvement would help everyone alike, as [`super::Improvement`] says.
    pub everyone_can_use: bool,
    /// The member's private cards that play now and would not with it. It is empty for a suit.
    pub dropped_out: Vec<Card>,
    /// What the card would do against rivals who do not beat the member now, each an example of its
    /// own. It is a danger when this is not empty. A lead lost comes before a tie lost, and a loss
    /// before a tie. Of each, only one rival is named: the strongest made hand, and of one made
    /// hand the widest name and then the lowest ranks.
    pub dangers: Vec<Against>,
}

/// The next cards that would change something, as examples in the order help offers them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextCards {
    /// What help says first. One card when a single card both improves the best five and is a
    /// danger. Otherwise an improvement and a danger, each where there is one.
    pub lead: Vec<NextCard>,
    /// Every other card that would improve the best five or is a danger, for the member to read at
    /// their own pace.
    pub others: Vec<NextCard>,
}

impl NextCard {
    fn is_danger(&self) -> bool {
        !self.dangers.is_empty()
    }
}

/// How a next card moves a rival against the member: from one footing to a worse one.
type Way = (Footing, Footing);

/// The kinds of rival, in the order their examples come.
const WAYS: [Way; 3] = [
    (Footing::Lead, Footing::Loss),
    (Footing::Tie, Footing::Loss),
    (Footing::Lead, Footing::Tie),
];

/// Every next card that would improve the best five or is a danger, as examples in order.
pub(super) fn next_cards(every: &[BestFive], own: [Card; 2], board: &[Card]) -> NextCards {
    let deal = Deal::new(every, own, board);
    let mut examples: Vec<(Key, NextCard)> = deal
        .examples()
        .iter()
        .map(|example| (deal.place(example), deal.told(example)))
        .collect();
    examples.sort_by_key(|(place, example)| {
        let does_both = example.improves && example.is_danger();
        (!does_both, *place)
    });
    let mut examples: Vec<NextCard> = examples.into_iter().map(|(_, example)| example).collect();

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

/// Where an example comes among those that do as much: the lowest rank that it speaks of, a rank
/// before a suit before one card, and the suit.
type Key = (Rank, u8, Suit);

/// What the member sees, and what every unseen card and holding would make of it. A card is known by
/// its place in `unseen`, from the lowest rank up.
struct Deal {
    unseen: Vec<Card>,
    /// How the member stands against each holding now.
    now: Rivals,
    /// What each unseen card would do as the next card.
    next: Vec<Next>,
    /// The suits of which the board holds two or more. Only their cards can matter by their suit.
    suits: Vec<Suit>,
    /// Names for holdings by their ranks.
    by_rank: Vec<Name>,
    /// For each of `suits`, every name for holdings, by rank or by that suit, the widest first.
    by_suit: Vec<Vec<Name>>,
}

/// One unseen card as the next card of the board.
struct Next {
    card: Card,
    best_five: BestFive,
    improves: bool,
    everyone_can_use: bool,
    dropped_out: Vec<Card>,
    /// How the member would stand against each holding.
    rivals: Rc<Rivals>,
}

/// What every holding makes on one board, and how the member stands against it there.
struct Rivals {
    flush_suit: Option<Suit>,
    /// By the ranks of the two cards, and by whether each is of the flush suit.
    beside: Vec<Option<(Footing, BestFive)>>,
}

/// A name for holdings a rival could have.
struct Name {
    holding: Holding,
    only: Option<Only>,
    /// Every two unseen cards that it covers.
    pairs: Vec<[usize; 2]>,
}

/// Next cards of which the same is true, and the kinds of rival that all of them move alike.
struct Example<'a> {
    cards: Vec<usize>,
    dangers: Vec<(Way, &'a Name)>,
}

impl Rivals {
    const KINDS: usize = 2 * 13;

    fn on(board: &[Card], own: [Card; 2], best_five: &BestFive) -> Rivals {
        // A rival adds two cards to the board, so a third card of a suit on it puts a flush within
        // reach.
        let flush_suit = flush_suit(board, 3);
        let mut rivals = Rivals {
            flush_suit,
            beside: vec![None; Self::KINDS * Self::KINDS],
        };
        for pair in UnseenCards::beside(own, board, flush_suit).pairs() {
            let theirs = BestFive::of(pair, board).expect("from the flop on");
            let footing = match best_five.strength().cmp(&theirs.strength()) {
                Ordering::Greater => Footing::Lead,
                Ordering::Equal => Footing::Tie,
                Ordering::Less => Footing::Loss,
            };
            let [one, other] = pair;
            for pair in [[one, other], [other, one]] {
                let place = rivals.place(pair);
                rivals.beside[place] = Some((footing, theirs));
            }
        }
        rivals
    }

    fn place(&self, pair: [Card; 2]) -> usize {
        let kind =
            |card: Card| 2 * card.rank as usize + usize::from(Some(card.suit) == self.flush_suit);
        let [one, other] = pair.map(kind);
        one * Self::KINDS + other
    }

    fn holding(&self, pair: [Card; 2]) -> &(Footing, BestFive) {
        let there = self.beside[self.place(pair)].as_ref();
        there.expect("two unseen cards")
    }
}

impl Next {
    /// The card's suit gives the member a flush, or a higher one. Every other improvement comes from
    /// its rank.
    fn improves_by_suit(&self) -> bool {
        self.improves && self.best_five.category == Category::Flush
    }

    /// What an example can say that the card gives the member, and whether everyone could use it. Of
    /// a flush that the card's suit makes, it leaves the highest card open.
    fn gives(&self) -> Option<(Option<HandName>, bool)> {
        let made = (!self.improves_by_suit()).then(|| self.best_five.name());
        self.improves.then_some((made, self.everyone_can_use))
    }
}

impl Name {
    fn is(&self, other: &Name) -> bool {
        (self.holding, self.only) == (other.holding, other.only)
    }

    /// Whether everyone it covers holds this card.
    fn holds(&self, card: Card) -> bool {
        let this = Unseen::Card(card);
        match self.holding {
            Holding::One(one) => one == this,
            Holding::Two(one, other) => one == this || other == this,
        }
    }

    /// The widest names first, and among names alike the lower ranks first.
    fn width(&self) -> (u8, Rank, Rank) {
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
        let limited = match self.only {
            None | Some(Only::HigherThan(_)) => 0,
            Some(Only::OfDifferentSuits) => 5,
            Some(Only::NotOf(_)) => 10,
        };
        match &self.holding {
            Holding::One(one) => (limited + width(one), rank(one), rank(one)),
            Holding::Two(one, other) => {
                let (high, low) = (rank(one).max(rank(other)), rank(one).min(rank(other)));
                (limited + 3 + width(one) + width(other), high, low)
            }
        }
    }
}

impl Deal {
    fn new(every: &[BestFive], own: [Card; 2], board: &[Card]) -> Deal {
        let mut unseen: Vec<Card> = deck()
            .filter(|card| !own.contains(card) && !board.contains(card))
            .collect();
        unseen.sort();
        let of_suit = |suit| board.iter().filter(|card| card.suit == suit).count();
        let suits = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];
        let suits: Vec<Suit> = suits.into_iter().filter(|it| of_suit(*it) >= 2).collect();

        let mut next: Vec<Next> = Vec::new();
        for card in &unseen {
            let with: Vec<Card> = [board, &[*card]].concat();
            let after = BestFive::every(own, &with);
            let improves = after[0].strength() > every[0].strength();
            // A card of another suit does what the one of its rank before it does.
            let alike = next.last().filter(|before| {
                before.card.rank == card.rank
                    && !suits.contains(&before.card.suit)
                    && !suits.contains(&card.suit)
            });
            let rivals = match alike {
                Some(alike) => Rc::clone(&alike.rivals),
                None => Rc::new(Rivals::on(&with, own, &after[0])),
            };
            let dropped_out = only_in(every, &after).into_iter();
            next.push(Next {
                card: *card,
                best_five: after[0],
                improves,
                everyone_can_use: improves && helps_everyone(*card, own, &with),
                dropped_out: dropped_out.filter(|card| own.contains(card)).collect(),
                rivals,
            });
        }
        Deal {
            now: Rivals::on(board, own, &every[0]),
            next,
            by_rank: names_by_rank(&unseen, &suits),
            by_suit: suits
                .iter()
                .map(|suit| {
                    let mut names = names_by_rank(&unseen, &suits);
                    names.extend(names_by_suit(&unseen, own, board, *suit));
                    names.sort_by_key(|name| Reverse(name.pairs.len()));
                    names
                })
                .collect(),
            suits,
            unseen,
        }
    }

    /// Every example there is, in no order.
    fn examples(&self) -> Vec<Example<'_>> {
        let mut examples = Vec::new();
        for cards in self.alike() {
            self.tell(&cards, &mut examples);
        }
        // A flush that no example has told of yet.
        for suit in &self.suits {
            for everyone in [false, true] {
                let of_suit = |place: &usize| {
                    let next = &self.next[*place];
                    next.card.suit == *suit
                        && next.improves_by_suit()
                        && next.everyone_can_use == everyone
                };
                let all: Vec<usize> = (0..self.next.len()).filter(of_suit).collect();
                let is_told = |place: &usize| {
                    let mut examples = examples.iter();
                    examples.any(|it: &Example| it.cards.contains(place) && self.improve(&it.cards))
                };
                let left: Vec<usize> = all.iter().copied().filter(|it| !is_told(it)).collect();
                match left[..] {
                    [] => {}
                    [_] => add(&mut examples, left, None),
                    _ => add(&mut examples, all, None),
                }
            }
        }
        examples
    }

    /// The unseen cards in groups of one rank that leave the member with an equally strong best five.
    /// Those that give a flush come last.
    fn alike(&self) -> Vec<Vec<usize>> {
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for (place, next) in self.next.iter().enumerate() {
            let is_alike = |group: &&mut Vec<usize>| {
                let first = &self.next[group[0]];
                first.card.rank == next.card.rank
                    && first.best_five.strength() == next.best_five.strength()
            };
            match groups.iter_mut().find(is_alike) {
                Some(group) => group.push(place),
                None => groups.push(vec![place]),
            }
        }
        groups.sort_by_key(|group| self.next[group[0]].improves_by_suit());
        groups
    }

    /// Adds the examples of `cards`, which are of one rank and leave the member with the same: what
    /// they all do, and then what each does by its suit alone.
    fn tell<'a>(&'a self, cards: &[usize], examples: &mut Vec<Example<'a>>) {
        let first = &self.next[cards[0]];
        if first.improves && !first.improves_by_suit() {
            add(examples, cards.to_vec(), None);
        }
        let mut says_improvement: Vec<bool> = cards
            .iter()
            .map(|place| self.next[*place].improves)
            .collect();
        for way in WAYS {
            // What the names of this way tell of already.
            let mut told = vec![false; self.unseen.len() * self.unseen.len()];
            let names = self.names(cards, way, &self.by_rank, &mut told);
            let by_rank = self.strongest(cards, &names);
            if let Some(name) = by_rank {
                self.tell_by_rank(cards, way, says_improvement[0], name, examples);
            }
            for (place, says_improvement) in cards.iter().zip(&mut says_improvement) {
                let suit = self.next[*place].card.suit;
                let suit = self.suits.iter().position(|it| *it == suit);
                // A suit only ever makes a rival stronger, so what it does by itself is a loss.
                if by_rank.is_some() && (suit.is_none() || way.1 == Footing::Tie) {
                    continue;
                }
                let names = suit.map_or(&self.by_rank, |suit| &self.by_suit[suit]);
                let names = self.names(&[*place], way, names, &mut told.clone());
                if !names.is_empty() {
                    self.tell_by_suit(*place, way, *says_improvement, &names, examples);
                    *says_improvement = false;
                }
            }
        }
    }

    /// Adds what the cards do in this way by their rank. An example that says nothing of what they
    /// give the member is of every card of the rank that does it, also of one that gives them a
    /// flush, and then that card needs none of its own.
    fn tell_by_rank<'a>(
        &'a self,
        cards: &[usize],
        way: Way,
        says_improvement: bool,
        name: &'a Name,
        examples: &mut Vec<Example<'a>>,
    ) {
        let first = &self.next[cards[0]];
        let tells = |example: &Example| {
            let mut dangers = example.dangers.iter();
            let covers = cards.iter().all(|place| example.cards.contains(place));
            covers && dangers.any(|(theirs, _)| *theirs == way)
        };
        if first.improves_by_suit() && examples.iter().any(tells) {
            return;
        }
        if says_improvement {
            return add(examples, cards.to_vec(), Some((way, name)));
        }
        let does = |place: &usize| {
            let next = &self.next[*place];
            // A tie names the five ranks that both play.
            let as_level = next.best_five.strength() == first.best_five.strength();
            next.card.rank == first.card.rank
                && (way.1 != Footing::Tie || as_level)
                && self.is_true(name, *place, way)
        };
        let all = (0..self.next.len()).filter(does).collect();
        add(examples, all, Some((way, name)));
    }

    /// Adds what the card does in this way by itself, which `names` say: one example, of its suit
    /// where most of that does the same, and another where this card also makes a stronger hand
    /// possible, such as a straight flush.
    fn tell_by_suit<'a>(
        &'a self,
        place: usize,
        way: Way,
        says_improvement: bool,
        names: &[&'a Name],
        examples: &mut Vec<Example<'a>>,
    ) {
        let card = self.next[place].card;
        let shared = |name: &Name| self.shared(place, way, says_improvement, name);
        // Whether some example already names a rival whom this very card would let win.
        let is_told_of = examples.iter().any(|example| {
            let mut dangers = example.dangers.iter();
            example.cards.contains(&place)
                && dangers.any(|(theirs, name)| self.is_true(name, place, *theirs))
        });
        // An example of the suit has told of it. Where its rival would have to hold this card,
        // naming another such rival would say the same again, once the card is told of at all.
        let told = examples.iter().find_map(|example| {
            let mut dangers = example.dangers.iter();
            let (_, name) = dangers.find(|(theirs, name)| {
                *theirs == way
                    && example.cards.len() > 1
                    && (self.is_true(name, place, way) || is_told_of && name.holds(card))
                    && shared(name) == example.cards
            })?;
            Some(*name)
        });
        let name = told.unwrap_or_else(|| {
            let of_suit = names.iter().copied().filter(|it| shared(it).len() > 1);
            let of_suit = self.strongest(&[place], &of_suit.collect::<Vec<_>>());
            let name = of_suit.or_else(|| self.strongest(&[place], names));
            let name = name.expect("some name says it");
            add(examples, shared(name), Some((way, name)));
            name
        });
        let category = self.least(&shared(name), name).category;
        let others = names.iter().copied().filter(|it| !it.is(name));
        let stronger = others.filter(|it| self.least(&[place], it).category > category);
        if let Some(name) = self.strongest(&[place], &stronger.collect::<Vec<_>>()) {
            add(examples, vec![place], Some((way, name)));
        }
    }

    /// The cards that one example can say this of: those of the card's suit that do the same, or
    /// the card alone when they are not most of the suit.
    fn shared(&self, place: usize, way: Way, says_improvement: bool, name: &Name) -> Vec<usize> {
        let next = &self.next[place];
        // The five ranks of a tie go with the card.
        if way.1 == Footing::Tie || !self.suits.contains(&next.card.suit) {
            return vec![place];
        }
        let of_suit = |it: &usize| self.next[*it].card.suit == next.card.suit;
        let of_suit: Vec<usize> = (0..self.next.len()).filter(of_suit).collect();
        let is_true = |it: &usize| self.is_true(name, *it, way);
        let does = |it: &usize| {
            let other = &self.next[*it];
            // Whoever holds the card themselves is no rival once it is dealt.
            (is_true(it) || name.holds(other.card))
                && (!says_improvement || other.gives() == next.gives())
        };
        let alike: Vec<usize> = of_suit.iter().copied().filter(does).collect();
        // What a card gives by its rank is told with the card, unless the whole suit gives it.
        let by_rank = says_improvement && !next.improves_by_suit();
        let enough = match by_rank {
            true => alike.len() == of_suit.len(),
            false => 2 * alike.iter().filter(|it| is_true(it)).count() > of_suit.len(),
        };
        if enough { alike } else { vec![place] }
    }

    /// Whether every holding that the name covers would stand as `way` ends once the card is dealt,
    /// and stands as it begins now. A lead lost needs only one rival that the member beats now,
    /// because its example says no more than that they all would beat the member.
    fn is_true(&self, name: &Name, next: usize, way: Way) -> bool {
        let has_flush = self.next[next].best_five.category == Category::Flush;
        let any_of_suit = matches!(
            name.holding,
            Holding::One(Unseen::Suit(_)) | Holding::Two(Unseen::Suit(_), Unseen::Suit(_))
        );
        // Beside the member's own flush, what decides is a card higher than theirs.
        if any_of_suit && has_flush != matches!(name.only, Some(Only::HigherThan(_))) {
            return false;
        }
        let mut found = false;
        for pair in name.pairs.iter().filter(|pair| !pair.contains(&next)) {
            let pair = pair.map(|place| self.unseen[place]);
            if self.next[next].rivals.holding(pair).0 != way.1 {
                return false;
            }
            let as_it_begins = self.now.holding(pair).0 == way.0;
            if !as_it_begins && way != (Footing::Lead, Footing::Loss) {
                return false;
            }
            found |= as_it_begins;
        }
        found
    }

    /// Those of `names` that are true of every one of `cards` in this way, each only when it tells
    /// of a holding that none before it did. What they tell of is kept in `told`.
    fn names<'a>(
        &self,
        cards: &[usize],
        way: Way,
        names: &'a [Name],
        told: &mut [bool],
    ) -> Vec<&'a Name> {
        let mut found = Vec::new();
        for name in names {
            if !cards.iter().all(|next| self.is_true(name, *next, way)) {
                continue;
            }
            let mut is_new = false;
            for pair in &name.pairs {
                let told = &mut told[pair[0] * self.unseen.len() + pair[1]];
                let cards = pair.map(|place| self.unseen[place]);
                let moves = self.now.holding(cards).0 == way.0;
                is_new |= moves && !*told;
                *told = true;
            }
            if is_new {
                found.push(name);
            }
        }
        found
    }

    /// The best fives of every holding that the name covers once this card is dealt.
    fn make(&self, next: usize, name: &Name) -> Vec<BestFive> {
        let possible = name.pairs.iter().filter(|pair| !pair.contains(&next));
        let pairs = possible.map(|pair| pair.map(|place| self.unseen[place]));
        let rivals = &self.next[next].rivals;
        pairs.map(|pair| rivals.holding(pair).1).collect()
    }

    /// The weakest best five that a holding the name covers would have with one of the cards.
    fn least(&self, cards: &[usize], name: &Name) -> BestFive {
        let theirs = cards.iter().flat_map(|next| self.make(*next, name));
        let least = theirs.min_by_key(|five| five.strength());
        least.expect("a name covers some holding")
    }

    /// The name of the strongest made hand, and of one made hand the widest and lowest.
    fn strongest<'a>(&self, cards: &[usize], names: &[&'a Name]) -> Option<&'a Name> {
        names.iter().copied().min_by_key(|name| {
            let HandName { category, ranks } = self.least(cards, name).name();
            (Reverse((category, ranks)), name.width())
        })
    }

    /// Whether every one of the cards improves the best five and one example can say how.
    fn improve(&self, cards: &[usize]) -> bool {
        let first = self.next[cards[0]].gives();
        first.is_some() && cards.iter().all(|place| self.next[*place].gives() == first)
    }

    /// Why the rivals of this name beat or tie the member with each of the cards.
    fn reason(&self, cards: &[usize], name: &Name) -> Reason {
        let own = |next: usize| &self.next[next].best_five;
        let higher = matches!(name.only, Some(Only::HigherThan(_)));
        let alike = |it: &usize| {
            self.next[*it].card.rank == self.next[cards[0]].card.rank
                && own(*it).strength() == own(cards[0]).strength()
        };
        if !higher && cards.iter().all(alike) {
            let theirs = cards.iter().flat_map(|next| self.make(*next, name));
            return Reason::of(&theirs.collect::<Vec<_>>(), own(cards[0]));
        }
        let each = cards.iter().filter(|next| !name.holds(self.unseen[**next]));
        let each = each.map(|next| Reason::of(&self.make(*next, name), own(*next)));
        let each: Vec<Reason> = each.collect();
        if !higher && each.iter().all(|it| it.is_like(&each[0])) {
            let joined = each.iter().cloned().reduce(|mut all, other| {
                all.join(&other);
                all
            });
            return joined.expect("an example has a card");
        }
        let category = self.least(cards, name).category;
        let theirs = cards.iter().flat_map(|next| self.make(*next, name));
        Reason {
            makes: HandName {
                category,
                ranks: Vec::new(),
            },
            some_make_more: theirs.into_iter().any(|five| five.category > category),
            first_difference: None,
        }
    }

    /// The cards' name, and the unseen cards that it covers and the example does not.
    fn named(&self, cards: &[usize]) -> (Unseen, Vec<Card>) {
        let first = self.next[cards[0]].card;
        let but = |name: Unseen| {
            let others = (0..self.unseen.len()).filter(|place| !cards.contains(place));
            let others = others.map(|place| self.unseen[place]);
            let others = others.filter(|card| name.stands_for(card));
            (name, others.collect::<Vec<_>>())
        };
        let one_rank = cards.iter().all(|it| self.unseen[*it].rank == first.rank);
        let named = match one_rank {
            true => but(Unseen::Rank(first.rank)),
            false => but(Unseen::Suit(first.suit)),
        };
        match cards {
            [_] if !named.1.is_empty() => (Unseen::Card(first), Vec::new()),
            _ => named,
        }
    }

    fn place(&self, example: &Example) -> Key {
        let lowest = self.unseen[example.cards[0]];
        let width = match self.named(&example.cards).0 {
            Unseen::Rank(_) => 0,
            Unseen::Suit(_) => 1,
            Unseen::Card(_) => 2,
        };
        (lowest.rank, width, lowest.suit)
    }

    fn told(&self, example: &Example) -> NextCard {
        let cards = &example.cards;
        let each = || cards.iter().map(|place| &self.next[*place]);
        let weakest = each().min_by_key(|next| next.best_five.strength());
        let weakest = weakest.expect("an example has a card");
        let improves = self.improve(cards);
        let mut dangers: Vec<Against> = example
            .dangers
            .iter()
            .map(|((from, to), name)| Against {
                from: *from,
                to: *to,
                holding: name.holding,
                only: name.only,
                reason: self.reason(cards, name),
            })
            .collect();
        dangers.sort_by_key(|it| {
            let HandName { category, ranks } = it.reason.makes.clone();
            (Reverse(it.to), it.from, Reverse((category, ranks)))
        });
        let (card, but) = self.named(cards);
        NextCard {
            dropped_out: match card {
                Unseen::Suit(_) => Vec::new(),
                Unseen::Rank(_) | Unseen::Card(_) => weakest.dropped_out.clone(),
            },
            card,
            but,
            best_five: weakest.best_five,
            improves,
            everyone_can_use: improves && each().all(|next| next.everyone_can_use),
            dangers,
        }
    }
}

/// Adds what is true of these cards to the example that speaks of them, or to a new one.
fn add<'a>(examples: &mut Vec<Example<'a>>, cards: Vec<usize>, danger: Option<(Way, &'a Name)>) {
    let place = examples.iter().position(|example| example.cards == cards);
    let place = place.unwrap_or_else(|| {
        let dangers = Vec::new();
        examples.push(Example { cards, dangers });
        examples.len() - 1
    });
    examples[place].dangers.extend(danger);
}

/// Every name for holdings by one rank or two, the widest first. One that leaves out the flushes of
/// `suits` comes after the same ranks without that.
fn names_by_rank(unseen: &[Card], suits: &[Suit]) -> Vec<Name> {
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

/// Every name for holdings with one card or two of `suit`.
fn names_by_suit(unseen: &[Card], own: [Card; 2], board: &[Card], suit: Suit) -> Vec<Name> {
    let any = Unseen::Suit(suit);
    let cards: Vec<Card> = unseen
        .iter()
        .copied()
        .filter(|it| it.suit == suit)
        .collect();
    // Cards that the member sees, each with another number of unseen cards above it. Between two
    // that have the same, the member's own is named, or else the higher.
    let mut seen: Vec<Card> = [&own, board].concat();
    seen.retain(|card| card.suit == suit);
    seen.sort_by_key(|card| Reverse((own.contains(card), card.rank)));
    let above = |than: &Card| cards.iter().filter(|card| card.rank > than.rank).count();
    let mut limits: Vec<Card> = Vec::new();
    for card in seen {
        // The only card above has a name of its own.
        if above(&card) > 1 && !limits.iter().any(|it| above(it) == above(&card)) {
            limits.push(card);
        }
    }

    let mut names = Vec::new();
    let mut add = |holding, only| names.push(Name::of(holding, only, unseen));
    for only in [None]
        .into_iter()
        .chain(limits.iter().map(|it| Some(Only::HigherThan(*it))))
    {
        add(Holding::One(any), only);
        add(Holding::Two(any, any), only);
    }
    let mut ranks: Vec<Rank> = unseen.iter().map(|card| card.rank).collect();
    ranks.dedup();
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
}
