//! The plates on the two sides of Help, and what could beat the owner now on them. Which kinds of hand
//! they show is the game's choice. What is said of one is made here, but for the kickers, which
//! `holdings` tells as it draws the holdings. `next_card` has the plates of what a card to come could do.

use poker_unfolded::{Card, Category, HandName, Holding, MadeHand, Suit, ThreatKind, Unseen};

use super::holdings::{Row, Shown, Way, WayShows, shown};
use super::{called, capital, category, holding, kind, one_of_suit, singular, suit, with_article};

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
    /// them all, also of those in different rows. The owner's own hand has none, since they know their cards.
    pub picture: Vec<Row>,
    /// The made hand: "Three of a kind", or "At least three sixes" where some holdings make more.
    pub name: String,
    /// The category of that hand, which is its row in the order of hands.
    pub makes: Category,
    /// Why it beats the owner, or what gives it to whom, in a few short lines. There are none where a sentence
    /// would only tell what the cards do with the board.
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

/// The plates of both sides once no next card can change anything for the owner: up to four, read
/// across from the strongest. `whom` is who they would beat.
pub(super) fn across(
    board: &[Card],
    made: &MadeHand,
    threats: &[ThreatKind],
    whom: &str,
) -> [Vec<Plate>; 2] {
    let plate = |place: usize| threats.get(place).map(|it| rival(board, made, it));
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
pub(super) fn on_the_left(
    board: &[Card],
    made: &MadeHand,
    threats: &[ThreatKind],
    whom: &str,
) -> Vec<Plate> {
    match threats {
        [] => vec![Plate::Plain(nothing(whom))],
        _ => threats.iter().map(|it| rival(board, made, it)).collect(),
    }
}

fn nothing(whom: &str) -> String {
    format!("Nothing that a rival could hold would beat {whom} now.")
}

fn rival(board: &[Card], made: &MadeHand, threat: &ThreatKind) -> Plate {
    let Shown {
        picture,
        said_of_kickers,
    } = shown(threat, made.pairs_of_a_rival.as_ref());
    let at_least = threat.some_make_more;
    let (name, reason) = match said_of_kickers {
        Some(said) => (like_yours(&made.best_five.name(), at_least), said),
        None => (
            name(&threat.makes, at_least),
            reason(board, made, threat, &picture)
                .map(Vec::from)
                .unwrap_or_default(),
        ),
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

/// What the holdings have to do with the owner's cards, for a kind that is not the owner's own made hand, or why
/// one card does it as well as two alike. Nothing where they would only do something with the board.
fn reason(
    board: &[Card],
    made: &MadeHand,
    threat: &ThreatKind,
    picture: &[Row],
) -> Option<[String; 2]> {
    let holdings = threat.holdings.iter().flat_map(|it| &it.holdings);
    let holdings: Vec<Holding> = holdings.copied().collect();
    let they = they(&holdings, picture);
    let is_one_card = |it: &Holding| matches!(it, Holding::One(_));
    let is_alike = |it: &Holding| matches!(it, Holding::Two(one, other) if one == other);
    // One card that is enough and two alike do it each in its own way.
    let in_both_ways = holdings.iter().any(is_one_card) && holdings.iter().any(is_alike);
    // Two others make both pairs themselves, and need none from the board.
    let with_the_boards_pair = has_one_pair(board) && !holdings.iter().any(is_two_ranks);
    let (one, other) = match threat.makes.category {
        Category::OnePair if in_both_ways => (
            "one would match a card on the board,".to_owned(),
            "a pair needs no match".to_owned(),
        ),
        Category::TwoPair if in_both_ways && with_the_boards_pair => (
            format!("{they} would make a pair"),
            "beside the one on the board".to_owned(),
        ),
        Category::HighCard => {
            let yours = singular(made.best_five.cards[0].rank);
            (
                format!("{they} would be higher"),
                format!("than your {yours}"),
            )
        }
        of if of == made.best_five.category => {
            let higher = match of {
                Category::ThreeOfAKind => "three of a higher rank".to_owned(),
                Category::FourOfAKind => "four of a higher rank".to_owned(),
                Category::OnePair => "a higher pair".to_owned(),
                _ => format!("a higher {}", category(of).0.to_lowercase()),
            };
            (format!("{they} would make"), format!("{higher} than yours"))
        }
        Category::OnePair => (
            format!("{they} would make a pair,"),
            "and you have none".to_owned(),
        ),
        _ => return None,
    };
    Some([one, other])
}

/// Whether two cards on the board are alike, and no other two.
fn has_one_pair(board: &[Card]) -> bool {
    let cards = board.iter().enumerate();
    let pairs = cards.flat_map(|(place, card)| {
        let below = board[place + 1..].iter();
        below.filter(|other| other.rank == card.rank)
    });
    pairs.count() == 1
}

fn is_two_ranks(holding: &Holding) -> bool {
    matches!(holding, Holding::Two(one, other) if one != other)
}

/// The holdings as the subject of a sentence: "a queen and a ten", "any two of these".
fn they(holdings: &[Holding], picture: &[Row]) -> String {
    let is_pair = |it: &Holding| matches!(it, Holding::Two(one, other) if one == other);
    match (holdings, picture) {
        ([Holding::One(Unseen::Suit(of))], _) => format!("any {}", one_of_suit(*of)),
        ([Holding::Two(Unseen::Suit(of), Unseen::Suit(_))], _) => format!("two {}", suit(*of)),
        ([Holding::Two(Unseen::Rank(_), Unseen::Rank(_)) | Holding::One(_)], _) => {
            holding(&holdings[0])
        }
        ([_], _) => "these two".to_owned(),
        (_, [Row::Each(each)]) if each.iter().all(is_pair) => "any of these pairs".to_owned(),
        (_, [Row::Ways(ways)]) => match &ways[..] {
            [
                Way {
                    shows: WayShows::AnyTwo(_),
                    ..
                },
            ] => "any two of these".to_owned(),
            [
                Way {
                    shows: WayShows::Alike(_),
                    ..
                },
            ] => "any such pair".to_owned(),
            [_, _] => "either".to_owned(),
            _ => "any of them".to_owned(),
        },
        _ => "any of these".to_owned(),
    }
}
