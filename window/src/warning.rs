//! Why something was not done, such as placing a wager, said where the owner is looking. It opens softly in its
//! place.
//!
//! All of them are drawn afresh after every change. What counts here is what each said in the last picture, so one
//! that says the same again does not open again. Any press finishes this, and nothing waits for it.

use std::time::Duration;

use bevy::prelude::*;
use bevy::window::RequestRedraw;
use poker_unfolded::Seat;

use crate::by_itself::Clock;
use crate::fading::There;
use crate::moving::still_moves;
use crate::named::Control;
use crate::opening::{OPENS, in_its_place};
use crate::paint::{Parent, at};
use crate::play::Table;

/// Where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    /// In the line over the field for words: why nothing was placed, or said.
    OverTheField,
    /// On the sheet between hands: why nothing was said.
    OnTheSheet,
    /// On the button there that deals: why no hand was dealt.
    NotDealt,
    /// Why play has not begun.
    NotReady,
    /// Why whoever sits here could not be woken.
    NotWoken(Seat),
}

/// All that is drawn of one, with what it says and where its middle lies.
#[derive(Component)]
#[require(There(1.0))]
pub struct Warns {
    which: Warning,
    says: String,
    middle: Vec2,
}

/// For what says this where it stands, around its own middle.
pub fn warns(which: Warning, says: &str) -> impl Bundle {
    let warns = Warns {
        which,
        says: says.to_owned(),
        middle: Vec2::ZERO,
    };
    (warns, Control("warning"), Pickable::IGNORE)
}

/// Draws what says this, around this middle.
pub fn warning(
    parent: &mut Parent,
    which: Warning,
    says: &str,
    middle: Vec2,
    fill: impl FnOnce(&mut Parent),
) {
    let says = says.to_owned();
    let warns = Warns {
        which,
        says,
        middle,
    };
    let place = (at(0.0, 0.0, 0.0, 0.0), Pickable::IGNORE);
    parent
        .spawn((place, warns, Control("warning")))
        .with_children(fill);
}

/// A warning that was on show in the last picture.
struct Said {
    which: Warning,
    says: String,
    /// Since when, if it still opens.
    since: Option<Duration>,
}

#[derive(Resource, Default)]
pub struct Warnings(Vec<Said>);

impl Warnings {
    /// Has everything come to rest.
    pub fn finish(&mut self) {
        for it in &mut self.0 {
            it.since = None;
        }
    }

    /// Notes what one says, and tells since when it opens if it still does.
    fn note(&mut self, warns: &Warns, now: Duration) -> Option<Duration> {
        let before = self.0.iter().position(|it| it.which == warns.which);
        if let Some(same) = before.filter(|it| self.0[*it].says == warns.says) {
            return self.0[same].since;
        }
        let now_said = Said {
            which: warns.which,
            says: warns.says.clone(),
            since: Some(now),
        };
        match before {
            Some(before) => self.0[before] = now_said,
            None => self.0.push(now_said),
        }
        Some(now)
    }

    /// Everything that [still moves](still_moves) by now.
    pub fn moves(&self, now: Duration) -> impl Iterator<Item = (Duration, Duration)> {
        let on_show = self.0.iter();
        on_show.filter_map(move |it| still_moves(it.since?, OPENS, now))
    }
}

/// Draws every warning as it is by now, and asks for the next picture while one still opens.
pub fn put(
    mut warnings: ResMut<Warnings>,
    (table, clock): (Res<Table>, Res<Clock>),
    mut on_show: Query<(&Warns, &mut UiTransform, &mut There)>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let now = clock.now();
    // While the owner looks back none is drawn. They come back to what they have read.
    if table.looking_back().is_none() {
        let there = |which| on_show.iter().any(|(it, ..)| it.which == which);
        warnings.0.retain(|it| there(it.which));
    }
    for (it, mut at, mut there) in &mut on_show {
        // Behind Help, a question or a pause nothing moves.
        let since = warnings.note(it, now).filter(|_| !table.frozen());
        let time = since.map_or(Duration::MAX, |since| now.saturating_sub(since));
        let (drawn, much) = in_its_place(it.middle, time);
        at.set_if_neq(drawn);
        there.set_if_neq(There(much));
    }
    if table.frozen() {
        warnings.finish();
    }
    if warnings.moves(now).next().is_some() {
        redraw.write(RequestRedraw);
    }
}
