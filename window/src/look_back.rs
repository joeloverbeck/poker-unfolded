//! Looking back: the table as it was at an earlier moment of the hand, read-only.
//!
//! The button beside Pause shows the moment before the live one. A panel in place of the field and the
//! buttons then has the ways to earlier and later ones. Everything on show is the game's view of
//! that moment, Help too, so nothing learnt since is told. Nothing goes on while the owner looks
//! back, and there is nothing to place. "Back to now" shows the live moment as it was left: the
//! decision, what was typed and the balloon that waits.

use bevy::prelude::*;
use poker_words as say;

use crate::art::{LILAC, NAVY, WHITE};
use crate::controls::{self, AREA, ENDS};
use crate::named::Control;
use crate::paint::{Parent, UPPER_EDGE, at, centred, heading, placed, set, words};
use crate::pieces::{Piece, painted, painted_at, tag};
use crate::play::{Press, Table, pressed};

/// Beside Pause, in its look.
const BUTTON: (f32, f32, f32, f32) = (2240.0, UPPER_EDGE.0, 220.0, UPPER_EDGE.1);

/// "Look back", or "Back to now" while the owner looks back. There is nothing to look back at
/// before the first public event.
pub fn button(parent: &mut Parent, table: &Table) {
    let (name, press, text) = match table.looking_back() {
        Some(_) => ("back to now", Press::BackToNow, "Back to now"),
        None if table.live_view().moment.position > 0 => ("look back", Press::Earlier, "Look back"),
        None => return,
    };
    // The way back is the owner's alone.
    let (piece, ink) = match table.looking_back() {
        Some(_) => (Piece::GoldTag, NAVY),
        None => (Piece::BlueTag, WHITE),
    };
    tag(parent, piece, BUTTON, (ink, text)).insert(pressed(name, press));
}

/// The panel while the owner looks back, where the boards have it: in place of the field and the
/// buttons, since nothing can be answered then. It begins under the cards of the member at the
/// right.
const PANEL: (f32, f32, f32, f32) = (AREA.0, 1324.0, AREA.1, ENDS - 1324.0);

/// Where the words on it begin, and how wide they may be.
const WORDS: (f32, f32) = (2244.0, 756.0);

/// Where "So far" stands on it, in its size.
pub const SO_FAR: (f32, f32) = (2850.0, 1366.0);

/// Which moment is on show while the owner looks back, what was done last then and why the pots
/// went where they did, and the ways to an earlier moment, a later one and the live one. The first
/// two are there only while there is such a moment to show.
pub fn panel(parent: &mut Parent, table: &Table) {
    let Some(view) = table.looking_back() else {
        return;
    };
    let (position, live) = (view.moment.position, table.live_view().moment.position);
    let (x, y, width, height) = PANEL;
    let panel = at(x, y, width, height);
    // Its painted line leaves room for the buttons over its lower edge.
    parent
        .spawn((panel, painted_at(Piece::Sheet, 0.4)))
        .insert(Control("looking back"));
    let (x, width) = WORDS;
    let title = "Looking back";
    let title_set = heading(46.0, WHITE, title);
    words(parent, x, 1362.0, title_set, title);
    let moment = format!("moment {position} of {live}");
    let after_the_title = x + title_set.width_of(title) + 24.0;
    let small = set(24.0, 700, LILAC);
    words(parent, after_the_title, 1380.0, small, moment);
    controls::last_done(parent, (x, 1456.0, width), &say::situation(view), WHITE);

    // First, so that it can be read before anything is scrolled.
    let mut told = vec!["What is said waits until you are back at the live moment.".to_owned()];
    told.extend(controls::settling(view));
    controls::settled(parent, table, &told, (x, 1500.0, width, 68.0));

    let mut way = |place: f32, name, press, text, (piece, ink): (Piece, Color)| {
        let node = centred(at(x + 258.0 * place, 1596.0, 240.0, 96.0));
        parent
            .spawn((node, painted(piece)))
            .insert(pressed(name, press))
            .with_children(|way| placed(way, set(36.0, 900, ink), text));
    };
    if position > 0 {
        let (press, text) = (Press::Earlier, "\u{2039} Earlier");
        way(0.0, "earlier", press, text, (Piece::CreamButton, NAVY));
    }
    if position + 1 < live {
        let (press, text) = (Press::Later, "Later \u{203a}");
        way(1.0, "later", press, text, (Piece::CreamButton, NAVY));
    }
    let to_now = (Piece::CoralButton, WHITE);
    way(2.0, "to now", Press::BackToNow, "To now", to_now);
}
