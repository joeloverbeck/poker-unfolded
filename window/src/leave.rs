//! Leaving: the pill at the top right of the room, and the question before an evening ends.
//!
//! The still's "Leave after this hand" pill says that the owner means to go once the hand is
//! over, and a second press takes it back. That asks nothing, and in an evening nothing more is
//! needed. In the staged hand the pill then reads "Leave" and closes the window. Unless the owner
//! said they would leave, "Play again" deals the same staged hand afresh, from the opening stacks
//! and blinds, with nothing carried over.
//!
//! To leave between hands or before the first of them, or to close the window at any time, ends the
//! evening for everyone. So these ask once. Nothing goes on until the owner has answered.
//!
//! A hand that waits for a member who has dozed off may never be over, so beside that pill stands
//! another that ends the evening, and asks as well.
//!
//! From the practice hand of an evening's hall the pill leads back there, at any time.

use bevy::prelude::*;
use bevy::window::WindowCloseRequested;
use poker_words as say;
use staged_hand::{Next, YOU};

use crate::Pressing;
use crate::art::{self, CORAL, DEEP_NAVY, GOLD, GREY_LILAC, LILAC, NAVY, WHITE};
use crate::by_itself::Clock;
use crate::named::{Control, Covers};
use crate::paint::{Parent, STILL, at, centred, glass, paragraph, placed, set, shape};
use crate::play::{Press, Table, pressed};

/// The still's pill.
const LEAVE: (f32, f32, f32, f32) = (2728.0, 44.0, 300.0, 60.0);
/// Left of "Look back", in the same look: its left edge, its top, its width and its height.
const PLAY_AGAIN: (f32, f32, f32, f32) = (2164.0, 44.0, 190.0, 60.0);
/// In the same place, which an evening does not need for that.
const END: (f32, f32, f32, f32) = (2104.0, 44.0, 250.0, 60.0);

pub fn pills(parent: &mut Parent, table: &Table) {
    if table.is_arriving() && !table.has_ended() {
        out(parent, LEAVE, "leave", Press::AskToEnd, "Leave");
        return;
    }
    if table.practises() {
        out(
            parent,
            LEAVE,
            "back to the hall",
            Press::ToTheHall,
            "Back to the hall",
        );
        again(parent, table);
        return;
    }
    let (over, leaving) = (table.hand_is_over(), table.leaving());
    if over && table.runs_by_itself() {
        // The owner leaves by the sheet, or has just left.
        return;
    }
    let after = Press::LeaveAfter {
        hand: table.live_view().moment.hand,
    };
    let ended = table.next_live() == Next::HandOver;
    let (press, text) = match (over, leaving) {
        (true, _) => (Some(Press::Leave), "Leave"),
        // Once the hand has ended nobody takes it back.
        (false, true) => ((!ended).then_some(after), "Leaving after this hand"),
        (false, false) => ((!ended).then_some(after), "Leave after this hand"),
    };
    let (x, y, width, height) = LEAVE;
    let node = centred(at(x, y, width, height));
    let mut pill = match leaving {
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
    if table.is_held_up() {
        out(
            parent,
            END,
            "end the evening",
            Press::AskToEnd,
            "End the evening",
        );
    }
    again(parent, table);
}

/// The same pill for one way out, at this place.
fn out(
    parent: &mut Parent,
    (x, y, width, height): (f32, f32, f32, f32),
    name: &'static str,
    press: Press,
    text: &str,
) {
    let node = centred(at(x, y, width, height));
    parent
        .spawn(glass(node, 30.0, (art::WALL, 0.8), (2.0, 0.4)))
        .insert(pressed(name, press))
        .with_children(|pill| placed(pill, set(25.0, 700, WHITE), text));
}

fn again(parent: &mut Parent, table: &Table) {
    if table.plays_again() {
        let (x, y, width, height) = PLAY_AGAIN;
        let node = centred(at(x, y, width, height));
        parent
            .spawn(glass(node, 30.0, (art::WALL, 0.8), (2.0, 0.4)))
            .insert(pressed("play again", Press::PlayAgain))
            .with_children(|pill| placed(pill, set(27.0, 700, WHITE), "Play again"));
    }
}

/// The question whether the evening ends for everyone, over all that is on show.
pub fn question(parent: &mut Parent, table: &Table) {
    let view = table.live_view();
    let unfinished = view.settlement.is_none().then_some(view.moment.hand);
    let what_then = match table.is_arriving() {
        true => say::BEFORE_THE_FIRST_HAND.to_owned(),
        false => say::before_the_end(unfinished, view.members[&YOU].stack),
    };
    parent
        .spawn((
            at(0.0, 0.0, STILL.x, STILL.y),
            BackgroundColor(art::over(art::FELT, DEEP_NAVY, 0.78)),
            Pickable::default(),
            Covers,
        ))
        .with_children(|veil| {
            let sign = at(936.0, 600.0, 1200.0, 460.0);
            veil.spawn(shape(sign, 40.0, NAVY, 3.0, WHITE))
                .insert(Control("question"))
                .with_children(|sign| {
                    let place = |y| Node {
                        height: Val::Auto,
                        ..at(56.0, y, 1080.0, 0.0)
                    };
                    let title = set(60.0, 900, WHITE);
                    let question = "End the evening for everyone?";
                    paragraph(sign, place(44.0), title, title, None, question);
                    let body = set(34.0, 600, LILAC).line(48.0);
                    let gold = set(34.0, 900, GOLD);
                    paragraph(sign, place(142.0), body, gold, None, &what_then);
                    let answers = [
                        ("end it", Press::EndIt, "End it", 56.0, CORAL, WHITE),
                        ("stay", Press::Stay, "Stay", 616.0, WHITE, NAVY),
                    ];
                    for (name, press, text, x, fill, ink) in answers {
                        let node = centred(at(x, 316.0, 520.0, 100.0));
                        sign.spawn(shape(node, 30.0, fill, 4.0, WHITE))
                            .insert(pressed(name, press))
                            .with_children(|it| placed(it, set(46.0, 900, ink), text));
                    }
                });
        });
}

/// The title bar's button and the keys that close a window ask as the owner's own button does. In
/// the hall a second wish, which closes it even if nothing could be kept, has to come after what
/// the first one brought up.
pub fn asked_to_close(
    mut asked: MessageReader<WindowCloseRequested>,
    mut table: ResMut<Table>,
    pressing: Res<Pressing>,
    clock: Res<Clock>,
) {
    let asked = asked.read().count() > 0;
    let too_soon = table.hall().is_some() && pressing.just_changed(clock.now());
    if asked && !too_soon {
        table.close();
    }
}
