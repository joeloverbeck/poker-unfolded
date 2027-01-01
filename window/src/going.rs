//! How the window goes from one place to another, as the film `movement-around-it.mp4` of
//! `art/rounds/08-pot-and-movement` has it. The hall comes nearer and fades, and the table appears behind it. After a
//! hand the table draws back until it is the small picture on the sheet, and comes nearer again the same way.
//!
//! The owner is at the new place at once, and only how it looks comes later. So its buttons can be used from the first
//! moment, where they will be at rest: see [`opening::in_place`](crate::opening). The place that they have left is out
//! of reach, and what is still seen of it is the last picture that it had.
//!
//! What moves on the table waits until it has come near, and the next event waits for both. Any press finishes them.

use std::time::Duration;

use bevy::prelude::*;
use bevy::window::RequestRedraw;

use crate::Layer;
use crate::between_hands;
use crate::by_itself::Clock;
use crate::fading::There;
use crate::moving::{AT_REST, in_and_out, ms, part, still_moves};
use crate::opening::{Gone, out_of_reach};
use crate::paint::{STILL, sized_around};
use crate::play::Table;
use crate::writing::YourPage;

/// Where the owner can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Hall,
    Table,
    /// The sheet between two hands, and at the end of the evening.
    Sheet,
}

impl Place {
    pub fn of(table: &Table) -> Self {
        if table.hall().is_some() {
            Place::Hall
        } else if table.at_the_sheet() {
            Place::Sheet
        } else {
            Place::Table
        }
    }
}

/// A box as large as the whole still that is drawn in another way than at rest while the window goes somewhere.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(There(1.0))]
pub enum Part {
    /// The hall with its two fields.
    Hall,
    /// The table with all that stands around it.
    Table,
    /// What cuts the table off where the small picture of it ends, and what it holds, which keeps its shape.
    Cut,
    Uncut,
    /// The words, buttons and balloons that stand around what lies on the table.
    Around,
    /// What lies on the small picture: its round corners and the label that says that it can be pressed.
    OnThePicture,
    /// The fields for words and for an amount, which are where the owner is.
    Fields,
}

const FROM_THE_HALL: Duration = ms(900);
const TO_THE_SHEET_OR_BACK: Duration = ms(820);

/// The hall grows by so much as it comes nearer, around the button "Sit down". How large the table is meanwhile at first.
const NEARER: f32 = 0.5;
const SIT_DOWN: Vec2 = Vec2::new(0.82 * STILL.x, 0.62 * STILL.y);
const BEHIND_THE_HALL: f32 = 0.9;
/// The hall begins to fade after this part of the time.
const FADES: f32 = 0.35;

#[derive(Clone, Copy)]
struct Way {
    from: Place,
    to: Place,
    since: Duration,
}

impl Way {
    fn takes(&self) -> Duration {
        match self.from {
            Place::Hall => FROM_THE_HALL,
            Place::Table | Place::Sheet => TO_THE_SHEET_OR_BACK,
        }
    }
}

/// Where the owner is, and the way there as long as the window is on it.
#[derive(Resource, Default)]
pub struct Going {
    at: Option<Place>,
    way: Option<Way>,
    /// Whether the small picture on the sheet can be pressed, or could be when the owner left it.
    opens_the_table: bool,
}

impl Going {
    /// Has the window be where it goes.
    pub fn finish(&mut self, table: &mut impl DetectChangesMut<Inner = Table>) {
        if self.way.take().is_some_and(|it| it.to == Place::Table) {
            table.bypass_change_detection().moves_for(Duration::ZERO);
        }
    }

    /// When the window is where it goes, if it isn't yet.
    pub fn arrives(&self) -> Option<Duration> {
        self.way.map(|it| it.since + it.takes())
    }

    /// Whether this place can be seen although the owner has left it.
    pub fn leaves(&self, place: Place) -> bool {
        self.way.is_some_and(|it| it.from == place)
    }

    /// Whether the window is still on its way to this place.
    #[cfg(test)]
    pub fn comes_to(&self, place: Place) -> bool {
        self.way.is_some_and(|it| it.to == place)
    }

    /// Whether the label on the small picture says that it can be pressed, if the table comes out of it or goes there.
    pub fn picture(&self) -> Option<bool> {
        let way = self.way.as_ref()?;
        (way.from != Place::Hall).then_some(self.opens_the_table)
    }

    /// The way if it [still goes on](still_moves) by now.
    pub fn moves(&self, now: Duration) -> Option<(Duration, Duration)> {
        let way = self.way.as_ref()?;
        still_moves(way.since, way.takes(), now)
    }
}

/// Notes when the owner has come to another place, and has the next event wait until the window is there too. Where
/// something opens over that place by itself it is there at once.
pub fn note(mut going: ResMut<Going>, mut table: ResMut<Table>, clock: Res<Clock>) {
    let place = Place::of(&table);
    let from = going.at.replace(place);
    if let Some(from) = from.filter(|it| *it != place) {
        let way = Way {
            from,
            to: place,
            since: clock.now(),
        };
        going.way = Some(way);
        if place == Place::Table {
            let table = table.bypass_change_detection();
            table.moves_for(way.takes() + AT_REST);
        }
    }
    if place == Place::Sheet {
        going.opens_the_table = between_hands::opens_the_table(&table);
    }
    if place != Place::Hall && table.frozen() {
        going.finish(&mut table);
    }
}

/// How everything is drawn at one moment.
struct Seen {
    table: UiTransform,
    /// How much of its height the table keeps.
    high: f32,
    /// How much is seen of what stands around it, and of what lies on the small picture of it.
    around: f32,
    on_the_picture: f32,
    hall: UiTransform,
    hall_there: f32,
    /// Whether the table passes in front of the fields, which are on the sheet already.
    in_front: bool,
}

impl Seen {
    const AT_REST: Seen = Seen {
        table: UiTransform::IDENTITY,
        high: 1.0,
        around: 1.0,
        on_the_picture: 0.0,
        hall: UiTransform::IDENTITY,
        hall_there: 1.0,
        in_front: false,
    };

    fn on(way: &Way, now: Duration) -> Seen {
        let part = part(now.saturating_sub(way.since), way.takes());
        if way.from == Place::Hall {
            let far = in_and_out(part);
            let fades = ((part - FADES) / (1.0 - FADES)).max(0.0);
            return Seen {
                table: UiTransform::from_scale(Vec2::splat(BEHIND_THE_HALL.lerp(1.0, far))),
                hall: sized_around(SIT_DOWN - 0.5 * STILL, Vec2::splat(1.0 + NEARER * far)),
                hall_there: 1.0 - in_and_out(fades),
                ..Seen::AT_REST
            };
        }
        // Back is the same way, seen from its end.
        let back = way.to == Place::Table;
        let part = if back { 1.0 - part } else { part };
        let far = in_and_out(part);
        let picture = between_hands::PICTURE;
        let off = far * picture.off;
        Seen {
            table: UiTransform {
                translation: Val2::px(off.x, off.y),
                scale: Vec2::splat(1.0.lerp(picture.large, far)),
                ..default()
            },
            high: 1.0.lerp(picture.high, far),
            around: 1.0 - in_and_out((2.0 * part).min(1.0)),
            on_the_picture: in_and_out((2.0 * part - 1.0).max(0.0)),
            in_front: !back,
            ..Seen::AT_REST
        }
    }

    /// How this part is drawn, and how much is seen of it.
    fn of(&self, part: Part) -> (UiTransform, f32) {
        let high = |by: f32| UiTransform::from_scale(Vec2::new(1.0, by));
        match part {
            Part::Hall => (self.hall, self.hall_there),
            Part::Table => (self.table, 1.0),
            Part::Cut => (high(self.high), 1.0),
            Part::Uncut => (high(self.high.recip()), 1.0),
            Part::Around => (UiTransform::IDENTITY, self.around),
            Part::OnThePicture => (between_hands::PICTURE.undone(), self.on_the_picture),
            Part::Fields if self.in_front => (UiTransform::IDENTITY, 1.0),
            Part::Fields => (self.table, self.around),
        }
    }
}

type OfAPart<'a> = (
    &'a Part,
    &'a mut UiTransform,
    &'a mut There,
    Option<&'a mut ZIndex>,
);

/// Draws both places as they are by now, and asks for the next picture while the window is on its way. What the owner
/// has left is out of reach, and goes once the window has arrived.
pub fn put(
    mut commands: Commands,
    (mut going, table, clock): (ResMut<Going>, Res<Table>, Res<Clock>),
    layers: Query<(Entity, &Layer, Option<&Children>)>,
    (holds, gone): (Query<&Children>, Query<(), With<Gone>>),
    mut parts: Query<OfAPart>,
    mut fields: Single<(Entity, &mut Visibility), With<YourPage>>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let now = clock.now();
    going.way.take_if(|it| now >= it.since + it.takes());
    let seen = match &going.way {
        Some(way) => Seen::on(way, now),
        None => Seen::AT_REST,
    };
    for (part, mut at, mut there, depth) in &mut parts {
        let (drawn, seen_of_it) = seen.of(*part);
        at.set_if_neq(drawn);
        there.set_if_neq(There(seen_of_it));
        if let Some(mut depth) = depth.filter(|_| *part == Part::Table) {
            depth.set_if_neq(ZIndex(i32::from(seen.in_front)));
        }
    }
    let place = Place::of(&table);
    for (_, layer, pictures) in &layers {
        // The table is drawn as the small picture on the way to the sheet, and cannot be pressed there.
        let is_left = match layer {
            Layer::OnThePicture => true,
            _ => layer.place().is_some_and(|it| it != place),
        };
        for &picture in pictures.into_iter().flatten().filter(|_| is_left) {
            if going.way.is_none() {
                commands.entity(picture).despawn();
            } else if !gone.contains(picture) {
                out_of_reach(&mut commands, &holds, picture);
            }
        }
    }
    let (page, visible) = &mut *fields;
    if place != Place::Hall && **visible != Visibility::Hidden {
        if going.leaves(Place::Hall) {
            if !gone.contains(*page) {
                out_of_reach(&mut commands, &holds, *page);
            }
        } else {
            **visible = Visibility::Hidden;
        }
    }
    if going.way.is_some() {
        redraw.write(RequestRedraw);
    }
}
