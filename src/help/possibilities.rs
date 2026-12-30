//! What cards that nobody has shown could still do. Nothing here is known, so nothing here is
//! counted or weighed: a possibility is named, together with the made hand it leads to.

use std::collections::BTreeMap;

use crate::best_five::{BestFive, Category, Difference, HandName};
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

/// Why holdings beat the member's best five: what they make beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason {
    /// The least that each of the holdings makes.
    pub makes: HandName,
    /// Some of them make another, stronger made hand than that, or beat an earlier card of the
    /// member's than `first_difference` has.
    pub some_make_more: bool,
    /// The card that decides, where `makes` is the member's own made hand and the holdings beat
    /// it all the same.
    pub first_difference: Option<FirstDifference>,
}

/// The first card that differs between the member's best five and a rival's, where both have the
/// same made hand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstDifference {
    /// The member's card.
    pub own: Rank,
    /// The higher cards that a rival could have in its place, the highest first.
    pub theirs: Vec<Rank>,
}

impl FirstDifference {
    fn new(own: Rank, mut theirs: Vec<Rank>) -> FirstDifference {
        theirs.sort_unstable_by(|one, other| other.cmp(one));
        theirs.dedup();
        FirstDifference { own, theirs }
    }

    /// Takes in the higher cards of another that is of the same card of the member's.
    pub(super) fn join(&mut self, other: &FirstDifference) {
        *self = FirstDifference::new(self.own, [&self.theirs[..], &other.theirs].concat());
    }
}

/// A made hand a rival could have on this board that beats the member's best five.
///
/// Any two cards the member cannot see are a possible holding. It beats the best five when the
/// strongest five it makes with the board as it lies is stronger in the order of hands. A
/// holding that only ties is left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RivalHand {
    /// What the holdings win with. A holding that can also make a stronger category is named
    /// again there, and one that beats another card of the member's own made hand is in a group
    /// of its own.
    pub reason: Reason,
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

impl Reason {
    /// `theirs` holds the best five of every holding meant, and none of them loses to `own`.
    pub(super) fn of(theirs: &[BestFive], own: &BestFive) -> Reason {
        let made_hand = own.name();
        // The place of the card that decides, the member's card and the rival's.
        let decides = |five: &BestFive| match five.first_difference(own)? {
            Difference::Rank {
                position,
                stronger,
                weaker,
            } if five.name() == made_hand => Some((position, weaker, stronger)),
            _ => None,
        };
        let weakest = theirs.iter().min_by_key(|five| five.strength());
        let weakest = weakest.expect("some holding is meant");
        let makes = weakest.name();
        let place = |five: &BestFive| decides(five).map(|(place, ..)| place);
        let weakest_place = place(weakest);
        let as_little = |five: &&BestFive| five.name() == makes && place(five) == weakest_place;
        let first_difference = decides(weakest).map(|(_, own, _)| {
            let there = theirs.iter().filter(as_little).filter_map(decides);
            let theirs = there.map(|(_, _, rank)| rank).collect();
            FirstDifference::new(own, theirs)
        });
        Reason {
            some_make_more: !theirs.iter().all(|five| as_little(&five)),
            makes,
            first_difference,
        }
    }

    /// Takes in the reason of other holdings that is like this one.
    pub(super) fn join(&mut self, other: &Reason) {
        self.some_make_more |= other.some_make_more;
        if let (Some(all), Some(more)) = (&mut self.first_difference, &other.first_difference) {
            all.join(more);
        }
    }
}

/// What every two cards that a rival could hold make beside the board, and the names for them.
pub(super) struct Rivals {
    outcomes: Vec<Outcome<[Card; 2]>>,
    names: Vec<Holding>,
    flush_suit: Option<Suit>,
    /// What two cards make, by the kinds of both.
    makes: Vec<Option<BestFive>>,
}

impl Rivals {
    pub(super) fn of(best_five: &BestFive, own: [Card; 2], board: &[Card]) -> Rivals {
        // A rival adds two cards to the board.
        let flush_suit = flush_suit(board, 3);
        let unseen = UnseenCards::beside(own, board, flush_suit);
        let outcome = |cards| Outcome::of(cards, BestFive::of(cards, board), best_five);
        let mut rivals = Rivals {
            outcomes: unseen.pairs().into_iter().map(outcome).collect(),
            names: unseen.holdings(),
            flush_suit,
            makes: vec![None; KINDS * KINDS],
        };
        for outcome in &rivals.outcomes {
            let [one, other] = outcome.cards.map(|card| kind_of(card, flush_suit));
            rivals.makes[one * KINDS + other] = Some(outcome.best_five);
            rivals.makes[other * KINDS + one] = Some(outcome.best_five);
        }
        rivals
    }

    /// The best five of a rival with these two unseen cards.
    pub(super) fn best_five(&self, holding: [Card; 2]) -> BestFive {
        let [one, other] = holding.map(|card| kind_of(card, self.flush_suit));
        self.makes[one * KINDS + other].expect("two unseen cards")
    }

    /// Whether some two cards that make this category beat the member with it. None where no two make it.
    pub(super) fn could_win_with(&self, category: Category) -> Option<bool> {
        let such = self.outcomes.iter();
        let such = such.filter(|it| it.best_five.category == category);
        such.map(|it| it.stronger).max()
    }

    /// Every pair, and whether each two cards of its rank beat the member.
    pub(super) fn pairs(&self) -> BTreeMap<Rank, bool> {
        let mut pairs = BTreeMap::new();
        for Outcome {
            cards, stronger, ..
        } in &self.outcomes
        {
            if let [one, other] = cards.map(|card| card.rank)
                && one == other
            {
                *pairs.entry(one).or_insert(true) &= *stronger;
            }
        }
        pairs
    }

    /// Every holding that beats the member, each with what the cards that it stands for make, the
    /// weakest first. One is named again where it does what `does` ranks higher than what was said
    /// of it.
    pub(super) fn that_beat<D: Copy + Ord>(
        &self,
        does: impl Fn(&BestFive) -> D,
    ) -> Vec<(Holding, Vec<BestFive>)> {
        let named = name_outcomes(&self.outcomes, &self.names, Holding::is_in, does).into_iter();
        let makes = |meant: Vec<Outcome<_>>| meant.iter().map(|it| it.best_five).collect();
        named
            .map(|(holding, meant)| (holding, makes(meant)))
            .collect()
    }
}

/// Every holding that would beat `best_five`, as [`RivalHand`] defines it, grouped by the made
/// hand it leads to and the member's card it beats, from the strongest to the weakest.
pub(super) fn beaten_by(best_five: &BestFive, rivals: &Rivals) -> Vec<RivalHand> {
    let own_card = |reason: &Reason| reason.first_difference.as_ref().map(|it| it.own);
    let mut hands: Vec<RivalHand> = Vec::new();
    for (holding, theirs) in rivals.that_beat(|five| five.category) {
        let reason = Reason::of(&theirs, best_five);
        let group = |it: &Reason| (it.makes.clone(), own_card(it));
        let wanted = group(&reason);
        match hands.iter_mut().find(|it| group(&it.reason) == wanted) {
            Some(hand) => {
                hand.reason.join(&reason);
                hand.holdings.push(holding);
            }
            None => hands.push(RivalHand {
                reason,
                holdings: vec![holding],
            }),
        }
    }
    hands.sort_by(|one, other| {
        // Of the cards that decide between two hands of one name, the earlier compared is the
        // higher.
        let (one, other) = (&one.reason, &other.reason);
        strongest_first(&one.makes, &other.makes).then(own_card(other).cmp(&own_card(one)))
    });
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
    let outcomes: Vec<Outcome<Card>> = unseen
        .each()
        .into_iter()
        .map(|card| Outcome::of(card, BestFive::of(own, &with(&card)), best_five))
        .collect();
    let mut improvements: Vec<Improvement> = Vec::new();
    let category = |five: &BestFive| five.category;
    for (name, meant) in name_outcomes(&outcomes, &unseen.names(), Unseen::stands_for, category) {
        let weakest = &meant[0];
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
fn kinds<Kind: PartialEq>(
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

/// How many kinds of card there are: of each rank those of the flush suit, and the others.
const KINDS: usize = 2 * 13;

/// The place of a card's kind among all of them.
fn kind_of(card: Card, flush_suit: Option<Suit>) -> usize {
    2 * card.rank as usize + usize::from(Some(card.suit) == flush_suit)
}

/// The cards a member cannot see: all but their own and the board.
///
/// Cards revealed at a showdown need no place here. The showdown reveals every rival still in
/// the hand, on a complete board, so afterwards there is no possibility left to name.
struct UnseenCards {
    /// The cards in kinds, from the highest rank down. All cards of one kind make the same
    /// hands: they have one rank, and all of them or none of them are of the flush suit.
    kinds: Vec<Vec<Card>>,
    flush_suit: Option<Suit>,
}

impl UnseenCards {
    fn beside(own: [Card; 2], board: &[Card], flush_suit: Option<Suit>) -> UnseenCards {
        let unseen = deck().filter(|card| !own.contains(card) && !board.contains(card));
        let kinds = kinds(unseen, |card| (card.rank, Some(card.suit) == flush_suit));
        UnseenCards { kinds, flush_suit }
    }

    /// One card of each kind.
    fn each(&self) -> Vec<Card> {
        self.kinds.iter().map(|like| like[0]).collect()
    }

    /// One pair of cards for each two kinds.
    fn pairs(&self) -> Vec<[Card; 2]> {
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
    fn holdings(&self) -> Vec<Holding> {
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
    pub(super) fn stands_for(&self, card: &Card) -> bool {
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
}

impl<T> Outcome<T> {
    fn of(cards: T, makes: Option<BestFive>, than: &BestFive) -> Outcome<T> {
        let best_five = makes.expect("help speaks of possibilities from the flop on");
        Outcome {
            cards,
            stronger: best_five.strength() > than.strength(),
            best_five,
        }
    }
}

/// Picks from `names`, which go from wide to narrow, those that say which outcomes are stronger
/// and what each of them does, such as the category it makes. Each comes with the outcomes it stands
/// for, the weakest first. A stronger best five never does less by `does` than a weaker one.
///
/// A name will do only when everything it stands for is stronger. It is picked when it says
/// something new: that some cards do more than every earlier name has promised of them.
fn name_outcomes<T: Copy, N: Copy, D: Copy + Ord>(
    outcomes: &[Outcome<T>],
    names: &[N],
    stands_for: impl Fn(&N, &T) -> bool,
    does: impl Fn(&BestFive) -> D,
) -> Vec<(N, Vec<Outcome<T>>)> {
    let does: Vec<D> = outcomes.iter().map(|it| does(&it.best_five)).collect();
    // What the names chosen so far say that each outcome does at least.
    let mut told: Vec<Option<D>> = vec![None; outcomes.len()];
    let mut picked = Vec::new();
    for name in names {
        // Most names stand for something that is not stronger, and that shows at once.
        let mut others = outcomes.iter().filter(|it| !it.stronger);
        if others.any(|it| stands_for(name, &it.cards)) {
            continue;
        }
        let places = (0..outcomes.len()).filter(|place| stands_for(name, &outcomes[*place].cards));
        let mut places: Vec<usize> = places.collect();
        places.sort_by_key(|place| outcomes[*place].best_five.strength());
        let Some(weakest) = places.first() else {
            continue;
        };
        let promised = does[*weakest];
        let is_new = |place: &usize| does[*place] == promised && told[*place] < Some(promised);
        if !places.iter().any(is_new) {
            continue;
        }
        for place in &places {
            told[*place] = told[*place].max(Some(promised));
        }
        let meant = places.iter().map(|place| outcomes[*place]).collect();
        picked.push((*name, meant));
    }
    debug_assert!((0..outcomes.len()).all(|place| {
        let all = outcomes[place].stronger.then_some(does[place]);
        told[place] == all
    }));
    picked
}
