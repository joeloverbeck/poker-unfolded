//! The owner's cards: what they make, which of them play, and what the board could still do.

use poker_unfolded::{Card, Category, Change, Help, MadeHand, Part, PlaceOnBoard, Standing};

use super::could_beat::{self, Plate};
use super::next_card;
use super::{
    all_of, called, capital, category, kind, listed, plural, singular, suit, with_article,
};

/// The name of the made hand, or of the two private cards before there is one.
pub fn hand_name(help: &Help) -> String {
    match (&help.made_hand, &help.private_cards) {
        (Some(made), _) => capital(&called(&made.best_five.name())),
        (None, Some(own)) => {
            let [one, other] = own.cards.map(|card| singular(card.rank));
            if own.pair {
                format!("Pair of {}", plural(own.cards[0].rank))
            } else {
                format!("{} and {other}", capital(one))
            }
        }
        (None, None) => "No cards yet".to_owned(),
    }
}

/// One line under the name: what the latest card did to the best five, once there was one
/// before it.
pub fn hand_line(help: &Help) -> String {
    if let Some(made) = &help.made_hand {
        if made.board_alone {
            return "the board alone, so everyone has it".to_owned();
        }
        if let Some(change) = &made.change {
            return came_and_went(change).unwrap_or_else(|| {
                format!("the {} changed nothing", singular(change.latest.rank))
            });
        }
        let Some(matching) = made.matching_ranks.first() else {
            return match made.best_five.category {
                Category::HighCard => "no two cards match".to_owned(),
                straight_or_flush => category(straight_or_flush).1.to_owned(),
            };
        };
        return match (made.best_five.category, matching.place) {
            (Category::OnePair, PlaceOnBoard::Highest) => "the highest pair on this board",
            (_, PlaceOnBoard::Highest) => "no rank on the board is higher",
            (_, PlaceOnBoard::Above) => "above every rank on the board",
            (_, PlaceOnBoard::Lower) => "the board has a higher rank",
        }
        .to_owned();
    }
    let Some(own) = &help.private_cards else {
        return "both blinds are posted first".to_owned();
    };
    let suits = if own.one_suit {
        format!("both {}", suit(own.cards[0].suit))
    } else {
        "two suits".to_owned()
    };
    let pair = if own.pair {
        "already a pair"
    } else {
        "not a pair"
    };
    format!("{suits}, {pair}")
}

/// What the owner's cards are and make, for the Help sheet. After a fold that is said first.
pub fn your_hand(help: &Help) -> String {
    let cards = your_cards(help);
    match help.standing {
        Standing::Folded => format!("You folded, so you can\u{2019}t win the pot. {cards}"),
        Standing::InTheHand { .. } => cards,
    }
}

fn your_cards(help: &Help) -> String {
    let Some(own) = &help.private_cards else {
        return "Your two cards come once both blinds are posted.".to_owned();
    };
    let Some(made) = &help.made_hand else {
        let [one, _] = own.cards;
        let pair = if own.pair {
            format!("They are a pair of {}", plural(one.rank))
        } else {
            "They are not a pair".to_owned()
        };
        let suits = if own.one_suit {
            format!("both are {}", suit(one.suit))
        } else {
            "their suits differ".to_owned()
        };
        return format!(
            "You hold {}. {pair}, and {suits}. A hand is five cards, so you have no made \
             hand before the flop.",
            listed(&own.cards)
        );
    };
    let five = &made.best_five;
    let kickers = five.kickers().iter().map(|card| singular(card.rank));
    let kickers: Vec<String> = kickers.map(str::to_owned).collect();
    let mut text = format!("Your best five make {}.", with_article(&five.name()));
    match &kickers[..] {
        [] => {}
        [only] => text += &format!(" The {only} is the fifth card."),
        others => text += &format!(" Your other cards are {}.", all_of(others)),
    }
    text += &format!(" {}", yours_play(made));
    if !made.equally_good.is_empty() {
        text += " Another choice of five is exactly as good, because suits never break a tie.";
    }
    if let Some(change) = &made.change {
        text += &format!(" {}", changed(change, five.category));
    }
    text
}

/// The part that each private card has in the best five.
fn yours_play(made: &MadeHand) -> String {
    if made.board_alone {
        return "Neither of your own cards is needed. The board alone makes this, so everyone \
                has it."
            .to_owned();
    }
    let [one, other] = made.private_cards;
    match (one.part, other.part) {
        (Part::Plays, Part::Plays) => return "Both of your own cards play.".to_owned(),
        (Part::SitsOut, Part::SitsOut) => {
            return "Neither of your own cards plays.".to_owned();
        }
        _ => {}
    }
    let part = |card: Card, part| {
        let rank = singular(card.rank);
        match part {
            Part::Plays => format!("the {rank} plays"),
            Part::Interchangeable => format!("another {rank} could play in place of yours"),
            Part::SitsOut => format!("the {rank} sits out"),
        }
    };
    let (one, other) = (part(one.card, one.part), part(other.card, other.part));
    format!("Of your own cards, {one} and {other}.")
}

/// What the latest card did to the best five, now of this category, and whether everyone can
/// use it.
fn changed(change: &Change, now: Category) -> String {
    let latest = listed(&[change.latest]);
    let Some(moved) = came_and_went(change) else {
        return format!("The {latest} changed nothing.");
    };
    let everyone = match change.everyone_can_use {
        true => format!(" Everyone can use {}.", shared(change)),
        false => String::new(),
    };
    let moved = match change.category_before {
        Some(before) => format!(
            "The {latest} turned your {} into {}: {moved}.",
            category(before).0.to_lowercase(),
            kind(now)
        ),
        None => format!("The {latest} changed your best five: {moved}."),
    };
    moved + &everyone
}

/// The board's cards that everyone can use since the latest card: "the king", or "those sixes"
/// when it matched one of its rank that came in with it.
fn shared(change: &Change) -> String {
    let rank = change.latest.rank;
    let alike = change.came_in.iter().filter(|card| card.rank == rank);
    match alike.count() {
        0 | 1 => format!("the {}", singular(rank)),
        _ => format!("those {}", plural(rank)),
    }
}

/// "the king came in, the six dropped out", or nothing when the best five is no stronger. A
/// card that then came in only plays in place of one of its rank.
fn came_and_went(change: &Change) -> Option<String> {
    let ranks = |cards: &[Card]| {
        let mut ranks: Vec<_> = cards.iter().map(|card| card.rank).collect();
        ranks.sort_unstable_by(|one, other| other.cmp(one));
        let named = ranks.chunk_by(|one, other| one == other);
        let named = named.map(|alike| match alike {
            [only] => format!("the {}", singular(*only)),
            several => format!("the {}", plural(several[0])),
        });
        all_of(&named.collect::<Vec<_>>())
    };
    if !change.stronger {
        return None;
    }
    let came = format!("{} came in", ranks(&change.came_in));
    Some(match change.dropped_out[..] {
        [] => came,
        _ => format!("{came}, {} dropped out", ranks(&change.dropped_out)),
    })
}

/// What stands on one side of the order of hands in Help. What could beat the owner and what a card
/// could do are possibilities, and never say what anybody holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Side {
    /// There is nothing to say.
    Empty,
    /// What the board could make of the two private cards, before the flop.
    BoardCouldGive(Vec<Plate>),
    /// The kinds of hand that would beat the owner's cards now, the stronger on top. After a fold
    /// it is the cards that they would beat.
    CouldBeat { plates: Vec<Plate>, folded: bool },
    /// The card that hurts the owner most and the one that helps most, the stronger hand on top.
    NextCard(Vec<Plate>),
    /// The best fives shown beside the owner's, and [`compared`](super::compared).
    HandsShown,
    /// What went back, and where each pot went and why.
    Pots,
}

impl Side {
    pub fn heading(&self) -> Option<&'static str> {
        match self {
            Side::Empty => None,
            Side::BoardCouldGive(_) => Some("WHAT THE BOARD COULD GIVE YOU"),
            Side::CouldBeat { folded: false, .. } => Some("WHAT COULD BEAT YOU NOW"),
            Side::CouldBeat { folded: true, .. } => Some("WHAT COULD BEAT YOUR CARDS NOW"),
            Side::NextCard(_) => Some("WHAT THE NEXT CARD COULD DO"),
            Side::HandsShown => Some("THE HANDS SHOWN"),
            Side::Pots => Some("THE POTS"),
        }
    }
}

/// What stands on the left and on the right side of Help. Once cards are shown or the hand is
/// over, facts take the place of possibilities. After a fold the cards are still the owner's, so
/// what beats them is there too, but no card to come can win them a pot.
pub fn sides(help: &Help) -> [Side; 2] {
    // Chips can go back while a hand goes on, and are told at the table then. The big blind can go
    // back whole, and that ends the hand with nothing to award.
    let went_back = !help.returns.is_empty();
    let settled = !help.awarded.is_empty() || (went_back && help.pot.total() == 0);
    if !help.shown.is_empty() {
        let pots = match settled || went_back {
            true => Side::Pots,
            false => Side::Empty,
        };
        return [Side::HandsShown, pots];
    }
    if settled {
        return [Side::Pots, Side::Empty];
    }
    match (&help.private_cards, &help.made_hand) {
        (None, _) => [Side::Empty, Side::Empty],
        (Some(own), None) => next_card::from_the_board(own).map(Side::BoardCouldGive),
        (Some(_), Some(made)) => now_and_next(help, made),
    }
}

/// What could beat the owner now, and beside it what the next card could do while there is one that
/// can change something for them.
fn now_and_next(help: &Help, made: &MadeHand) -> [Side; 2] {
    let Some(threats) = &made.threat_kinds else {
        return [Side::Empty, Side::Empty];
    };
    let folded = help.standing == Standing::Folded;
    let whom = if folded { "your cards" } else { "you" };
    let side = |plates| Side::CouldBeat { plates, folded };
    match &made.next_cards {
        Some(next) => {
            let left = could_beat::on_the_left(&help.board, made, threats, whom);
            [side(left), Side::NextCard(next_card::plates(made, next))]
        }
        None => could_beat::across(&help.board, made, threats, whom).map(side),
    }
}

/// Where a card of the best five comes from.
pub fn source(help: &Help, card: Card) -> &'static str {
    let own = help.private_cards.as_ref();
    if own.is_some_and(|own| own.cards.contains(&card)) {
        "yours"
    } else {
        "board"
    }
}
