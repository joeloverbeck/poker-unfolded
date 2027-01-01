//! How the members react, as `art/rounds/08-pot-and-movement` has it: a face changes with one quick bounce, and a
//! balloon grows out of the tip of its tail. The next words of a long line only fade in. The new face is there at
//! once, so two are never seen at the same time. What can be pressed on a balloon is there at once too.
//!
//! Everybody at the table and what they say are drawn afresh after every change. What counts here is which picture
//! each of them wore before the change, and what waited to be read there. Nothing waits for any of this, and it waits
//! for nothing that moves on the table. Any press finishes it, and nothing of it moves where the table is out of
//! reach.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::prelude::*;
use bevy::window::RequestRedraw;
use poker_unfolded::Seat;

use crate::by_itself::Clock;
use crate::fading::There;
use crate::moving::{in_and_out, ms, part};
use crate::play::{Shown, Table};

/// The portrait of whoever sits here at the table.
#[derive(Component)]
pub struct Portrayed {
    pub seat: Seat,
    /// What they stand on, from the middle of the picture.
    pub foot: Vec2,
}

/// Something that grows with the balloon out of the tip of its tail, which lies here, seen from the middle of this.
#[derive(Component, Clone, Copy)]
#[require(There(1.0))]
pub struct Grows(Vec2);

impl Grows {
    /// Whatever lies here grows out of this point.
    pub fn out_of(point: Vec2, area: Rect) -> Self {
        Grows(point - area.center())
    }
}

/// What a balloon says. It fades in where the balloon is there already.
#[derive(Component)]
#[require(There(1.0))]
pub struct Says;

/// How what waits to be read comes on show.
#[derive(Clone, Copy, PartialEq)]
enum Appears {
    /// The balloon grows.
    Grows,
    /// It said something else before.
    FadesIn,
}

/// What the members do just now.
#[derive(Resource, Default)]
pub struct Reacting {
    /// What everybody at the table wears, and since when if it still bounces.
    faces: BTreeMap<Seat, (Handle<Image>, Option<Duration>)>,
    /// What waited to be read in the last picture.
    shown: Option<Shown>,
    /// How that came, and since when, if it still moves.
    appeared: Option<(Appears, Duration)>,
}

const BOUNCES: Duration = ms(340);

/// How much wider a new face is at first, and how much lower.
const WIDER: f32 = 0.017;
const LOWER: f32 = 0.028;

/// How large a face is drawn that has been on show for so long.
fn bounced(time: Duration) -> Vec2 {
    let part = part(time, BOUNCES);
    if part >= 1.0 {
        return Vec2::ONE;
    }
    // Once down, once up, and it has all but come to rest.
    let swings = (-4.5 * part).exp() * (9.0 * part).cos();
    Vec2::new(1.0 + WIDER * swings, 1.0 - LOWER * swings)
}

const GROWS: Duration = ms(400);
const FADES_IN: Duration = ms(300);

/// How large a balloon is that has grown for so long, and how much of it is seen. It gets a little too large before it
/// comes to rest.
fn grown(time: Duration) -> (f32, f32) {
    let part = part(time, GROWS);
    let left = part - 1.0;
    let far = 1.0 + 2.35 * left.powi(3) + 1.35 * left.powi(2);
    (0.25_f32.lerp(1.0, far), (3.5 * part).min(1.0))
}

/// Draws something so large while this point, seen from its middle, stays where it is.
fn sized_from(point: Vec2, size: Vec2) -> UiTransform {
    let off = point * (1.0 - size);
    UiTransform {
        translation: Val2::px(off.x, off.y),
        scale: size,
        ..default()
    }
}

impl Reacting {
    /// Has everything come to rest.
    pub fn finish(&mut self) {
        for (_, since) in self.faces.values_mut() {
            *since = None;
        }
        self.appeared = None;
    }

    /// Notes what this member wears. It bounces if they wore something else before.
    fn note_face(&mut self, seat: Seat, picture: &Handle<Image>, now: Duration) {
        match self.faces.get(&seat) {
            Some((before, _)) if before == picture => {}
            before => {
                let since = before.map(|_| now);
                self.faces.insert(seat, (picture.clone(), since));
            }
        }
    }

    /// Notes what waits to be read. A line that stood whole on the sheet doesn't come again at the table.
    fn note_line(&mut self, shown: Option<Shown>, now: Duration) {
        let before = std::mem::replace(&mut self.shown, shown);
        if before == shown {
            return;
        }
        let appears = shown.and_then(|shown| match before.filter(|it| it.line == shown.line) {
            None => Some(Appears::Grows),
            Some(before) => before.balloon.map(|_| Appears::FadesIn),
        });
        self.appeared = appears.map(|it| (it, now));
    }

    /// How long ago what waits to be read appeared, if this is how.
    fn appeared(&self, how: Appears, now: Duration) -> Option<Duration> {
        let (_, since) = self.appeared.filter(|it| it.0 == how)?;
        Some(now.saturating_sub(since))
    }

    /// Everything that still moves by now, by how long it has moved and how long it still does.
    pub fn moves(&self, now: Duration) -> impl Iterator<Item = (Duration, Duration)> {
        let faces = self.faces.values();
        let faces = faces.filter_map(|(_, since)| Some(((*since)?, BOUNCES)));
        let balloon = self.appeared.map(|(how, since)| match how {
            Appears::Grows => (since, GROWS),
            Appears::FadesIn => (since, FADES_IN),
        });
        let moved = faces
            .chain(balloon)
            .map(move |(since, takes)| (now.saturating_sub(since), takes));
        let moves = moved.filter(|(moved, takes)| moved < takes);
        moves.map(|(moved, takes)| (moved, takes - moved))
    }
}

/// Draws each face and the balloon as they are by now, and asks for the next picture while one still moves.
pub fn put(
    mut reacting: ResMut<Reacting>,
    (table, clock): (Res<Table>, Res<Clock>),
    mut portraits: Query<(&Portrayed, &ImageNode, &mut UiTransform)>,
    mut balloon: Query<(&Grows, &mut UiTransform, &mut There), Without<Portrayed>>,
    mut words: Query<&mut There, (With<Says>, Without<Grows>)>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let now = clock.now();
    if table.at_the_sheet() {
        // The small picture there shows faces too. The table comes back with everybody as they are by then.
        reacting.faces.clear();
        reacting.note_line(table.shown(), now);
    } else if table.looking_back().is_none() {
        // At an earlier moment the faces are not those of now, and nothing that is said now is on show.
        let here = |seat: &Seat| portraits.iter().any(|(it, ..)| it.seat == *seat);
        reacting.faces.retain(|seat, _| here(seat));
        for (it, picture, _) in &portraits {
            reacting.note_face(it.seat, &picture.image, now);
        }
        reacting.note_line(table.shown(), now);
    }
    if table.frozen() || table.at_the_sheet() {
        reacting.finish();
    }
    for (it, _, mut at) in &mut portraits {
        let since = reacting.faces.get(&it.seat).and_then(|it| it.1);
        let size = since.map_or(Vec2::ONE, |since| bounced(now.saturating_sub(since)));
        at.set_if_neq(sized_from(it.foot, size));
    }
    let (large, seen) = reacting
        .appeared(Appears::Grows, now)
        .map_or((1.0, 1.0), grown);
    for (it, mut at, mut there) in &mut balloon {
        at.set_if_neq(sized_from(it.0, Vec2::splat(large)));
        there.set_if_neq(There(seen));
    }
    let fades_in = |time| in_and_out(part(time, FADES_IN));
    let seen = reacting
        .appeared(Appears::FadesIn, now)
        .map_or(1.0, fades_in);
    for mut there in &mut words {
        there.set_if_neq(There(seen));
    }
    if reacting.moves(now).next().is_some() {
        redraw.write(RequestRedraw);
    }
}
