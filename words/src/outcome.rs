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
    // Hands that tie are all as good as the five on the board, or none is.
    let ShownHand {
        best_five: five,
        board_alone,
        ..
    } = tied[0].1;
    let last = five.last_to_decide().filter(|_| !board_alone);
    let said = match last {
        _ if !is_first => "Also equal".to_owned(),
        _ if board_alone => {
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

/// "The odd chip goes to you, first after the dealer". Each pot has its own, so where there are several, it says
/// of which: whoever is first after the dealer may not have been able to win that one.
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
    let names = || {
        let awarded = pots.iter().map(|pot| pot.pot.name);
        awarded.chain(view.pots.iter().map(|pot| pot.name))
    };
    let each = odd.enumerate().map(|(place, (name, more))| {
        let of = match names().count() {
            1 => String::new(),
            _ => format!(" of {}", pot_name(name, names())),
        };
        let to = all_of(&more);
        match (place, more.len()) {
            (0, 1) => format!("The odd chip{of} goes to {to}"),
            (0, _) => format!("The odd chips{of} go to {to}"),
            (_, 1) => format!("that{of} to {to}"),
            _ => format!("those{of} to {to}"),
        }
    });
    let mut each: Vec<String> = each.collect();
    let last = each.pop()?;
    let said = match each.is_empty() {
        true => last,
        false => format!("{}, and {last}", each.join(", ")),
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
