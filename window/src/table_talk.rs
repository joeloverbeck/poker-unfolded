//! Table Talk: everything said tonight, apart from the public history, with the place to say
//! something. It stands on the near edge of the table and, between two hands, on the sheet. A line
//! goes into it once the owner has read it.

use bevy::prelude::*;
use poker_unfolded::Seat;
use poker_words as say;
use running_evening::Said;
use staged_hand::YOU;

use crate::art::{
    self, CORAL, CORAL_WORDS, DEEP_NAVY, GOLD, GREY_LILAC, MINT, NAVY, NEAR_EDGE, WHITE,
};
use crate::named::Control;
use crate::paint::{Parent, Type, at, glass, paragraph, set, shape, words};
use crate::play::Table;
use crate::scrolling::{self, LongText};
use crate::talk::{self, Talk};

/// One line that has been read.
struct Read {
    by: String,
    /// The speaker's face and their listener.
    manner: String,
    words: String,
    /// Said since the hand on show ended.
    after_the_hand: bool,
}

/// All that has been said and read, oldest first.
fn all_read(table: &Table, talk: &Talk) -> Vec<Read> {
    let names = table.names();
    let name_of = |seat: Seat| names.get(&seat).cloned().unwrap_or_default();
    let Some(evening) = table.evening() else {
        let said = talk.said().map(|(seat, words)| Read {
            by: name_of(seat),
            manner: String::new(),
            words: words.to_owned(),
            after_the_hand: false,
        });
        return said.collect();
    };
    let unread = evening.unread().map(|line| line.number);
    let since = evening.said_after_the_hand().first().map(|it| it.number);
    let read = |said: &&Said| Some(said.number) != unread;
    let lines = evening.said().iter().filter(read).map(|said| Read {
        by: name_of(said.by),
        manner: say::manner(said, YOU, name_of),
        words: said.words.clone(),
        after_the_hand: since.is_some_and(|first| said.number >= first),
    });
    lines.collect()
}

/// Why the owner's words were not said, or else who looks for something to say.
fn beside_the_heading(
    parent: &mut Parent,
    table: &Table,
    talk: &Talk,
    (x, y, width): (f32, f32, f32),
    size: f32,
) {
    if let Some(not_said) = &talk.not_said {
        words(parent, x, y, set(size, 700, CORAL_WORDS), &*not_said.why);
    } else if let Some((_, thinking)) = table.looks_for_words().filter(|_| !table.at_the_sheet()) {
        let full = set(size, 600, GREY_LILAC);
        let set_ = full.fitted_to(width, &thinking).own_line();
        let top = y + 0.5 * (full.line - set_.line);
        words(parent, x, top, set_, thinking);
    }
}

// ---- At the table ----

/// The panel on the near edge, and the box behind the reply field. While the owner looks back it
/// shows none of the talk, which waits for the live moment.
pub fn panel(parent: &mut Parent, table: &Table, talk: &Talk) {
    let panel = at(1400.0, 1516.0, 620.0, 190.0);
    parent
        .spawn(glass(panel, 24.0, (NEAR_EDGE, 0.9), (2.0, 0.2)))
        .with_children(|panel| {
            let heading = set(20.0, 900, MINT).spaced(3.0);
            words(panel, 24.0, 12.0, heading, "TABLE TALK");
            if table.looking_back().is_some() {
                let waits = set(26.0, 600, GREY_LILAC).line(36.0);
                let text = "What is said waits here until you are back at the live moment.";
                let node = Node {
                    height: Val::Auto,
                    ..at(24.0, 44.0, 570.0, 0.0)
                };
                paragraph(panel, node, waits, waits, text);
                return;
            }
            beside_the_heading(panel, table, talk, (214.0, 13.0, 378.0), 20.0);
            let read = all_read(table, talk);
            if read.is_empty() {
                let quiet = match talk::waits(table, talk) {
                    true => "What you have read comes here.",
                    false => "Nobody has spoken yet.",
                };
                words(panel, 24.0, 42.0, set(28.0, 600, GREY_LILAC), quiet);
            } else {
                lines(panel, table, &read);
            }
            // Inside the panel's line of 2: the still's field is at 1420, 1644.
            let field = at(18.0, 126.0, 580.0, 48.0);
            let line = art::over(art::mixed(NEAR_EDGE, NAVY, 0.9), WHITE, 0.2);
            panel.spawn(shape(field, 24.0, DEEP_NAVY, 2.0, line));
        });
}

/// Two lines show at a time, with the name before the words.
fn lines(panel: &mut Parent, table: &Table, read: &[Read]) {
    let shows = (24.0, 42.0, 548.0, 76.0);
    let bar = (588.0, 44.0, 12.0, 72.0);
    scrolling::column(panel, table, LongText::Talk, shows, bar, |lines| {
        for said in read {
            let row = Node {
                width: px(548),
                flex_shrink: 0.0,
                ..default()
            };
            let body = set(28.0, 600, WHITE).line(38.0);
            let who = set(28.0, 800, GOLD).fitted_to(540.0, &said.by).line(38.0);
            let manner = said
                .manner
                .split_whitespace()
                .fold(set(24.0, 600, GREY_LILAC), |type_, word| {
                    type_.fitted_to(540.0, word)
                })
                .line(38.0);
            lines
                .spawn((row, Text::default(), body.font(), Pickable::IGNORE))
                .with_children(|text| {
                    text.spawn((TextSpan::new(format!("{}  ", said.by)), who.font()));
                    if !said.manner.is_empty() {
                        text.spawn((TextSpan::new(format!("{}  ", said.manner)), manner.font()));
                    }
                    text.spawn((TextSpan::new(&*said.words), body.font()));
                });
        }
    });
}

// ---- On the sheet ----

/// The column at the right of direction M: its left edge and its width. The talk fills it between
/// the result and the two large buttons.
pub const RIGHT: (f32, f32) = (1813.0, 1194.0);

/// Where the words in it begin, and how wide they are.
const WORDS: (f32, f32) = (1853.0, 1090.0);

/// The box behind the reply field on the sheet, where it can be used.
const FIELD: (f32, f32, f32, f32) = (1837.0, 1232.0, 1147.0, 75.0);

/// The talk between two hands, from the heading down to the field. Once the evening is over it
/// stands lower, without a field, and only if anybody has said anything.
pub fn on_the_sheet(sheet: &mut Parent, table: &Table, talk: &Talk) {
    let Some(evening) = table.evening() else {
        return;
    };
    let over = table.has_ended();
    if over && evening.said().is_empty() {
        return;
    }
    let (top, bottom) = if over {
        (560.0, 1500.0)
    } else {
        (236.0, 1331.0)
    };
    let (left, width) = RIGHT;
    words(sheet, left, top, set(30.0, 900, MINT), "TABLE TALK");
    beside_the_heading(
        sheet,
        table,
        talk,
        (left + 220.0, top + 1.0, width - 220.0),
        28.0,
    );
    let edge = art::over(NAVY, WHITE, 0.2);
    let panel = at(left, top + 41.0, width, bottom - top - 41.0);
    sheet.spawn(shape(panel, 30.0, DEEP_NAVY, 3.0, edge));

    let shows_from = top + 68.0;
    let mut shows_to = bottom - 24.0;
    if !over {
        let (x, y, width, height) = FIELD;
        let line = art::over(DEEP_NAVY, WHITE, 0.3);
        let field = at(x, y, width, height);
        sheet.spawn(shape(field, height / 2.0, DEEP_NAVY, 3.0, line));
        shows_to = y - 20.0;
    }
    if let Some(line) = talk::on_show(table, talk) {
        shows_to = on_show(sheet, table, &line, shows_to) - 16.0;
    } else if let Some((_, thinking)) = table.looks_for_words() {
        let set = set(32.0, 600, GREY_LILAC)
            .fitted_to(WORDS.1 - 8.0, &thinking)
            .own_line();
        shows_to -= set.line;
        words(sheet, WORDS.0, shows_to, set, thinking);
        shows_to -= 12.0;
    }

    let (x, width) = WORDS;
    let height = shows_to - shows_from;
    let shows = (x, shows_from, width, height);
    let bar = (2966.0, shows_from, 12.0, height);
    let which = LongText::TalkOnTheSheet;
    let read = all_read(table, talk);
    let ended = table.view().settlement.is_some();
    scrolling::column(sheet, table, which, shows, bar, |lines| {
        let (before, since): (Vec<_>, Vec<_>) = read.iter().partition(|it| !it.after_the_hand);
        for said in before {
            said_on_the_sheet(lines, said, ended);
        }
        if ended {
            the_hand_ended(lines, table.view().moment.hand);
        }
        for said in since {
            said_on_the_sheet(lines, said, false);
        }
    });
}

/// Scales a speaker name and its manner together so both stay on one row inside `width` with `gap`
/// between them.
fn fit_header(
    name_type: Type,
    name: &str,
    manner_type: Type,
    manner: &str,
    width: f32,
    gap: f32,
) -> (Type, Type) {
    if manner.is_empty() {
        return (name_type.fitted_to(width, name).own_line(), manner_type);
    }
    let avail = (width - gap).max(0.0);
    let total = name_type.width_of(name) + manner_type.width_of(manner);
    let scale = if total > avail && total > 0.0 {
        avail / total
    } else {
        1.0
    };
    (
        name_type.scaled(scale).own_line(),
        manner_type.scaled(scale).own_line(),
    )
}

/// One line with its speaker above it. What was said while the hand was played is `dimmed`.
fn said_on_the_sheet(lines: &mut Parent, said: &Read, dimmed: bool) {
    let block = Node {
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        margin: UiRect::bottom(px(22)),
        ..default()
    };
    let ink = |colour| if dimmed { GREY_LILAC } else { colour };
    lines
        .spawn((block, Pickable::IGNORE))
        .with_children(|block| {
            let heading = Node {
                align_items: AlignItems::Baseline,
                column_gap: px(16),
                ..default()
            };
            let (who, manner) = fit_header(
                set(34.0, 800, ink(GOLD)),
                &said.by,
                set(28.0, 600, GREY_LILAC),
                &said.manner,
                WORDS.1 - 8.0,
                16.0,
            );
            block
                .spawn((heading, Pickable::IGNORE))
                .with_children(|row| {
                    crate::paint::placed(row, who, &*said.by);
                    if !said.manner.is_empty() {
                        crate::paint::placed(row, manner, &*said.manner);
                    }
                });
            let words = set(42.0, 600, ink(WHITE)).line(56.0);
            let whole = Node::default();
            block.spawn((
                whole,
                Text::new(&*said.words),
                words.font(),
                Pickable::IGNORE,
            ));
        });
}

/// What sets the talk of a hand apart from what is said after it.
fn the_hand_ended(lines: &mut Parent, hand: u32) {
    let row = Node {
        align_items: AlignItems::Center,
        column_gap: px(20),
        flex_shrink: 0.0,
        margin: UiRect::bottom(px(26)),
        ..default()
    };
    let rule = |row: &mut Parent| {
        let node = Node {
            height: px(3),
            flex_grow: 1.0,
            ..default()
        };
        let grey = BackgroundColor(art::over(DEEP_NAVY, WHITE, 0.3));
        row.spawn((node, grey, Pickable::IGNORE));
    };
    lines.spawn((row, Pickable::IGNORE)).with_children(|row| {
        rule(row);
        let ended = format!("Hand {hand} ended");
        crate::paint::placed(row, set(28.0, 700, GREY_LILAC), ended);
        rule(row);
    });
}

/// The line that waits to be read, in a box that ends at `bottom`, whatever is scrolled above it.
/// Next always stands in the same place. It says where the box begins.
fn on_show(sheet: &mut Parent, table: &Table, line: &talk::OnShow, bottom: f32) -> f32 {
    let (x, _, width, _) = FIELD;
    let set_ = set(46.0, 800, NAVY).line(60.0);
    // Room for Next at the right, and for a scrollbar between the two.
    let wraps = width - 24.0 - 12.0 - 40.0 - 212.0 - 30.0;
    // A letter counts for half its size. Where that is too little, the words scroll.
    let in_a_row = wraps / (set_.size / 2.0);
    let rows = ((line.words.chars().count() + 2) as f32 / in_a_row).ceil();
    let tall = rows.clamp(1.0, 4.0) * set_.line;
    let height = tall + 88.0;
    let top = bottom - height;
    sheet
        .spawn(shape(at(x, top, width, height), 26.0, WHITE, 5.0, CORAL))
        .insert(Control("line on show"))
        .with_children(|white| {
            let deep = Color::srgb_u8(0xc4, 0x3f, 0x33);
            let heading = Node {
                align_items: AlignItems::Baseline,
                column_gap: px(16),
                ..at(22.0, 10.0, wraps, 50.0)
            };
            let (who, manner) = fit_header(
                set(34.0, 800, deep),
                &line.name,
                set(28.0, 700, art::FOLDED),
                &line.manner,
                wraps - 8.0,
                16.0,
            );
            white
                .spawn((heading, Pickable::IGNORE))
                .with_children(|row| {
                    crate::paint::placed(row, who, &*line.name);
                    if !line.manner.is_empty() {
                        crate::paint::placed(row, manner, &*line.manner);
                    }
                });
            let shows = (22.0, 58.0, wraps, tall);
            let bar = (22.0 + wraps + 12.0, 62.0, 12.0, tall - 8.0);
            let which = LongText::Line(line.shown);
            scrolling::column(white, table, which, shows, bar, |column| {
                talk::quoted(column, set_, &line.words);
            });
            let next_x = width - 10.0 - 212.0 - 18.0;
            talk::next(white, next_x, height - 10.0 - 60.0 - 14.0, line.shown);
        });
    top
}
