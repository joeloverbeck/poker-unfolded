//! Looking back: the table as it was at an earlier moment of the hand, read-only.
//!
//! The pill beside Pause shows the moment before the live one. A panel in place of the field and the
//! buttons then has the ways to earlier and later ones. Everything on show is the game's view of
//! that moment, Help too, so nothing learnt since is told. Nothing goes on while the owner looks
//! back, and there is nothing to place. "Back to now" shows the live moment as it was left: the
//! decision, what was typed and the balloon that waits.

use bevy::prelude::*;
use poker_words as say;

use crate::art::{self, CORAL, LILAC, MINT, NAVY, NEAR_EDGE, WHITE};
use crate::controls;
use crate::named::Control;
use crate::paint::{Parent, at, centred, glass, placed, set, shape, words};
use crate::play::{Press, Table, pressed};

/// Beside the Pause pill, in its look.
const PILL: (f32, f32, f32, f32) = (2240.0, 28.0, 220.0, 62.0);

/// "Look back", or "Back to now" while the owner looks back. There is nothing to look back at
/// before the first public event.
pub fn pill(parent: &mut Parent, table: &Table) {
    let (name, press, text) = match table.looking_back() {
        Some(_) => ("back to now", Press::BackToNow, "Back to now"),
        None if table.live_view().moment.position > 0 => ("look back", Press::Earlier, "Look back"),
        None => return,
    };
    let (x, y, width, height) = PILL;
    parent
        .spawn(glass(
            centred(at(x, y, width, height)),
            height / 2.0,
            (art::WALL, 0.8),
            (2.0, 0.4),
        ))
        .insert(pressed(name, press))
        .with_children(|pill| placed(pill, set(27.0, 700, WHITE), text));
}

/// The panel while the owner looks back, where the boards have it: in place of the field and the
/// buttons, since nothing can be answered then. It begins under the cards of the member at the
/// right.
const PANEL: (f32, f32, f32, f32) = (2204.0, 1350.0, 836.0, 364.0);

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
    parent
        .spawn(glass(panel, 30.0, (NEAR_EDGE, 0.9), (2.0, 0.2)))
        .insert(Control("looking back"));
    let (x, width) = WORDS;
    let heading = set(24.0, 900, MINT).spaced(3.0);
    words(parent, x, 1378.0, heading, "LOOKING BACK");
    let moment = format!("moment {position} of {live}");
    let after_the_heading = x + heading.width_of("LOOKING BACK") + 28.0;
    words(
        parent,
        after_the_heading,
        1378.0,
        set(24.0, 700, LILAC),
        moment,
    );
    controls::line(parent, (x, 1456.0, width), &say::situation(view), WHITE);

    let mut told = controls::settling(view);
    told.push("What is said waits until you are back at the live moment.".to_owned());
    controls::settled(parent, table, &told, (x, 1500.0, width, 68.0));

    let mut way = |place: f32, name, press, text, (fill, ink): (Color, Color)| {
        let node = centred(at(x + 258.0 * place, 1596.0, 240.0, 96.0));
        parent
            .spawn(shape(node, 30.0, fill, 4.0, WHITE))
            .insert(pressed(name, press))
            .with_children(|way| placed(way, set(36.0, 900, ink), text));
    };
    if position > 0 {
        let (press, text) = (Press::Earlier, "\u{2039} Earlier");
        way(0.0, "earlier", press, text, (WHITE, NAVY));
    }
    if position + 1 < live {
        let (press, text) = (Press::Later, "Later \u{203a}");
        way(1.0, "later", press, text, (WHITE, NAVY));
    }
    way(2.0, "to now", Press::BackToNow, "To now", (CORAL, WHITE));
}
