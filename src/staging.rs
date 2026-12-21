use std::collections::BTreeMap;

use crate::cards::Card;
use crate::table::{Chips, Seat};

/// Who sits where at the start of a staged evening, with what, and who has the button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedTable {
    /// A seat that is missing here stands empty.
    pub members: BTreeMap<Seat, StagedMember>,
    pub button: Seat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedMember {
    pub name: String,
    /// The stack before the blinds are posted.
    pub stack: Chips,
}

/// The cards of a staged hand. The rules decide who posts, who acts and what each card does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedDeal {
    pub private_cards: BTreeMap<Seat, [Card; 2]>,
    /// The flop, the turn and the river, in the order they are dealt.
    pub board: [Card; 5],
}

/// Why a hand cannot be staged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StagingError {}
