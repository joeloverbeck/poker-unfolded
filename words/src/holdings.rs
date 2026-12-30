//! How the holdings that give a rival one kind of hand stand on a plate of Help, in rows or as ways side
//! by side with words over each, when pairs are summed up as one, and which kicker of the owner's each line
//! of them beats. The picture and the words come from the same `lines`, so another order there changes both.

use std::collections::BTreeMap;

use poker_unfolded::{Category, FirstDifference, Holding, Rank, ThreatKind, Unseen};

use super::{a, all_of, any_of, plural, rank_mark, singular};

/// Holdings that are drawn in one way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    /// Cards that each do it alone, whatever the other one is.
    Ones(Vec<Unseen>),
    /// Pairs of cards, one beside another.
    Pairs(Vec<[Unseen; 2]>),
    /// Any two of these cards.
    AnyTwo(Vec<Unseen>),
    /// The first card with any one of the others. They stand in lines, one for each card of the
    /// owner's that those beat.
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
    /// Cards that each do it alone, whatever the other one is.
    Ones(Vec<Unseen>),
    /// Pairs of cards, one beside another.
    Pairs(Vec<[Unseen; 2]>),
    /// Two alike of any one of these. They are too many to be drawn as pairs.
    TwoOf(Vec<Unseen>),
    /// Two alike as one picture: any two, or two of this card, which stand for the higher ones as well
    /// where the words above them say so.
    Alike(Option<Unseen>),
}

/// The rank of every pair that a rival could hold, and whether it would beat the owner.
pub(super) type PairsOfARival = BTreeMap<Rank, bool>;

/// The holdings of one kind of hand, as a plate shows them.
pub(super) struct Shown {
    /// Every holding, with a card that stays the same from line to line drawn once.
    pub picture: Vec<Row>,
    /// Which of a rival's cards beats which of the owner's, in two short lines. Only where the rival
    /// would have the owner's own made hand, so that a kicker decides.
    pub said_of_kickers: Option<Vec<String>>,
}

/// One line of the picture, and what its holdings beat where a kicker decides.
struct Line<'a> {
    /// Beside a card that stays the same it has this one line of cards.
    row: Row,
    beats: Option<&'a FirstDifference>,
}

/// `pairs` are those of now. A card to come gives a rival one made hand, and one pair at the most makes
/// that, so a plate about it has none to sum up.
pub(super) fn shown(threat: &ThreatKind, pairs: Option<&PairsOfARival>) -> Shown {
    let lines = lines(threat, pairs);
    Shown {
        said_of_kickers: is_like_yours(threat).then(|| said_of_kickers(&lines)),
        picture: picture(lines),
    }
}

/// Whether the rival would have the owner's own made hand, and a kicker decides.
pub(super) fn is_like_yours(threat: &ThreatKind) -> bool {
    let mut holdings = threat.holdings.iter();
    holdings.any(|it| it.first_difference.is_some())
}

/// The holdings from the top of the picture, with those that beat one kicker apart from the others.
/// They take one line for each kicker, unless some of them need no second card and others do.
fn lines<'a>(threat: &'a ThreatKind, pairs: Option<&PairsOfARival>) -> Vec<Line<'a>> {
    let as_one = |alike: &[Unseen]| as_one(threat, alike, pairs?);
    let all = threat.holdings.iter().flat_map(|it| &it.holdings);
    let two: Vec<[Unseen; 2]> = all.filter_map(of_two).collect();
    let shared = (threat.holdings.len() > 1 && two.len() > 1).then(|| most_shared(&two).0);
    let mut lines = Vec::new();
    for group in &threat.holdings {
        let beside = shared.and_then(|card| {
            let others = all_beside(card, &group.holdings)?;
            Some(vec![Row::Beside(card, vec![others])])
        });
        let rows = beside.unwrap_or_else(|| rows(&group.holdings, as_one));
        let beats = group.first_difference.as_ref();
        lines.extend(rows.into_iter().map(|row| Line { row, beats }));
    }
    lines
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

/// Which of a rival's cards beats which kicker of the owner's, read off the lines from the top.
fn said_of_kickers(lines: &[Line]) -> Vec<String> {
    let yours = |it: &FirstDifference| singular(it.own).to_owned();
    let named = |it: &FirstDifference| {
        let ranks = it.theirs.iter().map(|it| singular(*it).to_owned());
        a(&any_of(&ranks.collect::<Vec<_>>()))
    };
    let of_each_line = lines.iter().filter_map(|it| it.beats);
    let mut beaten: Vec<&FirstDifference> = of_each_line.clone().collect();
    beaten.dedup();
    let one_line_each = lines.len() == beaten.len();
    match beaten[..] {
        [only] => {
            let theirs = match &lines[0].row {
                _ if only.theirs.len() <= 3 => named(only),
                Row::Ones(_) if one_line_each => "any one of these".to_owned(),
                Row::Beside(..) if one_line_each => "any one beside it".to_owned(),
                _ => "any of these".to_owned(),
            };
            vec![
                format!("{theirs} would beat"),
                format!("your {}", yours(only)),
            ]
        }
        [one, other] if one.theirs.len() <= 2 && other.theirs.len() <= 2 => vec![
            format!("{} would beat your {},", named(one), yours(one)),
            format!("{} would beat your {}", named(other), yours(other)),
        ],
        [one, other] if one_line_each => vec![
            format!("the top row would beat your {},", yours(one)),
            format!("the bottom row your {}", yours(other)),
        ],
        _ => {
            // A kicker that two lines beat is named for each.
            let each: Vec<String> = of_each_line.map(yours).collect();
            vec![
                "from the top, the rows would beat".to_owned(),
                format!("your {}", all_of(&each)),
            ]
        }
    }
}

/// The cards that stand beside this one, if it is in each of the holdings.
fn all_beside(card: Unseen, holdings: &[Holding]) -> Option<Vec<Unseen>> {
    let other = |holding| match of_two(holding)? {
        [one, other] if one == card => Some(other),
        [one, other] if other == card => Some(one),
        _ => None,
    };
    holdings.iter().map(other).collect()
}

/// The cards of a holding of two that differ.
fn of_two(holding: &Holding) -> Option<[Unseen; 2]> {
    match *holding {
        Holding::Two(one, other) if one != other => Some([one, other]),
        _ => None,
    }
}

/// The most pairs that are drawn as cards. More of them are tiles.
pub(super) const PAIRS_AS_CARDS: usize = 3;

/// The fewest rows that show each of the holdings: cards that do it alone, any two of several, a card with
/// any one of several, and then the pairs. Where two alike do it and there is another way as well, those
/// stand side by side. `as_one` sums up pairs of cards alike, where it can. Such a sum can also stand for
/// pairs that make a stronger kind, and nothing else here shows more than the holdings.
fn rows(holdings: &[Holding], as_one: impl Fn(&[Unseen]) -> Option<Way>) -> Vec<Row> {
    let (mut alone, mut alike, mut mixed) = (Vec::new(), Vec::new(), Vec::new());
    for holding in holdings {
        match *holding {
            Holding::One(one) => alone.push(one),
            Holding::Two(one, other) if one == other => alike.push(one),
            Holding::Two(one, other) => mixed.push([one, other]),
        }
    }
    let (mut any, mut apart) = (Vec::new(), Vec::new());
    while !mixed.is_empty() {
        let shared = most_shared(&mixed);
        let two = any_two(&mixed);
        let in_all = shared.1 == mixed.len();
        if shared.1 > 1 && (in_all || two.len() < 3 && !few(&mixed, &alike)) {
            let with = mixed.extract_if(.., |pair| pair.contains(&shared.0));
            let others = with.map(|[one, other]| if one == shared.0 { other } else { one });
            any.push(Row::Beside(shared.0, vec![others.collect()]));
        } else if two.len() >= 3 {
            mixed.retain(|[one, other]| !(two.contains(one) && two.contains(other)));
            any.push(Row::AnyTwo(two));
        } else {
            apart.append(&mut mixed);
        }
    }
    let mut rows = match as_one(&alike) {
        None if alike.is_empty() || alone.is_empty() && few(&apart, &alike) => {
            let alone = (!alone.is_empty()).then_some(Row::Ones(alone));
            let pairs = alike.into_iter().map(|card| [card; 2]);
            let pairs: Vec<[Unseen; 2]> = pairs.chain(apart).collect();
            let pairs = (!pairs.is_empty()).then_some(Row::Pairs(pairs));
            alone.into_iter().chain(pairs).collect()
        }
        summed_up => vec![Row::Ways(ways(alone, alike, summed_up, apart))],
    };
    rows.append(&mut any);
    rows
}

/// One card that is enough, two alike, and two others, each under its words.
fn ways(
    alone: Vec<Unseen>,
    alike: Vec<Unseen>,
    summed_up: Option<Way>,
    apart: Vec<[Unseen; 2]>,
) -> Vec<Way> {
    let way = |says: &str, shows| Way {
        says: says.to_owned(),
        shows,
    };
    let one = match alone[..] {
        [] => None,
        [_] => Some(way("this card", WayShows::Ones(alone))),
        _ => Some(way("one of these", WayShows::Ones(alone))),
    };
    let two = summed_up.unwrap_or_else(|| {
        let says = if alike.len() == 1 {
            "this pair"
        } else {
            "one of these pairs"
        };
        match few(&apart, &alike) {
            true => {
                let pairs = alike.iter().map(|it| [*it; 2]);
                way(says, WayShows::Pairs(pairs.collect()))
            }
            false => way("a pair of these", WayShows::TwoOf(alike)),
        }
    });
    let others = apart.into_iter();
    let others = others.map(|two| way("these two", WayShows::Pairs(vec![two])));
    one.into_iter().chain([two]).chain(others).collect()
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
        return Some(Way {
            says: "any pair".to_owned(),
            shows: WayShows::Alike(None),
        });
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

/// Whether these pairs can all be drawn as cards: those of two different cards, and those of two alike.
fn few(mixed: &[[Unseen; 2]], alike: &[Unseen]) -> bool {
    mixed.len() + alike.len() <= PAIRS_AS_CARDS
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
