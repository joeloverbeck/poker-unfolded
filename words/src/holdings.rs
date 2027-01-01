//! How the holdings that give a rival one kind of hand stand on a plate of Help: which two cards belong
//! together, which stand beside one that they share, when pairs are summed up as one, and which kicker of the
//! owner's each row of them beats. The picture and the words come from the same `lines`, so another order there
//! changes both. The looks are those of `art/rounds/10-holdings`.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use poker_unfolded::{Category, FirstDifference, Holding, Rank, ThreatKind, Unseen};

use super::{a, all_of, any_of, plural, rank_mark, singular};

/// Holdings that are drawn in one way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    /// Any one of these, with "or" between them.
    Each(Vec<Holding>),
    /// The first card with any one of the others. They stand in lines, and those of one line beat the same
    /// card of the owner's.
    Beside(Unseen, Vec<Vec<Unseen>>),
    /// Ways to one hand that stand side by side, with "or" between them. One alone can need its words too.
    Ways(Vec<Way>),
}

/// One way to a hand, under words of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Way {
    /// "one of these", "a pair, 10s or higher".
    pub says: String,
    pub shows: WayShows,
}

/// The holdings of one way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WayShows {
    /// Any one of these.
    Each(Vec<Holding>),
    /// Any two of these cards.
    AnyTwo(Vec<Unseen>),
    /// Two alike as one picture: any two, or two of this card, which stand for the higher ones as well
    /// where the words above them say so.
    Alike(Option<Unseen>),
}

/// The most holdings that are drawn as cards. Of more than these, a card that all of them have is drawn once.
pub const FEW: usize = 6;
/// The fewest cards of which "any two" is said. Of fewer, every two are drawn.
const ANY_TWO_OF: usize = 5;
/// The most cards of a row that the words speak of. More of them would not fit on a plate, and take another row.
pub const IN_A_ROW: usize = 6;

/// The rank of every pair that a rival could hold, and whether it would beat the owner.
pub(super) type PairsOfARival = BTreeMap<Rank, bool>;

/// The holdings of one kind of hand, as a plate shows them.
pub(super) struct Shown {
    /// Every holding, with a card that stays the same in a long list drawn once.
    pub picture: Vec<Row>,
    /// Which of a rival's cards beats which of the owner's, in two short lines. Only where the rival
    /// would have the owner's own made hand, so that a kicker decides.
    pub said_of_kickers: Option<Vec<String>>,
}

/// `pairs` are those of now. A card to come gives a rival one made hand, and one pair at the most makes
/// that, so a plate about it has none to sum up.
pub(super) fn shown(threat: &ThreatKind, pairs: Option<&PairsOfARival>) -> Shown {
    let groups = threat.holdings.iter();
    let beaten = groups.filter_map(|it| it.first_difference.as_ref());
    let beaten: Vec<&FirstDifference> = beaten.collect();
    if speaks_of_rows(&beaten) {
        let lines = lines(threat);
        return Shown {
            said_of_kickers: Some(said_of_rows(&lines)),
            picture: picture(lines),
        };
    }
    let holdings = threat.holdings.iter().flat_map(|it| &it.holdings);
    let holdings: Vec<Holding> = holdings.copied().collect();
    let picture = rows(&holdings, |alike| as_one(threat, alike, pairs?));
    Shown {
        said_of_kickers: (!beaten.is_empty()).then(|| said_of_kickers(&beaten, &picture)),
        picture,
    }
}

/// Whether the rival would have the owner's own made hand, and a kicker decides.
pub(super) fn is_like_yours(threat: &ThreatKind) -> bool {
    let mut holdings = threat.holdings.iter();
    holdings.any(|it| it.first_difference.is_some())
}

// ---- Kickers ----

/// Whether the words say of each row which kicker it beats. They name up to two cards that do.
fn speaks_of_rows(beaten: &[&FirstDifference]) -> bool {
    match beaten {
        [] | [_] => false,
        [one, other] => one.theirs.len() > 2 || other.theirs.len() > 2,
        _ => true,
    }
}

/// Which of a rival's cards beats which kicker of the owner's, where the words speak of no rows.
fn said_of_kickers(beaten: &[&FirstDifference], picture: &[Row]) -> Vec<String> {
    let yours = |it: &FirstDifference| singular(it.own);
    let named = |it: &FirstDifference| {
        let ranks = it.theirs.iter().map(|it| singular(*it).to_owned());
        a(&any_of(&ranks.collect::<Vec<_>>()))
    };
    if let [one, other] = beaten {
        return vec![
            format!("{} would beat your {},", named(one), yours(one)),
            format!("{} would beat your {}", named(other), yours(other)),
        ];
    }
    let only = beaten[0];
    let is_one_card = |it: &Holding| matches!(it, Holding::One(_));
    let theirs = match picture {
        _ if only.theirs.len() <= 3 => named(only),
        [Row::Each(each)] if each.iter().all(is_one_card) => "any one of these".to_owned(),
        [Row::Beside(..)] => "any one beside it".to_owned(),
        _ => "any of these".to_owned(),
    };
    vec![
        format!("{theirs} would beat"),
        format!("your {}", yours(only)),
    ]
}

/// One row that the words speak of, and what its holdings beat.
struct Line<'a> {
    /// Beside a card that stays the same it has this one line of cards.
    row: Row,
    beats: Option<&'a FirstDifference>,
}

/// The holdings from the top of the picture, with those that beat one kicker apart from the others.
/// They take one line for each kicker, unless some of them need no second card and others do, or one line has
/// no room for them.
fn lines(threat: &ThreatKind) -> Vec<Line<'_>> {
    let all = threat.holdings.iter().flat_map(|it| &it.holdings);
    let two: Vec<[Unseen; 2]> = all.filter_map(of_two).collect();
    let shared = (two.len() > 1).then(|| most_shared(&two).0);
    let mut lines = Vec::new();
    for group in &threat.holdings {
        let beats = group.first_difference.as_ref();
        let (alone, mut two): (Vec<Holding>, Vec<Holding>) = group
            .holdings
            .iter()
            .partition(|it| matches!(it, Holding::One(_)));
        let mut rows: Vec<Row> = in_rows(&alone).map(Row::Each).collect();
        // First the card that the other lines have as well, so that it is drawn once.
        let mut shared = shared;
        while let Some(card) = shared {
            let others: Vec<Unseen> = two.iter().filter_map(|it| beside(card, it)).collect();
            if others.len() > 1 || others.len() == two.len() && !others.is_empty() {
                two.retain(|it| beside(card, it).is_none());
                rows.extend(in_rows(&others).map(|line| Row::Beside(card, vec![line])));
            }
            let left: Vec<[Unseen; 2]> = two.iter().filter_map(of_two).collect();
            let next = (!left.is_empty()).then(|| most_shared(&left));
            shared = next.filter(|(_, having)| *having > 1).map(|it| it.0);
        }
        if !two.is_empty() {
            rows.push(Row::Each(two));
        }
        lines.extend(rows.into_iter().map(|row| Line { row, beats }));
    }
    lines
}

/// These in rows of about one length that have room on a plate.
fn in_rows<T: Copy>(these: &[T]) -> impl Iterator<Item = Vec<T>> {
    let rows = these.len().div_ceil(IN_A_ROW).max(1);
    let each = these.len().div_ceil(rows).max(1);
    these.chunks(each).map(<[T]>::to_vec)
}

/// The lines as rows. Neighbours beside the same card share a row, so that the card is drawn once.
fn picture(lines: Vec<Line>) -> Vec<Row> {
    let mut picture: Vec<Row> = Vec::new();
    for line in lines {
        match (line.row, picture.last_mut()) {
            (Row::Beside(card, more), Some(Row::Beside(above, beside))) if *above == card => {
                beside.extend(more);
            }
            (row, _) => picture.push(row),
        }
    }
    picture
}

/// Which kicker of the owner's each line beats, from the top.
fn said_of_rows(lines: &[Line]) -> Vec<String> {
    let of_each_line = lines.iter().filter_map(|it| it.beats);
    let yours: Vec<String> = of_each_line.map(|it| singular(it.own).to_owned()).collect();
    match &yours[..] {
        [one, other] if lines.len() == 2 && one != other => vec![
            format!("the top row would beat your {one},"),
            format!("the bottom row your {other}"),
        ],
        // A kicker that two lines beat is named for each.
        _ => vec![
            "from the top, the rows would beat".to_owned(),
            format!("your {}", all_of(&yours)),
        ],
    }
}

/// The card that stands beside this one in a holding that has it.
fn beside(card: Unseen, holding: &Holding) -> Option<Unseen> {
    match of_two(holding)? {
        [one, other] if one == card => Some(other),
        [one, other] if other == card => Some(one),
        _ => None,
    }
}

/// The cards of a holding of two that differ.
fn of_two(holding: &Holding) -> Option<[Unseen; 2]> {
    match *holding {
        Holding::Two(one, other) if one != other => Some([one, other]),
        _ => None,
    }
}

// ---- All others ----

/// The holdings in one row with "or" between them, and what would be long in that apart from it: any two of
/// several cards, and a card with any one of many. Where one card is enough and two alike are too, those stand
/// side by side, each under its words. `as_one` sums up pairs of cards alike, where it can. Such a sum can also
/// stand for pairs that make a stronger kind, and nothing else here shows more than the holdings.
fn rows(holdings: &[Holding], as_one: impl Fn(&[Unseen]) -> Option<Way>) -> Vec<Row> {
    let (mut alone, mut alike, mut mixed) = (Vec::new(), Vec::new(), Vec::new());
    for holding in holdings {
        match *holding {
            Holding::One(_) => alone.push(*holding),
            Holding::Two(one, other) if one == other => alike.push(one),
            Holding::Two(one, other) => mixed.push([one, other]),
        }
    }
    let mut long = Vec::new();
    let two = any_two(&mixed);
    if two.len() >= ANY_TWO_OF {
        mixed.retain(|[one, other]| !(two.contains(one) && two.contains(other)));
        long.push(Row::Ways(vec![way(
            "any two of these",
            WayShows::AnyTwo(two),
        )]));
    }
    while !mixed.is_empty() {
        let (shared, having) = most_shared(&mixed);
        if having <= FEW {
            break;
        }
        let with = mixed.extract_if(.., |pair| pair.contains(&shared));
        let others = with.map(|[one, other]| if one == shared { other } else { one });
        long.push(Row::Beside(shared, vec![others.collect()]));
    }

    let summed_up = as_one(&alike);
    let pairs: Vec<Holding> = alike.iter().map(|it| Holding::Two(*it, *it)).collect();
    let mixed = mixed.into_iter();
    let mut mixed: Vec<Holding> = mixed.map(|[one, other]| Holding::Two(one, other)).collect();
    let mut picture = if summed_up.is_some() || !alone.is_empty() && !pairs.is_empty() {
        let mut ways = ways(alone, pairs, summed_up);
        if mixed.len() == 1 {
            ways.push(way("these two", WayShows::Each(std::mem::take(&mut mixed))));
        }
        vec![Row::Ways(ways), Row::Each(in_order(mixed))]
    } else {
        let two = in_order([pairs, mixed].concat());
        // So many single cards are tiles, and two that belong together are not.
        match alone.len() > ONE_BY_ONE {
            true => vec![Row::Each(alone), Row::Each(two)],
            false => vec![Row::Each([alone, two].concat())],
        }
    };
    picture.retain(|row| !matches!(row, Row::Each(none) if none.is_empty()));
    picture.extend(long);
    picture
}

/// The most single cards that stand as whole cards, alone or beside holdings of two. More are tiles.
pub const ONE_BY_ONE: usize = 2;

/// Holdings of two ranks from the highest down. A pair comes before the holdings of its rank with another card.
/// Those that are about suits stay as they are.
fn in_order(mut two: Vec<Holding>) -> Vec<Holding> {
    let ranks = |it: &Holding| match *it {
        Holding::Two(Unseen::Rank(one), Unseen::Rank(other)) => Some([one, other]),
        _ => None,
    };
    if two.iter().all(|it| ranks(it).is_some()) {
        two.sort_by_key(|it| {
            let [one, other] = ranks(it).expect("two ranks");
            (Reverse(one), one != other, Reverse(other))
        });
    }
    two
}

fn way(says: &str, shows: WayShows) -> Way {
    Way {
        says: says.to_owned(),
        shows,
    }
}

/// One card that is enough, and two alike, each under its words.
fn ways(alone: Vec<Holding>, pairs: Vec<Holding>, summed_up: Option<Way>) -> Vec<Way> {
    let one = match alone[..] {
        [] => None,
        [_] => Some(way("this card", WayShows::Each(alone))),
        _ => Some(way("one of these", WayShows::Each(alone))),
    };
    let two = summed_up.unwrap_or_else(|| {
        let says = match pairs[..] {
            [_] => "this pair",
            _ => "one of these pairs",
        };
        way(says, WayShows::Each(pairs))
    });
    one.into_iter().chain([two]).collect()
}

/// These pairs as one way, for a kind that is no more than a pair or two pair and has better ones: every
/// pair, or the lowest and all above it. It is said only where it is true of each pair that a rival could
/// hold, also of one that makes more than the kind's name.
fn as_one(threat: &ThreatKind, alike: &[Unseen], pairs: &PairsOfARival) -> Option<Way> {
    let can_be_summed_up = match threat.makes.category {
        Category::OnePair => threat.makes.ranks.is_empty(),
        Category::TwoPair => true,
        _ => false,
    };
    if !can_be_summed_up || !threat.some_make_more {
        return None;
    }
    let ranks = alike.iter().filter_map(|card| match card {
        Unseen::Rank(rank) => Some(*rank),
        Unseen::Suit(_) | Unseen::Card(_) => None,
    });
    let lowest = ranks.min()?;
    if pairs.values().all(|beats| *beats) {
        return Some(way("any pair", WayShows::Alike(None)));
    }
    let and_above: Vec<bool> = pairs.range(lowest..).map(|(_, beats)| *beats).collect();
    let says = match and_above[..] {
        [true] => "this pair".to_owned(),
        _ if and_above.iter().all(|beats| *beats) => {
            format!("a pair, {} or higher", several_of(lowest))
        }
        _ => return None,
    };
    Some(Way {
        says,
        shows: WayShows::Alike(Some(Unseen::Rank(lowest))),
    })
}

/// "10s", "queens": a rank as short as its cards allow.
fn several_of(rank: Rank) -> String {
    match rank {
        Rank::Jack | Rank::Queen | Rank::King | Rank::Ace => plural(rank),
        _ => format!("{}s", rank_mark(rank)),
    }
}

/// The card that most of these pairs have, and how many do.
fn most_shared(pairs: &[[Unseen; 2]]) -> (Unseen, usize) {
    let having = |card: &Unseen| pairs.iter().filter(|pair| pair.contains(card)).count();
    // The first of several.
    let cards = pairs.iter().flatten().rev();
    let most = cards.max_by_key(|card| having(card));
    let card = *most.expect("there is a pair");
    (card, having(&card))
}

/// The most cards of which any two are one of these pairs.
fn any_two(pairs: &[[Unseen; 2]]) -> Vec<Unseen> {
    let are_one = |one, other| pairs.contains(&[one, other]) || pairs.contains(&[other, one]);
    let mut most: Vec<Unseen> = Vec::new();
    for [one, other] in pairs {
        let mut cards = vec![*one, *other];
        for card in pairs.iter().flatten() {
            if cards.iter().all(|it| are_one(*it, *card)) {
                cards.push(*card);
            }
        }
        if cards.len() > most.len() {
            most = cards;
        }
    }
    most
}
