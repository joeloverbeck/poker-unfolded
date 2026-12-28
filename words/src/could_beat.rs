//! The plates on the two sides of Help, and what could beat the owner now on them. Which kinds of hand
//! they show is the game's choice. How the holdings of one are drawn, and what is said of them, is made
//! here. `next_card` has the plates of what a card to come could do.

use poker_unfolded::{
    Category, FirstDifference, HandName, Holding, MadeHand, Rank, Suit, ThreatKind, Unseen,
};

use super::{
    a, all_of, any_of, called, capital, category, holding, kind, one_of_suit, plural, singular,
    suit, with_article,
};

/// One plate on a side of Help.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plate {
    /// A kind of hand that a rival could hold, now or after the next card.
    Rival(Example),
    /// A hand that the owner could have after a card to come.
    Yours(Example),
    /// One sentence, where there is no such hand to show.
    Plain(String),
}

/// A kind of hand, with the cards to come and the holdings that make it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Example {
    pub to_come: ToCome,
    /// Every holding that makes it, a row for each way of drawing them. A rival could have any one of
    /// them all. The owner's own hand has none, since they know their cards.
    pub picture: Vec<Row>,
    /// The made hand: "Three of a kind", or "At least three sixes" where some holdings make more.
    pub name: String,
    /// The category of that hand, which is its row in the order of hands.
    pub makes: Category,
    /// Why it beats the owner, or what gives it to whom, in a few short lines.
    pub reason: Vec<String>,
    /// What the card could do for a rival all the same, for a hand of the owner's.
    pub but: Option<ForARival>,
}

/// What a card that helps the owner could do for a rival.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForARival {
    /// A few short lines that begin with "but".
    pub said: Vec<String>,
    /// The category of the hand that they name. They name none where the cards could give a rival
    /// different ones.
    pub makes: Option<Category>,
}

/// The cards on the board to come that an example is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToCome {
    /// None. It is about now.
    Nothing,
    /// The next card. Of a rank, it is of any suit but those that are struck.
    Next { shows: Unseen, struck: Vec<Suit> },
    /// Either of these.
    Either([Unseen; 2]),
    /// All of these.
    All(Vec<Unseen>),
}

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

impl Example {
    /// What a row of the picture says of itself. Two cards of one row make a holding only where any
    /// two do, and the reason can say that only when it speaks of no other row.
    pub fn caption(&self, row: &Row) -> Option<&'static str> {
        (matches!(row, Row::AnyTwo(_)) && self.picture.len() > 1).then_some("any two of")
    }
}

/// The plates of both sides once no next card can change anything for the owner: up to four, read
/// across from the strongest. `whom` is who they would beat.
pub(super) fn across(made: &MadeHand, threats: &[ThreatKind], whom: &str) -> [Vec<Plate>; 2] {
    let plate = |place: usize| threats.get(place).map(|it| rival(made, it));
    let or_plain = |plates: [Option<Plate>; 2], said: String| {
        let plates: Vec<Plate> = plates.into_iter().flatten().collect();
        match plates.is_empty() {
            true => vec![Plate::Plain(said)],
            false => plates,
        }
    };
    let no_other = match threats {
        [] => "Your hand is as good as any that a rival could hold.".to_owned(),
        _ => format!("Nothing else that a rival could hold would beat {whom} now."),
    };
    [
        or_plain([plate(0), plate(2)], nothing(whom)),
        or_plain([plate(1), plate(3)], no_other),
    ]
}

/// The plates of the left side while a next card can still change something, the strongest first.
pub(super) fn on_the_left(made: &MadeHand, threats: &[ThreatKind], whom: &str) -> Vec<Plate> {
    match threats {
        [] => vec![Plate::Plain(nothing(whom))],
        _ => threats.iter().map(|it| rival(made, it)).collect(),
    }
}

fn nothing(whom: &str) -> String {
    format!("Nothing that a rival could hold would beat {whom} now.")
}

fn rival(made: &MadeHand, threat: &ThreatKind) -> Plate {
    let (picture, lines) = picture(threat);
    let (name, reason) = if is_like_yours(threat) {
        let own = made.best_five.name();
        (
            like_yours(&own, threat.some_make_more),
            side_cards(threat, &picture, &lines),
        )
    } else {
        let reason = reason(made, threat, &picture);
        (name(&threat.makes, threat.some_make_more), reason.into())
    };
    Plate::Rival(Example {
        to_come: ToCome::Nothing,
        picture,
        name,
        makes: threat.makes.category,
        reason,
        but: None,
    })
}

// ---- The picture ----

/// Whether the rival would have the owner's own made hand, and a side card decides.
pub(super) fn is_like_yours(threat: &ThreatKind) -> bool {
    let mut holdings = threat.holdings.iter();
    holdings.any(|it| it.first_difference.is_some())
}

/// The holdings as rows, with those that beat one card of the owner's apart from the others, and how
/// many lines those take. That is one, unless some need no second card and others do. A card that
/// stays the same is drawn once.
pub(super) fn picture(threat: &ThreatKind) -> (Vec<Row>, Vec<usize>) {
    let all = threat.holdings.iter().flat_map(|it| &it.holdings);
    let pairs: Vec<[Unseen; 2]> = all.filter_map(of_two).collect();
    let shared = (threat.holdings.len() > 1 && pairs.len() > 1).then(|| most_shared(&pairs).0);
    let mut picture: Vec<Row> = Vec::new();
    let mut lines_of_each = Vec::new();
    for holdings in threat.holdings.iter().map(|it| &it.holdings) {
        let beside = shared.and_then(|card| Some((card, all_beside(card, holdings)?)));
        let mut takes = 1;
        match (beside, picture.last_mut()) {
            (Some((card, line)), Some(Row::Beside(above, lines))) if *above == card => {
                lines.push(line);
            }
            (Some((card, line)), _) => picture.push(Row::Beside(card, vec![line])),
            (None, _) => {
                let rows = rows(holdings);
                takes = rows.len();
                picture.extend(rows);
            }
        }
        lines_of_each.push(takes);
    }
    (picture, lines_of_each)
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

// ---- The name ----

/// A made hand by itself: "Ace-high straight", or "Three of a kind" where it stands for several.
pub(super) fn name(makes: &HandName, at_least: bool) -> String {
    let of = makes.category;
    // The names of these two would be long with their ranks.
    let several = makes.ranks.is_empty() || matches!(of, Category::FullHouse | Category::TwoPair);
    match (several, at_least) {
        (true, _) if of == Category::HighCard => match at_least {
            true => "At least a higher card".to_owned(),
            false => "A higher card".to_owned(),
        },
        (true, true) => format!("At least {}", kind(of)),
        (true, false) => category(of).0.to_owned(),
        (false, true) => format!("At least {}", with_article(makes)),
        (false, false) => capital(&called(makes)),
    }
}

/// The owner's own made hand: "Pair of aces, like yours".
pub(super) fn like_yours(own: &HandName, at_least: bool) -> String {
    let own = match own.category {
        Category::TwoPair => category(own.category).0.to_lowercase(),
        _ => called(own),
    };
    match at_least {
        true => format!("At least your {own}"),
        false => format!("{}, like yours", capital(&own)),
    }
}

// ---- The reason ----

/// Which of a rival's cards beats which of the owner's, where both have the same made hand. Those
/// that beat one card of the owner's take so many lines of the picture.
pub(super) fn side_cards(threat: &ThreatKind, picture: &[Row], lines: &[usize]) -> Vec<String> {
    let beaten = threat
        .holdings
        .iter()
        .filter_map(|it| it.first_difference.as_ref());
    let beaten: Vec<&FirstDifference> = beaten.collect();
    let named = |ranks: &[Rank]| {
        let ranks: Vec<String> = ranks.iter().map(|it| singular(*it).to_owned()).collect();
        a(&any_of(&ranks))
    };
    let yours: Vec<String> = beaten
        .iter()
        .map(|it| singular(it.own).to_owned())
        .collect();
    match &beaten[..] {
        [only] => {
            let theirs = match (&only.theirs[..], picture) {
                (few, _) if few.len() <= 3 => named(few),
                (_, [Row::Ones(_)]) => "any one of these".to_owned(),
                (_, [Row::Beside(..)]) => "any one beside it".to_owned(),
                _ => "any of these".to_owned(),
            };
            vec![format!("{theirs} would beat"), format!("your {}", yours[0])]
        }
        [one, other] if one.theirs.len() <= 2 && other.theirs.len() <= 2 => vec![
            format!("{} would beat your {},", named(&one.theirs), yours[0]),
            format!("{} would beat your {}", named(&other.theirs), yours[1]),
        ],
        [_, _] if lines == [1, 1] => vec![
            format!("the top row would beat your {},", yours[0]),
            format!("the bottom row your {}", yours[1]),
        ],
        _ => {
            // A card that two lines beat is named for each.
            let each = yours.iter().zip(lines);
            let each = each.flat_map(|(yours, takes)| vec![yours.clone(); *takes]);
            vec![
                "from the top, the rows would beat".to_owned(),
                format!("your {}", all_of(&each.collect::<Vec<_>>())),
            ]
        }
    }
}

/// What the holdings would do with the board, for a kind that is not the owner's own made hand.
fn reason(made: &MadeHand, threat: &ThreatKind, picture: &[Row]) -> [String; 2] {
    let holdings: Vec<Holding> = threat
        .holdings
        .iter()
        .flat_map(|it| it.holdings.clone())
        .collect();
    let they = they(&holdings, picture);
    let ranks = &threat.makes.ranks;
    let (one, other): (String, String) = match (threat.makes.category, &holdings[..]) {
        (Category::HighCard, _) => {
            let yours = singular(made.best_five.cards[0].rank);
            (
                format!("{they} would be higher"),
                format!("than your {yours}"),
            )
        }
        (of, _) if of == made.best_five.category => {
            let higher = match of {
                Category::ThreeOfAKind => "three of a higher rank".to_owned(),
                Category::FourOfAKind => "four of a higher rank".to_owned(),
                Category::OnePair => "a higher pair".to_owned(),
                _ => format!("a higher {}", category(of).0.to_lowercase()),
            };
            (format!("{they} would make"), format!("{higher} than yours"))
        }
        (Category::StraightFlush, _) => (
            format!("{they} would make"),
            "five in a row, all in one suit".to_owned(),
        ),
        (Category::FourOfAKind, [Holding::One(_)]) => (
            format!("{they} would join"),
            "the three on the board".to_owned(),
        ),
        (Category::FourOfAKind, [_]) => (
            format!("{they} would join"),
            "the two on the board".to_owned(),
        ),
        (Category::FourOfAKind, _) => (
            format!("{they} would make four"),
            "with the ones on the board".to_owned(),
        ),
        (Category::FullHouse, _) => match ranks[..] {
            [three, two] => (
                format!("{they} would make"),
                format!("three {} and two {}", plural(three), plural(two)),
            ),
            _ => (
                format!("{they} would make three"),
                "of one rank and two of another".to_owned(),
            ),
        },
        (Category::Flush, [Holding::One(Unseen::Suit(_))]) => (
            format!("{they} would make five"),
            "with the four on the board".to_owned(),
        ),
        (Category::Flush, [Holding::Two(Unseen::Suit(_), Unseen::Suit(_))]) => (
            format!("{they} would make five"),
            "with the three on the board".to_owned(),
        ),
        (Category::Flush, _) => (
            format!("{they} would make five"),
            "in one suit with the board".to_owned(),
        ),
        (Category::Straight, [Holding::Two(Unseen::Rank(one), Unseen::Rank(other))])
            if ranks.len() == 1 =>
        {
            let in_a_row = threat.makes.in_a_row().into_iter();
            let on_the_board = in_a_row.filter(|rank| rank != one && rank != other);
            let on_the_board: Vec<String> =
                on_the_board.map(|rank| singular(rank).to_owned()).collect();
            (
                format!("{they} would join"),
                format!("the board\u{2019}s {}", all_of(&on_the_board)),
            )
        }
        (Category::Straight, _) => (
            format!("{they} would make"),
            "five in a row with the board".to_owned(),
        ),
        (Category::ThreeOfAKind, [Holding::One(_)]) => (
            format!("{they} would join"),
            "the two on the board".to_owned(),
        ),
        (Category::ThreeOfAKind, few) if (2..=PAIRS_AS_CARDS).contains(&few.len()) => {
            let few: Vec<String> = few.iter().map(holding).collect();
            (any_of(&few), "would match one on the board".to_owned())
        }
        (Category::ThreeOfAKind, _) => {
            (format!("{they} would match"), "one on the board".to_owned())
        }
        (Category::TwoPair, _) => match holdings.iter().any(is_two_ranks) {
            true => (format!("{they} would match"), "two on the board".to_owned()),
            false => (
                format!("{they} would make a pair"),
                "beside the one on the board".to_owned(),
            ),
        },
        (Category::OnePair, _) => (
            format!("{they} would make a pair,"),
            "and you have none".to_owned(),
        ),
    };
    [one, other]
}

fn is_two_ranks(holding: &Holding) -> bool {
    matches!(holding, Holding::Two(one, other) if one != other)
}

/// The holdings as the subject of a sentence: "a queen and a ten", "any two of these".
fn they(holdings: &[Holding], picture: &[Row]) -> String {
    match (holdings, picture) {
        ([Holding::One(Unseen::Suit(of))], _) => format!("any {}", one_of_suit(*of)),
        ([Holding::Two(Unseen::Suit(of), Unseen::Suit(_))], _) => format!("two {}", suit(*of)),
        ([Holding::Two(Unseen::Rank(_), Unseen::Rank(_)) | Holding::One(_)], _) => {
            holding(&holdings[0])
        }
        ([_], _) => "these two".to_owned(),
        (_, [Row::Pairs(all)]) if all.iter().all(|[one, other]| one == other) => {
            "any of these pairs".to_owned()
        }
        (_, [Row::AnyTwo(_)]) => "any two of these".to_owned(),
        _ => "any of these".to_owned(),
    }
}
