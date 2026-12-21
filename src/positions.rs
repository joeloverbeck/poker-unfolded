use std::collections::BTreeMap;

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

    /// The hand after this one, between the members who are still at the table.
    pub(crate) fn next(self, members: &BTreeMap<Seat, Member>) -> Self {
        Positions {
            button: self.small_blind,
            small_blind: self.big_blind,
            big_blind: next_member(self.big_blind, members),
        }
    }
}

fn next_member(after: Seat, members: &BTreeMap<Seat, Member>) -> Seat {
    after
        .clockwise()
        .into_iter()
        .find(|seat| members.contains_key(seat))
        .expect("a hand has members")
}
