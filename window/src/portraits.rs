//! The members' portraits: which picture stands where somebody sits, at the table, on the sheet and
//! in the hall.
//!
//! A program can bring along a picture for each face of a member. Where it brings none, a drawn
//! face stands in, whatever they wear.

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

/// The face at this place on show, and the pictures that its member brought along, if they did. An
/// empty place has none.
fn on_show(table: &Table, seat: Seat) -> Option<(Face, Option<&Portraits>)> {
    match table.hall() {
        Some(hall) => Some((Face::AT_EASE, hall.portraits(seat))),
        None => Some((table.face(seat)?, table.portraits(seat))),
    }
}

/// The picture of whoever is at this place on show. An empty place has none. In the hall it is
/// whoever comes tonight.
pub fn portrait(table: &Table, art: &Art, seat: Seat) -> Option<Handle<Image>> {
    match on_show(table, seat)? {
        (face, Some(theirs)) => art.worn(seat, theirs.of(face)),
        (_, None) if table.hall().is_some() => art.stand_in_for_the_hall(seat),
        (_, None) => art.stand_in(seat),
    }
}

/// The picture of this member on the page of their seat in the hall, whether they come or not.
pub fn at_ease(art: &Art, seat: Seat, member: &Expected) -> Option<Handle<Image>> {
    match &member.portraits {
        Some(theirs) => art.worn(seat, theirs.at_ease),
        None => art.stand_in_for_the_hall(seat),
    }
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
        if let Some((face, Some(portraits))) = on_show(&table, seat) {
            art.unpack(&mut images, seat, portraits.of(face));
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
