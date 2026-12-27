//! How everyone stands between two hands, and what the evening came to once it is over.

use std::collections::BTreeMap;

use poker_unfolded::{Account, Chips, Event, Seat};

use crate::open::State;
use crate::seats::Happened;

/// How somebody who sat down this evening stands, by the events on show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    pub name: String,
    /// The chips they have, or took away with them.
    pub chips: Chips,
    /// How the hand on show changed their stack, from its start to its settlement. None for
    /// whoever did not play it.
    pub this_hand: Option<i64>,
    /// What they have bought in for so far, and what they took away if they have left.
    pub account: Account,
    pub doing: Doing,
}

impl Standing {
    /// Their chips less all their buy-ins.
    pub fn tonight(&self) -> i64 {
        i64::from(self.chips) - i64::from(self.account.total_buy_ins())
    }
}

/// What somebody does between two hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    /// Stays, with nothing to decide.
    Staying,
    ToppedUp(Chips),
    BoughtInAgain(Chips),
    /// Has no chips and must buy in again or leave. The state is that of a member who has been
    /// asked. One is asked after another, and the owner never is.
    AtZero(Option<State>),
    /// Goes home once the talk after the hand ends or the owner deals, and still sits at the
    /// table meanwhile.
    GoingHome,
    /// Left after the hand with this number.
    Left {
        after_hand: u32,
    },
}

/// How the evening ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ending {
    /// The hand that was cut short, if one was. It counts for nobody, so each account has what
    /// its member had when that hand began.
    pub unfinished: Option<u32>,
    /// Everyone who sat down, also those who left early.
    pub accounts: BTreeMap<Seat, Account>,
    /// Whoever went home before the end, or ended the evening by it, with the hand they left after.
    /// The owner is never among them.
    pub left: BTreeMap<Seat, u32>,
}

/// The account of whoever sat down at `seat` with this stack, and the hand they left after, as far
/// as these events go.
pub(crate) fn so_far(seat: Seat, stack: Chips, public: &[Happened]) -> (Account, Option<u32>) {
    let mut account = Account {
        buy_ins: vec![stack],
        taken_away: None,
    };
    let mut left_after = None;
    for Happened { hand, event } in public {
        match event {
            Event::ToppedUp { seat: who, amount } | Event::Rebought { seat: who, amount }
                if *who == seat =>
            {
                account.buy_ins.push(*amount);
            }
            Event::Left { taken_away } if taken_away.contains_key(&seat) => {
                account.taken_away = Some(taken_away[&seat]);
                left_after = Some(*hand);
            }
            _ => {}
        }
    }
    (account, left_after)
}
