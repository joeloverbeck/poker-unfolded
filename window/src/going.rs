//! How the window goes from one place to another, as the film `movement-around-it.mp4` of
//! `art/rounds/08-pot-and-movement` has it. The hall comes nearer and fades, and the table appears behind it. After a
//! hand the table draws back until it is the small picture on the sheet, and comes nearer again the same way.
//!
//! The owner is at the new place at once, and only how it looks comes later. So its buttons can be used from the first
//! moment, where they will be at rest: see [`opening::in_place`](crate::opening). The place that they have left is out
//! of reach, and what is still seen of it is the last picture that it had. Only what lies on the table is drawn on as
//! long as it becomes the small picture, which shows the same.
//!
//! What moves on the table waits until it has come near, and the next event waits until everything has come to rest.
//! Any press finishes it.

use std::time::Duration;

use bevy::ecs::query::QueryItem;
use bevy::prelude::*;
use bevy::text::{EditableText, LetterSpacing, LineHeight};
use bevy::ui::UiGlobalTransform;
use bevy::window::RequestRedraw;

use crate::Layer;
use crate::between_hands;
use crate::by_itself::Clock;
use crate::fading::There;
use crate::moving::{AT_REST, in_and_out, ms, part, still_moves};
use crate::opening::{Gone, out_of_reach};
use crate::paint::{STILL, at, sized_around};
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

/// The hall grows by so much as it comes nearer, around this place on the board above the button "Sit down".
const NEARER: f32 = 0.5;
const ON_THE_BOARD: Vec2 = Vec2::new(0.82 * STILL.x, 0.62 * STILL.y);
/// How large the table is at first behind the hall.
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
    opens_the_table: bool,
    /// The last picture of the hall still hides anyone arriving at the table.
    pub hall_covers_table: bool,
}

impl Going {
    /// Has the window be where it goes.
    pub fn finish(&mut self, table: &mut impl DetectChangesMut<Inner = Table>) {
        if self.way.take().is_some() {
            table.bypass_change_detection().moves_until(Duration::ZERO);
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

    /// Whether the table becomes the small picture on the sheet, or comes out of it.
    pub fn passes_the_picture(&self) -> bool {
        self.way.is_some_and(|it| it.from != Place::Hall)
    }

    /// Whether that picture can be pressed, or could be when the owner left the sheet.
    pub fn opens_the_table(&self) -> bool {
        self.opens_the_table
    }

    /// The way if it [still goes on](still_moves) by now.
    pub fn moves(&self, now: Duration) -> Option<(Duration, Duration)> {
        let way = self.way.as_ref()?;
        still_moves(way.since, way.takes(), now)
    }
}

/// What is written in a field, or stands in an empty one.
type Written<'a> = (
    (&'a ComputedNode, &'a UiGlobalTransform),
    &'a InheritedVisibility,
    AnyOf<(&'a Text, &'a EditableText)>,
    (&'a TextFont, &'a TextColor, &'a TextLayout),
    (&'a LetterSpacing, &'a LineHeight),
);

/// Notes when the owner has come to another place, and has the next event wait until the window is there too. Where
/// something opens over that place by itself it is there at once.
///
/// The fields go on to the new place at once, so the last picture of the old one keeps a copy of the words in them.
pub fn note(
    mut commands: Commands,
    (mut going, mut table): (ResMut<Going>, ResMut<Table>),
    clock: Res<Clock>,
    layers: Query<(Entity, &Layer)>,
    parts: Query<(Entity, &Part, &UiGlobalTransform)>,
    holds: Query<&Children>,
    written: Query<Written>,
) {
    let place = Place::of(&table);
    let from = going.at.replace(place);
    if let Some(from) = from.filter(|it| *it != place) {
        let way = Way {
            from,
            to: place,
            since: clock.now(),
        };
        going.way = Some(way);
        let at_rest = way.since + way.takes() + AT_REST;
        table.bypass_change_detection().moves_until(at_rest);
        let left = |layer: &Layer| layer.place() == Some(from) && layer.is_behind_the_fields();
        let layer = layers.iter().find(|(_, layer)| left(layer));
        let fields = parts.iter().find(|(_, part, _)| **part == Part::Fields);
        if let Some(((layer, _), (fields, _, middle))) = layer.zip(fields) {
            for it in written.iter_many(holds.iter_descendants(fields)).flatten() {
                if let Some(copy) = copied(it, middle.translation) {
                    commands.entity(layer).with_child(copy);
                }
            }
        }
    }
    if place == Place::Sheet {
        going.opens_the_table = between_hands::opens_the_table(&table);
    }
    if place != Place::Hall && table.frozen() {
        going.finish(&mut table);
    }
}

/// The same words where they stand in the window, whose middle is this, if they are seen.
fn copied(
    ((node, place), is_seen, (stands, typed), look, lines): QueryItem<Written>,
    middle: Vec2,
) -> Option<impl Bundle> {
    let words = match (stands, typed) {
        (Some(stands), _) => stands.0.clone(),
        (None, typed) => typed?.value().to_string(),
    };
    if !is_seen.get() || node.is_empty() || words.is_empty() {
        return None;
    }
    let scale = node.inverse_scale_factor();
    let size = scale * node.size();
    let corner = scale * (place.translation - middle) + 0.5 * (STILL - size);
    let (font, colour, layout) = look;
    Some((
        at(corner.x, corner.y, size.x, size.y),
        Text(words),
        (font.clone(), *colour, *layout, *lines.0, *lines.1),
        Pickable::IGNORE,
    ))
}

/// How everything is drawn at one moment.
struct Seen {
    table: UiTransform,
    /// What cuts it off, and what that holds.
    cut: [UiTransform; 2],
    /// How much is seen of what stands around it, and of what lies on the small picture of it.
    around: f32,
    on_the_picture: f32,
    hall: UiTransform,
    hall_there: f32,
    /// Whether the table passes in front of the fields, which are on the sheet already.
    in_front: bool,
}

impl Seen {
    /// Where no way goes on.
    const IN_ITS_PLACE: Seen = Seen {
        table: UiTransform::IDENTITY,
        cut: [UiTransform::IDENTITY; 2],
        around: 1.0,
        on_the_picture: 0.0,
        hall: UiTransform::IDENTITY,
        hall_there: 1.0,
        in_front: false,
    };

    fn on(way: &Way, now: Duration) -> Seen {
        let time = part(now.saturating_sub(way.since), way.takes());
        if way.from == Place::Hall {
            let far = in_and_out(time);
            let fades = ((time - FADES) / (1.0 - FADES)).max(0.0);
            return Seen {
                table: UiTransform::from_scale(Vec2::splat(BEHIND_THE_HALL.lerp(1.0, far))),
                hall: sized_around(ON_THE_BOARD - 0.5 * STILL, Vec2::splat(1.0 + NEARER * far)),
                hall_there: 1.0 - in_and_out(fades),
                ..Seen::IN_ITS_PLACE
            };
        }
        // Back is the same way, seen from its end.
        let back = way.to == Place::Table;
        let time = if back { 1.0 - time } else { time };
        let far = in_and_out(time);
        let picture = between_hands::PICTURE;
        Seen {
            table: picture.towards(far),
            cut: picture.cut_off(far),
            around: 1.0 - in_and_out((2.0 * time).min(1.0)),
            on_the_picture: in_and_out((2.0 * time - 1.0).max(0.0)),
            in_front: !back,
            ..Seen::IN_ITS_PLACE
        }
    }

    /// How this part is drawn, and how much is seen of it.
    fn of(&self, part: Part) -> (UiTransform, f32) {
        match part {
            Part::Hall => (self.hall, self.hall_there),
            Part::Table => (self.table, 1.0),
            Part::Cut => (self.cut[0], 1.0),
            Part::Uncut => (self.cut[1], 1.0),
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
    (&'a mut ZIndex, &'a mut Visibility),
);

/// Draws both places as they are by now, and asks for the next picture while the window is on its way. What the owner
/// has left is out of reach, and goes once the window has arrived.
pub fn put(
    mut commands: Commands,
    (mut going, table, clock): (ResMut<Going>, Res<Table>, Res<Clock>),
    layers: Query<(Entity, &Layer, Option<&Children>)>,
    (holds, gone): (Query<&Children>, Query<(), With<Gone>>),
    mut parts: Query<OfAPart>,
    page: Single<Entity, With<YourPage>>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let now = clock.now();
    if going.moves(now).is_none() {
        going.way = None;
    }
    let seen = match &going.way {
        Some(way) => Seen::on(way, now),
        None => Seen::IN_ITS_PLACE,
    };
    going.hall_covers_table = going.leaves(Place::Hall) && seen.hall_there == 1.;
    let place = Place::of(&table);
    for (part, mut at, mut there, (mut depth, mut visible)) in &mut parts {
        let (drawn, seen_of_it) = seen.of(*part);
        at.set_if_neq(drawn);
        there.set_if_neq(There(seen_of_it));
        match part {
            Part::Table => {
                depth.set_if_neq(ZIndex(i32::from(seen.in_front)));
            }
            Part::Hall if place != Place::Hall && !going.leaves(Place::Hall) => {
                visible.set_if_neq(Visibility::Hidden);
            }
            _ => {}
        }
    }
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
    if place != Place::Hall && !gone.contains(*page) {
        out_of_reach(&mut commands, &holds, *page);
    }
    if going.way.is_some() {
        redraw.write(RequestRedraw);
    }
}
