//! Draws the chips of one event on their way, as [`tossing`](crate::tossing) has them, with the pots between which
//! they move and the numbers that count them. A pot that goes to whoever won it takes its chips along, and gets its
//! gold light on the way. At rest [`pot`](crate::pot) draws the pots.
//!
//! Chips in the air pass in front of everything in the window. One that has jumped out of a pot lies on the table,
//! behind the numbers, the plates, the cards and the buttons, and so does it on its way back.

use std::sync::Arc;

use bevy::math::Affine2;
use bevy::prelude::*;
use poker_unfolded::{Chips, Seat};

use crate::art::Art;
use crate::chip::{self, Chip, Look, Paint, Under};
use crate::fading::There;
use crate::fall::{TABLE, Where};
use crate::lying::{Is, Laid, Looks};
use crate::moving::Moving;
use crate::paint::{Parent, covering};
use crate::play::Table;
use crate::portraits;
use crate::pot::{self, buried};
use crate::tossing::{Counted, Now, Reading, Tossing};
use crate::vessel::Place;

/// A pot while chips of an event are on their way, by its number among those of the event.
#[derive(Component)]
pub struct Pot(usize);

/// The gold light around a pot, which comes and goes with the way to whoever won it.
#[derive(Component)]
pub struct Shines(usize);

/// One of the chips in a pot, on its way to one or beside it, by its number.
#[derive(Component)]
pub struct OnItsWay(pub usize);

/// On the table under everything else lie the shadows of the chips in the air.
#[derive(Component)]
pub struct Shadows;

#[derive(Component)]
pub struct ShadowOf(usize);

/// A number that counts chips. Where it says 0, nothing is on show for it, unless it is a stack.
#[derive(Component, Clone, Copy)]
#[require(There(1.0))]
pub struct Counts(pub Counted);

/// The label around such a number, which goes with it.
#[derive(Component)]
pub struct GoesWith(pub Counted);

/// A face beside a pan: where it is before the event and after it, if it is there.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub seat: Seat,
    pub before: Option<Rect>,
    pub after: Option<Rect>,
}

/// The pots and the faces beside them. The chips come [once they are needed](put_the_chips).
pub fn draw(
    parent: &mut Parent,
    art: &Art,
    table: &Table,
    laid: &mut Laid,
    tossing: &Arc<Tossing>,
) {
    laid.lay(parent, art, Is::Shadows, Looks::OnTheirWay(tossing.clone()));
    // A new pan comes from behind the one before it.
    for pot in (0..tossing.stands().len()).rev() {
        laid.lay(
            parent,
            art,
            Is::PotOnItsWay(pot),
            Looks::OnTheirWay(tossing.clone()),
        );
    }
    for face in art.pots.faces() {
        let worn = portraits::portrait(table, art, face.seat);
        let area = face.after.or(face.before).expect("where it is");
        if face.before == face.after {
            portraits::round(parent, table, art, face.seat, worn, area);
            continue;
        }
        let node = (covering(area), UiTransform::default(), Visibility::Hidden);
        let mut around = parent.spawn((node, *face, Pickable::IGNORE));
        around.with_children(|around| {
            let area = Rect::from_corners(Vec2::ZERO, area.size());
            portraits::round(around, table, art, face.seat, worn, area);
        });
    }
}

/// The place for the shadows.
pub fn shadows<'a>(parent: &'a mut Parent) -> EntityCommands<'a> {
    let all = Rect::from_corners(Vec2::ZERO, crate::paint::STILL);
    parent.spawn((covering(all), Shadows, Pickable::IGNORE))
}

/// Where a pot is drawn. From there it is moved to where it is at any time. It ends there, unless it goes away.
fn drawn_at(tossing: &Tossing, pot: usize) -> Place {
    let stand = &tossing.stands()[pot];
    stand.after.or(stand.before).expect("where it stands")
}

/// What lies on what in a pot: what is beside it and farther away, the pot itself, the chips in it, its front, the
/// chips over its rim, what is beside it and nearer, and the amount.
const BEHIND: i32 = -2000;
const INSIDE: i32 = 1;
const FRONT: i32 = 1000;
const NEARER: i32 = 2000;
const AMOUNT: i32 = 3000;

/// A pot without its chips.
pub fn stand<'a>(
    parent: &'a mut Parent,
    art: &Art,
    tossing: &Arc<Tossing>,
    pot: usize,
) -> EntityCommands<'a> {
    let stand = &tossing.stands()[pot];
    let place = drawn_at(tossing, pot);
    let name = if stand.index == 0 { "pot" } else { "pan" };
    let what = Counted::Pot(pot);
    let size = stand.vessel.area(&place).size();
    let painted = art.pots.painted(stand.vessel);
    let mut it = pot::empty(parent, name, stand.vessel, &place);
    it.insert((UiTransform::default(), Pot(pot), There(1.0)));
    it.with_children(|it| {
        let drawn = |painted| pot::picture(painted, stand.vessel, &place);
        if stand.was_won || stand.is_won {
            let mut light = pot::shine(it, painted, stand.vessel, &place, stand.lay.iter());
            light.insert((Shines(pot), There(0.0), ZIndex(3 * BEHIND)));
        }
        it.spawn((pot::shadow_of(stand.vessel, size), ZIndex(2 * BEHIND)));
        it.spawn((drawn(&painted.whole), ZIndex(0)));
        it.spawn((drawn(&painted.front), ZIndex(FRONT)));
        let counts = Some(Counts(what));
        pot::number(it, stand.vessel, size, tossing.most(what), counts).insert(ZIndex(AMOUNT));
    });
    it
}

/// Where a pot is now, from where it is drawn.
fn moved(tossing: &Tossing, pot: usize, time: f32) -> UiTransform {
    let vessel = tossing.stands()[pot].vessel;
    let drawn = drawn_at(tossing, pot);
    let now = tossing.place(pot, time);
    let (down, turned) = tossing.trembles(pot, time);
    let by = vessel.area(&now).center() - vessel.area(&drawn).center();
    UiTransform {
        translation: Val2::px(by.x, by.y + down),
        scale: Vec2::splat(now.width / drawn.width),
        rotation: Rot2::radians(turned),
    }
}

/// The same for places that are counted from the corner of the pot where it is drawn.
fn as_moved(tossing: &Tossing, pot: usize, time: f32) -> Affine2 {
    let drawn = tossing.stands()[pot].vessel.area(&drawn_at(tossing, pot));
    let UiTransform {
        translation,
        scale,
        rotation,
    } = moved(tossing, pot, time);
    let (Val::Px(x), Val::Px(y)) = (translation.x, translation.y) else {
        unreachable!("it is given in pixels");
    };
    let middle = 0.5 * drawn.size();
    Affine2::from_translation(drawn.min + middle + Vec2::new(x, y))
        * Affine2::from_mat2(Mat2::from(rotation) * Mat2::from_diagonal(scale))
        * Affine2::from_translation(-middle)
}

type APot<'a> = (
    Entity,
    &'a Pot,
    &'a mut UiTransform,
    &'a mut Visibility,
    &'a mut There,
    Option<&'a GlobalZIndex>,
);

pub fn put_the_pots(
    mut commands: Commands,
    moving: Res<Moving>,
    mut pots: Query<APot>,
    mut lights: Query<(&Shines, &mut There), Without<Pot>>,
    mut faces: Query<(&Face, &mut UiTransform, &mut Visibility), Without<Pot>>,
) {
    let Some((tossing, time)) = moving.tossing() else {
        return;
    };
    for (light, mut there) in &mut lights {
        there.set_if_neq(There(tossing.there(light.0, time).light));
    }
    for (entity, it, mut there, mut seen, mut faint, over) in &mut pots {
        faint.set_if_neq(There(tossing.there(it.0, time).pot));
        // One on its way to a winner or back passes in front of everything, and the main pot in front of a pan.
        let in_front = (tossing.stands().len() - it.0) as i32;
        match tossing.is_carried(it.0, time) {
            true if over.is_none() => drop(commands.entity(entity).insert(GlobalZIndex(in_front))),
            false if over.is_some() => drop(commands.entity(entity).remove::<GlobalZIndex>()),
            _ => {}
        }
        let stand = &tossing.stands()[it.0];
        // Until it comes out from behind another one it isn't there, and not again once it has gone back.
        let slid = tossing.slid(time);
        let is_there = match (stand.before, stand.after) {
            (None, _) => slid > 0.0,
            (_, None) => slid < 1.0,
            _ => true,
        };
        seen.set_if_neq(shows(is_there));
        there.set_if_neq(moved(tossing, it.0, time));
    }
    for (face, mut there, mut seen) in &mut faces {
        let (slid, appeared) = (tossing.slid(time), tossing.appeared(time));
        let (now, large) = match (face.before, face.after) {
            (Some(before), Some(after)) => {
                let between = |one: Vec2, other: Vec2| one.lerp(other, slid);
                let min = between(before.min, after.min);
                let now = Rect::from_corners(min, between(before.max, after.max));
                (now, now.width() / after.width())
            }
            (None, Some(after)) => (after, appeared),
            (Some(before), None) => (before, 1.0 - slid),
            (None, None) => continue,
        };
        let drawn = face.after.or(face.before).unwrap_or(now);
        let by = now.center() - drawn.center();
        seen.set_if_neq(shows(large > 0.0));
        there.set_if_neq(UiTransform {
            translation: Val2::px(by.x, by.y),
            scale: Vec2::splat(large),
            ..default()
        });
    }
}

fn shows(is_there: bool) -> Visibility {
    match is_there {
        true => Visibility::Inherited,
        false => Visibility::Hidden,
    }
}

/// How a chip is drawn on its pot now.
struct Drawn {
    at: UiTransform,
    over: Over,
    look: Look,
}

/// What a chip passes in front of. Of two the one with the higher number is nearer.
#[derive(Clone, Copy)]
enum Over {
    /// What belongs to its pot and has a lower number.
    ThePot(i32),
    Everything(i32),
}

type AChip<'a> = (
    Entity,
    &'a OnItsWay,
    &'a ChildOf,
    &'a MaterialNode<Paint>,
    &'a mut Chip,
    &'a mut Where,
    &'a mut UiTransform,
    &'a mut ZIndex,
    Option<&'a mut GlobalZIndex>,
    &'a mut Visibility,
);

/// Puts every chip where it is by now. One that is there for the first time gets a node of its own, which goes
/// with it from pot to pot.
pub fn put_the_chips(
    mut commands: Commands,
    moving: Res<Moving>,
    art: Res<Art>,
    mut paints: ResMut<Assets<Paint>>,
    pots: Query<(Entity, &Pot)>,
    mut chips: Query<AChip>,
) {
    let Some((tossing, time)) = moving.tossing() else {
        return;
    };
    let mut drawn = drawn(tossing, time);
    let pot_of = |pot: usize| {
        let mut pots = pots.iter();
        pots.find(|(_, it)| it.0 == pot).map(|(entity, _)| entity)
    };
    for (entity, chip, on, paint, mut lies, mut is, mut at, mut over, before_all, mut seen) in
        &mut chips
    {
        let Some((now, drawn)) = drawn.get_mut(chip.0).and_then(Option::take) else {
            seen.set_if_neq(Visibility::Hidden);
            continue;
        };
        if let Some(pot) = pot_of(now.pot).filter(|pot| *pot != on.parent()) {
            commands.entity(pot).add_child(entity);
        }
        lies.set_if_neq(now.chip);
        is.set_if_neq(now.is);
        at.set_if_neq(drawn.at);
        seen.set_if_neq(visible(now.is));
        match (drawn.over, before_all) {
            (Over::ThePot(depth), None) => drop(over.set_if_neq(ZIndex(depth))),
            (Over::ThePot(depth), Some(_)) => {
                over.set_if_neq(ZIndex(depth));
                commands.entity(entity).remove::<GlobalZIndex>();
            }
            (Over::Everything(depth), Some(mut it)) => drop(it.set_if_neq(GlobalZIndex(depth))),
            (Over::Everything(depth), None) => {
                commands.entity(entity).insert(GlobalZIndex(depth));
            }
        }
        if paints
            .get(&paint.0)
            .is_some_and(|it| !it.looks(&drawn.look))
            && let Some(mut paint) = paints.get_mut(&paint.0)
        {
            paint.look_like(drawn.look);
        }
    }
    let face = art.pots.face();
    for (index, it) in drawn.into_iter().enumerate() {
        let Some((now, drawn)) = it else { continue };
        let Some(pot) = pot_of(now.pot) else { continue };
        let paint = paints.add(Paint::looking(drawn.look, face.clone()));
        let mut chip = commands.spawn((
            chip::around_its_middle(),
            OnItsWay(index),
            now.chip,
            now.is,
            drawn.at,
            visible(now.is),
            MaterialNode(paint),
            Pickable::IGNORE,
            ChildOf(pot),
        ));
        match drawn.over {
            Over::ThePot(depth) => chip.insert(ZIndex(depth)),
            Over::Everything(depth) => chip.insert((ZIndex::default(), GlobalZIndex(depth))),
        };
    }
}

/// One in the air is there even if the pan to which it flies has yet to come.
fn visible(is: Where) -> Visibility {
    match is {
        Where::InTheAir => Visibility::Visible,
        _ => Visibility::Inherited,
    }
}

/// Every chip that is to be seen now, and how it is drawn.
fn drawn(tossing: &Tossing, time: f32) -> Vec<Option<(Now, Drawn)>> {
    let now: Vec<Option<Now>> = (0..tossing.chips())
        .map(|it| tossing.chip(it, time))
        .collect();
    let of_each = (0..tossing.stands().len()).map(|pot| {
        let its = now.iter().flatten().filter(|it| it.pot == pot);
        let inside: Vec<Chip> = its
            .filter(|it| it.is == Where::InThePot)
            .map(|it| it.chip)
            .collect();
        let vessel = tossing.stands()[pot].vessel;
        let (place, moved) = (drawn_at(tossing, pot), as_moved(tossing, pot, time));
        (inside, vessel.area(&place).min, vessel.seen(&place), moved)
    });
    let of_each: Vec<_> = of_each.collect();
    // Of two in the air the nearer one is in front.
    let in_the_air = now.iter().flatten().filter(|it| it.is == Where::InTheAir);
    let in_the_air: Vec<f32> = in_the_air.map(|it| it.chip.at.z).collect();
    let in_front = |chip: &Chip| {
        let farther = in_the_air.iter().filter(|it| **it < chip.at.z);
        1 + farther.count() as i32
    };
    let drawn = now.into_iter().map(|now| {
        let now = now?;
        let (inside, corner, seen, moved) = &of_each[now.pot];
        let vessel = tossing.stands()[now.pot].vessel;
        let middle = now.chip.middle(&now.seen);
        let (at, larger) = match now.is {
            Where::InThePot => (now.chip.middle(seen) - corner, seen.scale),
            // The pot takes along what is drawn on it, but not what is beside it or in the air.
            _ => {
                let at = moved.inverse().transform_point2(middle);
                (at, now.seen.scale / moved.matrix2.x_axis.length())
            }
        };
        let below = inside.iter().filter(|it| now.chip.is_drawn_over(it));
        let below = below.count() as i32;
        let (over, buried, under) = match now.is {
            Where::InThePot => {
                let (opening, seen) = vessel.as_painted();
                let over = match now.chip.is_over_the_rim() {
                    true => FRONT + 1 + below,
                    false => INSIDE + below,
                };
                let under = Under::Opening(opening, seen);
                (Over::ThePot(over), buried(&now.chip, inside), under)
            }
            Where::InTheAir => {
                let over = Over::Everything(in_front(&now.chip));
                (over, 0.0, Under::Nothing)
            }
            Where::OnTheTable => {
                let is_behind = now.chip.at.z < 0.0 && !now.chip.is_over_the_rim();
                let over = if is_behind { BEHIND } else { NEARER };
                let under = match now.chip.at.y - TABLE < LIES_LOW {
                    true => Under::Table,
                    false => Under::Nothing,
                };
                (Over::ThePot(over + now.chip.at.z as i32), 0.0, under)
            }
        };
        let drawn = Drawn {
            at: UiTransform {
                translation: Val2::px(at.x, at.y),
                scale: Vec2::splat(larger / chip::DRAWN_AT),
                ..default()
            },
            over,
            look: Look::of(&now.chip, buried, under).faint(tossing.chips_there(time)),
        };
        Some((now, drawn))
    });
    drawn.collect()
}

/// How high over the table the middle of a chip is at most, if its shadow falls close under it.
const LIES_LOW: f32 = 1.2;

/// Puts the shadow of every chip in the air on the table under it. The higher it is, the larger and the fainter
/// that is.
pub fn put_the_shadows(
    mut commands: Commands,
    moving: Res<Moving>,
    art: Res<Art>,
    mut paints: ResMut<Assets<Paint>>,
    layer: Query<Entity, With<Shadows>>,
    mut shadows: Query<(
        &ShadowOf,
        &MaterialNode<Paint>,
        &mut UiTransform,
        &mut Visibility,
    )>,
) {
    let (Some((tossing, time)), Some(layer)) = (moving.tossing(), layer.iter().next()) else {
        return;
    };
    let falls = |chip: usize| {
        let now = tossing.chip(chip, time)?;
        let height = now.chip.at.y - TABLE;
        let is_up = now.is != Where::InThePot && height >= LIES_LOW;
        let near = (1.0 - height / 34.0).clamp(0.15, 1.0);
        let under = Chip {
            at: now.chip.at.with_y(TABLE),
            ..now.chip
        };
        let off = Vec2::new(0.3, 0.25) * now.seen.scale;
        let at = UiTransform {
            translation: {
                let at = under.middle(&now.seen) + off;
                Val2::px(at.x, at.y)
            },
            scale: Vec2::splat((1.5 - 0.5 * near) * now.seen.scale / chip::DRAWN_AT),
            ..default()
        };
        is_up.then_some((at, Look::of_a_shadow(0.75 * near)))
    };
    let mut there = vec![false; tossing.chips()];
    for (ShadowOf(chip), paint, mut at, mut seen) in &mut shadows {
        there[*chip] = true;
        let falls = falls(*chip);
        seen.set_if_neq(shows(falls.is_some()));
        if let (Some((now, look)), Some(mut paint)) = (falls, paints.get_mut(&paint.0)) {
            at.set_if_neq(now);
            paint.look_like(look);
        }
    }
    for chip in (0..there.len()).filter(|it| !there[*it]) {
        let Some((at, look)) = falls(chip) else {
            continue;
        };
        let paint = paints.add(Paint::looking(look, art.pots.face()));
        commands.spawn((
            chip::around_its_middle(),
            ShadowOf(chip),
            at,
            MaterialNode(paint),
            Pickable::IGNORE,
            ChildOf(layer),
        ));
    }
}

type ANumber<'a> = (
    &'a Counts,
    &'a mut Text,
    &'a mut There,
    &'a mut UiTransform,
    &'a mut Visibility,
);

/// How far down a number comes from one chip to the next, in pixels of the still.
const ROLLS: f32 = 20.0;

/// Has every number say how many chips there are by now.
pub fn put_the_numbers(
    moving: Res<Moving>,
    mut numbers: Query<ANumber>,
    mut labels: Query<(&GoesWith, &mut Node)>,
) {
    let Some((tossing, time)) = moving.tossing() else {
        return;
    };
    let is_there = |what: Counted, chips: Chips| matches!(what, Counted::Stack(_)) || chips > 0;
    for (counts, mut text, mut there, mut at, mut seen) in &mut numbers {
        let Reading {
            chips,
            between,
            swells,
            shakes,
        } = tossing.reads(counts.0, time);
        let words = chips.to_string();
        if text.0 != words {
            text.0 = words;
        }
        let its = match counts.0 {
            Counted::Pot(pot) => tossing.there(pot, time).number,
            _ => 1.0,
        };
        there.set_if_neq(There(its * (1.0 - 0.75 * between.abs())));
        at.set_if_neq(UiTransform {
            translation: Val2::px(shakes, -ROLLS * between),
            scale: Vec2::splat(swells),
            ..default()
        });
        seen.set_if_neq(shows(is_there(counts.0, chips)));
    }
    for (label, mut node) in &mut labels {
        let is_there = is_there(label.0, tossing.reads(label.0, time).chips);
        let display = if is_there {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
}
