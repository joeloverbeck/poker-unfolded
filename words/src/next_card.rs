//! What a card to come could do, as plates: the next card that hurts the owner most and the one that
//! helps most, and before the flop what the board could give their two cards. Which cards those are,
//! and whether a "but" belongs to one, is the game's choice. What is said of them is made here.

use poker_unfolded::{
    But, Card, Category, Danger, HandName, Holding, MadeHand, NextCard, NextCardHelps, NextExample,
    PrivateCards, ThreatKind, Unseen,
};

use super::could_beat::{Example, ForARival, Plate, ToCome, like_yours, name};
use super::holdings::{Shown, is_like_yours, shown};
use super::{
    a, all_of, any_of, holding, kind, listed, one_of_suit, plural, singular, suit, unseen,
};

/// The most letters of a line. So many go across a plate in the window.
const LINE: usize = 38;

/// The examples of the next card in the order in which the game gives them.
pub(super) fn plates(made: &MadeHand, next: &[NextExample]) -> Vec<Plate> {
    if next.is_empty() {
        let said = "No next card would improve your hand or let another rival win.";
        return vec![Plate::Plain(said.to_owned())];
    }
    let plates = next.iter().map(|example| match example {
        NextExample::Hurts(danger) => hurts(danger),
        NextExample::Helps(helps) => self::helps(made, helps),
    });
    plates.collect()
}

/// What the board could make of two private cards: of their ranks on the left, and of their suit on
/// the right.
pub(super) fn from_the_board(own: &PrivateCards) -> [Vec<Plate>; 2] {
    let [one, other] = own.cards;
    let ranks = match own.pair {
        true => {
            let next = ToCome::Next {
                shows: Unseen::Rank(one.rank),
                struck: Vec::new(),
            };
            let three = format!("Three {}", plural(one.rank));
            yours(next, (Category::ThreeOfAKind, three), &a_third(one), None)
        }
        false => {
            let ranks = own.cards.map(|card| Unseen::Rank(card.rank));
            let either = any_of(&ranks.map(|it| unseen(&it)));
            let said = format!("{either} would match yours");
            let pair = (Category::OnePair, "Pair".to_owned());
            yours(ToCome::Either(ranks), pair, &said, None)
        }
    };
    let suits = match own.one_suit {
        true => {
            let three = ToCome::All(vec![Unseen::Suit(other.suit); 3]);
            let said = format!("three more {} would join your two", suit(other.suit));
            yours(three, (Category::Flush, "Flush".to_owned()), &said, None)
        }
        false => Plate::Plain("A flush would need four more of one suit.".to_owned()),
    };
    [vec![ranks], vec![suits]]
}

fn yours(
    to_come: ToCome,
    (makes, name): (Category, String),
    reason: &str,
    but: Option<ForARival>,
) -> Plate {
    Plate::Yours(Example {
        to_come,
        picture: Vec::new(),
        name,
        makes,
        reason: in_lines(reason),
        but,
    })
}

// ---- What hurts ----

/// The hand that a next card would give a rival.
fn hurts(danger: &Danger) -> Plate {
    let threat = &danger.threat;
    let (makes, at_least) = (&threat.makes, threat.some_make_more);
    let Shown {
        picture,
        said_of_kickers,
    } = shown(threat, None);
    let card = one_of(&danger.next);
    let (name, reason) = if let Some(said) = said_of_kickers {
        let mut reason = in_lines(&format!("with {card} on the board,"));
        reason.extend(said);
        (like_yours(makes, at_least), reason)
    } else {
        let whom = format!("any rival with {}", theirs(danger));
        // Where one of their cards has to be above the owner's, that says why theirs is higher. Where some
        // of them would have more, it is not a higher one of the same.
        let is_higher = danger.own == makes.category && !at_least && danger.above.is_none();
        let said = match is_higher {
            true => format!("{card} would give a higher one than yours to {whom}"),
            false => format!("{card} would give it to {whom}"),
        };
        (name(makes, at_least), in_lines(&said))
    };
    Plate::Rival(Example {
        to_come: to_come(&danger.next),
        picture,
        name,
        makes: makes.category,
        reason,
        but: None,
    })
}

/// What the rival holds: "a queen and a jack", "two hearts, one above your ten".
fn theirs(danger: &Danger) -> String {
    let holdings = danger.threat.holdings.iter().flat_map(|it| &it.holdings);
    let holdings: Vec<&Holding> = holdings.collect();
    if let Some(above) = danger.above {
        let above_yours = format!("above your {}", singular(above.rank));
        return match holdings[..] {
            [Holding::Two(..), ..] => format!("two {}, one {above_yours}", suit(above.suit)),
            _ => format!("{} {above_yours}", a(one_of_suit(above.suit))),
        };
    }
    match holdings[..] {
        [Holding::One(Unseen::Suit(of))] => a(one_of_suit(*of)),
        [Holding::Two(Unseen::Card(one), Unseen::Card(other))] => {
            format!("the {}", cards_named(&[*one, *other], all_of))
        }
        ref few if few.len() <= 3 => {
            let few: Vec<String> = few.iter().map(|it| holding(it)).collect();
            any_of(&few)
        }
        _ => "any of these".to_owned(),
    }
}

// ---- What helps ----

/// The hand that a next card would give the owner.
fn helps(made: &MadeHand, helps: &NextCardHelps) -> Plate {
    let makes = &helps.makes;
    let mut reason = gives(made, helps);
    if helps.everyone_can_use {
        reason += ", and everyone could use it";
    }
    let but = helps.but.as_ref().map(|it| ForARival {
        said: in_lines(&but(it, makes.category)),
        makes: match it {
            But::Danger(danger) => Some(danger.threat.makes.category),
            But::Cards { makes, .. } => *makes,
        },
    });
    let name = (makes.category, name(makes, false));
    yours(to_come(&helps.next), name, &reason, but)
}

/// What the card would do for the owner's hand: "your pair would gain a third ace".
fn gives(made: &MadeHand, helps: &NextCardHelps) -> String {
    let (now, makes) = (made.best_five.name(), &helps.makes);
    let card = one_of(&helps.next);
    if *makes == now {
        return format!("{card} would give you a higher side card");
    }
    let first = helps.next.cards[0];
    let rank = singular(first.rank);
    match (makes.category, now.category) {
        (Category::HighCard, _) => format!("{card} would be your highest card"),
        (of, now) if of == now => format!("{card} would give you a higher one"),
        (Category::OnePair, _) if helps.everyone_can_use => {
            format!("{card} would match the {rank} on the board")
        }
        (Category::OnePair, _) => format!("{card} would match your {rank}"),
        (Category::TwoPair, _) => format!("{card} would give you a second pair"),
        (Category::ThreeOfAKind, _) => a_third(first),
        (Category::Straight, _) => format!("{card} would make five in a row"),
        (Category::Flush, _) if helps.everyone_can_use => {
            format!("{card} would be the fifth on the board")
        }
        (Category::Flush, _) => format!("{card} would be your fifth"),
        (Category::FullHouse, _) => {
            let (three, two) = (plural(makes.ranks[0]), plural(makes.ranks[1]));
            format!("{card} would make\nthree {three} and two {two}")
        }
        (Category::FourOfAKind, _) => {
            format!("your three {} would gain a fourth", plural(first.rank))
        }
        (Category::StraightFlush, _) => {
            format!("{card} would make five in a row, all in one suit")
        }
    }
}

fn a_third(card: Card) -> String {
    format!("your pair would gain a third {}", singular(card.rank))
}

/// What the same card could do for a rival, beside a hand of this category for the owner: "but a
/// rival's king and jack would make a straight".
fn but(but: &But, yours: Category) -> String {
    let danger = match but {
        But::Danger(danger) => danger,
        But::Cards {
            cards,
            every,
            makes,
        } => {
            let which = match every {
                true => "each such card".to_owned(),
                false => format!("the {}", cards_named(cards, any_of)),
            };
            return match makes {
                Some(of) => format!("but {which} could give a rival {}", kind(*of)),
                None => format!("but {which} could let a rival win"),
            };
        }
    };
    let HandName { category, .. } = danger.threat.makes;
    let made = |what: String| (format!("make {what}"), format!("have {what}"));
    if is_like_yours(&danger.threat) {
        return beside_it(&danger.threat);
    }
    let mut holdings = danger.threat.holdings.iter().flat_map(|it| &it.holdings);
    if let Some(above) = danger.above {
        let (of, highest) = (above.suit, singular(above.rank));
        return match holdings.next() {
            Some(Holding::Two(..)) => format!(
                "but two rival {}, with one above your {highest}, would beat it",
                suit(of)
            ),
            _ => format!(
                "but a rival {} above your {highest} would beat it",
                one_of_suit(of)
            ),
        };
    }
    // Where some of them make another, stronger hand, "a higher one" would be untrue of those.
    let (would, could) = match (category == yours, danger.threat.some_make_more) {
        (true, true) => ("beat it".to_owned(), "beat it".to_owned()),
        (true, false) => made("a higher one".to_owned()),
        (false, true) => made(format!("at least {}", kind(category))),
        (false, false) => made(kind(category)),
    };
    let rivals = match holdings.collect::<Vec<_>>()[..] {
        [Holding::One(Unseen::Suit(of))] => format!("a rival {}", one_of_suit(*of)),
        [Holding::Two(Unseen::Suit(of), Unseen::Suit(_))] => format!("two rival {}", suit(*of)),
        [Holding::Two(Unseen::Rank(one), Unseen::Rank(other))] if one == other => {
            format!("two rival {}", plural(*one))
        }
        [Holding::One(Unseen::Rank(one))] => format!("a rival {}", singular(*one)),
        [Holding::Two(Unseen::Rank(one), Unseen::Rank(other))] => {
            format!(
                "a rival\u{2019}s {} and {}",
                singular(*one),
                singular(*other)
            )
        }
        [Holding::One(Unseen::Card(one))] => format!("a rival\u{2019}s {}", listed(&[*one])),
        [Holding::Two(Unseen::Card(one), Unseen::Card(other))] => {
            format!("a rival\u{2019}s {}", cards_named(&[*one, *other], all_of))
        }
        _ => return format!("but a rival could then {could}"),
    };
    format!("but {rivals} would {would}")
}

/// What a rival with the owner's own made hand would beat it with: a side card, and beside it the card
/// that gives them that hand, where every holding has the same one.
fn beside_it(threat: &ThreatKind) -> String {
    let holdings = || threat.holdings.iter().flat_map(|it| &it.holdings);
    if holdings().all(|it| matches!(it, Holding::One(_))) {
        return "but a rival\u{2019}s higher side card would beat it".to_owned();
    }
    let in_all = |card: &Unseen| {
        holdings().all(|it| match it {
            Holding::One(_) => false,
            Holding::Two(one, other) => one == card || other == card,
        })
    };
    let is_side_card = |card: &Unseen| {
        let mut decides = threat.holdings.iter().flat_map(|it| &it.first_difference);
        decides.any(|it| it.theirs.iter().any(|rank| *card == Unseen::Rank(*rank)))
    };
    let mut cards = holdings().flat_map(|it| match it {
        Holding::One(one) => vec![one],
        Holding::Two(one, other) => vec![one, other],
    });
    match cards.find(|card| in_all(card) && !is_side_card(card)) {
        Some(card) => format!(
            "but a rival with {} and a higher side card would beat it",
            unseen(card)
        ),
        None => "but a rival\u{2019}s higher side card could beat it".to_owned(),
    }
}

// ---- The cards ----

fn to_come(next: &NextCard) -> ToCome {
    let struck = match next.name {
        Unseen::Rank(_) => next.left_out.iter().map(|card| card.suit).collect(),
        // The words name the cards of a suit that do not count.
        Unseen::Suit(_) | Unseen::Card(_) => Vec::new(),
    };
    ToCome::Next {
        shows: next.name,
        struck,
    }
}

/// The next cards as the subject of a sentence: "a four", "any nine but the spade", "any club but the
/// ace".
fn one_of(next: &NextCard) -> String {
    let but = |name: fn(&Card) -> &'static str| {
        let named: Vec<String> = next
            .left_out
            .iter()
            .map(|card| name(card).to_owned())
            .collect();
        match named.is_empty() {
            true => String::new(),
            false => format!(" but the {}", all_of(&named)),
        }
    };
    match next.name {
        Unseen::Suit(of) => {
            format!("any {}{}", one_of_suit(of), but(|card| singular(card.rank)))
        }
        Unseen::Rank(of) if !next.left_out.is_empty() => {
            format!("any {}{}", singular(of), but(|card| one_of_suit(card.suit)))
        }
        _ => unseen(&next.name),
    }
}

/// "ten of clubs or hearts", "six and five of spades": cards of one rank or of one suit, joined so.
fn cards_named(cards: &[Card], joined: fn(&[String]) -> String) -> String {
    let first = cards[0];
    if cards.iter().all(|card| card.suit == first.suit) {
        let ranks = cards.iter().map(|card| singular(card.rank).to_owned());
        let ranks: Vec<String> = ranks.collect();
        return format!("{} of {}", joined(&ranks), suit(first.suit));
    }
    let suits = cards.iter().map(|card| suit(card.suit).to_owned());
    let suits: Vec<String> = suits.collect();
    format!("{} of {}", singular(first.rank), joined(&suits))
}

// ---- The lines ----

/// The sentence in as few lines as it takes, of about one length. Where it has a line break of its own,
/// each part is so.
fn in_lines(said: &str) -> Vec<String> {
    if let Some((first, rest)) = said.split_once('\n') {
        return [in_lines(first), in_lines(rest)].concat();
    }
    let least = broken(said, LINE).len();
    let mut lengths = (1..=LINE).map(|length| broken(said, length));
    let lines = lengths.find(|lines| {
        let longest = lines.iter().map(|line| line.chars().count()).max();
        lines.len() == least && longest <= Some(LINE)
    });
    lines.expect("the longest line does it")
}

/// Its words in lines of no more letters than this, where a word is no longer.
fn broken(said: &str, length: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in said.split(' ') {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= length => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    lines
}
