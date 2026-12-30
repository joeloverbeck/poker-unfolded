//! The pictures that a member brings along, one for each of their faces, and where each is on show.
//!
//! Issue #96 says when a face is worn. `running-evening` decides that and tests it for every case.
//! Here it is the picture that counts. These pictures are taken from the boards and show no faces,
//! but each has a size of its own.

use bevy::prelude::{Rect, UVec2, Vec2};
use running_evening::{Asks, Expression, Line, To};

use super::in_the_hall::{a_folder, at_once, tonight};
use super::*;
use crate::answers::Says;
use crate::portraits::Portraits;
use crate::tonight::{Page, Tonight};

const AT_EASE: UVec2 = UVec2::new(200, 200);
const SLY: UVec2 = UVec2::new(510, 138);
const EXAMINING: UVec2 = UVec2::new(240, 180);
const THINKING: UVec2 = UVec2::new(640, 480);
const DOZED_OFF: UVec2 = UVec2::new(600, 480);

macro_rules! from_the_boards {
    ($picture:literal) => {
        include_bytes!(concat!("../../../art/rounds/", $picture, ".png"))
    };
}

/// A picture for each face of somebody.
pub fn pictures() -> Portraits {
    Portraits {
        at_ease: from_the_boards!("01-table/elements/a-button"),
        thinking: from_the_boards!("02-evening/elements/thinking"),
        dozed_off: from_the_boards!("02-evening/elements/asleep"),
        others: [
            (
                Expression::Sly,
                &from_the_boards!("01-table/elements/hand-flush")[..],
            ),
            (
                Expression::Examining,
                &from_the_boards!("01-table/elements/b-chip-blue")[..],
            ),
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
        at_ease: from_the_boards!("01-table/elements/b-chip-blue"),
        others: [(
            Expression::Sly,
            &from_the_boards!("02-evening/elements/asleep")[..],
        )]
        .into(),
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

/// Direction W (`art/rounds/04-lineup/README.md#what-the-selection-settles`) on a 3072 × 1728
/// screen: left at (−70, 140) with 850 × 1020, across at (1176, 30) with 720 × 864, and right
/// at (2292, 140) with 850 × 1020.
const SELECTED_PLACES: [(Seat, Rect); 3] = [
    (
        Seat::B,
        Rect {
            min: Vec2::new(-70.0, 140.0),
            max: Vec2::new(-70.0 + 850.0, 140.0 + 1020.0),
        },
    ),
    (
        Seat::C,
        Rect {
            min: Vec2::new(1176.0, 30.0),
            max: Vec2::new(1176.0 + 720.0, 30.0 + 864.0),
        },
    ),
    (
        Seat::D,
        Rect {
            min: Vec2::new(2292.0, 140.0),
            max: Vec2::new(2292.0 + 850.0, 140.0 + 1020.0),
        },
    ),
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
/// against direction W's coordinates scaled to that wall. At 3072 × 1728 (scale 1) every
/// coordinate is exact; at other window sizes Taffy rounds layout boxes to whole physical pixels
/// (at most 1 px per edge).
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

/// Issue #148: the three portraits stand at direction W's places.
#[test]
fn the_three_portraits_stand_at_direction_w_places() {
    let full_still = Rect::from_corners(Vec2::ZERO, crate::paint::STILL);

    let mut hand = Played::evening(all_bring_pictures(shuffled(0, slowly)));
    assert_table_portraits(&mut hand, full_still, 0.0, "on the selected still");
}

/// Issue #148: the three portraits keep direction W's proportions at every size, shape and display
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
        assert_table_portraits(&mut hand, full_still, 0.0, &format!("{seat:?} speaking"));
        assert_eq!(hand.unreadable(), Vec::<String>::new(), "{seat:?}");
        hand.read();
    }
}

/// Issue #148: the list in the hall and the sheet between hands keep their own portrait places and
/// sizes unchanged. The page of a seat has those of direction AA, `art/rounds/04-lineup`.
#[test]
fn the_hall_and_the_sheet_keep_their_portrait_places() {
    let place = a_folder();
    let (tonight, _) = tonight(place.path(), at_once, |_| None);
    let mut hall = Played::in_the_hall(with_faces(tonight));
    let expected_page = Rect::from_corners(
        Vec2::new(784.0 - 61.0, 642.0 - 30.0),
        Vec2::new(784.0 - 61.0 + 453.0, 642.0 - 30.0 + 543.0),
    );
    let expected_face = Rect::from_corners(
        Vec2::new(784.0 - 40.0, 380.0 - 27.0),
        Vec2::new(784.0 - 40.0 + 225.0, 380.0 - 27.0 + 270.0),
    );
    for (row_index, page, seat) in [
        (1, Page::Of(Seat::B, 0), Seat::B),
        (2, Page::Of(Seat::C, 0), Seat::C),
        (3, Page::Of(Seat::D, 0), Seat::D),
    ] {
        hall.presses(Press::Open(page));
        let areas = hall.portrait_areas(seat);
        assert_eq!(areas.len(), 3, "in the hall for {seat:?}: {areas:?}");
        let row_top = 314.0 + 200.0 * row_index as f32;
        let expected_row = Rect::from_corners(
            Vec2::new(152.0 + 16.0 - 42.0, row_top + 16.0 - 28.0),
            Vec2::new(152.0 + 16.0 - 42.0 + 234.0, row_top + 16.0 - 28.0 + 281.0),
        );
        assert_eq!(areas[0], expected_face, "hall face {seat:?}");
        assert_eq!(areas[1], expected_row, "hall row {seat:?}");
        assert_eq!(areas[2], expected_page, "hall page {seat:?}");
    }

    let mut hand = Played::evening(all_bring_pictures(shuffled(0, slowly)));
    hand.plays_up_to_the_sheet(calls);
    for (row_index, seat) in [(1, Seat::B), (2, Seat::C), (3, Seat::D)] {
        let areas = hand.portrait_areas(seat);
        assert_eq!(areas.len(), 1, "sheet row for {seat:?}: {areas:?}");
        let row_top = 1077.0 + 152.0 * row_index as f32;
        let expected_row = Rect::from_corners(
            Vec2::new(64.0 + 14.0 - 22.0, row_top + 12.0 - 19.0),
            Vec2::new(64.0 + 14.0 - 22.0 + 160.0, row_top + 12.0 - 19.0 + 192.0),
        );
        assert_eq!(areas[0], expected_row, "sheet row {seat:?}");
    }
}
