//! The members' portraits: which picture stands where somebody sits, at the table, on the sheet and
//! in the hall.
//!
//! A program can bring along a picture for each face of a member. Where it brings none, their place is
//! plain and shows no face. Painted portraits use a 1200 × 1502 frame (adding 62 px of transparent
//! headroom above the earlier 1200 × 1440 frame). A portrait that is wider than that keeps the same
//! height and scale and reaches further to its declared [`Reach`] side.
//!
//! Beside a side pot the faces are small and round. The owner has one there too, a picture that shows no face. On
//! Help's page after a hand the faces are those of the moment when it was opened.

use std::collections::BTreeMap;

use bevy::prelude::*;
use poker_unfolded::Seat;
use poker_words::YOU;
use running_evening::{Arrival, Expression, Expressions, Face};

use crate::art::{self, Art, BEHIND_A_FACE, WHITE};
use crate::brought::Packed;
use crate::named::Control;
use crate::paint::{Parent, centred, covering, heading, placed, shape};
use crate::play::Table;
use crate::talk::Talk;
use crate::tonight::{Expected, MEMBERS};
use crate::vessel::painting;

/// The standard painted portrait canvas, in pixels.
const STANDARD_WIDTH: f32 = 1200.0;
const STANDARD_HEIGHT: f32 = 1502.0;

/// Extra transparent headroom at the top of a painted 1200 × 1502 portrait compared with the
/// earlier 1200 × 1440 frame, as a share of the drawn standard width.
const PAINTED_HEADROOM: f32 = (STANDARD_HEIGHT - 1440.0) / STANDARD_WIDTH;

/// Which side a portrait that is wider than the standard 1200 × 1502 frame reaches out to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reach {
    /// Keeps its left edge and reaches further right.
    #[default]
    Right,
    /// Keeps its right edge and begins further left.
    Left,
}

/// One picture of a member's face (WebP or PNG) and which side any extra width reaches out to.
#[derive(Clone, Copy)]
pub struct Portrait {
    pub bytes: &'static [u8],
    pub reach: Reach,
}

impl Portrait {
    pub const fn new(bytes: &'static [u8]) -> Self {
        Self {
            bytes,
            reach: Reach::Right,
        }
    }

    pub const fn reaching(bytes: &'static [u8], reach: Reach) -> Self {
        Self { bytes, reach }
    }

    fn of_seat(&self, seat: Seat) -> Packed {
        let bytes = self.bytes;
        Packed { seat, bytes }
    }
}

/// One member's pictures, each of them a WebP or PNG, and how much room they need at the table.
pub struct Portraits {
    pub at_ease: Portrait,
    pub thinking: Portrait,
    pub dozed_off: Portrait,
    /// The other expressions that they choose among. They have none but these and at ease.
    pub others: BTreeMap<Expression, Portrait>,
    /// Those of their own that make sense only with a line, and so cannot stand after it.
    pub only_with_a_line: &'static [Expression],
    /// A second picture for [`Expression::Sincere`], looking toward the table when the line is not
    /// said to the owner alone. Without it, the one sincere picture in `others` shows to everybody.
    pub sincere_toward_table: Option<Portrait>,
    /// How much further from them than usual their balloon stands, for a head that is wider than
    /// other people's. It counts in the pixels of the table's picture, and is one for all their
    /// faces, so that the balloon stays put all evening.
    pub balloon_further: f32,
}

impl Portraits {
    /// The expressions that they choose among, and which of them can stand.
    pub(crate) fn expressions(&self) -> Expressions {
        Expressions::new(self.others.keys().copied(), self.only_with_a_line)
    }

    /// Every face but the one at ease that can go with a line, and the one of whoever has dozed off.
    fn after_thinking(&self) -> impl Iterator<Item = &Portrait> {
        let others = self.others.values().chain(&self.sincere_toward_table);
        others.chain([&self.dozed_off])
    }

    /// Every face that can be worn without a line.
    fn that_can_stand(&self) -> impl Iterator<Item = Portrait> {
        let standing: Vec<Expression> = self.expressions().standing().collect();
        standing
            .into_iter()
            .map(|it| self.of(Face::With(it), false))
    }

    fn of(&self, face: Face, to_owner: bool) -> Portrait {
        match face {
            Face::With(Expression::Sincere) if !to_owner => self
                .sincere_toward_table
                .or_else(|| self.others.get(&Expression::Sincere).copied())
                .unwrap_or(self.at_ease),
            Face::With(expression) => self
                .others
                .get(&expression)
                .copied()
                .unwrap_or(self.at_ease),
            Face::Thinking => self.thinking,
            Face::DozedOff => self.dozed_off,
        }
    }
}

/// A portrait unpacked and ready to place on screen, keeping the scale of the standard 1200 × 1502
/// frame and reaching further to its side when the image is wider.
#[derive(Clone)]
pub struct Worn {
    pub image: Handle<Image>,
    size: UVec2,
    reach: Reach,
}

impl Worn {
    /// Places this portrait where a standard 1200 × 1502 portrait has its left edge at `left`, its
    /// top at `top` and its width `width`. A wider portrait keeps the same height and scale and
    /// reaches further to its [`Reach`] side.
    pub fn place(&self, left: f32, top: f32, width: f32) -> Node {
        covering(self.area(left, top, width))
    }

    /// The same for a member at the table, with the point that they stand on, seen from the middle of the picture. It
    /// lies below the middle of a standard portrait, however far this one reaches out.
    pub fn stands(&self, left: f32, top: f32, width: f32) -> (Node, Vec2) {
        let area = self.area(left, top, width);
        let foot = Vec2::new(left + 0.5 * width, area.max.y);
        (covering(area), foot - area.center())
    }

    fn area(&self, left: f32, top: f32, width: f32) -> Rect {
        let height = width * STANDARD_HEIGHT / STANDARD_WIDTH;
        let wide =
            width * (self.size.x as f32 * STANDARD_HEIGHT) / (self.size.y as f32 * STANDARD_WIDTH);
        let left = match self.reach {
            Reach::Right => left,
            Reach::Left => left - (wide - width),
        };
        Rect::new(left, top, left + wide, top + height)
    }

    /// Places it on the tile of a row between hands, which is so wide.
    pub fn on_a_tile(&self, tile: f32) -> Node {
        covering(self.area_on_a_tile(tile))
    }

    /// Where the whole picture lies when a tile that is so wide shows the head. The tile was laid out for the
    /// earlier 1200 × 1440 frame.
    fn area_on_a_tile(&self, tile: f32) -> Rect {
        let [left, top, width] = [-20.0, -18.0, 149.0].map(|it| it / 108.0 * tile);
        self.area(left, top - width * PAINTED_HEADROOM, width)
    }
}

/// The pictures of all members for as long as Help stays open: what each wears when it opens, and whoever has
/// left since the hand as they usually look.
pub fn when_help_opens(table: &Table) -> BTreeMap<Seat, Portrait> {
    let pictures = MEMBERS.into_iter().filter_map(|seat| {
        let usual = || Some(table.portraits(seat)?.at_ease);
        Some((seat, on_show(table, seat).or_else(usual)?))
    });
    pictures.collect()
}

/// The same picture, once it is unpacked.
pub fn in_help(table: &Table, art: &Art, seat: Seat) -> Option<Worn> {
    worn(art, seat, *table.faces_in_help.get(&seat)?)
}

/// The picture of somebody in a row of Help, or the owner's own, and where it lies when a standard one has its
/// left edge and its top here and is so wide.
pub fn in_a_row(
    table: &Table,
    art: &Art,
    seat: Seat,
    left: f32,
    top: f32,
    width: f32,
) -> Option<(Handle<Image>, Rect)> {
    if seat == YOU {
        let size = Vec2::new(width, width * YOURS.y / YOURS.x);
        let area = Rect::from_corners(Vec2::new(left, top), Vec2::new(left, top) + size);
        return Some((
            art.you.clone().expect("the owner's picture, unpacked"),
            area,
        ));
    }
    let worn = in_help(table, art, seat)?;
    let area = worn.area(left, top, width);
    Some((worn.image, area))
}

/// What whoever sits at this place on show wears there. An empty place has no picture, and neither has a
/// member who brought none along. In the hall nobody sits yet.
fn on_show(table: &Table, seat: Seat) -> Option<Portrait> {
    if table.hall().is_some() {
        return None;
    }
    let face = table.face(seat)?;
    let to_owner = table
        .unread()
        .filter(|line| line.by == seat)
        .is_some_and(|line| line.to.seats() == [YOU]);
    Some(table.portraits(seat)?.of(face, to_owner))
}

fn worn(art: &Art, seat: Seat, portrait: Portrait) -> Option<Worn> {
    let (image, size) = art.brought.worn(portrait.of_seat(seat))?;
    Some(Worn {
        image,
        size,
        reach: portrait.reach,
    })
}

/// The picture at this place on show.
pub fn portrait(table: &Table, art: &Art, seat: Seat) -> Option<Worn> {
    worn(art, seat, on_show(table, seat)?)
}

/// The picture of this member on the wall and on their page, whether they come tonight or not.
pub fn at_ease(art: &Art, seat: Seat, member: &Expected) -> Option<Worn> {
    worn(art, seat, member.portraits.as_ref()?.at_ease)
}

/// The line around a round face, and what lies behind the owner's.
const RING: Color = Color::srgb_u8(0x6b, 0x4a, 0x1c);
const BEHIND_YOURS: Color = Color::srgb_u8(0xe3, 0xb6, 0x59);

/// How large the owner's picture is.
const YOURS: Vec2 = Vec2::new(1200.0, 1502.0);

/// Unpacks the owner's picture, which hides their face, unless that has been done.
pub fn unpack_yours(art: &mut Art, images: &mut Assets<Image>) {
    art.you.get_or_insert_with(|| {
        let bytes = painting!("you");
        let mut you = art::read(bytes, "you");
        art::clear_the_fringe(&mut you);
        art::add_smaller_copies(&mut you);
        images.add(you)
    });
}

/// A round face, cut as in the rows between hands: this picture of a member, or the owner behind two cards. A
/// member who brought no picture along has the first letter of their name.
pub fn round(
    parent: &mut Parent,
    table: &Table,
    art: &Art,
    seat: Seat,
    worn: Option<Worn>,
    area: Rect,
) {
    let width = area.width();
    let (fill, picture) = match seat {
        YOU => {
            let you = art.you.clone().expect("the owner's picture, unpacked");
            let height = 1.38 * width * YOURS.y / YOURS.x;
            // The middle of the cards.
            let corner = Vec2::new(0.5 * width - 0.69 * width, 0.5 * width - 0.45 * height);
            let drawn = Rect::from_corners(corner, corner + Vec2::new(1.38 * width, height));
            (BEHIND_YOURS, Some((you, YOURS, drawn)))
        }
        _ => {
            let drawn = worn.map(|it| {
                let drawn = it.area_on_a_tile(width);
                (it.image, it.size.as_vec2(), drawn)
            });
            (BEHIND_A_FACE, drawn)
        }
    };
    let ring = 0.035 * width;
    let node = centred(covering(area.inflate(ring)));
    parent
        .spawn(shape(node, 0.5 * width + ring, fill, ring, RING))
        .insert(Control("round face"))
        .with_children(|face| {
            let Some((image, size, drawn)) = picture else {
                let name = &table.help().names[&seat];
                let letter: String = name.chars().take(1).collect();
                placed(face, heading(0.66 * width, WHITE, &letter), letter);
                return;
            };
            // The part of the picture that lies on the face. A clipped picture would keep its corners.
            let by = size / drawn.size();
            let shows = Rect::from_corners(-drawn.min * by, (Vec2::splat(width) - drawn.min) * by);
            let image = ImageNode {
                image_mode: NodeImageMode::Stretch,
                rect: Some(shows),
                ..ImageNode::new(image)
            };
            let round = Node {
                border_radius: BorderRadius::all(percent(50)),
                ..covering(Rect::from_corners(Vec2::ZERO, Vec2::splat(width)))
            };
            face.spawn((round, image, Pickable::IGNORE));
        });
}

/// The faces that may come on show next, and the surest first. Everybody has one that stands once their line is read
/// or what they did is on show. Anybody at the table may begin to think, whoever thinks speaks or dozes off after
/// it, and whoever takes their seat does so with a face that can stand.
fn may_come(table: &Table) -> Vec<Packed> {
    let here = MEMBERS.into_iter();
    let here = here.filter_map(|seat| Some((seat, table.portraits(seat)?)));
    let stands = here.clone();
    let stands =
        stands.filter_map(|(seat, it)| Some((seat, it.of(table.face_to_come(seat)?, false))));
    let thoughtful = here.clone().map(|(seat, it)| (seat, it.thinking));
    let sit_down = here.clone().filter(|(seat, _)| sits_down(table, *seat));
    let first = sit_down.flat_map(|(seat, it)| it.that_can_stand().map(move |face| (seat, face)));
    let think = here.filter(|(seat, _)| thinks(table, *seat));
    let after = think.flat_map(|(seat, it)| it.after_thinking().map(move |face| (seat, *face)));
    let faces = stands.chain(thoughtful).chain(first).chain(after);
    faces.map(|(seat, face)| face.of_seat(seat)).collect()
}

fn thinks(table: &Table, seat: Seat) -> bool {
    table.face(seat) == Some(Face::Thinking)
}

/// Whether this member has been asked to take their seat, and has not done it yet.
fn sits_down(table: &Table, seat: Seat) -> bool {
    matches!(table.arrival(seat), Some(Arrival::TakingTheirSeat(_)))
}

/// Unpacks each picture before the first time that it is drawn, which any change to the table or
/// the talk brings about. All of them together would hold up the start of the window, so those that somebody may
/// wear next are read beside the drawing.
pub fn unpack(
    table: Res<Table>,
    talk: Res<Talk>,
    mut art: ResMut<Art>,
    mut images: ResMut<Assets<Image>>,
) {
    if !table.is_changed() && !talk.is_changed() {
        return;
    }
    for seat in MEMBERS {
        if let Some(portrait) = on_show(&table, seat) {
            art.brought.unpack(&mut images, portrait.of_seat(seat));
        }
    }
    // While nobody chooses one they stay as they are: the line of whoever did last may still wait for the chips.
    let chooses = |seat| thinks(&table, seat) || sits_down(&table, seat);
    let somebody_chooses = || MEMBERS.into_iter().any(chooses);
    if table.hall().is_none() && (art.brought.has_none_ahead() || somebody_chooses()) {
        art.brought.read_ahead(may_come(&table));
    }
    if table.help_open && table.help().outcome.is_some() {
        for (seat, portrait) in &table.faces_in_help {
            art.brought.unpack(&mut images, portrait.of_seat(*seat));
        }
    }
    // On the wall they all hang at once.
    let Some(hall) = table.hall() else {
        return;
    };
    for seat in MEMBERS {
        let there = hall.on_the_wall(seat);
        for theirs in there.filter_map(|(_, it, _)| it.portraits.as_ref()) {
            art.brought
                .unpack(&mut images, theirs.at_ease.of_seat(seat));
        }
    }
}
