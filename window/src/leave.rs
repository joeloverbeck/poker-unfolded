//! Leaving after this hand, or playing it again, at the top right of the room.
//!
//! The still's "Leave after this hand" pill says that the owner means to go once the hand is
//! over, and a second press takes it back. Once the hand is over it reads "Leave" and closes the
//! window. Unless the owner said they would leave, "Play again" deals the same hand afresh, from
//! the opening stacks and blinds, with nothing carried over.

use crate::art::{self, GOLD, NAVY, WHITE};
use crate::paint::{Parent, at, centred, glass, placed, set, shape};
use crate::play::{Press, Table, pressed};
use staged_hand::Next;

/// The still's pill.
const LEAVE: (f32, f32, f32, f32) = (2728.0, 44.0, 300.0, 60.0);
/// Left of "Look back", in the same look.
const PLAY_AGAIN: (f32, f32, f32, f32) = (2164.0, 44.0, 190.0, 60.0);

pub fn pills(parent: &mut Parent, table: &Table) {
    let over = table.next_live() == Next::HandOver;
    let text = match (over, table.leaving) {
        (true, _) => "Leave",
        (false, true) => "Leaving after this hand",
        (false, false) => "Leave after this hand",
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
    pill.insert(pressed("leave", Press::Leave))
        .with_children(|pill| placed(pill, set(25.0, 700, WHITE), text));
    if over && !table.leaving {
        let (x, y, width, height) = PLAY_AGAIN;
        parent
            .spawn(glass(
                centred(at(x, y, width, height)),
                30.0,
                (art::WALL, 0.8),
                (2.0, 0.4),
            ))
            .insert(pressed("play again", Press::PlayAgain))
            .with_children(|pill| placed(pill, set(27.0, 700, WHITE), "Play again"));
    }
}
