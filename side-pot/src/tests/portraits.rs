//! Issue #180: all 85 painted portraits of the five real members unpack as WebP images in the
//! owner's program, keep head and shoulders at the same place across faces, and let Petronella's
//! "worried" and Hedvig's "examining" reach further to their side at the table, in the small
//! picture of the table and on the sheet between hands. At the table the edge of it hides the lower
//! edge of every portrait, and no balloon lies over anybody.

use std::sync::Mutex;

use bevy::prelude::{Rect, UVec2, Vec2};
use serde_json::json;

use super::stand_ins::answer;
use super::*;

const STANDARD: UVec2 = UVec2::new(1200, 1502);
const PETRONELLA_WORRIED: UVec2 = UVec2::new(1349, 1502);
const HEDVIG_EXAMINING: UVec2 = UVec2::new(1502, 1502);

const fn painted_rect(left: f32, old_top: f32, width: f32) -> Rect {
    let top = old_top - width * (62.0 / 1200.0);
    let height = width * (1502.0 / 1200.0);
    Rect {
        min: Vec2::new(left, top),
        max: Vec2::new(left + width, top + height),
    }
}

/// A portrait in the painted card room, where round 5 has it.
const fn at_the_table(left: f32, top: f32, width: f32) -> Rect {
    let height = width * (1502.0 / 1200.0);
    Rect {
        min: Vec2::new(left, top),
        max: Vec2::new(left + width, top + height),
    }
}

const TABLE_B: Rect = at_the_table(-70.0, 98.0, 850.0);
const TABLE_C: Rect = at_the_table(1176.0, 186.0, 720.0);
const TABLE_D: Rect = at_the_table(2292.0, 98.0, 850.0);

fn sheet_row_rect(row: usize) -> Rect {
    let row_top = 1077.0 + 152.0 * row as f32;
    painted_rect(64.0 + 14.0 - 22.0, row_top + 12.0 - 19.0, 160.0)
}

fn widen(base: Rect, width: f32, source_width: f32, reach: Reach) -> Rect {
    let extra = width * (source_width - 1200.0) / 1200.0;
    match reach {
        Reach::Right => Rect::new(base.min.x, base.min.y, base.max.x + extra, base.max.y),
        Reach::Left => Rect::new(base.min.x - extra, base.min.y, base.max.x, base.max.y),
    }
}

fn petronella_wide_table() -> Rect {
    widen(TABLE_B, 850.0, 1349.0, Reach::Right)
}

fn hedvig_wide_table() -> Rect {
    widen(TABLE_C, 720.0, 1502.0, Reach::Left)
}

fn rect_within(actual: Rect, expected: Rect, tolerance: f32) -> bool {
    let delta = (actual.min - expected.min)
        .abs()
        .max((actual.max - expected.max).abs());
    delta.x <= tolerance && delta.y <= tolerance
}

fn assert_rect_within(actual: Rect, expected: Rect, tolerance: f32, context: &str) {
    assert!(
        rect_within(actual, expected, tolerance),
        "{context}: expected {expected:?} (within {tolerance}), got {actual:?}"
    );
}

/// Queue of spoken faces per seat (clockwise from owner's left) so stand-ins cycle every real
/// member through every spoken face.
static FACES: Mutex<BTreeMap<Seat, Vec<&'static str>>> = Mutex::new(BTreeMap::new());

fn seat_of(told: &str) -> Option<Seat> {
    if told.contains("Hedvig, at your left") {
        Some(Seat::B)
    } else if told.contains("Robin, across from you") {
        Some(Seat::C)
    } else if told.contains("Robin, at your left") {
        Some(Seat::D)
    } else {
        None
    }
}

fn cycles_faces(told: &str) -> Option<serde_json::Value> {
    let mut reply = answer(told, &["check", "call", "buy in"]);
    let action = reply["action"].as_str()?;
    if matches!(action, "take your seat" | "buy in") {
        return Some(reply);
    }
    let Some(seat) = seat_of(told) else {
        return Some(reply);
    };
    let mut queues = FACES.lock().unwrap();
    if let Some(face) = queues.get_mut(&seat).and_then(Vec::pop) {
        reply["say"] = json!("A word for the table.");
        reply["face"] = json!(face);
        reply["to"] = json!("everybody");
    }
    Some(reply)
}

/// On the sheet between hands, Petronella wears "worried" and Hedvig wears "an examining look",
/// addressing each other so both speak after the hand whoever starts.
fn wide_on_sheet(told: &str) -> Option<serde_json::Value> {
    let mut reply = answer(told, &["check", "call", "buy in"]);
    if reply["action"].as_str() == Some("speak") && told.contains("which is over") {
        let (face, to) = match seat_of(told) {
            Some(Seat::B) => ("worried", "Hedvig"),
            Some(Seat::C) => ("an examining look", "Petronella"),
            Some(Seat::D) => ("at ease", "Petronella"),
            _ => return Some(reply),
        };
        reply["say"] = json!("After the hand.");
        reply["face"] = json!(face);
        reply["to"] = json!(to);
    }
    Some(reply)
}

/// In the hall, every real member's face at ease unpacks at 1200 × 1502 and lands in the exact
/// cropped boxes. At the table, all 17 faces of all five members (15 spoken, thinking and dozed
/// off) unpack and align, with Petronella's "worried" keeping its left edge and Hedvig's
/// "examining" beginning 181 px further left.
#[test]
fn real_painted_portraits_unpack_and_align_everywhere() {
    let common = [
        "at ease",
        "amused",
        "laughing",
        "smug",
        "sly",
        "surprised",
        "worried",
        "annoyed",
        "furious",
        "sad",
        "flustered",
        "bored",
        "sincere",
    ];
    let faces_with_first = |first: &'static str, own: [&'static str; 2]| -> Vec<&'static str> {
        let mut rest: Vec<&'static str> = common
            .into_iter()
            .chain(own)
            .filter(|&it| it != first)
            .collect();
        // Popped from the end, so `first` is shown on the very first decision at the table.
        rest.push(first);
        rest
    };

    let petronella_wide_table = petronella_wide_table();
    let hedvig_wide_table = hedvig_wide_table();

    for (names, seat_faces) in [
        (
            ["Petronella", "Hedvig", "Caldra"],
            [
                (
                    Seat::B,
                    faces_with_first("worried", ["taking aim", "far away"]),
                ),
                (
                    Seat::C,
                    faces_with_first("an examining look", ["an examining look", "a flat stare"]),
                ),
                (
                    Seat::D,
                    faces_with_first("coveting", ["coveting", "outbid"]),
                ),
            ],
        ),
        (
            ["Lucian", "Hedvig", "Casimir"],
            [
                (
                    Seat::B,
                    faces_with_first(
                        "mortally wounded",
                        ["mortally wounded", "struck by inspiration"],
                    ),
                ),
                (Seat::C, vec!["at ease"]),
                (
                    Seat::D,
                    faces_with_first(
                        "a salesman\u{2019}s regret",
                        ["a salesman\u{2019}s regret", "a little bow"],
                    ),
                ),
            ],
        ),
    ] {
        let mut owner = opens_for(names);
        owner.waits_until_it_says("Everybody is here");

        // Hall: every member's face at ease is 1200 × 1502 and cropped identically to before.
        for (row, page, seat) in [
            (1, "first page", Seat::B),
            (2, "second page", Seat::C),
            (3, "third page", Seat::D),
        ] {
            owner.window.click(page);
            let worn = owner.window.wears(seat);
            assert!(
                !worn.is_empty() && worn.iter().all(|&size| size == STANDARD),
                "hall {names:?} {seat:?}: {worn:?}"
            );
            let areas = owner.window.portrait_areas(seat);
            let expected_count = if seat == Seat::C { 3 } else { 4 };
            assert_eq!(areas.len(), expected_count, "hall areas {seat:?}");
            let row_top = 314.0 + 200.0 * row as f32;
            let expected_row = painted_rect(152.0 + 16.0 - 42.0, row_top + 16.0 - 28.0, 234.0);
            let expected_page = painted_rect(784.0 - 61.0, 642.0 - 30.0, 453.0);
            assert!(
                areas.iter().any(|&a| rect_within(a, expected_row, 1.0)),
                "hall row {seat:?}: {areas:?} vs {expected_row:?}"
            );
            assert_rect_within(
                *areas.last().unwrap(),
                expected_page,
                1.0,
                &format!("hall page {seat:?}"),
            );
        }

        // Load every spoken face for this lineup and sit down.
        {
            let mut queues = FACES.lock().unwrap();
            queues.clear();
            for (seat, list) in seat_faces {
                queues.insert(seat, list);
            }
        }
        owner.clients.play(cycles_faces);
        owner.window.click("your page");
        owner.sits_down();

        let mut saw_petronella_worried = false;
        let mut saw_hedvig_examining = false;

        for _ in 0..5_000 {
            let on_sheet = owner.window.on_show("sheet");
            for (seat, table_box, row) in [
                (Seat::B, TABLE_B, 1),
                (Seat::C, TABLE_C, 2),
                (Seat::D, TABLE_D, 3),
            ] {
                let worn = owner.window.wears(seat);
                let areas = owner.window.portrait_areas(seat);
                if worn.is_empty() || areas.is_empty() {
                    continue;
                }
                let size = worn[0];
                if !on_sheet {
                    let hidden = owner.window.ends_behind_the_table(seat);
                    assert!(hidden, "the lower edge of {names:?} {seat:?} shows");
                    if size == PETRONELLA_WORRIED && seat == Seat::B {
                        assert_rect_within(
                            areas[0],
                            petronella_wide_table,
                            1.0,
                            "Petronella worried at table",
                        );
                        saw_petronella_worried = true;
                    } else if size == HEDVIG_EXAMINING && seat == Seat::C {
                        assert_rect_within(
                            areas[0],
                            hedvig_wide_table,
                            1.0,
                            "Hedvig examining at table",
                        );
                        assert_eq!(
                            areas[0].min.x.round(),
                            1176.0 - 181.0,
                            "Hedvig examining begins 181 px further left"
                        );
                        saw_hedvig_examining = true;
                    } else {
                        assert_eq!(size, STANDARD, "{names:?} {seat:?}");
                        assert_rect_within(
                            areas[0],
                            table_box,
                            1.0,
                            &format!("{names:?} {seat:?} standard"),
                        );
                    }
                } else {
                    let sheet_base = sheet_row_rect(row);
                    let expected = if size == PETRONELLA_WORRIED && seat == Seat::B {
                        widen(sheet_base, 160.0, 1349.0, Reach::Right)
                    } else if size == HEDVIG_EXAMINING && seat == Seat::C {
                        widen(sheet_base, 160.0, 1502.0, Reach::Left)
                    } else {
                        assert_eq!(size, STANDARD, "sheet {names:?} {seat:?}");
                        sheet_base
                    };
                    assert_rect_within(
                        areas[0],
                        expected,
                        1.0,
                        &format!("sheet {names:?} {seat:?}"),
                    );
                }
            }

            if !on_sheet && owner.window.on_show("balloon") {
                let covered = owner.window.covered_by_the_balloon();
                assert!(
                    covered.is_empty(),
                    "a balloon at {names:?} lies on {covered:?}"
                );
            }

            let remaining: usize = FACES.lock().unwrap().values().map(Vec::len).sum();
            if remaining == 0 && !owner.is_awaiting() && !owner.window.offered().contains(&"next") {
                break;
            }
            let offered = owner.window.offered();
            let goes_on = ["next", "check", "call", "continue", "buy in", "deal"];
            match goes_on.iter().find(|it| offered.contains(it)) {
                Some(control) => owner.window.click(control),
                None => owner.waits(),
            }
        }

        let remaining: usize = FACES.lock().unwrap().values().map(Vec::len).sum();
        assert_eq!(
            remaining,
            0,
            "{names:?}: unfinished faces {:?}",
            FACES.lock().unwrap()
        );
        if names[0] == "Petronella" {
            assert!(saw_petronella_worried, "Petronella worried at the table");
            assert!(saw_hedvig_examining, "Hedvig examining at the table");
        }

        // Also unpack every member's dozed-off face by crashing all three clients at the start of
        // a fresh hand (while nobody is folded or all-in). Each member's thinking face was
        // unpacked on their decisions and is checked by the exact unpacked-face count below.
        owner.clients.play(calls);
        while owner.window.on_show("sheet") {
            if owner.window.offered().contains(&"next") {
                owner.window.click("next");
            } else if owner.window.offered().contains(&"deal") {
                owner.window.click("deal");
            } else {
                owner.waits();
            }
        }
        owner.plays_until(|owner| {
            !owner.window.on_show("sheet") && owner.window.offered().contains(&"check")
        });
        for name in names {
            owner.clients.crash(&window_of(name));
        }
        for _ in 0..30 {
            if owner
                .window
                .words()
                .iter()
                .filter(|it| it.as_str() == "Dozed off")
                .count()
                == 3
            {
                break;
            }
            let _ = owner.rung.recv_timeout(Duration::from_secs(2));
            owner.window.later(Duration::ZERO);
        }
        assert_eq!(
            owner
                .window
                .words()
                .iter()
                .filter(|it| it.as_str() == "Dozed off")
                .count(),
            3,
            "all three dozed off in {names:?}: {:?}",
            owner.window.words()
        );
        for (seat, table_box) in [(Seat::B, TABLE_B), (Seat::C, TABLE_C), (Seat::D, TABLE_D)] {
            assert_eq!(owner.window.wears(seat), [STANDARD], "dozed off {seat:?}");
            assert_rect_within(
                owner.window.portrait_areas(seat)[0],
                table_box,
                1.0,
                &format!("dozed off {seat:?}"),
            );
        }
        // Every cycled member unpacked all 17 of their real WebP faces (15 spoken, thinking, and
        // dozed off), plus the seat-mate's face at ease opened on their seat page in the hall.
        assert_eq!(
            owner.window.unpacked_count(Seat::B),
            18,
            "{names:?} Seat::B"
        );
        assert_eq!(
            owner.window.unpacked_count(Seat::D),
            18,
            "{names:?} Seat::D"
        );
        if names[0] == "Petronella" {
            assert_eq!(
                owner.window.unpacked_count(Seat::C),
                17,
                "{names:?} Seat::C"
            );
        }
    }
}

/// On the sheet between hands, Petronella's "worried" and Hedvig's "examining" keep the standard
/// head crop in their rows and their scaled wide boxes in the small picture of the table.
#[test]
fn wide_painted_portraits_keep_their_crop_on_the_sheet() {
    let petronella_wide_table = petronella_wide_table();
    let hedvig_wide_table = hedvig_wide_table();

    let mut owner = opens_for(["Petronella", "Hedvig", "Caldra"]);
    owner.clients.play(wide_on_sheet);
    owner.sits_down();
    // Click "continue" as soon as it appears, before reading after-hand lines on the sheet.
    for _ in 0..500 {
        if owner.window.on_show("sheet") {
            break;
        }
        let offered = owner.window.offered();
        let goes_on = ["continue", "check", "call", "next", "buy in"];
        match goes_on.iter().find(|it| offered.contains(it)) {
            Some(control) => owner.window.click(control),
            None => owner.waits(),
        }
    }
    assert!(owner.window.on_show("sheet"));

    let mut saw_sheet_b = false;
    let mut saw_sheet_c = false;
    for _ in 0..40 {
        let picture = owner.window.area_of("picture");
        let scale = picture.width() / 3072.0;
        let b_wears = owner.window.wears(Seat::B);
        let c_wears = owner.window.wears(Seat::C);
        if b_wears.first() == Some(&PETRONELLA_WORRIED) {
            let expected_row = widen(sheet_row_rect(1), 160.0, 1349.0, Reach::Right);
            assert_rect_within(
                owner.window.portrait_areas(Seat::B)[0],
                expected_row,
                1.0,
                "Petronella worried sheet row",
            );
            let expected_mini = Rect::new(
                picture.min.x + petronella_wide_table.min.x * scale,
                picture.min.y + petronella_wide_table.min.y * scale,
                picture.min.x + petronella_wide_table.max.x * scale,
                picture.min.y + petronella_wide_table.max.y * scale,
            );
            assert_rect_within(
                owner.window.miniature_portrait_areas(Seat::B)[0],
                expected_mini,
                1.5,
                "Petronella worried sheet mini table",
            );
            saw_sheet_b = true;
        }
        if c_wears.first() == Some(&HEDVIG_EXAMINING) {
            let expected_row = widen(sheet_row_rect(2), 160.0, 1502.0, Reach::Left);
            assert_rect_within(
                owner.window.portrait_areas(Seat::C)[0],
                expected_row,
                1.0,
                "Hedvig examining sheet row",
            );
            let expected_mini = Rect::new(
                picture.min.x + hedvig_wide_table.min.x * scale,
                picture.min.y + hedvig_wide_table.min.y * scale,
                picture.min.x + hedvig_wide_table.max.x * scale,
                picture.min.y + hedvig_wide_table.max.y * scale,
            );
            assert_rect_within(
                owner.window.miniature_portrait_areas(Seat::C)[0],
                expected_mini,
                1.5,
                "Hedvig examining sheet mini table",
            );
            saw_sheet_c = true;
        }
        if saw_sheet_b && saw_sheet_c {
            break;
        }
        let offered = owner.window.offered();
        if offered.contains(&"next") {
            owner.window.click("next");
        } else if owner.is_awaiting() {
            owner.waits();
        } else {
            owner.window.later(Duration::from_secs(1));
        }
    }
    assert!(
        saw_sheet_b && saw_sheet_c,
        "sheet wide: B={saw_sheet_b}, C={saw_sheet_c}"
    );
}
