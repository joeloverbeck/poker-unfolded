//! What Bram, Calla and Dorn do in the staged hand, prepared in advance.
//!
//! A response is worked out from the member's own [`View`] and is given nothing else, so no
//! other member's cards, burn card or card to come can decide it. The responses are no judgement
//! of poker. They are written so that the worked line of `docs/rules/first-hand.md` follows when
//! A calls, and so that another choice by A gets another answer.

use poker_unfolded::{Action, BettingRound, Chips, Seat, View};

/// A member's action at the decision that this view shows as theirs, or nothing when nothing is
/// prepared. The game still judges it.
pub type Responses = fn(&View) -> Option<Action>;

/// The most that Calla pays before the flop.
const CALLA_PAYS: Chips = 20;

/// The prepared responses before the flop. Nothing is prepared for a later betting round.
pub fn prepared(view: &View) -> Option<Action> {
    if view.round != BettingRound::BeforeTheFlop {
        return None;
    }
    let raised = view.target > view.blinds.big;
    let owes = view.members[&view.seat].commitment < view.target;
    match view.seat {
        Seat::A => None,
        _ if !owes => Some(Action::Check),
        // His last 32 chips go in whatever the price.
        Seat::B => Some(Action::Call),
        Seat::C if view.target <= CALLA_PAYS => Some(Action::Call),
        Seat::D if !raised => Some(Action::Call),
        Seat::C | Seat::D => Some(Action::Fold),
    }
}
