//! One painted chip at any tilt: its face, the striped edge, an ink outline, light from the upper left and a
//! soft shadow, as `art/rounds/08-pot-and-movement` draws them. The graphics card draws it at the size of the
//! display, so that its face stays sharp. `chip.wgsl` is what it runs.
//!
//! Lengths around the pot and around every pan are quarters of a chip's width. The rim is at the height 0, with
//! its middle at the origin: x goes to the right, y up and z toward the owner.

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

/// Where a chip's middle is, and how it is turned from lying flat.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Chip {
    pub at: Vec3,
    pub turn: Quat,
}

impl Chip {
    /// Where its middle is.
    fn middle(&self, seen: &Seen) -> Vec2 {
        let Vec3 { x, y, z } = self.at;
        seen.middle + seen.scale * Vec2::new(x, seen.toward * z - seen.up * y)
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
#[derive(Clone, ShaderType)]
struct Look {
    right: Vec3,
    down: Vec3,
    up: Vec3,
    opening: Vec4,
    buried: f32,
}

/// The opening of a pot or a pan, in which the shadows of its chips fall: its middle and its half width and
/// height.
pub struct Opening {
    pub middle: Vec2,
    pub half: Vec2,
}

impl Paint {
    /// How this chip looks, wherever its pot stands and however large that is. What lies over it takes so much
    /// of its light, and its emblem comes to lie nearly upright: by so much it is turned from that.
    pub fn of(
        chip: &Chip,
        face: Handle<Image>,
        buried: f32,
        askew: f32,
        (opening, seen): (&Opening, &Seen),
    ) -> Paint {
        let [mut right, mut down, mut up] = [Vec3::X, Vec3::Z, Vec3::Y].map(|it| chip.turn * it);
        // Both sides are painted. This is the one that shows.
        if up.dot(TO_THE_EYE) < 0.0 {
            (down, up) = (-down, -up);
        }
        let turned = |by: f32| {
            let (sin, cos) = by.sin_cos();
            [right * cos + down * sin, down * cos - right * sin]
        };
        let upright = down.x.atan2(right.x);
        let stands = turned(upright)[1].dot(DOWN) > 0.0;
        let upright = if stands {
            upright
        } else {
            upright + std::f32::consts::PI
        };
        [right, down] = turned(upright + askew);
        let scale = RADIUS * seen.scale;
        let from_it = (opening.middle - chip.middle(seen)) / scale;
        let look = Look {
            right,
            down,
            up,
            opening: from_it
                .extend(opening.half.x / scale)
                .extend(opening.half.y / scale),
            buried,
        };
        Paint { look, face }
    }
}

/// Draws a chip where it lies, in a parent whose corner is at `from` on the still.
pub fn draw(parent: &mut Parent, from: Vec2, seen: &Seen, chip: &Chip, paint: &Handle<Paint>) {
    let reach = chip.reach(seen);
    let area = Rect::from_corners(reach.min - from, reach.max - from);
    let half = DRAWN * RADIUS * seen.scale;
    let corner = area.half_size() - half;
    parent
        .spawn((covering(area), *chip, Pickable::IGNORE))
        .with_children(|it| {
            it.spawn((
                at(corner.x, corner.y, 2.0 * half, 2.0 * half),
                MaterialNode(paint.clone()),
                Pickable::IGNORE,
            ));
        });
}
