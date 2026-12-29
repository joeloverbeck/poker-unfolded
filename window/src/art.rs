//! The chosen look of `art/rounds/01-table`, direction G, with the hall of `art/rounds/02-evening`,
//! direction M: the pictures, the typeface and the colours, all built into the program, so that it
//! opens from any folder.

use std::collections::BTreeMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use poker_unfolded::{Category, Seat, Suit};

pub const NAVY: Color = Color::srgb_u8(0x1a, 0x14, 0x33);
pub const DEEP_NAVY: Color = Color::srgb_u8(0x0d, 0x0a, 0x1f);
/// A plate on a navy sheet.
pub const PLATE: Color = Color::srgb_u8(0x2b, 0x22, 0x50);
/// What acts.
pub const CORAL: Color = Color::srgb_u8(0xff, 0x6b, 0x5e);
/// The panel of a hand that a rival could hold, from its top left to its bottom right, and its edge.
pub const RIVALS: [Color; 2] = [
    Color::srgb_u8(0x6e, 0x18, 0x36),
    Color::srgb_u8(0xb9, 0x3a, 0x3c),
];
pub const RIVALS_EDGE: Color = Color::srgb_u8(0xf4, 0xee, 0xff);
pub const CORAL_WORDS: Color = Color::srgb_u8(0xff, 0x80, 0x72);
/// The same for a hand that the owner could have.
pub const YOURS: [Color; 2] = [
    Color::srgb_u8(0x4e, 0x2e, 0x04),
    Color::srgb_u8(0xa0, 0x6a, 0x0e),
];
pub const YOURS_EDGE: Color = Color::srgb_u8(0xff, 0xe3, 0xa0);
/// A card that is still to come, and its edge.
pub const TO_COME: Color = Color::srgb_u8(0xe4, 0xfb, 0xf6);
pub const TO_COME_EDGE: Color = Color::srgb_u8(0x2f, 0xc4, 0xae);
/// What is the owner's, or counts.
pub const GOLD: Color = Color::srgb_u8(0xff, 0xc9, 0x4d);
pub const WHITE: Color = Color::WHITE;
pub const LILAC: Color = Color::srgb_u8(0xd9, 0xcd, 0xf0);
pub const GREY_LILAC: Color = Color::srgb_u8(0x8f, 0x88, 0xad);
pub const FOLDED: Color = Color::srgb_u8(0x5d, 0x58, 0x78);
pub const MINT: Color = Color::srgb_u8(0xbf, 0xf3, 0xea);
/// What shows beside the table when the window has another shape.
pub const GROUND: Color = Color::srgb_u8(0x23, 0x16, 0x33);

// What lies under the see-through shapes, for `over`.
pub const WALL: Color = Color::srgb_u8(0x3c, 0x24, 0x38);
pub const RAIL: Color = Color::srgb_u8(0xeb, 0xb4, 0x69);
pub const FELT: Color = Color::srgb_u8(0x26, 0xa2, 0x97);
pub const NEAR_EDGE: Color = Color::srgb_u8(0x10, 0x0b, 0x26);

/// `colour` as see-through as it takes to look on `ground` as the still draws it at `alpha`.
/// The still was mixed from the colours' stored values. The graphics card mixes their light,
/// where the same share of a pale colour counts for more.
pub fn over(ground: Color, colour: Color, alpha: f32) -> Color {
    let light = |colour: Color| colour.to_linear().to_vec3();
    let under = light(ground);
    let wanted = light(mixed(ground, colour, alpha)) - under;
    let whole = light(colour) - under;
    colour.with_alpha(wanted.dot(whole) / whole.length_squared())
}

/// The colour that the still shows where `colour` lies on `ground` at `alpha`.
pub fn mixed(ground: Color, colour: Color, alpha: f32) -> Color {
    let stored = |colour: Color| colour.to_srgba().to_vec3();
    Color::srgb_from_array(stored(ground).lerp(stored(colour), alpha).to_array())
}

pub fn suit_colour(suit: Suit) -> Color {
    match suit {
        Suit::Clubs => Color::srgb_u8(0x17, 0x99, 0x5a),
        Suit::Diamonds => Color::srgb_u8(0x2c, 0x7b, 0xe5),
        Suit::Hearts => Color::srgb_u8(0xe2, 0x3d, 0x4f),
        Suit::Spades => Color::srgb_u8(0x23, 0x28, 0x38),
    }
}

/// The family name that the shipped typeface carries.
pub const FACE: &str = "Nunito";
pub(crate) const TYPEFACE: &[u8] = include_bytes!("../../art/fonts/Nunito-wght.ttf");

#[derive(Resource)]
#[cfg_attr(test, derive(Default))]
pub struct Art {
    /// Kept so that the typeface stays loaded.
    _face: Handle<Font>,
    pub wall: Handle<Image>,
    /// The club's hall, with the table behind a lit door.
    pub hall: Handle<Image>,
    pub table: Handle<Image>,
    bram: Handle<Image>,
    bram_at_ease: Handle<Image>,
    calla: Handle<Image>,
    dorn: Handle<Image>,
    /// The pictures that members brought along, from the first time that each was worn: whose seat
    /// it is, and where the picture lies in the program. Several can take one seat.
    brought: BTreeMap<(Seat, usize), Handle<Image>>,
    pub card_back: Handle<Image>,
    pub button: Handle<Image>,
    /// The still's speech balloon, with its tail to the lower right.
    pub balloon: Handle<Image>,
    pub chips: Chips,
    pips: [Handle<Image>; 4],
    /// One pattern for each category, strongest first.
    patterns: [Handle<Image>; 9],
}

#[cfg_attr(test, derive(Default))]
pub struct Chips {
    pub coral: Handle<Image>,
    pub gold: Handle<Image>,
    pub cream: Handle<Image>,
    pub blue: Handle<Image>,
}

macro_rules! element {
    ($images:expr, $name:literal) => {
        element!($images, "01-table", $name)
    };
    ($images:expr, $round:literal, $name:literal) => {
        picture(
            $images,
            include_bytes!(concat!(
                "../../art/rounds/",
                $round,
                "/elements/",
                $name,
                ".png"
            )),
            $name,
        )
    };
}

impl Art {
    pub fn add(app: &mut App) {
        let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
        let face = fonts.add(Font::from_bytes(TYPEFACE.to_vec()));
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        let images = &mut *images;
        let art = Art {
            _face: face,
            wall: element!(images, "f-wall"),
            hall: element!(images, "02-evening", "hall"),
            table: element!(images, "f-table"),
            bram: element!(images, "portrait-bram-turned"),
            bram_at_ease: element!(images, "02-evening", "portrait-bram-at-ease"),
            calla: element!(images, "portrait-calla"),
            dorn: element!(images, "portrait-dorn-turned"),
            brought: BTreeMap::new(),
            card_back: element!(images, "b-card-back"),
            button: element!(images, "b-button"),
            balloon: element!(images, "f-balloon"),
            chips: Chips {
                coral: element!(images, "b-chip-coral"),
                gold: element!(images, "b-chip-gold"),
                cream: element!(images, "b-chip-cream"),
                blue: element!(images, "b-chip-blue"),
            },
            pips: [
                element!(images, "b-pip-club"),
                element!(images, "b-pip-diamond"),
                element!(images, "b-pip-heart"),
                element!(images, "b-pip-spade"),
            ],
            patterns: [
                element!(images, "hand-straight-flush"),
                element!(images, "hand-four"),
                element!(images, "hand-full-house"),
                element!(images, "hand-flush"),
                element!(images, "hand-straight"),
                element!(images, "hand-three"),
                element!(images, "hand-two-pair"),
                element!(images, "hand-pair"),
                element!(images, "hand-high"),
            ],
        };
        app.insert_resource(art);
    }

    /// Reads this PNG, which somebody of this seat brought along, unless that has been done.
    pub fn unpack(&mut self, images: &mut Assets<Image>, seat: Seat, png: &'static [u8]) {
        let read = || picture(images, png, &format!("of a face at {seat:?}"));
        self.brought.entry(lies(seat, png)).or_insert_with(read);
    }

    /// The same picture, once it is unpacked.
    pub fn worn(&self, seat: Seat, png: &'static [u8]) -> Option<Handle<Image>> {
        self.brought.get(&lies(seat, png)).cloned()
    }

    /// All the pictures of whoever takes this seat that are unpacked.
    #[cfg(any(test, feature = "undrawn"))]
    pub fn unpacked(&self, seat: Seat) -> Vec<Handle<Image>> {
        let brought = self.brought.iter().filter(|((whose, _), _)| *whose == seat);
        brought.map(|(_, picture)| picture.clone()).collect()
    }

    /// The face that stands in for a member in the hall who brought no pictures.
    pub fn stand_in_for_the_hall(&self, seat: Seat) -> Option<Handle<Image>> {
        match seat {
            Seat::B => Some(self.bram_at_ease.clone()),
            _ => self.stand_in(seat),
        }
    }

    /// The one that stands in at the table, whatever face they wear. It says nothing about their
    /// cards.
    pub fn stand_in(&self, seat: Seat) -> Option<Handle<Image>> {
        match seat {
            Seat::A => None,
            Seat::B => Some(self.bram.clone()),
            Seat::C => Some(self.calla.clone()),
            Seat::D => Some(self.dorn.clone()),
        }
    }

    pub fn pip(&self, suit: Suit) -> Handle<Image> {
        let [club, diamond, heart, spade] = &self.pips;
        let pip = match suit {
            Suit::Clubs => club,
            Suit::Diamonds => diamond,
            Suit::Hearts => heart,
            Suit::Spades => spade,
        };
        pip.clone()
    }

    pub fn pattern(&self, category: Category) -> Handle<Image> {
        let [
            straight_flush,
            four,
            full_house,
            flush,
            straight,
            three,
            two_pair,
            pair,
            high,
        ] = &self.patterns;
        let pattern = match category {
            Category::StraightFlush => straight_flush,
            Category::FourOfAKind => four,
            Category::FullHouse => full_house,
            Category::Flush => flush,
            Category::Straight => straight,
            Category::ThreeOfAKind => three,
            Category::TwoPair => two_pair,
            Category::OnePair => pair,
            Category::HighCard => high,
        };
        pattern.clone()
    }
}

fn lies(seat: Seat, png: &'static [u8]) -> (Seat, usize) {
    (seat, png.as_ptr().addr())
}

fn picture(images: &mut Assets<Image>, bytes: &[u8], name: &str) -> Handle<Image> {
    let mut image = Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::default(),
    )
    .unwrap_or_else(|error| panic!("the built-in picture {name} cannot be read: {error}"));
    add_smaller_copies(&mut image);
    images.add(image)
}

/// Adds the picture at half its size, a quarter, and so on, so that one drawn much smaller
/// than its file, such as a suit on a small card, keeps smooth edges.
fn add_smaller_copies(image: &mut Image) {
    let (mut width, mut height) = (image.width() as usize, image.height() as usize);
    let Some(data) = &mut image.data else {
        return;
    };
    colour_the_clear_edge(data, width);
    let mut larger = data.clone();
    let mut levels = 1;
    while width > 1 && height > 1 {
        let (w, h) = (width / 2, height / 2);
        let mut smaller = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                let four = [(0, 0), (1, 0), (0, 1), (1, 1)]
                    .map(|(right, down)| ((2 * y + down) * width + 2 * x + right) * 4);
                // Weighted by opacity, so that a clear pixel lends its neighbours no colour.
                let opacity: u32 = four.iter().map(|at| u32::from(larger[at + 3])).sum();
                for channel in 0..3 {
                    let sum: u32 = four
                        .iter()
                        .map(|at| u32::from(larger[at + channel]) * u32::from(larger[at + 3]))
                        .sum();
                    smaller.push(sum.checked_div(opacity).unwrap_or(0) as u8);
                }
                smaller.push((opacity / 4) as u8);
            }
        }
        colour_the_clear_edge(&mut smaller, w);
        data.extend_from_slice(&smaller);
        (larger, width, height) = (smaller, w, h);
        levels += 1;
    }
    image.texture_descriptor.mip_level_count = levels;
}

/// Gives each clear pixel beside a visible one that one's colour. The graphics card mixes
/// neighbouring pixels where it draws an edge, and a clear pixel is stored as black.
fn colour_the_clear_edge(pixels: &mut [u8], width: usize) {
    let (stored, height) = (pixels.to_vec(), pixels.len() / 4 / width);
    for (index, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        if pixel[3] > 0 {
            continue;
        }
        let (x, y) = (index % width, index / width);
        let beside = (y.saturating_sub(1)..(y + 2).min(height))
            .flat_map(|y| (x.saturating_sub(1)..(x + 2).min(width)).map(move |x| (x, y)))
            .map(|(x, y)| &stored[(y * width + x) * 4..][..4]);
        if let Some(visible) = beside.max_by_key(|it| it[3]).filter(|it| it[3] > 0) {
            pixel[..3].copy_from_slice(&visible[..3]);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use running_evening::LETTERS;
    use skrifa::{FontRef, MetadataProvider};

    use super::*;

    /// Issue #88: a line is said "in letters the window's typeface can draw". These are all of
    /// them, but for control characters, two that show nothing and one that means nothing outside
    /// this typeface.
    #[test]
    fn a_line_may_have_the_letters_of_the_typeface() {
        let typeface = FontRef::new(TYPEFACE).expect("a typeface");
        let drawn = typeface.charmap().mappings();
        let mut drawn: BTreeSet<char> =
            drawn.filter_map(|(code, _)| char::from_u32(code)).collect();
        drawn.retain(|letter| !letter.is_control());
        for unseen in ['\u{ad}', '\u{200b}', '\u{f8ff}'] {
            assert!(drawn.remove(&unseen), "{unseen:?}");
        }
        let may_be_said: BTreeSet<char> =
            LETTERS.iter().flat_map(|&(from, to)| from..=to).collect();
        assert!(may_be_said.len() > 500);
        assert_eq!(may_be_said, drawn);
    }
}
