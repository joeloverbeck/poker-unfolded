//! The gold edge around the plate of whoever decides. It eases in as they begin to, and goes with their decision.
//!
//! Everybody's plate has one, and nothing is seen of the others. Play can come to somebody with an event, and also
//! once the talk is over, so what counts here is who decided in the last picture. Any press finishes this, and
//! nothing waits for it.

use std::time::Duration;

use bevy::prelude::*;
use bevy::window::RequestRedraw;
use poker_unfolded::Seat;

use crate::art::GOLD;
use crate::by_itself::Clock;
use crate::fading::There;
use crate::moving::{in_and_out, ms, part};
use crate::named::Control;
use crate::paint::{Parent, at, glow};
use crate::play::Table;
use crate::table;

/// The edge around the plate of whoever sits here.
#[derive(Component)]
#[require(There(1.0))]
pub struct Edge(Seat);

/// How wide it is, and how far it glows.
const WIDE: f32 = 6.0;
const GLOWS: f32 = 34.0;

/// Draws the edge around this plate. It lies behind it, so only what reaches out from there is seen.
pub fn edge(parent: &mut Parent, seat: Seat, (x, y, width, height): (f32, f32, f32, f32)) {
    let plate = Node {
        border_radius: BorderRadius::MAX,
        ..at(x, y, width, height)
    };
    let edge = Outline::new(px(WIDE), px(-0.5 * WIDE), GOLD);
    let light = BoxShadow(vec![glow(GLOWS, GOLD)]);
    let named = (Edge(seat), Control("decides"), Pickable::IGNORE);
    parent.spawn((plate, edge, light, named));
}

const COMES: Duration = ms(500);
const GOES: Duration = ms(300);

/// Who decides, and since when if their edge still comes. And who did before, while theirs still goes.
#[derive(Resource, Default)]
pub struct Deciding {
    who: Option<Seat>,
    since: Option<Duration>,
    before: Option<(Seat, Duration)>,
}

impl Deciding {
    /// Has everything come to rest.
    pub fn finish(&mut self) {
        (self.since, self.before) = (None, None);
    }

    fn note(&mut self, who: Option<Seat>, now: Duration) {
        if self.who != who {
            self.before = self.who.map(|it| (it, now));
            (self.who, self.since) = (who, who.map(|_| now));
        }
    }

    /// How much is seen of the edge around this plate.
    fn there(&self, seat: Seat, now: Duration) -> f32 {
        let far = |since, takes| in_and_out(part(now.saturating_sub(since), takes));
        if self.who == Some(seat) {
            return self.since.map_or(1.0, |since| far(since, COMES));
        }
        let goes = self.before.filter(|it| it.0 == seat);
        goes.map_or(0.0, |(_, since)| 1.0 - far(since, GOES))
    }

    /// Everything that still moves by now, by how long it has moved and how long it still does.
    pub fn moves(&self, now: Duration) -> impl Iterator<Item = (Duration, Duration)> {
        let comes = self.since.map(|it| (it, COMES));
        let goes = self.before.map(|(_, it)| (it, GOES));
        let moved = [comes, goes].into_iter().flatten();
        let moved = moved.map(move |(since, takes)| (now.saturating_sub(since), takes));
        let moves = moved.filter(|(moved, takes)| moved < takes);
        moves.map(|(moved, takes)| (moved, takes - moved))
    }
}

/// Draws every edge as it is by now, and asks for the next picture while one still moves.
pub fn put(
    mut deciding: ResMut<Deciding>,
    (table, clock): (Res<Table>, Res<Clock>),
    mut edges: Query<(&Edge, &mut There, &mut Visibility)>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let now = clock.now();
    if table.hall().is_some() {
        return;
    }
    let who = table::decides(&table);
    let an_earlier = table.looking_back().is_some();
    if !an_earlier {
        deciding.note(who, now);
    }
    if table.frozen() || table.at_the_sheet() {
        deciding.finish();
    }
    for (edge, mut there, mut seen) in &mut edges {
        let much = match an_earlier {
            true if who == Some(edge.0) => 1.0,
            true => 0.0,
            false => deciding.there(edge.0, now),
        };
        there.set_if_neq(There(much));
        seen.set_if_neq(match much > 0.0 {
            true => Visibility::Inherited,
            false => Visibility::Hidden,
        });
    }
    if deciding.moves(now).next().is_some() {
        redraw.write(RequestRedraw);
    }
}
