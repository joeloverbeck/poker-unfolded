use std::collections::BTreeMap;

use crate::best_five::{BestFive, Difference};
use crate::facts::PublicFacts;
use crate::pots::{Pot, Return};
use crate::table::{Chips, Seat};

/// How a hand ended: the returns, then the pots in the order they were settled, from the
/// highest side pot down to the main pot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settlement {
    pub returns: Vec<Return>,
    /// None when the whole big blind went back, because nobody called it and nobody had posted
    /// the small blind.
    pub pots: Vec<AwardedPot>,
    /// The stacks right after the last award, before anyone buys in or leaves.
    pub closing_stacks: BTreeMap<Seat, Chips>,
}

/// One pot and who took it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AwardedPot {
    pub pot: Pot,
    /// One award, or one for each tied member clockwise after the button.
    pub awards: Vec<Award>,
}

/// Chips a member receives from one pot, with the reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Award {
    pub seat: Seat,
    pub amount: Chips,
    pub reason: AwardReason,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AwardReason {
    /// Every other member folded. No hands were compared.
    EveryoneElseFolded,
    /// There was a showdown, but nobody else in it could win this pot.
    NoOtherEligible,
    /// The member's best five beat or tied that of every other eligible member.
    StrongestBestFive {
        best_five: BestFive,
        /// One for each other eligible member.
        against: Vec<Comparison>,
    },
}

/// An awarded best five beside a rival's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Comparison {
    pub rival: Seat,
    /// The rival's best five.
    pub best_five: BestFive,
    /// What decided it, or nothing when all five tie.
    pub first_difference: Option<Difference>,
}

/// Settles one pot by the cards shown, or by the folds.
pub(crate) fn award(pot: Pot, facts: &PublicFacts) -> AwardedPot {
    if let [seat] = pot.eligible[..] {
        let reason = if facts.still_in().count() == 1 {
            AwardReason::EveryoneElseFolded
        } else {
            AwardReason::NoOtherEligible
        };
        let amount = pot.amount;
        return AwardedPot {
            pot,
            awards: vec![Award {
                seat,
                amount,
                reason,
            }],
        };
    }

    let hands: Vec<(Seat, BestFive)> = facts
        .button
        .clockwise()
        .into_iter()
        .filter(|seat| pot.eligible.contains(seat))
        .map(|seat| {
            let shown = facts.members[&seat].revealed_cards;
            let best_five = shown.and_then(|cards| BestFive::of(cards, &facts.board));
            (
                seat,
                best_five.expect("a contested pot is settled after the showdown"),
            )
        })
        .collect();
    let strongest = hands.iter().map(|(_, hand)| hand.strength()).max();
    let tied: Vec<(Seat, BestFive)> = hands
        .iter()
        .copied()
        .filter(|(_, hand)| Some(hand.strength()) == strongest)
        .collect();

    let winners = tied.len() as Chips;
    let (share, odd_chips) = (pot.amount / winners, pot.amount % winners);
    let awards = (0..)
        .zip(tied)
        .map(|(place, (seat, best_five))| {
            let against = hands
                .iter()
                .filter(|(rival, _)| *rival != seat)
                .map(|(rival, theirs)| Comparison {
                    rival: *rival,
                    best_five: *theirs,
                    first_difference: best_five.first_difference(theirs),
                })
                .collect();
            Award {
                seat,
                // Leftover chips go one apiece to the tied members, clockwise after the button.
                amount: share + Chips::from(place < odd_chips),
                reason: AwardReason::StrongestBestFive { best_five, against },
            }
        })
        .collect();
    AwardedPot { pot, awards }
}
