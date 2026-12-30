//! Help: the control beside the owner's plate, and the sheet that it opens over the table.

use bevy::prelude::*;
use poker_unfolded::Help;
use poker_words::{self as say, RowMark, RowMarks, Side};

use crate::art::{self, Art, GOLD, LILAC, NAVY, PALE_BLUE, WHITE};
use crate::cards::{self, edge};
use crate::climb::Climb;
use crate::marks;
use crate::named::Control;
use crate::paint::{
    self, Parent, STILL, Type, at, centred, covering, fitted_words, paragraph, placed, set, veil,
    words,
};
use crate::panels::Beside;
use crate::pieces::{self, Piece, painted};
use crate::plates;
use crate::play::{Press, Table, pressed};
use crate::rows::{row, row_of};
use crate::scrolling::{self, InHelp, LongText, whole};
use crate::table;

pub fn help_button(parent: &mut Parent) {
    let node = centred(at(382.0, 1370.0, 154.0, 74.0));
    parent
        .spawn((node, painted(Piece::GoldTag)))
        .insert(pressed("help", Press::OpenHelp))
        .with_children(|button| placed(button, set(34.0, 800, NAVY), "Help"));
}

/// The sheet, in the arrangement of alternative T of `art/rounds/03-help` and the look of
/// `art/rounds/05-overhaul`, with the rows marked as in `art/rounds/07-warnings`: your hand across its head,
/// and below it the order of hands between what could beat you and what the next card could do. Once no next
/// card can change anything, what could beat you is on both sides. Beneath it the owner's two cards and the
/// five shared ones stay in sight. The veil behind it takes every press, so nothing on the table can be
/// pressed through it.
pub fn sheet(parent: &mut Parent, art: &Art, table: &Table) {
    let help = table.help();
    parent.spawn(veil()).with_children(|veil| {
        table::strip(veil, art, table);
        let place = at(438.0, 14.0, 2196.0, 1350.0);
        veil.spawn((place, painted(Piece::Sheet), Control("help sheet")));
        words(veil, 556.0, 62.0, set(30.0, 900, GOLD).spaced(3.0), "HELP");
        let close = (2331.0, 59.0, 183.0, 59.0);
        pieces::tag(veil, Piece::BlueTag, close, "Close  \u{d7}")
            .insert(pressed("close help", Press::CloseHelp));
        your_hand(veil, art, table);
        let sides = say::sides(help);
        let marks = say::row_marks(help, &sides);
        let [left, right] = &sides;
        order_of_hands(veil, art, help, right, marks.as_ref());
        side(veil, art, table, Beside::Left, left);
        side(veil, art, table, Beside::Right, right);
        // The panels' pointers end at the rows, and the discs lie over them.
        if let Some(marks) = &marks {
            let from_the_top = help
                .order_of_hands
                .strongest_first
                .map(|it| marks.rows[&it]);
            marks::discs(veil, &from_the_top);
        }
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
    let (left, width) = NAME;
    heading(parent, (left, 125.0, width), PALE_BLUE, "YOUR HAND NOW");
    name(parent, &say::hand_name(help));

    let (cards, making) = match (&help.made_hand, &help.private_cards) {
        (Some(made), _) => (made.best_five.cards.to_vec(), say::making(&made.best_five)),
        (None, Some(own)) => (own.cards.to_vec(), if own.pair { 2 } else { 0 }),
        (None, None) => (Vec::new(), 0),
    };
    // They stand over the middle of the order of hands, however many they are.
    let (width, apart) = (cards::IN_HELP.width, 149.0);
    let all = apart * cards.len() as f32 - (apart - width);
    for (index, card) in cards.into_iter().enumerate() {
        let x = 0.5 * (STILL.x - all) + apart * index as f32;
        let edge = if index < making {
            edge(7.0, GOLD)
        } else {
            cards::PLAIN
        };
        cards::card(parent, art, x, 81.0, &cards::IN_HELP, card, edge);
        let source = say::source(help, card);
        let ink = if source == "yours" { GOLD } else { PALE_BLUE };
        parent
            .spawn(centred(at(x, 279.0, width, 33.0)))
            .with_children(|under| placed(under, set(24.0, 700, ink), source));
    }

    // Six whole lines.
    let (shows, bar) = ((1944.0, 134.0, 624.0, 210.0), (2578.0, 134.0, 14.0, 210.0));
    let which = LongText::Help(InHelp::YourHand);
    let (words, gold) = (set(28.0, 600, WHITE), set(28.0, 900, GOLD));
    scrolling::column(parent, table, which, shows, bar, |column| {
        let said = say::your_hand(help);
        paragraph(column, whole(), words.line(which.line()), gold, &said)
            .insert(TextLayout::justify(Justify::Center));
    });
}

/// Where the name of the hand stands: its left end and its width.
const NAME: (f32, f32) = (512.0, 618.0);

/// The name of the hand, across its place on one line. One that would be small there takes two
/// lines: the ranks that follow a comma stand on the second, and any other name wraps.
fn name(parent: &mut Parent, name: &str) {
    let (left, width) = NAME;
    // A line that takes the whole width can wrap.
    let room = width - 6.0;
    let on_one = paint::heading(96.0, WHITE, name).fitted_to(room, name);
    let (height, set, name) = if on_one.size >= 74.0 {
        (131.0, on_one, name.to_owned())
    } else {
        let (ranks, lines) = match name.split_once(", ") {
            Some((hand, ranks)) => (ranks, format!("{hand},\n{ranks}")),
            None => ("", name.to_owned()),
        };
        let on_two = paint::heading(74.0, WHITE, name).fitted_to(room, ranks);
        (164.0, on_two.line(82.0), lines)
    };
    let place = centred(at(left, 160.0, width, height));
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
        Side::CouldBeat { .. } => GOLD,
        _ => PALE_BLUE,
    };
    heading(parent, (x, 348.0, width), ink, title);
    if let Side::CouldBeat { plates, .. } | Side::NextCard(plates) | Side::BoardCouldGive(plates) =
        side
    {
        return plates::side(parent, art, &table.help().order_of_hands, beside, plates);
    }
    let bar = (x + width + 12.0, y, 14.0, height);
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
            let line_set = full.fitted_words_to(width - 8.0, &said.replace('*', ""));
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
            fitted_words(row, 0.0, 18.0, 178.0, set(30.0, 900, WHITE), name);
            let named = say::ranks(&five.cards);
            words(row, 0.0, 60.0, set(26.0, 700, LILAC), named);
            let making = say::making(&five);
            for (index, card) in five.cards.into_iter().enumerate() {
                let edge = if index < making {
                    edge(6.0, GOLD)
                } else {
                    cards::PLAIN
                };
                let x = 190.0 + 86.0 * index as f32;
                cards::card(row, art, x, 8.0, &cards::SMALL, card, edge);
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

/// Where the pattern of a row begins, clear of a disc, and where the names do.
const LETTERING: f32 = 1212.0;
const NAMES: f32 = 1410.0;

/// The nine categories, where the owner's hand stands among them, and where the next card could take it,
/// which the right side says. Each has a plate, which is red where such a hand could beat the owner, but for
/// those that nobody can have, whose lettering is faint.
fn order_of_hands(
    parent: &mut Parent,
    art: &Art,
    help: &Help,
    right: &Side,
    marks: Option<&RowMarks>,
) {
    let (title, begins) = (set(24.0, 900, GOLD).spaced(3.0), 1190.0);
    let heading = "ORDER OF HANDS";
    words(parent, begins, 347.0, title, heading);
    match marks {
        Some(marks) => marks::key(parent, marks, begins + title.width_of(heading)),
        None => {
            let (first, said) = (set(26.0, 700, LILAC), "strongest first");
            words(parent, 1889.0 - first.width_of(said), 347.0, first, said);
        }
    }
    let order = &help.order_of_hands;
    for (place, category) in order.strongest_first.into_iter().enumerate() {
        let row = row(place);
        let mark = marks.map(|marks| marks.rows[&category]);
        let is_own = order.current == Some(category);
        // The definition is white where a hand of the row could beat the owner.
        let (piece, ground, ink) = match mark {
            Some(RowMark::CouldBeat) if is_own => (Some(Piece::GoldRow), art::ROW, WHITE),
            _ if is_own => (Some(Piece::GoldRow), art::ROW, LILAC),
            Some(RowMark::CouldBeat) => (Some(Piece::RedRow), art::RED_ROW, WHITE),
            Some(RowMark::Impossible) => (None, art::SHEET, LILAC),
            Some(RowMark::CouldNotBeat | RowMark::Plain) | None => {
                (Some(Piece::Row), art::ROW, LILAC)
            }
        };
        if let Some(piece) = piece {
            parent.spawn((covering(row), painted(piece)));
        }
        cards::pattern(
            parent,
            art,
            category,
            Vec2::new(LETTERING, row.center().y),
            ground,
        );
        let (name, definition) = say::category(category);
        let set_name = set(36.0, 900, WHITE);
        words(parent, NAMES, row.min.y + 4.5, set_name, name);
        words(
            parent,
            NAMES,
            row.min.y + 48.0,
            set(22.0, 600, ink),
            definition,
        );
        if piece.is_none() {
            marks::veil(parent, row);
        }
    }
    if let Some(climb) = Climb::of(order, right) {
        climb.draw(parent);
    }
    if let Some(current) = order.current {
        // On the upper edge of its plate, over the gap to the one above.
        // In the first row it stands a little lower, clear of the heading.
        let place = row_of(order, current);
        let top = row(place).min.y - if place == 0 { 22.0 } else { 26.0 };
        pieces::tag(
            parent,
            Piece::GoldTag,
            // It ends where the names begin, and so 14 to the left of where the boards of round 7 have it.
            (NAMES - 212.0, top, 212.0, 41.0),
            "your hand now",
        );
    }
}
