//! Leaving: the pill at the top right of the room, and the question before an evening ends.
//!
//! The pill "Leave after this hand" says that the owner means to go once the hand is
//! over, and a second press takes it back. That asks nothing, and nothing more is needed.
//!
//! To leave between hands or before the first of them, or to close the window at any time, ends the
//! evening for everyone. So these ask once. Nothing goes on until the owner has answered.
//!
//! A hand that waits for a member who has dozed off may never be over, so beside that pill stands
//! another that ends the evening, and asks as well.

use bevy::prelude::*;
use bevy::window::WindowCloseRequested;
use poker_words::{self as say, YOU};

use crate::Pressing;
use crate::art::{self, CORAL, GOLD, GREY_LILAC, LILAC, NAVY, WHITE};
use crate::by_itself::Clock;
use crate::named::Control;
use crate::paint::{self, Parent, UPPER_EDGE, at, centred, paragraph, placed, set, shape, veil};
use crate::play::{Press, Table, pressed};

/// At the right end of the upper edge.
const LEAVE: (f32, f32, f32, f32) = (2640.0, UPPER_EDGE.0, 390.0, UPPER_EDGE.1);
/// Left of "Look back", in the same look.
const END: (f32, f32, f32, f32) = (1964.0, UPPER_EDGE.0, 260.0, UPPER_EDGE.1);

pub fn pills(parent: &mut Parent, table: &Table) {
    if table.is_arriving() && !table.has_ended() {
        paint::pill(parent, art::WALL, LEAVE, (WHITE, "Leave"))
            .insert(pressed("leave", Press::AskToEnd));
        return;
    }
    if table.hand_is_over() {
        // The owner leaves by the sheet, or has just left.
        return;
    }
    let view = table.live_view();
    // Once the hand has ended nobody takes it back.
    let press = view.settlement.is_none().then_some(Press::LeaveAfter {
        hand: view.moment.hand,
    });
    let leaving = table.leaving();
    let text = match leaving {
        true => "Leaving after this hand",
        false => "Leave after this hand",
    };
    let ink = if press.is_some() { WHITE } else { GREY_LILAC };
    let mut pill = paint::pill(parent, art::WALL, LEAVE, (ink, text));
    if leaving {
        // Gold, as what the owner has chosen.
        let (x, y, width, height) = LEAVE;
        let node = centred(at(x, y, width, height));
        let fill = art::over(art::WALL, NAVY, 0.8);
        pill.insert(shape(node, height / 2.0, fill, 3.0, GOLD));
    }
    if let Some(press) = press {
        pill.insert(pressed("leave", press));
    }
    if table.is_held_up() {
        paint::pill(parent, art::WALL, END, (WHITE, "End the evening"))
            .insert(pressed("end the evening", Press::AskToEnd));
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
    parent.spawn(veil()).with_children(|veil| {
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
                paragraph(sign, place(44.0), title, title, question);
                let body = set(34.0, 600, LILAC).line(48.0);
                let gold = set(34.0, 900, GOLD);
                paragraph(sign, place(142.0), body, gold, &what_then);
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
