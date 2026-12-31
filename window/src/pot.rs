//! The pot in the middle of the table, as in `art/rounds/08-pot-and-movement`: every bet is in it at once, and
//! its amount stands on it. The chips lie as they came to rest after falling into it. A large amount has fewer
//! chips than it says, so only the number tells it.

use bevy::prelude::*;
use poker_unfolded::{Chips, Event, Seat, View};

use crate::art::{self, Art, WHITE};
use crate::chip::{self, Chip, Opening, Paint, RADIUS};
use crate::fall::{self, Throw};
use crate::named::Control;
use crate::paint::{Parent, at, centred, set, shaded, shadow};
use crate::play::Table;

macro_rules! painting {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../art/rounds/08-pot-and-movement/elements/",
            $name,
            ".png"
        ))
    };
}

/// How large the painting is, and the opening of the pot on it.
const PAINTING: Vec2 = Vec2::new(1100.0, 642.0);
const OPENING: Opening = Opening {
    middle: Vec2::new(552.0, 254.0),
    half: Vec2::new(411.0, 164.0),
};

/// Its left edge, its foot and its width.
const PLACE: (f32, f32, f32) = (1340.0, 1420.0, 392.0);

/// Where the pot is on the still. Chips can lie higher.
pub const AREA: Rect = Rect {
    min: Vec2::new(PLACE.0, PLACE.1 - PLACE.2 * PAINTING.y / PAINTING.x),
    max: Vec2::new(PLACE.0 + PLACE.2, PLACE.1),
};

/// The number of the member across ends here. Chips that would cover it are tossed in once more.
const HIGHEST: f32 = 1162.0;

/// The middle of the pot's rim on the still.
pub const MIDDLE: Vec2 = Vec2::new(
    AREA.min.x + OPENING.middle.x * PLACE.2 / PAINTING.x,
    AREA.min.y + OPENING.middle.y * PLACE.2 / PAINTING.x,
);

/// Where the chips of each member leave, beside their number.
fn leaves(seat: Seat) -> Vec2 {
    match seat {
        Seat::A => Vec2::new(455.0, 1322.0),
        Seat::B => Vec2::new(392.0, 1222.0),
        Seat::C => Vec2::new(1300.0, 1170.0),
        Seat::D => Vec2::new(2462.0, 1222.0),
    }
}

/// How many chips show an amount.
fn shown(amount: Chips) -> usize {
    const MOST: f64 = 90.0;
    let amount = f64::from(amount);
    (3.0 * amount.powf(0.55)).round().min(MOST).min(amount) as usize
}

/// The amount in the pot after an event that changed it, and whose chips came in, if any did.
#[derive(Clone, Copy, PartialEq)]
struct Change {
    /// Which event of the hand it is.
    event: usize,
    from: Option<Seat>,
    amount: Chips,
}

/// Every change of the pot in the hand so far.
fn changes(view: &View) -> Vec<Change> {
    let mut amount = 0;
    let events = view.history.iter().enumerate();
    let changes = events.filter_map(|(event, happened)| {
        let from = match happened {
            Event::BlindPosted {
                seat,
                amount: blind,
                ..
            } => {
                amount += blind;
                Some(*seat)
            }
            Event::Acted { seat, cost, .. } if cost.to_add > 0 => {
                amount += cost.to_add;
                Some(*seat)
            }
            Event::Returned(back) => {
                amount -= back.amount;
                None
            }
            Event::PotAwarded(awarded) => {
                amount -= awarded.pot.amount;
                None
            }
            _ => return None,
        };
        Some(Change {
            event,
            from,
            amount,
        })
    });
    changes.collect()
}

/// The pictures, and how the chips lay after every change of the hand on show.
#[derive(Default)]
pub struct Pot {
    pictures: Option<Pictures>,
    hand: u32,
    piles: Vec<(Change, Vec<Chip>)>,
    /// The chips of the moment on show, in the order in which they are drawn, and how each is painted.
    on_show: Vec<(Chip, Handle<Paint>)>,
}

#[derive(Clone)]
struct Pictures {
    pot: Handle<Image>,
    /// What of the pot lies before the chips in it.
    front: Handle<Image>,
    face: Handle<Image>,
}

impl Pictures {
    fn unpacked(images: &mut Assets<Image>) -> Pictures {
        let mut pot = art::read(painting!("pot"), "pot");
        clear_the_fringe(&mut pot);
        let mut front = pot.clone();
        cut_to_the_front(&mut front);
        let mut add = |mut picture: Image| {
            art::add_smaller_copies(&mut picture);
            images.add(picture)
        };
        Pictures {
            pot: add(pot),
            front: add(front),
            face: art::picture(images, painting!("chip-face"), "the face of a chip"),
        }
    }
}

fn pixels(picture: &mut Image) -> &mut [[u8; 4]] {
    let bytes = picture.data.as_mut().expect("its pixels");
    bytes.as_chunks_mut().0
}

/// The faintest pixels around the painted pot are nearly white, and would show as specks on the felt.
fn clear_the_fringe(pot: &mut Image) {
    for pixel in pixels(pot).iter_mut().filter(|it| it[3] < 64) {
        *pixel = [0; 4];
    }
}

/// Leaves only what lies in front of the opening.
fn cut_to_the_front(pot: &mut Image) {
    let width = pot.width() as usize;
    for (index, [.., alpha]) in pixels(pot).iter_mut().enumerate() {
        let at = Vec2::new((index % width) as f32, (index / width) as f32) + 0.5;
        let to = (at - OPENING.middle) / OPENING.half;
        // How many pixels it lies outside the lower half of the rim.
        let outside = (to.length() - 1.0) * OPENING.half.y;
        let shows = if to.y < 0.0 {
            0.0
        } else {
            (outside + 0.5).clamp(0.0, 1.0)
        };
        *alpha = (shows * f32::from(*alpha)).round() as u8;
    }
}

impl Pot {
    /// The pile of this moment. What is known of the hand already stays as it is.
    fn pile(&mut self, view: &View) -> &[Chip] {
        let hand = view.moment.hand;
        if self.hand != hand {
            self.hand = hand;
            self.piles.clear();
        }
        let changes = changes(view);
        for (index, change) in changes.iter().enumerate() {
            if self.piles.get(index).is_some_and(|it| it.0 == *change) {
                continue;
            }
            self.piles.truncate(index);
            let lay = self.piles.last().map_or(&[][..], |it| &it.1);
            self.piles.push((*change, change.pile(hand, lay)));
        }
        match changes.len() {
            0 => &[],
            count => &self.piles[count - 1].1,
        }
    }

    #[cfg(any(test, feature = "undrawn"))]
    pub fn pictures(&self) -> impl Iterator<Item = &Handle<Image>> {
        self.pictures.iter().flat_map(|it| [&it.pot, &it.front])
    }
}

impl Change {
    /// How the chips lie after it, if they lay so before.
    fn pile(&self, hand: u32, lay: &[Chip]) -> Vec<Chip> {
        let chips = shown(self.amount);
        let Some(from) = self.from.filter(|_| chips > lay.len()) else {
            return without_the_highest(lay, lay.len().saturating_sub(chips));
        };
        // Nothing else may make a difference, least of all the cards or how they were shuffled.
        let number = u64::from(hand) << 48 ^ (self.event as u64) << 32 ^ u64::from(self.amount);
        fall::after(
            lay,
            &Throw {
                from: leaves(from),
                chips: chips - lay.len(),
                number,
                highest: HIGHEST,
            },
        )
    }
}

/// Chips that leave the pot are taken from the top.
fn without_the_highest(lay: &[Chip], leave: usize) -> Vec<Chip> {
    let mut from_the_top: Vec<usize> = (0..lay.len()).collect();
    from_the_top.sort_by(|one, other| lay[*other].at.y.total_cmp(&lay[*one].at.y));
    let gone = &from_the_top[..leave];
    let stay = lay
        .iter()
        .enumerate()
        .filter(|(index, _)| !gone.contains(index));
    stay.map(|(_, chip)| *chip).collect()
}

/// Lets the chips of the moment on show fall, before it is drawn.
pub fn fill(
    table: Res<Table>,
    mut art: ResMut<Art>,
    mut images: ResMut<Assets<Image>>,
    mut paints: ResMut<Assets<Paint>>,
) {
    if !table.is_changed() || table.hall().is_some() || table.is_arriving() {
        return;
    }
    let pot = &mut art.pot;
    let pictures = pot
        .pictures
        .get_or_insert_with(|| Pictures::unpacked(&mut images));
    let face = pictures.face.clone();
    let pile = pot.pile(table.view()).to_vec();
    if pot.on_show.len() == pile.len() && pot.on_show.iter().all(|(chip, _)| pile.contains(chip)) {
        return;
    }
    let opening = Opening {
        middle: MIDDLE,
        half: OPENING.half * AREA.width() / PAINTING.x,
    };
    let painted = pile.iter().enumerate().map(|(index, chip)| {
        // No two emblems beside each other stand alike.
        let askew = ((index * 37 % 41) as f32 - 20.0) / 20.0 * 0.42;
        let paint = Paint::of(chip, face.clone(), buried(chip, &pile), askew, &opening);
        (*chip, paints.add(paint))
    });
    let mut on_show: Vec<_> = painted.collect();
    let depth = |chip: &Chip| chip.at.y + 0.05 * chip.at.z;
    on_show.sort_by(|(one, _), (other, _)| {
        let first = is_over_the_rim(one).cmp(&is_over_the_rim(other));
        first.then(depth(one).total_cmp(&depth(other)))
    });
    pot.on_show = on_show;
}

/// Whether the front of the pot leaves this chip uncovered.
fn is_over_the_rim(chip: &Chip) -> bool {
    chip.at.y >= 0.25
}

/// How much of the light the chips over this one take away.
fn buried(chip: &Chip, pile: &[Chip]) -> f32 {
    const NEAR: f32 = 1.8 * RADIUS;
    let over = pile.iter().map(|other| other.at - chip.at);
    let over = over.filter(|it| it.y > 0.25 && it.xz().length() < NEAR);
    let taken: f32 = over
        .map(|it| it.y.min(1.0) * (1.0 - it.xz().length() / NEAR))
        .sum();
    (0.085 * taken).min(0.30)
}

/// Whether the pot is still on the table. It is gone once all of it has gone to whoever won it.
pub fn is_there(view: &View) -> bool {
    view.settlement.is_none()
}

/// The pot with its chips and its amount.
pub fn draw(parent: &mut Parent, art: &Art, view: &View) {
    let Some(pictures) = art.pot.pictures.as_ref().filter(|_| is_there(view)) else {
        return;
    };
    let (width, height) = (AREA.width(), AREA.height());
    let whole = |picture: &Handle<Image>| {
        let image = ImageNode {
            image_mode: NodeImageMode::Stretch,
            ..ImageNode::new(picture.clone())
        };
        (at(0.0, 0.0, width, height), image, Pickable::IGNORE)
    };
    let pot = at(AREA.min.x, AREA.min.y, width, height);
    parent
        .spawn((pot, Control("pot"), Pickable::IGNORE))
        .with_children(|pot| {
            // Its shadow on the table.
            pot.spawn((
                Node {
                    border_radius: BorderRadius::all(percent(50)),
                    ..at(0.13 * width, 0.36 * height, 0.74 * width, 0.62 * height)
                },
                BoxShadow(vec![shadow(12.0, 28.0, Color::BLACK.with_alpha(0.83))]),
                Pickable::IGNORE,
            ));
            pot.spawn(whole(&pictures.pot));
            let chips = &art.pot.on_show;
            let (inside, over) =
                chips.split_at(chips.partition_point(|(chip, _)| !is_over_the_rim(chip)));
            for (chip, paint) in inside {
                chip::draw(pot, AREA.min, chip, paint);
            }
            pot.spawn(whole(&pictures.front));
            for (chip, paint) in over {
                chip::draw(pot, AREA.min, chip, paint);
            }
            let amount = view.pot.total();
            if amount > 0 {
                number(pot, amount);
            }
        });
}

/// The amount on the front of the pot, as large as that allows.
fn number(pot: &mut Parent, amount: Chips) {
    let (width, height) = (AREA.width(), AREA.height());
    let amount = amount.to_string();
    let set = set(0.17 * width, 900, WHITE).fitted_to(0.62 * width, &amount);
    let line = centred(at(0.0, 0.70 * height, width, 0.18 * width));
    pot.spawn((line, Pickable::IGNORE)).with_children(|line| {
        line.spawn((
            Text::new(amount),
            TextLayout::no_wrap(),
            set.own_line().font(),
            shaded(set),
            Pickable::IGNORE,
        ));
    });
}
