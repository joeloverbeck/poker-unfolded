//! The painted boards of `art/rounds/05-overhaul`: every plate, label, button, field and panel in
//! the look of that round. One piece fits a box of any size. Its corners keep their shape, its sides
//! grow in one direction and its middle in both, as the page of the round measures them.
//!
//! [`painted`] says which piece a box is. Once the box is laid out, [`fit`] cuts the piece to its
//! size. The engine draws all nine parts of it as one shape, so nothing shows where they meet.
//!
//! [`Sign`] is what stands over the table or over the sheet between hands, which isn't painted yet.

use bevy::asset::AssetEventSystems;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::sprite::{BorderRect, SliceScaleMode, TextureSlicer};
use bevy::ui::{AccessibilityUiSystems, UiSystems};

use crate::art::{self, LILAC, NAVY, ON_CLOSED, ON_PAPER, WHITE};
use crate::paint::{Parent, Type, at, centred, heading, placed, set, shape};
use crate::play::Table;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Piece {
    Sheet,
    Plate,
    /// The owner's, with a gold line.
    YourPlate,
    /// Light paper, for what is said.
    Paper,
    ClosedButton,
    CoralButton,
    CreamButton,
    PlumButton,
    WideCoral,
    WideCream,
    BlueTag,
    GoldTag,
    GreenTag,
    PlumTag,
}

/// What a piece is cut from.
struct Painting {
    picture: &'static [u8],
    /// How far its corners reach in from the left and the right, and from above and below, in its
    /// own pixels.
    corners: Vec2,
    /// How large it is drawn on the still where nothing else is said. A piece whose ends are half
    /// circles has no scale of its own: it is drawn as high as its box, so that they stay round.
    scale: Option<f32>,
    tint: Option<Tint>,
}

/// Another shade for a painted colour, and for all that is as light. What is darker, such as the
/// wooden frame, keeps more of its own the darker it is.
#[derive(Clone, Copy)]
struct Tint {
    from: [u8; 3],
    to: [u8; 3],
}

/// As painted, coral and gold look nearly the same to somebody who is weak at red and green. These
/// shades are further apart.
const CORAL: Tint = Tint {
    from: [0xf8, 0x6e, 0x5d],
    to: [0xe0, 0x4a, 0x3a],
};
const GOLD: Tint = Tint {
    from: [0xd9, 0xa6, 0x4f],
    to: [0xff, 0xdc, 0x70],
};
/// The gold line on the owner's plate, which is painted a little lighter than the labels.
const GOLD_LINE: Tint = Tint {
    from: [0xdc, 0xae, 0x4a],
    ..GOLD
};

macro_rules! painting {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../art/rounds/05-overhaul/elements/ui/",
            $name,
            ".png"
        ))
    };
}

impl Piece {
    fn painting(self) -> Painting {
        let sheet = |picture| Painting {
            picture,
            corners: Vec2::new(160.0, 160.0),
            scale: Some(0.5),
            tint: None,
        };
        let plate = |picture, tint| Painting {
            picture,
            corners: Vec2::new(76.0, 50.0),
            scale: None,
            tint,
        };
        let button = |picture, tint| Painting {
            picture,
            corners: Vec2::new(70.0, 70.0),
            scale: Some(0.6),
            tint,
        };
        let wide = |picture, tint| Painting {
            picture,
            corners: Vec2::new(74.0, 70.0),
            scale: Some(0.6),
            tint,
        };
        let tag = |picture, tint| Painting {
            picture,
            corners: Vec2::new(46.0, 40.0),
            scale: None,
            tint,
        };
        match self {
            Piece::Sheet => sheet(painting!("sheet")),
            Piece::Plate => plate(painting!("plate"), None),
            Piece::YourPlate => plate(painting!("plate-yours"), Some(GOLD_LINE)),
            Piece::Paper => button(painting!("paper"), None),
            Piece::ClosedButton => button(painting!("button-closed"), None),
            Piece::CoralButton => button(painting!("button-coral"), Some(CORAL)),
            Piece::CreamButton => button(painting!("button-cream"), None),
            Piece::PlumButton => button(painting!("button-plum"), None),
            Piece::WideCoral => wide(painting!("wide-coral"), Some(CORAL)),
            Piece::WideCream => wide(painting!("wide-cream"), None),
            Piece::BlueTag => tag(painting!("tag-blue"), None),
            Piece::GoldTag => tag(painting!("tag-gold"), Some(GOLD)),
            Piece::GreenTag => tag(painting!("tag-green"), None),
            Piece::PlumTag => tag(painting!("tag-plum"), None),
        }
    }

    /// The colour of the words on it.
    pub fn ink(self) -> Color {
        match self {
            Piece::Paper => ON_PAPER,
            Piece::ClosedButton => ON_CLOSED,
            Piece::CreamButton | Piece::WideCream | Piece::GoldTag => NAVY,
            _ => WHITE,
        }
    }
}

/// The piece that a box is, and how large it is drawn on the still.
#[derive(Component, Clone, Copy, Debug)]
pub struct Painted {
    pub piece: Piece,
    scale: Option<f32>,
}

/// Makes a box this piece.
pub fn painted(piece: Piece) -> impl Bundle {
    drawn(piece, piece.painting().scale)
}

/// The same with its corners and its frame drawn at this scale.
pub fn painted_at(piece: Piece, scale: f32) -> impl Bundle {
    drawn(piece, Some(scale))
}

fn drawn(piece: Piece, scale: Option<f32>) -> impl Bundle {
    let image = ImageNode {
        // Until it is laid out it shows nothing, and the picture never says how large the box is.
        image_mode: NodeImageMode::Stretch,
        ..default()
    };
    (Painted { piece, scale }, image, Pickable::IGNORE)
}

/// A label with a few words in the middle of it.
pub fn tag<'a>(
    parent: &'a mut Parent,
    piece: Piece,
    (x, y, width, height): (f32, f32, f32, f32),
    words: &str,
) -> EntityCommands<'a> {
    let mut tag = parent.spawn((centred(at(x, y, width, height)), painted(piece)));
    tag.with_children(|tag| placed(tag, set(27.0, 700, piece.ink()), words));
    tag
}

/// What stands over everything else, such as the question before the evening ends. The table and the
/// sheet between hands each have it in their own look.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    Painted,
    Flat,
}

impl Sign {
    pub fn over(table: &Table) -> Self {
        match table.at_the_sheet() {
            true => Sign::Flat,
            false => Sign::Painted,
        }
    }

    /// Its board.
    pub fn board<'a>(self, parent: &'a mut Parent, node: Node) -> EntityCommands<'a> {
        match self {
            Sign::Painted => parent.spawn((node, painted_at(Piece::Sheet, 0.6))),
            Sign::Flat => parent.spawn(shape(node, 40.0, NAVY, 3.0, WHITE)),
        }
    }

    /// How its title is set.
    pub fn title(self, size: f32, words: &str) -> Type {
        match self {
            Sign::Painted => heading(1.1 * size, WHITE, words),
            Sign::Flat => set(size, 900, WHITE),
        }
    }

    /// The colour of what else is read on it.
    pub fn ink(self) -> Color {
        match self {
            Sign::Painted => WHITE,
            Sign::Flat => LILAC,
        }
    }

    /// A button on it: coral for what the sign asks about, and light for the other way.
    pub fn button<'a>(
        self,
        sign: &'a mut Parent,
        node: Node,
        is_coral: bool,
        size: f32,
        words: &str,
    ) -> EntityCommands<'a> {
        let node = centred(node);
        let (fill, piece) = match is_coral {
            true => (art::CORAL, Piece::WideCoral),
            false => (WHITE, Piece::WideCream),
        };
        let mut button = match self {
            Sign::Painted => sign.spawn((node, painted(piece))),
            Sign::Flat => sign.spawn(shape(node, 30.0, fill, 4.0, WHITE)),
        };
        button.with_children(|it| placed(it, set(size, 900, piece.ink()), words));
        button
    }
}

/// The pieces that have been shown so far: each as it is painted, and the pictures cut from it.
#[derive(Resource, Default)]
struct Pieces {
    whole: HashMap<Piece, Whole>,
    cut: HashMap<(Piece, UVec2), Handle<Image>>,
}

struct Whole {
    image: Image,
    /// The part between its corners.
    middle: Vec2,
}

pub fn add(app: &mut App) {
    app.init_resource::<Pieces>();
    app.add_systems(
        PostUpdate,
        fit.after(UiSystems::Layout)
            .before(AccessibilityUiSystems)
            .before(AssetEventSystems),
    );
}

/// The least that is left of the middle of a piece, in its own pixels.
const LEAST: f32 = 4.0;

/// Cuts each box's piece to the size that the box now has on the still. The engine draws its corners
/// larger or smaller with everything else in the window.
fn fit(
    mut pieces: ResMut<Pieces>,
    mut images: ResMut<Assets<Image>>,
    mut boxes: Query<(&Painted, &ComputedNode, &mut ImageNode), Changed<ComputedNode>>,
) {
    let Pieces { whole, cut } = &mut *pieces;
    for (painted, node, mut shown) in &mut boxes {
        if node.is_empty() {
            continue;
        }
        let Painted { piece, scale } = *painted;
        let painting = piece.painting();
        let whole = whole.entry(piece).or_insert_with(|| unpack(&painting));
        // As the engine measures it for this: on the still, however large the window is.
        let size = node.size() * node.inverse_scale_factor();
        let as_high = size.y / (whole.middle.y + 2.0 * painting.corners.y);
        let wanted = scale.unwrap_or(as_high);
        // As much of the middle as the box has room for, but for what it takes to fill it.
        let room = size / wanted - 2.0 * painting.corners;
        let kept = Vec2::new(kept(whole.middle.x, room.x), kept(whole.middle.y, room.y));
        let image = cut
            .entry((piece, kept.as_uvec2()))
            .or_insert_with(|| {
                let mut image = without(&whole.image, painting.corners, kept);
                art::add_smaller_copies(&mut image);
                images.add(image)
            })
            .clone();
        let whole_of_it = 2.0 * painting.corners + kept;
        let fits = (size / whole_of_it).min_element().min(wanted);
        let slicer = TextureSlicer {
            border: BorderRect {
                min_inset: painting.corners,
                max_inset: painting.corners,
            },
            center_scale_mode: SliceScaleMode::Stretch,
            sides_scale_mode: SliceScaleMode::Stretch,
            max_corner_scale: clear_of_the_middles(
                fits,
                painting.corners / node.inverse_scale_factor(),
            ),
        };
        *shown = ImageNode {
            image,
            image_mode: NodeImageMode::Sliced(slicer),
            // The padding of the box is a part of the board.
            visual_box: VisualBox::BorderBox,
            ..default()
        };
    }
}

/// How much of a middle to keep where there is room for so much: all of it, half, a quarter and so
/// on. So it never has to be squeezed, and is stretched as little as can be. A piece that is drawn as
/// high as its box has exactly the room, but for what is lost in reckoning it.
fn kept(middle: f32, room: f32) -> f32 {
    let mut kept = middle;
    while kept > room + 0.1 && (0.5 * kept).floor() >= LEAST {
        kept = (0.5 * kept).floor();
    }
    kept
}

/// A scale at which no corner, so large in the window's pixels, ends in the middle of one. The engine
/// would draw that pixel from the far end of the part beside it.
fn clear_of_the_middles(mut scale: f32, corners: Vec2) -> f32 {
    let ends_in_a_middle = |scale: f32| {
        let ends = (corners * scale).fract() - 0.5;
        ends.abs().min_element() < 0.02
    };
    while ends_in_a_middle(scale) {
        scale *= 0.999;
    }
    scale
}

fn unpack(painting: &Painting) -> Whole {
    let mut image = art::read(painting.picture, "of a painted piece");
    if let Some(tint) = painting.tint {
        tint.shade(image.data.as_mut().expect("its pixels"));
    }
    let middle = image.size().as_vec2() - 2.0 * painting.corners;
    Whole { image, middle }
}

impl Tint {
    /// Darker than this nothing changes.
    const DARK: f32 = 96.0;

    fn shade(self, pixels: &mut [u8]) {
        let [from, to] = [self.from, self.to].map(|it| Vec3::from(it.map(f32::from)));
        let (ratio, light) = (to / from, from.max_element());
        for pixel in pixels.as_chunks_mut::<4>().0 {
            let colour = Vec3::new(pixel[0].into(), pixel[1].into(), pixel[2].into());
            let how_much = (colour.max_element() - Self::DARK) / (light - Self::DARK);
            let shaded = colour * Vec3::ONE.lerp(ratio, how_much.clamp(0.0, 1.0));
            for (stored, shaded) in pixel.iter_mut().zip(shaded.to_array()) {
                *stored = shaded.round().min(255.0) as u8;
            }
        }
    }
}

/// The piece with so much less between its corners. What is left goes over from the one end of the
/// middle to the other, so that no cut shows.
fn without(whole: &Image, corners: Vec2, kept: Vec2) -> Image {
    let size = whole.size();
    let left = (2.0 * corners + kept).as_uvec2().min(size);
    let across = along(size.x, corners.x as u32, left.x);
    let down = along(size.y, corners.y as u32, left.y);
    let pixels = whole.data.as_ref().expect("its pixels");
    let at = |x: u32, y: u32| {
        let start = 4 * (y * size.x + x) as usize;
        let pixel = &pixels[start..start + 4];
        let opacity = f32::from(pixel[3]);
        let light = Vec3::new(pixel[0].into(), pixel[1].into(), pixel[2].into());
        (light * opacity).extend(opacity)
    };
    let mut cut = Vec::with_capacity(4 * (left.x * left.y) as usize);
    for &(above, below, further) in &down {
        for &(one, other, there) in &across {
            let row = |y| match one == other {
                true => at(one, y),
                false => at(one, y).lerp(at(other, y), there),
            };
            let mixed = match above == below {
                true => row(above),
                false => row(above).lerp(row(below), further),
            };
            let light = mixed.truncate() / mixed.w.max(1.0);
            cut.extend(light.to_array().map(|it| it.round() as u8));
            cut.push(mixed.w.round() as u8);
        }
    }
    let mut image = whole.clone();
    image.texture_descriptor.size.width = left.x;
    image.texture_descriptor.size.height = left.y;
    image.data = Some(cut);
    image
}

/// For each pixel of a line that is to be so short, the two of the whole line that it is mixed from,
/// and how much of the second.
fn along(whole: u32, corner: u32, short: u32) -> Vec<(u32, u32, f32)> {
    let gone = whole - short;
    let kept = short - 2 * corner;
    let pixel = |at: u32| {
        if at < corner {
            (at, at, 0.0)
        } else if at >= corner + kept {
            (at + gone, at + gone, 0.0)
        } else {
            let there = ((at - corner) as f32 + 0.5) / kept as f32;
            (at, at + gone, there * there * (3.0 - 2.0 * there))
        }
    };
    (0..short).map(pixel).collect()
}
