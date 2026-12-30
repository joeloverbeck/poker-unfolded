//! Pause, a button at the top right. While the table is paused nothing moves on: no
//! public event, no action, no balloon and no reply. What the owner has set, typed and is
//! reading waits as it was, and Resume brings it back. The sheet between two hands has the same
//! button, which holds a deal that waits as well.

use bevy::prelude::*;

use crate::art::{self, LILAC, NAVY, WHITE};
use crate::paint::{
    self, Parent, UPPER_EDGE, at, centred, paragraph, placed, set, shape, veil as veiled,
};
use crate::pieces::{Piece, Sign, tag};
use crate::play::{Press, Table, pressed};

/// Where the button stands at the table.
const AT_THE_TABLE: (f32, f32, f32, f32) = (2476.0, UPPER_EDGE.0, 148.0, UPPER_EDGE.1);

/// On the sheet it stands at the right end of the line "After hand N", clear of the result.
const ON_THE_SHEET: (f32, f32, f32, f32) = (2871.0, 46.0, 136.0, 48.0);

pub fn at_the_table(parent: &mut Parent) {
    tag(parent, Piece::BlueTag, AT_THE_TABLE, (WHITE, "Pause"))
        .insert(pressed("pause", Press::Pause));
}

pub fn on_the_sheet(parent: &mut Parent) {
    paint::pill(parent, art::WALL, ON_THE_SHEET, (WHITE, "Pause"))
        .insert(pressed("pause", Press::Pause));
}

/// The veil over the whole table while it is paused, which no click goes through.
pub fn veil(parent: &mut Parent, table: &Table) {
    let next = match table.at_the_sheet() {
        true => "The next hand",
        false if table.is_arriving() => "The first hand",
        false => "Your decision",
    };
    let text = format!(
        "Nothing moves on while the table is paused. {next}, what you have typed and what is \
         being said wait as they are."
    );
    let sign = Sign::over(table);
    parent.spawn(veiled()).with_children(|veil| match sign {
        Sign::Painted => board(veil, &text),
        Sign::Flat => over_the_sheet(veil, &text),
    });
}

/// The board in the middle, with Resume on it.
fn board(veil: &mut Parent, text: &str) {
    let node = Node {
        height: Val::Auto,
        padding: UiRect::axes(px(72), px(48)),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(20),
        ..at(1036.0, 603.0, 1000.0, 0.0)
    };
    let sign = Sign::Painted;
    sign.board(veil, node).with_children(|board| {
        let title = "Paused";
        placed(board, sign.title(78.0, title), title);
        let body = set(30.0, 600, WHITE).line(42.0);
        paragraph(board, Node::default(), body, body, text)
            .insert(TextLayout::justify(Justify::Center));
        let resume = Node {
            position_type: PositionType::Relative,
            margin: UiRect::top(px(8)),
            ..at(0.0, 0.0, 437.0, 105.0)
        };
        sign.button(board, resume, true, 50.0, "Resume")
            .insert(pressed("resume", Press::Resume));
    });
}

/// Over the sheet between hands Resume takes the place of Pause.
fn over_the_sheet(veil: &mut Parent, text: &str) {
    let (x, y, width, height) = ON_THE_SHEET;
    let resume = centred(at(x, y, width, height));
    veil.spawn(shape(resume, height / 2.0, NAVY, 3.0, WHITE))
        .insert(pressed("resume", Press::Resume))
        .with_children(|pill| placed(pill, set(27.0, 700, WHITE), "Resume"));

    let node = Node {
        height: Val::Auto,
        padding: UiRect::all(px(40)),
        flex_direction: FlexDirection::Column,
        row_gap: px(16),
        ..at(1036.0, 664.0, 1000.0, 0.0)
    };
    let sign = Sign::Flat;
    sign.board(veil, node).with_children(|board| {
        let title = "Paused";
        placed(board, sign.title(48.0, title), title);
        let body = set(30.0, 600, LILAC).line(42.0);
        paragraph(board, Node::default(), body, body, text);
    });
}
