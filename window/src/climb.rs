//! What stands in the lane at the right end of the order of hands while a next card can still come. The
//! climb goes from the owner's row to the one that the card which helps most would take them to. Where the
//! same card could give a rival a hand in a still higher row, the order is torn open from there down to
//! where the owner would be. The look of both is that of alternative T of `art/rounds/03-help`.

use std::f32::consts::{FRAC_PI_8, PI};

use bevy::math::vec2;
use bevy::prelude::*;
use poker_unfolded::OrderOfHands;
use poker_words::{Plate, Side};

use crate::art::{self, CORAL, GOLD, NAVY, PLATE, RIVALS, RIVALS_EDGE, WHITE};
use crate::named::Control;
use crate::outlined::{self, Paint, Rays};
use crate::paint::{Parent, at, centred, placed, set, shape};
use crate::panels::{NEXT_ROW, ROW, middle_of};

/// The middle of the lane, and the right end of the rows.
const LANE: f32 = 1856.0;
const ROWS_END: f32 = 1896.0;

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
        let row = |of| order.strongest_first.iter().position(|it| *it == of);
        let to = row(yours.makes)?;
        let but = yours.but.as_ref().and_then(|but| row(but.makes?));
        Some(Climb {
            from: row(order.current?)?,
            to,
            torn_from: but.filter(|it| *it < to),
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
        let half = 0.5 * vec2(720.0, ROW);
        let middle = vec2(ROWS_END - half.x, middle_of(self.to));
        let row = Rect::from_center_half_size(middle, half);
        outlined::dashes(parent, row, 3.0, GOLD).insert(Control(ROW_TO_REACH));
    }

    /// They grow and brighten from the owner's row up to the star.
    fn chevrons(&self, parent: &mut Parent) {
        const APART: f32 = 42.3;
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
        let (lowest, highest) = (middle_of(self.from) + 8.0, middle_of(self.to) + 51.0);
        let steps = ((lowest - highest - 1.0) / APART).ceil() as u8;
        for step in 0..=steps {
            let along = f32::from(step) / f32::from(steps);
            let point = vec2(LANE, lowest.lerp(highest, along));
            let corners = FIRST.iter().zip(LAST);
            let corners = corners.map(|(first, last)| point + first.lerp(last, along));
            let glows = art::over(PLATE, GOLD, 0.32_f32.lerp(1.0, along));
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
        let middle = vec2(LANE, middle_of(self.to));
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
const POINT: f32 = ROWS_END - 38.0;
/// How long the tear on the board is, which goes over three rows. One of another length has its outline
/// drawn out or pressed together, with more or fewer teeth.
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
const STRAIGHT: f32 = 98.0;
const CORNER: f32 = 14.0;
/// Down to here the spike beside that corner follows it.
const ROUND_TO: f32 = 26.0;

/// The order torn open from the upper row down to just above the lower one.
fn tear(parent: &mut Parent, upper: usize, lower: usize) {
    let top = middle_of(upper) - 0.5 * ROW;
    let rows = lower - upper;
    let long = NEXT_ROW * rows as f32 - ABOVE_THE_ROW;
    let drawn_out = long / DRAWN;
    let place = |right: f32, down: f32| vec2(POINT + right, top + down);

    let round = (0..=4_u8).map(|step| {
        let turned = f32::from(step) * FRAC_PI_8;
        let middle = place(ROWS_END - POINT - CORNER, CORNER);
        middle + CORNER * vec2(turned.sin(), -turned.cos())
    });
    let mut outline = vec![place(-60.0, 0.0)];
    outline.extend(round);
    outline.push(place(ROWS_END - POINT, drawn_out * STRAIGHT));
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

    let fill = [RIVALS[0], Color::srgb_u8(0xd8, 0x47, 0x3f)];
    let paint = Paint {
        fill,
        gradient: Rect::from_corners(place(-22.0, 0.0), place(0.0, long)),
        stroke: 4.0,
        edge: RIVALS_EDGE,
        rays: Rays::None,
        alpha: 1.0,
    };
    let (_, mut tear) = outlined::shape(parent, Vec2::ZERO, outline, &paint);
    tear.insert(Control(TEAR));

    let spikes = [
        vec![vec2(-50.0, 0.0), vec2(-30.0, 0.0), vec2(-10.0, 176.0)],
        vec![vec2(-16.0, 0.0), vec2(12.0, 0.0), vec2(0.0, 266.0)],
        vec![
            vec2(24.0, 0.0),
            vec2(34.0, 4.0),
            vec2(38.0, 14.0),
            vec2(38.0, 26.0),
            vec2(10.0, 186.0),
        ],
    ];
    let ground = art::mixed(fill[0], fill[1], 0.3);
    let faint = Paint {
        alpha: art::over(ground, WHITE, 0.22).alpha(),
        ..Paint::plain(WHITE)
    };
    for spike in spikes {
        let corners = spike.into_iter().map(|it| {
            // The corner of the row is as round in a tear of any length.
            let stretched = if it.y > ROUND_TO { drawn_out } else { 1.0 };
            place(it.x, stretched * it.y)
        });
        outlined::shape(parent, Vec2::ZERO, corners.collect(), &faint);
    }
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
fn tag(parent: &mut Parent, row: usize) {
    // In the first row it stands lower, clear of the heading.
    let above = if row == 0 { 14.0 } else { 22.0 };
    let top = middle_of(row) - 0.5 * ROW - above;
    let tag = centred(at(1162.0, top, 236.0, 42.0));
    parent
        .spawn((shape(tag, 21.0, CORAL, 0.0, CORAL), Control(TAG)))
        .with_children(|tag| placed(tag, set(24.0, 900, NAVY), "a rival, same card"));
}

/// What the tests call each part.
const CHEVRON: &str = "chevron";
const STAR: &str = "star";
const ROW_TO_REACH: &str = "row to reach";
const TEAR: &str = "tear in the order";
const TAG: &str = "tag of the tear";
