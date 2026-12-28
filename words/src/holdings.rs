//! How the holdings that give a rival one kind of hand stand on a plate of Help, and which kicker of
//! the owner's each line of them beats. The picture and the words come from the same lines, so the
//! words name the kickers in the order of the picture, whatever that order is.

use poker_unfolded::{FirstDifference, Holding, ThreatKind, Unseen};

use super::{a, all_of, any_of, singular};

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
}

/// The holdings of one kind of hand, as a plate shows them.
pub(super) struct Shown {
    /// Every holding, with a card that stays the same from line to line drawn once.
    pub picture: Vec<Row>,
    /// Which of a rival's cards beats which of the owner's, in two short lines. Only where the rival
    /// would have the owner's own made hand, so that a kicker decides.
    pub kickers: Option<Vec<String>>,
}

/// One line of the picture, and what its holdings beat where a kicker decides.
struct Line<'a> {
    /// Beside a card that stays the same it has this one line of cards.
    row: Row,
    beats: Option<&'a FirstDifference>,
}

pub(super) fn shown(threat: &ThreatKind) -> Shown {
    let lines = lines(threat);
    Shown {
        kickers: is_like_yours(threat).then(|| kickers(&lines)),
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
fn lines(threat: &ThreatKind) -> Vec<Line<'_>> {
    let all = threat.holdings.iter().flat_map(|it| &it.holdings);
    let pairs: Vec<[Unseen; 2]> = all.filter_map(of_two).collect();
    let shared = (threat.holdings.len() > 1 && pairs.len() > 1).then(|| most_shared(&pairs).0);
    let mut lines = Vec::new();
    for group in &threat.holdings {
        let beside = shared.and_then(|card| {
            let others = all_beside(card, &group.holdings)?;
            Some(vec![Row::Beside(card, vec![others])])
        });
        let rows = beside.unwrap_or_else(|| rows(&group.holdings));
        let beats = group.first_difference.as_ref();
        lines.extend(rows.into_iter().map(|row| Line { row, beats }));
    }
    lines
}

/// The lines as rows. Those beside the same card share a row, so that the card is drawn once.
fn picture(lines: Vec<Line>) -> Vec<Row> {
    let mut picture: Vec<Row> = Vec::new();
    for line in lines {
        match (line.row, picture.last_mut()) {
            (Row::Beside(card, line), Some(Row::Beside(above, lines))) if *above == card => {
                lines.extend(line);
            }
            (row, _) => picture.push(row),
        }
    }
    picture
}

/// Which of a rival's cards beats which kicker of the owner's, read off the lines from the top.
fn kickers(lines: &[Line]) -> Vec<String> {
    let yours = |it: &FirstDifference| singular(it.own).to_owned();
    let theirs = |it: &FirstDifference| {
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
                _ if only.theirs.len() <= 3 => theirs(only),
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
            format!("{} would beat your {},", theirs(one), yours(one)),
            format!("{} would beat your {}", theirs(other), yours(other)),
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
pub const PAIRS_AS_CARDS: usize = 3;

/// The fewest rows that show each of the holdings and nothing else: cards that do it alone, any two
/// of several, a card with any one of several, and then the pairs.
fn rows(holdings: &[Holding]) -> Vec<Row> {
    let (mut alone, mut pairs, mut mixed) = (Vec::new(), Vec::new(), Vec::new());
    for holding in holdings {
        match *holding {
            Holding::One(one) => alone.push(one),
            Holding::Two(one, other) if one == other => pairs.push([one, other]),
            Holding::Two(one, other) => mixed.push([one, other]),
        }
    }
    let mut any = Vec::new();
    while !mixed.is_empty() {
        let shared = most_shared(&mixed);
        let two = any_two(&mixed);
        let in_all = shared.1 == mixed.len();
        if shared.1 > 1 && (in_all || two.len() < 3 && !few(&mixed, &pairs)) {
            let with = mixed.extract_if(.., |pair| pair.contains(&shared.0));
            let others = with.map(|[one, other]| if one == shared.0 { other } else { one });
            any.push(Row::Beside(shared.0, vec![others.collect()]));
        } else if two.len() >= 3 {
            mixed.retain(|[one, other]| !(two.contains(one) && two.contains(other)));
            any.push(Row::AnyTwo(two));
        } else {
            pairs.append(&mut mixed);
        }
    }
    let alone = (!alone.is_empty()).then_some(Row::Ones(alone));
    let pairs = (!pairs.is_empty()).then_some(Row::Pairs(pairs));
    alone.into_iter().chain(pairs).chain(any).collect()
}

/// Whether what is left can be drawn as cards, beside the pairs there are.
fn few(mixed: &[[Unseen; 2]], pairs: &[[Unseen; 2]]) -> bool {
    mixed.len() + pairs.len() <= PAIRS_AS_CARDS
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
