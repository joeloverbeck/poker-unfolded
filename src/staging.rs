use std::collections::{BTreeMap, BTreeSet};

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

/// The cards of a staged hand. The rules decide everything else about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedDeal {
    /// Two cards for every member at the table.
    pub private_cards: BTreeMap<Seat, [Card; 2]>,
    /// The flop, the turn and the river, in the order they are dealt.
    pub board: [Card; 5],
}

/// Why a hand cannot be staged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StagingError {
    /// A hand needs at least two members.
    TooFewMembers,
    NoChips(Seat),
    ButtonAtEmptySeat,
    PrivateCardsDoNotMatchMembers,
    /// A deck holds each card once.
    CardTwice(Card),
}

/// Why the next hand cannot start. Nothing has changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoNextHand {
    /// The last hand is not over.
    HandBeingPlayed,
    /// The member at this seat has no chips and has neither rebought nor left.
    RebuyOrDeparturePending(Seat),
    /// Its cards cannot be staged.
    Staging(StagingError),
}

/// Whether the first hand of an evening can start at this table.
pub(crate) fn check_table(table: &StagedTable) -> Result<(), StagingError> {
    if table.members.len() < 2 {
        return Err(StagingError::TooFewMembers);
    }
    if let Some((seat, _)) = table.members.iter().find(|(_, member)| member.stack == 0) {
        return Err(StagingError::NoChips(*seat));
    }
    if !table.members.contains_key(&table.button) {
        return Err(StagingError::ButtonAtEmptySeat);
    }
    Ok(())
}

/// Whether these cards can be dealt to the members at `seats`.
pub(crate) fn check_deal<'a>(
    seats: impl Iterator<Item = &'a Seat>,
    deal: &StagedDeal,
) -> Result<(), StagingError> {
    if !seats.eq(deal.private_cards.keys()) {
        return Err(StagingError::PrivateCardsDoNotMatchMembers);
    }
    let mut dealt = BTreeSet::new();
    let private_cards = deal.private_cards.values().flatten();
    match private_cards
        .chain(&deal.board)
        .find(|card| !dealt.insert(**card))
    {
        Some(card) => Err(StagingError::CardTwice(*card)),
        None => Ok(()),
    }
}
