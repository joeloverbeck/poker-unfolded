use std::collections::BTreeMap;

use crate::staging::StagingError;
use crate::table::Seat;
use crate::view::Member;

/// Where the button and the two blinds stand in one hand.
///
/// They are positions at the table and not members, because the button and the small blind can
/// come to stand at a seat that somebody has left.
#[derive(Clone, Copy)]
pub(crate) struct Positions {
    pub(crate) button: Seat,
    pub(crate) small_blind: Seat,
    pub(crate) big_blind: Seat,
}

impl Positions {
    /// The first hand of an evening. `button` is at an occupied seat.
    pub(crate) fn first(button: Seat, members: &BTreeMap<Seat, Member>) -> Self {
        // With two members the button posts the small blind.
        let small_blind = if members.len() == 2 {
            button
        } else {
            next_member(button, members)
        };
        Positions {
            button,
            small_blind,
            big_blind: next_member(small_blind, members),
        }
    }

    /// A staged hand that follows one with its big blind at `previous_big_blind`.
    pub(crate) fn staged_after(
        previous_big_blind: Seat,
        button: Seat,
        members: &BTreeMap<Seat, Member>,
    ) -> Result<Self, StagingError> {
        let positions = Self::after(button, previous_big_blind, members);
        // The big blind of the hand before was the next member clockwise from its small
        // blind's position, where the button is now. Members only leave, so whoever sits
        // between the two now would have sat there then. A button at the previous big blind
        // itself has every other member in between.
        let clockwise = button.clockwise().into_iter();
        let mut between = clockwise.take_while(|seat| *seat != previous_big_blind);
        let possible = match members.len() {
            2 => positions.button == button,
            _ => !between.any(|seat| members.contains_key(&seat)),
        };
        if possible {
            Ok(positions)
        } else {
            Err(StagingError::ButtonContradictsPreviousBigBlind)
        }
    }

    /// The hand after this one, between the members who are still at the table.
    pub(crate) fn next(self, members: &BTreeMap<Seat, Member>) -> Self {
        Self::after(self.small_blind, self.big_blind, members)
    }

    /// The hand after one with its blinds at these positions, between `members`.
    fn after(small_blind: Seat, big_blind: Seat, members: &BTreeMap<Seat, Member>) -> Self {
        let next_big_blind = next_member(big_blind, members);
        // Of two members, the one who posted a big blind more recently takes the button and
        // the small blind. The big blind has gone clockwise from member to member all evening,
        // so the one it comes to now is the one it left longer ago or never came to. That
        // makes it always the other one, also when neither has posted, and from then on the
        // two exchange the blinds.
        if members.len() == 2 {
            let button = next_member(next_big_blind, members);
            return Positions {
                button,
                small_blind: button,
                big_blind: next_big_blind,
            };
        }
        Positions {
            button: small_blind,
            small_blind: big_blind,
            big_blind: next_big_blind,
        }
    }
}

pub(crate) fn next_member(after: Seat, members: &BTreeMap<Seat, Member>) -> Seat {
    after
        .clockwise()
        .into_iter()
        .find(|seat| members.contains_key(seat))
        .expect("a hand has members")
}
