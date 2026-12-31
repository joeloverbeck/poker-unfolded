//! The main pot in the middle of the table and the pan of each side pot beside it, as in
//! `art/rounds/08-pot-and-movement`. Every bet is in them at once, and the amount of each stands on it. The
//! faces beside a pan are those who can win it. The main pot has none.
//!
//! The chips lie as they came to rest after falling in. A large amount has fewer chips than it says, so only the
//! number tells it.
//!
//! The game says which pots there are, who can win each, and who can still play for the chips that nobody has
//! matched. All that is decided here is where those chips lie.

use bevy::prelude::*;
use poker_unfolded::{Chips, Event, Moment, Seat, View};
use poker_words::YOU;

use crate::art::{self, Art, WHITE};
use crate::chip::{self, Chip, Paint, RADIUS};
use crate::fall::{self, Throw};
use crate::named::Control;
use crate::paint::{Parent, at, centred, covering, set, shaded, shadow};
use crate::play::Table;
use crate::portraits;
use crate::vessel::{PAN, POT, Painted, Place, Vessel, painting};

/// Where the main pot, the pans and their faces stand.
struct Places {
    pot: Place,
    pans: &'static [Place],
    faces: Faces,
}

/// Where the faces beside each pan stand: how far the first is from the left edge of the pan, their top, how wide
/// each is, and how far it is from one to the next.
struct Faces {
    beside: f32,
    top: f32,
    width: f32,
    step: f32,
}

const fn place(left: f32, foot: f32, width: f32) -> Place {
    Place { left, foot, width }
}

/// The main pot alone, with one side pot, and with two. Four members never make more.
const PLACES: [Places; 3] = [
    Places {
        pot: place(1340.0, 1420.0, 392.0),
        pans: &[],
        faces: BESIDE_ONE,
    },
    Places {
        pot: place(1124.0, 1416.0, 385.0),
        pans: &[place(1560.0, 1416.0, 330.0)],
        faces: BESIDE_ONE,
    },
    Places {
        pot: place(1124.0, 1416.0, 300.0),
        // The second leaves room for three faces beside the first, and stays there when one of them folds.
        pans: &[place(1450.0, 1416.0, 240.0), place(1824.0, 1416.0, 240.0)],
        faces: Faces {
            beside: 172.0,
            top: 1364.0,
            width: 46.0,
            step: 56.0,
        },
    },
];

const BESIDE_ONE: Faces = Faces {
    beside: 240.0,
    top: 1346.0,
    width: 62.0,
    step: 76.0,
};

/// The number of the member across ends here. Chips that would cover it are tossed in once more.
const NUMBER_ENDS: f32 = 1162.0;

impl Places {
    /// The places when so many pots stand on the table.
    fn of(pots: usize) -> &'static Places {
        &PLACES[pots.clamp(1, PLACES.len()) - 1]
    }

    /// What this pot is, counted from the main pot, and where it stands.
    fn stands(&self, index: usize) -> (&'static Vessel, &Place) {
        match index.checked_sub(1) {
            None => (&POT, &self.pot),
            Some(side) => (&PAN, &self.pans[side]),
        }
    }
}

/// How high chips may lie in this pot, counted from the main pot, while it stands here. Once another one goes,
/// it may stand larger with the same chips, and they must not cover the number then either.
fn highest(index: usize, place: &Place) -> f32 {
    let (_, largest) = Places::of(index + 1).stands(index);
    place.foot - (largest.foot - NUMBER_ENDS) * place.width / largest.width
}

/// Where the chips of each member leave, beside their number.
fn leaves(seat: Seat) -> Vec2 {
    match seat {
        Seat::A => Vec2::new(455.0, 1322.0),
        Seat::B => Vec2::new(392.0, 1222.0),
        Seat::C => Vec2::new(1300.0, 1170.0),
        Seat::D => Vec2::new(2462.0, 1222.0),
    }
}

/// How many chips show the amount of this pot, counted from the main pot. A side pot has half as many as a main
/// pot of its size.
fn shown(index: usize, amount: Chips) -> usize {
    const MOST: f64 = 90.0;
    let half = if index == 0 { 1.0 } else { 0.5 };
    let chips = 3.0 * f64::from(amount).powf(0.55);
    (half * chips.min(MOST).min(f64::from(amount))).round() as usize
}

/// What lies in the pot or in a pan, and who can win it.
#[derive(Clone, Default)]
struct Held {
    amount: Chips,
    eligible: Vec<Seat>,
}

/// What the main pot and each side pot hold, and how many unmatched chips have a pan of their own after them.
/// `had_a_pan` says that of the moment before.
fn held(view: &View, had_a_pan: Option<Chips>) -> (Vec<Held>, Option<Chips>) {
    let pots = view.pots.iter().map(|pot| Held {
        amount: pot.amount,
        eligible: pot.eligible.clone(),
    });
    let mut held: Vec<Held> = pots.collect();
    let Some(unmatched) = &view.unmatched else {
        return (held, None);
    };
    let can_play = |seat: &Seat| unmatched.eligible.contains(seat);
    let have_a_pan = match held.last() {
        None => false,
        // Nobody else can play for them any more, so they stay where they are. When some of them have just been
        // matched, the pan that they had is the last pot now.
        Some(_) if unmatched.eligible == [unmatched.seat] => had_a_pan == Some(unmatched.amount),
        Some(last) => !last.eligible.iter().all(can_play),
    };
    match held.last_mut() {
        Some(last) if !have_a_pan => last.amount += unmatched.amount,
        _ => held.push(Held {
            amount: unmatched.amount,
            eligible: unmatched.eligible.clone(),
        }),
    }
    (held, have_a_pan.then_some(unmatched.amount))
}

/// The pots after an event of the hand, from the main pot up, and how their chips lie then.
struct After {
    event: Event,
    held: Vec<Held>,
    /// So many unmatched chips lie in the last pan and have it to themselves.
    have_a_pan: Option<Chips>,
    /// They stand in the places of so many pots. While one after the other goes to its winner, those that are
    /// left keep their places.
    places: usize,
    piles: Vec<Vec<Chip>>,
}

impl After {
    fn new(event: &Event, view: &View, before: Option<&After>) -> After {
        let (held, have_a_pan) = held(view, before.and_then(|it| it.have_a_pan));
        let places = match (event, before) {
            (Event::PotAwarded(_), Some(before)) => before.places,
            _ => held.len(),
        };
        let from = match event {
            Event::BlindPosted { seat, .. } | Event::Acted { seat, .. } => Some(leaves(*seat)),
            _ => None,
        };
        // Nothing else may make a difference to a fall, least of all the cards or how they were shuffled.
        let Moment { hand, position } = view.moment;
        let number = u64::from(hand) << 48 ^ (position as u64) << 32;
        let lay = before.map_or(Vec::new(), |it| it.lay(held.len(), have_a_pan.is_some()));
        let piles = held.iter().enumerate().map(|(index, pot)| {
            let lay = lay.get(index).copied().unwrap_or_default();
            let chips = shown(index, pot.amount);
            let Some(from) = from.filter(|_| chips > lay.len()) else {
                return without_the_highest(lay, lay.len().saturating_sub(chips));
            };
            let (vessel, place) = Places::of(places).stands(index);
            let throw = Throw {
                into: &vessel.inside,
                seen: vessel.seen(place),
                from,
                chips: chips - lay.len(),
                number: number ^ (index as u64) << 44 ^ u64::from(pot.amount),
                highest: highest(index, place),
            };
            fall::after(lay, &throw)
        });
        let piles = piles.collect();
        After {
            event: event.clone(),
            held,
            have_a_pan,
            places,
            piles,
        }
    }

    /// How the chips of so many pots lay before, from the main pot up.
    fn lay(&self, pots: usize, have_a_pan: bool) -> Vec<&[Chip]> {
        let mut lay: Vec<&[Chip]> = self.piles.iter().map(|it| &**it).collect();
        // Unmatched chips that still have their pan stay in it, and a new side pot comes before it.
        if have_a_pan && self.have_a_pan.is_some() {
            let pan = lay.pop().unwrap_or_default();
            lay.resize(pots - 1, &[]);
            lay.push(pan);
        }
        lay
    }
}

/// Chips that leave a pot are taken from the top.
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

/// The pictures, and what lay in the pots after every event of the hand on show.
#[derive(Default)]
pub struct Pots {
    pot: Option<Painted>,
    /// From the first side pot on.
    pan: Option<Painted>,
    face: Option<Handle<Image>>,
    hand: u32,
    after: Vec<After>,
    /// Those of the moment on show, from the main pot up.
    on_show: Vec<OnShow>,
}

struct OnShow {
    vessel: &'static Vessel,
    place: Place,
    /// Where the faces beside it stand. The main pot has none.
    faces: Option<&'static Faces>,
    held: Held,
    /// Its chips in the order in which they are drawn, and how each is painted.
    chips: Vec<(Chip, Handle<Paint>)>,
}

impl Pots {
    /// The pots of the moment on show, if anything has happened in its hand. What is known of the hand already
    /// stays as it is.
    fn of_the_moment(&mut self, table: &Table) -> Option<&After> {
        let view = table.view();
        let hand = view.moment.hand;
        if self.hand != hand {
            self.hand = hand;
            self.after.clear();
        }
        for (index, event) in view.history.iter().enumerate() {
            if self.after.get(index).is_some_and(|it| it.event == *event) {
                continue;
            }
            self.after.truncate(index);
            let position = index + 1;
            let then = table.view_then(Moment { hand, position });
            let then = then.expect("a moment that was on show");
            let after = After::new(event, &then, self.after.last());
            self.after.push(after);
        }
        self.after.get(view.history.len().checked_sub(1)?)
    }

    /// Where the main pot begins on the still, and where the last pot that is still there ends with its faces.
    pub fn ends(&self) -> (f32, f32) {
        let begins = self.on_show.first().map(|it| it.place.left);
        let ends = self.on_show.last().map(OnShow::ends);
        begins.zip(ends).expect("the pot on show")
    }

    #[cfg(any(test, feature = "undrawn"))]
    pub fn pictures(&self) -> impl Iterator<Item = &Handle<Image>> {
        let painted = self.pot.iter().chain(&self.pan);
        painted.flat_map(|it| [&it.whole, &it.front])
    }
}

impl OnShow {
    /// Who can win a side pot, from the owner's left around the table, with the owner last, and where the face of
    /// each stands.
    fn faces(&self) -> Vec<(Seat, Rect)> {
        let Some(faces) = self.faces else {
            return Vec::new();
        };
        let mut seats = self.held.eligible.clone();
        seats.sort_by_key(|seat| *seat == YOU);
        let Faces {
            beside,
            top,
            width,
            step,
        } = *faces;
        let place = |index: usize| {
            let left = self.place.left + beside + step * index as f32;
            Rect::new(left, top, left + width, top + width)
        };
        let faces = seats.into_iter().enumerate();
        faces.map(|(index, seat)| (seat, place(index))).collect()
    }

    fn ends(&self) -> f32 {
        let faces = self.faces();
        let last = faces.last().map(|(_, area)| area.max.x);
        last.unwrap_or(self.place.left + self.place.width)
    }
}

/// Lets the chips of the moment on show fall, before they are drawn.
pub fn fill(
    table: Res<Table>,
    mut art: ResMut<Art>,
    mut images: ResMut<Assets<Image>>,
    mut paints: ResMut<Assets<Paint>>,
) {
    if !table.is_changed() || table.hall().is_some() || table.is_arriving() {
        return;
    }
    let images = &mut *images;
    let pots = &mut art.pots;
    pots.pot.get_or_insert_with(|| POT.unpacked(images));
    let chip_face = || art::picture(images, painting!("chip-face"), "the face of a chip");
    let face = pots.face.get_or_insert_with(chip_face).clone();
    let (held, places, piles) = match pots.of_the_moment(&table) {
        Some(after) => (after.held.clone(), after.places, after.piles.clone()),
        None => default(),
    };
    // The main pot stands there before anything lies in it.
    let count = held.len().max(1);
    let (mut held, mut piles) = (held.into_iter(), piles.into_iter());
    let places = Places::of(places);
    let mut were = std::mem::take(&mut pots.on_show).into_iter();
    for index in 0..count {
        let (vessel, place) = places.stands(index);
        let pile = piles.next().unwrap_or_default();
        let were = were.next().map(|it| it.chips).unwrap_or_default();
        let same = were.len() == pile.len() && were.iter().all(|(chip, _)| pile.contains(chip));
        let chips = match same {
            true => were,
            false => painted(vessel, &pile, &face, &mut paints),
        };
        pots.on_show.push(OnShow {
            vessel,
            place: *place,
            faces: (index > 0).then_some(&places.faces),
            held: held.next().unwrap_or_default(),
            chips,
        });
    }
    if count > 1 {
        pots.pan.get_or_insert_with(|| PAN.unpacked(images));
        portraits::unpack_yours(&mut art, images);
    }
}

/// These chips in the order in which they are drawn, and how each is painted.
fn painted(
    vessel: &Vessel,
    pile: &[Chip],
    face: &Handle<Image>,
    paints: &mut Assets<Paint>,
) -> Vec<(Chip, Handle<Paint>)> {
    let painted = pile.iter().enumerate().map(|(index, chip)| {
        // No two emblems beside each other stand alike.
        let askew = ((index * 37 % 41) as f32 - 20.0) / 20.0 * 0.42;
        let buried = buried(chip, pile);
        let paint = Paint::of(chip, face.clone(), buried, askew, vessel.as_painted());
        (*chip, paints.add(paint))
    });
    let mut painted: Vec<_> = painted.collect();
    let depth = |chip: &Chip| chip.at.y + 0.05 * chip.at.z;
    painted.sort_by(|(one, _), (other, _)| {
        let first = is_over_the_rim(one).cmp(&is_over_the_rim(other));
        first.then(depth(one).total_cmp(&depth(other)))
    });
    painted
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

/// Whether there is still a pot on the table. The last one is gone once it has gone to whoever won it.
pub fn is_there(view: &View) -> bool {
    view.settlement.is_none()
}

/// The pots with their chips, their amounts and the faces beside them.
pub fn draw(parent: &mut Parent, art: &Art, table: &Table) {
    if !is_there(table.view()) {
        return;
    }
    let pots = &art.pots;
    for on_show in &pots.on_show {
        let (name, painted) = match on_show.faces {
            None => ("pot", &pots.pot),
            Some(_) => ("pan", &pots.pan),
        };
        let painted = painted.as_ref().expect("its pictures, unpacked");
        vessel(parent, name, painted, on_show);
        for (seat, area) in on_show.faces() {
            portraits::round(parent, table, art, seat, area);
        }
    }
}

fn vessel(parent: &mut Parent, name: &'static str, painted: &Painted, on_show: &OnShow) {
    let OnShow { vessel, place, .. } = on_show;
    let (area, picture) = (vessel.area(place), vessel.picture(place));
    let size = area.size();
    let seen = vessel.seen(place);
    let whole = |painted: &Handle<Image>| {
        let image = ImageNode {
            image_mode: NodeImageMode::Stretch,
            ..ImageNode::new(painted.clone())
        };
        (covering(picture), image, Pickable::IGNORE)
    };
    parent
        .spawn((covering(area), Control(name), Pickable::IGNORE))
        .with_children(|pot| {
            // Its shadow on the table.
            let half = Vec2::new(0.74 * vessel.number.middle, 0.31);
            let middle = Vec2::new(vessel.number.middle, 0.67);
            let under = Rect::from_center_half_size(middle * size, half * size);
            pot.spawn((
                Node {
                    border_radius: BorderRadius::all(percent(50)),
                    ..covering(under)
                },
                BoxShadow(vec![shadow(12.0, 28.0, Color::BLACK.with_alpha(0.83))]),
                Pickable::IGNORE,
            ));
            pot.spawn(whole(&painted.whole));
            let chips = &on_show.chips;
            let (inside, over) =
                chips.split_at(chips.partition_point(|(chip, _)| !is_over_the_rim(chip)));
            for (chip, paint) in inside {
                chip::draw(pot, area.min, &seen, chip, paint);
            }
            pot.spawn(whole(&painted.front));
            for (chip, paint) in over {
                chip::draw(pot, area.min, &seen, chip, paint);
            }
            if on_show.held.amount > 0 {
                number(pot, vessel, size, on_show.held.amount);
            }
        });
}

/// The amount on the front of a pot that is so large, as large as that allows.
fn number(pot: &mut Parent, vessel: &Vessel, size: Vec2, amount: Chips) {
    let (width, height) = (size.x, size.y);
    let number = &vessel.number;
    let amount = amount.to_string();
    let set = set(0.17 * width, 900, WHITE).fitted_to(number.widest * width, &amount);
    let across = 2.0 * number.middle * width;
    let line = centred(at(0.0, number.top * height, across, number.line * width));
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
