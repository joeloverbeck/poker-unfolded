//! The members' portraits: which one stands where somebody sits.
//!
//! A program can bring along a picture for each face of a member. Where it brings none, the one
//! drawn face of that place stands in, whatever they wear.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use poker_unfolded::Seat;
use running_evening::{Expression, Face};

use crate::art::Art;
use crate::play::Table;
use crate::tonight::MEMBERS;

const AT_EASE: Face = Face::With(Expression::AtEase);

/// One member's pictures, each of them a PNG.
pub struct Portraits {
    /// It stands for any face that has no picture here.
    pub at_ease: &'static [u8],
    pub thinking: &'static [u8],
    pub dozed_off: &'static [u8],
    /// The other faces that they choose among for their lines.
    pub others: BTreeMap<Expression, &'static [u8]>,
}

impl Portraits {
    /// The faces that they choose among.
    pub(crate) fn expressions(&self) -> BTreeSet<Expression> {
        let others = self.others.keys().copied();
        others.chain([Expression::AtEase]).collect()
    }

    fn of(&self, face: Face) -> &'static [u8] {
        match face {
            Face::With(expression) => self.others.get(&expression).unwrap_or(&self.at_ease),
            Face::Thinking => self.thinking,
            Face::DozedOff => self.dozed_off,
        }
    }
}

/// The picture of whoever sits here at the moment on show. An empty place has none.
pub fn at_the_table(table: &Table, art: &Art, seat: Seat) -> Option<Handle<Image>> {
    let face = table.face(seat)?;
    match table.portraits(seat) {
        Some(_) => art.worn(seat, face),
        None => art.stand_in(seat),
    }
}

/// The picture of a member in the hall, where everybody is at ease.
pub fn in_the_hall(brought: Option<&Portraits>, art: &Art, seat: Seat) -> Option<Handle<Image>> {
    match brought {
        Some(_) => art.worn(seat, AT_EASE),
        None => art.stand_in_for_the_hall(seat),
    }
}

/// Unpacks each picture before the first time that it is drawn. All of them together would take
/// the start of the window several seconds.
pub fn unpack(table: Res<Table>, mut art: ResMut<Art>, mut images: ResMut<Assets<Image>>) {
    if !table.is_changed() {
        return;
    }
    let mut unpack = |seat, brought: Option<&Portraits>, face: Option<Face>| {
        if let Some((portraits, face)) = brought.zip(face) {
            art.unpack(&mut images, (seat, face), portraits.of(face));
        }
    };
    match table.hall() {
        Some(hall) => {
            for (seat, member, _) in hall.members() {
                unpack(seat, member.portraits.as_ref(), Some(AT_EASE));
            }
        }
        None => {
            for seat in MEMBERS {
                unpack(seat, table.portraits(seat), table.face(seat));
            }
        }
    }
}
