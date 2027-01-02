//! A member's frame on the wall of the hall lights up as they arrive. The light around it swells quickly, and its gold
//! line, its wood and the picture in it get brighter with it. Then it settles to how every frame looks whose member
//! comes tonight.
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
use crate::hall::{BEHIND_A_PORTRAIT, TONIGHT};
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

/// The gold line at its brightest.
const BRIGHT: Color = Color::srgb_u8(0xff, 0xf6, 0xcf);

/// What gets brighter in the light, of whoever comes to this seat tonight: the paint of their frame and their picture,
/// and the colour behind them.
#[derive(Component)]
pub struct Painting(pub Seat);

/// How much more light there is on that at its brightest. It is the warm light of a lamp.
const MORE_LIGHT: Vec3 = Vec3::new(0.62, 0.5, 0.26);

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

/// Draws the light on the gold line that lies here, which is so wide and has such corners.
pub fn on_the_line(parent: &mut Parent, seat: Seat, line: Node, (stroke, radius): (f32, f32)) {
    parent
        .spawn(shape(line, radius, Color::NONE, stroke, BRIGHT))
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

/// Who comes to each seat, as the last picture had it.
#[derive(Resource, Default)]
pub struct Arriving(BTreeMap<Seat, Comes>);

struct Comes {
    member: usize,
    is_here: bool,
    /// Since when their frame is lit, if it still is.
    lit: Option<Duration>,
}

impl Arriving {
    /// A click may end this light in the same picture that another one begins.
    pub fn still_lit(&self, seat: Seat, now: Duration) -> bool {
        self.0
            .get(&seat)
            .and_then(|it| it.lit)
            .is_some_and(|since| still_moves(since, SWELLS + SETTLES, now).is_some())
    }

    /// Has every frame look as it does at rest.
    pub fn finish(&mut self) {
        for it in self.0.values_mut() {
            it.lit = None;
        }
    }

    /// Every light that [still moves](still_moves) by now.
    pub fn moves(&self, now: Duration) -> impl Iterator<Item = (Duration, Duration)> {
        let lit = self.0.values().filter_map(|it| it.lit);
        lit.filter_map(move |since| still_moves(since, SWELLS + SETTLES, now))
    }
}

/// Notes who has arrived, and draws every light as it is by now. Asks for the next picture while one is seen.
pub fn put(
    mut arriving: ResMut<Arriving>,
    (table, clock): (Res<Table>, Res<Clock>),
    mut lights: Query<(&Light, &mut There, &mut Visibility)>,
    mut paintings: Query<(&Painting, AnyOf<(&mut ImageNode, &mut BackgroundColor)>)>,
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
        let before = arriving.0.get(&seat).filter(|it| it.member == member);
        let lit = match before {
            Some(before) if is_here && !before.is_here => Some(now),
            Some(before) if is_here => before.lit,
            _ => None,
        };
        let comes = Comes {
            member,
            is_here,
            lit,
        };
        arriving.0.insert(seat, comes);
    }
    let lit = |seat: Seat| {
        let since = arriving.0.get(&seat).and_then(|it| it.lit);
        since.map_or(0.0, |since| there(now.saturating_sub(since)))
    };
    for (light, mut seen, mut visible) in &mut lights {
        let lit = lit(light.0);
        seen.set_if_neq(There(lit));
        visible.set_if_neq(match lit > 0.0 {
            true => Visibility::Inherited,
            false => Visibility::Hidden,
        });
    }
    for (painting, (image, behind)) in &mut paintings {
        let light = Vec3::ONE + lit(painting.0) * MORE_LIGHT;
        let in_the_light = |colour: Color| {
            let colour = colour.to_linear();
            Color::linear_rgb(
                colour.red * light.x,
                colour.green * light.y,
                colour.blue * light.z,
            )
        };
        if let Some(mut image) = image {
            let colour = in_the_light(Color::WHITE);
            if image.color != colour {
                image.color = colour;
            }
        } else if let Some(mut behind) = behind {
            behind.set_if_neq(BackgroundColor(in_the_light(BEHIND_A_PORTRAIT)));
        }
    }
    if arriving.moves(now).next().is_some() {
        redraw.write(RequestRedraw);
    }
}
