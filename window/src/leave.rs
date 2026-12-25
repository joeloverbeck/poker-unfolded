//! Leaving after this hand, or going on after it, at the top right of the room.
//!
//! The still's "Leave after this hand" pill says that the owner means to go once the hand is
//! over, and a second press takes it back. Once the hand is over, in an evening a moment later, it
//! reads "Leave" and closes the window. Unless the owner said they would leave, "Play again" deals
//! the same staged hand afresh, from the opening stacks and blinds, with nothing carried over. In
//! an evening "Deal hand 2" takes its place, or "Buy in for 200" when the owner has no chips left.

use crate::art::{self, GOLD, GREY_LILAC, NAVY, WHITE};
use crate::paint::{Parent, at, centred, glass, placed, set, shape};
use crate::play::{Afterwards, Press, Table, pressed};
use staged_hand::Next;

/// The still's pill.
const LEAVE: (f32, f32, f32, f32) = (2728.0, 44.0, 300.0, 60.0);
/// Left of "Look back", in the same look: its right edge, its top, and its height. Its words say
/// how wide it is.
const AFTERWARDS: (f32, f32, f32) = (2354.0, 44.0, 60.0);

pub fn pills(parent: &mut Parent, table: &Table) {
    let after = Press::LeaveAfter {
        hand: table.live_view().moment.hand,
    };
    let ended = table.next_live() == Next::HandOver;
    let (press, text) = match (table.can_leave(), table.leaving) {
        (true, _) => (Some(Press::Leave), "Leave"),
        // For a moment after the end nothing can be pressed here. A press that was meant to take it
        // back then finds nothing, and not "Leave".
        (false, true) => ((!ended).then_some(after), "Leaving after this hand"),
        (false, false) => ((!ended).then_some(after), "Leave after this hand"),
    };
    let (x, y, width, height) = LEAVE;
    let node = centred(at(x, y, width, height));
    let mut pill = match table.leaving {
        // Gold, as what the owner has chosen.
        true => parent.spawn(shape(
            node,
            30.0,
            art::over(art::WALL, NAVY, 0.8),
            3.0,
            GOLD,
        )),
        false => parent.spawn(glass(node, 30.0, (art::WALL, 0.8), (2.0, 0.4))),
    };
    let ink = if press.is_some() { WHITE } else { GREY_LILAC };
    pill.with_children(|pill| placed(pill, set(25.0, 700, ink), text));
    if let Some(press) = press {
        pill.insert(pressed("leave", press));
    }
    let Some(afterwards) = table.afterwards() else {
        return;
    };
    let (name, press, width, text) = match afterwards {
        Afterwards::PlayAgain => {
            let text = "Play again".to_owned();
            ("play again", Press::PlayAgain, 190.0, text)
        }
        Afterwards::Deal { after } => {
            let text = format!("Deal hand {}", after + 1);
            ("deal", Press::Deal { after }, 230.0, text)
        }
        Afterwards::BuyIn { after, chips } => {
            let text = format!("Buy in for {chips}");
            ("buy in", Press::BuyIn { after }, 250.0, text)
        }
    };
    let (right, y, height) = AFTERWARDS;
    let node = centred(at(right - width, y, width, height));
    parent
        .spawn(glass(node, 30.0, (art::WALL, 0.8), (2.0, 0.4)))
        .insert(pressed(name, press))
        .with_children(|pill| placed(pill, set(27.0, 700, WHITE), text));
}
