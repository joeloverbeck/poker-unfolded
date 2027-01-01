//! The painted room, table, cards and clay chips of `art/rounds/05-overhaul`, and the wall with its
//! frames of `art/rounds/06-wall`. The pictures, typefaces and colours are built into the program, so
//! that it opens from any folder. The painted boards are in [`pieces`](crate::pieces), and the pot, the
//! pans of the side pots and the chips in them are in [`pot`](crate::pot).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use poker_unfolded::Seat;

pub const NAVY: Color = Color::srgb_u8(0x1a, 0x14, 0x33);
pub const DEEP_NAVY: Color = Color::srgb_u8(0x0d, 0x0a, 0x1f);
/// What is a rival's where no painted board goes, the dark line around it and the light one inside that.
pub const PLUM: Color = Color::srgb_u8(0x4a, 0x2d, 0x5a);
pub const PLUM_EDGE: Color = Color::srgb_u8(0x31, 0x21, 0x3a);
pub const PLUM_LINE: Color = Color::srgb_u8(0xa8, 0x86, 0xba);
/// The panel of a hand that the owner could have, from its top to its foot, and the band along its edge.
pub const YOURS: [Color; 2] = [
    Color::srgb_u8(0xc8, 0x90, 0x2f),
    Color::srgb_u8(0xb0, 0x7a, 0x24),
];
pub const YOURS_EDGE: Color = Color::srgb_u8(0xa9, 0x72, 0x20);
/// The edge of a card still to come.
pub const TO_COME_EDGE: Color = Color::srgb_u8(0xab, 0xce, 0xea);
/// What is the owner's, or counts.
pub const GOLD: Color = Color::srgb_u8(0xff, 0xc9, 0x4d);
pub const WHITE: Color = Color::WHITE;
pub const LILAC: Color = Color::srgb_u8(0xd9, 0xcd, 0xf0);
pub const GREY_LILAC: Color = Color::srgb_u8(0x8f, 0x88, 0xad);
pub const FOLDED: Color = Color::srgb_u8(0x5d, 0x58, 0x78);
/// What the boards say in small words, on the felt and between two entries.
pub const PALE_BLUE: Color = Color::srgb_u8(0xd0, 0xdc, 0xf7);
/// The words on a closed button.
pub const ON_CLOSED: Color = Color::srgb_u8(0xcf, 0xce, 0xd6);
/// Light paper in the middle, and the dark line around its frame.
pub const PAPER: Color = Color::srgb_u8(0xfc, 0xf6, 0xe7);
pub const FRAME: Color = Color::srgb_u8(0x2f, 0x22, 0x1b);
/// What lies behind a face between hands and beside a side pot.
pub const BEHIND_A_FACE: Color = Color::srgb_u8(0x5e, 0x48, 0x62);
/// The dark middle of a painted sheet, and a thin rule on it.
pub const SHEET: Color = Color::srgb_u8(0x1c, 0x22, 0x38);
pub const RULE: Color = Color::srgb_u8(0x53, 0x56, 0x69);
/// The middle of a painted row.
pub const ROW: Color = Color::srgb_u8(0x2e, 0x44, 0x5c);
/// The same of a row in Help that could beat the owner.
pub const RED_ROW: Color = Color::srgb_u8(0xa3, 0x32, 0x38);
/// What is selected on light paper.
pub const SELECTED_ON_PAPER: Color = Color::srgb_u8(0xc4, 0xbe, 0xba);
/// Small words on light paper.
pub const ON_PAPER: Color = Color::srgb_u8(0x52, 0x46, 0x38);
/// What shows beside the room when the window has another shape.
pub const GROUND: Color = Color::srgb_u8(0x23, 0x16, 0x33);

// What lies under the see-through shapes, for `over`.
// Each is what its part of the painted room or table comes to on average.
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

/// The same for soft light, which would change its hue: exactly what the still shows on `ground`.
pub fn light_over(ground: Color, colour: Color, alpha: f32) -> Color {
    let light = |colour: Color| colour.to_linear().to_vec3();
    let under = light(ground);
    let alpha = alpha.max(f32::EPSILON);
    let own = under + (light(mixed(ground, colour, alpha)) - under) / alpha;
    Color::from(LinearRgba::from_vec3(own.max(Vec3::ZERO))).with_alpha(alpha)
}

/// The colour that the still shows where `colour` lies on `ground` at `alpha`.
pub fn mixed(ground: Color, colour: Color, alpha: f32) -> Color {
    let stored = |colour: Color| colour.to_srgba().to_vec3();
    Color::srgb_from_array(stored(ground).lerp(stored(colour), alpha).to_array())
}

/// The family used for reading and writing.
pub const FACE: &str = "Nunito";
pub(crate) const TYPEFACE: &[u8] = include_bytes!("../../art/fonts/Nunito-wght.ttf");
/// The club's lettering, for names of hands, headings and the ranks on the cards.
pub const LETTERING: &str = "Sansita";
pub(crate) const LETTERING_FACE: &[u8] = include_bytes!("../../art/fonts/Sansita-ExtraBold.ttf");

#[derive(Resource)]
#[cfg_attr(test, derive(Default))]
pub struct Art {
    /// Kept so that Nunito stays loaded for text that names the family.
    _face: Handle<Font>,
    pub sansita: Handle<Font>,
    pub room: Handle<Image>,
    /// The room behind the sheet between hands, dark and out of focus.
    pub dim_room: Handle<Image>,
    /// The wall of the hall, where the members hang, with its sign and its mirror.
    pub wall: Handle<Image>,
    /// The frames that they hang in, from the first to the eighth.
    pub frames: [Handle<Image>; 8],
    /// The edge and the felt of the table once more, clear above the edge, so that they cover the
    /// lower edge of the portraits.
    pub table: Handle<Image>,
    /// The pictures that members brought along, from the first time that each was worn: whose seat
    /// it is, and where the picture lies in the program, with its unpacked pixel dimensions.
    /// Several can take one seat.
    brought: BTreeMap<(Seat, usize), (Handle<Image>, UVec2)>,
    /// Those that may be worn soon.
    ahead: Ahead,
    /// The clay chip beside a number, from the first deal on.
    pub chip: Option<Handle<Image>>,
    pub pots: crate::pot::Pots,
    /// The owner behind two cards and under a hat, from the first side pot on.
    pub you: Option<Handle<Image>>,
    pub cards: Option<crate::cards::Pictures>,
}

macro_rules! element {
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
        let sansita = fonts.add(Font::from_bytes(LETTERING_FACE.to_vec()));
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        let images = &mut *images;
        let room = element!(images, "05-overhaul", "room");
        let dim_room = out_of_focus(images.get(&room).expect("the room"));
        let art = Art {
            _face: face,
            sansita,
            room,
            dim_room: images.add(dim_room),
            wall: picture(
                images,
                include_bytes!("../../art/rounds/06-wall/elements/wall.jpg"),
                "wall",
            ),
            frames: [
                element!(images, "06-wall", "frames/frame-1"),
                element!(images, "06-wall", "frames/frame-2"),
                element!(images, "06-wall", "frames/frame-3"),
                element!(images, "06-wall", "frames/frame-4"),
                element!(images, "06-wall", "frames/frame-5"),
                element!(images, "06-wall", "frames/frame-6"),
                element!(images, "06-wall", "frames/frame-7"),
                element!(images, "06-wall", "frames/frame-8"),
            ],
            table: element!(images, "05-overhaul", "table"),
            brought: BTreeMap::new(),
            ahead: Ahead::default(),
            chip: None,
            pots: default(),
            you: None,
            cards: None,
        };
        app.insert_resource(art);
    }

    /// Reads this WebP or PNG picture, which somebody of this seat brought along, unless that has
    /// been done.
    pub fn unpack(&mut self, images: &mut Assets<Image>, seat: Seat, bytes: &'static [u8]) {
        let read = || {
            let here = self.ahead.take(seat, bytes);
            let image = here.unwrap_or_else(|| read_a_face(seat, bytes));
            let size = image.size();
            (images.add(image), size)
        };
        self.brought.entry(lies(seat, bytes)).or_insert_with(read);
    }

    /// Begins to read those of these that nobody has worn yet, and lets go of any other. One takes longer than a
    /// picture of the window may, and would hold up what moves just then.
    pub fn unpack_ahead(&mut self, mut faces: Vec<(Seat, &'static [u8])>) {
        faces.retain(|(seat, bytes)| !self.brought.contains_key(&lies(*seat, bytes)));
        self.ahead.only(faces);
    }

    pub fn has_none_ahead(&self) -> bool {
        self.ahead.soon().wanted.is_empty()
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
}

/// Pictures that somebody may wear soon. One thread reads them, one after the other, while there are any to read.
#[derive(Default)]
struct Ahead(Arc<Mutex<Soon>>);

#[derive(Default)]
struct Soon {
    wanted: Vec<(Seat, &'static [u8])>,
    here: BTreeMap<(Seat, usize), Image>,
    /// Whether the thread is at it.
    is_read: bool,
}

impl Ahead {
    /// Reads these, and keeps no others.
    fn only(&self, wanted: Vec<(Seat, &'static [u8])>) {
        let mut soon = self.soon();
        soon.wanted = wanted;
        let wanted: BTreeSet<_> = soon.wanted.iter().map(|it| lies(it.0, it.1)).collect();
        soon.here.retain(|it, _| wanted.contains(it));
        if !soon.is_read && soon.next().is_some() {
            soon.is_read = true;
            // Nobody wants any more once the window has closed.
            let all = Arc::downgrade(&self.0);
            thread::spawn(move || while all.upgrade().is_some_and(|it| read_the_next(&it)) {});
        }
    }

    /// This one, if it has been read. It is worn now, so nobody wants it any more.
    fn take(&self, seat: Seat, bytes: &'static [u8]) -> Option<Image> {
        let mut soon = self.soon();
        soon.wanted.retain(|it| *it != (seat, bytes));
        soon.here.remove(&lies(seat, bytes))
    }

    fn soon(&self) -> MutexGuard<'_, Soon> {
        self.0.lock().expect("nobody else failed")
    }
}

impl Soon {
    fn next(&self) -> Option<(Seat, &'static [u8])> {
        let mut wanted = self.wanted.iter();
        let next = wanted.find(|it| !self.here.contains_key(&lies(it.0, it.1)));
        next.copied()
    }
}

/// Reads the next of these, unless there is none. Says whether there was one.
fn read_the_next(all: &Mutex<Soon>) -> bool {
    let soon = || all.lock().expect("nobody else failed");
    let next = {
        let mut soon = soon();
        let next = soon.next();
        soon.is_read = next.is_some();
        next
    };
    let Some((seat, bytes)) = next else {
        return false;
    };
    let face = read_a_face(seat, bytes);
    let mut soon = soon();
    // Somebody else may have begun to think meanwhile, or this one was worn before it was here.
    if soon.wanted.contains(&(seat, bytes)) {
        soon.here.insert(lies(seat, bytes), face);
    }
    true
}

fn read_a_face(seat: Seat, bytes: &[u8]) -> Image {
    with_smaller_copies(bytes, &format!("of a face at {seat:?}"))
}

fn lies(seat: Seat, bytes: &'static [u8]) -> (Seat, usize) {
    (seat, bytes.as_ptr().addr())
}

pub(crate) fn picture(images: &mut Assets<Image>, bytes: &[u8], name: &str) -> Handle<Image> {
    picture_with_size(images, bytes, name).0
}

pub(crate) fn picture_with_size(
    images: &mut Assets<Image>,
    bytes: &[u8],
    name: &str,
) -> (Handle<Image>, UVec2) {
    let image = with_smaller_copies(bytes, name);
    let size = image.size();
    (images.add(image), size)
}

fn with_smaller_copies(bytes: &[u8], name: &str) -> Image {
    let mut image = read(bytes, name);
    add_smaller_copies(&mut image);
    image
}

/// The room as the board shows it behind the sheet between hands: blurred by some 40 pixels of the
/// still, and with 35% of its light.
fn out_of_focus(room: &Image) -> Image {
    // Its third smaller copy, an eighth as wide, has all that is left to see.
    const COPY: u32 = 3;
    let size = |copy: u32| room.size() >> copy;
    let bytes = |copy: u32| 4 * size(copy).element_product() as usize;
    let from: usize = (0..COPY).map(bytes).sum();
    let pixels = &room.data.as_ref().expect("its pixels")[from..from + bytes(COPY)];
    let light = pixels.as_chunks::<4>().0.iter();
    let mut light: Vec<Vec3> = light
        .map(|&[red, green, blue, _]| Vec3::new(red.into(), green.into(), blue.into()))
        .collect();
    let small = size(COPY);
    for _ in 0..3 {
        light = blurred_and_turned(&light, small.x as usize);
        light = blurred_and_turned(&light, small.y as usize);
    }
    let dark = light.into_iter().flat_map(|it| {
        let [red, green, blue] = (0.35 * it).to_array().map(|it| it.round() as u8);
        [red, green, blue, 255]
    });
    small_picture(small, dark.collect())
}

/// The light that a painted thing throws around itself on the felt: its outline in this colour, blurred by some
/// 80 of its pixels. It reaches past the painting by [`HALO`] on every side.
pub(crate) fn halo(of: &Image, colour: Color) -> Image {
    let size = (of.size().as_vec2() + 2.0 * HALO) / HALO_IS_SMALLER;
    let size = size.ceil().as_uvec2();
    let pixels = of.data.as_ref().expect("its pixels").as_chunks::<4>().0;
    let (every, margin) = (HALO_IS_SMALLER as usize, (HALO / HALO_IS_SMALLER) as usize);
    let mut covered = vec![Vec3::ZERO; size.element_product() as usize];
    for (y, row) in pixels.chunks(of.width() as usize).enumerate() {
        for (x, [.., alpha]) in row.iter().enumerate() {
            let there = (y / every + margin) * size.x as usize + x / every + margin;
            covered[there] += f32::from(*alpha) / (every * every) as f32;
        }
    }
    for _ in 0..4 {
        covered = blurred_and_turned(&covered, size.x as usize);
        covered = blurred_and_turned(&covered, size.y as usize);
    }
    let light = covered.into_iter().flat_map(|it| {
        let alpha = it.x / 255.0 * colour.alpha();
        light_over(FELT, colour, alpha).to_srgba().to_u8_array()
    });
    let light = light.collect();
    small_picture(size, light)
}

/// How far a [`halo`] reaches past its painting, and how much smaller it is kept.
pub(crate) const HALO: f32 = 208.0;
const HALO_IS_SMALLER: f32 = 16.0;

/// A picture that is drawn much larger than it is.
fn small_picture(size: UVec2, pixels: Vec<u8>) -> Image {
    let size = Extent3d {
        width: size.x,
        height: size.y,
        ..default()
    };
    let mut picture = Image::new(
        size,
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    picture.sampler = ImageSampler::linear();
    picture
}

/// Every pixel evenly mixed with the four on either side of it in its row, and rows for columns.
fn blurred_and_turned(light: &[Vec3], width: usize) -> Vec<Vec3> {
    let mixed = |row: &[Vec3], x: usize| {
        let near = (x..x + 9).map(|it| row[it.saturating_sub(4).min(width - 1)]);
        near.sum::<Vec3>() / 9.0
    };
    let rows = light.chunks(width);
    (0..width)
        .flat_map(|x| rows.clone().map(move |row| mixed(row, x)))
        .collect()
}

/// The pixels of a picture that is unpacked.
pub(crate) fn pixels(picture: &mut Image) -> &mut [[u8; 4]] {
    let bytes = picture.data.as_mut().expect("its pixels");
    bytes.as_chunks_mut().0
}

/// The faintest pixels around what round 8 painted are nearly white, and would show as specks on what lies
/// behind it.
pub(crate) fn clear_the_fringe(picture: &mut Image) {
    for pixel in pixels(picture).iter_mut().filter(|it| it[3] < 64) {
        *pixel = [0; 4];
    }
}

/// Unpacks a built-in picture.
pub(crate) fn read(bytes: &[u8], name: &str) -> Image {
    let kind = if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        ImageType::Extension("webp")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        ImageType::Extension("jpg")
    } else {
        ImageType::Extension("png")
    };
    Image::from_buffer(
        bytes,
        kind,
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::default(),
    )
    .unwrap_or_else(|error| panic!("the built-in picture {name} cannot be read: {error}"))
}

/// Adds the picture at half its size, a quarter, and so on, so that one drawn much smaller
/// than its file, such as a suit on a small card, keeps smooth edges.
pub(crate) fn add_smaller_copies(image: &mut Image) {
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
