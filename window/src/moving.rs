//! What moves on the table, as `art/rounds/08-pot-and-movement` has it. The picture at rest is always complete,
//! and a movement leads to it from the picture before: until then some of what lies there is seen on its way.
//! It is worked out from what has come on show and from the time since then, so a slow picture skips ahead.
//! The game knows nothing of it.
//!
//! Any press of a button or a key finishes it, and does what it would do anyway. Nothing moves where the table
//! is out of reach. The next event waits until everything has come to rest.

use std::f32::consts::PI;
use std::time::Duration;

use bevy::input::mouse::MouseButtonInput;
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::window::{Ime, RequestRedraw};
use poker_unfolded::{Action, Event, Moment, View};

use crate::arrivals::Keyed;
use crate::by_itself::Clock;
use crate::cards::Pose;
use crate::deck::under_the_deck;
use crate::lying::{Is, Lies, Looks};
use crate::play::Table;
use crate::table;

/// The movement to the moment on show, until it has come to rest.
#[derive(Resource, Default)]
pub struct Moving {
    /// The live moment of the last picture.
    seen: Option<Moment>,
    movement: Option<Movement>,
}

struct Movement {
    began: Duration,
    slides: Vec<Slide>,
}

/// A card that slides over the table, face down, to where it lies at rest.
struct Slide {
    card: Is,
    from: Pose,
    /// How long after the movement has begun the card leaves, and how long it is on its way.
    leaves: Duration,
    takes: Duration,
}

/// The two cards of whoever folds leave one so long after the other, and each is so long on its way.
const FOLDED_APART: Duration = Duration::from_millis(120);
const FOLDED: Duration = Duration::from_millis(800);

impl Movement {
    /// What moves once the last event of this view has come on show.
    fn to(view: &View, began: Duration) -> Option<Movement> {
        let Event::Acted {
            seat,
            action: Action::Fold,
            ..
        } = view.history.last()?
        else {
            return None;
        };
        // They are the last two that have come under the deck.
        let lay = under_the_deck(view).count() - 2;
        let cards = table::held_by(*seat).into_iter().enumerate();
        let slides = cards.map(|(index, from)| Slide {
            card: Is::UnderTheDeck(lay + index),
            from,
            leaves: FOLDED_APART * index as u32,
            takes: FOLDED,
        });
        Some(Movement {
            began,
            slides: slides.collect(),
        })
    }

    fn takes(&self) -> Duration {
        let ends = self.slides.iter().map(|it| it.leaves + it.takes);
        ends.max().unwrap_or_default()
    }

    fn is_over(&self, now: Duration) -> bool {
        now >= self.began + self.takes()
    }
}

impl Slide {
    /// Where the card is so long after the movement has begun, and how far it is lifted, from 0 to 1.
    fn at(&self, time: Duration, rest: &Pose) -> (Pose, f32) {
        let on_its_way = time.saturating_sub(self.leaves);
        if on_its_way >= self.takes {
            return (*rest, 0.0);
        }
        let part = on_its_way.div_duration_f32(self.takes);
        let (there, lifted) = (in_and_out(part), (PI * part).sin());
        let there = Pose {
            middle: self.from.middle.lerp(rest.middle, there) - Vec2::new(0.0, RISES * lifted),
            width: self.from.width.lerp(rest.width, there),
            turned: self.from.turned.lerp(rest.turned, there) - TURNS * lifted,
        };
        (there, lifted)
    }
}

/// How far a card rises on its way, in pixels of the still, and how many degrees it turns back meanwhile.
const RISES: f32 = 38.0;
const TURNS: f32 = 26.0;

/// How far something has come after this part of its time, if it starts and stops gently.
fn in_and_out(part: f32) -> f32 {
    part * part * (3.0 - 2.0 * part)
}

impl Moving {
    /// How long what moves has been moving by now.
    #[cfg(any(test, feature = "undrawn"))]
    pub fn moved_for(&self, now: Duration) -> Option<Duration> {
        self.movement.as_ref().map(|it| now - it.began)
    }

    fn finish(&mut self, table: &mut ResMut<Table>) {
        if self.movement.take().is_some() {
            table.bypass_change_detection().moves_for(Duration::ZERO);
        }
    }
}

/// Finishes what moves at the press of any button or key. A key that is held down is pressed only once.
pub fn finish_at_a_press(
    mut buttons: MessageReader<MouseButtonInput>,
    mut touches: MessageReader<TouchInput>,
    mut keys: MessageReader<Keyed>,
    mut composed: MessageReader<Ime>,
    mut moving: ResMut<Moving>,
    mut table: ResMut<Table>,
) {
    let buttons = buttons.read().filter(|it| it.state.is_pressed());
    let touches = touches.read();
    let touches = touches.filter(|it| it.phase == TouchPhase::Started);
    let keys = keys.read().filter(|key| {
        let Keyed { input, made_up, .. } = key;
        !made_up && !input.repeat && input.state.is_pressed()
    });
    // An input method can keep the keys to itself, and tells only what it makes of them.
    let composed = composed.read().filter(|it| match it {
        Ime::Preedit { value, .. } | Ime::Commit { value, .. } => !value.is_empty(),
        _ => false,
    });
    if buttons.count() + touches.count() + keys.count() + composed.count() > 0 {
        moving.finish(&mut table);
    }
}

/// Begins what moves for an event that has just come on show, in place of what still did.
pub fn begin(mut table: ResMut<Table>, clock: Res<Clock>, mut moving: ResMut<Moving>) {
    if table.hall().is_some() {
        return;
    }
    let moment = table.live_view().moment;
    let seen = moving.seen.replace(moment);
    if table.frozen() || table.at_the_sheet() {
        moving.finish(&mut table);
    } else if seen.is_some_and(|it| it != moment) {
        moving.finish(&mut table);
        moving.movement = Movement::to(table.live_view(), clock.now());
        if let Some(movement) = &moving.movement {
            let takes = movement.takes();
            table.bypass_change_detection().moves_for(takes);
        }
    }
}

type Lying<'a> = (
    &'a Lies,
    &'a mut Node,
    &'a mut UiTransform,
    &'a mut BoxShadow,
);

/// Puts what moves where it is by now, and everything else where it lies. Asks for the next picture until all
/// has come to rest.
pub fn put(
    mut moving: ResMut<Moving>,
    clock: Res<Clock>,
    mut lying: Query<Lying>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let now = clock.now();
    moving.movement.take_if(|it| it.is_over(now));
    let movement = moving.movement.as_ref();
    for (lies, mut node, mut turn, mut shadow) in &mut lying {
        let Looks::Back(rest) = &lies.looks else {
            continue;
        };
        let slide = movement.and_then(|it| {
            let slide = it.slides.iter().find(|slide| slide.card == lies.is)?;
            Some(slide.at(now - it.began, rest))
        });
        let (pose, lifted) = slide.unwrap_or((*rest, 0.0));
        let (its_node, its_turn, its_shadow) = pose.seen(lifted);
        node.set_if_neq(its_node);
        turn.set_if_neq(its_turn);
        shadow.set_if_neq(its_shadow);
    }
    if movement.is_some() {
        redraw.write(RequestRedraw);
    }
}
