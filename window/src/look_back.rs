//! Looking back: the table as it was at an earlier moment of the hand, read-only.
//!
//! The pill beside Pause shows the moment before the live one. The arrows in a panel at the right
//! step to earlier and later ones. Everything on show is the game's view of that
//! moment, Help too, so nothing learnt since is told. Nothing goes on while the owner looks
//! back, and nothing pressed is placed. "Back to now" shows the live moment as it was left: the
//! decision, what was typed and the balloon that waits.

use crate::art::{self, GREY_LILAC, MINT, NEAR_EDGE, WHITE};
use crate::paint::{Parent, at, centred, glass, placed, set, words};
use crate::play::{Press, Table, pressed};

/// Beside the still's Pause pill, in its look.
const PILL: (f32, f32, f32, f32) = (2370.0, 44.0, 190.0, 60.0);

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
            30.0,
            (art::WALL, 0.8),
            (2.0, 0.4),
        ))
        .insert(pressed(name, press))
        .with_children(|pill| placed(pill, set(27.0, 700, WHITE), text));
}

/// Below the member at the right, beside the button "So far" and clear of the list it opens.
const PANEL: (f32, f32, f32, f32) = (2420.0, 1358.0, 390.0, 76.0);

/// Which moment is on show while the owner looks back, with the arrows to an earlier and a later
/// one, each only while there is such a moment to show.
pub fn panel(parent: &mut Parent, table: &Table) {
    let Some(view) = table.looking_back() else {
        return;
    };
    let (position, live) = (view.moment.position, table.live_view().moment.position);
    let (x, y, width, height) = PANEL;
    parent
        .spawn(glass(
            at(x, y, width, height),
            24.0,
            (art::FELT, 0.9),
            (2.0, 0.2),
        ))
        .with_children(|panel| {
            let heading = set(20.0, 900, MINT).spaced(3.0);
            words(panel, 22.0, 9.0, heading, "LOOKING BACK");
            let moment = format!("moment {position} of {live}");
            words(panel, 22.0, 38.0, set(20.0, 600, GREY_LILAC), moment);
            let arrow = |panel: &mut Parent, name, x, press, text| {
                let node = centred(at(x, 9.0, 58.0, 54.0));
                panel
                    .spawn(glass(node, 27.0, (NEAR_EDGE, 0.8), (2.0, 0.4)))
                    .insert(pressed(name, press))
                    .with_children(|pill| placed(pill, set(32.0, 900, WHITE), text));
            };
            if position > 0 {
                arrow(panel, "earlier", 250.0, Press::Earlier, "\u{2039}");
            }
            if position + 1 < live {
                arrow(panel, "later", 316.0, Press::Later, "\u{203a}");
            }
        });
}
