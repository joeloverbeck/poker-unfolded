//! What one more board card could do: to the member's best five, and to how it stands against
//! each holding a rival could have. Like the other possibilities, nothing here is counted or
//! weighed. The examples come in an order that the rules of help choose, never by likelihood.
//!
//! An example is of one next card and of one kind of rival, and names both as widely as is true. A
//! [`NextCard`] holds every example of the cards that it names.
//! What a card does by its rank is told of every unseen card of the rank. What it does by its suit,
//! such as a flush, is told of the suit where most cards of it do the same, and else of the card.

use std::cmp::{Ordering, Reverse};
use std::rc::Rc;

use crate::best_five::{BestFive, Category, HandName};
use crate::cards::{Card, Rank, Suit, deck};

use super::names::{Name, Only, names_by_rank, names_by_suit};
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

/// What one possible next card would do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextCard {
    /// The card, by the widest name that is true: what `improves` and `dangers` say holds for every
    /// unseen card of that rank or suit, apart from those in `but`. A rival who is said to hold a
    /// card of the suit is one only while another card of it comes.
    pub card: Unseen,
    /// The unseen cards of that rank or suit that this does not speak of, the lowest first.
    pub but: Vec<Card>,
    /// The member's best five with it. Where the cards make several, it is the weakest: those of a
    /// suit can, and so can those of a rank of which one gives the member a flush.
    pub best_five: BestFive,
    /// The card would make the best five stronger: it is an improvement. When some of the cards
    /// improve it and others do not, or not alike, this is `false`, and another example tells of
    /// each that does.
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
    /// What help says first: the lowest card that both improves the best five and is a danger, or
    /// else an improvement and a danger, each where there is one. It is two where no one name tells
    /// both of that card: its improvement and then its danger.
    pub lead: Vec<NextCard>,
    /// What help says of every other card that would improve the best five or is a danger, for the
    /// member to read at their own pace. It can speak again of a card in `lead`, by another name.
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
    let statements = deal.statements().into_iter();
    let mut said: Vec<(Statement, NextCard)> = statements
        .map(|statement| {
            let next_card = deal.next_card(&statement);
            (statement, next_card)
        })
        .collect();
    said.sort_by_key(|(statement, next_card)| {
        let does_both = next_card.improves && next_card.is_danger();
        (!does_both, deal.key(statement))
    });
    let lead = deal.lead(&said);
    let of = |place: &usize| said[*place].1.clone();
    let others = (0..said.len()).filter(|place| !lead.contains(place));
    NextCards {
        others: others.map(|place| of(&place)).collect(),
        lead: lead.iter().map(of).collect(),
    }
}

/// Where a statement comes among those that do as much: the lowest rank that it speaks of, a rank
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

/// Next cards of which the same is true, and the kinds of rival that all of them move alike.
struct Statement<'a> {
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

    /// How the member stands against this holding, and what it makes.
    fn against(&self, pair: [Card; 2]) -> &(Footing, BestFive) {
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

    /// What a statement can say that the card gives the member, and whether everyone could use it. Of
    /// a flush that the card's suit makes, it leaves the highest card open.
    fn gives(&self) -> Option<(Option<HandName>, bool)> {
        let made = (!self.improves_by_suit()).then(|| self.best_five.name());
        self.improves.then_some((made, self.everyone_can_use))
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

    /// Everything that is said of a next card, in no order.
    fn statements(&self) -> Vec<Statement<'_>> {
        let mut statements = Vec::new();
        for cards in self.alike() {
            self.tell(&cards, &mut statements);
        }
        // A flush that no statement has told of yet.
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
                    let mut statements = statements.iter();
                    statements
                        .any(|it: &Statement| it.cards.contains(place) && self.improve(&it.cards))
                };
                let left: Vec<usize> = all.iter().copied().filter(|it| !is_told(it)).collect();
                match left[..] {
                    [] => {}
                    [_] => add(&mut statements, left, None),
                    _ => add(&mut statements, all, None),
                }
            }
        }
        statements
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

    /// Adds the statements of `cards`, which are of one rank and leave the member with the same: what
    /// they all do, and then what each does by its suit alone.
    fn tell<'a>(&'a self, cards: &[usize], statements: &mut Vec<Statement<'a>>) {
        let first = &self.next[cards[0]];
        if first.improves && !first.improves_by_suit() {
            add(statements, cards.to_vec(), None);
        }
        // Whether the next danger of each card by its suit says what the card gives the member too.
        let mut says_improvement = vec![first.improves; cards.len()];
        for way in WAYS {
            // What the names of this way tell of already.
            let mut pairs_told = vec![false; self.unseen.len() * self.unseen.len()];
            let names = self.names(cards, way, &self.by_rank, &mut pairs_told);
            let by_rank = self.strongest(cards, &names);
            // What the cards give by their rank is said with every danger by their rank.
            if let Some(name) = by_rank.filter(|_| !first.improves_by_suit()) {
                self.tell_by_rank(cards, way, first.improves, name, statements);
            }
            for (place, says_improvement) in cards.iter().zip(&mut says_improvement) {
                let suit = self.next[*place].card.suit;
                let suit = self.suits.iter().position(|it| *it == suit);
                // A suit only ever makes a rival stronger, so what it does by itself is a loss.
                if by_rank.is_some() && (suit.is_none() || way.1 == Footing::Tie) {
                    continue;
                }
                let names = suit.map_or(&self.by_rank, |suit| &self.by_suit[suit]);
                let names = self.names(&[*place], way, names, &mut pairs_told.clone());
                if !names.is_empty() {
                    self.tell_by_suit(*place, way, *says_improvement, &names, statements);
                    *says_improvement = false;
                }
            }
            // A flush is said with a danger by its suit where there is one.
            if let Some(name) = by_rank.filter(|_| first.improves_by_suit()) {
                self.tell_by_rank(cards, way, says_improvement[0], name, statements);
                says_improvement[0] = false;
            }
        }
    }

    /// Adds what the cards do in this way by their rank. A statement that says nothing of what they
    /// give the member is of every card of the rank that does it, also of one that gives them a
    /// flush, and then that card needs none of its own.
    fn tell_by_rank<'a>(
        &'a self,
        cards: &[usize],
        way: Way,
        says_improvement: bool,
        name: &'a Name,
        statements: &mut Vec<Statement<'a>>,
    ) {
        let first = &self.next[cards[0]];
        let tells = |statement: &Statement| {
            let mut dangers = statement.dangers.iter();
            let covers = cards.iter().all(|place| statement.cards.contains(place));
            let is_true = |name| cards.iter().all(|place| self.is_true(name, *place, way));
            covers && dangers.any(|(theirs, name)| *theirs == way && is_true(name))
        };
        if first.improves_by_suit() && statements.iter().any(tells) {
            return;
        }
        if says_improvement {
            return add(statements, cards.to_vec(), Some((way, name)));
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
        add(statements, all, Some((way, name)));
    }

    /// Adds what the card does in this way by itself, which `names` say: one statement, of its suit
    /// where most of that does the same, and another where this card also makes a stronger hand
    /// possible, such as a straight flush.
    fn tell_by_suit<'a>(
        &'a self,
        place: usize,
        way: Way,
        says_improvement: bool,
        names: &[&'a Name],
        statements: &mut Vec<Statement<'a>>,
    ) {
        let shared = |name: &Name| self.shared(place, way, says_improvement, name);
        // Whether some statement already names a rival whom this very card would let win.
        let is_told_of = statements.iter().any(|statement| {
            let mut dangers = statement.dangers.iter();
            statement.cards.contains(&place)
                && dangers.any(|(theirs, name)| self.is_true(name, place, *theirs))
        });
        // A statement of the suit has told of it. Where its rival would have to hold this card,
        // naming another such rival would say the same again, once the card is told of at all.
        let already = statements.iter().find_map(|statement| {
            let mut dangers = statement.dangers.iter();
            let (_, name) = dangers.find(|(theirs, name)| {
                *theirs == way
                    && statement.cards.len() > 1
                    && (self.is_true(name, place, way) || is_told_of && name.needs(place))
                    && shared(name) == statement.cards
            })?;
            Some(*name)
        });
        let name = already.unwrap_or_else(|| {
            let of_suit = names.iter().copied().filter(|it| shared(it).len() > 1);
            let of_suit = self.strongest(&[place], &of_suit.collect::<Vec<_>>());
            let name = of_suit.or_else(|| self.strongest(&[place], names));
            let name = name.expect("some name says it");
            add(statements, shared(name), Some((way, name)));
            name
        });
        let category = self.least(&shared(name), name).category;
        let others = names.iter().copied().filter(|it| !it.is(name));
        let stronger = others.filter(|it| self.least(&[place], it).category > category);
        if let Some(name) = self.strongest(&[place], &stronger.collect::<Vec<_>>()) {
            add(statements, vec![place], Some((way, name)));
        }
    }

    /// The cards that one statement can say this of: those of the card's suit that do the same, or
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
            // A rival who needs the card themselves is none once it is dealt.
            let does = is_true(it) && self.has_flush(*it) == self.has_flush(place);
            (does || name.needs(*it)) && (!says_improvement || other.gives() == next.gives())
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
    /// and stands as it begins now. A lead lost needs only one rival who does not beat the member
    /// now, because its statement says no more than that they all would beat the member.
    /// [`Only::HigherThan`] is true only beside the member's own flush, where it says what decides.
    fn is_true(&self, name: &Name, next: usize, way: Way) -> bool {
        if !self.has_flush(next) && matches!(name.only, Some(Only::HigherThan(_))) {
            return false;
        }
        let mut found = false;
        for pair in name.pairs.iter().filter(|pair| !pair.contains(&next)) {
            let pair = pair.map(|place| self.unseen[place]);
            if self.next[next].rivals.against(pair).0 != way.1 {
                return false;
            }
            let now = self.now.against(pair).0;
            match way {
                (Footing::Lead, Footing::Loss) => found |= now != Footing::Loss,
                (from, _) if now != from => return false,
                _ => found = true,
            }
        }
        found
    }

    /// Whether the member would have a flush, of which a rival's can be said to be higher.
    fn has_flush(&self, next: usize) -> bool {
        self.next[next].best_five.category == Category::Flush
    }

    /// Whether the card turns a lead into a tie or a loss, or a tie into a loss, against anyone.
    fn is_danger(&self, next: usize) -> bool {
        let rivals = &self.next[next].rivals;
        let mut others = self.unseen.iter().enumerate().filter(|it| it.0 != next);
        others.any(|(place, one)| {
            let mut lower = self.unseen[..place].iter().enumerate();
            lower.any(|(place, other)| {
                let pair = [*one, *other];
                place != next && rivals.against(pair).0 > self.now.against(pair).0
            })
        })
    }

    /// The places in `said`, which is in order, of what help says first.
    fn lead(&self, said: &[(Statement, NextCard)]) -> Vec<usize> {
        let does_both = |place: &usize| self.next[*place].improves && self.is_danger(*place);
        let lowest = (0..self.next.len()).find(does_both);
        let rank = |place: usize| self.unseen[place].rank;
        let both = said.iter().position(|(statement, next_card)| {
            let mut cards = statement.cards.iter().copied();
            let is_lowest = |it| Some(rank(it)) == lowest.map(rank) && does_both(&it);
            next_card.improves && next_card.is_danger() && cards.any(is_lowest)
        });
        if let Some(both) = both {
            return vec![both];
        }
        let speaks_of_it = |it: &Statement| lowest.is_none_or(|card| it.cards.contains(&card));
        let improvement = |it: &(Statement, NextCard)| it.1.improves && speaks_of_it(&it.0);
        let danger = |it: &(Statement, NextCard)| it.1.is_danger() && speaks_of_it(&it.0);
        let lead = [
            said.iter().position(improvement),
            said.iter().position(danger),
        ];
        lead.into_iter().flatten().collect()
    }

    /// Those of `names` that are true of every one of `cards` in this way, each only when it tells
    /// of a holding that none before it did. What they tell of is kept in `pairs_told`.
    fn names<'a>(
        &self,
        cards: &[usize],
        way: Way,
        names: &'a [Name],
        pairs_told: &mut [bool],
    ) -> Vec<&'a Name> {
        let mut found = Vec::new();
        for name in names {
            if !cards.iter().all(|next| self.is_true(name, *next, way)) {
                continue;
            }
            let mut is_new = false;
            for pair in &name.pairs {
                let told = &mut pairs_told[pair[0] * self.unseen.len() + pair[1]];
                let cards = pair.map(|place| self.unseen[place]);
                let moves = self.now.against(cards).0 == way.0;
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
        pairs.map(|pair| rivals.against(pair).1).collect()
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

    /// Whether every one of the cards improves the best five and one statement can say how.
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
        let category = self.least(cards, name).category;
        // Beside the member's flush, a higher card of its suit says enough of another flush.
        if (!higher || category != Category::Flush) && cards.iter().all(alike) {
            let theirs = cards.iter().flat_map(|next| self.make(*next, name));
            return Reason::of(&theirs.collect::<Vec<_>>(), own(cards[0]));
        }
        let each = cards.iter().filter(|next| !name.needs(**next));
        let each = each.map(|next| Reason::of(&self.make(*next, name), own(*next)));
        let each: Vec<Reason> = each.collect();
        if !higher && each.iter().all(|it| it.is_like(&each[0])) {
            let joined = each.iter().cloned().reduce(|mut all, other| {
                all.join(&other);
                all
            });
            return joined.expect("a statement has a card");
        }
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

    /// The cards' name, and the unseen cards that it covers and the statement does not.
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

    fn key(&self, statement: &Statement) -> Key {
        let lowest = self.unseen[statement.cards[0]];
        let width = match self.named(&statement.cards).0 {
            Unseen::Rank(_) => 0,
            Unseen::Suit(_) => 1,
            Unseen::Card(_) => 2,
        };
        (lowest.rank, width, lowest.suit)
    }

    fn next_card(&self, statement: &Statement) -> NextCard {
        let cards = &statement.cards;
        let each = || cards.iter().map(|place| &self.next[*place]);
        let weakest = each().min_by_key(|next| next.best_five.strength());
        let weakest = weakest.expect("a statement has a card");
        let improves = self.improve(cards);
        let mut dangers: Vec<Against> = statement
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

/// Adds what is true of these cards to the statement that speaks of them, or to a new one.
fn add<'a>(
    statements: &mut Vec<Statement<'a>>,
    cards: Vec<usize>,
    danger: Option<(Way, &'a Name)>,
) {
    let place = statements
        .iter()
        .position(|statement| statement.cards == cards);
    let place = place.unwrap_or_else(|| {
        let dangers = Vec::new();
        statements.push(Statement { cards, dangers });
        statements.len() - 1
    });
    statements[place].dangers.extend(danger);
}
