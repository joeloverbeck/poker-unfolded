//! The main pot in the middle of the table and the pan of each side pot beside it, as in
//! `art/rounds/08-pot-and-movement`. Every bet goes straight into them, and the amount of each stands on it. The
//! faces beside a pan are those who can win it. The main pot has none.
//!
//! Each goes to whoever won it with the chips that lie in it, and stands there with a gold glow until the next
//! hand. One that is split is gone. In Help each stands in its winner's row of the page of
//! [`outcome`](crate::outcome) with its amount, and those who split one have a pot each with their own share.
//!
//! The chips lie as they came to rest after falling in. A large amount has fewer chips than it says, so only the
//! number tells it. [`piles`](crate::piles) has them after every event. While they are on their way
//! [`tossed`](crate::tossed) draws the pots.

use std::sync::Arc;

use bevy::prelude::*;
use poker_unfolded::{Chips, Event, Moment, Seat, View};
use poker_words::YOU;

use crate::art::{self, Art, WHITE};
use crate::chip::{self, Chip, Paint, RADIUS, Under};
use crate::lying::{Is, Laid, Looks};
use crate::moving::{Movement, Moving};
use crate::named::Control;
use crate::outcome;
use crate::paint::{Parent, at, centred, covering, set, shaded, shadow};
use crate::piles::{After, Held, Won};
use crate::play::Table;
use crate::portraits;
use crate::table::lines_of_the_headline;
use crate::tossed::{self, Counts, Face};
use crate::tossing::Tossing;
use crate::vessel::{GLOW, PAN, POT, Painted, Place, Vessel, painting};

/// Where the main pot, the pans and their faces stand.
pub struct Places {
    pot: Place,
    pans: &'static [Place],
    faces: Faces,
}

/// Where the faces beside each pan stand: how far the first is from the left edge of the pan, their top, how wide
/// each is, and how far it is from one to the next.
#[derive(Clone, Copy, PartialEq)]
pub struct Faces {
    pub beside: f32,
    pub top: f32,
    pub width: f32,
    pub step: f32,
}

impl Faces {
    /// Who can win the pan that stands here, from the owner's left around the table, with the owner last, and
    /// where the face of each stands.
    fn beside(&self, pan: &Place, held: &Held) -> Vec<(Seat, Rect)> {
        let Faces {
            beside,
            top,
            width,
            step,
        } = *self;
        let mut seats = held.eligible.clone();
        seats.sort_by_key(|seat| *seat == YOU);
        let place = |index: usize| {
            let left = pan.left + beside + step * index as f32;
            Rect::new(left, top, left + width, top + width)
        };
        let faces = seats.into_iter().enumerate();
        faces.map(|(index, seat)| (seat, place(index))).collect()
    }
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

/// Where what somebody has won stands: the pot, or the lowest pan of whoever has won no pot, and up to two pans
/// beside it.
struct AtTheWinner {
    pot: Place,
    /// Its handle is a part of its width, so it is 0.85 times as wide as the pot, as in the middle and on the
    /// board of two winners.
    pan: Place,
    beside: [Place; 2],
}

/// Your place, and that of the member at your left, across and at your right. A pan stands beside the pot where
/// no card that is shown reaches.
static AT_THE_WINNER: [AtTheWinner; 4] = [
    AtTheWinner {
        pot: place(868.0, 1360.0, 262.0),
        pan: place(868.0, 1360.0, 223.0),
        beside: [place(694.0, 1358.0, 160.0), place(520.0, 1358.0, 160.0)],
    },
    AtTheWinner {
        pot: place(230.0, 1356.0, 280.0),
        pan: place(230.0, 1356.0, 238.0),
        beside: [place(524.0, 1354.0, 160.0), place(698.0, 1354.0, 160.0)],
    },
    AtTheWinner {
        pot: place(1396.0, 1286.0, 270.0),
        pan: ABOVE_TWO_LINES,
        beside: [place(1150.0, 1286.0, 230.0), place(905.0, 1286.0, 230.0)],
    },
    AtTheWinner {
        pot: place(2560.0, 1356.0, 280.0),
        pan: place(2560.0, 1356.0, 238.0),
        beside: [place(2386.0, 1354.0, 160.0), place(2212.0, 1354.0, 160.0)],
    },
];

/// The pot or the pan of the member across where the headline below it has two lines.
const ABOVE_TWO_LINES: Place = place(1396.0, 1270.0, 230.0);

impl AtTheWinner {
    fn of(seat: Seat) -> &'static AtTheWinner {
        let [you, left, across, right] = &AT_THE_WINNER;
        match seat {
            Seat::A => you,
            Seat::B => left,
            Seat::C => across,
            Seat::D => right,
        }
    }
}

/// The number of the member across ends here. Chips that would cover it are tossed in once more.
const NUMBER_ENDS: f32 = 1162.0;

impl Places {
    /// The places when so many pots stand on the table.
    pub fn of(pots: usize) -> &'static Places {
        &PLACES[pots.clamp(1, PLACES.len()) - 1]
    }

    /// What this pot is, counted from the main pot, and where it stands.
    pub fn stands(&self, index: usize) -> (&'static Vessel, &Place) {
        let place = match index.checked_sub(1) {
            None => &self.pot,
            Some(side) => &self.pans[side],
        };
        (vessel_of(index), place)
    }
}

/// What this pot is, counted from the main pot.
pub fn vessel_of(index: usize) -> &'static Vessel {
    match index {
        0 => &POT,
        _ => &PAN,
    }
}

/// How high chips may lie in this pot, counted from the main pot, while it stands here. Once another one goes,
/// it may stand larger with the same chips, and they must not cover the number then either.
pub fn highest(index: usize, place: &Place) -> f32 {
    let (_, largest) = Places::of(index + 1).stands(index);
    place.foot - (largest.foot - NUMBER_ENDS) * place.width / largest.width
}

impl After {
    /// The faces beside this pot, counted from the main pot.
    fn faces(&self, index: usize) -> Vec<(Seat, Rect)> {
        let places = Places::of(self.places);
        match self.held.get(index).filter(|_| index > 0) {
            Some(held) => places.faces.beside(places.stands(index).1, held),
            None => Vec::new(),
        }
    }

    /// What this member has won, from the main pot up.
    fn won_by(&self, seat: Seat) -> Vec<&Won> {
        let mut won: Vec<&Won> = self.won.iter().filter(|won| won.by == seat).collect();
        won.sort_by_key(|won| won.index);
        won
    }
}

/// What stands at the winners, and where, over a headline of so many lines.
pub fn at_the_winners(won: &[Won], lines: usize) -> impl Iterator<Item = (&Won, Place)> {
    // One that is split goes to nobody.
    let alone = || won.iter().filter(|won| !won.is_shared);
    alone().map(move |won| {
        let lower = |other: &&Won| other.by == won.by && other.index < won.index;
        let after = alone().filter(lower).count();
        let its = AtTheWinner::of(won.by);
        let place = match after.checked_sub(1) {
            Some(beside) => its.beside[beside],
            None if won.index > 0 => its.pan,
            None if won.by == Seat::C && lines > 1 => ABOVE_TWO_LINES,
            None => its.pot,
        };
        (won, place)
    })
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
    /// How the pots of the last hand come back to the middle.
    back: Option<Arc<Tossing>>,
    /// Those of the moment on show, from the farthest to the nearest.
    on_show: Vec<OnShow>,
    /// Those on Help's page after a hand, while it is open.
    in_help: Vec<OnShow>,
    /// The faces beside the pans while chips are on their way.
    faces: Vec<Face>,
}

/// A pot or a pan as it stands on the table or in Help.
#[derive(Clone, PartialEq)]
pub struct OnShow {
    vessel: &'static Vessel,
    place: Place,
    /// What it holds, in the middle and in Help. At a winner it says nothing of that, and shines.
    holds: Option<Held>,
    /// Where the faces beside it stand. The main pot has none.
    faces: Option<Faces>,
    /// Its chips in the order in which they are drawn, and how each is painted.
    chips: Vec<(Chip, Handle<Paint>)>,
}

impl Pots {
    /// The pots of the moment on show, if anything has happened in its hand. What is known of the hand already
    /// stays as it is.
    fn of_the_moment(&mut self, table: &Table) -> Option<&mut After> {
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
            // The next chips fall on those that lie still.
            if let Some(before) = self.after.last_mut() {
                before.settle();
            }
            let after = After::new(event, &then, self.after.last());
            self.after.push(after);
        }
        self.after.get_mut(view.history.len().checked_sub(1)?)
    }

    /// How the chips of the last event get to where they lie, if it moves any. When the next hand begins, the pots
    /// come back from where they stood in what was seen last.
    pub fn tossing(&mut self, table: &Table, seen: &View) -> Option<Arc<Tossing>> {
        let is_next = table.live_view().moment.hand != seen.moment.hand;
        if is_next && self.hand == seen.moment.hand && seen.settlement.is_some() {
            let last = self.after.last().map(|it| it.back_to_the_middle(seen));
            self.back = last.map(Arc::new);
        }
        match self.of_the_moment(table) {
            Some(after) => after.tossing().cloned(),
            None => self.back.take(),
        }
    }

    /// The face of a chip, unpacked.
    pub fn face(&self) -> Handle<Image> {
        self.face.clone().expect("it is brought out before drawing")
    }

    pub fn faces(&self) -> &[Face] {
        &self.faces
    }

    /// The pictures of the pot or of a pan.
    pub fn painted(&self, vessel: &Vessel) -> &Painted {
        let painted = if *vessel == PAN { &self.pan } else { &self.pot };
        painted.as_ref().expect("its pictures, unpacked")
    }

    #[cfg(any(test, feature = "undrawn"))]
    pub fn pictures(&self) -> impl Iterator<Item = &Handle<Image>> {
        let painted = self.pot.iter().chain(&self.pan);
        painted.flat_map(|it| [&it.whole, &it.front])
    }
}

impl OnShow {
    /// Who can win a side pot, and where the face of each stands. The main pot has none.
    fn faces(&self) -> Vec<(Seat, Rect)> {
        let faces = self.faces.zip(self.holds.as_ref());
        faces.map_or(Vec::new(), |(faces, held)| faces.beside(&self.place, held))
    }

    /// What the tests call it on the table.
    pub fn name(&self) -> &'static str {
        match (self.is_a_pan(), &self.holds) {
            (false, Some(_)) => "pot",
            (false, None) => "won pot",
            (true, Some(_)) => "pan",
            (true, None) => "won pan",
        }
    }

    fn is_a_pan(&self) -> bool {
        *self.vessel == PAN
    }
}

/// The faces beside every pan before an event that moves chips and after it. One that stays beside the same pan goes
/// with it.
fn faces_beside(tossing: &Tossing, before: Option<&After>, after: &After) -> Vec<Face> {
    let stands = tossing.stands().iter().flat_map(|stand| {
        let were = before.zip(stand.was).map(|(it, was)| it.faces(was));
        let mut were = were.unwrap_or_default();
        let are = match stand.after {
            Some(_) => after.faces(stand.index),
            None => Vec::new(),
        };
        let are = are.into_iter().map(|(seat, after)| {
            let was = were.iter().position(|it| it.0 == seat);
            Face {
                seat,
                before: was.map(|it| were.swap_remove(it).1),
                after: Some(after),
            }
        });
        let mut faces: Vec<Face> = are.collect();
        faces.extend(were.into_iter().map(|(seat, before)| Face {
            seat,
            before: Some(before),
            after: None,
        }));
        faces
    });
    stands.collect()
}

/// Brings out what the pots of the moment on show need, before they are drawn. Once nothing moves any more, their
/// chips lie where they have come to rest.
pub fn fill(
    table: Res<Table>,
    moving: Res<Moving>,
    mut art: ResMut<Art>,
    mut images: ResMut<Assets<Image>>,
    mut paints: ResMut<Assets<Paint>>,
) {
    if !(table.is_changed() || moving.is_changed()) {
        return;
    }
    let images = &mut *images;
    let pots = &mut art.pots;
    // All of it in the first picture of the hall, because it takes too long for one in which something moves, and the
    // table comes near as soon as the owner sits down.
    pots.pot.get_or_insert_with(|| POT.unpacked(images));
    pots.pan.get_or_insert_with(|| PAN.unpacked(images));
    let chip_face = || art::picture(images, painting!("chip-face"), "the face of a chip");
    pots.face.get_or_insert_with(chip_face);
    portraits::unpack_yours(&mut art, images);
    if table.hall().is_some() || table.is_arriving() {
        return;
    }
    let pots = &mut art.pots;
    let face = pots.face();
    let were_on_show = std::mem::take(&mut pots.on_show);
    let were_in_help = std::mem::take(&mut pots.in_help);
    // The same chips keep the way they are painted, wherever they stand. Those in Help have their own, because they
    // come and go with its sheet.
    let mut chips_in = |were: &[OnShow], vessel: &'static Vessel, pile: &[Chip]| {
        let same = |it: &OnShow| {
            let same = it.chips.len() == pile.len();
            *it.vessel == *vessel && same && it.chips.iter().all(|it| pile.contains(&it.0))
        };
        match were.iter().find(|it| same(it)) {
            Some(there) => there.chips.clone(),
            None => painted(vessel, pile, &face, &mut paints),
        }
    };
    let mut on_show = Vec::new();
    let mut faces = Vec::new();
    let position = table.view().history.len();
    let mut after = pots.of_the_moment(&table);
    let tossing = moving.movement().and_then(Movement::tossing);
    if let (None, Some(after)) = (tossing, &mut after) {
        after.settle();
    }
    if let (Some(tossing), Some(after)) = (tossing, pots.after.get(position.wrapping_sub(1))) {
        let before = position.checked_sub(2).and_then(|it| pots.after.get(it));
        faces = faces_beside(tossing, before, after);
    }
    let after = position.checked_sub(1).and_then(|it| pots.after.get(it));
    let lines = lines_of_the_headline(table.view());
    let won = after.map_or(&[][..], |it| &it.won);
    for (won, place) in at_the_winners(won, lines) {
        let vessel = vessel_of(won.index);
        on_show.push(OnShow {
            vessel,
            place,
            holds: None,
            faces: None,
            chips: chips_in(&were_on_show, vessel, won.pile()),
        });
    }
    // The main pot stands in the middle before anything of this hand lies in it, and until it has gone to whoever won
    // it. Only before the first blind of an evening no pot is drawn.
    if table.view().settlement.is_none() {
        let places = Places::of(after.map_or(0, |it| it.places));
        for index in 0..after.map_or(1, |it| it.held.len().max(1)) {
            let (vessel, place) = places.stands(index);
            let holds = after.and_then(|it| it.held.get(index)).cloned();
            let pile = after.map_or(&[][..], |it| it.pile(index));
            on_show.push(OnShow {
                vessel,
                place: *place,
                holds: Some(holds.unwrap_or_default()),
                faces: (index > 0).then_some(places.faces),
                chips: chips_in(&were_on_show, vessel, pile),
            });
        }
    }
    on_show.sort_by(|one, other| one.place.foot.total_cmp(&other.place.foot));
    let mut in_help = Vec::new();
    let outcome = table.help().outcome.as_ref().filter(|_| table.help_open);
    for (outcome, after) in outcome.into_iter().zip(after) {
        for member in &outcome.still_in {
            let won = after.won_by(member.seat);
            let each = won.iter().map(|won| (won.index, won.holds.eligible.len()));
            let stands = outcome::stands(outcome, member.seat, &each.collect::<Vec<_>>());
            for (won, (place, faces)) in won.into_iter().zip(stands) {
                let vessel = vessel_of(won.index);
                in_help.push(OnShow {
                    vessel,
                    place,
                    holds: Some(won.holds.clone()),
                    faces: (won.index > 0).then_some(faces),
                    chips: chips_in(&were_in_help, vessel, won.pile()),
                });
            }
        }
    }
    (pots.on_show, pots.in_help, pots.faces) = (on_show, in_help, faces);
}

/// These chips in the order in which they are drawn, and how each is painted.
fn painted(
    vessel: &Vessel,
    pile: &[Chip],
    face: &Handle<Image>,
    paints: &mut Assets<Paint>,
) -> Vec<(Chip, Handle<Paint>)> {
    let (opening, seen) = vessel.as_painted();
    let painted = pile.iter().map(|chip| {
        let under = Under::Opening(opening, seen);
        let paint = Paint::of(chip, face.clone(), buried(chip, pile), under);
        (*chip, paints.add(paint))
    });
    let mut painted: Vec<_> = painted.collect();
    painted.sort_by(|(one, _), (other, _)| one.compare(other));
    painted
}

/// How much of the light the chips over this one take away.
pub fn buried(chip: &Chip, pile: &[Chip]) -> f32 {
    const NEAR: f32 = 1.8 * RADIUS;
    let over = pile.iter().map(|other| other.at - chip.at);
    let over = over.filter(|it| it.y > 0.25 && it.xz().length() < NEAR);
    let taken: f32 = over
        .map(|it| it.y.min(1.0) * (1.0 - it.xz().length() / NEAR))
        .sum();
    (0.085 * taken).min(0.30)
}

/// Whether a pot stands at this member.
pub fn is_at(view: &View, seat: Seat) -> bool {
    view.history.iter().any(|event| match event {
        Event::PotAwarded(pot) => matches!(&pot.awards[..], [only] if only.seat == seat),
        _ => false,
    })
}

/// Whether this member has won a pot by now, or a share of one.
pub fn has_won(view: &View, seat: Seat) -> bool {
    view.history.iter().any(|event| match event {
        Event::PotAwarded(pot) => pot.awards.iter().any(|award| award.seat == seat),
        _ => false,
    })
}

/// The pots with their chips, and those in the middle with their amounts and the faces beside them.
pub fn draw(parent: &mut Parent, art: &Art, table: &Table, laid: &mut Laid) {
    if let Some(tossing) = laid.tossing().filter(|it| !it.stands().is_empty()) {
        return tossed::draw(parent, art, table, laid, tossing);
    }
    for (index, on_show) in art.pots.on_show.iter().enumerate() {
        laid.lay(parent, art, Is::Pot(index), Looks::Pot(on_show.clone()));
        for (seat, area) in on_show.faces() {
            let worn = portraits::portrait(table, art, seat);
            portraits::round(parent, table, art, seat, worn, area);
        }
    }
}

/// The same on Help's page after a hand: what everybody has won, with its amount.
pub fn in_help(parent: &mut Parent, art: &Art, table: &Table) {
    for on_show in &art.pots.in_help {
        let name = match on_show.is_a_pan() {
            false => "pot in help",
            true => "pan in help",
        };
        stand(parent, art, name, on_show);
        for (seat, area) in on_show.faces() {
            let worn = portraits::in_help(table, art, seat);
            portraits::round(parent, table, art, seat, worn, area);
        }
    }
}

/// Stands it there, with everything in it and on it. The tests find it by this name.
pub fn stand<'a>(
    parent: &'a mut Parent,
    art: &Art,
    name: &'static str,
    on_show: &OnShow,
) -> EntityCommands<'a> {
    let OnShow { vessel, place, .. } = on_show;
    let area = vessel.area(place);
    let size = area.size();
    let seen = vessel.seen(place);
    let painted = art.pots.painted(vessel);
    let mut pot = empty(parent, name, vessel, place);
    pot.with_children(|pot| {
        if on_show.holds.is_none() {
            let chips = on_show.chips.iter().map(|it| &it.0);
            shine(pot, painted, vessel, place, chips);
        }
        pot.spawn(shadow_of(vessel, size));
        pot.spawn(picture(&painted.whole, vessel, place));
        let chips = &on_show.chips;
        let (inside, over) =
            chips.split_at(chips.partition_point(|(chip, _)| !chip.is_over_the_rim()));
        for (chip, paint) in inside {
            chip::draw(pot, area.min, &seen, chip, paint);
        }
        pot.spawn(picture(&painted.front, vessel, place));
        for (chip, paint) in over {
            chip::draw(pot, area.min, &seen, chip, paint);
        }
        if let Some(held) = on_show.holds.as_ref().filter(|it| it.amount > 0) {
            number(pot, vessel, size, held.amount, None);
        }
    });
    pot
}

/// The place of a pot, with nothing drawn there yet.
pub fn empty<'a>(
    parent: &'a mut Parent,
    name: &'static str,
    vessel: &Vessel,
    place: &Place,
) -> EntityCommands<'a> {
    let area = covering(vessel.area(place));
    parent.spawn((area, Control(name), Pickable::IGNORE))
}

/// The shadow on the table of a pot that is so large.
pub fn shadow_of(vessel: &Vessel, size: Vec2) -> impl Bundle {
    let half = Vec2::new(0.74 * vessel.number.middle, 0.31);
    let middle = Vec2::new(vessel.number.middle, 0.67);
    let under = Rect::from_center_half_size(middle * size, half * size);
    (
        Node {
            border_radius: BorderRadius::all(percent(50)),
            ..covering(under)
        },
        BoxShadow(vec![shadow(12.0, 28.0, Color::BLACK.with_alpha(0.83))]),
        Pickable::IGNORE,
    )
}

/// A picture of a pot, or of what lies in front of its chips, where it stands here.
pub fn picture(painted: &Handle<Image>, vessel: &Vessel, place: &Place) -> impl Bundle {
    let image = ImageNode {
        image_mode: NodeImageMode::Stretch,
        ..ImageNode::new(painted.clone())
    };
    (covering(vessel.picture(place)), image, Pickable::IGNORE)
}

/// What the tests call the light around a pot. It may fall under the owner's cards.
pub const LIGHT: &str = "light around a pot";

/// The light around a pot that somebody has won, and around the chips that lie higher than its rim.
pub fn shine<'a, 'b>(
    pot: &'a mut Parent,
    painted: &Painted,
    vessel: &Vessel,
    place: &Place,
    chips: impl Iterator<Item = &'b Chip>,
) -> EntityCommands<'a> {
    let halo = ImageNode {
        image_mode: NodeImageMode::Stretch,
        ..ImageNode::new(painted.halo.clone())
    };
    let halo = (covering(vessel.halo(place)), halo, Control(LIGHT));
    let (corner, seen) = (vessel.area(place).min, vessel.seen(place));
    // The pot's own light lies there too.
    let light = art::light_over(art::FELT, GLOW, 0.12);
    let all = Rect::from_corners(Vec2::ZERO, vessel.area(place).size());
    let mut shines = pot.spawn((covering(all), Pickable::IGNORE));
    shines.with_children(|shines| {
        shines.spawn((halo, Pickable::IGNORE));
        for chip in chips.filter(|it| it.is_over_the_rim()) {
            let reach = chip.reach(&seen);
            let area = Rect::from_corners(reach.min - corner, reach.max - corner);
            let round = Node {
                border_radius: BorderRadius::all(percent(50)),
                ..covering(area)
            };
            let light = BoxShadow(vec![shadow(0.0, 22.0, light)]);
            shines.spawn((round, light, Pickable::IGNORE));
        }
    });
    shines
}

/// The amount on the front of a pot that is so large, as large as that allows. It may count chips.
pub fn number<'a>(
    pot: &'a mut Parent,
    vessel: &Vessel,
    size: Vec2,
    amount: Chips,
    counts: Option<Counts>,
) -> EntityCommands<'a> {
    let (width, height) = (size.x, size.y);
    let number = &vessel.number;
    let amount = amount.to_string();
    let set = set(0.17 * width, 900, WHITE).fitted_to(number.widest * width, &amount);
    let across = 2.0 * number.middle * width;
    let line = centred(at(0.0, number.top * height, across, number.line * width));
    let text = (
        Text::new(amount),
        TextLayout::no_wrap(),
        set.own_line().font(),
        shaded(set),
        Pickable::IGNORE,
    );
    let mut line = pot.spawn((line, Pickable::IGNORE));
    line.with_children(|line| {
        let mut text = line.spawn(text);
        if let Some(counts) = counts {
            text.insert(counts);
        }
    });
    line
}
