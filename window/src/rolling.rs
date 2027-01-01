//! How the amount rolls to a number that a button has set, as `art/rounds/08-pot-and-movement` has it.
//!
//! The field has the new amount at once, and so has everything that says it. While the number rolls, it stands
//! in front of the field, whose own number is invisible.

use std::time::Duration;

use bevy::prelude::*;
use bevy::window::RequestRedraw;

use crate::Amount;
use crate::art::NAVY;
use crate::by_itself::Clock;
use crate::moving::{in_and_out, ms, part};
use crate::named::Control;
use crate::paint::Parent;
use crate::play::Table;

/// The number that is seen on its way.
#[derive(Component)]
pub struct Rolling;

pub fn number(parent: &mut Parent, place: Node, font: impl Bundle) {
    let looks = (Text::default(), TextLayout::justify(Justify::Center), font);
    let named = (Rolling, Control("amount on its way"), Pickable::IGNORE);
    let place = Node {
        display: Display::None,
        ..place
    };
    parent.spawn((place, named, looks));
}

/// From which amount to which it rolls, if it does.
#[derive(Resource, Default)]
pub struct Roll(Option<Way>);

#[derive(Clone, Copy)]
struct Way {
    from: u32,
    to: u32,
    since: Duration,
}

impl Roll {
    pub fn begin(&mut self, from: &str, to: &str, now: Duration) {
        let (from, to) = (from.parse(), to.parse());
        self.0 = from.ok().zip(to.ok()).map(|(from, to)| Way {
            from,
            to,
            since: now,
        });
    }

    pub fn finish(&mut self) {
        self.0 = None;
    }

    /// Whether it has asked for another picture.
    #[cfg(any(test, feature = "undrawn"))]
    pub fn goes_on(&self) -> bool {
        self.0.is_some()
    }
}

/// How far a number goes up from its place until the next one comes from below, in pixels of the still, and how
/// much of it fades on the way.
const ROLLS: f32 = 9.0;
const FADES: f32 = 0.4;

/// Over a longer way than this, the numbers go by too fast for each to come and go in full. They do so much of it.
const ONE_BY_ONE: u32 = 9;
const FAST: f32 = 0.35;

impl Way {
    /// How long it takes, which is longer the further it goes.
    fn takes(&self) -> Duration {
        let far = u64::from(self.from.abs_diff(self.to));
        ms((150 + 8 * far).min(420))
    }

    /// The number that is seen now, how far above its place it is, and how strong.
    fn at(&self, now: Duration) -> Option<(u32, f32, f32)> {
        let passed = part(now.saturating_sub(self.since), self.takes());
        if passed >= 1.0 {
            return None;
        }
        let (from, to) = (f64::from(self.from), f64::from(self.to));
        let number = from + (to - from) * f64::from(in_and_out(passed));
        let seen = number.round();
        let in_full = match self.from.abs_diff(self.to) {
            0..=ONE_BY_ONE => 1.0,
            _ => FAST,
        };
        // From -1, where it has just come from below, to 1, where it gives way to the next.
        let away = 2.0 * (number - seen) as f32 * in_full;
        Some((seen as u32, ROLLS * away, 1.0 - FADES * away.abs()))
    }
}

type Seen<'a> = (
    &'a mut Text,
    &'a mut Node,
    &'a mut UiTransform,
    &'a mut TextColor,
);

type OfTheField = (With<Amount>, Without<Rolling>);

/// Shows the number that is on its way in place of the one in the field, and asks for the next picture.
pub fn put(
    mut roll: ResMut<Roll>,
    clock: Res<Clock>,
    table: Res<Table>,
    mut field: Single<(&Node, &mut TextColor), OfTheField>,
    mut number: Single<Seen, With<Rolling>>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let (box_of_it, ink) = &mut *field;
    let (words, place, at, colour) = &mut *number;
    let is_open = box_of_it.display != Display::None;
    // A new decision, and what is typed, bring another amount.
    let way = (roll.0).filter(|it| is_open && table.amount.parse() == Ok(it.to));
    let seen = way.and_then(|it| it.at(clock.now()));
    let Some((seen, up, strength)) = seen else {
        if roll.0.is_some() {
            roll.finish();
        }
        ink.set_if_neq(TextColor(NAVY));
        if place.display != Display::None {
            place.display = Display::None;
        }
        return;
    };
    ink.set_if_neq(TextColor(NAVY.with_alpha(0.0)));
    place.display = Display::Flex;
    words.set_if_neq(Text(seen.to_string()));
    at.translation = Val2::px(0.0, -up);
    colour.0 = NAVY.with_alpha(strength);
    redraw.write(RequestRedraw);
}
