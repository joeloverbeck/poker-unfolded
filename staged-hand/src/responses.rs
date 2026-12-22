//! What Bram, Calla and Dorn do in the staged hand, prepared in advance.
//!
//! A response is worked out from the member's own [`View`] and is given nothing else, so no
//! other member's cards, burn card or card to come can decide it. In fact it follows from the
//! betting alone, so the same bets get the same responses whatever anyone was dealt.
//!
//! The responses are no judgement of poker. They are written so that the worked line of
//! `docs/rules/first-hand.md` follows when A plays it, and so that other choices by A lead to
//! other hands: a bet to face, a raise that opens the betting again, an all-in to call for a
//! whole stack, a pot that nobody contests.

use poker_unfolded::{Action, BettingRound, Chips, Choice, Choices, Seat, View};

/// A member's action at the decision that this view shows as theirs, or nothing when nothing is
/// prepared. The game still judges it.
pub type Responses = fn(&View) -> Option<Action>;

/// The most that Calla pays before the flop.
const CALLA_PAYS_FIRST: Chips = 20;

/// The most that Calla adds at one decision on the flop or the river. On the turn she calls
/// whatever is asked.
const CALLA_ADDS: Chips = 40;

/// What Calla opens for when everyone checks to her on the flop.
const CALLA_OPENS: Chips = 10;

/// Above this target Bram gives up on the board, and before the flop Dorn goes all-in.
const A_LOT: Chips = 100;

/// The prepared responses, for every decision that Bram, Calla or Dorn can reach.
pub fn prepared(view: &View) -> Option<Action> {
    let choices = view.choices.as_ref()?;
    match view.seat {
        Seat::A => None,
        Seat::B => Some(bram(view, choices)),
        Seat::C => Some(calla(view, choices)),
        Seat::D => Some(dorn(view, choices)),
    }
}

/// He came with 32 chips, and is glad to put them all in with company.
fn bram(view: &View, choices: &Choices) -> Action {
    if is_free(choices) {
        return Action::Check;
    }
    if view.round == BettingRound::BeforeTheFlop {
        return Action::Call;
    }
    let calla_is_alone = view.target_set_by.is_some_and(|it| it.seat == Seat::C)
        && view.pot.this_round == view.members[&Seat::C].commitment;
    if view.target > A_LOT || calla_is_alone {
        return Action::Fold;
    }
    all_in(choices).unwrap_or(Action::Call)
}

/// She stays when a call is cheap, and opens the flop when nobody else does.
fn calla(view: &View, choices: &Choices) -> Action {
    if let Choice::Offered(_) = choices.bet
        && view.round == BettingRound::Flop
    {
        return Action::Bet { to: CALLA_OPENS };
    }
    if is_free(choices) {
        return Action::Check;
    }
    let adds = view.target - view.members[&view.seat].commitment;
    let pays = match view.round {
        BettingRound::BeforeTheFlop => view.target <= CALLA_PAYS_FIRST,
        BettingRound::Turn => true,
        BettingRound::Flop | BettingRound::River => adds <= CALLA_ADDS,
    };
    if pays { Action::Call } else { Action::Fold }
}

/// He looks at the flop for a call of the big blind and lets it go at the first bet. Only a
/// raise above 100 before the flop makes him put everything in.
fn dorn(view: &View, choices: &Choices) -> Action {
    if is_free(choices) {
        return Action::Check;
    }
    match view.round {
        BettingRound::BeforeTheFlop if view.target == view.blinds.big => Action::Call,
        BettingRound::BeforeTheFlop if view.target > A_LOT => {
            all_in(choices).unwrap_or(Action::Fold)
        }
        _ => Action::Fold,
    }
}

fn is_free(choices: &Choices) -> bool {
    matches!(choices.check, Choice::Offered(_))
}

/// The raise that takes the whole stack, when a raise is open.
fn all_in(choices: &Choices) -> Option<Action> {
    match choices.raise {
        Choice::Offered(sizes) => Some(Action::Raise {
            to: sizes.most.total,
        }),
        Choice::Closed(_) => None,
    }
}
