//! How the amount rolls to a number that a button has set, as `art/rounds/08-pot-and-movement` has it.
//!
//! The field has the new amount at once, and so has everything that says it. While a number rolls in the
//! field's place, the field's own is only not to be seen.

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

impl Way {
    /// Longer the further it goes, in milliseconds.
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
        let beside = (number - seen) as f32;
        // Many numbers go by too fast for each to come and go in full.
        let strength = match self.from.abs_diff(self.to) {
            0..=9 => 1.0,
            _ => 0.35,
        };
        let faint = 0.8 * beside.abs() * strength;
        Some((seen as u32, 18.0 * beside * strength, 1.0 - faint))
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
