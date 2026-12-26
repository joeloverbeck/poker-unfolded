//! Pause, the still's pill at the top right. While the table is paused nothing moves on: no
//! public event, no action, no sentence and no reply. What the owner has set, typed and is
//! reading waits as it was, and Resume brings it back. The sheet between two hands has the same
//! pill, which holds a deal that waits as well.

use bevy::prelude::*;

use crate::art::{self, DEEP_NAVY, LILAC, NAVY, WHITE};
use crate::paint::{Parent, at, centred, glass, paragraph, placed, set, shape};
use crate::play::{Press, Table, pressed};
use crate::report::Covers;

/// Where the still draws the Pause pill.
const PILL: (f32, f32, f32, f32) = (2576.0, 44.0, 136.0, 60.0);

/// On the sheet it stands at the right end of the line "After hand N", clear of the result.
const ON_THE_SHEET: (f32, f32, f32, f32) = (2871.0, 46.0, 136.0, 48.0);

/// Its place, which "Resume" takes while the table is paused, and how round its corners are.
fn place(table: &Table) -> (Node, f32) {
    let sheet = table.at_the_sheet();
    let (x, y, width, height) = if sheet { ON_THE_SHEET } else { PILL };
    (centred(at(x, y, width, height)), height / 2.0)
}

pub fn pill(parent: &mut Parent, table: &Table) {
    let (pill, round) = place(table);
    parent
        .spawn(glass(pill, round, (art::WALL, 0.8), (2.0, 0.4)))
        .insert(pressed("pause", Press::Pause))
        .with_children(|pill| placed(pill, set(27.0, 700, WHITE), "Pause"));
}

/// The veil over the whole table while it is paused, which no click goes through.
pub fn veil(parent: &mut Parent, table: &Table) {
    parent
        .spawn((
            at(0.0, 0.0, crate::paint::STILL.x, crate::paint::STILL.y),
            BackgroundColor(art::over(art::FELT, DEEP_NAVY, 0.78)),
            Pickable::default(),
            Covers,
        ))
        .with_children(|veil| {
            let (resume, round) = place(table);
            veil.spawn(shape(resume, round, NAVY, 3.0, WHITE))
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
                    let next = match table.at_the_sheet() {
                        true => "The next hand",
                        false if table.is_arriving() => "The first hand",
                        false => "Your decision",
                    };
                    let text = format!(
                        "Nothing moves on while the table is paused. {next}, what you have typed \
                         and what is being said wait as they are."
                    );
                    let body = set(30.0, 600, LILAC).line(42.0);
                    paragraph(sign, Node::default(), body, body, None, &text);
                });
        });
}
