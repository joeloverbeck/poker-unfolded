//! What stands in the lane at the right end of the order of hands while a next card can still come. The
//! climb goes from the owner's row to the one that the card which helps most would take them to. Where the
//! same card could give a rival a hand in a still higher row, the order is torn open from there down to
//! where the owner would be. Both are drawn as on alternative T of `art/rounds/03-help`, in the colours of
//! `art/rounds/05-overhaul`.

use std::f32::consts::{FRAC_PI_8, PI};

use bevy::math::vec2;
use bevy::prelude::*;
use poker_unfolded::OrderOfHands;
use poker_words::{Plate, Side};

use crate::art::{self, GOLD, NAVY, PLUM, PLUM_EDGE, PLUM_LINE, ROW, WHITE};
use crate::named::Control;
use crate::outlined::{self, Paint};
use crate::paint::{Parent, at, centred, placed, set};
use crate::pieces::{Piece, painted};
use crate::rows::{self, RivalsRow, row, row_of};

/// The middle of the lane.
const LANE: f32 = 1856.0;

/// The rows of the lane, counted from the strongest hand.
pub struct Climb {
    /// The owner's own, and the one that the card would take them to. It can be the same.
    from: usize,
    to: usize,
    /// The row of what the same card could give a rival, where that is above the one the owner reaches.
    torn_from: Option<usize>,
}

impl Climb {
    /// What the next card does by the panels on the right side.
    pub fn of(order: &OrderOfHands, right: &Side) -> Option<Climb> {
        let Side::NextCard(plates) = right else {
            return None;
        };
        let yours = plates.iter().find_map(|plate| match plate {
            Plate::Yours(example) => Some(example),
            Plate::Rival(_) | Plate::Plain(_) => None,
        })?;
        Some(Climb {
            from: row_of(order, order.current?),
            to: row_of(order, yours.makes),
            torn_from: match RivalsRow::beside(yours, order) {
                Some(RivalsRow::Higher(row)) => Some(row),
                Some(RivalsRow::Same(_)) | None => None,
            },
        })
    }

    /// Over the rows, and under the owner's tag on them.
    pub fn draw(&self, parent: &mut Parent) {
        if self.to < self.from {
            self.dashes(parent);
            self.chevrons(parent);
            self.star(parent);
        }
        if let Some(row) = self.torn_from {
            tear(parent, row, self.to);
            tag(parent, row);
        }
    }

    fn dashes(&self, parent: &mut Parent) {
        outlined::dashes(parent, row(self.to).inflate(-6.0), rows::ROUND, 3.0, GOLD)
            .insert(Control(ROW_TO_REACH));
    }

    /// They grow and brighten from the owner's row up to the star.
    fn chevrons(&self, parent: &mut Parent) {
        const APART: f32 = 40.3;
        const FIRST: [Vec2; 6] = [
            vec2(-15.0, 13.0),
            vec2(0.0, 0.0),
            vec2(15.0, 13.0),
            vec2(15.0, 24.0),
            vec2(0.0, 11.0),
            vec2(-15.0, 24.0),
        ];
        const LAST: [Vec2; 6] = [
            vec2(-30.0, 22.0),
            vec2(0.0, 0.0),
            vec2(30.0, 22.0),
            vec2(30.0, 42.0),
            vec2(0.0, 20.0),
            vec2(-30.0, 42.0),
        ];
        let [lowest, highest] = [self.from, self.to].map(|it| row(it).center().y);
        let (lowest, highest) = (lowest + 8.0, highest + 51.0);
        let steps = ((lowest - highest - 1.0) / APART).ceil() as u8;
        for step in 0..=steps {
            let along = f32::from(step) / f32::from(steps);
            let point = vec2(LANE, lowest.lerp(highest, along));
            let corners = FIRST.iter().zip(LAST);
            let corners = corners.map(|(first, last)| point + first.lerp(last, along));
            let glows = art::over(ROW, GOLD, 0.32_f32.lerp(1.0, along));
            let paint = Paint {
                alpha: glows.alpha(),
                ..Paint::plain(GOLD)
            };
            let (_, mut chevron) = outlined::shape(parent, Vec2::ZERO, corners.collect(), &paint);
            chevron.insert(Control(CHEVRON));
        }
    }

    fn star(&self, parent: &mut Parent) {
        const POINTS: u16 = 12;
        const ARROW: [Vec2; 7] = [
            vec2(0.0, -23.0),
            vec2(22.0, 1.0),
            vec2(9.0, 1.0),
            vec2(9.0, 21.0),
            vec2(-9.0, 21.0),
            vec2(-9.0, 1.0),
            vec2(-22.0, 1.0),
        ];
        let middle = vec2(LANE, row(self.to).center().y);
        let corners = (0..2 * POINTS).map(|place| {
            let far = if place % 2 == 0 { 49.0 } else { 34.0 };
            let turned = f32::from(place) * PI / f32::from(POINTS);
            middle + far * vec2(turned.sin(), -turned.cos())
        });
        let paint = Paint {
            stroke: 4.0,
            edge: NAVY,
            ..Paint::plain(GOLD)
        };
        let (_, mut star) = outlined::shape(parent, Vec2::ZERO, corners.collect(), &paint);
        star.insert(Control(STAR));
        let arrow = ARROW.map(|corner| middle + corner).to_vec();
        outlined::shape(parent, Vec2::ZERO, arrow, &Paint::plain(NAVY));
    }
}

// ---- The tear ----

/// How far above the row that the owner would reach the tear ends.
const ABOVE_THE_ROW: f32 = 6.0;
/// The place across the rows where it ends.
const POINT: f32 = rows::RIGHT - 38.0;
/// How long the tear is that these corners are of. One of another length has its outline drawn out or
/// pressed together, with more or fewer teeth.
const DRAWN: f32 = 312.0;

/// The teeth of its left edge, from the first to the last: how far down each has its tip, and how far to the
/// left of the point. Then the same of the notches after them.
const LEFT_TIPS: [Vec2; 5] = [
    vec2(28.0, 66.0),
    vec2(76.0, 62.0),
    vec2(138.0, 48.0),
    vec2(198.0, 32.0),
    vec2(254.0, 16.0),
];
const LEFT_NOTCHES: [Vec2; 5] = [
    vec2(38.0, 48.0),
    vec2(88.0, 38.0),
    vec2(148.0, 26.0),
    vec2(206.0, 12.0),
    vec2(260.0, 2.0),
];
/// A tooth of that edge stands out at least so far beyond the notch before it, in a tear as long as drawn.
const STANDS_OUT: f32 = 4.0;
/// The teeth to the right of the point, where a notch comes before each tip.
const RIGHT_NOTCHES: [Vec2; 3] = [vec2(120.0, 26.0), vec2(182.0, 22.0), vec2(240.0, 14.0)];
const RIGHT_TIPS: [Vec2; 3] = [vec2(130.0, 38.0), vec2(192.0, 32.0), vec2(248.0, 22.0)];
/// Down to here its right edge is that of the row, whose corner is round.
const STRAIGHT: f32 = 89.0;

/// The order torn open from the upper row down to just above the lower one.
fn tear(parent: &mut Parent, upper: usize, lower: usize) {
    let top = row(upper).min.y;
    let rows = lower - upper;
    let long = rows::NEXT * rows as f32 - ABOVE_THE_ROW;
    let drawn_out = long / DRAWN;
    let place = |right: f32, down: f32| vec2(POINT + right, top + down);

    let round = (0..=4_u8).map(|step| {
        let turned = f32::from(step) * FRAC_PI_8;
        let middle = place(rows::RIGHT - POINT - rows::ROUND, rows::ROUND);
        middle + rows::ROUND * vec2(turned.sin(), -turned.cos())
    });
    let mut outline = vec![place(-60.0, 0.0)];
    outline.extend(round);
    outline.push(place(rows::RIGHT - POINT, drawn_out * STRAIGHT));
    let right = teeth(&RIGHT_NOTCHES, &RIGHT_TIPS, rows.max(2), drawn_out);
    outline.extend(right.into_iter().flatten().map(|it| place(it.y, it.x)));
    outline.push(place(0.0, long));
    let mut left = teeth(&LEFT_TIPS, &LEFT_NOTCHES, (2 * rows - 1).max(3), drawn_out);
    // Where fewer teeth take all of the width, each still has to stand out.
    for tooth in 1..left.len() {
        let below = left[tooth][0].y - STANDS_OUT / drawn_out;
        let notch = &mut left[tooth - 1][1];
        notch.y = notch.y.min(below);
    }
    let left = left.into_iter().flatten().rev();
    outline.extend(left.map(|it| place(-it.y, it.x)));

    let paint = Paint {
        stroke: 3.0,
        edge: PLUM_EDGE,
        line: (3.0, PLUM_LINE),
        ..Paint::plain(PLUM)
    };
    let (_, mut tear) = outlined::shape(parent, Vec2::ZERO, outline, &paint);
    tear.insert(Control(TEAR));
}

/// Two teeth or more from the top of a tear down, each with a corner of the first kind and one of the second.
/// They are as deep as they are drawn, however far the tear is drawn out.
fn teeth(first: &[Vec2], second: &[Vec2], count: usize, drawn_out: f32) -> Vec<[Vec2; 2]> {
    let teeth = (0..count).map(|tooth| {
        let along = tooth as f32 / (count - 1) as f32;
        let [one, other] = [first, second].map(|all| {
            let along = along * (all.len() - 1) as f32;
            let before = (along as usize).min(all.len() - 2);
            all[before].lerp(all[before + 1], along - before as f32)
        });
        let down = drawn_out * one.x;
        [vec2(down, one.y), vec2(down + other.x - one.x, other.y)]
    });
    teeth.collect()
}

/// Says whose hand stands where the tear begins. It is in the place of the owner's own tag, but goes on
/// further to the left, so that it covers no name.
fn tag(parent: &mut Parent, from: usize) {
    // In the first row it stands lower, clear of the heading.
    let above = if from == 0 { 14.0 } else { 22.0 };
    let top = row(from).min.y - above;
    let tag = centred(at(1162.0, top, 240.0, 41.0));
    parent
        .spawn((tag, painted(Piece::PlumTag), Control(TAG)))
        .with_children(|tag| placed(tag, set(25.0, 700, WHITE), "a rival, same card"));
}

/// What the tests call each part.
const CHEVRON: &str = "chevron";
const STAR: &str = "star";
const ROW_TO_REACH: &str = "row to reach";
const TEAR: &str = "tear in the order";
const TAG: &str = "tag of the tear";
