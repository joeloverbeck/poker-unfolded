//! The landing of `art/rounds/05-overhaul`. The sheet of direction M of `art/rounds/02-evening`
//! stands to the left of the door. What the owner writes stands in the two fields of
//! [`writing`](crate::writing), over the boxes that are drawn here.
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
use running_evening::{
    Absence, Arrival, LONGEST_INTRODUCTION, LONGEST_NAME, NotAnIntroduction, Who,
};

use crate::art::{
    self, Art, CORAL, CORAL_WORDS, DEEP_NAVY, FOLDED, GOLD, LILAC, MINT, NAVY, WHITE,
};
use crate::named::Control;
use crate::paint::{
    CORAL_BUTTON, Look, Parent, STILL, Type, at, centred, large, picture, placed, set, shadow,
    shape, text, words,
};
use crate::play::{Press, Table, pressed};
use crate::portraits::{self, Worn};
use crate::scrolling::{self, LongText, whole};
use crate::tonight::{Door, InTheHall, Page};
use crate::writing;

/// The sheet, and the page that is open in it.
const SHEET: (f32, f32, f32, f32) = (38.0, 123.0, 1862.0, 1482.0);
const PAGE: (f32, f32, f32, f32) = (SHEET.0 + 641.0, 314.0, 1164.0, 1234.0);

/// The rows: their left edge, the top of the first, their width and height, and the way from one to
/// the next. The one whose page is open reaches into that page.
const ROWS: (f32, f32, f32, f32) = (SHEET.0 + 57.0, PAGE.1, 540.0, 182.0);
const ROW_TO_ROW: f32 = 200.0;
const OPEN_ROW: f32 = 588.0;

/// What stands on a page: its left edge and its width. A scrollbar takes the last of it.
const ON_THE_PAGE: (f32, f32) = (PAGE.0 + 52.0, 1062.0);

/// The two fields outlive the sheet's redraws, but move with the owner's page.
pub const FIELD_LEFT: f32 = PAGE.0 + 40.0;

/// What is said by the way.
pub const QUIET: Color = Color::srgb_u8(0xa7, 0x9f, 0xc4);
/// Somebody is here.
pub const HERE: Color = Color::srgb_u8(0x17, 0x99, 0x5a);
/// What lies behind a face.
const PLUM: Color = Color::srgb_u8(0x6b, 0x3f, 0x5c);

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
    let pill = centred(at(2812.0, 40.0, 232.0, 70.0));
    parent
        .spawn(shape(pill, 35.0, NAVY, 3.0, WHITE))
        .insert(pressed("not tonight", Press::NotTonight))
        .with_children(|pill| placed(pill, set(30.0, 800, WHITE), "Not tonight"));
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
    let (look, note) = match hall.introduction() {
        Ok(_) => (CORAL_BUTTON, say::first_hand_waits(&names)),
        Err(why) => {
            // The page says it in full, unless it has something else to tell.
            let look = Look {
                fill: art::mixed(NAVY, WHITE, 0.16),
                line: art::mixed(NAVY, WHITE, 0.4),
                title: LILAC,
                note: LILAC,
                glows: false,
            };
            (look, say::not_yet(&why).to_owned())
        }
    };
    let press = pressed("sit down", Press::SitDown);
    let node = at(1980.0, 1516.0, 660.0, 152.0);
    large(parent, node, 54.0, &look, "Sit down", &note, press);
}

// ---- The sheet ----

fn paper(parent: &mut Parent, height: f32, title: &str) {
    let (x, y, width, _) = SHEET;
    parent.spawn((
        shape(at(x, y, width, height), 40.0, NAVY, 3.0, WHITE),
        Control("hall sheet"),
        BoxShadow(vec![shadow(20.0, 35.0, Color::BLACK.with_alpha(0.5))]),
    ));
    words(parent, ROWS.0, 160.0, set(30.0, 900, GOLD), "TONIGHT");
    words(parent, ROWS.0 - 2.0, 198.0, set(66.0, 900, WHITE), title);
}

/// The sheet of a window in which no evening can begin.
fn no_evening(parent: &mut Parent, title: &str, why: &str) {
    paper(parent, 460.0, title);
    let place = Node {
        height: Val::Auto,
        ..at(ROWS.0, ROWS.1, 1740.0, 0.0)
    };
    text(parent, place, set(42.0, 600, WHITE).line(60.0), why);
}

fn sheet(parent: &mut Parent, art: &Art, table: &Table, hall: &InTheHall) {
    let come: Vec<Arrival> = hall.members().map(|(_, _, arrival)| arrival).collect();
    paper(parent, SHEET.3, &say::who_is_here(&come));
    open_page(parent, hall.page);
    row(parent, 0, Page::Yours, hall.page, |row, open| {
        let name = hall.draft().name.trim();
        tile(row, GOLD, |tile| {
            if let Some(letter) = name.chars().next() {
                placed(tile, set(96.0, 900, NAVY), letter);
            }
        });
        words(row, 190.0, 22.0, set(50.0, 900, WHITE), "You");
        let ink = if open { GOLD } else { LILAC };
        words(row, 190.0, 94.0, set(32.0, 700, ink), "your introduction");
    });
    for (index, (seat, member, arrival)) in hall.members().enumerate() {
        let page = Page::Of(seat, hall.tonight(seat));
        row(parent, index + 1, page, hall.page, |row, _| {
            tile(row, PLUM, |tile| {
                // They are dimmed while they are not here.
                let here = !matches!(arrival, Arrival::OnTheWay | Arrival::UnableToCome(_));
                let shows = if here { 1.0 } else { 0.55 };
                face(
                    tile,
                    portraits::portrait(table, art, seat),
                    (-42.0, -28.0, 234.0),
                    shows,
                );
            });
            let name = member.introduction.name();
            let set = set(50.0, 900, WHITE).fitted_name(330.0, name);
            words(row, 190.0, 22.0, set, name);
            state(row, 190.0, 96.0, &arrival);
        });
    }
    match hall.page {
        Page::Yours => your_page(parent, hall),
        Page::Of(seat, open) => page_of(parent, art, table, hall, (seat, open)),
    }
    let heading = set(28.0, 900, MINT);
    words(parent, ROWS.0, 1140.0, heading, "WHAT LEAVES THIS COMPUTER");
    let line = LongText::Leaves.line();
    let shows = (ROWS.0, 1184.0, 530.0, 9.0 * line);
    let bar = (ROWS.0 + ROWS.2 + 12.0, 1184.0, 12.0, 9.0 * line);
    scrolling::column(parent, table, LongText::Leaves, shows, bar, |column| {
        let set = set(30.0, 600, WHITE).line(line);
        text(column, whole(), set, &hall.notice.leaves);
    });
}

/// The page's box. Its corner is square where the first row reaches into it.
fn open_page(parent: &mut Parent, page: Page) {
    let (x, y, width, height) = PAGE;
    let round = BorderRadius::all(px(30));
    let round = match page {
        Page::Yours => BorderRadius {
            top_left: default(),
            ..round
        },
        Page::Of(..) => round,
    };
    let node = Node {
        border: UiRect::all(px(4)),
        border_radius: round,
        ..at(x, y, width, height)
    };
    parent.spawn((
        node,
        BackgroundColor(DEEP_NAVY),
        BorderColor::all(GOLD),
        Pickable::IGNORE,
    ));
}

/// The row that opens a page. It runs into the page of its seat without a line between them, whoever
/// of that seat it is open at.
fn row(
    parent: &mut Parent,
    index: usize,
    page: Page,
    opened: Page,
    fill: impl FnOnce(&mut Parent, bool),
) {
    let (x, y, width, height) = ROWS;
    let y = y + ROW_TO_ROW * index as f32;
    let open = page.seat() == opened.seat();
    let round = BorderRadius::all(px(26));
    let (node, colour) = match open {
        true => {
            let node = Node {
                border: UiRect {
                    right: px(0),
                    ..UiRect::all(px(4))
                },
                border_radius: BorderRadius {
                    top_right: default(),
                    bottom_right: default(),
                    ..round
                },
                ..at(x, y, OPEN_ROW, height)
            };
            (node, DEEP_NAVY)
        }
        false => {
            let node = Node {
                border_radius: round,
                ..at(x, y, width, height)
            };
            (node, art::mixed(NAVY, WHITE, 0.08))
        }
    };
    let name = match page {
        Page::Yours => "your page",
        Page::Of(Seat::B, _) => "first page",
        Page::Of(Seat::C, _) => "second page",
        Page::Of(..) => "third page",
    };
    parent
        .spawn((node, BackgroundColor(colour), BorderColor::all(GOLD)))
        .insert(pressed(name, Press::Open(page)))
        .with_children(|row| {
            // Places inside the row count from its corner, whether or not it has a line.
            let line = if open { 4.0 } else { 0.0 };
            let inside = at(-line, -line, width, height);
            row.spawn((inside, Pickable::IGNORE))
                .with_children(|row| fill(row, open));
        });
}

/// The square with a face or a letter.
fn tile(row: &mut Parent, colour: Color, fill: impl FnOnce(&mut Parent)) {
    let tile = Node {
        overflow: Overflow::clip(),
        ..centred(at(16.0, 16.0, 150.0, 150.0))
    };
    row.spawn(shape(tile, 20.0, colour, 0.0, Color::NONE))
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

/// How far a member has come, in a pill.
fn state(parent: &mut Parent, x: f32, y: f32, arrival: &Arrival) {
    let Some(text) = say::arrival(arrival) else {
        return;
    };
    let fill = match arrival {
        Arrival::UnableToCome(_) => CORAL,
        Arrival::OnTheWay => FOLDED,
        _ => HERE,
    };
    let pill = Node {
        width: Val::Auto,
        padding: UiRect::horizontal(px(26)),
        ..centred(at(x, y, 0.0, 58.0))
    };
    parent
        .spawn(shape(pill, 29.0, fill, 4.0, NAVY))
        .with_children(|pill| placed(pill, set(28.0, 900, WHITE), text.to_uppercase()));
}

// ---- The owner's page ----

fn your_page(parent: &mut Parent, hall: &InTheHall) {
    let draft = hall.draft();
    let (x, width) = ON_THE_PAGE;
    let long = |words: &str| words.chars().count();
    heading(parent, writing::NAME.1 - 48.0, "YOUR NAME");
    let name = long(draft.name.trim());
    against(parent, writing::NAME.1 - 48.0, name, LONGEST_NAME);
    heading(parent, writing::WORDS.1 - 48.0, "YOUR INTRODUCTION");
    let y = writing::WORDS.1 - 48.0;
    against(parent, y, long(&draft.words), LONGEST_INTRODUCTION);
    // The boxes behind the two fields.
    for (x, y, width, height) in [writing::NAME, writing::WORDS] {
        let line = art::over(DEEP_NAVY, WHITE, 0.2);
        parent.spawn(shape(at(x, y, width, height), 20.0, NAVY, 2.0, line));
    }
    let foot = |lines: f32| Node {
        height: Val::Auto,
        ..at(x, 1530.0 - 38.0 * lines, width, 0.0)
    };
    let small = |colour| set(27.0, 700, colour).line(38.0);
    if let Some(wrong) = hall.wrong() {
        text(parent, foot(3.0), small(CORAL_WORDS), &wrong);
        return;
    }
    if let Err(why) = hall.introduction() {
        // It says what is missing before anything has gone wrong.
        let ink = match why {
            NotAnIntroduction::NoName => GOLD,
            _ => CORAL_WORDS,
        };
        text(parent, foot(3.0), small(ink), &say::cannot_sit_down(&why));
    }
    let hint = "Write how you look, and what the others would know of you, or leave it empty.\n\
                They get your name and exactly these words when you sit down.";
    text(parent, foot(2.0), small(QUIET), hint);
}

fn heading(parent: &mut Parent, y: f32, text: &str) {
    words(parent, ON_THE_PAGE.0, y, set(28.0, 900, GOLD), text);
}

/// How long something is against the most that it may be, at the right end of its heading.
fn against(parent: &mut Parent, y: f32, characters: usize, most: usize) {
    let (x, width) = ON_THE_PAGE;
    let ink = if characters > most {
        CORAL_WORDS
    } else {
        QUIET
    };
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
const WIDE: (f32, f32) = (PAGE.0 + 48.0, 1068.0);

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
    words(parent, x, 334.0, set(28.0, 900, MINT), place);
    faces(parent, art, table, hall, (seat, open));

    let there = hall.everybody(seat);
    let (member, comes) = (&there[open], hall.tonight(seat));
    let portrait = Node {
        overflow: Overflow::clip(),
        ..at(x, 642.0, 330.0, 314.0)
    };
    parent
        .spawn(shape(portrait, 28.0, PLUM, 0.0, Color::NONE))
        .insert(Control("portrait"))
        .with_children(|frame| {
            let place = (-61.0, -30.0, 453.0);
            face(frame, portraits::at_ease(art, seat, member), place, 1.0);
        });
    let right = x + 374.0;
    let wide = x + width - right;
    words(parent, right, 648.0, set(28.0, 900, GOLD), "INTRODUCTION");
    let name = member.introduction.name();
    let large = set(92.0, 900, WHITE);
    // Its baseline stays where it is when it is set smaller. The letters lie in the middle of the
    // line's height, and reach up from the baseline by two thirds of their size more than down.
    let fitted = large.fitted_name(wide, name);
    let lower = (large.size - fitted.size) / 3.0;
    words(parent, right - 4.0, 678.0 + lower, fitted, name);
    let facts = Node {
        height: Val::Auto,
        ..at(right, 824.0, wide, 0.0)
    };
    let mint = set(34.0, 700, MINT).line(50.0);
    let sits = say::sits(seat, open == comes);
    text(
        parent,
        facts,
        mint,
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
    let line = art::over(DEEP_NAVY, WHITE, 0.2);
    parent.spawn((
        at(x, 614.0, width, 3.0),
        BackgroundColor(line),
        Pickable::IGNORE,
    ));
}

/// One of them, who opens their page: their face, in a white frame while it is `open`, their name and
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
            one.spawn(shape(tile, 20.0, PLUM, line, WHITE))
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
/// name where no space makes both fit.
fn caption(name: &str) -> (Type, String) {
    let small = set(20.0, 800, WHITE).line(21.0);
    let fits = |line: &str| small.fitted_name(CAPTION, line).size == small.size;
    if fits(name) {
        let one_line = set(30.0, 800, WHITE).fitted_name(CAPTION, name);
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
    (small, two_lines)
}

/// The way to have this member come tonight, and what becomes of whoever would have.
fn ask_button(parent: &mut Parent, (seat, member): Who, asked: &str, instead_of: &str) {
    let (x, width) = WIDE;
    let button = Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        padding: UiRect {
            left: px(34),
            right: px(46),
            ..default()
        },
        ..at(x, 1424.0, width, 96.0)
    };
    let (ask, other) = (say::ask_tonight(asked), say::another_evening(instead_of));
    // Two long names are set smaller, and the button's own words are always the larger.
    let title = set(40.0, 900, NAVY).fitted_name(560.0, &ask);
    let room = width - 104.0 - title.width_of_name(&ask);
    let note = set(30.0, 700, FOLDED).fitted(room, &other);
    parent
        .spawn(shape(button, 24.0, WHITE, 0.0, Color::NONE))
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
                let note = set(28.0, 700, FOLDED).line(34.0);
                text(button, two_lines, note, &other);
            }
        });
}

/// Why a member is unable to come and what the owner can do, with the way to call them again.
fn cannot_come(parent: &mut Parent, table: &Table, seat: Seat, name: &str, absence: &Absence) {
    let (x, width) = ON_THE_PAGE;
    let foot = at(x - 12.0, 1240.0, width + 24.0, 280.0);
    parent
        .spawn(shape(foot, 28.0, NAVY, 3.0, CORAL))
        .with_children(|foot| {
            let line = LongText::Absence.line();
            let shows = (28.0, 24.0, 676.0, 5.0 * line);
            let bar = (716.0, 28.0, 12.0, 5.0 * line - 8.0);
            let why = say::cannot_come(name, absence);
            scrolling::column(foot, table, LongText::Absence, shows, bar, |column| {
                let set = set(32.0, 600, WHITE).line(line);
                text(column, whole(), set, &why);
            });
            let button = centred(at(760.0, 88.0, 290.0, 96.0));
            foot.spawn(shape(button, 30.0, WHITE, 4.0, NAVY))
                .insert(pressed("call again", Press::CallAgain(seat)))
                .with_children(|button| placed(button, set(38.0, 900, NAVY), "Call again"));
        });
}
