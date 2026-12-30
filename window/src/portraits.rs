//! The members' portraits: which picture stands where somebody sits, at the table, on the sheet and
//! in the hall.
//!
//! A program can bring along a picture for each face of a member. Where it brings none, their place is
//! plain and shows no face.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use poker_unfolded::Seat;
use running_evening::{Expression, Face};

use crate::art::Art;
use crate::play::Table;
use crate::talk::Talk;
use crate::tonight::{Expected, MEMBERS, Page};

/// One member's pictures, each of them a PNG.
pub struct Portraits {
    pub at_ease: &'static [u8],
    pub thinking: &'static [u8],
    pub dozed_off: &'static [u8],
    /// The other expressions that they choose among for their lines. They have none but these and
    /// at ease.
    pub others: BTreeMap<Expression, &'static [u8]>,
}

impl Portraits {
    /// The expressions that they choose among.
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

/// What whoever is at this place on show wears there. An empty place has no picture, and neither has a
/// member who brought none along. In the hall it is whoever comes tonight.
fn on_show(table: &Table, seat: Seat) -> Option<&'static [u8]> {
    match table.hall() {
        Some(hall) => Some(hall.portraits(seat)?.at_ease),
        None => {
            let face = table.face(seat)?;
            Some(table.portraits(seat)?.of(face))
        }
    }
}

/// The picture at this place on show.
pub fn portrait(table: &Table, art: &Art, seat: Seat) -> Option<Handle<Image>> {
    art.worn(seat, on_show(table, seat)?)
}

/// The picture of this member on the page of their seat in the hall, whether they come or not.
pub fn at_ease(art: &Art, seat: Seat, member: &Expected) -> Option<Handle<Image>> {
    art.worn(seat, member.portraits.as_ref()?.at_ease)
}

/// Unpacks each picture before the first time that it is drawn, which any change to the table or
/// the talk brings about. All of them together would hold up the start of the window.
pub fn unpack(
    table: Res<Table>,
    talk: Res<Talk>,
    mut art: ResMut<Art>,
    mut images: ResMut<Assets<Image>>,
) {
    if !table.is_changed() && !talk.is_changed() {
        return;
    }
    for seat in MEMBERS {
        if let Some(png) = on_show(&table, seat) {
            art.unpack(&mut images, seat, png);
        }
    }
    // Everybody who takes a seat stands on its page.
    if let Some(hall) = table.hall()
        && let Page::Of(seat, _) = hall.page
    {
        for theirs in hall.everybody(seat).iter().flat_map(|it| &it.portraits) {
            art.unpack(&mut images, seat, theirs.at_ease);
        }
    }
}
