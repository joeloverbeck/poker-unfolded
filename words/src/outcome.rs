//! How a hand came out, for the page of Help after it: what stands between each shown hand and the next, who
//! gets an odd chip, when somebody folded, and what everybody gained or lost.
//!
//! The game says how the hands rank and where two of them first differ. Here are the words for it.

use poker_unfolded::{
    AwardedPot, BestFive, BettingRound, Difference, Event, Outcome, Seat, ShownHand, View,
};

use super::winners::beats;
use super::{YOU, all_of, called, capital, kind, pot_name, round_name, singular, who};

/// The label between two hands, one under the other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Between {
    pub said: String,
    /// The card that it is about, by its place among the best five of the hand above and of the one below.
    pub above: Option<usize>,
    pub below: Option<usize>,
}

pub const EVERYONE_ELSE_FOLDED: &str = "Everyone else folded";

/// The labels between the hands that were shown, from the top down: one fewer than there are hands. Where more
/// than two tie, the first label speaks for all of them.
pub fn between(view: &View, outcome: &Outcome) -> Vec<Between> {
    let hands = outcome.still_in.iter();
    let hands: Vec<(Seat, ShownHand)> = hands.filter_map(|it| Some((it.seat, it.hand?))).collect();
    let mut labels = Vec::new();
    for tied in hands.chunk_by(|(_, hand), _| hand.over_the_next.is_none()) {
        let (_, last) = tied.last().expect("a chunk is never empty");
        for place in 1..tied.len() {
            labels.push(tie(view, tied, place == 1));
        }
        if let Some(difference) = last.over_the_next {
            labels.push(decided(&last.best_five, difference));
        }
    }
    labels
}

fn decided(stronger_five: &BestFive, difference: Difference) -> Between {
    let (said, above) = match difference {
        Difference::Category { stronger, weaker } => {
            (format!("{} beats {}", kind(stronger), kind(weaker)), None)
        }
        Difference::Rank {
            position,
            stronger,
            weaker,
        } => (
            beats(stronger_five, stronger, weaker, "the "),
            Some(position),
        ),
    };
    Between {
        said: capital(&said),
        above,
        below: None,
    }
}

/// How far hands that tie are equal, and who gets an odd chip of theirs.
fn tie(view: &View, tied: &[(Seat, ShownHand)], is_first: bool) -> Between {
    let five = tied[0].1.best_five;
    let on_the_table = |(_, hand): &(Seat, ShownHand)| {
        let mut cards = hand.best_five.cards.iter();
        cards.all(|card| view.board.contains(card))
    };
    let all_on_the_table = tied.iter().all(on_the_table);
    let last = five.last_to_decide().filter(|_| !all_on_the_table);
    let said = match last {
        _ if !is_first => "Also equal".to_owned(),
        _ if all_on_the_table => {
            let whom = match tied.iter().any(|(seat, _)| *seat == YOU) {
                true => "You",
                false => "They",
            };
            let together = if tied.len() > 2 { "all" } else { "both" };
            format!("{whom} {together} play the five on the table")
        }
        Some(card) => format!("All five are equal, down to the {}", singular(card.rank)),
        None => "All five are equal".to_owned(),
    };
    let odd = is_first.then(|| odd_chips(view, tied)).flatten();
    let place = last.and_then(|last| five.cards.iter().position(|card| *card == last));
    Between {
        said: [Some(said), odd]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(". "),
        above: place,
        below: place,
    }
}

/// "The odd chip goes to you, first after the dealer". Each pot has its own, so where two of them have one,
/// they are named.
fn odd_chips(view: &View, tied: &[(Seat, ShownHand)]) -> Option<String> {
    let pots = view.history.iter().rev().filter_map(|event| match event {
        Event::PotAwarded(pot) => Some(pot),
        _ => None,
    });
    let pots: Vec<&AwardedPot> = pots.collect();
    let odd = pots.iter().filter_map(|pot| {
        let shares = tied.iter().any(|(seat, _)| *seat == pot.awards[0].seat);
        let least = pot.awards.iter().map(|award| award.amount).min()?;
        let more = pot.awards.iter().filter(|award| award.amount > least);
        let more: Vec<String> = more.map(|award| who(view, award.seat)).collect();
        (shares && !more.is_empty()).then_some((pot.pot.name, more))
    });
    let odd: Vec<_> = odd.collect();
    let goes = |more: &[String]| match more.len() {
        1 => "The odd chip goes to",
        _ => "The odd chips go to",
    };
    let said = match &odd[..] {
        [] => return None,
        [(_, more)] => format!("{} {}", goes(more), all_of(more)),
        [_, _, ..] => {
            let names = || {
                pots.iter()
                    .map(|pot| pot.pot.name)
                    .chain(view.pots.iter().map(|it| it.name))
            };
            let each = odd.iter().enumerate().map(|(place, (name, more))| {
                let (name, to) = (pot_name(*name, names()), all_of(more));
                match (place, more.len()) {
                    (0, 1) => format!("The odd chip of {name} goes to {to}"),
                    (0, _) => format!("The odd chips of {name} go to {to}"),
                    (_, 1) => format!("that of {name} to {to}"),
                    _ => format!("those of {name} to {to}"),
                }
            });
            let mut each: Vec<String> = each.collect();
            let last = each.pop().expect("two or more");
            format!("{}, and {last}", each.join(", "))
        }
    };
    Some(format!("{said}, first after the dealer"))
}

/// "Two pair, aces and sixes", for a row of its own.
pub fn title(five: &BestFive) -> String {
    capital(&called(&five.name()))
}

/// "folded before the flop", "folded on the turn".
pub fn folded_when(round: BettingRound) -> String {
    let on = if round == BettingRound::BeforeTheFlop {
        ""
    } else {
        "on "
    };
    format!("folded {on}{}", round_name(round))
}

/// "+201", "−200" and "0".
pub fn net(net: i64) -> String {
    let sign = match net {
        1.. => "+",
        0 => "",
        _ => "\u{2212}",
    };
    format!("{sign}{}", net.unsigned_abs())
}
