use std::collections::{BTreeMap, BTreeSet};

use crate::cards::Card;
use crate::table::{BUY_IN, Chips, Seat};

/// Who sits where at the start of a staged evening, with what, and where the button is.
///
/// The first hand is either the first of an evening, where the button decides the blinds, or
/// one that follows another, where the previous big blind does. Every later hand follows from
/// the one before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedTable {
    /// A seat that is missing here stands empty.
    pub members: BTreeMap<Seat, StagedMember>,
    /// Where the human member sits. The evening ends when they leave. No view says who it is.
    pub human: Seat,
    /// Somebody sits here, unless the hand follows another. Then it can be a dead button.
    pub button: Seat,
    /// Who posted the big blind in the hand before this one, if the hand follows another. The
    /// seat is empty when that member has left since.
    ///
    /// The big blind is then the next member clockwise from here. With three or four members
    /// this seat is also the small blind's position, and nobody posts the small blind if it
    /// is empty. With two, the other member has the button and posts the small blind.
    ///
    /// The button must agree, or staging is refused with
    /// [`StagingError::ButtonContradictsPreviousBigBlind`]. No seat is impossible in itself.
    pub previous_big_blind: Option<Seat>,
}

impl StagedTable {
    /// The most chips that all the stacks at a staged table may total.
    ///
    /// No number in the game then outgrows [`Chips`], which ends at 4,294,967,295. A pot, a
    /// target and a full increment are each at most all the chips at the table, and nothing
    /// adds more than two of those: the least full raise is the target and the full increment.
    /// So a table may have up to 2,147,483,647 chips. Only buy-ins make a table grow, by 200 at
    /// most, and from this limit that leaves room for more than five million of them.
    pub const MOST_CHIPS: Chips = 1_000_000_000;

    /// The table as every evening begins: four members, each with a buy-in of 200. `names` go
    /// clockwise from seat A.
    pub fn for_a_new_evening(names: [String; 4], human: Seat, button: Seat) -> Self {
        let members = Seat::ALL.into_iter().zip(names);
        StagedTable {
            members: members
                .map(|(seat, name)| {
                    let stack = BUY_IN;
                    (seat, StagedMember { name, stack })
                })
                .collect(),
            human,
            button,
            previous_big_blind: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedMember {
    pub name: String,
    /// The stack before the blinds are posted. It counts as the member's first buy-in.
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
    /// The stacks total more than [`StagedTable::MOST_CHIPS`].
    TooManyChips,
    HumanAtEmptySeat,
    /// The first hand of an evening has its button at a member.
    ButtonAtEmptySeat,
    /// No hand with that previous big blind is followed by one with this button.
    ///
    /// With three or four members the button takes the small blind's position of the hand
    /// before. In every hand the big blind is the next member clockwise from that position. So
    /// the button cannot be at the previous big blind, and nobody can sit between the two,
    /// going clockwise from the button. With two members the button belongs to the one who is
    /// not due the big blind.
    ButtonContradictsPreviousBigBlind,
    PrivateCardsDoNotMatchMembers,
    /// A deck holds each card once.
    CardTwice(Card),
}

/// Why the next hand cannot start. Nothing has changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoNextHand {
    /// The last hand is not over.
    HandBeingPlayed,
    /// The human has left, or fewer than two members remain.
    EveningOver,
    /// The member at this seat has no chips and has neither rebought nor left.
    RebuyOrDeparturePending(Seat),
    /// Its cards cannot be staged.
    Staging(StagingError),
}

/// Whether a staged evening can start at this table. Whether the button can follow a previous
/// big blind is for [`Positions::staged_after`](crate::positions::Positions::staged_after).
pub(crate) fn check_table(table: &StagedTable) -> Result<(), StagingError> {
    if table.members.len() < 2 {
        return Err(StagingError::TooFewMembers);
    }
    if let Some((seat, _)) = table.members.iter().find(|(_, member)| member.stack == 0) {
        return Err(StagingError::NoChips(*seat));
    }
    let chips: u64 = table.members.values().map(|m| u64::from(m.stack)).sum();
    if chips > u64::from(StagedTable::MOST_CHIPS) {
        return Err(StagingError::TooManyChips);
    }
    if !table.members.contains_key(&table.human) {
        return Err(StagingError::HumanAtEmptySeat);
    }
    if table.previous_big_blind.is_none() && !table.members.contains_key(&table.button) {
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
