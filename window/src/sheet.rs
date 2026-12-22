//! Help: the control on the near edge, and the sheet that it opens over the table.

use bevy::prelude::*;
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
const BODY: Type = set(30.0, 600, WHITE).line(42.0);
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

fn your_hand(parent: &mut Parent, art: &Art, table: &Table, help: &Help) {
    words(parent, 492.0, 262.0, HEADING, "YOUR HAND NOW");
    let name = say::hand_name(help);
    // The longest names, such as a full house, are set smaller to stay in the column.
    let size = if name.chars().count() > 17 {
        66.0
    } else {
        100.0
    };
    let name_set = set(size, 900, WHITE).line(136.0);
    words(parent, 488.0, 280.0, name_set, name);

    let (cards, making) = match (&help.made_hand, &help.private_cards) {
        (Some(made), _) => (made.best_five.cards.to_vec(), say::making(&made.best_five)),
        (None, Some(own)) => (own.cards.to_vec(), if own.pair { 2 } else { 0 }),
        (None, None) => (Vec::new(), 0),
    };
    for (index, card) in cards.into_iter().enumerate() {
        let x = 492.0 + 166.0 * index as f32;
        let edge = if index < making {
            edge(8.0, GOLD)
        } else {
            edge(3.0, GREY_LILAC)
        };
        paint::card(parent, art, x, 420.0, &paint::IN_HELP, card, edge);
        let source = say::source(help, card);
        let ink = if source == "yours" { GOLD } else { MINT };
        parent
            .spawn(centred(at(x, 644.0, 150.0, 33.0)))
            .with_children(|under| placed(under, set(24.0, 700, ink), source));
    }

    let below = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Stretch,
        height: Val::Auto,
        ..at(492.0, 706.0, 940.0, 0.0)
    };
    parent
        .spawn((below, Control("your hand in help")))
        .with_children(|column| {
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
            heading(column, "YOUR CHOICES");
            let sizing = table.total();
            let then = |action| table.then(action);
            let (situation, choices) =
                say::choices(table.view(), help, table.next(), sizing, &then);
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
        });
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
