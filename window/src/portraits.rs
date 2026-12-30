//! The members' portraits: which picture stands where somebody sits, at the table, on the sheet and
//! in the hall.
//!
//! A program can bring along a picture for each face of a member. Where it brings none, their place is
//! plain and shows no face. Painted portraits use a 1200 × 1502 frame (adding 62 px of transparent
//! headroom above the earlier 1200 × 1440 frame). A portrait that is wider than that keeps the same
//! height and scale and reaches further to its declared [`Reach`] side.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use poker_unfolded::Seat;
use poker_words::YOU;
use running_evening::{Expression, Face};

use crate::art::Art;
use crate::paint::at;
use crate::play::Table;
use crate::talk::Talk;
use crate::tonight::{Expected, MEMBERS, Page};

/// The standard painted portrait canvas, in pixels.
const STANDARD_WIDTH: f32 = 1200.0;
const STANDARD_HEIGHT: f32 = 1502.0;

/// Extra transparent headroom at the top of a painted 1200 × 1502 portrait compared with the
/// earlier 1200 × 1440 frame, as a share of the drawn standard width.
const PAINTED_HEADROOM: f32 = (STANDARD_HEIGHT - 1440.0) / STANDARD_WIDTH;

/// Which side a portrait that is wider than the standard 1200 × 1502 frame reaches out to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reach {
    /// Keeps its left edge and reaches further right.
    #[default]
    Right,
    /// Keeps its right edge and begins further left.
    Left,
}

/// One picture of a member's face (WebP or PNG) and which side any extra width reaches out to.
#[derive(Clone, Copy)]
pub struct Portrait {
    pub bytes: &'static [u8],
    pub reach: Reach,
}

impl Portrait {
    pub const fn new(bytes: &'static [u8]) -> Self {
        Self {
            bytes,
            reach: Reach::Right,
        }
    }

    pub const fn reaching(bytes: &'static [u8], reach: Reach) -> Self {
        Self { bytes, reach }
    }
}

/// One member's pictures, each of them a WebP or PNG.
pub struct Portraits {
    pub at_ease: Portrait,
    pub thinking: Portrait,
    pub dozed_off: Portrait,
    /// The other expressions that they choose among for their lines. They have none but these and
    /// at ease.
    pub others: BTreeMap<Expression, Portrait>,
    /// A second picture for [`Expression::Sincere`], looking toward the table when the line is not
    /// said to the owner alone. Without it, the one sincere picture in `others` shows to everybody.
    pub sincere_toward_table: Option<Portrait>,
}

impl Portraits {
    /// The expressions that they choose among.
    pub(crate) fn expressions(&self) -> BTreeSet<Expression> {
        let others = self.others.keys().copied();
        others.chain([Expression::AtEase]).collect()
    }

    fn of(&self, face: Face, to_owner: bool) -> Portrait {
        match face {
            Face::With(Expression::Sincere) if !to_owner => self
                .sincere_toward_table
                .or_else(|| self.others.get(&Expression::Sincere).copied())
                .unwrap_or(self.at_ease),
            Face::With(expression) => self
                .others
                .get(&expression)
                .copied()
                .unwrap_or(self.at_ease),
            Face::Thinking => self.thinking,
            Face::DozedOff => self.dozed_off,
        }
    }
}

/// A portrait unpacked and ready to place on screen, keeping the scale of the standard 1200 × 1502
/// frame and reaching further to its side when the image is wider.
#[derive(Clone)]
pub struct Worn {
    pub image: Handle<Image>,
    size: UVec2,
    reach: Reach,
}

impl Worn {
    /// Places this portrait where a standard 1200 × 1502 portrait has its left edge at `left`, its
    /// top at `top` and its width `width`. A wider portrait keeps the same height and scale and
    /// reaches further to its [`Reach`] side.
    pub fn place(&self, left: f32, top: f32, width: f32) -> Node {
        let height = width * STANDARD_HEIGHT / STANDARD_WIDTH;
        let wide =
            width * (self.size.x as f32 * STANDARD_HEIGHT) / (self.size.y as f32 * STANDARD_WIDTH);
        let left = match self.reach {
            Reach::Right => left,
            Reach::Left => left - (wide - width),
        };
        at(left, top, wide, height)
    }

    /// Places this painted 1200 × 1502 portrait so that head, shoulders and lower edge keep the
    /// position of the earlier 1200 × 1440 frame at `(left, old_top, width)`.
    pub fn place_earlier(&self, left: f32, old_top: f32, width: f32) -> Node {
        self.place(left, old_top - width * PAINTED_HEADROOM, width)
    }
}

/// What whoever is at this place on show wears there. An empty place has no picture, and neither has a
/// member who brought none along. In the hall it is whoever comes tonight.
fn on_show(table: &Table, seat: Seat) -> Option<Portrait> {
    match table.hall() {
        Some(hall) => Some(hall.portraits(seat)?.at_ease),
        None => {
            let face = table.face(seat)?;
            let to_owner = table
                .unread()
                .filter(|line| line.by == seat)
                .is_some_and(|line| line.to.seats() == [YOU]);
            Some(table.portraits(seat)?.of(face, to_owner))
        }
    }
}

fn worn(art: &Art, seat: Seat, portrait: Portrait) -> Option<Worn> {
    let (image, size) = art.worn(seat, portrait.bytes)?;
    Some(Worn {
        image,
        size,
        reach: portrait.reach,
    })
}

/// The picture at this place on show.
pub fn portrait(table: &Table, art: &Art, seat: Seat) -> Option<Worn> {
    worn(art, seat, on_show(table, seat)?)
}

/// The picture of this member on the page of their seat in the hall, whether they come or not.
pub fn at_ease(art: &Art, seat: Seat, member: &Expected) -> Option<Worn> {
    worn(art, seat, member.portraits.as_ref()?.at_ease)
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
        if let Some(portrait) = on_show(&table, seat) {
            art.unpack(&mut images, seat, portrait.bytes);
        }
    }
    // Everybody who takes a seat stands on its page.
    if let Some(hall) = table.hall()
        && let Page::Of(seat, _) = hall.page
    {
        for theirs in hall.everybody(seat).iter().flat_map(|it| &it.portraits) {
            art.unpack(&mut images, seat, theirs.at_ease.bytes);
        }
    }
}
