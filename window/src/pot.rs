//! The main pot in the middle of the table and the pan of each side pot beside it, as in
//! `art/rounds/08-pot-and-movement`. Every bet is in them at once, and the amount of each stands on it. The
//! faces beside a pan are those who can win it. The main pot has none.
//!
//! Each goes to whoever won it with the chips that lie in it, and stands there with a gold glow until the next
//! hand. One that is split is gone. In Help each stands in its winner's row of the page of
//! [`outcome`](crate::outcome) with its amount, and those who split one have a pot each with their own share.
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
use crate::lying::{Is, Laid, Looks};
use crate::named::Control;
use crate::outcome;
use crate::paint::{Parent, at, centred, covering, set, shaded, shadow};
use crate::play::Table;
use crate::portraits;
use crate::table::lines_of_the_headline;
use crate::vessel::{GLOW, PAN, POT, Painted, Place, Vessel, painting};

/// Where the main pot, the pans and their faces stand.
struct Places {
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
    fn of(pots: usize) -> &'static Places {
        &PLACES[pots.clamp(1, PLACES.len()) - 1]
    }

    /// What this pot is, counted from the main pot, and where it stands.
    fn stands(&self, index: usize) -> (&'static Vessel, &Place) {
        let place = match index.checked_sub(1) {
            None => &self.pot,
            Some(side) => &self.pans[side],
        };
        (vessel_of(index), place)
    }
}

/// What this pot is, counted from the main pot.
fn vessel_of(index: usize) -> &'static Vessel {
    match index {
        0 => &POT,
        _ => &PAN,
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
#[derive(Clone, Default, PartialEq)]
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

/// A pot that somebody has won, counted from the main pot, or their share of one, and how its chips lie.
#[derive(Clone)]
struct Won {
    by: Seat,
    index: usize,
    /// So much of it is theirs.
    holds: Held,
    /// Others have won it too. A share stands in Help alone, and has chips of its own.
    is_shared: bool,
    pile: Vec<Chip>,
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
    /// Those that have gone to whoever won them, in that order.
    won: Vec<Won>,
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
        let mut won = before.map_or(Vec::new(), |it| it.won.clone());
        if let (Event::PotAwarded(pot), Some(before)) = (event, before)
            // The highest goes first.
            && let Some((index, pile)) = before.piles.iter().enumerate().next_back()
        {
            let is_shared = pot.awards.len() > 1;
            let (vessel, place) = Places::of(places).stands(index);
            let share = |seat: Seat, amount: Chips| Throw {
                into: &vessel.inside,
                seen: vessel.seen(place),
                from: leaves(seat),
                chips: shown(index, amount),
                number: number ^ (index as u64) << 44 ^ (seat as u64) << 40 ^ u64::from(amount),
                highest: highest(index, place),
            };
            won.extend(pot.awards.iter().map(|award| Won {
                by: award.seat,
                index,
                holds: Held {
                    amount: award.amount,
                    eligible: pot.pot.eligible.clone(),
                },
                is_shared,
                pile: match is_shared {
                    true => fall::after(&[], &share(award.seat, award.amount)),
                    false => pile.clone(),
                },
            }));
        }
        After {
            event: event.clone(),
            held,
            have_a_pan,
            places,
            piles,
            won,
        }
    }

    /// What stands at the winners, over a headline of so many lines.
    fn at_the_winners(
        &self,
        lines: usize,
    ) -> impl Iterator<Item = (&'static Vessel, Place, &[Chip])> {
        // One that is split goes to nobody.
        let alone = || self.won.iter().filter(|won| !won.is_shared);
        alone().map(move |won| {
            let vessel = vessel_of(won.index);
            let lower = |other: &&Won| other.by == won.by && other.index < won.index;
            let after = alone().filter(lower).count();
            let its = AtTheWinner::of(won.by);
            let place = match after.checked_sub(1) {
                Some(beside) => its.beside[beside],
                None if won.index > 0 => its.pan,
                None if won.by == Seat::C && lines > 1 => ABOVE_TWO_LINES,
                None => its.pot,
            };
            (vessel, place, &won.pile[..])
        })
    }

    /// What this member has won, from the main pot up.
    fn won_by(&self, seat: Seat) -> Vec<&Won> {
        let mut won: Vec<&Won> = self.won.iter().filter(|won| won.by == seat).collect();
        won.sort_by_key(|won| won.index);
        won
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
    /// Those of the moment on show, from the farthest to the nearest.
    on_show: Vec<Stands>,
    /// Those on Help's page after a hand, while it is open.
    in_help: Vec<Stands>,
}

/// A pot or a pan as it stands on the table or in Help.
#[derive(Clone, PartialEq)]
pub struct Stands {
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

    #[cfg(any(test, feature = "undrawn"))]
    pub fn pictures(&self) -> impl Iterator<Item = &Handle<Image>> {
        let painted = self.pot.iter().chain(&self.pan);
        painted.flat_map(|it| [&it.whole, &it.front])
    }
}

impl Stands {
    /// Who can win a side pot, from the owner's left around the table, with the owner last, and where the face of
    /// each stands.
    fn faces(&self) -> Vec<(Seat, Rect)> {
        let Some((faces, held)) = self.faces.zip(self.holds.as_ref()) else {
            return Vec::new();
        };
        let mut seats = held.eligible.clone();
        seats.sort_by_key(|seat| *seat == YOU);
        let Faces {
            beside,
            top,
            width,
            step,
        } = faces;
        let place = |index: usize| {
            let left = self.place.left + beside + step * index as f32;
            Rect::new(left, top, left + width, top + width)
        };
        let faces = seats.into_iter().enumerate();
        faces.map(|(index, seat)| (seat, place(index))).collect()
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
        std::ptr::eq(self.vessel, &PAN)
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
    let mut were = std::mem::take(&mut pots.on_show);
    were.append(&mut pots.in_help);
    // The same chips keep the way they are painted, wherever they stand.
    let mut chips_in = |vessel: &'static Vessel, pile: &[Chip]| {
        let same = |it: &Stands| {
            let same = it.chips.len() == pile.len();
            std::ptr::eq(it.vessel, vessel)
                && same
                && it.chips.iter().all(|it| pile.contains(&it.0))
        };
        match were.iter().find(|it| same(it)) {
            Some(there) => there.chips.clone(),
            None => painted(vessel, pile, &face, &mut paints),
        }
    };
    let mut on_show = Vec::new();
    let after = pots.of_the_moment(&table);
    let lines = lines_of_the_headline(table.view());
    for (vessel, place, pile) in after.iter().flat_map(|it| it.at_the_winners(lines)) {
        on_show.push(Stands {
            vessel,
            place,
            holds: None,
            faces: None,
            chips: chips_in(vessel, pile),
        });
    }
    // The main pot stands in the middle before anything lies in it, and until it has gone to whoever won it.
    if table.view().settlement.is_none() {
        let places = Places::of(after.map_or(0, |it| it.places));
        for index in 0..after.map_or(1, |it| it.held.len().max(1)) {
            let (vessel, place) = places.stands(index);
            let holds = after.and_then(|it| it.held.get(index)).cloned();
            let pile = after.and_then(|it| it.piles.get(index));
            on_show.push(Stands {
                vessel,
                place: *place,
                holds: Some(holds.unwrap_or_default()),
                faces: (index > 0).then_some(places.faces),
                chips: chips_in(vessel, pile.map_or(&[], |it| &it[..])),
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
                in_help.push(Stands {
                    vessel,
                    place,
                    holds: Some(won.holds.clone()),
                    faces: (won.index > 0).then_some(faces),
                    chips: chips_in(vessel, &won.pile),
                });
            }
        }
    }
    if on_show.iter().chain(&in_help).any(Stands::is_a_pan) {
        pots.pan.get_or_insert_with(|| PAN.unpacked(images));
    }
    // Help's page has the owner's picture in their row too.
    let yours = outcome.is_some() || on_show.iter().any(|it| it.faces.is_some());
    (pots.on_show, pots.in_help) = (on_show, in_help);
    if yours {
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
    on_show: &Stands,
) -> EntityCommands<'a> {
    let painted = match on_show.is_a_pan() {
        false => &art.pots.pot,
        true => &art.pots.pan,
    };
    let painted = painted.as_ref().expect("its pictures, unpacked");
    let Stands { vessel, place, .. } = on_show;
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
    let mut pot = parent.spawn((covering(area), Control(name), Pickable::IGNORE));
    pot.with_children(|pot| {
        if on_show.holds.is_none() {
            shine(pot, painted, on_show, area.min);
        }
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
        if let Some(held) = on_show.holds.as_ref().filter(|it| it.amount > 0) {
            number(pot, vessel, size, held.amount);
        }
    });
    pot
}

/// What the tests call the light around a pot. It may fall under the owner's cards.
pub const LIGHT: &str = "light around a pot";

/// The light around a pot that somebody has won, and around the chips that lie higher than its rim.
fn shine(pot: &mut Parent, painted: &Painted, on_show: &Stands, from: Vec2) {
    let Stands { vessel, place, .. } = on_show;
    let halo = ImageNode {
        image_mode: NodeImageMode::Stretch,
        ..ImageNode::new(painted.halo.clone())
    };
    let area = covering(vessel.halo(place));
    pot.spawn((area, halo, Control(LIGHT), Pickable::IGNORE));
    let seen = vessel.seen(place);
    // The pot's own light lies there too.
    let light = art::light_over(art::FELT, GLOW, 0.12);
    let over = on_show.chips.iter().filter(|it| is_over_the_rim(&it.0));
    for (chip, _) in over {
        let reach = chip.reach(&seen);
        let area = Rect::from_corners(reach.min - from, reach.max - from);
        pot.spawn((
            Node {
                border_radius: BorderRadius::all(percent(50)),
                ..covering(area)
            },
            BoxShadow(vec![shadow(0.0, 22.0, light)]),
            Pickable::IGNORE,
        ));
    }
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
