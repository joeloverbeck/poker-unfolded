//! The kinds of hand that help shows as beating the member's best five now.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use crate::best_five::{BestFive, Category, HandName};

use super::possibilities::{FirstDifference, Holding, Reason, Rivals};

/// The most kinds that help shows while a next card can still change something for the member, and once
/// none can.
const MOST: [usize; 2] = [2, 4];

/// One kind of hand that beats the member's best five, with every holding that gives a rival one.
///
/// Now, a kind is one category of the order of hands, and the member's own made hand with a better side
/// card is a kind apart from any other in its category. In a [`super::Danger`] it is one made hand on the
/// board after the next card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreatKind {
    /// What the holdings make. It has no ranks where they make several made hands of the category.
    pub makes: HandName,
    /// Some of the holdings make another, stronger made hand than that.
    pub some_make_more: bool,
    /// The holdings. Those of the member's own made hand are apart by which card of the member's
    /// they beat, the card that is compared first coming first. All others are together.
    pub holdings: Vec<HoldingsThatBeat>,
}

/// Holdings of one kind that beat the member in one way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoldingsThatBeat {
    /// The card that decides, where the holdings make the member's own made hand.
    pub first_difference: Option<FirstDifference>,
    pub holdings: Vec<Holding>,
}

/// What a category of the order of hands would be in a rival's hand now, by every two cards that a rival
/// could hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InARivalsHand {
    /// Some holding gives a rival a made hand of it that beats the member's best five.
    Threat,
    /// Some holding gives a rival one, and none of those beats the member.
    NoThreat,
    /// No holding gives a rival one.
    Impossible,
}

/// Every category with what it would be in a rival's hand.
pub(super) fn categories(rivals: &Rivals) -> BTreeMap<Category, InARivalsHand> {
    // Whether they beat the member, for all that make it: true is the most that can be said.
    let of = |category| match rivals.with(category).max() {
        Some(true) => InARivalsHand::Threat,
        Some(false) => InARivalsHand::NoThreat,
        None => InARivalsHand::Impossible,
    };
    let every = Category::STRONGEST_FIRST.into_iter();
    every.map(|category| (category, of(category))).collect()
}

/// A kind on its way: the holdings, and what each two cards that they stand for make.
struct Kind {
    category: Category,
    /// The member's own made hand.
    own: bool,
    makes: Vec<BestFive>,
    holdings: Vec<HoldingsThatBeat>,
}

/// The kinds that help shows, the strongest first: the strongest, and beside it those just above the
/// member's hand. That is one while a next card can still change something for them, and otherwise three.
pub(super) fn shown(best_five: &BestFive, rivals: &Rivals, next_card: bool) -> Vec<ThreatKind> {
    let mut kinds = kinds(best_five, rivals);
    let [before, after] = MOST;
    let most = if next_card { before } else { after };
    if kinds.len() > most {
        kinds.drain(1..=kinds.len() - most);
    }
    let own_name = best_five.name();
    kinds.into_iter().map(|it| it.told(&own_name)).collect()
}

/// Every kind that beats `best_five`, the strongest first.
fn kinds(best_five: &BestFive, rivals: &Rivals) -> Vec<Kind> {
    // Holdings of one category that make another made hand than the member's, or beat a higher card
    // of theirs, do more than the others, so they are named by themselves.
    let does = |theirs: &BestFive| {
        let first_difference = Reason::of(&[*theirs], best_five).first_difference;
        let beaten = first_difference.map(|it| it.own);
        (theirs.category, beaten.is_none(), beaten)
    };
    let mut kinds: Vec<Kind> = Vec::new();
    for (holding, makes) in rivals.that_beat(does) {
        let least = Reason::of(&makes, best_five);
        let (category, own) = (least.makes.category, least.first_difference.is_some());
        let is_it = |it: &Kind| (it.category, it.own) == (category, own);
        let place = kinds.iter().position(is_it).unwrap_or_else(|| {
            kinds.push(Kind {
                category,
                own,
                makes: Vec::new(),
                holdings: Vec::new(),
            });
            kinds.len() - 1
        });
        kinds[place].makes.extend(makes);
        add(&mut kinds[place].holdings, holding, least.first_difference);
    }
    kinds.sort_by_key(|it| Reverse((it.category, !it.own)));
    kinds
}

/// Adds a holding to those that beat the same card of the member's.
pub(super) fn add(
    groups: &mut Vec<HoldingsThatBeat>,
    holding: Holding,
    first_difference: Option<FirstDifference>,
) {
    let own_card = |it: &Option<FirstDifference>| it.as_ref().map(|it| it.own);
    let mut there = groups.iter_mut();
    match there.find(|it| own_card(&it.first_difference) == own_card(&first_difference)) {
        Some(group) => {
            group.holdings.push(holding);
            if let (Some(all), Some(more)) = (&mut group.first_difference, first_difference) {
                all.join(&more);
            }
        }
        None => groups.push(HoldingsThatBeat {
            first_difference,
            holdings: vec![holding],
        }),
    }
}

/// Whether a made hand is no more than this one, which has no ranks where it means a whole category.
pub(super) fn is_it(makes: &HandName, theirs: &HandName) -> bool {
    match makes.ranks[..] {
        [] => theirs.category == makes.category,
        _ => theirs == makes,
    }
}

/// The member's card that is compared first comes first.
pub(super) fn in_order(groups: &mut [HoldingsThatBeat]) {
    groups.sort_by_key(|it| Reverse(it.first_difference.as_ref().map(|it| it.own)));
}

impl Kind {
    fn told(mut self, own_name: &HandName) -> ThreatKind {
        let names: Vec<HandName> = self.makes.iter().map(BestFive::name).collect();
        let mut of_the_category = names.iter().filter(|it| it.category == self.category);
        let makes = match of_the_category.next() {
            _ if self.own => own_name.clone(),
            Some(name) if of_the_category.all(|it| it == name) => name.clone(),
            _ => HandName {
                category: self.category,
                ranks: Vec::new(),
            },
        };
        let some_make_more = !names.iter().all(|it| is_it(&makes, it));
        in_order(&mut self.holdings);
        ThreatKind {
            makes,
            some_make_more,
            holdings: self.holdings,
        }
    }
}
