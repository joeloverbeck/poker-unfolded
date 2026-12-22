//! Looking back: the table as it was at an earlier moment of the hand, read-only.
//!
//! The pill beside Pause shows the moment before the live one, and the arrows in the panel of
//! the history step to earlier and later ones. Everything on show is the game's view of that
//! moment, Help too, so nothing learnt since is told. Nothing goes on while the owner looks
//! back, and nothing pressed is placed. "Back to now" shows the live moment as it was left: the
//! decision, what was typed and the sentence that waits.

use crate::art::{self, NEAR_EDGE, WHITE};
use crate::paint::{Parent, at, centred, glass, placed, set};
use crate::play::{Press, Table, pressed};

/// Beside the still's Pause pill, in its look.
const PILL: (f32, f32, f32, f32) = (2370.0, 44.0, 190.0, 60.0);

/// "Look back", or "Back to now" while the owner looks back. There is nothing to look back at
/// before the first public event.
pub fn pill(parent: &mut Parent, table: &Table) {
    let (name, press, text) = match table.looking_back() {
        Some(_) => ("back to now", Press::BackToNow, "Back to now"),
        None if table.live_view().moment.position > 0 => {
            ("look back", Press::LookBack, "Look back")
        }
        None => return,
    };
    let (x, y, width, height) = PILL;
    parent
        .spawn(glass(
            centred(at(x, y, width, height)),
            30.0,
            (art::WALL, 0.8),
            (2.0, 0.4),
        ))
        .insert(pressed(name, press))
        .with_children(|pill| placed(pill, set(27.0, 700, WHITE), text));
}

/// The arrows to an earlier and a later moment, inside the panel of the history, each only
/// while there is such a moment to show. `live` is the live moment's position.
pub fn steps(panel: &mut Parent, position: usize, live: usize) {
    let arrow = |panel: &mut Parent, name, x, press, text| {
        let node = centred(at(x, 10.0, 58.0, 54.0));
        panel
            .spawn(glass(node, 27.0, (NEAR_EDGE, 0.8), (2.0, 0.4)))
            .insert(pressed(name, press))
            .with_children(|pill| placed(pill, set(32.0, 900, WHITE), text));
    };
    if position > 0 {
        arrow(panel, "earlier", 452.0, Press::Earlier, "\u{2039}");
    }
    if position + 1 < live {
        arrow(panel, "later", 518.0, Press::Later, "\u{203a}");
    }
}
