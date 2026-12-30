//! The landing of `art/rounds/05-overhaul`. Its sheet stands to the left of the door, and has the
//! arrangement of direction M of `art/rounds/02-evening`. What the owner writes stands in the two
//! fields of [`writing`](crate::writing), over the paper that is drawn here.
//!
//! The page of a seat is direction AA of `art/rounds/04-lineup`. It shows everybody who takes the
//! seat, and the owner can ask another of them to come.
//!
//! The boards draw the introduction without a line for the name, and nobody who is unable to come.
//! The line stands above the introduction, in the look of the other fields. Why somebody is unable
//! to come stands at the foot of their page, where the others of that seat have the way to ask them.

use bevy::prelude::*;
use bevy::text::FontWeight;
use poker_unfolded::Seat;
use poker_words as say;
use running_evening::{Absence, Arrival, LONGEST_INTRODUCTION, LONGEST_NAME, Who};

use crate::art::{Art, BEHIND_A_FACE, GOLD, LILAC, NAVY, PALE_BLUE, RULE, WHITE};
use crate::named::Control;
use crate::paint::{
    Parent, STILL, Type, at, centred, fitted_words, heading, picture, placed, set, shadow, shape,
    text, words,
};
use crate::pieces::{Piece, button, large, mark, painted, painted_at};
use crate::play::{Press, Table, pressed};
use crate::portraits::{self, Worn};
use crate::scrolling::{self, LongText, whole};
use crate::tonight::{Door, InTheHall, Page};
use crate::writing;

/// The sheet.
const SHEET: (f32, f32, f32, f32) = (38.0, 123.0, 1862.0, 1482.0);

/// The rows: their left edge, the top of the first, their width and height, and the way from one to
/// the next.
const ROWS: (f32, f32, f32, f32) = (SHEET.0 + 93.0, 319.0, 555.0, 190.0);
const ROW_TO_ROW: f32 = 204.0;

/// Where the words over the rows begin.
const TITLE: f32 = ROWS.0 + 11.0;

/// Where the page that is open begins, just right of the rule that parts it from the list.
const PAGE: f32 = SHEET.0 + 684.0;

/// What stands on a page: its left edge and its width. A scrollbar takes the last of it.
const ON_THE_PAGE: (f32, f32) = (PAGE + 46.0, 1062.0);

/// The two fields outlive the sheet's redraws, but move with the owner's page.
pub const FIELD_LEFT: f32 = PAGE + 34.0;

/// What is said by the way.
pub const QUIET: Color = LILAC;

pub fn hall(parent: &mut Parent, art: &Art, table: &Table, hall: &InTheHall) {
    let landing = STILL * 1.04;
    picture(parent, at(0.0, 0.0, landing.x, landing.y), art.hall.clone());
    let sign = centred(at(1904.0, 92.0, 630.0, 200.0));
    parent
        .spawn((sign, Pickable::IGNORE))
        .with_children(|sign| {
            sign.spawn((
                Text::new("The Side Pot"),
                TextLayout::no_wrap(),
                TextFont::from_font_size(96.0)
                    .with_font(art.sansita.clone())
                    .with_font_weight(FontWeight::EXTRA_BOLD),
                TextColor(Color::srgb_u8(0xff, 0xe4, 0xa8)),
                TextShadow {
                    offset: Vec2::new(0.0, 4.0),
                    color: Color::srgb_u8(0x2d, 0x16, 0x11),
                },
                Pickable::IGNORE,
            ));
        });
    let label = at(2812.0, 40.0, 232.0, 70.0);
    button(parent, Piece::BlueTag, label, 30.0, "Not tonight")
        .insert(pressed("not tonight", Press::NotTonight));
    let cannot_tell;
    let [title, why] = match hall.door() {
        Door::Open => {
            sheet(parent, art, table, hall);
            sit_down(parent, hall);
            return;
        }
        Door::AlreadyOn => say::ALREADY_ON,
        Door::CannotTell(why) => {
            cannot_tell = say::cannot_tell_if_one_is_on(why);
            ["No evening can begin here", &cannot_tell]
        }
    };
    no_evening(parent, title, why);
}

// ---- The door ----

fn sit_down(parent: &mut Parent, hall: &InTheHall) {
    let on_the_way = hall
        .members()
        .filter(|(_, _, arrival)| *arrival != Arrival::Here);
    let names: Vec<String> = on_the_way
        .map(|(_, member, _)| member.introduction.name().to_owned())
        .collect();
    let (piece, note) = match hall.introduction() {
        Ok(_) => (Piece::WideCoral, say::first_hand_waits(&names)),
        // The page says it in full, unless it has something else to tell.
        Err(why) => (Piece::ClosedButton, say::not_yet(&why).to_owned()),
    };
    let press = pressed("sit down", Press::SitDown);
    let node = at(1980.0, 1516.0, 660.0, 152.0);
    large(parent, piece, (node, 58.0), ("Sit down", &note), press);
}

// ---- The sheet ----

fn paper(parent: &mut Parent, height: f32, title: &str) {
    let (x, y, width, _) = SHEET;
    let board = Node {
        // Its painted corners are as round as this.
        border_radius: BorderRadius::all(px(40)),
        ..at(x, y, width, height)
    };
    parent
        .spawn((board, painted(Piece::Sheet)))
        .insert(Control("hall sheet"))
        .insert(BoxShadow(vec![shadow(
            20.0,
            35.0,
            Color::BLACK.with_alpha(0.5),
        )]));
    words(parent, TITLE, 170.0, set(30.0, 900, GOLD), "TONIGHT");
    words(
        parent,
        TITLE - 2.0,
        207.0,
        heading(66.0, WHITE, title),
        title,
    );
}

/// The sheet of a window in which no evening can begin.
fn no_evening(parent: &mut Parent, title: &str, why: &str) {
    paper(parent, 460.0, title);
    let place = Node {
        height: Val::Auto,
        ..at(TITLE, ROWS.1, 1670.0, 0.0)
    };
    text(parent, place, set(42.0, 600, WHITE).line(60.0), why);
}

fn sheet(parent: &mut Parent, art: &Art, table: &Table, hall: &InTheHall) {
    let come: Vec<Arrival> = hall.members().map(|(_, _, arrival)| arrival).collect();
    paper(parent, SHEET.3, &say::who_is_here(&come));
    rule(parent, at(PAGE, ROWS.1, 3.0, 1199.0));
    row(parent, 0, Page::Yours, hall.page, |row| {
        let name = hall.draft().name.trim();
        tile(row, GOLD, |tile| {
            if let Some(letter) = name.chars().next() {
                let letter = letter.to_string();
                placed(tile, heading(96.0, NAVY, &letter), letter);
            }
        });
        name_in_the_row(row, "You");
        words(
            row,
            IN_THE_ROW,
            102.0,
            set(30.0, 700, LILAC),
            "your introduction",
        );
    });
    for (index, (seat, member, arrival)) in hall.members().enumerate() {
        let page = Page::Of(seat, hall.tonight(seat));
        row(parent, index + 1, page, hall.page, |row| {
            tile(row, BEHIND_A_FACE, |tile| {
                // They are dimmed while they are not here.
                let here = !matches!(arrival, Arrival::OnTheWay | Arrival::UnableToCome(_));
                let shows = if here { 1.0 } else { 0.55 };
                face(
                    tile,
                    portraits::portrait(table, art, seat),
                    (-39.0, -26.0, 215.0),
                    shows,
                );
            });
            name_in_the_row(row, member.introduction.name());
            state(row, (IN_THE_ROW, 103.0), &arrival);
        });
    }
    match hall.page {
        Page::Yours => your_page(parent, hall),
        Page::Of(seat, open) => page_of(parent, art, table, hall, (seat, open)),
    }
    let leaves = set(28.0, 900, PALE_BLUE);
    words(parent, ROWS.0, 1145.0, leaves, "WHAT LEAVES THIS COMPUTER");
    let line = LongText::Leaves.line();
    let shows = (ROWS.0, 1186.0, 526.0, 9.0 * line);
    let bar = (ROWS.0 + ROWS.2 - 16.0, 1186.0, 12.0, 9.0 * line);
    scrolling::column(parent, table, LongText::Leaves, shows, bar, |column| {
        let set = set(29.0, 600, WHITE).line(line);
        text(column, whole(), set, &hall.notice.leaves);
    });
}

/// A thin line that parts two things on the sheet.
fn rule(parent: &mut Parent, node: Node) {
    parent.spawn((node, BackgroundColor(RULE), Pickable::IGNORE));
}

/// The row that opens a page. It has a gold line while a page of its seat is open, whoever of that
/// seat it is.
fn row(
    parent: &mut Parent,
    index: usize,
    page: Page,
    opened: Page,
    fill: impl FnOnce(&mut Parent),
) {
    let (x, y, width, height) = ROWS;
    let y = y + ROW_TO_ROW * index as f32;
    let piece = match page.seat() == opened.seat() {
        true => Piece::GoldRow,
        false => Piece::Row,
    };
    let name = match page {
        Page::Yours => "your page",
        Page::Of(Seat::B, _) => "first page",
        Page::Of(Seat::C, _) => "second page",
        Page::Of(..) => "third page",
    };
    parent
        .spawn((at(x, y, width, height), painted(piece)))
        .insert(pressed(name, Press::Open(page)))
        .with_children(fill);
}

/// Where the words in a row begin, right of the face.
const IN_THE_ROW: f32 = 191.0;

fn name_in_the_row(row: &mut Parent, name: &str) {
    let set = heading(52.0, WHITE, name);
    fitted_words(row, IN_THE_ROW, 28.0, 326.0, set, name);
}

/// The square with a face or a letter.
fn tile(row: &mut Parent, colour: Color, fill: impl FnOnce(&mut Parent)) {
    let tile = Node {
        overflow: Overflow::clip(),
        ..centred(at(25.0, 26.0, 138.0, 138.0))
    };
    row.spawn(shape(tile, 14.0, colour, 0.0, Color::NONE))
        .insert(Control("face tile"))
        .with_children(fill);
}

/// A member's face, of which so much shows, 1 being the whole of it.
fn face(
    parent: &mut Parent,
    portrait: Option<Worn>,
    (left, top, width): (f32, f32, f32),
    shows: f32,
) {
    let Some(portrait) = portrait else {
        return;
    };
    parent.spawn((
        portrait.place_earlier(left, top, width),
        ImageNode::new(portrait.image).with_color(WHITE.with_alpha(shows)),
        Pickable::IGNORE,
    ));
}

/// The label that says how far a member has come.
fn state(parent: &mut Parent, place: (f32, f32), arrival: &Arrival) {
    let Some(text) = say::arrival(arrival) else {
        return;
    };
    let piece = match arrival {
        Arrival::UnableToCome(_) => Piece::BlueTag,
        Arrival::OnTheWay => Piece::PlumTag,
        _ => Piece::GreenTag,
    };
    mark(parent, piece, place, &text.to_uppercase());
}

// ---- The owner's page ----

fn your_page(parent: &mut Parent, hall: &InTheHall) {
    let draft = hall.draft();
    let (x, width) = ON_THE_PAGE;
    let long = |words: &str| words.chars().count();
    title_of_a_field(parent, writing::NAME.1 - 48.0, "YOUR NAME");
    let name = long(draft.name.trim());
    against(parent, writing::NAME.1 - 48.0, name, LONGEST_NAME);
    title_of_a_field(parent, writing::WORDS.1 - 48.0, "YOUR INTRODUCTION");
    let y = writing::WORDS.1 - 48.0;
    against(parent, y, long(&draft.words), LONGEST_INTRODUCTION);
    // The paper behind the two fields.
    for (x, y, width, height) in [writing::NAME, writing::WORDS] {
        parent.spawn((at(x, y, width, height), painted_at(Piece::Paper, 0.5)));
    }
    let foot = |lines: f32| Node {
        height: Val::Auto,
        ..at(x, 1530.0 - 38.0 * lines, width, 0.0)
    };
    let small = |colour| set(27.0, 700, colour).line(38.0);
    if let Some(wrong) = hall.wrong() {
        text(parent, foot(3.0), small(GOLD), &wrong);
        return;
    }
    if let Err(why) = hall.introduction() {
        text(parent, foot(3.0), small(GOLD), &say::cannot_sit_down(&why));
    }
    let hint = "Write how you look, and what the others would know of you, or leave it empty.\n\
                They get your name and exactly these words when you sit down.";
    text(parent, foot(2.0), small(QUIET), hint);
}

fn title_of_a_field(parent: &mut Parent, y: f32, text: &str) {
    words(parent, ON_THE_PAGE.0, y, set(28.0, 900, GOLD), text);
}

/// How long something is against the most that it may be, at the right end of its heading.
fn against(parent: &mut Parent, y: f32, characters: usize, most: usize) {
    let (x, width) = ON_THE_PAGE;
    let ink = if characters > most { GOLD } else { QUIET };
    let set = set(28.0, 700, ink);
    let node = Node {
        justify_content: JustifyContent::End,
        ..at(x, y, width, set.line)
    };
    parent
        .spawn((node, Pickable::IGNORE))
        .with_children(|line| placed(line, set, say::length(characters, most)));
}

// ---- A seat's page ----

/// Where the row of faces, the line under it and the button begin, and how wide they are.
const WIDE: (f32, f32) = (PAGE + 42.0, 1068.0);

/// The faces: their width and height, and the way from one to the next, which is also how far a notch
/// of the wheel moves the row.
const FACE: f32 = 144.0;
const FACE_TO_FACE: f32 = LongText::Faces.line();
/// So many fit. A longer row scrolls.
const FACES: usize = 6;
/// How wide the words under a face may be.
const CAPTION: f32 = 172.0;

/// The names of the faces, for a test.
const NAMED: [&str; 7] = [
    "first face",
    "second face",
    "third face",
    "fourth face",
    "fifth face",
    "sixth face",
    "seventh face",
];

/// Where the row of faces, scrolled to `place`, comes to for this one to show whole, counted from 0.
/// It stays where it is if that one does already.
pub fn in_sight(face: usize, place: f32) -> f32 {
    let left = face as f32 * FACE_TO_FACE;
    place.max(left + FACE - WIDE.1).min(left)
}

/// The page of a seat, direction AA of `art/rounds/04-lineup`: everybody who takes it, and below them
/// the one whose page is open.
fn page_of(parent: &mut Parent, art: &Art, table: &Table, hall: &InTheHall, (seat, open): Who) {
    let (x, width) = WIDE;
    let place = say::place(seat).to_uppercase();
    words(parent, x, 330.0, set(28.0, 900, PALE_BLUE), place);
    faces(parent, art, table, hall, (seat, open));

    let there = hall.everybody(seat);
    let (member, comes) = (&there[open], hall.tonight(seat));
    let portrait = Node {
        overflow: Overflow::clip(),
        ..at(x, 642.0, 330.0, 314.0)
    };
    parent
        .spawn(shape(portrait, 20.0, BEHIND_A_FACE, 0.0, Color::NONE))
        .insert(Control("portrait"))
        .with_children(|frame| {
            let place = (-61.0, -30.0, 453.0);
            face(frame, portraits::at_ease(art, seat, member), place, 1.0);
        });
    let right = x + 374.0;
    let wide = x + width - right;
    words(parent, right, 648.0, set(28.0, 900, GOLD), "INTRODUCTION");
    let name = member.introduction.name();
    fitted_words(
        parent,
        right - 4.0,
        680.0,
        wide,
        heading(92.0, WHITE, name),
        name,
    );
    let facts = Node {
        height: Val::Auto,
        ..at(right, 824.0, wide, 0.0)
    };
    let pale = set(34.0, 700, PALE_BLUE).line(50.0);
    let sits = say::sits(seat, open == comes);
    text(
        parent,
        facts,
        pale,
        &format!("{sits}\n{}", member.played_by),
    );

    // What stands at the foot of the page takes some of the introduction's lines.
    let lines = if open != comes {
        ask_button(parent, (seat, open), name, there[comes].introduction.name());
        7.0
    } else if let Arrival::UnableToCome(absence) = hall.arrival(seat) {
        cannot_come(parent, table, seat, name, &absence);
        4.0
    } else {
        9.0
    };
    let which = LongText::Introduction;
    let (x, width) = ON_THE_PAGE;
    let shows = (x, 990.0, width - 36.0, lines * which.line());
    let bar = (x + width - 12.0, 994.0, 12.0, lines * which.line() - 8.0);
    scrolling::column(parent, table, which, shows, bar, |column| {
        let set = set(40.0, 600, WHITE).line(which.line());
        text(column, whole(), set, member.introduction.words());
    });
}

/// Everybody who takes a seat, in their order, over a thin line. A row that is too long for its place
/// has its scrollbar there.
fn faces(parent: &mut Parent, art: &Art, table: &Table, hall: &InTheHall, (seat, open): Who) {
    let there = hall.everybody(seat);
    let row = |row: &mut Parent| {
        for (index, member) in there.iter().enumerate() {
            let picture = portraits::at_ease(art, seat, member);
            let name = member.introduction.name();
            let states = (index == open, index == hall.tonight(seat));
            face_in_the_row(row, (seat, index), picture, name, states);
        }
    };
    let (x, width) = WIDE;
    let (y, height) = (380.0, 224.0);
    if there.len() > FACES {
        let bar = (x, 609.0, width, 12.0);
        let shows = (x, y, width, height);
        scrolling::column(parent, table, LongText::Faces, shows, bar, row);
        return;
    }
    let place = Node {
        flex_direction: FlexDirection::Row,
        ..at(x, y, width, height)
    };
    parent.spawn((place, Pickable::IGNORE)).with_children(row);
    rule(parent, at(x, 614.0, width, 3.0));
}

/// One of them, who opens their page: their face, in a gold frame while it is `open`, their name and
/// whether they come `tonight`.
fn face_in_the_row(
    row: &mut Parent,
    (seat, index): Who,
    portrait: Option<Worn>,
    name: &str,
    (open, tonight): (bool, bool),
) {
    let gap = if index == 0 { 0.0 } else { FACE_TO_FACE - FACE };
    let whole = Node {
        width: px(FACE),
        height: px(224.0),
        margin: UiRect::left(px(gap)),
        flex_shrink: 0.0,
        ..default()
    };
    let named = NAMED.get(index).copied().unwrap_or("a later face");
    row.spawn(whole)
        .insert(pressed(named, Press::Open(Page::Of(seat, index))))
        .with_children(|one| {
            let tile = Node {
                overflow: Overflow::clip(),
                ..at(0.0, 0.0, FACE, FACE)
            };
            // Places inside the frame count from its inner corner.
            let line = if open { 6.0 } else { 0.0 };
            one.spawn(shape(tile, 14.0, BEHIND_A_FACE, line, GOLD))
                .insert(Control("face tile"))
                .with_children(|tile| {
                    let place = (-40.0 - line, -27.0 - line, 225.0);
                    face(tile, portrait, place, 1.0);
                });
            let (type_, name) = caption(name);
            words(one, 2.0, 150.0, type_, name);
            if tonight {
                words(one, 2.0, 186.0, set(28.0, 900, GOLD), "tonight");
            }
        });
}

/// A name as it stands under a face, on one line while that leaves it large enough to read. A longer
/// one has two, divided at the space that leaves the longer of them shortest, or in the middle of the
/// name where no space makes both fit. Only the widest letters of all make it smaller than that.
fn caption(name: &str) -> (Type, String) {
    let small = set(20.0, 800, WHITE).line(21.0);
    let fits = |line: &str| small.fitted_to(CAPTION, line).size == small.size;
    if fits(name) {
        let one_line = set(30.0, 800, WHITE).fitted_to(CAPTION, name);
        return (one_line, name.to_owned());
    }
    let long = |line: &str| line.chars().count();
    let halves = name.match_indices(' ').map(|(at, _)| name.split_at(at));
    let halves = halves.map(|(first, second)| (first, second.trim_start()));
    let halves = halves.filter(|(first, second)| fits(first) && fits(second));
    let halves = halves.min_by_key(|(first, second)| long(first).max(long(second)));
    let two_lines = halves.map_or_else(
        || {
            let middle = long(name) / 2;
            let first: String = name.chars().take(middle).collect();
            let second: String = name.chars().skip(middle).collect();
            format!("{first}-\n{second}")
        },
        |(first, second)| format!("{first}\n{second}"),
    );
    let size = |line: &str| small.fitted_to(CAPTION, line).size;
    let size = two_lines.lines().map(size).fold(small.size, f32::min);
    (Type { size, ..small }, two_lines)
}

/// The way to have this member come tonight, and what becomes of whoever would have.
fn ask_button(parent: &mut Parent, (seat, member): Who, asked: &str, instead_of: &str) {
    let (x, width) = WIDE;
    let button = Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        // The painted button is thicker below.
        padding: UiRect {
            left: px(38),
            right: px(46),
            bottom: px(6),
            ..default()
        },
        ..at(x, 1424.0, width, 96.0)
    };
    let (ask, other) = (say::ask_tonight(asked), say::another_evening(instead_of));
    // Two long names are set smaller, and the button's own words are always the larger.
    let title = set(40.0, 900, NAVY).fitted_name(560.0, &ask);
    let room = width - 108.0 - title.width_of_name(&ask);
    let note = set(30.0, 700, NAVY).fitted(room, &other);
    parent
        .spawn((button, painted_at(Piece::WideCream, 0.4)))
        .insert(pressed("ask tonight", Press::AskInstead(seat, member)))
        .with_children(|button| {
            placed(button, title, ask);
            if note.size >= 20.0 {
                placed(button, note, other);
            } else {
                let two_lines = Node {
                    max_width: px(room),
                    ..default()
                };
                let note = set(28.0, 700, NAVY)
                    .line(34.0)
                    .fitted_words_to(room, &other);
                text(button, two_lines, note, &other);
            }
        });
}

/// Why a member is unable to come and what the owner can do, with the way to call them again.
fn cannot_come(parent: &mut Parent, table: &Table, seat: Seat, name: &str, absence: &Absence) {
    let (x, width) = ON_THE_PAGE;
    let foot = at(x - 12.0, 1240.0, width + 24.0, 280.0);
    parent
        .spawn((foot, painted_at(Piece::Sheet, 0.4)))
        .with_children(|foot| {
            let line = LongText::Absence.line();
            let shows = (36.0, 30.0, 668.0, 5.0 * line);
            let bar = (716.0, 34.0, 12.0, 5.0 * line - 8.0);
            let why = say::cannot_come(name, absence);
            scrolling::column(foot, table, LongText::Absence, shows, bar, |column| {
                let set = set(32.0, 600, WHITE).line(line);
                text(column, whole(), set, &why);
            });
            let again = at(760.0, 90.0, 286.0, 100.0);
            button(foot, Piece::CreamButton, again, 38.0, "Call again")
                .insert(pressed("call again", Press::CallAgain(seat)));
        });
}
