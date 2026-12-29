//! Help: the control on the near edge, and the sheet that it opens over the table.

use bevy::prelude::*;
use poker_unfolded::Help;
use poker_words::{self as say, Side};

use crate::art::{
    self, Art, CORAL_WORDS, DEEP_NAVY, GOLD, GREY_LILAC, LILAC, MINT, NAVY, PLATE, WHITE,
};
use crate::climb::Climb;
use crate::named::{Control, Covers};
use crate::paint::{
    self, Parent, STILL, Type, at, centred, covering, edge, paragraph, picture, placed, set,
    shadow, shape, words,
};
use crate::panels::Beside;
use crate::plates;
use crate::play::{Press, Table, pressed};
use crate::rows::{self, row, row_of};
use crate::scrolling::{self, InHelp, LongText, whole};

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

/// The sheet, in the arrangement of alternative T of `art/rounds/03-help`: your hand across its
/// head, and below it the order of hands between what could beat you and what the next card could
/// do. Once no next card can change anything, what could beat you is on both sides. The veil behind it takes every press, so nothing on the table can be pressed through it.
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
            your_hand(veil, art, table);
            let [left, right] = say::sides(help);
            order_of_hands(veil, art, help, &right);
            side(veil, art, table, Beside::Left, &left);
            side(veil, art, table, Beside::Right, &right);
        });
}

fn heading(parent: &mut Parent, (x, y, width): (f32, f32, f32), ink: Color, text: &str) {
    parent
        .spawn(centred(at(x, y, width, 34.0)))
        .with_children(|line| placed(line, set(24.0, 900, ink).spaced(3.0), text));
}

// ---- Your hand ----

/// The name of the hand, its cards and the sentence about them, side by side across the head.
fn your_hand(parent: &mut Parent, art: &Art, table: &Table) {
    let help = table.help();
    heading(parent, (492.0, 280.0, 640.0), MINT, "YOUR HAND NOW");
    name(parent, &say::hand_name(help));

    let (cards, making) = match (&help.made_hand, &help.private_cards) {
        (Some(made), _) => (made.best_five.cards.to_vec(), say::making(&made.best_five)),
        (None, Some(own)) => (own.cards.to_vec(), if own.pair { 2 } else { 0 }),
        (None, None) => (Vec::new(), 0),
    };
    // They stand over the middle of the order of hands, however many they are.
    let (width, apart) = (paint::IN_HELP.width, 149.0);
    let all = apart * cards.len() as f32 - (apart - width);
    for (index, card) in cards.into_iter().enumerate() {
        let x = 0.5 * (STILL.x - all) + apart * index as f32;
        let edge = if index < making {
            edge(7.0, GOLD)
        } else {
            edge(3.0, GREY_LILAC)
        };
        paint::card(parent, art, x, 260.0, &paint::IN_HELP, card, edge);
        let source = say::source(help, card);
        let ink = if source == "yours" { GOLD } else { MINT };
        parent
            .spawn(centred(at(x, 456.0, width, 33.0)))
            .with_children(|under| placed(under, set(24.0, 700, ink), source));
    }

    // Six whole lines.
    let (shows, bar) = ((1940.0, 268.0, 640.0, 228.0), (2592.0, 268.0, 16.0, 228.0));
    let which = LongText::Help(InHelp::YourHand);
    let (words, gold) = (set(28.0, 600, WHITE), set(28.0, 900, GOLD));
    scrolling::column(parent, table, which, shows, bar, |column| {
        let said = say::your_hand(help);
        paragraph(column, whole(), words.line(which.line()), gold, &said)
            .insert(TextLayout::justify(Justify::Center));
    });
}

/// The name of the hand, across its place on one line. One that would be small there takes two
/// lines: the ranks that follow a comma stand on the second, and any other name wraps.
fn name(parent: &mut Parent, name: &str) {
    let width = 640.0;
    let on_one = set(96.0, 900, WHITE).fitted_name(width, name);
    let (height, set, name) = if on_one.size >= 74.0 {
        (131.0, on_one, name.to_owned())
    } else {
        let (ranks, lines) = match name.split_once(", ") {
            Some((hand, ranks)) => (ranks, format!("{hand},\n{ranks}")),
            None => ("", name.to_owned()),
        };
        let on_two = set(74.0, 900, WHITE).fitted_name(width, ranks);
        (164.0, on_two.line(82.0), lines)
    };
    let place = centred(at(492.0, 315.0, width, height));
    parent.spawn(place).with_children(|place| {
        place.spawn((
            Text::new(name),
            TextLayout::justify(Justify::Center),
            set.font(),
            Pickable::IGNORE,
        ));
    });
}

// ---- The two sides ----

const NUMBER: Type = set(30.0, 900, GOLD);

/// One side of the order of hands under its heading: plates, or a column that scrolls.
fn side(parent: &mut Parent, art: &Art, table: &Table, beside: Beside, side: &Side) {
    let Some(title) = side.heading() else {
        return;
    };
    let area = beside.level_with_the_rows();
    let (x, y, width, height) = (area.min.x, area.min.y, area.width(), area.height());
    let ink = match side {
        Side::CouldBeat { .. } => CORAL_WORDS,
        _ => MINT,
    };
    heading(parent, (x, 542.0, width), ink, title);
    if let Side::CouldBeat { plates, .. } | Side::NextCard(plates) | Side::BoardCouldGive(plates) =
        side
    {
        return plates::side(parent, art, &table.help().order_of_hands, beside, plates);
    }
    let bar = (x + width + 12.0, y, 16.0, height);
    let which = LongText::Help(match beside {
        Beside::Left => InHelp::Left,
        Beside::Right => InHelp::Right,
    });
    let shows = (x, y, width, height);
    scrolling::column(parent, table, which, shows, bar, |column| {
        let sentences = match side {
            Side::HandsShown => {
                shown(column, art, table);
                say::compared(table.view(), table.help())
            }
            Side::Pots => pots(table),
            Side::Empty | Side::CouldBeat { .. } => Vec::new(),
            Side::NextCard(_) | Side::BoardCouldGive(_) => Vec::new(),
        };
        let full = set(30.0, 600, WHITE).line(which.line());
        for (index, said) in sentences.iter().enumerate() {
            let apart = Node {
                margin: UiRect::top(px(if index > 0 { 20 } else { 0 })),
                ..whole()
            };
            // Only shrinks when a single unbroken token (such as 24 W's) exceeds the column.
            let line_set = said.split_whitespace().fold(full, |type_, word| {
                type_.fitted_to(width - 8.0, &word.replace('*', ""))
            });
            let number = NUMBER.scaled(line_set.size / full.size);
            paragraph(column, apart, line_set, number, said);
        }
    });
}

/// The best fives on the last board one under another, the owner's first.
fn shown(column: &mut Parent, art: &Art, table: &Table) {
    let mut rows = Vec::new();
    for rival in &table.help().shown {
        let Some(last) = rival.boards.last() else {
            continue;
        };
        if rows.is_empty() {
            rows.push(("You".to_owned(), last.own));
        }
        rows.push((say::name(table.view(), rival.seat), last.theirs));
    }
    for (name, five) in rows {
        let row = Node {
            width: percent(100),
            height: px(122),
            ..whole()
        };
        column.spawn((row, Pickable::IGNORE)).with_children(|row| {
            let full = set(30.0, 900, WHITE);
            let name_set = full.fitted_to(178.0, &name).own_line();
            let top = 18.0 + 0.5 * (full.line - name_set.line);
            words(row, 0.0, top, name_set, name);
            let named = say::ranks(&five.cards);
            words(row, 0.0, 60.0, set(26.0, 700, LILAC), named);
            let making = say::making(&five);
            for (index, card) in five.cards.into_iter().enumerate() {
                let edge = if index < making {
                    edge(6.0, GOLD)
                } else {
                    edge(3.0, GREY_LILAC)
                };
                let x = 190.0 + 86.0 * index as f32;
                paint::card(row, art, x, 8.0, &paint::SMALL, card, edge);
            }
        });
    }
}

/// What went back, each pot in the order it was awarded, and every chip of the hand.
fn pots(table: &Table) -> Vec<String> {
    let (view, help) = (table.view(), table.help());
    let returns = help.returns.iter().map(|back| say::came_back(view, back));
    let awarded = help.awarded.iter().map(|pot| say::awarded(view, pot));
    let every = say::every_chip(view, &table.opening());
    returns.chain(awarded).chain(every).collect()
}

// ---- The order of hands ----

/// The nine categories, a plate for each, where the owner's hand stands among them, and where the next
/// card could take it, which the right side says.
fn order_of_hands(parent: &mut Parent, art: &Art, help: &Help, right: &Side) {
    let title = set(24.0, 900, GOLD).spaced(3.0);
    words(parent, 1192.0, 542.0, title, "ORDER OF HANDS");
    let first = set(26.0, 700, GREY_LILAC);
    words(parent, 1709.0, 540.0, first, "strongest first");
    let order = &help.order_of_hands;
    for (place, category) in order.strongest_first.into_iter().enumerate() {
        let (plate, y) = (covering(row(place)), row(place).min.y);
        if order.current == Some(category) {
            let fill = art::over(NAVY, GOLD, 0.15);
            parent.spawn(shape(plate, rows::OUTLINED_ROUND, fill, 4.0, GOLD));
        } else {
            parent.spawn(shape(plate, rows::ROUND, PLATE, 0.0, PLATE));
        }
        let pattern = at(1192.0, y + 23.0, 196.0, 53.0);
        picture(parent, pattern, art.pattern(category));
        let (name, definition) = say::category(category);
        words(parent, 1406.0, y + 6.0, set(36.0, 900, WHITE), name);
        let defined = set(22.0, 600, LILAC);
        words(parent, 1406.0, y + 53.0, defined, definition);
    }
    if let Some(climb) = Climb::of(order, right) {
        climb.draw(parent);
    }
    if let Some(current) = order.current {
        // On the upper edge of its plate, over the gap to the one above.
        let top = row(row_of(order, current)).min.y - 20.0;
        let tag = centred(at(1194.0, top, 205.0, 42.0));
        parent
            .spawn(shape(tag, 21.0, GOLD, 0.0, GOLD))
            .with_children(|tag| placed(tag, set(24.0, 900, NAVY), "your hand now"));
    }
}
