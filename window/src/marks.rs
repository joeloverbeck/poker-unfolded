//! The signs of `art/rounds/07-warnings` in Help: the disc on a row of the order of hands whose kind of hand
//! could beat the owner and the one on a row that they would beat, the key that explains both, the veil over
//! a row that nobody can have, and the sign that joins two cards alike. Which row has which is said in
//! `words/`.

use std::f32::consts::TAU;

use bevy::math::vec2;
use bevy::prelude::*;
use poker_words::{RowMark, RowMarks};

use crate::art::{self, LILAC, NAVY, PAPER, WHITE};
use crate::named::Control;
use crate::outlined::{self, Paint};
use crate::paint::{Parent, covering, set, shape, words};
use crate::rows::{RIGHT, row};

/// How large a disc is on a row and in the key, and how far to the right of its row's edge its middle lies.
const ON_A_ROW: f32 = 25.0;
const IN_THE_KEY: f32 = 17.0;
const INSIDE: f32 = 2.0;

const COULD_BEAT: Color = Color::srgb_u8(0xe8, 0x4a, 0x3a);
const COULD_NOT_BEAT: Color = Color::srgb_u8(0x2f, 0x8f, 0x5b);
const VEIL: Color = Color::srgb_u8(0x1b, 0x20, 0x38);

/// What the tests call each of them.
pub const RED_DISC: &str = "disc of a hand that could beat you";
pub const GREEN_DISC: &str = "disc of a hand that you would beat";
pub const EQUALS: &str = "sign between two cards alike";
pub const FAINT: &str = "veil over a row";

/// The discs at the left end of the rows, the strongest hand on top. A row that says nothing of a rival's
/// cards has none.
pub fn discs(parent: &mut Parent, marks: &[RowMark]) {
    for (place, mark) in marks.iter().enumerate() {
        let row = row(place);
        let middle = vec2(row.min.x + INSIDE, row.center().y);
        match mark {
            RowMark::CouldBeat => red_disc(parent, middle, ON_A_ROW),
            RowMark::CouldNotBeat => green_disc(parent, middle, ON_A_ROW),
            RowMark::Plain | RowMark::Impossible => {}
        }
    }
}

/// What the two discs mean, beside the title of the order of hands, which ends here. After a fold the words
/// are longer, and get smaller together where they need to.
pub fn key(parent: &mut Parent, marks: &RowMarks, title_ends: f32) {
    const MIDDLE: f32 = 363.0;
    const TOP: f32 = 347.0;
    const BESIDE_A_DISC: f32 = 8.0;
    const APART: f32 = 31.0;
    const AFTER_THE_TITLE: f32 = 24.0;
    // It ends with the longest words that stood here on the boards.
    let end = RIGHT - 7.0;
    let full = set(26.0, 700, LILAC);
    let disc = 2.0 * IN_THE_KEY + BESIDE_A_DISC;
    let room = end - title_ends - AFTER_THE_TITLE - APART - 2.0 * disc;
    let (could_beat, could_not) = (marks.could_beat, marks.could_not_beat);
    let long = full.width_of(could_beat) + full.width_of(could_not);
    let smaller = (room / long).min(1.0);
    let set = full.scaled(smaller);
    // The line of smaller words is lower, so that all stand on one middle.
    let top = TOP + 0.5 * (full.size - set.size) * full.line / full.size;
    let from = end - set.width_of(could_not);
    words(parent, from, top, set, could_not);
    let middle = from - BESIDE_A_DISC - IN_THE_KEY;
    green_disc(parent, vec2(middle, MIDDLE), IN_THE_KEY);
    let from = middle - IN_THE_KEY - APART - set.width_of(could_beat);
    words(parent, from, top, set, could_beat);
    let middle = from - BESIDE_A_DISC - IN_THE_KEY;
    red_disc(parent, vec2(middle, MIDDLE), IN_THE_KEY);
}

/// Over the lettering of a row that has no plate.
pub fn veil(parent: &mut Parent, area: Rect) {
    // It is over pale lettering that its strength shows.
    let veil = art::over(WHITE, VEIL, 0.69);
    parent.spawn((
        covering(area),
        BackgroundColor(veil),
        Pickable::IGNORE,
        Control(FAINT),
    ));
}

/// Joins two cards alike, in the middle between them.
pub fn equals(parent: &mut Parent, middle: Vec2, scale: f32) {
    disc(parent, (PAPER, EQUALS), middle, scale * ON_A_ROW);
    for lies in [-5.5, 5.5] {
        let bar = [
            vec2(-10.0, -2.5),
            vec2(10.0, -2.5),
            vec2(10.0, 2.5),
            vec2(-10.0, 2.5),
        ];
        let bar = bar.map(|corner| corner + vec2(0.0, lies));
        sign(parent, NAVY, middle, scale, &bar);
    }
}

fn red_disc(parent: &mut Parent, middle: Vec2, radius: f32) {
    disc(parent, (COULD_BEAT, RED_DISC), middle, radius);
    // An exclamation mark, whose stroke is wider at its top.
    let top = (0..=8_u8).map(|step| 0.5 + f32::from(step) / 16.0);
    let foot = (0..=8_u8).map(|step| f32::from(step) / 16.0);
    let stroke = top.map(|turn| around(vec2(0.0, -10.0), 4.2, turn));
    let stroke = stroke.chain(foot.map(|turn| around(vec2(0.0, 2.0), 2.6, turn)));
    let dot = (0..16_u8).map(|step| around(vec2(0.0, 11.0), 3.8, f32::from(step) / 16.0));
    let scale = radius / ON_A_ROW;
    sign(parent, WHITE, middle, scale, &stroke.collect::<Vec<_>>());
    sign(parent, WHITE, middle, scale, &dot.collect::<Vec<_>>());
}

fn green_disc(parent: &mut Parent, middle: Vec2, radius: f32) {
    disc(parent, (COULD_NOT_BEAT, GREEN_DISC), middle, radius);
    let tick = [
        vec2(-12.4, 0.8),
        vec2(-8.2, -3.4),
        vec2(-3.2, 1.6),
        vec2(8.2, -9.8),
        vec2(12.4, -5.6),
        vec2(-3.2, 10.0),
    ];
    sign(parent, WHITE, middle, radius / ON_A_ROW, &tick);
}

/// The place on a circle after this part of a turn, which goes down from the right.
fn around(middle: Vec2, radius: f32, turn: f32) -> Vec2 {
    middle + radius * Vec2::from_angle(turn * TAU)
}

fn disc(parent: &mut Parent, (colour, name): (Color, &'static str), middle: Vec2, radius: f32) {
    let place = Rect::from_center_half_size(middle, Vec2::splat(radius));
    let edge = 3.0 * radius / ON_A_ROW;
    parent.spawn((
        shape(covering(place), radius, colour, edge, NAVY),
        Control(name),
    ));
}

/// A shape on a disc. Its corners are counted from the middle of one on a row.
fn sign(parent: &mut Parent, colour: Color, middle: Vec2, scale: f32, corners: &[Vec2]) {
    let corners = corners.iter().map(|corner| middle + scale * *corner);
    outlined::shape(parent, Vec2::ZERO, corners.collect(), &Paint::plain(colour));
}
