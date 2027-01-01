//! The game's facts in plain language, as the window says them to the owner at seat A. A sentence
//! that is made from a [`View`] alone says "you" to whoever the view is for, so a member can be told
//! the same events.
//!
//! Every sentence is made from a [`View`] or from [`Help`](poker_unfolded::Help), which hold
//! only what their member may know at the moment on show. Nothing here works out a rule: a cost, a bound
//! or a reason is the game's. A number of chips stands between asterisks, such as `*30*`, and is
//! drawn in gold. The headline at the end of a hand has none, because all of it is in one colour.
//!
//! `arriving` is the time before the first hand, `happening` the public record, `hand` the
//! owner's cards and the two sides of Help, `could_beat` the plates and those of what could beat them now,
//! `next_card` those of what a card to come could do, `holdings` how a plate draws the holdings, in
//! which words it sums up pairs and which kicker each line of them beats, `rows` what each row of the order
//! of hands says of a rival's cards, `outcome` what Help says once a hand has come out, `choices` their
//! decision, `between_hands` the sheet, `dozing` whoever has to be woken, `record` the private record while it
//! cannot be written, and `talk` how a line was said and in which sentences, whom the talk waits for and why
//! words were not said. The words that all of them build with are here.

mod arriving;
mod between_hands;
mod choices;
mod could_beat;
mod dozing;
mod hand;
mod happening;
mod holdings;
mod next_card;
mod outcome;
mod record;
mod rows;
mod talk;
mod winners;

use poker_unfolded::{
    BestFive, BettingRound, Card, Category, HandName, Holding, Member, PotName, Rank, Seat, Suit,
    Unseen, View,
};

pub use arriving::{
    ALREADY_ON, BEFORE_THE_FIRST_HAND, WHILE_THEY_COME, another_evening, arrival, ask_tonight,
    before_the_first_hand, cannot_come, cannot_sit_down, cannot_tell_if_one_is_on,
    dozes_before_the_first_hand, dozes_on_the_way_in, evenings_together, first_hand_waits, length,
    not_kept, not_read, not_yet, place, sits, who_is_here,
};
pub use between_hands::{
    before_the_end, change, deal_waits, how_you_leave, starts_once, unfinished,
};
pub use choices::{NO_AMOUNT, NOT_SHUFFLED, all_in_for, folded, judged, not_placed, why_closed};
pub use could_beat::{Example, ForARival, Plate, ToCome};
pub use dozing::{COMING_BACK, asleep, dozed_off, not_woken, play_waits, starts_once_ready};
pub use hand::{Side, hand_line, hand_name, sides, source, your_hand};
pub use happening::{after_the_latest, betting_is_over, closing_stacks, happened, pots, situation};
pub use holdings::{FEW, IN_A_ROW, ONE_BY_ONE, Row, Way, WayShows};
pub use outcome::{Between, EVERYONE_ELSE_FOLDED, between, folded_when, title};
pub use record::{NO_RECORD, record_not_finished, record_waits};
pub use rows::{RowMark, RowMarks, row_marks};
pub use talk::{
    face, line_waits, looks_for_words, manner, not_said, read_first, sentences, with_words,
};
pub use winners::{headline, result, winning_fives};

/// The seat of the owner, whom the window speaks to.
pub const YOU: Seat = Seat::A;

// ---- The order of hands ----

/// A category's name and what makes it.
pub fn category(category: Category) -> (&'static str, &'static str) {
    match category {
        Category::StraightFlush => ("Straight flush", "five ranks in a row, all one suit"),
        Category::FourOfAKind => ("Four of a kind", "four cards of one rank"),
        Category::FullHouse => ("Full house", "three of one rank and two of another"),
        Category::Flush => ("Flush", "five cards of one suit"),
        Category::Straight => ("Straight", "five ranks in a row"),
        Category::ThreeOfAKind => ("Three of a kind", "three cards of one rank"),
        Category::TwoPair => ("Two pair", "two cards of one rank, twice"),
        Category::OnePair => ("Pair", "two cards of one rank"),
        Category::HighCard => ("High card", "none of these: the highest cards decide"),
    }
}

// ---- Cards ----

/// A card in two or three signs: "A\u{2660}", "10\u{2666}".
pub fn mark(card: Card) -> String {
    let suit = match card.suit {
        Suit::Clubs => '\u{2663}',
        Suit::Diamonds => '\u{2666}',
        Suit::Hearts => '\u{2665}',
        Suit::Spades => '\u{2660}',
    };
    format!("{}{suit}", rank_mark(card.rank))
}

/// A rank as its cards show it: "10", "J" or "A".
pub fn rank_mark(rank: Rank) -> &'static str {
    match rank {
        Rank::Two => "2",
        Rank::Three => "3",
        Rank::Four => "4",
        Rank::Five => "5",
        Rank::Six => "6",
        Rank::Seven => "7",
        Rank::Eight => "8",
        Rank::Nine => "9",
        Rank::Ten => "10",
        Rank::Jack => "J",
        Rank::Queen => "Q",
        Rank::King => "K",
        Rank::Ace => "A",
    }
}

// ---- Parts of sentences ----

/// The member's name, or "you" where the view is theirs.
fn who(view: &View, seat: Seat) -> String {
    match seat == view.seat {
        true => "you".to_owned(),
        false => name(view, seat),
    }
}

/// The member's name as their plate gives it.
pub fn name(view: &View, seat: Seat) -> String {
    member(view, seat).map_or_else(|| format!("Seat {seat:?}"), |member| member.name.clone())
}

/// Somebody who played the hand on show, also when they have left since.
fn member(view: &View, seat: Seat) -> Option<&Member> {
    view.members.get(&seat).or(view.departed.get(&seat))
}

fn whose(view: &View, seat: Seat) -> String {
    match seat == view.seat {
        true => "your".to_owned(),
        false => format!("{}'s", name(view, seat)).replace('\'', "\u{2019}"),
    }
}

/// "You call", "Bram calls".
fn does(view: &View, seat: Seat, verb: &str) -> String {
    capital(&doing(view, seat, verb))
}

/// The same inside a sentence: "you call".
fn doing(view: &View, seat: Seat, verb: &str) -> String {
    let verb = match (seat == view.seat, verb) {
        (true, "be") => "are".to_owned(),
        (true, _) => verb.to_owned(),
        (_, "be") => "is".to_owned(),
        (_, "have") => "has".to_owned(),
        _ => format!("{verb}s"),
    };
    format!("{} {verb}", who(view, seat))
}

/// A pot among all the pots there are: "the pot" when it is alone, and "the side pot" when
/// there is one of those.
fn pot_name(name: PotName, all: impl Iterator<Item = PotName>) -> String {
    match (name, all.max()) {
        (PotName::Main, Some(PotName::Side(_))) => "the main pot".to_owned(),
        (PotName::Main, _) => "the pot".to_owned(),
        (PotName::Side(number), Some(PotName::Side(highest))) if highest > 1 => {
            format!("side pot {number}")
        }
        (PotName::Side(_), _) => "the side pot".to_owned(),
    }
}

fn round_name(round: BettingRound) -> &'static str {
    match round {
        BettingRound::BeforeTheFlop => "before the flop",
        BettingRound::Flop => "the flop",
        BettingRound::Turn => "the turn",
        BettingRound::River => "the river",
    }
}

fn listed(cards: &[Card]) -> String {
    let named = cards.iter().map(|card| {
        let (rank, suit) = (singular(card.rank), suit(card.suit));
        format!("{rank} of {suit}")
    });
    all_of(&named.collect::<Vec<_>>())
}

fn holding(holding: &Holding) -> String {
    match holding {
        Holding::One(one) => unseen(one),
        Holding::Two(one, other) if one == other => match one {
            Unseen::Rank(rank) => format!("two {}", plural(*rank)),
            Unseen::Suit(of) => format!("two {}", suit(*of)),
            Unseen::Card(_) => unseen(one),
        },
        Holding::Two(one, other) => format!("{} and {}", unseen(one), unseen(other)),
    }
}

fn unseen(card: &Unseen) -> String {
    match card {
        Unseen::Rank(rank) => a(singular(*rank)),
        Unseen::Suit(of) => format!("one of the {}", suit(*of)),
        Unseen::Card(card) => format!("the {}", listed(&[*card])),
    }
}

/// A made hand's name as a title: "pair of aces".
fn called(name: &HandName) -> String {
    let ranks = &name.ranks;
    match name.category {
        Category::StraightFlush => format!("{}-high straight flush", singular(ranks[0])),
        Category::FourOfAKind => format!("four {}", plural(ranks[0])),
        Category::FullHouse => format!("full house, {} and {}", plural(ranks[0]), plural(ranks[1])),
        Category::Flush => format!("{}-high flush", singular(ranks[0])),
        Category::Straight => format!("{}-high straight", singular(ranks[0])),
        Category::ThreeOfAKind => format!("three {}", plural(ranks[0])),
        Category::TwoPair => format!("two pair, {} and {}", plural(ranks[0]), plural(ranks[1])),
        Category::OnePair => format!("pair of {}", plural(ranks[0])),
        Category::HighCard => format!("{} high", singular(ranks[0])),
    }
}

/// The same inside a sentence: "a pair of aces".
fn with_article(name: &HandName) -> String {
    article_before(name.category, &called(name))
}

/// A category inside a sentence: "a straight", "three of a kind".
fn kind(of: Category) -> String {
    article_before(of, &category(of).0.to_lowercase())
}

/// These words for a hand of this category with "a" or "an", unless they start with a number of
/// cards or pairs, or the category is high card.
fn article_before(of: Category, words: &str) -> String {
    match of {
        Category::FourOfAKind | Category::ThreeOfAKind | Category::TwoPair | Category::HighCard => {
            words.to_owned()
        }
        _ => a(words),
    }
}

/// How many cards of the best five make its category, counted from the first. The rest are
/// kickers.
pub fn making(five: &BestFive) -> usize {
    match five.category {
        Category::HighCard => 0,
        _ => five.cards.len() - five.kickers().len(),
    }
}

fn singular(rank: Rank) -> &'static str {
    match rank {
        Rank::Two => "two",
        Rank::Three => "three",
        Rank::Four => "four",
        Rank::Five => "five",
        Rank::Six => "six",
        Rank::Seven => "seven",
        Rank::Eight => "eight",
        Rank::Nine => "nine",
        Rank::Ten => "ten",
        Rank::Jack => "jack",
        Rank::Queen => "queen",
        Rank::King => "king",
        Rank::Ace => "ace",
    }
}

fn plural(rank: Rank) -> String {
    match rank {
        Rank::Six => "sixes".to_owned(),
        _ => format!("{}s", singular(rank)),
    }
}

fn suit(suit: Suit) -> &'static str {
    match suit {
        Suit::Clubs => "clubs",
        Suit::Diamonds => "diamonds",
        Suit::Hearts => "hearts",
        Suit::Spades => "spades",
    }
}

fn one_of_suit(suit: Suit) -> &'static str {
    match suit {
        Suit::Clubs => "club",
        Suit::Diamonds => "diamond",
        Suit::Hearts => "heart",
        Suit::Spades => "spade",
    }
}

fn a(noun: &str) -> String {
    let an = noun.starts_with(['a', 'e']);
    format!("{} {noun}", if an { "an" } else { "a" })
}

/// The words without the marks around their numbers.
pub fn plain(words: &str) -> String {
    words.replace('*', "")
}

/// The same words, beginning with a capital.
pub fn capital(text: &str) -> String {
    let mut characters = text.chars();
    match characters.next() {
        Some(first) => first.to_uppercase().chain(characters).collect(),
        None => String::new(),
    }
}

/// "one", "one and two", "one, two and three".
fn all_of(parts: &[String]) -> String {
    joined(parts, "and")
}

/// "one", "one or two", "one, two or three".
fn any_of(parts: &[String]) -> String {
    joined(parts, "or")
}

fn joined(parts: &[String], last_by: &str) -> String {
    match parts {
        [] => String::new(),
        [only] => only.clone(),
        [first @ .., last] => format!("{} {last_by} {last}", first.join(", ")),
    }
}
