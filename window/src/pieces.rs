//! The painted boards of `art/rounds/05-overhaul`: every plate, label, button, field and panel in
//! the look of that round, and the red row of `art/rounds/07-warnings`. One piece fits a box of any
//! size. Its corners keep their shape, its sides grow in one direction and its middle in both, as the
//! pages of the rounds measure them.
//!
//! [`painted`] says which piece a box is. Once the box is laid out, [`fit`] cuts the piece to its
//! size. The engine draws all nine parts of it as one shape, so nothing shows where they meet.

use bevy::asset::AssetEventSystems;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::sprite::{BorderRect, SliceScaleMode, TextureSlicer};
use bevy::ui::{AccessibilityUiSystems, UiSystems};

use crate::art::{self, NAVY, ON_CLOSED, ON_PAPER, WHITE};
use crate::buttons::Button;
use crate::later::Later;
use crate::paint::{Parent, Type, at, centred, in_one_line, placed, set, wrapping};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Piece {
    Sheet,
    Plate,
    /// The owner's, with a gold line.
    YourPlate,
    /// Light paper, for what is said and written.
    Paper,
    /// Somebody in a list, or words that stand on their own.
    Row,
    /// The same with a gold line: the owner, a deal that the owner has chosen and can still take back, and in
    /// Help after a hand whoever won a pot.
    GoldRow,
    /// A kind of hand that could beat the owner. Nobody presses it, and it is darker than coral.
    RedRow,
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

/// How large a row is drawn.
const ROW: f32 = 0.6;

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
        let row = |picture| Painting {
            picture,
            corners: Vec2::new(60.0, 46.0),
            scale: Some(ROW),
            tint: None,
        };
        match self {
            Piece::Sheet => sheet(painting!("sheet")),
            Piece::Plate => plate(painting!("plate"), None),
            Piece::YourPlate => plate(painting!("plate-yours"), Some(GOLD_LINE)),
            Piece::Paper => button(painting!("paper"), None),
            Piece::Row | Piece::GoldRow => row(painting!("row")),
            // It is the plum button in another colour, with the same corners.
            Piece::RedRow => Painting {
                scale: Some(0.4),
                ..button(
                    include_bytes!("../../art/rounds/07-warnings/elements/row-red.png"),
                    None,
                )
            },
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

    /// How far its corners reach in, in its own pixels, and how large it is drawn.
    pub fn corners(self) -> (Vec2, f32) {
        let painting = self.painting();
        (painting.corners, painting.scale.unwrap_or(1.0))
    }

    /// How round its corners are, for the shadow of a button that looks like this.
    pub fn round(self) -> BorderRadius {
        match self {
            Piece::BlueTag | Piece::GoldTag | Piece::GreenTag | Piece::PlumTag => BorderRadius::MAX,
            _ => BorderRadius::all(px(20)),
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
    /// A piece without a scale of its own is drawn as for a box of this height, or else as for its own.
    as_for: Option<f32>,
}

impl Painted {
    pub fn with(piece: Piece) -> Self {
        Painted {
            piece,
            scale: piece.painting().scale,
            as_for: None,
        }
    }

    /// The same with its corners and its frame drawn at this scale.
    pub fn at(piece: Piece, scale: f32) -> Self {
        Painted {
            scale: Some(scale),
            ..Painted::with(piece)
        }
    }

    /// The same with its ends as round as in a box of this height, for one that can be higher for a while.
    pub fn as_for(piece: Piece, height: f32) -> Self {
        Painted {
            as_for: Some(height),
            ..Painted::with(piece)
        }
    }

    /// Makes a box what this says.
    pub fn looks(self) -> impl Bundle {
        let image = ImageNode {
            // Until it is laid out it shows nothing, and the picture never says how large the box is.
            image_mode: NodeImageMode::Stretch,
            ..default()
        };
        (self, image, Pickable::IGNORE)
    }
}

/// Makes a box this piece.
pub fn painted(piece: Piece) -> impl Bundle {
    Painted::with(piece).looks()
}

/// The same with its corners and its frame drawn at this scale.
pub fn painted_at(piece: Piece, scale: f32) -> impl Bundle {
    Painted::at(piece, scale).looks()
}

/// A label with a few words in the middle of it.
pub fn tag<'a>(
    parent: &'a mut Parent,
    piece: Piece,
    (x, y, width, height): (f32, f32, f32, f32),
    words: &str,
) -> EntityCommands<'a> {
    let mut tag = parent.spawn((centred(at(x, y, width, height)), painted(piece)));
    tag.with_children(|tag| placed(tag, on_a_tag(piece), words));
    tag
}

/// A button that looks like such a label.
pub fn button_tag(
    parent: &mut Parent,
    piece: Piece,
    (x, y, width, height): (f32, f32, f32, f32),
    words: &str,
    button: Button,
) {
    let node = centred(at(x, y, width, height));
    button
        .draw(parent, node, Painted::with(piece))
        .with_children(|tag| placed(tag, on_a_tag(piece), words));
}

/// How the words on a label are set.
pub fn on_a_tag(piece: Piece) -> Type {
    set(27.0, 700, piece.ink())
}

/// A label in capitals, as wide as its words and with its left edge here.
pub fn mark(parent: &mut Parent, piece: Piece, (x, y): (f32, f32), words: &str) {
    let node = Node {
        width: Val::Auto,
        padding: UiRect::horizontal(px(36)),
        ..centred(at(x, y, 0.0, 54.0))
    };
    parent
        .spawn((node, painted(piece)))
        .with_children(|mark| placed(mark, set(26.0, 800, piece.ink()), words));
}

/// A button with a few words in the middle of it.
pub fn button(
    parent: &mut Parent,
    piece: Piece,
    node: Node,
    (size, words): (f32, &str),
    button: Button,
) {
    button
        .draw(parent, centred(node), Painted::with(piece))
        .with_children(|it| placed(it, set(size, 900, piece.ink()), words));
}

/// How much lower a painted button is than what is written on it.
pub const THICKER_BELOW: Val = Val::Px(6.0);

/// A large button that begins its words so far from its ends, with a line under its title that says
/// what it does. Both are as large as its height allows, up to so many times their usual size. Where
/// the button is high enough, a long note takes two lines before it is set smaller. It says which the note is.
pub fn large(
    parent: &mut Parent,
    piece: Piece,
    ((x, y, width, height), inset, at_most): ((f32, f32, f32, f32), f32, f32),
    (title, note): (&str, &str),
    button: Button,
) -> Entity {
    let node = Node {
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        padding: UiRect {
            left: px(inset),
            right: px(inset),
            bottom: THICKER_BELOW,
            ..default()
        },
        ..at(x, y, width, height)
    };
    let [title_set, note_set] = [
        set(52.0, 900, piece.ink()).line(62.0),
        set(28.0, 700, piece.ink()).line(40.0),
    ];
    let scale = ((height - 28.0) / (title_set.line + note_set.line)).min(at_most);
    let [title_set, note_set] = [title_set, note_set].map(|it| it.scaled_with_its_line(scale));
    let room = width - 2.0 * inset - 20.0;
    let one_line = note_set.fitted_to(room, note);
    let whole = Node {
        width: percent(100),
        ..default()
    };
    let mut says = Entity::PLACEHOLDER;
    button
        .draw(parent, node, Painted::at(piece, 0.5))
        .with_children(|button| {
            placed(button, title_set, title);
            let note = if one_line.size == note_set.size {
                button.spawn(in_one_line(one_line, note))
            } else if title_set.line + 2.0 * note_set.line <= height - 28.0 {
                let scale = note_set.two_line_scale(room, note);
                button.spawn(wrapping(whole, note_set.scaled_with_its_line(scale), note))
            } else if one_line.size >= 20.0 {
                button.spawn(in_one_line(one_line.own_line(), note))
            } else {
                // Two lines keep very long waiting lists readable inside the button.
                let small = set(24.0, 700, piece.ink());
                let scale = small.two_line_scale(room, note);
                let two_lines = small.scaled(scale).line(29.0 * scale);
                button.spawn(wrapping(whole, two_lines, note))
            };
            says = note.id();
        });
    says
}

/// The board of what stands over everything else, such as the question before the evening ends.
pub fn sign<'a>(parent: &'a mut Parent, node: Node) -> EntityCommands<'a> {
    parent.spawn((node, painted_at(Piece::Sheet, 0.6)))
}

/// The pieces that have been shown so far: each as it is painted, and the pictures cut from it.
#[derive(Resource)]
struct Pieces {
    whole: HashMap<Piece, Later<Whole>>,
    cut: HashMap<(Piece, UVec2), Handle<Image>>,
    /// Those that go around an outline, which are not cut.
    uncut: HashMap<Piece, Handle<Image>>,
}

impl Pieces {
    /// The board of the sheets is by far the largest. Unpacking it and handing it to the graphics card takes longer
    /// than a picture may when a sheet opens, so that begins with the window.
    fn begin() -> Self {
        let sheet = Later::begin(|| unpack(Piece::Sheet));
        Pieces {
            whole: [(Piece::Sheet, sheet)].into_iter().collect(),
            cut: HashMap::default(),
            uncut: HashMap::default(),
        }
    }

    /// Hands on the board of the sheets, which Help has whole, as soon as it is unpacked.
    fn hand_on_the_sheet(&mut self, images: &mut Assets<Image>) {
        if let Some(sheet) = self.whole[&Piece::Sheet].if_here() {
            let whole = (Piece::Sheet, sheet.middle.as_uvec2());
            let cut = self.cut.entry(whole);
            cut.or_insert_with(|| images.add(sheet.image.clone()));
        }
    }
}

struct Whole {
    /// It has its smaller copies with it.
    image: Image,
    /// The part between its corners.
    middle: Vec2,
}

/// The picture of a piece as it is painted, for a shape that has it along its outline.
pub fn uncut_picture(world: &mut World, piece: Piece) -> Handle<Image> {
    world.resource_scope(|world, mut pieces: Mut<Pieces>| {
        let mut read = || {
            let image = unpack(piece).image;
            world.resource_mut::<Assets<Image>>().add(image)
        };
        pieces.uncut.entry(piece).or_insert_with(&mut read).clone()
    })
}

pub fn add(app: &mut App) {
    app.insert_resource(Pieces::begin());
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
    pieces.hand_on_the_sheet(&mut images);
    let Pieces { whole, cut, .. } = &mut *pieces;
    for (painted, node, mut shown) in &mut boxes {
        if node.is_empty() {
            continue;
        }
        let Painted {
            piece,
            scale,
            as_for,
        } = *painted;
        let painting = piece.painting();
        let whole = whole.entry(piece);
        let whole = whole.or_insert_with(|| Later::known(unpack(piece))).get();
        // As the engine measures it for this: on the still, however large the window is.
        let size = node.size() * node.inverse_scale_factor();
        let as_high = as_for.unwrap_or(size.y) / (whole.middle.y + 2.0 * painting.corners.y);
        let wanted = scale.unwrap_or(as_high);
        // As much of the middle as the box has room for, but for what it takes to fill it.
        let room = size / wanted - 2.0 * painting.corners;
        let kept = Vec2::new(kept(whole.middle.x, room.x), kept(whole.middle.y, room.y));
        let image = cut
            .entry((piece, kept.as_uvec2()))
            .or_insert_with(|| {
                images.add(match kept == whole.middle {
                    true => whole.image.clone(),
                    false => without(&whole.image, painting.corners, kept),
                })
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
            // It can be faint for now.
            color: shown.color,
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

fn unpack(piece: Piece) -> Whole {
    let painting = piece.painting();
    let mut image = art::read(painting.picture, "of a painted piece");
    if let Some(tint) = painting.tint {
        tint.shade(image.data.as_mut().expect("its pixels"));
    }
    if piece == Piece::GoldRow {
        draw_the_gold_line(&mut image);
    }
    art::add_smaller_copies(&mut image);
    let middle = image.size().as_vec2() - 2.0 * painting.corners;
    Whole { image, middle }
}

/// The gold line of a row, which has none painted. The page of the round says how wide it is on the
/// still and how far from the edge.
fn draw_the_gold_line(row: &mut Image) {
    let [wide, from_the_edge, round] = [4.0, 7.0, 16.0].map(|it| it / ROW);
    let size = row.size();
    let middle = 0.5 * size.as_vec2();
    let gold = Vec3::from(GOLD_LINE.to.map(f32::from));
    let pixels = row.data.as_mut().expect("its pixels").as_chunks_mut::<4>();
    for (index, pixel) in (0..).zip(pixels.0) {
        let place = UVec2::new(index % size.x, index / size.x).as_vec2() + 0.5;
        // How far it lies inside the outer edge of the line.
        let corner = (place - middle).abs() - (middle - from_the_edge - round);
        let inside = round - corner.max(Vec2::ZERO).length() - corner.max_element().min(0.0);
        let covered = inside.min(wide - inside) + 0.5;
        let colour = Vec3::new(pixel[0].into(), pixel[1].into(), pixel[2].into());
        let mixed = colour.lerp(gold, covered.clamp(0.0, 1.0));
        for (stored, mixed) in pixel.iter_mut().zip(mixed.to_array()) {
            *stored = mixed.round() as u8;
        }
    }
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

/// The piece with so much less between its corners, and its smaller copies. What is left goes over from the one end of the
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
    art::add_smaller_copies(&mut image);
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
