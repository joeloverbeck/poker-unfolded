use std::collections::BTreeMap;

use crate::table::{Chips, Seat};
use crate::view::{Member, Status};

/// One pool of chips and the members who can win it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pot {
    pub name: PotName,
    pub amount: Chips,
    /// Who paid into it, folded members included, and how much.
    pub contributions: BTreeMap<Seat, Chips>,
    /// The members who can win it, clockwise from seat A. While betting goes on that includes
    /// everyone who still has to match it, even a member too short to match it all: only
    /// their all-in splits the pot. Until then [`crate::Call::whole_stack`] says what such a
    /// member would be calling for.
    pub eligible: Vec<Seat>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PotName {
    /// The pot every member still in the hand can win.
    Main,
    /// A pot above a short all-in, counted from 1 up from the main pot.
    Side(usize),
}

/// Chips in the middle that one member has put in and nobody has matched. They go back unless a rival
/// matches them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unmatched {
    pub seat: Seat,
    pub amount: Chips,
    /// Who can still play for them, clockwise from seat A: the member who put them in, and every rival who
    /// has enough chips left to match at least one of them.
    pub eligible: Vec<Seat>,
}

/// Chips that go back to a member because no rival matched them. Never an award.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Return {
    pub seat: Seat,
    pub amount: Chips,
}

/// What one member has put in above the largest contribution of anyone else.
pub(crate) fn unmatched(members: &BTreeMap<Seat, Member>) -> Option<Return> {
    let (seat, most) = members
        .iter()
        .map(|(seat, member)| (*seat, member.contribution))
        .max_by_key(|(_, contribution)| *contribution)?;
    let next = members
        .iter()
        .filter(|(other, _)| **other != seat)
        .map(|(_, member)| member.contribution)
        .max()?;
    (most > next).then_some(Return {
        seat,
        amount: most - next,
    })
}

/// The matched chips as pots, from the main pot up.
///
/// The stake of each all-in member still in the hand caps a pot, because that member can win
/// no more than that from each rival. Chips above the highest cap make the last pot.
pub(crate) fn pots(members: &BTreeMap<Seat, Member>) -> Vec<Pot> {
    let unmatched = unmatched(members);
    let matched: BTreeMap<Seat, Chips> = members
        .iter()
        .map(|(seat, member)| match unmatched {
            Some(excess) if excess.seat == *seat => (*seat, member.contribution - excess.amount),
            _ => (*seat, member.contribution),
        })
        .collect();

    let mut caps: Vec<Chips> = members
        .iter()
        .filter(|(_, member)| member.status == Status::AllIn)
        .map(|(seat, _)| matched[seat])
        .collect();
    caps.extend(matched.values().max());
    caps.sort_unstable();
    caps.dedup();

    let mut below = 0;
    let mut pots = Vec::new();
    for cap in caps {
        let contributions: BTreeMap<Seat, Chips> = matched
            .iter()
            .map(|(seat, chips)| (*seat, (*chips).min(cap).saturating_sub(below)))
            .filter(|(_, chips)| *chips > 0)
            .collect();
        if contributions.is_empty() {
            continue;
        }
        let can_win = |seat: &Seat, member: &Member| match member.status {
            Status::In => true,
            Status::AllIn => matched[seat] >= cap,
            Status::Folded => false,
        };
        pots.push(Pot {
            name: match pots.len() {
                0 => PotName::Main,
                side => PotName::Side(side),
            },
            amount: contributions.values().sum(),
            contributions,
            eligible: members
                .iter()
                .filter(|(seat, member)| can_win(seat, member))
                .map(|(seat, _)| *seat)
                .collect(),
        });
        below = cap;
    }
    pots
}
