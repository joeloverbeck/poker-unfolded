//! The painted landing, room and table of `art/rounds/05-overhaul`, and the cards, chips and balloon
//! of `art/rounds/01-table`, direction G. The pictures, typefaces and colours are all built into the
//! program, so that it opens from any folder.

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
/// What only speaks.
pub const PLUM: Color = Color::srgb_u8(0x4a, 0x2d, 0x57);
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
/// What shows beside the room when the window has another shape.
pub const GROUND: Color = Color::srgb_u8(0x23, 0x16, 0x33);

// What lies under the see-through shapes, for `over`.
// Each is what its part of the painted room or table comes to on average.
pub const WALL: Color = Color::srgb_u8(0x52, 0x44, 0x40);
pub const RAIL: Color = Color::srgb_u8(0x99, 0x69, 0x3a);
pub const FELT: Color = Color::srgb_u8(0x27, 0x4b, 0x67);
/// The felt along the near edge, where the strip of cards and the buttons lie.
pub const NEAR_EDGE: Color = Color::srgb_u8(0x16, 0x35, 0x50);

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

/// The family used for reading and writing.
pub const FACE: &str = "Nunito";
pub(crate) const TYPEFACE: &[u8] = include_bytes!("../../art/fonts/Nunito-wght.ttf");

#[derive(Resource)]
#[cfg_attr(test, derive(Default))]
pub struct Art {
    /// Kept so that Nunito stays loaded for text that names the family.
    _face: Handle<Font>,
    pub sansita: Handle<Font>,
    pub room: Handle<Image>,
    /// The landing outside the card room.
    pub hall: Handle<Image>,
    /// The edge and the felt of the table once more, clear above the edge, so that they cover the
    /// lower edge of the portraits.
    pub table: Handle<Image>,
    /// The pictures that members brought along, from the first time that each was worn: whose seat
    /// it is, and where the picture lies in the program, with its unpacked pixel dimensions.
    /// Several can take one seat.
    brought: BTreeMap<(Seat, usize), (Handle<Image>, UVec2)>,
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
        let sansita = include_bytes!("../../art/fonts/Sansita-ExtraBold.ttf");
        let sansita = fonts.add(Font::from_bytes(sansita.to_vec()));
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        let images = &mut *images;
        let art = Art {
            _face: face,
            sansita,
            room: element!(images, "05-overhaul", "room"),
            hall: picture(
                images,
                include_bytes!("../../art/rounds/05-overhaul/elements/landing.jpg"),
                "landing",
            ),
            table: element!(images, "05-overhaul", "table"),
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

    /// Reads this WebP or PNG picture, which somebody of this seat brought along, unless that has
    /// been done.
    pub fn unpack(&mut self, images: &mut Assets<Image>, seat: Seat, bytes: &'static [u8]) {
        let read = || picture_with_size(images, bytes, &format!("of a face at {seat:?}"));
        self.brought.entry(lies(seat, bytes)).or_insert_with(read);
    }

    /// The same picture and its pixel dimensions, once it is unpacked.
    pub fn worn(&self, seat: Seat, bytes: &'static [u8]) -> Option<(Handle<Image>, UVec2)> {
        self.brought
            .get(&lies(seat, bytes))
            .map(|(picture, size)| (picture.clone(), *size))
    }

    /// All the pictures of whoever takes this seat that are unpacked.
    #[cfg(any(test, feature = "undrawn"))]
    pub fn unpacked(&self, seat: Seat) -> Vec<Handle<Image>> {
        let brought = self.brought.iter().filter(|((whose, _), _)| *whose == seat);
        brought.map(|(_, (picture, _))| picture.clone()).collect()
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

fn lies(seat: Seat, bytes: &'static [u8]) -> (Seat, usize) {
    (seat, bytes.as_ptr().addr())
}

fn picture(images: &mut Assets<Image>, bytes: &[u8], name: &str) -> Handle<Image> {
    picture_with_size(images, bytes, name).0
}

fn picture_with_size(
    images: &mut Assets<Image>,
    bytes: &[u8],
    name: &str,
) -> (Handle<Image>, UVec2) {
    let kind = if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        ImageType::Extension("webp")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        ImageType::Extension("jpg")
    } else {
        ImageType::Extension("png")
    };
    let mut image = Image::from_buffer(
        bytes,
        kind,
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::default(),
    )
    .unwrap_or_else(|error| panic!("the built-in picture {name} cannot be read: {error}"));
    let size = image.size();
    add_smaller_copies(&mut image);
    (images.add(image), size)
}

/// Adds the picture at half its size, a quarter, and so on, so that one drawn much smaller
/// than its file, such as a suit on a small card, keeps smooth edges.
fn add_smaller_copies(image: &mut Image) {
    let (mut width, mut height) = (image.width() as usize, image.height() as usize);
    let Some(data) = &mut image.data else {
        return;
    };
    colour_the_clear_edge(data, width);
    data.reserve(data.len() / 3 + 64);
    let mut prev_start = 0;
    let mut smaller = Vec::new();
    let mut levels = 1;
    while width > 1 && height > 1 {
        let (w, h) = (width / 2, height / 2);
        let row_bytes = width * 4;
        let out_row_bytes = w * 4;
        smaller.clear();
        smaller.resize(out_row_bytes * h, 0);
        let larger = &data[prev_start..];
        for y in 0..h {
            let r0 = &larger[(2 * y) * row_bytes..][..row_bytes];
            let r1 = &larger[(2 * y + 1) * row_bytes..][..row_bytes];
            let out = &mut smaller[y * out_row_bytes..][..out_row_bytes];
            for x in 0..w {
                let s = x * 8;
                let p00 = &r0[s..s + 4];
                let p10 = &r0[s + 4..s + 8];
                let p01 = &r1[s..s + 4];
                let p11 = &r1[s + 4..s + 8];
                let (a0, a1, a2, a3) = (p00[3], p10[3], p01[3], p11[3]);
                let dst = &mut out[x * 4..x * 4 + 4];
                if (a0 | a1 | a2 | a3) == 0 {
                    continue;
                }
                if (a0 & a1 & a2 & a3) == 255 {
                    for channel in 0..3 {
                        let sum = u16::from(p00[channel])
                            + u16::from(p10[channel])
                            + u16::from(p01[channel])
                            + u16::from(p11[channel]);
                        dst[channel] = (sum / 4) as u8;
                    }
                    dst[3] = 255;
                } else {
                    // Weighted by opacity, so that a clear pixel lends its neighbours no colour.
                    let (a0, a1, a2, a3) =
                        (u32::from(a0), u32::from(a1), u32::from(a2), u32::from(a3));
                    let opacity = a0 + a1 + a2 + a3;
                    for channel in 0..3 {
                        let sum = u32::from(p00[channel]) * a0
                            + u32::from(p10[channel]) * a1
                            + u32::from(p01[channel]) * a2
                            + u32::from(p11[channel]) * a3;
                        dst[channel] = (sum / opacity) as u8;
                    }
                    dst[3] = (opacity / 4) as u8;
                }
            }
        }
        colour_the_clear_edge(&mut smaller, w);
        prev_start = data.len();
        data.extend_from_slice(&smaller);
        (width, height) = (w, h);
        levels += 1;
    }
    image.texture_descriptor.mip_level_count = levels;
}

/// Gives each clear pixel beside a visible one that one's colour. The graphics card mixes
/// neighbouring pixels where it draws an edge, and a clear pixel is stored as black.
fn colour_the_clear_edge(pixels: &mut [u8], width: usize) {
    let height = pixels.len() / 4 / width;
    let mut fringe = Vec::new();
    for y in 0..height {
        let y0 = y.saturating_sub(1);
        let y1 = (y + 2).min(height);
        let interior_y = y > 0 && y + 1 < height;
        let row = y * width;
        for x in 0..width {
            let offset = (row + x) * 4;
            if pixels[offset + 3] > 0 {
                continue;
            }
            if interior_y && x > 0 && x + 1 < width {
                let prev = (row - width + x) * 4;
                let next = (row + width + x) * 4;
                let any = pixels[prev - 1]
                    | pixels[prev + 3]
                    | pixels[prev + 7]
                    | pixels[offset - 1]
                    | pixels[offset + 7]
                    | pixels[next - 1]
                    | pixels[next + 3]
                    | pixels[next + 7];
                if any == 0 {
                    continue;
                }
            }
            let x0 = x.saturating_sub(1);
            let x1 = (x + 2).min(width);
            let mut best_alpha = 0;
            let mut best = [0u8; 3];
            for ny in y0..y1 {
                let nrow = ny * width;
                for nx in x0..x1 {
                    let at = (nrow + nx) * 4;
                    let alpha = pixels[at + 3];
                    if alpha > 0 && alpha >= best_alpha {
                        best_alpha = alpha;
                        best = [pixels[at], pixels[at + 1], pixels[at + 2]];
                    }
                }
            }
            if best_alpha > 0 {
                fringe.push((offset, best));
            }
        }
    }
    for (offset, rgb) in fringe {
        pixels[offset..offset + 3].copy_from_slice(&rgb);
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
