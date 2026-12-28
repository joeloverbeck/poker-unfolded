//! Shapes that are drawn from an outline worked out while the program runs: the comic panels of Help, what
//! climbs in its order of hands, and the tear in that. The graphics card draws each at the size of the
//! display, so its edges are sharp there. `outlined.wgsl` is what it runs.

use bevy::asset::{load_internal_asset, uuid_handle};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use crate::paint::{Parent, at, covering};

const SHADER: Handle<Shader> = uuid_handle!("3f0f6a1e-7a55-4c0b-9a53-0c6d9f0e6b1d");

/// The most corners that a shape can have.
const MOST: usize = 64;

/// A stroke that would come out of a sharp corner further than so many times its half width is cut off there.
const MOST_OF_A_CORNER: f32 = 4.0;

pub fn add(app: &mut App) {
    load_internal_asset!(app, SHADER, "outlined.wgsl", Shader::from_wgsl);
    app.add_plugins(UiMaterialPlugin::<Outlined>::default());
}

/// What the graphics card needs for one shape.
#[derive(Asset, AsBindGroup, Clone, TypePath)]
pub struct Outlined {
    #[uniform(0)]
    shape: Shape,
}

impl UiMaterial for Outlined {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// The same as in `outlined.wgsl`, which says what each is.
#[derive(Clone, ShaderType)]
struct Shape {
    corners: [Vec4; MOST / 2],
    from_colour: Vec4,
    to_colour: Vec4,
    stroke_colour: Vec4,
    ray_colour: Vec4,
    gradient: Vec4,
    size: Vec2,
    rays_from: Vec2,
    stroke: f32,
    count: u32,
    rays: u32,
    alpha: f32,
    round: f32,
}

/// How a shape is painted.
#[derive(Clone, Copy)]
pub struct Paint {
    /// The colours at the ends of its gradient, and where those are.
    pub fill: [Color; 2],
    pub gradient: Rect,
    /// How wide the stroke along its outline is. Half of it lies on each side.
    pub stroke: f32,
    pub edge: Color,
    pub rays: Rays,
    pub alpha: f32,
}

#[derive(Clone, Copy)]
pub enum Rays {
    None,
    /// Spikes from all around towards this place.
    CloseIn(Vec2),
    /// Rays from this place upwards.
    Rise(Vec2),
}

impl Paint {
    /// One colour, without a stroke.
    pub fn plain(colour: Color) -> Self {
        Paint {
            fill: [colour; 2],
            gradient: Rect::from_corners(Vec2::ZERO, Vec2::ONE),
            stroke: 0.0,
            edge: colour,
            rays: Rays::None,
            alpha: 1.0,
        }
    }
}

/// The outline of a shape, corner after corner, on the still.
#[derive(Component, Clone)]
pub struct Outline(
    #[cfg_attr(
        not(any(test, feature = "undrawn")),
        expect(dead_code, reason = "only the tests read it")
    )]
    pub Vec<Vec2>,
);

/// The shape with this outline on the still, in a parent whose corner lies at `from`. What is spawned in it
/// has its places counted from the corner of the node, which comes back too.
pub fn shape<'a>(
    parent: &'a mut Parent,
    from: Vec2,
    outline: Vec<Vec2>,
    paint: &Paint,
) -> (Vec2, EntityCommands<'a>) {
    let corners = stroked(&outline, 0.5 * paint.stroke);
    assert!(corners.len() <= MOST, "{} corners", corners.len());
    // A little more than it, for the edges to end softly in.
    let least = corners.iter().copied().fold(outline[0], Vec2::min).floor() - 1.0;
    let most = corners.iter().copied().fold(outline[0], Vec2::max).ceil() + 1.0;
    let shape = Shape::packed(Rect::from_corners(least, most), &corners, paint);
    let size = most - least;
    let place = at(least.x - from.x, least.y - from.y, size.x, size.y);
    (least, drawn(parent, place, shape, Outline(outline)))
}

/// Dashes of this colour along the inside of a box whose corners are so round.
pub fn dashes<'a>(
    parent: &'a mut Parent,
    area: Rect,
    round: f32,
    stroke: f32,
    colour: Color,
) -> EntityCommands<'a> {
    let paint = Paint {
        stroke,
        ..Paint::plain(colour)
    };
    let shape = Shape {
        round,
        ..Shape::packed(area, &[], &paint)
    };
    let corners = [
        area.min,
        Vec2::new(area.max.x, area.min.y),
        area.max,
        Vec2::new(area.min.x, area.max.y),
    ];
    drawn(parent, covering(area), shape, Outline(corners.to_vec()))
}

impl Shape {
    /// The shape with these corners in a node over this area, both on the still. Without corners it is that of
    /// the dashes.
    fn packed(area: Rect, corners: &[Vec2], paint: &Paint) -> Shape {
        let mut packed = [Vec4::ZERO; MOST / 2];
        for (place, corner) in corners.iter().enumerate() {
            let corner = *corner - area.min;
            let two = &mut packed[place / 2];
            *two = match place % 2 {
                0 => corner.extend(0.0).extend(0.0),
                _ => two.truncate().truncate().extend(corner.x).extend(corner.y),
            };
        }
        let (rays, rays_from, ray_colour) = match paint.rays {
            Rays::None => (0, area.min, Vec4::ZERO),
            Rays::CloseIn(place) => (1, place, stored(Color::WHITE.with_alpha(0.1))),
            Rays::Rise(place) => (2, place, stored(crate::art::GOLD.with_alpha(0.2))),
        };
        let [first, last] = [paint.gradient.min, paint.gradient.max].map(|it| it - area.min);
        Shape {
            corners: packed,
            from_colour: stored(paint.fill[0]),
            to_colour: stored(paint.fill[1]),
            stroke_colour: stored(paint.edge),
            ray_colour,
            gradient: Vec4::new(first.x, first.y, last.x, last.y),
            size: area.size(),
            rays_from: rays_from - area.min,
            stroke: paint.stroke,
            count: corners.len() as u32,
            rays,
            alpha: paint.alpha,
            round: 0.0,
        }
    }
}

fn drawn<'a>(
    parent: &'a mut Parent,
    place: Node,
    shape: Shape,
    outline: Outline,
) -> EntityCommands<'a> {
    let mut drawn = parent.spawn((place, outline, Pickable::IGNORE));
    drawn.queue(move |mut it: EntityWorldMut| {
        let shape = it.world_scope(|world| {
            let mut shapes = world.resource_mut::<Assets<Outlined>>();
            shapes.add(Outlined { shape })
        });
        it.insert(MaterialNode(shape));
    });
    drawn
}

fn stored(colour: Color) -> Vec4 {
    colour.to_srgba().to_vec4()
}

/// The outline moved outwards by half a stroke, with sharp corners as far as they stay near it. The stroke
/// then lies along its inside.
fn stroked(outline: &[Vec2], half: f32) -> Vec<Vec2> {
    let mut corners: Vec<Vec2> = Vec::new();
    for corner in outline {
        if corners
            .last()
            .is_none_or(|last| last.distance(*corner) > 0.01)
        {
            corners.push(*corner);
        }
    }
    let count = corners.len();
    if half == 0.0 {
        return corners;
    }
    let next = |place: usize| corners[(place + 1) % count];
    let twice_the_area: f32 = (0..count).map(|it| corners[it].perp_dot(next(it))).sum();
    // On the still a height goes downwards, so an outline that goes around clockwise has a positive area.
    let outwards = half * twice_the_area.signum();
    let off = |place: usize| {
        let along = (next(place) - corners[place]).normalize();
        outwards * Vec2::new(along.y, -along.x)
    };
    let moved = (0..count).flat_map(|place| {
        let (before, after) = (off((place + count - 1) % count), off(place));
        let middle = 0.5 * (before + after);
        // How much further than half a stroke the corner comes out.
        let further = half * half / middle.length_squared().max(1.0e-6);
        match further.sqrt() <= MOST_OF_A_CORNER {
            true => vec![corners[place] + further * middle],
            false => vec![corners[place] + before, corners[place] + after],
        }
    });
    moved.collect()
}
