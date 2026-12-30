//! The pictures that a member brings along, one for each of their faces, and where each is on show.
//!
//! Issue #96 says when a face is worn. `running-evening` decides that and tests it for every case.
//! Here it is the picture that counts. Test pictures are tiny in-memory PNGs (and a WebP) whose
//! pixel dimensions distinguish every face and match the painted 1200 × 1502 proportions.

use std::sync::OnceLock;

use bevy::prelude::{Rect, UVec2, Vec2};
use running_evening::{Asks, Expression, Line, To};

use super::in_the_hall::{a_folder, at_once, tonight};
use super::*;
use crate::answers::Says;
use crate::portraits::{Portrait, Portraits, Reach};
use crate::tonight::{Page, Tonight};

// Exact 1200 × 1502 proportions (`600 × 751` and `1200 × 1502`) for normal faces that assert exact
// layout boxes, plus smaller distinct sizes for faces checked via `wears()`.
const AT_EASE: UVec2 = UVec2::new(600, 751);
const SLY: UVec2 = UVec2::new(1200, 1502);
const EXAMINING: UVec2 = UVec2::new(240, 300);
const THINKING: UVec2 = UVec2::new(160, 200);
const DOZED_OFF: UVec2 = UVec2::new(200, 250);

const WIDE_RIGHT: UVec2 = UVec2::new(1349, 1502);
const WIDE_LEFT: UVec2 = UVec2::new(1502, 1502);
const ANOTHER_WIDE: UVec2 = UVec2::new(1440, 1502);

/// A valid minimal RGBA PNG of `size` (all pixels transparent), cached for `'static` lifetime.
fn blank_png(cache: &'static OnceLock<Vec<u8>>, size: UVec2) -> &'static [u8] {
    cache
        .get_or_init(|| encode_rgba_png(size.x, size.y))
        .as_slice()
}

fn encode_rgba_png(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::from(*b"\x89PNG\r\n\x1a\n");
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    push_chunk(&mut out, *b"IHDR", &ihdr);

    // Uncompressed zlib stream (stored blocks of up to 65535 bytes) over filtered zero scanlines.
    let row_bytes = 1 + width as usize * 4;
    let raw_len = row_bytes * height as usize;
    let mut zlib = Vec::with_capacity(raw_len + raw_len / 65535 * 5 + 16);
    zlib.extend_from_slice(&[0x78, 0x01]);
    let mut remaining = raw_len;
    let (mut s1, mut s2) = (1u32, 0u32);
    while remaining > 0 {
        let block = remaining.min(65535);
        remaining -= block;
        zlib.push(u8::from(remaining == 0));
        let len = block as u16;
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.resize(zlib.len() + block, 0);
        // Adler-32 over `block` zero bytes: s1 unchanged, s2 += block * s1 (mod 65521).
        s2 = (s2 + (block as u32) * s1) % 65521;
        s1 %= 65521;
    }
    zlib.extend_from_slice(&((s2 << 16) | s1).to_be_bytes());
    push_chunk(&mut out, *b"IDAT", &zlib);
    push_chunk(&mut out, *b"IEND", &[]);
    out
}

fn push_chunk(out: &mut Vec<u8>, kind: [u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(&kind);
    out.extend_from_slice(data);
    let mut crc = 0xffff_ffff_u32;
    for &byte in kind.iter().chain(data) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}

fn at_ease_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, AT_EASE)
}

fn sly_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, SLY)
}

fn examining_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, EXAMINING)
}

fn thinking_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, THINKING)
}

fn dozed_off_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, DOZED_OFF)
}

fn wide_right_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, WIDE_RIGHT)
}

fn wide_left_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, WIDE_LEFT)
}

fn another_wide_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, ANOTHER_WIDE)
}

/// A picture for each face of somebody.
pub fn pictures() -> Portraits {
    Portraits {
        at_ease: Portrait::new(at_ease_png()),
        thinking: Portrait::new(thinking_png()),
        dozed_off: Portrait::new(dozed_off_png()),
        others: [
            (Expression::Sly, Portrait::new(sly_png())),
            (Expression::Examining, Portrait::new(examining_png())),
        ]
        .into(),
    }
}

/// The pictures of somebody, and the sizes of two of them.
pub struct Brought {
    pub portraits: Portraits,
    pub sizes: Sizes,
}

pub struct Sizes {
    pub at_ease: UVec2,
    pub sly: UVec2,
}

/// The pictures of two people who can take one seat.
pub fn pictures_of_two() -> [Brought; 2] {
    let others = Portraits {
        at_ease: Portrait::new(examining_png()),
        others: [(Expression::Sly, Portrait::new(dozed_off_png()))].into(),
        ..pictures()
    };
    let (at_ease, sly) = (EXAMINING, DOZED_OFF);
    [
        Brought {
            portraits: pictures(),
            sizes: Sizes {
                at_ease: AT_EASE,
                sly: SLY,
            },
        },
        Brought {
            portraits: others,
            sizes: Sizes { at_ease, sly },
        },
    ]
}

/// The same evening, to which all three members bring pictures along.
pub fn all_bring_pictures(underway: Underway) -> Underway {
    let brought = [Seat::B, Seat::C, Seat::D].map(|seat| (seat, pictures()));
    Underway {
        portraits: brought.into(),
        ..underway
    }
}

/// The same hall, to which everybody brings pictures along.
pub fn with_faces(mut tonight: Tonight) -> Tonight {
    for member in tonight.members.iter_mut().flatten() {
        member.portraits = Some(pictures());
    }
    tonight
}

/// The worked cards, where C brings pictures along and the others do not.
fn calla_brings_pictures(sends: Sends, says: Says) -> Played {
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let members = Answers::of(sends, |_| None).who_say(says);
    Played::evening(Underway {
        portraits: [(Seat::C, pictures())].into(),
        ..underway(table, staged_hand::cards(), members)
    })
}

/// With their call before the flop, and once the hand is over.
fn calla_is_sly(question: &Question) -> Option<Line> {
    let first = question.view.moment.position == 2;
    let says = question.seat == Seat::C && (first || question.asks == Asks::Speak);
    says.then(|| Line {
        to: To::Table,
        words: "Quiet tonight. And cold.".to_owned(),
        expression: Expression::Sly,
    })
}

/// "The right picture stands with a line, while somebody thinks", at the table and on the sheet,
/// where the row and the picture of the table each have one.
#[test]
fn the_picture_of_a_face_stands_with_its_line() {
    let mut hand = calla_brings_pictures(slowly, calla_is_sly);
    assert_eq!(hand.wears(Seat::C), [AT_EASE]);
    while hand.table().waits_for().is_none() {
        hand.until_due();
    }
    assert_eq!(hand.wears(Seat::C), [THINKING]);
    while !hand.on_show("balloon") {
        hand.until_due();
    }
    // "Quiet tonight. And cold." fits in one balloon, so Calla wears SLY until that balloon is
    // read, and returns to AT_EASE at once.
    assert_eq!(hand.wears(Seat::C), [SLY]);
    hand.read();
    assert_eq!(
        (hand.on_show("balloon"), hand.wears(Seat::C)),
        (false, vec![AT_EASE])
    );

    // Through a two-balloon line she keeps SLY across both balloons, and not a moment longer.
    let two_balloons: Says = |question| {
        let first = question.view.moment.position == 2;
        (question.seat == Seat::C && first).then(|| Line {
            to: To::Table,
            words: "Oh, that was unkind. I had such plans for those chips. A new coat. \
                    A small boat, perhaps. Deal again."
                .to_owned(),
            expression: Expression::Sly,
        })
    };
    let mut multi = calla_brings_pictures(slowly, two_balloons);
    while !multi.on_show("balloon") {
        multi.until_due();
    }
    assert_eq!(multi.wears(Seat::C), [SLY]);
    multi.read();
    assert_eq!(
        (multi.on_show("balloon"), multi.wears(Seat::C)),
        (true, vec![SLY])
    );
    multi.read();
    assert_eq!(
        (multi.on_show("balloon"), multi.wears(Seat::C)),
        (false, vec![AT_EASE])
    );

    hand.plays_up_to_the_sheet(calls);
    while hand.table().unread().is_none() {
        hand.until_due();
    }
    assert_eq!(hand.wears(Seat::C), [SLY, SLY]);
    hand.read();
    assert_eq!(hand.wears(Seat::C), [AT_EASE, AT_EASE]);
}

fn square(x: f32, y: f32, side: f32) -> Rect {
    Rect::new(x, y, x + side, y + side)
}

/// Issue #173: "A member without pictures of their own [...] gets a plain place without a face." Their
/// name stands where it always does, in the hall, at the table and on the sheet.
#[test]
fn whoever_brings_no_pictures_has_a_plain_place_with_their_name() {
    let place = a_folder();
    let (mut tonight, _) = tonight(place.path(), at_once, |_| None);
    tonight.members[1][0].portraits = Some(pictures());
    let mut table = Played::in_the_hall(tonight);
    // C is the only one who brings pictures along, and every picture counts here, not only those.
    let pictures_in =
        |table: &mut Played, places: [Rect; 3]| places.map(|it| table.pictures_in(it));
    let in_the_list = [1, 2, 3].map(|row| square(168.0, 330.0 + 200.0 * row as f32, 150.0));
    assert_eq!(pictures_in(&mut table, in_the_list), [0, 1, 0], "list");
    for (seat, there, sits) in [
        (Seat::B, 0, "Sits at your left tonight."),
        (Seat::C, 1, "Sits across from you tonight."),
        (Seat::D, 0, "Sits at your right tonight."),
    ] {
        table.presses(Press::Open(Page::Of(seat, 0)));
        assert!(table.on_show("portrait") && table.says(sits), "{seat:?}");
        let on_the_page = Rect::new(784.0, 642.0, 1114.0, 956.0);
        let in_its_row = square(784.0, 380.0, 144.0);
        let there_are = [on_the_page, in_its_row].map(|it| table.pictures_in(it));
        assert_eq!(there_are, [there; 2], "page of {seat:?}");
    }
    table.presses(Press::Open(Page::Yours));
    table.writes("your name", "Robin");
    table.presses(Press::SitDown);
    while table.table().choices().is_none() {
        table.until_due();
    }
    let at_the_table = SELECTED_PLACES.map(|(_, place)| place);
    assert_eq!(pictures_in(&mut table, at_the_table), [0, 1, 0], "table");
    assert_eq!(["Bram", "Calla", "Dorn"].map(|it| table.times(it)), [1; 3]);
    assert_eq!(table.unreadable(), Vec::<String>::new());
    table.plays_up_to_the_sheet(calls);
    let on_the_sheet = [1, 2, 3].map(|row| square(78.0, 1089.0 + 152.0 * row as f32, 116.0));
    assert_eq!(pictures_in(&mut table, on_the_sheet), [0, 1, 0], "sheet");
    // The sheet has the whole table as a picture, too.
    let picture = table.area_of("picture");
    let smaller = |it: Vec2| picture.min + it * (picture.width() / crate::paint::STILL.x);
    let in_the_picture = at_the_table.map(|it| Rect {
        min: smaller(it.min),
        max: smaller(it.max),
    });
    assert_eq!(
        pictures_in(&mut table, in_the_picture),
        [0, 1, 0],
        "picture"
    );
    assert_eq!(["Bram", "Calla", "Dorn"].map(|it| table.times(it)), [2; 3]);
    assert_eq!(table.unreadable(), Vec::<String>::new());
}

/// "And once they doze off", which nothing but the time brings about.
#[test]
fn whoever_dozes_off_is_drawn_asleep() {
    let mut hand = calla_brings_pictures(never, |_| None);
    while hand.wears(Seat::C) != [DOZED_OFF] {
        assert!(!hand.says("dozed off"), "{:?}", hand.wears(Seat::C));
        hand.until_due();
    }
    assert!(hand.says("dozed off"));
}

/// What was said and asked came later than the moment that the owner looks back at.
#[test]
fn everybody_is_at_ease_at_an_earlier_moment() {
    let mut hand = calla_brings_pictures(slowly, calla_is_sly);
    while !hand.on_show("balloon") {
        hand.until_due();
    }
    hand.presses(Press::Earlier);
    assert_eq!(hand.wears(Seat::C), [AT_EASE]);
    hand.presses(Press::BackToNow);
    assert_eq!(hand.wears(Seat::C), [SLY]);
}

/// In the hall the list, the row of faces and the page have the face at ease. At the table C greets
/// the owner with a face that nobody has who brings no picture of it.
#[test]
fn pictures_go_from_the_hall_to_the_table() {
    fn greets(question: &Question) -> Option<Line> {
        let says = question.seat == Seat::C && question.asks == Asks::Speak;
        says.then(|| Line {
            to: To::Member(Seat::A),
            words: "Have you come far?".to_owned(),
            expression: Expression::Examining,
        })
    }
    let place = a_folder();
    let (mut tonight, _) = tonight(place.path(), at_once, greets);
    tonight.members[1][0].portraits = Some(pictures());
    let mut table = Played::in_the_hall(tonight);
    assert_eq!(table.wears(Seat::C), [AT_EASE]);
    table.presses(Press::Open(Page::Of(Seat::C, 0)));
    assert_eq!(table.wears(Seat::C), [AT_EASE; 3]);

    table.presses(Press::Open(Page::Yours));
    table.writes("your name", "Robin");
    table.presses(Press::SitDown);
    while !table.on_show("balloon") {
        table.until_due();
    }
    assert!(table.says("Have you come far?"));
    assert_eq!(table.wears(Seat::C), [EXAMINING]);
}

/// Independently derived from round 4's 1200 × 1440 places and round 5's 1200 × 1502 frame (62
/// transparent source pixels added at the top above the same 1200 × 1440 figure).
const fn painted_rect(left: f32, old_top: f32, width: f32) -> Rect {
    let top = old_top - width * (62.0 / 1200.0);
    let height = width * (1502.0 / 1200.0);
    Rect {
        min: Vec2::new(left, top),
        max: Vec2::new(left + width, top + height),
    }
}

/// Direction W (`art/rounds/04-lineup/README.md#what-the-selection-settles`) on today's 3072 × 1728
/// table, keeping head, shoulders and lower edge in the exact same places for the 1200 × 1502
/// painted frame (62 source pixels of headroom at the top).
const SELECTED_PLACES: [(Seat, Rect); 3] = [
    (Seat::B, painted_rect(-70.0, 140.0, 850.0)),
    (Seat::C, painted_rect(1176.0, 30.0, 720.0)),
    (Seat::D, painted_rect(2292.0, 140.0, 850.0)),
];

/// Asserts that `actual` matches `expected` within `tolerance` pixels on every edge.
fn assert_rect_within(actual: Rect, expected: Rect, tolerance: f32, context: &str) {
    let delta = (actual.min - expected.min)
        .abs()
        .max((actual.max - expected.max).abs());
    assert!(
        delta.x <= tolerance && delta.y <= tolerance,
        "{context}: expected {expected:?} (within {tolerance}), got {actual:?}"
    );
}

/// Checks the room wall against `expected_wall` and the three table portraits in physical pixels
/// against the painted places scaled to that wall. At 3072 × 1728 (scale 1), Taffy rounds
/// fractional coordinates (from 1502/1200) to whole physical pixels (at most 1 px per edge).
fn assert_table_portraits(hand: &mut Played, expected_wall: Rect, tolerance: f32, context: &str) {
    let wall = hand.wall_area();
    assert_rect_within(wall, expected_wall, tolerance, &format!("wall {context}"));
    let scale = wall.width() / crate::paint::STILL.x;
    assert!(scale > 0.0, "{context}: wall has no size: {wall:?}");
    assert!(
        (wall.height() / crate::paint::STILL.y - scale).abs() < 1e-3,
        "{context}: wall keeps 16:9 proportions: {wall:?}"
    );
    for (seat, expected) in SELECTED_PLACES {
        let areas = hand.portrait_areas(seat);
        assert_eq!(areas.len(), 1, "{context} {seat:?}: {areas:?}");
        let expected_physical = Rect {
            min: wall.min + expected.min * scale,
            max: wall.min + expected.max * scale,
        };
        assert_rect_within(
            areas[0],
            expected_physical,
            tolerance,
            &format!("{context} {seat:?}"),
        );
    }
}

/// Issue #148 & #180: the three painted portraits keep head, shoulders and lower edge at direction
/// W's places on today's table.
#[test]
fn the_three_portraits_stand_at_direction_w_places() {
    let full_still = Rect::from_corners(Vec2::ZERO, crate::paint::STILL);

    let mut hand = Played::evening(all_bring_pictures(shuffled(0, slowly)));
    assert_table_portraits(&mut hand, full_still, 1.0, "on the selected still");
}

/// Issue #148 & #180: the three portraits keep their proportions at every size, shape and display
/// scale the window supports.
#[test]
fn the_three_portraits_keep_their_proportions_at_other_window_sizes_and_shapes() {
    let mut hand = Played::evening(all_bring_pictures(shuffled(0, slowly)));
    for (width, height, scale_factor) in [
        (3072.0, 1728.0, 1.0),
        (1920.0, 1080.0, 1.0),
        (1280.0, 720.0, 1.0),
        (2560.0, 1080.0, 1.0),
        (3440.0, 1440.0, 1.0),
        (1600.0, 1200.0, 1.0),
        (1024.0, 1024.0, 1.0),
        (900.0, 1600.0, 1.0),
        (1920.0, 1080.0, 2.0),
        (1280.0, 800.0, 1.5),
    ] {
        hand.resize(width, height, scale_factor);
        let fits = (width / crate::paint::STILL.x).min(height / crate::paint::STILL.y);
        let expected_size = crate::paint::STILL * fits * scale_factor;
        let expected_origin = (Vec2::new(width, height) * scale_factor - expected_size) / 2.0;
        let expected_wall = Rect::from_corners(expected_origin, expected_origin + expected_size);
        let label = format!("{width}x{height}@{scale_factor}");
        assert_table_portraits(&mut hand, expected_wall, 1.0, &label);
    }
}

/// Issue #148: speech balloons stay in their round-1 places and point toward each speaker,
/// leaving the side portraits with less horizontal overlap than before.
///
/// Issue #154: the one at the owner's left stands 12 further right, clear of Petronella's hair.
#[test]
fn balloons_stay_in_place_beside_the_three_portraits() {
    let full_still = Rect::from_corners(Vec2::ZERO, crate::paint::STILL);
    let everybody_speaks: Says = |question| {
        matches!(question.asks, Asks::Decide(_)).then(|| Line {
            to: To::Table,
            words: "I\u{2019}ll look.".to_owned(),
            expression: Expression::Sly,
        })
    };
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let members = Answers::of(slowly, |_| None).who_say(everybody_speaks);
    let hand = underway(table, staged_hand::cards(), members);
    let mut hand = Played::evening(all_bring_pictures(hand));
    // C decides first, then D, and B after the owner's call.
    for (seat, expected_balloon, points_left) in [
        (Seat::C, Rect::new(730.0, 170.0, 1370.0, 610.0), false),
        (Seat::D, Rect::new(1800.0, 216.0, 2440.0, 656.0), false),
        (Seat::B, Rect::new(602.0, 230.0, 1242.0, 670.0), true),
    ] {
        while !hand.on_show("balloon") {
            hand.goes_on(calls);
        }
        assert_rect_within(
            hand.area_of("balloon"),
            expected_balloon,
            0.0,
            &format!("balloon for {seat:?}"),
        );
        assert_eq!(
            hand.balloon_points_left(),
            points_left,
            "balloon tail direction for {seat:?}"
        );
        assert_table_portraits(&mut hand, full_still, 1.0, &format!("{seat:?} speaking"));
        assert_eq!(hand.unreadable(), Vec::<String>::new(), "{seat:?}");
        hand.read();
    }
}

/// Issue #148 & #180: in the hall and on the sheet between hands the small faces are cut from the
/// same place of the picture as today (shifted up by 62 source pixels of headroom).
#[test]
fn the_hall_and_the_sheet_keep_their_portrait_places() {
    let place = a_folder();
    let (tonight, _) = tonight(place.path(), at_once, |_| None);
    let mut hall = Played::in_the_hall(with_faces(tonight));
    let expected_page = painted_rect(784.0 - 61.0, 642.0 - 30.0, 453.0);
    let expected_face = painted_rect(784.0 - 40.0, 380.0 - 27.0, 225.0);
    for (row_index, page, seat) in [
        (1, Page::Of(Seat::B, 0), Seat::B),
        (2, Page::Of(Seat::C, 0), Seat::C),
        (3, Page::Of(Seat::D, 0), Seat::D),
    ] {
        hall.presses(Press::Open(page));
        let areas = hall.portrait_areas(seat);
        assert_eq!(areas.len(), 3, "in the hall for {seat:?}: {areas:?}");
        let row_top = 314.0 + 200.0 * row_index as f32;
        let expected_row = painted_rect(152.0 + 16.0 - 42.0, row_top + 16.0 - 28.0, 234.0);
        assert_rect_within(areas[0], expected_face, 1.0, &format!("hall face {seat:?}"));
        assert_rect_within(areas[1], expected_row, 1.0, &format!("hall row {seat:?}"));
        assert_rect_within(areas[2], expected_page, 1.0, &format!("hall page {seat:?}"));
    }

    let mut hand = Played::evening(all_bring_pictures(shuffled(0, slowly)));
    hand.plays_up_to_the_sheet(calls);
    for (row_index, seat) in [(1, Seat::B), (2, Seat::C), (3, Seat::D)] {
        let areas = hand.portrait_areas(seat);
        assert_eq!(areas.len(), 1, "sheet row for {seat:?}: {areas:?}");
        let row_top = 1077.0 + 152.0 * row_index as f32;
        let expected_row = painted_rect(64.0 + 14.0 - 22.0, row_top + 12.0 - 19.0, 160.0);
        assert_rect_within(areas[0], expected_row, 1.0, &format!("sheet row {seat:?}"));
    }
}

/// Issue #180: a portrait wider than 1200 × 1502 keeps the height and scale of the member's other
/// faces and reaches further to its declared side, at the table, on the sheet between hands and in
/// the hall. Works for any width without member- or face-specific code.
#[test]
fn wide_portraits_keep_their_scale_and_crop_at_the_table_on_the_sheet_and_in_the_hall() {
    let right_portraits = Portraits {
        others: [
            (
                Expression::Worried,
                Portrait::reaching(wide_right_png(), Reach::Right),
            ),
            (Expression::Sly, Portrait::new(sly_png())),
        ]
        .into(),
        ..pictures()
    };
    let left_portraits = Portraits {
        others: [(
            Expression::Sly,
            Portrait::reaching(wide_left_png(), Reach::Left),
        )]
        .into(),
        ..pictures()
    };
    let another_left = Portraits {
        others: [(
            Expression::Smug,
            Portrait::reaching(another_wide_png(), Reach::Left),
        )]
        .into(),
        ..pictures()
    };

    let wide_talk: Says = |question| {
        let expression = match question.seat {
            Seat::B => Expression::Worried,
            Seat::C => Expression::Sly,
            Seat::D => Expression::Smug,
            Seat::A => return None,
        };
        let speaks = matches!(question.asks, Asks::Decide(_))
            || (question.asks == Asks::Speak && question.view.settlement.is_some());
        speaks.then(|| Line {
            to: To::Table,
            words: "Watch the arm.".to_owned(),
            expression,
        })
    };

    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let members = Answers::of(slowly, |_| None).who_say(wide_talk);
    let mut hand = Played::evening(Underway {
        portraits: [
            (Seat::B, right_portraits),
            (Seat::C, left_portraits),
            (Seat::D, another_left),
        ]
        .into(),
        ..underway(table, staged_hand::cards(), members)
    });

    // C (1502×1502 left, +181.2 px left), D (1440×1502 left, +170 px left), B (1349×1502 right).
    let expected_wide = [
        (
            Seat::C,
            {
                let base = SELECTED_PLACES[1].1;
                let extra = 720.0 * (1502.0 - 1200.0) / 1200.0; // 181.2 px
                Rect::new(base.min.x - extra, base.min.y, base.max.x, base.max.y)
            },
            SELECTED_PLACES[1].1,
        ),
        (
            Seat::D,
            {
                let base = SELECTED_PLACES[2].1;
                let extra = 850.0 * (1440.0 - 1200.0) / 1200.0; // 170.0 px
                Rect::new(base.min.x - extra, base.min.y, base.max.x, base.max.y)
            },
            SELECTED_PLACES[2].1,
        ),
        (
            Seat::B,
            {
                let base = SELECTED_PLACES[0].1;
                let extra = 850.0 * (1349.0 - 1200.0) / 1200.0; // 105.54 px
                Rect::new(base.min.x, base.min.y, base.max.x + extra, base.max.y)
            },
            SELECTED_PLACES[0].1,
        ),
    ];

    for (seat, wide_box, normal_box) in expected_wide {
        while !hand.on_show("balloon") {
            hand.goes_on(calls);
        }
        assert_eq!(hand.table().unread().expect("line").by, seat);
        let areas = hand.portrait_areas(seat);
        assert_eq!(areas.len(), 1, "table wide {seat:?}");
        assert_rect_within(areas[0], wide_box, 1.0, &format!("table wide {seat:?}"));
        hand.read();
        let after = hand.portrait_areas(seat);
        assert_eq!(after.len(), 1, "table back to at ease {seat:?}");
        assert_rect_within(after[0], normal_box, 1.0, &format!("table reset {seat:?}"));
    }

    // Play to the sheet between hands: each speaker wears their wide face in their sheet row,
    // anchored so the 116 × 116 tile cuts the exact same head region as for a 1200 × 1502 face.
    while !hand.table().hand_is_over() {
        if hand.on_show("balloon") {
            hand.read();
        } else {
            hand.goes_on(calls);
        }
    }
    hand.plays_up_to_the_sheet(calls);
    let mut saw_on_sheet = [false; 3];
    for _ in 0..20 {
        if let Some(unread) = hand.table().unread() {
            let by = unread.by;
            let (
                row_index,
                seat,
                extra_left,
                extra_right,
                table_index,
                table_extra_left,
                table_extra_right,
            ) = match by {
                Seat::B => (
                    1,
                    Seat::B,
                    0.0,
                    160.0 * (1349.0 - 1200.0) / 1200.0,
                    0,
                    0.0,
                    850.0 * (1349.0 - 1200.0) / 1200.0,
                ),
                Seat::C => (
                    2,
                    Seat::C,
                    160.0 * (1502.0 - 1200.0) / 1200.0,
                    0.0,
                    1,
                    720.0 * (1502.0 - 1200.0) / 1200.0,
                    0.0,
                ),
                Seat::D => (
                    3,
                    Seat::D,
                    160.0 * (1440.0 - 1200.0) / 1200.0,
                    0.0,
                    2,
                    850.0 * (1440.0 - 1200.0) / 1200.0,
                    0.0,
                ),
                Seat::A => continue,
            };
            let row_top = 1077.0 + 152.0 * row_index as f32;
            let base = painted_rect(64.0 + 14.0 - 22.0, row_top + 12.0 - 19.0, 160.0);
            let expected = Rect::new(
                base.min.x - extra_left,
                base.min.y,
                base.max.x + extra_right,
                base.max.y,
            );
            let areas = hand.portrait_areas(seat);
            assert_eq!(areas.len(), 1, "sheet wide {seat:?}");
            assert_rect_within(areas[0], expected, 1.0, &format!("sheet wide {seat:?}"));

            // And in the small picture of the table on the sheet.
            let picture = hand.area_of("picture");
            let scale = picture.width() / crate::paint::STILL.x;
            let base_table = SELECTED_PLACES[table_index].1;
            let expected_mini = Rect::new(
                picture.min.x + (base_table.min.x - table_extra_left) * scale,
                picture.min.y + base_table.min.y * scale,
                picture.min.x + (base_table.max.x + table_extra_right) * scale,
                picture.min.y + base_table.max.y * scale,
            );
            let mini = hand.miniature_portrait_areas(seat);
            assert_eq!(mini.len(), 1, "sheet mini wide {seat:?}");
            assert_rect_within(
                mini[0],
                expected_mini,
                1.5,
                &format!("sheet mini wide {seat:?}"),
            );

            saw_on_sheet[row_index - 1] = true;
            hand.read();
        } else if hand.table().due().is_some() {
            hand.until_due();
        } else {
            break;
        }
    }
    assert!(
        saw_on_sheet[0] && saw_on_sheet[1],
        "expected both wide-right (B) and wide-left (C) on the sheet: {saw_on_sheet:?}"
    );

    // In the hall too, a wide portrait keeps the standard head crop inside every clipped opening.
    let place = a_folder();
    let (mut tonight, _) = tonight(place.path(), at_once, |_| None);
    tonight.members[0][0].portraits = Some(Portraits {
        at_ease: Portrait::reaching(wide_right_png(), Reach::Right),
        ..pictures()
    });
    tonight.members[1][0].portraits = Some(Portraits {
        at_ease: Portrait::reaching(wide_left_png(), Reach::Left),
        ..pictures()
    });
    let mut hall = Played::in_the_hall(tonight);
    hall.presses(Press::Open(Page::Of(Seat::B, 0)));
    let b_areas = hall.portrait_areas(Seat::B);
    let b_face_base = painted_rect(784.0 - 40.0, 380.0 - 27.0, 225.0);
    let b_row_base = painted_rect(152.0 + 16.0 - 42.0, 314.0 + 200.0 + 16.0 - 28.0, 234.0);
    let b_page_base = painted_rect(784.0 - 61.0, 642.0 - 30.0, 453.0);
    let right_extra = |w: f32| w * (1349.0 - 1200.0) / 1200.0;
    assert_rect_within(
        b_areas[0],
        Rect::new(
            b_face_base.min.x,
            b_face_base.min.y,
            b_face_base.max.x + right_extra(225.0),
            b_face_base.max.y,
        ),
        1.0,
        "hall face wide right",
    );
    assert_rect_within(
        b_areas[1],
        Rect::new(
            b_row_base.min.x,
            b_row_base.min.y,
            b_row_base.max.x + right_extra(234.0),
            b_row_base.max.y,
        ),
        1.0,
        "hall row wide right",
    );
    assert_rect_within(
        b_areas[2],
        Rect::new(
            b_page_base.min.x,
            b_page_base.min.y,
            b_page_base.max.x + right_extra(453.0),
            b_page_base.max.y,
        ),
        1.0,
        "hall page wide right",
    );

    hall.presses(Press::Open(Page::Of(Seat::C, 0)));
    let c_areas = hall.portrait_areas(Seat::C);
    let c_row_base = painted_rect(152.0 + 16.0 - 42.0, 314.0 + 400.0 + 16.0 - 28.0, 234.0);
    let left_extra = |w: f32| w * (1502.0 - 1200.0) / 1200.0;
    assert_rect_within(
        c_areas[0],
        Rect::new(
            b_face_base.min.x - left_extra(225.0),
            b_face_base.min.y,
            b_face_base.max.x,
            b_face_base.max.y,
        ),
        1.0,
        "hall face wide left",
    );
    assert_rect_within(
        c_areas[1],
        Rect::new(
            c_row_base.min.x - left_extra(234.0),
            c_row_base.min.y,
            c_row_base.max.x,
            c_row_base.max.y,
        ),
        1.0,
        "hall row wide left",
    );
    assert_rect_within(
        c_areas[2],
        Rect::new(
            b_page_base.min.x - left_extra(453.0),
            b_page_base.min.y,
            b_page_base.max.x,
            b_page_base.max.y,
        ),
        1.0,
        "hall page wide left",
    );
}
