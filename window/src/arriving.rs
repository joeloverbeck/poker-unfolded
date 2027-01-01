//! A member's frame on the wall of the hall lights up as they arrive. The light around it swells quickly, and its gold
//! line and the picture get brighter with it. Then it settles to how every frame looks whose member comes tonight.
//!
//! Whoever is there already when the owner comes, or when they are asked to come, lights nothing up. The owner writes
//! while the members arrive, so no key puts the light out, and nothing waits for it. A click does.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::prelude::*;
use bevy::window::RequestRedraw;
use poker_unfolded::Seat;
use running_evening::Arrival;

use crate::by_itself::Clock;
use crate::fading::There;
use crate::hall::TONIGHT;
use crate::moving::{in_and_out, ms, part, still_moves};
use crate::named::Control;
use crate::paint::{Parent, at, shape};
use crate::play::Table;

/// What shines on the portrait of whoever comes to this seat tonight, and is not seen at rest.
#[derive(Component)]
#[require(There(0.0))]
pub struct Light(Seat);

/// How far it reaches out around the frame, and how soft it ends.
const REACHES: f32 = 30.0;
const SOFT: f32 = 62.0;

/// The gold line at its brightest, and how much the light lies on the picture.
const BRIGHT: Color = Color::srgb_u8(0xff, 0xf6, 0xcf);
const ON_THE_PICTURE: f32 = 0.24;

/// Draws the light behind a frame that lies here.
pub fn around(parent: &mut Parent, seat: Seat, (x, y, width, height): (f32, f32, f32, f32)) {
    let light = ShadowStyle {
        color: TONIGHT.with_alpha(0.85),
        x_offset: px(0),
        y_offset: px(0),
        spread_radius: px(REACHES),
        blur_radius: px(SOFT),
    };
    let named = (Light(seat), Control("light"), Pickable::IGNORE);
    parent.spawn((at(x, y, width, height), BoxShadow(vec![light]), named));
}

/// Draws the light on a frame and its gold line, which is so wide and lies here.
pub fn on(
    parent: &mut Parent,
    seat: Seat,
    (x, y, width, height): (f32, f32, f32, f32),
    (stroke, radius): (f32, f32),
) {
    let fill = TONIGHT.with_alpha(ON_THE_PICTURE);
    parent
        .spawn(shape(
            at(x, y, width, height),
            radius,
            fill,
            stroke,
            BRIGHT,
        ))
        .insert((Light(seat), Control("light")));
}

const SWELLS: Duration = ms(250);
const SETTLES: Duration = ms(950);

/// How much is seen of it so long after the member has arrived.
fn there(time: Duration) -> f32 {
    match time.checked_sub(SWELLS) {
        None => in_and_out(part(time, SWELLS)),
        Some(settles) => 1.0 - in_and_out(part(settles, SETTLES)),
    }
}

/// Who came to each seat in the last picture, whether they were there, and since when if their frame is still lit.
#[derive(Resource, Default)]
pub struct Arriving(BTreeMap<Seat, (usize, bool, Option<Duration>)>);

impl Arriving {
    /// Has every frame look as it does at rest.
    pub fn finish(&mut self) {
        for (.., since) in self.0.values_mut() {
            *since = None;
        }
    }

    /// Every light that [still moves](still_moves) by now.
    pub fn moves(&self, now: Duration) -> impl Iterator<Item = (Duration, Duration)> {
        let lit = self.0.values().filter_map(|it| it.2);
        lit.filter_map(move |since| still_moves(since, SWELLS + SETTLES, now))
    }
}

/// Notes who has arrived, and draws every light as it is by now. Asks for the next picture while one is seen.
pub fn put(
    mut arriving: ResMut<Arriving>,
    (table, clock): (Res<Table>, Res<Clock>),
    mut lights: Query<(&Light, &mut There, &mut Visibility)>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let now = clock.now();
    let Some(hall) = table.hall() else {
        // What is still seen of the hall keeps its last picture.
        arriving.finish();
        return;
    };
    for (seat, _, arrival) in hall.members() {
        let (member, is_here) = (hall.tonight(seat), arrival == Arrival::Here);
        let since = match arriving.0.get(&seat) {
            Some((who, false, _)) if *who == member && is_here => Some(now),
            Some((who, true, since)) if *who == member && is_here => *since,
            _ => None,
        };
        arriving.0.insert(seat, (member, is_here, since));
    }
    for (light, mut seen, mut visible) in &mut lights {
        let since = arriving.0.get(&light.0).and_then(|it| it.2);
        let much = since.map_or(0.0, |since| there(now.saturating_sub(since)));
        seen.set_if_neq(There(much));
        visible.set_if_neq(match much > 0.0 {
            true => Visibility::Inherited,
            false => Visibility::Hidden,
        });
    }
    if arriving.moves(now).next().is_some() {
        redraw.write(RequestRedraw);
    }
}
