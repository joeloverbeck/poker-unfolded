//! One painted chip at any tilt: its face, the striped edge, an ink outline, light from the upper left and a
//! soft shadow, as `art/rounds/08-pot-and-movement` draws them. The graphics card draws it at the size of the
//! display, so that its face stays sharp. `chip.wgsl` is what it runs.
//!
//! Lengths around the pot and around every pan are quarters of a chip's width. The rim is at the height 0, with
//! its middle at the origin: x goes to the right, y up and z toward the owner.

use std::cmp::Ordering;
use std::f32::consts::{PI, TAU};

use bevy::asset::{load_internal_asset, uuid_handle};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use crate::paint::{Parent, at, covering};

const SHADER: Handle<Shader> = uuid_handle!("8b0f3a52-4d5e-4f0e-9f57-27a1c65b9d34");

pub fn add(app: &mut App) {
    load_internal_asset!(app, SHADER, "chip.wgsl", Shader::from_wgsl);
    app.add_plugins(UiMaterialPlugin::<Paint>::default());
}

// `chip.wgsl` has the thickness, the ways, the ink and the area too. They have to be the same there.

/// Half as wide as a chip, and half as thick.
pub const RADIUS: f32 = 2.0;
pub const HALF_THICK: f32 = 0.32;

/// How lengths around a pot or a pan are seen, on the still or on its painting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    /// The middle of its rim.
    pub middle: Vec2,
    /// How many pixels one length is.
    pub scale: f32,
    /// How far one length toward the owner goes down, and how far one length up goes up, in lengths.
    pub toward: f32,
    pub up: f32,
}

/// The way down the still for the tilt of a chip, which is seen from a little higher up than the pot, and the
/// way to the eye.
const DOWN: Vec3 = Vec3::new(0.0, -0.854, 0.52);
const TO_THE_EYE: Vec3 = Vec3::new(0.0, 0.52, 0.854);

/// How wide the ink outside its outline is, in its half widths.
const INK: f32 = 0.038;

/// How far the area in which it is drawn reaches from its middle, in its half widths. Its shadow has room there.
const DRAWN: f32 = 1.3;

/// How many pixels one length is for a chip [that moves](around_its_middle), before it is made as large as it is
/// seen.
pub const DRAWN_AT: f32 = 16.0;

/// Where a chip's middle is, and how it is turned from lying flat.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Chip {
    pub at: Vec3,
    pub turn: Quat,
}

impl Chip {
    /// Where its middle is.
    pub fn middle(&self, seen: &Seen) -> Vec2 {
        let Vec3 { x, y, z } = self.at;
        seen.middle + seen.scale * Vec2::new(x, seen.toward * z - seen.up * y)
    }

    /// The same chip around another pot, if it is seen here around this one. It stays in its place on the still,
    /// and about as high.
    pub fn seen_around(&self, this: &Seen, other: &Seen) -> Chip {
        let place = (self.middle(this) - other.middle) / other.scale;
        let height = self.at.y * this.scale / other.scale;
        let toward = (place.y + other.up * height) / other.toward;
        Chip {
            at: Vec3::new(place.x, height, toward),
            turn: self.turn,
        }
    }

    /// Whether the front of a pot leaves it uncovered.
    pub fn is_over_the_rim(&self) -> bool {
        self.at.y >= 0.25
    }

    /// Whether it is drawn after another one in the same pot, and so over it.
    pub fn is_drawn_over(&self, other: &Chip) -> bool {
        self.compare(other).is_gt()
    }

    /// The order in which the chips in a pot are drawn. Those that its front covers come first.
    pub fn compare(&self, other: &Chip) -> Ordering {
        let depth = |chip: &Chip| chip.at.y + 0.05 * chip.at.z;
        let first = self.is_over_the_rim().cmp(&other.is_over_the_rim());
        first.then(depth(self).total_cmp(&depth(other)))
    }

    /// Both sides are painted. This says whether the lower one shows.
    pub fn shows_its_back(&self) -> bool {
        (self.turn * Vec3::Y).dot(TO_THE_EYE) < 0.0
    }

    /// The ways on the side that shows: to its right, to its foot and out of it.
    fn ways(&self) -> [Vec3; 3] {
        let [right, down, up] = [Vec3::X, Vec3::Z, Vec3::Y].map(|it| self.turn * it);
        match self.shows_its_back() {
            true => [right, -down, -up],
            false => [right, down, up],
        }
    }

    /// How far its emblem is turned from upright, from half a turn to the left to half a turn to the right.
    pub fn leans(&self) -> f32 {
        let [right, down, _] = self.ways();
        let upright = down.x.atan2(right.x);
        let (sin, cos) = upright.sin_cos();
        let stands = (down * cos - right * sin).dot(DOWN) > 0.0;
        let leans = if stands { -upright } else { PI - upright };
        (leans + PI).rem_euclid(TAU) - PI
    }

    /// What it covers, without its shadow.
    pub fn reach(&self, seen: &Seen) -> Rect {
        let up = self.turn * Vec3::Y;
        let reach = |along: f32| {
            let flat = RADIUS * (1.0 - along * along).max(0.0).sqrt();
            seen.scale * (flat + HALF_THICK * along.abs() + INK * RADIUS)
        };
        let half = Vec2::new(reach(up.x), reach(up.dot(DOWN)));
        Rect::from_center_half_size(self.middle(seen), half)
    }
}

/// What the graphics card needs for one chip.
#[derive(Asset, AsBindGroup, Clone, TypePath)]
pub struct Paint {
    #[uniform(0)]
    look: Look,
    #[texture(1)]
    #[sampler(2)]
    face: Handle<Image>,
}

impl UiMaterial for Paint {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// The same as in `chip.wgsl`, which says what each is.
#[derive(Clone, PartialEq, ShaderType)]
pub struct Look {
    right: Vec3,
    down: Vec3,
    up: Vec3,
    opening: Vec4,
    buried: f32,
    shadow_alone: f32,
    there: f32,
}

/// The opening of a pot or a pan, in which the shadows of its chips fall: its middle and its half width and
/// height.
pub struct Opening {
    pub middle: Vec2,
    pub half: Vec2,
}

/// Where the shadow close under a chip falls.
#[derive(Clone, Copy)]
pub enum Under<'a> {
    /// In this opening of a pot or a pan, around which it is seen so.
    Opening(&'a Opening, &'a Seen),
    /// On the table.
    Table,
    /// Nowhere near it: it is in the air.
    Nothing,
}

impl Paint {
    /// How this chip looks, wherever its pot stands and however large that is. What lies over it takes so much
    /// of its light.
    pub fn of(chip: &Chip, face: Handle<Image>, buried: f32, under: Under) -> Paint {
        Self::looking(Look::of(chip, buried, under), face)
    }

    pub fn looking(look: Look, face: Handle<Image>) -> Paint {
        Paint { look, face }
    }

    pub fn looks(&self, look: &Look) -> bool {
        self.look == *look
    }

    /// How much can be seen of it, from 0 to 1.
    #[cfg(test)]
    pub fn there(&self) -> f32 {
        self.look.there
    }

    pub fn look_like(&mut self, look: Look) {
        self.look = look;
    }
}

impl Look {
    pub fn of(chip: &Chip, buried: f32, under: Under) -> Look {
        let [right, down, up] = chip.ways();
        let opening = match under {
            Under::Opening(opening, seen) => {
                let scale = RADIUS * seen.scale;
                let from_it = (opening.middle - chip.middle(seen)) / scale;
                from_it
                    .extend(opening.half.x / scale)
                    .extend(opening.half.y / scale)
            }
            Under::Table => Vec4::new(0.0, 0.0, 9.0, 9.0),
            Under::Nothing => Vec4::new(99.0, 99.0, 1.0, 1.0),
        };
        Look {
            right,
            down,
            up,
            opening,
            buried,
            shadow_alone: 0.0,
            there: 1.0,
        }
    }

    /// A soft shadow without the chip, as dark as this part of the one close under a chip.
    pub fn of_a_shadow(dark: f32) -> Look {
        Look {
            right: Vec3::X,
            down: Vec3::Z,
            up: Vec3::Y,
            opening: Vec4::new(0.0, 0.0, 9.0, 9.0),
            buried: 0.0,
            shadow_alone: dark,
            there: 1.0,
        }
    }

    /// The same when only so much of it can be seen, from 0 to 1.
    pub fn faint(self, there: f32) -> Look {
        Look { there, ..self }
    }
}

/// The node of a chip that moves, or of its shadow, with its middle where its parent begins.
pub fn around_its_middle() -> impl Bundle {
    let half = DRAWN * RADIUS * DRAWN_AT;
    (at(-half, -half, 2.0 * half, 2.0 * half), EXACTLY_THERE)
}

/// A chip at rest lies where it came to rest, between two pixels too.
const EXACTLY_THERE: LayoutConfig = LayoutConfig {
    use_rounding: false,
};

/// A chip at rest, which is as faint as what it lies in. `tossed` makes one faint that moves.
#[derive(Component)]
pub struct AtRest;

/// Draws this chip so opaque from now on, from 0 to 1.
pub fn fade(paints: &mut Assets<Paint>, chip: &MaterialNode<Paint>, there: f32) {
    if paints.get(&chip.0).is_some_and(|it| it.look.there != there)
        && let Some(mut paint) = paints.get_mut(&chip.0)
    {
        paint.look.there = there;
    }
}

/// Draws a chip where it lies, in a parent whose corner is at `from` on the still.
pub fn draw(parent: &mut Parent, from: Vec2, seen: &Seen, chip: &Chip, paint: &Handle<Paint>) {
    let reach = chip.reach(seen);
    let area = Rect::from_corners(reach.min - from, reach.max - from);
    let half = DRAWN * RADIUS * seen.scale;
    let corner = area.half_size() - half;
    parent
        .spawn((covering(area), *chip, EXACTLY_THERE, Pickable::IGNORE))
        .with_children(|it| {
            it.spawn((
                at(corner.x, corner.y, 2.0 * half, 2.0 * half),
                EXACTLY_THERE,
                MaterialNode(paint.clone()),
                AtRest,
                Pickable::IGNORE,
            ));
        });
}
