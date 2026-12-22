//! Pause, the still's pill at the top right. While the table is paused nothing moves on: no
//! public event, no action, no sentence and no reply. What the owner has set, typed and is
//! reading waits as it was, and Resume brings it back.

use bevy::prelude::*;

use crate::art::{self, DEEP_NAVY, LILAC, NAVY, WHITE};
use crate::paint::{Parent, at, centred, glass, paragraph, placed, set, shape};
use crate::play::{Press, pressed};
use crate::report::Covers;

/// Where the still draws the Pause pill.
const PILL: (f32, f32, f32, f32) = (2576.0, 44.0, 136.0, 60.0);

pub fn pill(parent: &mut Parent) {
    let (x, y, width, height) = PILL;
    let pill = centred(at(x, y, width, height));
    parent
        .spawn(glass(pill, 30.0, (art::WALL, 0.8), (2.0, 0.4)))
        .insert(pressed("pause", Press::Pause))
        .with_children(|pill| placed(pill, set(27.0, 700, WHITE), "Pause"));
}

/// The veil over the whole table while it is paused, which no click goes through.
pub fn veil(parent: &mut Parent) {
    parent
        .spawn((
            at(0.0, 0.0, crate::paint::STILL.x, crate::paint::STILL.y),
            BackgroundColor(art::over(art::FELT, DEEP_NAVY, 0.78)),
            Pickable::default(),
            Covers,
        ))
        .with_children(|veil| {
            let (x, y, width, height) = PILL;
            let resume = centred(at(x, y, width, height));
            veil.spawn(shape(resume, 30.0, NAVY, 3.0, WHITE))
                .insert(pressed("resume", Press::Resume))
                .with_children(|pill| placed(pill, set(27.0, 700, WHITE), "Resume"));

            let sign = Node {
                padding: UiRect::all(px(40)),
                flex_direction: FlexDirection::Column,
                row_gap: px(16),
                ..at(1036.0, 664.0, 1000.0, 0.0)
            };
            let sign = Node {
                height: Val::Auto,
                ..sign
            };
            veil.spawn(shape(sign, 40.0, NAVY, 3.0, WHITE))
                .with_children(|sign| {
                    sign.spawn((
                        Text::new("Paused"),
                        set(48.0, 900, WHITE).font(),
                        Pickable::IGNORE,
                    ));
                    let text = "Nothing moves on while the table is paused. Your decision, \
                                what you have typed and what is being said wait as they are.";
                    let body = set(30.0, 600, LILAC).line(42.0);
                    paragraph(sign, Node::default(), body, body, None, text);
                });
        });
}
