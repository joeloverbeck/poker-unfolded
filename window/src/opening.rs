//! How a sheet opens over the table and closes again, as the film of `art/rounds/08-pot-and-movement` has it for
//! Help: it grows out of the button that was pressed for it, while a veil falls behind it, and goes back into that
//! button. One that no button opened comes in its own place.
//!
//! A sheet is open or closed at once, and only how it looks comes later. So whatever stands on it can be used from
//! the first moment, where it will stand: the pointer finds a sheet [`in_place`], however small it is drawn. Only the
//! question before the evening ends, and why the record waits, take no click just after they have come up, because
//! one could be meant for what lay there before (see [`crate::Pressing`]). One that has closed is out of reach at once,
//! and what is still seen of it is the picture that it had.
//!
//! Any press finishes what moves here. Nothing waits for it.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::picking::PickingSystems;
use bevy::prelude::*;
use bevy::ui::update::update_clipping_system;
use bevy::ui::{UiGlobalTransform, UiSystems};
use bevy::window::RequestRedraw;

use crate::Layer;
use crate::art::{self, DEEP_NAVY};
use crate::buttons::{Area, Which};
use crate::by_itself::Clock;
use crate::fading::There;
use crate::gliding::Gliding;
use crate::going::{Going, Part};
use crate::growing::GivesWay;
use crate::moving::{in_and_out, ms, part, still_moves};
use crate::named::{Control, Covers};
use crate::paint::{Parent, STILL, at, sized_around};
use crate::play::{Press, Table};
use crate::reacting::{Grows, Portrayed, Says};
use crate::scrolling::Column;
use crate::softly::lands;

/// What opens over the table, from the lowest up. The sheet between two hands is none of them: it takes the place of
/// the table.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sheet {
    SoFar,
    Help,
    Paused,
    /// Why play waits while the record of the evening cannot be written.
    NoRecord,
    /// The question whether the evening ends.
    Question,
}

impl Sheet {
    const ALL: [Sheet; 5] = [
        Sheet::SoFar,
        Sheet::Help,
        Sheet::Paused,
        Sheet::NoRecord,
        Sheet::Question,
    ];

    /// Those that cover the fields too.
    pub const OVER_THE_FIELDS: [Sheet; 4] =
        [Sheet::Help, Sheet::Paused, Sheet::NoRecord, Sheet::Question];

    pub fn is_open(self, table: &Table) -> bool {
        match self {
            Sheet::SoFar => table.so_far_open && !table.at_the_sheet() && table.hall().is_none(),
            Sheet::Help => table.help_open,
            Sheet::Paused => table.paused && !table.waits_for_the_record(),
            Sheet::NoRecord => table.waits_for_the_record(),
            Sheet::Question => table.asks_to_end(),
        }
    }

    fn opens_with(self, press: Press) -> bool {
        match self {
            Sheet::SoFar => press == Press::OpenSoFar,
            Sheet::Help => press == Press::OpenHelp,
            Sheet::Paused => press == Press::Pause,
            Sheet::NoRecord => false,
            Sheet::Question => press == Press::AskToEnd,
        }
    }

    /// "So far" leaves the rest of the table in reach.
    fn has_a_veil(self) -> bool {
        self != Sheet::SoFar
    }
}

/// All of a sheet but its veil, as large as the whole still, so that it is drawn around any point of that.
#[derive(Component)]
#[require(There(1.0))]
pub struct Paper(pub Sheet);

/// What a sheet has between itself and the table.
#[derive(Component)]
#[require(There(1.0))]
pub struct Veil(pub Sheet);

/// What is only still seen: a sheet that has closed, or a place that the owner has left.
#[derive(Component)]
pub struct Gone;

/// Leaves of this only the picture that it had.
pub fn out_of_reach(commands: &mut Commands, holds: &Query<&Children>, picture: Entity) {
    type Alive = (Press, Area, Control, Covers, Column, GivesWay);
    /// What a face, a balloon and its words have to move by.
    type Moves = (Portrayed, Grows, Says);
    commands.entity(picture).insert(Gone);
    for part in std::iter::once(picture).chain(holds.iter_descendants(picture)) {
        let mut part = commands.entity(part);
        part.remove::<(Alive, Moves)>().insert(Pickable::IGNORE);
    }
}

/// Draws a sheet with all that `fill` draws. What `still` draws lies on its veil and does not move with it. No click
/// goes through a veil.
pub fn sheet(
    parent: &mut Parent,
    which: Sheet,
    still: impl FnOnce(&mut Parent),
    fill: impl FnOnce(&mut Parent),
) {
    let whole = || at(0.0, 0.0, STILL.x, STILL.y);
    let mut all = parent.spawn((whole(), which));
    if which.has_a_veil() {
        all.insert((Pickable::default(), Covers));
    } else {
        all.insert(Pickable::IGNORE);
    }
    all.with_children(|all| {
        if which.has_a_veil() {
            let colour = art::over(art::FELT, DEEP_NAVY, 0.78);
            let veil = (whole(), BackgroundColor(colour), Pickable::IGNORE);
            all.spawn((veil, Veil(which)));
        }
        still(all);
        all.spawn((whole(), Paper(which), Pickable::IGNORE))
            .with_children(fill);
    });
}

pub const OPENS: Duration = ms(400);
const CLOSES: Duration = ms(240);

/// How large a sheet is at first that grows out of a button, and one that comes in its own place.
const OUT_OF_A_BUTTON: f32 = 0.06;
const IN_ITS_PLACE: f32 = 0.94;

/// How far a sheet has grown, how much of it is seen, and how much of its veil.
struct Seen {
    grown: f32,
    there: f32,
    veil: f32,
}

impl Seen {
    fn opening(time: Duration) -> Self {
        let part = part(time, OPENS);
        Seen {
            grown: lands(part),
            there: (3.0 * part).min(1.0),
            veil: in_and_out(part),
        }
    }

    fn closing(time: Duration) -> Self {
        let left = 1.0 - part(time, CLOSES);
        Seen {
            grown: in_and_out(left),
            there: (3.0 * left).min(1.0),
            veil: in_and_out(left),
        }
    }
}

/// How it is with one sheet.
#[derive(Default)]
struct Stands {
    is_open: bool,
    /// Since when it opens or closes, if it still does.
    since: Option<Duration>,
    /// The button that opened it, and where the middle of that stands, seen from the middle of the still.
    button: Option<Which>,
    out_of: Option<Vec2>,
}

impl Stands {
    fn takes(&self) -> Duration {
        if self.is_open { OPENS } else { CLOSES }
    }

    fn seen(&self, now: Duration) -> Seen {
        let time = self
            .since
            .map_or(Duration::MAX, |it| now.saturating_sub(it));
        match self.is_open {
            true => Seen::opening(time),
            false => Seen::closing(time),
        }
    }

    /// How its paper is drawn when it has grown so far.
    fn drawn(&self, grown: f32) -> UiTransform {
        let (point, at_first) = match self.out_of {
            Some(button) => (button, OUT_OF_A_BUTTON),
            None => (Vec2::ZERO, IN_ITS_PLACE),
        };
        sized_around(point, Vec2::splat(at_first.lerp(1.0, grown)))
    }
}

/// How something is drawn that has been opening in its own place for so long, and how much of it is seen.
pub fn in_its_place(middle: Vec2, time: Duration) -> (UiTransform, f32) {
    let seen = Seen::opening(time);
    let large = IN_ITS_PLACE.lerp(1.0, seen.grown);
    (sized_around(middle, Vec2::splat(large)), seen.there)
}

/// How it is with every sheet, and which button has just been pressed for what.
#[derive(Resource, Default)]
pub struct Sheets {
    stand: BTreeMap<Sheet, Stands>,
    pressed: Option<(Press, Which)>,
    between_hands: bool,
    /// Continue can close So far and open the next sheet in one picture.
    /// Count each opening and closing except Pause.
    pub turns: usize,
}

impl Sheets {
    /// This button has done this.
    pub fn press(&mut self, press: Press, button: Which) {
        self.pressed = Some((press, button));
    }

    /// Has everything come to rest.
    pub fn finish(&mut self) {
        for it in self.stand.values_mut() {
            it.since = None;
        }
    }

    /// Whether the last picture had one of them on its way.
    fn are_on_their_way(&self) -> bool {
        self.stand.values().any(|it| it.since.is_some())
    }

    /// Every sheet that [still moves](still_moves) by now.
    pub fn moves(&self, now: Duration) -> impl Iterator<Item = (Duration, Duration)> {
        let on_their_way = self.stand.values();
        on_their_way.filter_map(move |it| still_moves(it.since?, it.takes(), now))
    }
}

pub fn add(app: &mut App) {
    app.init_resource::<Sheets>();
    let in_place = (in_place, update_clipping_system).chain();
    // Also when its time is up by now: what the pointer meets is where the last picture had it.
    let in_place = in_place.run_if(|sheets: Res<Sheets>, going: Res<Going>| {
        sheets.are_on_their_way() || going.arrives().is_some()
    });
    let in_place = in_place.before(PickingSystems::Backend);
    app.add_systems(PreUpdate, in_place.before(UiSystems::Focus));
}

/// What is drawn on its way: a sheet, or a part of a place.
type Drawn = Or<(With<Paper>, With<Part>)>;

/// Puts everything on a sheet where it will stand, and at a place where the window still goes, before the pointer
/// looks for what is under it. The layout has it drawn on its way again.
fn in_place(
    papers: Query<(Entity, &UiTransform, &ComputedNode), Drawn>,
    holds: Query<&Children>,
    mut places: Query<&mut UiGlobalTransform>,
) {
    for (paper, drawn, node) in &papers {
        if *drawn == UiTransform::IDENTITY {
            continue;
        }
        let Ok(on_its_way) = places.get(paper).map(|it| **it) else {
            continue;
        };
        let scale = node.inverse_scale_factor().recip();
        let size = node.size();
        let drawn = drawn.compute_affine(scale, size, size, default(), default());
        let to_its_place = on_its_way * drawn.inverse() * on_its_way.inverse();
        let all = std::iter::once(paper).chain(holds.iter_descendants(paper));
        for it in all {
            if let Ok(mut place) = places.get_mut(it) {
                *place = (to_its_place * **place).into();
            }
        }
    }
}

/// Notes which sheets have opened or closed, and where the button of each stands. That can move meanwhile. Behind
/// one that opens nothing else goes on moving, also when no press has brought it up.
pub fn note(
    (mut sheets, mut gliding): (ResMut<Sheets>, ResMut<Gliding>),
    (table, clock): (Res<Table>, Res<Clock>),
    layers: Query<&UiGlobalTransform, (With<Layer>, Without<Part>)>,
    areas: Query<(&Area, &ComputedNode, &UiGlobalTransform)>,
) {
    let now = clock.now();
    let Sheets {
        stand,
        pressed,
        between_hands,
        turns,
    } = &mut *sheets;
    // The sheet between hands replaces the table instead of opening over it.
    *turns = usize::from(*between_hands != table.at_the_sheet());
    *between_hands = table.at_the_sheet();
    let pressed = pressed.take();
    // Every layer is as large as the still.
    let middle = layers.iter().next().map_or(Vec2::ZERO, |it| it.translation);
    let opens = |which: Sheet, it: &Stands| which.is_open(&table) && !it.is_open;
    if stand.iter().any(|(which, it)| opens(*which, it)) {
        for it in stand.values_mut() {
            it.since = None;
        }
        gliding.finish();
    }
    for which in Sheet::ALL {
        let it = stand.entry(which).or_default();
        let is_open = which.is_open(&table);
        if it.is_open != is_open {
            *turns += usize::from(which != Sheet::Paused);
            (it.is_open, it.since) = (is_open, Some(now));
            if is_open {
                let pressed = pressed.filter(|(press, _)| which.opens_with(*press));
                (it.button, it.out_of) = (pressed.map(|it| it.1), None);
            }
        }
        if it.since.is_some()
            && let Some((_, node, place)) = areas
                .iter()
                .find(|(area, node, _)| Some(area.which()) == it.button && !node.is_empty())
        {
            it.out_of = Some((place.translation - middle) * node.inverse_scale_factor());
        }
    }
}

type OfAPaper<'a> = (&'a Paper, &'a mut UiTransform, &'a mut There);

/// Draws every sheet as it is by now, and asks for the next picture while one still moves.
pub fn put(
    mut commands: Commands,
    (mut sheets, clock): (ResMut<Sheets>, Res<Clock>),
    drawn: Query<(Entity, &Sheet, Has<Gone>)>,
    holds: Query<&Children>,
    mut papers: Query<OfAPaper, Without<Veil>>,
    mut veils: Query<(&Veil, &mut There)>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let now = clock.now();
    for it in sheets.stand.values_mut() {
        if it.since.is_some_and(|since| now >= since + it.takes()) {
            it.since = None;
        }
    }
    let stand = &sheets.stand;
    for (paper, mut at, mut there) in &mut papers {
        let Some(it) = stand.get(&paper.0) else {
            continue;
        };
        let seen = it.seen(now);
        at.set_if_neq(it.drawn(seen.grown));
        there.set_if_neq(There(seen.there));
    }
    for (veil, mut there) in &mut veils {
        if let Some(it) = stand.get(&veil.0) {
            there.set_if_neq(There(it.seen(now).veil));
        }
    }
    for (sheet, which, is_gone) in &drawn {
        match stand.get(which) {
            Some(it) if !it.is_open && it.since.is_none() => commands.entity(sheet).despawn(),
            Some(it) if !it.is_open && !is_gone => {
                out_of_reach(&mut commands, &holds, sheet);
            }
            _ => {}
        }
    }
    if sheets.moves(now).next().is_some() {
        redraw.write(RequestRedraw);
    }
}
