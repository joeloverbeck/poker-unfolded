//! How the field for words grows softly with its lines. The words themselves stand in it at once, and so do the
//! buttons below it: only its box follows, with the line above it, "So far" and whatever else gives way to it.
//!
//! All of that is drawn where it will stand, and until then it is put back by as much as the field still lacks.
//! A click finishes this, but no key, because every letter is one. Nothing waits for it.

use std::time::Duration;

use bevy::prelude::*;
use bevy::window::RequestRedraw;

use crate::by_itself::Clock;
use crate::fading::There;
use crate::moving::{ms, part, still_moves};
use crate::play::Table;
use crate::softly::lands;
use crate::talk::{ReplyField, Talk};

/// Something that gives way to the field, by where it is drawn: its upper edge and its height, if each changes.
#[derive(Component, Clone, Copy)]
pub struct GivesWay {
    top: Option<f32>,
    height: Option<(f32, How)>,
}

#[derive(Clone, Copy, PartialEq)]
enum How {
    Taller,
    Shorter,
}

impl GivesWay {
    /// It goes up as it is.
    pub fn rises(top: f32) -> Self {
        let (top, height) = (Some(top), None);
        GivesWay { top, height }
    }

    /// Its upper edge goes up, and its lower one stays.
    pub fn grows(top: f32, height: f32) -> Self {
        let height = Some((height, How::Taller));
        let top = Some(top);
        GivesWay { top, height }
    }

    /// The same for what lies in something that grows.
    pub fn stretches(height: f32) -> Self {
        let (top, height) = (None, Some((height, How::Taller)));
        GivesWay { top, height }
    }

    /// Its lower edge goes up, and its upper one stays.
    pub fn shortens(height: f32) -> Self {
        let (top, height) = (None, Some((height, How::Shorter)));
        GivesWay { top, height }
    }
}

/// The board that the line above the field has only while the field is seen to be taller than a single row.
#[derive(Component)]
#[require(There(1.0))]
pub struct ComesAlong;

/// What the words in the field lie in. It is as tall as they are, and uncovers them with the box that grows: what the
/// field still lacks is cut off at its upper edge, so that no row shows above the box.
#[derive(Component)]
pub struct Uncovers;

pub fn uncovers(node: Node) -> (Node, Uncovers) {
    let node = Node {
        overflow: Overflow::clip_y(),
        overflow_clip_margin: OverflowClipMargin::content_box(),
        ..node
    };
    (node, Uncovers)
}

const GROWS: Duration = ms(200);

/// How tall the field is seen to be, as what it has grown by.
#[derive(Resource, Default)]
pub struct Growing {
    to: f32,
    /// From where, and since when, if it still grows or shrinks.
    from: Option<(f32, Duration)>,
    /// Where it stands.
    at_the_sheet: bool,
    takes_words: bool,
}

impl Growing {
    fn seen(&self, now: Duration) -> f32 {
        self.from.map_or(self.to, |(from, since)| {
            from.lerp(self.to, lands(part(now.saturating_sub(since), GROWS)))
        })
    }

    /// Has it come to rest.
    pub fn finish(&mut self) {
        self.from = None;
    }

    /// Whether it [still moves](still_moves) by now.
    pub fn moves(&self, now: Duration) -> Option<(Duration, Duration)> {
        still_moves(self.from?.1, GROWS, now)
    }
}

/// Puts everything around the field where it is by now, and asks for the next picture while it still grows.
pub fn put(
    mut growing: ResMut<Growing>,
    (table, talk, clock): (Res<Table>, Res<Talk>, Res<Clock>),
    mut around: Query<(&GivesWay, &mut Node), Without<Uncovers>>,
    mut words_lie_in: Single<&mut Node, With<Uncovers>>,
    mut boards: Query<&mut There, With<ComesAlong>>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let now = clock.now();
    let to = talk.reply_field(&table).grown();
    let place = (table.at_the_sheet(), table.takes_words());
    let stays = (growing.at_the_sheet, growing.takes_words) == place;
    if !stays {
        // Elsewhere it stands as it is.
        (growing.at_the_sheet, growing.takes_words) = place;
        (growing.to, growing.from) = (to, None);
    } else if growing.to != to {
        growing.from = Some((growing.seen(now), now));
        growing.to = to;
    }
    if table.frozen() {
        growing.finish();
    }
    let seen = growing.seen(now);
    let lacks = to - seen;
    for (it, mut node) in &mut around {
        let top = it.top.map_or(node.top, |top| px(top + lacks));
        let height = match it.height {
            Some((height, How::Taller)) => px(height - lacks),
            Some((height, How::Shorter)) => px(height + lacks),
            None => node.height,
        };
        if (node.top, node.height) != (top, height) {
            (node.top, node.height) = (top, height);
        }
    }
    // A change of the padding moves nothing that lies in it.
    let cut_off = px(lacks.max(0.0));
    if words_lie_in.padding.top != cut_off {
        words_lie_in.padding.top = cut_off;
    }
    for mut there in &mut boards {
        there.set_if_neq(There((seen / ReplyField::ROW).min(1.0)));
    }
    if growing.moves(now).is_some() {
        redraw.write(RequestRedraw);
    }
}
