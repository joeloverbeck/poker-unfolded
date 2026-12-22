//! Help: the control on the near edge, and the sheet that it opens over the table.

use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::events::PointerScroll;
use bevy::prelude::*;
use bevy::ui_widgets::{ControlOrientation, Scrollbar, ScrollbarThumb};
use bevy::window::RequestRedraw;
use poker_unfolded::Help;

use crate::art::{
    self, Art, CORAL_WORDS, DEEP_NAVY, GOLD, GREY_LILAC, LILAC, MINT, NAVY, RAISE_LILAC, WHITE,
};
use crate::paint::{
    self, Parent, STILL, Type, at, centred, edge, paragraph, picture, placed, set, shadow, shape,
    words,
};
use crate::play::{Press, Table, pressed};
use crate::report::{Control, Covers};
use crate::words as say;

pub fn help_button(parent: &mut Parent) {
    let node = at(1062.0, 1574.0, 244.0, 82.0);
    parent
        .spawn(shape(node, 41.0, NAVY, 4.0, GOLD))
        .insert(pressed("help", Press::OpenHelp))
        .with_children(|button| {
            let disc = centred(at(12.0, 9.0, 56.0, 56.0));
            button
                .spawn(shape(disc, 28.0, GOLD, 0.0, GOLD))
                .with_children(|disc| placed(disc, set(40.0, 900, NAVY), "?"));
            words(button, 88.0, 11.0, set(40.0, 900, WHITE), "Help");
        });
}

const HEADING: Type = set(24.0, 900, MINT).spaced(3.0);
// Set to fit the longest that Help says, at the river and at a call for the whole stack.
const BODY: Type = set(30.0, 600, WHITE).line(BODY_LINE);
const BODY_LINE: f32 = 42.0;
const NUMBER: Type = set(30.0, 900, GOLD);

/// The sheet. The veil behind it takes every press, so nothing on the table can be pressed
/// through it.
pub fn sheet(parent: &mut Parent, art: &Art, table: &Table) {
    let help = table.help();
    parent
        .spawn((
            at(0.0, 0.0, STILL.x, STILL.y),
            BackgroundColor(art::over(art::FELT, DEEP_NAVY, 0.78)),
            Pickable::default(),
        ))
        .with_children(|veil| {
            let place = at(436.0, 150.0, 2200.0, 1430.0);
            veil.spawn((
                shape(place, 40.0, NAVY, 3.0, WHITE),
                BoxShadow(vec![shadow(20.0, 50.0, Color::BLACK.with_alpha(0.63))]),
                Control("help sheet"),
                Covers,
            ));
            words(veil, 492.0, 190.0, set(30.0, 900, GOLD).spaced(4.0), "HELP");
            let close = centred(at(2400.0, 180.0, 184.0, 62.0));
            veil.spawn(shape(close, 31.0, NAVY, 3.0, art::over(NAVY, WHITE, 0.53)))
                .insert(pressed("close help", Press::CloseHelp))
                .with_children(|close| {
                    placed(close, set(30.0, 700, WHITE), "Close  \u{d7}");
                });
            your_hand(veil, art, table, &help);
            let divider = at(1496.0, 262.0, 2.0, 1262.0);
            veil.spawn((divider, BackgroundColor(art::over(NAVY, WHITE, 0.2))));
            order_of_hands(veil, art, &help);
        });
}

/// Where the left column shows, from the heading over the hand to the foot of the divider. It
/// begins a little left of its words, so that the first letter of a large name is not cut.
const COLUMN: (f32, f32, f32, f32) = (480.0, 262.0, 960.0, 1262.0);
/// The left edge of the column's words.
const WORDS_AT: f32 = 492.0;
/// Where the column's sentences begin, under the hand.
const SENTENCES_AT: f32 = 706.0;

/// The left column, which scrolls when it holds more than shows, and where its last layout left
/// it scrolled to.
#[derive(Component, Default)]
pub struct HelpColumn {
    laid: Option<f32>,
}

/// The scrollbar beside the left column, which shows only when the column holds more than shows.
#[derive(Component)]
pub struct HelpScrollbar;

/// The hand, what could change and the choices, in a column that scrolls inside the sheet, and
/// its scrollbar.
fn your_hand(parent: &mut Parent, art: &Art, table: &Table, help: &Help) {
    let (x, y, width, height) = COLUMN;
    let shows = Node {
        flex_direction: FlexDirection::Column,
        overflow: Overflow::scroll_y(),
        ..at(x, y, width, height)
    };
    let column = parent
        .spawn((
            shows,
            ScrollPosition(Vec2::new(0.0, table.help_scrolled)),
            Pickable::default(),
            Control("your hand in help"),
            HelpColumn::default(),
        ))
        .with_children(|column| {
            let top = Node {
                width: px(width),
                height: px(SENTENCES_AT - y),
                flex_shrink: 0.0,
                ..default()
            };
            column
                .spawn((top, Pickable::IGNORE))
                .with_children(|top| hand_now(top, art, help, (x, y)));
            let below = Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                flex_shrink: 0.0,
                width: px(width - 2.0 * (WORDS_AT - x)),
                margin: UiRect::left(px(WORDS_AT - x)),
                // Scrolled to its end, the column's last line stands clear of its foot.
                padding: UiRect::bottom(px(24.0)),
                ..default()
            };
            column
                .spawn((below, Pickable::IGNORE))
                .with_children(|column| sentences(column, art, table, help));
        })
        .id();
    let track = Node {
        border_radius: BorderRadius::all(px(8.0)),
        ..at(1454.0, y, 16.0, height)
    };
    parent
        .spawn((
            track,
            BackgroundColor(art::over(NAVY, WHITE, 0.12)),
            Scrollbar::new(column, ControlOrientation::Vertical, 64.0),
            Control("help scrollbar"),
            HelpScrollbar,
            Visibility::Hidden,
        ))
        .with_children(|track| {
            track.spawn((
                ScrollbarThumb {
                    border_radius: BorderRadius::all(px(8.0)),
                    ..default()
                },
                BackgroundColor(LILAC),
            ));
        });
}

/// The name of the hand and its cards, placed as the still places them. `(x, y)` is the
/// column's corner on the still.
fn hand_now(parent: &mut Parent, art: &Art, help: &Help, (x, y): (f32, f32)) {
    let (left, top) = (WORDS_AT - x, -y);
    words(parent, left, 262.0 + top, HEADING, "YOUR HAND NOW");
    let name = say::hand_name(help);
    // The longest names, such as a full house, are set smaller to stay in the column.
    let size = if name.chars().count() > 17 {
        66.0
    } else {
        100.0
    };
    let name_set = set(size, 900, WHITE).line(136.0);
    words(parent, left - 4.0, 280.0 + top, name_set, name);

    let (cards, making) = match (&help.made_hand, &help.private_cards) {
        (Some(made), _) => (made.best_five.cards.to_vec(), say::making(&made.best_five)),
        (None, Some(own)) => (own.cards.to_vec(), if own.pair { 2 } else { 0 }),
        (None, None) => (Vec::new(), 0),
    };
    for (index, card) in cards.into_iter().enumerate() {
        let x = left + 166.0 * index as f32;
        let edge = if index < making {
            edge(8.0, GOLD)
        } else {
            edge(3.0, GREY_LILAC)
        };
        paint::card(parent, art, x, 420.0 + top, &paint::IN_HELP, card, edge);
        let source = say::source(help, card);
        let ink = if source == "yours" { GOLD } else { MINT };
        parent
            .spawn(centred(at(x, 644.0 + top, 150.0, 33.0)))
            .with_children(|under| placed(under, set(24.0, 700, ink), source));
    }
}

/// What the hand is, what could change, the hands shown and the pots once there are any, and
/// the choices, one under another.
fn sentences(column: &mut Parent, art: &Art, table: &Table, help: &Help) {
    paragraph(
        column,
        Node::default(),
        BODY,
        NUMBER,
        None,
        &say::your_hand(help),
    );
    if let Some(examples) = say::could_change(help) {
        heading(column, "WHAT COULD CHANGE");
        could_change(column, table, &examples);
    }
    if !help.shown.is_empty() {
        heading(column, "THE HANDS SHOWN");
        shown(column, art, table, help);
    }
    if !help.returns.is_empty() || !help.awarded.is_empty() {
        heading(column, "THE POTS");
        pots(column, table, help);
    }
    heading(column, "YOUR CHOICES");
    let sizing = table.sizing();
    let then = |action| table.then(action);
    let (situation, choices) = say::choices(table.view(), help, table.next(), sizing, &then);
    paragraph(column, Node::default(), BODY, NUMBER, None, &situation);
    for choice in choices {
        let ink = match choice.action {
            "Call" | "Check" => CORAL_WORDS,
            "Raise" | "Bet" | "Call, Raise" => RAISE_LILAC,
            _ => WHITE,
        };
        let name = (choice.action, set(30.0, 900, ink));
        let text = format!(": {}", choice.text);
        paragraph(column, Node::default(), BODY, NUMBER, Some(name), &text);
    }
}

/// The best fives on the last board side by side, the owner's first, and what decided between
/// the owner's and each rival's on every board from the flop on.
fn shown(column: &mut Parent, art: &Art, table: &Table, help: &Help) {
    let view = table.view();
    let mut rows = Vec::new();
    for rival in &help.shown {
        let Some(last) = rival.boards.last() else {
            continue;
        };
        if rows.is_empty() {
            rows.push((say::name(view, staged_hand::YOU), last.own));
        }
        rows.push((say::name(view, rival.seat), last.theirs));
    }
    for (name, five) in rows {
        let row = Node {
            width: percent(100),
            height: px(118),
            flex_shrink: 0.0,
            ..default()
        };
        column.spawn((row, Pickable::IGNORE)).with_children(|row| {
            words(row, 0.0, 34.0, set(30.0, 900, WHITE), name);
            let making = say::making(&five);
            for (index, card) in five.cards.into_iter().enumerate() {
                let edge = if index < making {
                    edge(6.0, GOLD)
                } else {
                    edge(3.0, GREY_LILAC)
                };
                let x = 170.0 + 86.0 * index as f32;
                paint::card(row, art, x, 6.0, &paint::SMALL, card, edge);
            }
            let named = say::ranks(&five.cards);
            words(row, 620.0, 40.0, set(26.0, 700, LILAC), named);
        });
    }
    for said in say::compared(view, help) {
        let node = Node {
            margin: UiRect::top(px(12)),
            ..default()
        };
        paragraph(column, node, BODY, NUMBER, None, &said);
    }
}

/// What went back, each pot in the order it was awarded, and every chip of the hand.
fn pots(column: &mut Parent, table: &Table, help: &Help) {
    let view = table.view();
    let returns = help.returns.iter().map(|back| say::came_back(view, back));
    let awarded = help.awarded.iter().map(|pot| say::awarded(view, pot));
    let every = say::every_chip(view, &table.opening());
    for (index, said) in returns.chain(awarded).chain(every).enumerate() {
        let node = Node {
            margin: UiRect::top(px(if index == 0 { 0 } else { 12 })),
            ..default()
        };
        paragraph(column, node, BODY, NUMBER, None, &said);
    }
}

/// Keeps where the owner has scrolled Help's column to, by the wheel or by the scrollbar, and
/// puts a column drawn again back there. Runs before the layout.
pub fn keep_the_place(
    mut columns: Query<(&mut ScrollPosition, &HelpColumn)>,
    mut table: ResMut<Table>,
) {
    for (mut place, column) in &mut columns {
        match column.laid {
            // Moved since it was laid out: the owner scrolled it.
            Some(laid) if laid != place.y => {
                table.bypass_change_detection().help_scrolled = place.y;
            }
            _ if place.y != table.help_scrolled => place.y = table.help_scrolled,
            _ => {}
        }
    }
}

/// Notes where the layout left the column. A column drawn anew is laid out before its words are
/// measured, which can bring it to its top. Once it can hold the kept place, it is drawn once
/// more to show it there.
pub fn laid_out(
    mut columns: Query<(&ScrollPosition, &ComputedNode, &mut HelpColumn)>,
    table: Res<Table>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    for (place, node, mut column) in &mut columns {
        column.laid = Some(place.y);
        let hidden = (node.content_size().y - node.size().y).max(0.0) * node.inverse_scale_factor();
        if place.y != table.help_scrolled && table.help_scrolled <= hidden {
            redraw.write(RequestRedraw);
        }
    }
}

/// Scrolls Help's column by the wheel. It changes nothing else.
pub fn scroll(
    turned: On<PointerScroll>,
    mut columns: Query<(&mut ScrollPosition, &ComputedNode), With<HelpColumn>>,
) {
    let Ok((mut position, node)) = columns.get_mut(turned.entity) else {
        return;
    };
    let line = match turned.unit {
        MouseScrollUnit::Line => BODY_LINE,
        MouseScrollUnit::Pixel => 1.0,
    };
    let hidden = (node.content_size().y - node.size().y).max(0.0) * node.inverse_scale_factor();
    position.y = (position.y.min(hidden) - turned.y * line).clamp(0.0, hidden);
}

/// Shows the scrollbar only while the column holds more than shows. It is known once the column
/// is laid out, so the window is drawn once more when it changes.
pub fn show_the_scrollbar(
    columns: Query<&ComputedNode, With<HelpColumn>>,
    mut bars: Query<&mut Visibility, With<HelpScrollbar>>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let Ok(column) = columns.single() else {
        return;
    };
    let more = column.content_size().y > column.size().y + 1.0;
    let wanted = if more {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut bar in &mut bars {
        if *bar != wanted {
            *bar = wanted;
            redraw.write(RequestRedraw);
        }
    }
}

/// One example of what could change at a time, the first two sentences first, and a control
/// that shows the next one. After the last comes the first again.
fn could_change(column: &mut Parent, table: &Table, examples: &[String]) {
    let shown = &examples[table.example % examples.len()];
    paragraph(column, Node::default(), BODY, NUMBER, None, shown);
    if examples.len() < 2 {
        return;
    }
    let node = Node {
        margin: UiRect::top(px(10)),
        padding: UiRect::axes(px(24), px(6)),
        align_self: AlignSelf::Start,
        ..default()
    };
    let words = if table.example % examples.len() + 1 == examples.len() {
        "First example again"
    } else {
        "Another example  \u{203a}"
    };
    column
        .spawn(shape(node, 26.0, NAVY, 3.0, art::over(NAVY, WHITE, 0.53)))
        .insert(pressed("another example", Press::AnotherExample))
        .with_children(|button| {
            button.spawn((
                Text::new(words),
                set(26.0, 700, WHITE).font(),
                Pickable::IGNORE,
            ));
        });
}

fn heading(column: &mut Parent, text: &str) {
    let node = Node {
        margin: UiRect::new(px(0), px(0), px(36), px(8)),
        ..default()
    };
    column.spawn((node, Text::new(text), HEADING.font(), Pickable::IGNORE));
}

fn order_of_hands(parent: &mut Parent, art: &Art, help: &Help) {
    let heading = set(24.0, 900, GOLD).spaced(3.0);
    words(parent, 1546.0, 262.0, heading, "ORDER OF HANDS");
    words(
        parent,
        2382.0,
        260.0,
        set(26.0, 700, GREY_LILAC),
        "strongest first",
    );
    let order = &help.order_of_hands;
    for (row, category) in order.strongest_first.into_iter().enumerate() {
        let down = 136.0 * row as f32;
        if order.current == Some(category) {
            let yours = at(1530.0, 296.0 + down, 1056.0, 134.0);
            parent.spawn(shape(yours, 20.0, art::over(NAVY, GOLD, 0.15), 4.0, GOLD));
            let tag = centred(at(2306.0, 322.0 + down, 256.0, 52.0));
            parent
                .spawn(shape(tag, 26.0, GOLD, 0.0, GOLD))
                .with_children(|tag| placed(tag, set(28.0, 900, NAVY), "your hand now"));
        }
        let pattern = at(1546.0, 324.0 + down, 296.0, 80.0);
        picture(parent, pattern, art.pattern(category));
        let (name, definition) = say::category(category);
        words(parent, 1876.0, 321.0 + down, set(40.0, 900, WHITE), name);
        words(
            parent,
            1876.0,
            387.0 + down,
            set(28.0, 600, LILAC),
            definition,
        );
    }
}
