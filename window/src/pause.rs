//! Pause, a button at the top right. While the table is paused nothing moves on: no
//! public event, no action, no balloon and no reply. What the owner has set, typed and is
//! reading waits as it was, and Resume brings it back. The sheet between two hands has the same
//! button, which holds a deal that waits as well.

use bevy::prelude::*;

use crate::art::WHITE;
use crate::buttons::Button;
use crate::opening::{self, Sheet};
use crate::paint::{Parent, UPPER_EDGE, at, heading, paragraph, placed, set};
use crate::pieces::{Piece, button, button_tag, sign};
use crate::play::{Press, Table};

/// Where the button stands at the table.
const AT_THE_TABLE: (f32, f32, f32, f32) = (2476.0, UPPER_EDGE.0, 148.0, UPPER_EDGE.1);

/// On the sheet it stands at the right end of the line "After hand N", clear of the result.
const ON_THE_SHEET: (f32, f32, f32, f32) = (2859.0, 42.0, 148.0, 56.0);

pub fn at_the_table(parent: &mut Parent) {
    pause(parent, AT_THE_TABLE);
}

pub fn on_the_sheet(parent: &mut Parent) {
    pause(parent, ON_THE_SHEET);
}

fn pause(parent: &mut Parent, place: (f32, f32, f32, f32)) {
    let pause = Button::new("pause", Press::Pause);
    button_tag(parent, Piece::BlueTag, place, "Pause", pause);
}

/// The sheet over the whole table while it is paused, whose veil no click goes through, and the board in
/// the middle with Resume on it.
pub fn sheet(parent: &mut Parent, table: &Table) {
    let next = match table.at_the_sheet() {
        true => "The next hand",
        false if table.is_arriving() => "The first hand",
        false => "Your decision",
    };
    let text = format!(
        "Nothing moves on while the table is paused. {next}, what you have typed and what is \
         being said wait as they are."
    );
    let node = Node {
        height: Val::Auto,
        padding: UiRect::axes(px(72), px(48)),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(20),
        ..at(1036.0, 603.0, 1000.0, 0.0)
    };
    opening::sheet(
        parent,
        Sheet::Paused,
        |_| {},
        |paper| {
            sign(paper, node).with_children(|board| {
                let title = "Paused";
                placed(board, heading(86.0, WHITE, title), title);
                let body = set(30.0, 600, WHITE).line(42.0);
                paragraph(board, Node::default(), body, body, &text)
                    .insert(TextLayout::justify(Justify::Center));
                let place = Node {
                    position_type: PositionType::Relative,
                    margin: UiRect::top(px(8)),
                    ..at(0.0, 0.0, 437.0, 105.0)
                };
                let resume = Button::new("resume", Press::Resume);
                button(board, Piece::WideCoral, place, (50.0, "Resume"), resume);
            });
        },
    );
}
