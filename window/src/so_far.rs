//! "So far": everything that was done and said this evening, in the order it happened, on one board.
//!
//! At the table a button opens it. It covers the member at the right while it is open, and nothing
//! comes on show meanwhile. The place to say something stays over the buttons, and as it grows with
//! what is written there, the board gives way to it. Between two hands the same list stands on the
//! sheet, with the line that waits to be read at its end and the place to answer it below.
//!
//! Words stand below the action that they came with, and by themselves where they came with none. A
//! line is in the list once the owner has read it. While they look back, the list ends with the
//! moment on show.

use bevy::prelude::*;
use poker_unfolded::{Event, Seat};
use poker_words::{self as say, YOU};
use running_evening::{Entry, HandSoFar, Said};

use crate::art::{GOLD, GREY_LILAC, LILAC, NAVY, ON_PAPER, PALE_BLUE, RULE, WHITE};
use crate::buttons::Button;
use crate::controls::AREA;
use crate::growing::GivesWay;
use crate::look_back;
use crate::named::Control;
use crate::opening::{self, Sheet};
use crate::paint::{Parent, Type, at, heading, placed, set, shaded_words, text, words};
use crate::pieces::{Painted, Piece, button_tag, painted, painted_at};
use crate::play::{Press, Table};
use crate::scrolling::{self, LongText, whole};
use crate::talk::{self, ReplyField, Talk};
use crate::warning::{Warning, warning};

// ---- The list ----

/// How large the list is written, and how wide its lines may be.
struct Written {
    width: f32,
    /// Who did or said something, and what was done.
    name: Type,
    done: Type,
    /// The face that a line was said with, and whom it was said to.
    manner: Type,
    words: Type,
    /// New shared cards, and that a hand ended.
    between: Type,
    /// What stands free below an entry.
    apart: f32,
}

impl Written {
    fn at_the_table(panel: f32) -> Self {
        Written {
            width: panel - 2.0 * IN_THE_PANEL - 20.0,
            name: set(28.0, 800, GOLD).line(37.0),
            done: set(28.0, 600, LILAC).line(37.0),
            manner: set(24.0, 600, GREY_LILAC).line(37.0),
            words: set(30.0, 600, WHITE).line(40.0),
            between: set(25.0, 700, PALE_BLUE).line(33.0),
            apart: 14.0,
        }
    }

    fn on_the_sheet() -> Self {
        Written {
            width: WORDS.1,
            name: set(34.0, 800, GOLD).line(46.0),
            done: set(34.0, 600, LILAC).line(46.0),
            manner: set(28.0, 600, GREY_LILAC).line(46.0),
            words: set(42.0, 600, WHITE).line(56.0),
            between: set(30.0, 700, PALE_BLUE).line(40.0),
            apart: 22.0,
        }
    }
}

/// Everything up to the moment on show, hand by hand.
fn so_far(table: &Table) -> Vec<HandSoFar> {
    let evening = &table.underway().evening;
    evening.so_far(table.view().moment)
}

fn is_empty(hands: &[HandSoFar]) -> bool {
    hands.iter().all(|hand| hand.entries.is_empty())
}

/// Every entry of these hands, from the beginning of the evening on.
fn list(column: &mut Parent, table: &Table, hands: &[HandSoFar], written: &Written) {
    let names = table.names();
    let name_of = |seat: Seat| names.get(&seat).cloned().unwrap_or_default();
    let manner = |said: &Said| say::manner(said, YOU, name_of);
    for HandSoFar { view, entries } in hands {
        for entry in entries {
            match entry {
                Entry::Done { event, .. } if matches!(event, Event::BoardDealt { .. }) => {
                    shared_cards(column, &say::happened(view, event), written);
                }
                Entry::Done { event, words } => {
                    // The amounts are marked in it, and here the names stand out.
                    let done = say::happened(view, event).replace('*', "");
                    let who = done_by(event).map(name_of);
                    let rest = who.as_ref().and_then(|name| done.strip_prefix(&**name));
                    let (who, done) = match (&who, rest) {
                        (Some(name), Some(rest)) => (&**name, rest),
                        _ => ("", &*done),
                    };
                    let manner = words.as_ref().map(manner).unwrap_or_default();
                    let words = words.as_ref().map(|it| &*it.words);
                    one_entry(column, (who, done, &manner), words, written);
                }
                Entry::Said(said) => {
                    let (who, manner) = (name_of(said.by), manner(said));
                    one_entry(column, (&who, "", &manner), Some(&said.words), written);
                }
                Entry::Ended => the_hand_ended(column, view.moment.hand, written),
            }
        }
    }
}

/// Whoever did this, if it was one member.
fn done_by(event: &Event) -> Option<Seat> {
    match event {
        Event::BlindPosted { seat, .. }
        | Event::Acted { seat, .. }
        | Event::ToppedUp { seat, .. }
        | Event::Rebought { seat, .. } => Some(*seat),
        _ => None,
    }
}

/// Who it was, what they did, and with which face and to whom they spoke, all in one line that
/// wraps, and below it what they said.
fn one_entry(
    column: &mut Parent,
    (who, done, manner): (&str, &str, &str),
    said: Option<&str>,
    written: &Written,
) {
    let block = Node {
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        margin: UiRect::bottom(px(written.apart)),
        ..default()
    };
    let gap = if manner.is_empty() { "" } else { "  " };
    let parts = [
        (written.name, who),
        (written.done, done),
        (written.done, gap),
        (written.manner, manner),
    ];
    column
        .spawn((block, Pickable::IGNORE))
        .with_children(|block| {
            block
                .spawn((
                    whole(),
                    Text::default(),
                    written.done.font(),
                    Pickable::IGNORE,
                ))
                .with_children(|line| {
                    for (set, part) in parts.into_iter().filter(|(_, part)| !part.is_empty()) {
                        // A name wraps nowhere, so one that is too wide is written smaller.
                        let set = set.fitted_words_to(written.width - 8.0, part);
                        line.spawn((TextSpan::new(part), set.font()));
                    }
                });
            if let Some(said) = said {
                talk::quoted(block, written.words, said);
            }
        });
}

/// New shared cards, between two rules.
fn shared_cards(column: &mut Parent, cards: &str, written: &Written) {
    let row = Node {
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        padding: UiRect::vertical(px(8)),
        border: UiRect::vertical(px(2)),
        margin: UiRect::vertical(px(4)).with_bottom(px(written.apart + 4.0)),
        ..default()
    };
    column
        .spawn((row, BorderColor::all(RULE), Pickable::IGNORE))
        .with_children(|row| text(row, whole(), written.between, cards));
}

/// What sets a hand apart from what is said and done after it.
fn the_hand_ended(column: &mut Parent, hand: u32, written: &Written) {
    let row = Node {
        align_items: AlignItems::Center,
        column_gap: px(20),
        flex_shrink: 0.0,
        margin: UiRect::vertical(px(4)).with_bottom(px(written.apart + 4.0)),
        ..default()
    };
    let rule = |row: &mut Parent| {
        let node = Node {
            height: px(3),
            flex_grow: 1.0,
            ..default()
        };
        row.spawn((node, BackgroundColor(RULE), Pickable::IGNORE));
    };
    column.spawn((row, Pickable::IGNORE)).with_children(|row| {
        rule(row);
        placed(row, written.between, format!("Hand {hand} ended"));
        rule(row);
    });
}

/// Why the owner's words were not said on the sheet.
fn why_not_said(parent: &mut Parent, talk: &Talk, (x, y): (f32, f32), size: f32) {
    if let Some(not_said) = &talk.not_said {
        let set = set(size, 700, WHITE);
        let middle = Vec2::new(x + 0.5 * set.width_of(&not_said.why), y + 0.5 * set.line);
        warning(
            parent,
            Warning::OnTheSheet,
            &not_said.why,
            middle,
            |parent| {
                shaded_words(parent, x, y, set, &*not_said.why);
            },
        );
    }
}

// ---- At the table ----

/// The panel at the table: over the member at the right, their cards and their chips, and clear of the
/// pot.
const PANEL: (f32, f32, f32, f32) = (AREA.0, 296.0, AREA.1, 1050.0);

/// How far what stands on it keeps from its left and right edges, clear of its painted line.
const IN_THE_PANEL: f32 = 44.0;

/// The button that opens and closes it, below it and beside the line that says what was done last.
const BUTTON: (f32, f32, f32, f32) = (2880.0, 1351.0, 160.0, 56.0);

/// The box in which the owner writes at the table, over the buttons.
pub const FIELD: (f32, f32, f32, f32) = (AREA.0, 1412.0, AREA.1, 86.0);

/// How far down the paper reaches under the field, to the buttons that it joins.
const JOINS: f32 = 8.0;

/// Where the owner writes at the table. While they look back what is said waits, so there is nothing
/// to answer.
pub fn place_to_write(parent: &mut Parent, table: &Table, field: ReplyField) {
    if table.looking_back().is_none() {
        written_on(parent, FIELD, field, JOINS);
    }
}

/// The box of the reply field, which grows upwards: a dark board, and light paper once it has words,
/// which reaches so far below the box. It says where the box begins.
fn written_on(
    parent: &mut Parent,
    (x, y, width, height): (f32, f32, f32, f32),
    field: ReplyField,
    joins: f32,
) -> f32 {
    let (top, tall) = (y - field.grown(), height + field.grown());
    let (piece, reaches) = match field.has_words {
        true => (Piece::Paper, tall + joins),
        false => (Piece::Plate, tall),
    };
    parent
        .spawn((at(x, top, width, tall), Control("field"), Pickable::IGNORE))
        .insert(GivesWay::grows(top, tall))
        .with_children(|field| {
            let board = at(0.0, 0.0, width, reaches);
            // Its ends stay as they are in a single row, below the rows that it still has to lose.
            let looks = Painted::as_for(piece, height).looks();
            field.spawn((board, looks, GivesWay::stretches(reaches)));
        });
    top
}

/// The button "So far". A field that has grown pushes it up.
pub fn at_the_table(parent: &mut Parent, table: &Table, field: ReplyField) {
    let (name, press, title) = match table.so_far_open {
        true => ("close so far", Press::CloseSoFar, "Close"),
        false => ("open so far", Press::OpenSoFar, "So far"),
    };
    let (mut x, mut y, width, height) = BUTTON;
    if table.looking_back().is_some() {
        (x, y) = look_back::SO_FAR;
    }
    let up = -field.grown();
    let all = (at(0.0, up, 0.0, 0.0), GivesWay::rises(up));
    parent
        .spawn((all, Pickable::IGNORE))
        .with_children(|parent| {
            let button = Button::new(name, press).counts_as("so far");
            button_tag(parent, Piece::BlueTag, (x, y, width, height), title, button);
        });
}

/// The panel at the table while it is open. A field that has grown leaves it less room.
pub fn panel(parent: &mut Parent, table: &Table, field: ReplyField) {
    let fill = |paper: &mut Parent| opened(paper, table, field);
    opening::sheet(parent, Sheet::SoFar, |_| {}, fill);
}

fn opened(parent: &mut Parent, table: &Table, field: ReplyField) {
    let (mut x, y, mut width, height) = PANEL;
    let height = height - field.grown();
    // A line that the member at the right has said can still be read beside it. Nothing new comes on
    // show while it is open, so it keeps this width.
    if let Some(balloon) = talk::balloon_ends(table).filter(|it| *it > x) {
        let taken = balloon + 80.0 - x;
        (x, width) = (x + taken, width - taken);
    }
    parent
        .spawn((at(x, y, width, height), painted(Piece::Sheet)))
        .insert(GivesWay::shortens(height))
        // Nothing that it covers can be pressed through it.
        .insert((Control("so far panel"), Pickable::default()))
        .with_children(|panel| {
            let (left, title) = (IN_THE_PANEL, "So far");
            let set_ = heading(54.0, WHITE, title);
            words(panel, left, 26.0, set_, title);
            let moment = table.view().moment;
            let up_to = match table.looking_back() {
                Some(_) => format!(
                    "Hand {} \u{b7} up to moment {}",
                    moment.hand, moment.position
                ),
                None if table.is_arriving() => "Before the first hand".to_owned(),
                None if moment.hand == 1 => "Hand 1".to_owned(),
                None => format!("Hand {} \u{b7} all evening above", moment.hand),
            };
            // It ends at the right, and stands on the line of the title.
            let room = width - 2.0 * left - set_.width_of(title) - 24.0;
            let small = set(24.0, 600, LILAC).fitted_to(room, &up_to).own_line();
            let from = width - left - small.width_of(&up_to);
            words(panel, from, 54.0, small, up_to);

            let hands = so_far(table);
            let written = Written::at_the_table(width);
            let shows = (left, 112.0, written.width, height - 112.0 - 38.0);
            let bar = (width - left - 12.0, shows.1, 12.0, shows.3);
            let which = LongText::SoFar;
            scrolling::column_over_the_field(panel, table, which, shows, bar, |column| {
                if is_empty(&hands) {
                    text(
                        column,
                        whole(),
                        written.done,
                        "Nothing has been done or said yet.",
                    );
                }
                list(column, table, &hands, &written);
            });
        });
}

// ---- On the sheet ----

/// The column at the right of the sheet: its left edge and its width. The list fills it between the
/// result and the two large buttons.
pub const RIGHT: (f32, f32) = (1813.0, 1194.0);

/// Where the words in it begin, and how wide they are.
const WORDS: (f32, f32) = (1885.0, 1036.0);

/// The box of the reply field on the sheet, with a single row.
pub const FIELD_ON_THE_SHEET: (f32, f32, f32, f32) = (1853.0, 1217.0, 1114.0, 76.0);

/// The same list between two hands, from the heading down to the field, with the line that waits at
/// its end. Once the evening is over it stands lower, without a field, and only if anything was done
/// or said.
pub fn on_the_sheet(sheet: &mut Parent, table: &Table, talk: &Talk) {
    let hands = so_far(table);
    let over = table.has_ended();
    if over && is_empty(&hands) {
        return;
    }
    let (top, bottom) = if over {
        (560.0, 1500.0)
    } else {
        (236.0, 1331.0)
    };
    let (left, width) = RIGHT;
    shaded_words(sheet, left, top, set(30.0, 900, PALE_BLUE), "SO FAR");
    why_not_said(sheet, talk, (left + 160.0, top + 1.0), 28.0);
    let panel = at(left, top + 41.0, width, bottom - top - 41.0);
    sheet.spawn((panel, painted_at(Piece::Sheet, 0.45)));

    let shows_from = top + 72.0;
    let mut shows_to = bottom - 38.0;
    if !over {
        let field = talk.reply_field(table);
        shows_to = written_on(sheet, FIELD_ON_THE_SHEET, field, 0.0) - 16.0;
    }
    if let Some(line) = talk::on_show(table) {
        shows_to = on_show(sheet, table, &line, shows_to) - 12.0;
    } else if let Some((_, thinking)) = table.looks_for_words() {
        let set = set(32.0, 600, LILAC)
            .fitted_to(WORDS.1 - 8.0, &thinking)
            .own_line();
        shows_to -= set.line;
        let all = (at(0.0, 0.0, 0.0, 0.0), GivesWay::rises(0.0));
        sheet
            .spawn((all, Pickable::IGNORE))
            .with_children(|sheet| words(sheet, WORDS.0, shows_to, set, thinking));
        shows_to -= 12.0;
    }

    let (x, width) = WORDS;
    let height = shows_to - shows_from;
    let shows = (x, shows_from, width, height);
    let bar = (x + width + 24.0, shows_from, 12.0, height);
    let which = LongText::SoFarOnTheSheet;
    scrolling::column_over_the_field(sheet, table, which, shows, bar, |column| {
        list(column, table, &hands, &Written::on_the_sheet());
    });
}

/// Scales a speaker name and its manner together so both stay on one row inside `width` with `gap`
/// between them.
fn fit_header(
    (name_type, name): (Type, &str),
    (manner_type, manner): (Type, &str),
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

/// Who said a line, on the paper of the sheet.
const SPEAKER: Color = Color::srgb_u8(0x7a, 0x4a, 0x0c);

/// The line that waits to be read, on paper that ends at `bottom`, whatever is scrolled above it.
/// Next always stands at its lower edge, and so rises only with the field. It says where the box
/// begins.
fn on_show(sheet: &mut Parent, table: &Table, line: &talk::OnShow, bottom: f32) -> f32 {
    let (x, _, width, _) = FIELD_ON_THE_SHEET;
    let set_ = set(46.0, 800, NAVY).line(60.0);
    let inset = 32.0;
    // Room for Next at the right, and for a scrollbar between the two.
    let wraps = width - 2.0 * inset - 12.0 - 212.0 - 40.0;
    // A letter counts for half its size. Where that is too little, the words scroll.
    let in_a_row = wraps / (set_.size / 2.0);
    let rows = ((line.words.chars().count() + 2) as f32 / in_a_row).ceil();
    let tall = rows.clamp(1.0, 4.0) * set_.line;
    let height = tall + 86.0;
    let top = bottom - height;
    let paper = at(x, top, width, height);
    sheet
        .spawn((paper, painted_at(Piece::Paper, 0.45)))
        .insert((Control("line on show"), GivesWay::rises(top)))
        .with_children(|paper| {
            let heading = Node {
                align_items: AlignItems::Baseline,
                column_gap: px(16),
                ..at(inset, 16.0, wraps, 46.0)
            };
            let (who, manner) = fit_header(
                (set(34.0, 800, SPEAKER), &line.name),
                (set(28.0, 700, ON_PAPER), &line.manner),
                wraps - 8.0,
                16.0,
            );
            paper
                .spawn((heading, Pickable::IGNORE))
                .with_children(|row| {
                    placed(row, who, &*line.name);
                    if !line.manner.is_empty() {
                        placed(row, manner, &*line.manner);
                    }
                });
            let shows = (inset, 62.0, wraps, tall);
            let bar = (inset + wraps + 14.0, 66.0, 12.0, tall - 8.0);
            let which = LongText::Line(line.shown);
            scrolling::column(paper, table, which, shows, bar, |column| {
                talk::quoted(column, set_, &line.words);
            });
            let next = (width - inset + 4.0 - 212.0, height - 26.0 - 60.0);
            talk::next(paper, next, line.shown, None);
        });
    top
}
