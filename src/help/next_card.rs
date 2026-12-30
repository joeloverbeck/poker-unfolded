//! What one more board card could do: let a rival win who does not beat the member now, or make the
//! member's best five stronger. Like the other possibilities, nothing here is counted or weighed. What
//! help shows of it is chosen by the rules below, never by likelihood.
//!
//! A danger is stated by itself. What the same card gives the member decides neither its name nor its
//! place, so that it can name the card as widely as it is true: a suit for a flush, a rank for most other
//! hands, and one card where only that one does it.

use std::cmp::Reverse;
use std::rc::Rc;

use crate::best_five::{BestFive, Category, Difference, HandName};
use crate::cards::{Card, Rank, Suit, deck};

use super::possibilities::{
    FirstDifference, Holding, Reason, Rivals, Unseen, flush_suit, helps_everyone,
};
use super::threats::{self, HoldingsThatBeat, ThreatKind};

/// Next cards of which one thing is true.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextCard {
    /// The widest name for them. It is a suit where two cards of it or more do this by their suit, and
    /// a rank where two do it by their rank, or the only one left.
    pub name: Unseen,
    /// The cards that are meant, the lowest first.
    pub cards: Vec<Card>,
    /// The unseen cards that the name covers and that do not do it, the lowest first. In a danger, a
    /// card that only the rival themselves could hold is in neither list, since it cannot come then.
    pub left_out: Vec<Card>,
}

/// Next cards that would let a rival win who does not beat the member now, with one made hand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Danger {
    pub next: NextCard,
    /// The threat that would stand on the board after each of the cards: one made hand, and every holding
    /// that would make it. A flush has no ranks where the cards of its suit make several. Some of the holdings can beat
    /// the member already. With at least one of the cards, one of them does not.
    pub threat: ThreatKind,
    /// The category that the member would have beside it, or the lowest where the cards make several.
    pub own: Category,
    /// The member's highest private card of the suit, where both would have a flush and not every card
    /// of the suit gives a rival the higher one: the holdings are those with a card above it.
    pub above: Option<Card>,
}

/// Next cards that would make the member's best five stronger, all in one way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextCardHelps {
    pub next: NextCard,
    /// The made hand that each of them would give the member. It is the one they have where only a
    /// side card gets higher. A flush has no ranks where the cards of its suit make several.
    pub makes: HandName,
    /// Everyone could use the card as well, as [`super::Improvement`] says.
    pub everyone_can_use: bool,
    /// What the same cards could do for a rival who does not beat the member now.
    pub but: Option<But>,
}

/// What a card that helps the member could also do for a rival.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum But {
    /// This danger is true of each of the cards, the strongest that they have in common. A card that only
    /// the rival themselves could hold counts as one of them.
    Danger(Danger),
    /// These cards would each let some rival win. No one danger is true of all that help.
    Cards {
        /// The cards, the lowest first.
        cards: Vec<Card>,
        /// These are all the cards that help. Otherwise any others that could let a rival win are told by
        /// the danger that is shown beside this.
        every: bool,
        /// The highest category that each of them could give a rival, where it is the same.
        makes: Option<Category>,
    },
}

/// One of the two examples that help shows of the next card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NextExample {
    /// The danger that hurts most.
    Hurts(Danger),
    /// The improvement that helps most.
    Helps(NextCardHelps),
}

/// What the next card could do to the member's best five.
pub(super) struct Outlook {
    pub(super) dangers: Vec<Danger>,
    pub(super) shown: Vec<NextExample>,
}

/// Works out every danger, and which card hurts most and which helps most.
pub(super) fn outlook(
    best_five: &BestFive,
    own: [Card; 2],
    board: &[Card],
    now: &Rivals,
) -> Outlook {
    let deal = Deal::new(best_five, own, board, now);
    let dangers = deal.dangers();
    let helps = deal.helps_most();
    // A "but" tells the strongest hand that the card could give a rival, and what hurts most is the
    // widest card.
    let but = helps.as_ref().and_then(|helps| common(helps, &dangers));
    let mut widest_first: Vec<&Found> = dangers.iter().collect();
    widest_first.sort_by_key(|found| found.danger.next.width());
    let every = || widest_first.iter().map(|found| &found.danger);
    let already_said = |danger: &Danger| {
        let (Some(helps), Some(but)) = (&helps, but) else {
            return false;
        };
        let meant = &helps.next.cards;
        let of_the_same = danger.next.name == helps.next.name
            || danger.next.cards.iter().all(|it| meant.contains(it));
        danger == but && of_the_same
    };
    let hurts = every().find(|danger| !already_said(danger)).cloned();
    let but = match (&helps, but) {
        (_, Some(danger)) => Some(But::Danger(danger.clone())),
        (Some(helps), None) => of_some(helps, &dangers, hurts.as_ref()),
        (None, None) => None,
    };
    let helps = helps.map(|helps| NextCardHelps { but, ..helps });
    let mut shown: Vec<NextExample> = hurts.into_iter().map(NextExample::Hurts).collect();
    shown.extend(helps.map(NextExample::Helps));
    // Where both are in one row, the rival's stays first.
    shown.sort_by_key(|example| Reverse(example.category()));
    Outlook {
        dangers: every().cloned().collect(),
        shown,
    }
}

/// The strongest danger that every card that helps would be.
fn common<'a>(helps: &NextCardHelps, dangers: &'a [Found]) -> Option<&'a Danger> {
    let meant = &helps.next.cards;
    let found = dangers.iter().find(|Found { danger, new, .. }| {
        let cannot_come = |card| danger.next.speaks_of(card) && !danger.next.cards.contains(card);
        meant.iter().any(|card| new.contains(card))
            && meant
                .iter()
                .all(|card| new.contains(card) || cannot_come(card))
    });
    found.map(|found| &found.danger)
}

/// What only some of the cards that help could do for a rival, or each in its own way. Of those cards
/// it leaves out the ones that the danger on show speaks of.
fn of_some(helps: &NextCardHelps, dangers: &[Found], shown: Option<&Danger>) -> Option<But> {
    // The dangers come with the highest category first.
    let highest = |card: &Card| {
        let mut of_it = dangers.iter().filter(|it| it.new.contains(card));
        of_it.next().map(|it| it.danger.threat.makes.category)
    };
    let meant = helps.next.cards.iter();
    let mut found: Vec<(Card, Category)> = meant
        .filter_map(|card| Some((*card, highest(card)?)))
        .collect();
    let every = found.len() == helps.next.cards.len();
    if !every {
        found.retain(|(card, _)| !shown.is_some_and(|shown| shown.next.speaks_of(card)));
    }
    let (_, category) = *found.first()?;
    Some(But::Cards {
        every,
        makes: found.iter().all(|it| it.1 == category).then_some(category),
        cards: found.into_iter().map(|(card, _)| card).collect(),
    })
}

impl NextExample {
    fn category(&self) -> Category {
        match self {
            NextExample::Hurts(danger) => danger.threat.makes.category,
            NextExample::Helps(helps) => helps.makes.category,
        }
    }
}

impl NextCard {
    /// Whether the name covers this card without leaving it out.
    fn speaks_of(&self, card: &Card) -> bool {
        self.name.stands_for(card) && !self.left_out.contains(card)
    }

    /// How wide the name is: a suit before a rank, and a rank before one card.
    fn width(&self) -> u8 {
        match self.name {
            Unseen::Suit(_) => 0,
            Unseen::Rank(_) => 1,
            Unseen::Card(_) => 2,
        }
    }
}

/// The order of possible cards and of dangers, the strongest first: the highest row, the widest card,
/// the strongest made hand and the lowest card.
type Choice = (Reverse<Category>, u8, Reverse<Vec<Rank>>, Card);

/// `least` is the weakest made hand that the cards lead to.
fn choice(next: &NextCard, lowest: Card, least: HandName) -> Choice {
    let HandName { category, ranks } = least;
    (Reverse(category), next.width(), Reverse(ranks), lowest)
}

/// What the member sees, and what every unseen card would make of it.
struct Deal<'a> {
    own: [Card; 2],
    board: &'a [Card],
    best_five: &'a BestFive,
    /// What every rival has now.
    now: &'a Rivals,
    /// Every unseen card as the next one of the board, from the lowest up.
    next: Vec<After>,
}

/// The board with one more card.
struct After {
    card: Card,
    best_five: BestFive,
    improves: bool,
    everyone_can_use: bool,
    /// Two cards of one rank share this when no suit tells them apart.
    rivals: Rc<Rivals>,
}

/// What a rival would do with a next card: the category, the ranks of the made hand, and the member's
/// card that is beaten where both have the same made hand. A stronger best five never does less. The
/// ranks of a flush are left out, because they go with the card.
type Does = (Category, [Option<Rank>; 2], Option<Rank>);

fn does(theirs: &BestFive, own: &BestFive) -> Does {
    if theirs.category == Category::Flush {
        return (Category::Flush, [None; 2], None);
    }
    let made = |five: &BestFive| (five.category, five.named_by());
    let (category, ranks) = made(theirs);
    let beaten = match theirs.first_difference(own) {
        Some(Difference::Rank { weaker, .. }) if made(own) == (category, ranks) => Some(weaker),
        _ => None,
    };
    (category, ranks, beaten)
}

/// A danger, and those of its cards that make it one.
struct Found {
    choice: Choice,
    danger: Danger,
    /// The cards that let a rival win who does not beat the member now. What the danger says can be true
    /// of more cards, where whoever would hold the rest beats the member already.
    new: Vec<Card>,
}

/// One made hand that beats the member after a card, and every holding that would make it.
struct Beaten {
    made: Made,
    holdings: Vec<HoldingsThatBeat>,
}

/// Which made hand it is, and whether it is the member's own with a higher side card.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Made {
    category: Category,
    ranks: [Option<Rank>; 2],
    is_own: bool,
}

impl Made {
    fn of((category, ranks, beaten): Does) -> Made {
        Made {
            category,
            ranks,
            is_own: beaten.is_some(),
        }
    }

    fn name(&self) -> HandName {
        HandName {
            category: self.category,
            ranks: self.ranks.into_iter().flatten().collect(),
        }
    }
}

impl Beaten {
    fn all_holdings(&self) -> impl Iterator<Item = &Holding> {
        self.holdings.iter().flat_map(|it| &it.holdings)
    }
}

impl<'a> Deal<'a> {
    fn new(
        best_five: &'a BestFive,
        own: [Card; 2],
        board: &'a [Card],
        now: &'a Rivals,
    ) -> Deal<'a> {
        let unseen = deck().filter(|card| !own.contains(card) && !board.contains(card));
        let mut unseen: Vec<Card> = unseen.collect();
        unseen.sort_unstable();
        // With one more card of any other suit there is still no flush of it for anybody else.
        let by_its_suit =
            |card: &Card| flush_suit(&with(board, *card), 3).is_some_and(|suit| suit == card.suit);
        let mut next: Vec<After> = Vec::new();
        for card in unseen {
            let board = with(board, card);
            let after = BestFive::of(own, &board).expect("from the flop on");
            let improves = after.strength() > best_five.strength();
            let alike = next.last().filter(|before| {
                before.card.rank == card.rank && !by_its_suit(&before.card) && !by_its_suit(&card)
            });
            let rivals = match alike {
                Some(alike) => Rc::clone(&alike.rivals),
                None => Rc::new(Rivals::of(&after, own, &board)),
            };
            next.push(After {
                card,
                best_five: after,
                improves,
                everyone_can_use: improves && helps_everyone(card, own, &board),
                rivals,
            });
        }
        Deal {
            own,
            board,
            best_five,
            now,
            next,
        }
    }

    // ---- What helps ----

    /// The improvement that comes first: by the member's own cards before one for everyone.
    fn helps_most(&self) -> Option<NextCardHelps> {
        let mut found: Vec<(Choice, NextCardHelps)> = Vec::new();
        for first in self.next.iter().filter(|it| it.improves) {
            let by_suit = first.best_five.category == Category::Flush;
            let alike = |it: &&After| {
                let as_much = match by_suit {
                    true => {
                        it.card.suit == first.card.suit && it.best_five.category == Category::Flush
                    }
                    false => {
                        it.card.rank == first.card.rank
                            && it.best_five.name() == first.best_five.name()
                    }
                };
                it.improves && it.everyone_can_use == first.everyone_can_use && as_much
            };
            let alike: Vec<&After> = self.next.iter().filter(alike).collect();
            if alike[0].card != first.card {
                continue;
            }
            let cards = alike.iter().map(|it| it.card).collect();
            let next = self.named(cards, first.best_five.category, &[]);
            let weakest = alike.iter().min_by_key(|it| it.best_five.strength());
            let least = weakest.expect("the first is one").best_five.name();
            let helps = NextCardHelps {
                makes: match next.name {
                    Unseen::Suit(_) => HandName {
                        category: least.category,
                        ranks: Vec::new(),
                    },
                    _ => least.clone(),
                },
                everyone_can_use: first.everyone_can_use,
                but: None,
                next,
            };
            found.push((choice(&helps.next, first.card, least), helps));
        }
        let first = found
            .into_iter()
            .min_by_key(|(choice, helps)| (helps.everyone_can_use, choice.clone()));
        first.map(|(_, helps)| helps)
    }

    // ---- What hurts ----

    /// Every danger, the strongest first.
    fn dangers(&self) -> Vec<Found> {
        let mut found: Vec<Found> = Vec::new();
        for of_one_rank in self.next.chunk_by(|a, b| a.card.rank == b.card.rank) {
            let mut told: Vec<(Vec<Card>, Beaten)> = Vec::new();
            for after in of_one_rank {
                for beaten in self.beaten_after(after) {
                    let category = beaten.made.category;
                    if category == Category::Flush {
                        continue;
                    }
                    let does_it = of_one_rank.iter().filter(|it| {
                        it.card == after.card
                            || category != Category::StraightFlush && self.is_true(it, &beaten)
                    });
                    let cards: Vec<Card> = does_it.map(|it| it.card).collect();
                    let is_told = told.iter().any(|(already, that)| {
                        // Other names can stand for the same holdings.
                        let is_in = |pair: &[Card; 2]| that.all_holdings().any(|it| it.is_in(pair));
                        let mut holdings = beaten.all_holdings();
                        that.made == beaten.made
                            && cards.iter().all(|card| already.contains(card))
                            && holdings.all(|it| self.covered(it, after.card).iter().all(is_in))
                    });
                    if !is_told {
                        told.push((cards, beaten));
                    }
                }
            }
            let dangers = told.into_iter();
            found.extend(dangers.map(|(cards, beaten)| self.danger(cards, beaten, &[])));
        }
        for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
            found.extend(self.flush(suit));
        }
        found.sort_by(|one, other| one.choice.cmp(&other.choice));
        found
    }

    /// The danger of a flush of this suit, where the board has two cards of it or more. Every card of
    /// the suit that does it lets the same rivals win: whoever has enough of the suit, and one above the
    /// member's highest if the member would have a flush too.
    fn flush(&self, suit: Suit) -> Option<Found> {
        let any = Unseen::Suit(suit);
        let of_suit = || self.next.iter().filter(|it| it.card.suit == suit);
        // Without anyone who would win with a flush and nothing higher, it is another danger.
        if !of_suit().any(|after| self.new_flushes(after).next().is_some()) {
            return None;
        }
        let with_one = |one: Unseen| match self.on_the_board(suit) {
            2 => Holding::Two(one, any),
            _ => Holding::One(one),
        };
        let own = self.own.iter().filter(|it| it.suit == suit).max();
        let above = of_suit().map(|it| it.card).filter(|card| Some(card) > own);
        // The highest first, as everywhere in help.
        let mut above: Vec<Holding> = above.map(|it| with_one(Unseen::Card(it))).collect();
        above.reverse();
        let found = [vec![with_one(any)], above]
            .into_iter()
            .find_map(|holdings| {
                let beaten = Beaten {
                    made: Made {
                        category: Category::Flush,
                        ranks: [None; 2],
                        is_own: false,
                    },
                    holdings: vec![HoldingsThatBeat {
                        first_difference: None,
                        holdings,
                    }],
                };
                let does_it = |after: &&After| self.is_true(after, &beaten);
                let cards: Vec<Card> = of_suit().filter(does_it).map(|it| it.card).collect();
                // Every rival whom one of the cards would let win with a flush has to be named.
                let is_all = of_suit().all(|after| {
                    let mut new = self.new_flushes(after);
                    new.all(|holding| beaten.all_holdings().any(|by| by.is_in(&holding)))
                        && (cards.contains(&after.card) || self.new_flushes(after).next().is_none())
                });
                (is_all && !cards.is_empty()).then_some((cards, beaten))
            });
        let (cards, beaten) = found?;
        let held_by_the_rival = of_suit().map(|it| it.card).filter(|card| {
            let mut holdings = beaten.all_holdings();
            holdings.all(|it| self.covered(it, *card).is_empty())
        });
        let held_by_the_rival: Vec<Card> = held_by_the_rival.collect();
        Some(self.danger(cards, beaten, &held_by_the_rival))
    }

    fn on_the_board(&self, suit: Suit) -> usize {
        self.board.iter().filter(|card| card.suit == suit).count()
    }

    /// Every two cards that beat the member with a flush after this card and do not now.
    fn new_flushes<'b>(&'b self, after: &'b After) -> impl Iterator<Item = [Card; 2]> + 'b {
        let any = Holding::One(Unseen::Suit(after.card.suit));
        let holdings = self.covered(&any, after.card).into_iter();
        holdings.filter(|holding| {
            let theirs = after.rivals.best_five(*holding);
            theirs.category == Category::Flush
                && theirs.strength() > after.best_five.strength()
                && !self.is_beaten_now(*holding)
        })
    }

    fn danger(&self, cards: Vec<Card>, beaten: Beaten, held_by_the_rival: &[Card]) -> Found {
        let after = || self.next.iter().filter(|it| cards.contains(&it.card));
        let covered = |after: &After| -> Vec<[Card; 2]> {
            let by = beaten.all_holdings();
            by.flat_map(|by| self.covered(by, after.card)).collect()
        };
        let is_new = |after: &&After| covered(after).iter().any(|it| !self.is_beaten_now(*it));
        let new: Vec<Card> = after().filter(is_new).map(|it| it.card).collect();
        let weakest = after().min_by_key(|it| it.best_five.strength());
        let weakest = weakest.expect("a danger has a card").best_five;
        let theirs = || {
            after().flat_map(|after| {
                let holdings = covered(after).into_iter();
                holdings.map(|holding| (after.card, after.rivals.best_five(holding)))
            })
        };
        let of_new = theirs().filter(|(card, _)| new.contains(card));
        let least = of_new.map(|(_, five)| five).min_by_key(BestFive::strength);
        let least = least.expect("a danger lets someone win").name();
        let makes = beaten.made.name();
        let some_make_more = !theirs().all(|(_, it)| threats::is_it(&makes, &it.name()));
        let next = self.named(cards.clone(), makes.category, held_by_the_rival);
        // Cards of a flush are named one by one only where they have to be above the member's.
        let is_card = |by: &Holding| {
            matches!(
                by,
                Holding::One(Unseen::Card(_)) | Holding::Two(Unseen::Card(_), _)
            )
        };
        let one_by_one = makes.category == Category::Flush && beaten.all_holdings().all(is_card);
        let of_the_suit = self.own.iter().filter(|it| it.suit == cards[0].suit);
        let danger = Danger {
            above: one_by_one.then(|| of_the_suit.max().copied()).flatten(),
            threat: ThreatKind {
                makes,
                some_make_more,
                holdings: beaten.holdings,
            },
            own: weakest.category,
            next,
        };
        Found {
            choice: choice(&danger.next, new[0], least),
            danger,
            new,
        }
    }

    /// The made hands that would let a rival win after this card who does not beat the member now.
    fn beaten_after(&self, after: &After) -> Vec<Beaten> {
        let own = &after.best_five;
        let mut found: Vec<Beaten> = Vec::new();
        for (holding, makes) in after.rivals.that_beat(|theirs| does(theirs, own)) {
            let made = Made::of(does(&makes[0], own));
            let place = found.iter().position(|it| it.made == made);
            let place = place.unwrap_or_else(|| {
                let holdings = Vec::new();
                found.push(Beaten { made, holdings });
                found.len() - 1
            });
            let beats: Option<FirstDifference> = match made.is_own {
                true => Reason::of(&makes, own).first_difference,
                false => None,
            };
            threats::add(&mut found[place].holdings, holding, beats);
        }
        found.retain_mut(|beaten| {
            threats::in_order(&mut beaten.holdings);
            let mut covered = beaten
                .all_holdings()
                .flat_map(|by| self.covered(by, after.card));
            covered.any(|holding| {
                let theirs = after.rivals.best_five(holding);
                Made::of(does(&theirs, own)) == beaten.made && !self.is_beaten_now(holding)
            })
        });
        found
    }

    /// Whether the same holdings would beat the member with at least the same after this card.
    fn is_true(&self, after: &After, beaten: &Beaten) -> bool {
        let own = &after.best_five;
        let mut can_be_held = false;
        for group in &beaten.holdings {
            let beats = group.first_difference.as_ref().map(|it| it.own);
            let Made {
                category, ranks, ..
            } = beaten.made;
            for holding in group
                .holdings
                .iter()
                .flat_map(|by| self.covered(by, after.card))
            {
                let theirs = after.rivals.best_five(holding);
                let as_much = does(&theirs, own) >= (category, ranks, beats);
                if !as_much || theirs.strength() <= own.strength() {
                    return false;
                }
                can_be_held = true;
            }
        }
        can_be_held
    }

    fn is_beaten_now(&self, holding: [Card; 2]) -> bool {
        self.now.best_five(holding).strength() > self.best_five.strength()
    }

    /// Every two cards that the holding stands for while this card lies on the board.
    fn covered(&self, by: &Holding, dealt: Card) -> Vec<[Card; 2]> {
        let unseen = || self.next.iter().map(|it| it.card).filter(|it| *it != dealt);
        let (one, other) = match by {
            Holding::One(one) => (one, None),
            Holding::Two(one, other) => (one, Some(other)),
        };
        let mut covered = Vec::new();
        for first in unseen().filter(|card| one.stands_for(card)) {
            let others = unseen().filter(|card| other.is_none_or(|other| other.stands_for(card)));
            for second in others.filter(|card| *card != first) {
                // Where each could stand for the other, the pair comes once.
                let turned =
                    one.stands_for(&second) && other.is_none_or(|other| other.stands_for(&first));
                if !turned || first < second {
                    covered.push([first, second]);
                }
            }
        }
        covered
    }

    // ---- The name of the cards ----

    /// The name for the cards that lead to a hand of this category, and what it leaves out.
    fn named(&self, cards: Vec<Card>, leads_to: Category, held: &[Card]) -> NextCard {
        let first = cards[0];
        let name = match (leads_to, &cards[..]) {
            (Category::StraightFlush, _) => Unseen::Card(first),
            (Category::Flush, [_]) => Unseen::Card(first),
            (Category::Flush, _) => Unseen::Suit(first.suit),
            _ => Unseen::Rank(first.rank),
        };
        let unseen = self.next.iter().map(|it| it.card);
        let left_out = unseen
            .filter(|card| name.stands_for(card) && !cards.contains(card) && !held.contains(card));
        let left_out: Vec<Card> = left_out.collect();
        match cards[..] {
            [only] if !left_out.is_empty() => NextCard {
                name: Unseen::Card(only),
                cards,
                left_out: Vec::new(),
            },
            _ => NextCard {
                name,
                cards,
                left_out,
            },
        }
    }
}

fn with(board: &[Card], card: Card) -> Vec<Card> {
    [board, &[card]].concat()
}
