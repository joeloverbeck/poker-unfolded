//! Issues #180 and #213: all 89 painted portraits of the five real members unpack as WebP images
//! in the owner's program, keep head and shoulders at the same place across faces, and let
//! Petronella's "worried" and Hedvig's "examining" reach further to their side at the table, in
//! the small picture of the table and on the sheet between hands. At the table the edge of it
//! hides the lower edge of every portrait, and no balloon lies over anybody. At a side seat,
//! sincere faces the owner only when said to the owner by name, and looks toward the table
//! otherwise.

use std::sync::Mutex;

use bevy::prelude::{Rect, UVec2, Vec2};
use serde_json::json;

use super::stand_ins::answer;
use super::*;

const STANDARD: UVec2 = UVec2::new(1200, 1502);
const PETRONELLA_WORRIED: UVec2 = UVec2::new(1349, 1502);
const HEDVIG_EXAMINING: UVec2 = UVec2::new(1502, 1502);

const fn painted_rect(left: f32, old_top: f32, width: f32) -> Rect {
    at_the_table(left, old_top - width * (62.0 / 1200.0), width)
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
    painted_rect(64.0 + 22.0 - 20.0, row_top + 16.0 - 18.0, 149.0)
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

/// Queue of `(face, to)` pairs per seat (clockwise from owner's left) so stand-ins cycle every
/// real member through every portrait (including both sincere pictures at side seats).
static FACES: Mutex<BTreeMap<Seat, Vec<(&'static str, &'static str)>>> =
    Mutex::new(BTreeMap::new());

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
    if let Some((face, to)) = queues.get_mut(&seat).and_then(Vec::pop) {
        reply["say"] = json!("A word for the table.");
        reply["face"] = json!(face);
        reply["to"] = json!(to);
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
/// cropped boxes. At the table, all 89 portraits of all five members (18 for each side-seat member
/// and 17 for Hedvig across) unpack and align, with Petronella's "worried" keeping its left edge
/// and Hedvig's "examining" beginning 181 px further left.
#[test]
fn real_painted_portraits_unpack_and_align_everywhere() {
    let common = [
        ("at ease", "everybody"),
        ("amused", "everybody"),
        ("laughing", "everybody"),
        ("smug", "everybody"),
        ("sly", "everybody"),
        ("surprised", "everybody"),
        ("worried", "everybody"),
        ("annoyed", "everybody"),
        ("furious", "everybody"),
        ("sad", "everybody"),
        ("flustered", "everybody"),
        ("bored", "everybody"),
        ("sincere", "everybody"),
        ("sincere", "Robin"),
    ];
    let faces_with_first =
        |first: &'static str, own: [&'static str; 2]| -> Vec<(&'static str, &'static str)> {
            let mut rest: Vec<(&'static str, &'static str)> = common
                .into_iter()
                .chain(own.into_iter().map(|face| (face, "everybody")))
                .filter(|&(face, _)| face != first)
                .collect();
            // Popped from the end, so `first` is shown on the very first decision at the table.
            rest.push((first, "everybody"));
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
                (Seat::C, vec![("at ease", "everybody")]),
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
            let row_top = 319.0 + 204.0 * row as f32;
            let expected_row = painted_rect(131.0 + 25.0 - 39.0, row_top + 26.0 - 26.0, 215.0);
            let expected_page = painted_rect(764.0 - 61.0, 642.0 - 30.0, 453.0);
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
                        widen(sheet_base, 149.0, 1349.0, Reach::Right)
                    } else if size == HEDVIG_EXAMINING && seat == Seat::C {
                        widen(sheet_base, 149.0, 1502.0, Reach::Left)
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
        // Every cycled side-seat member unpacked all 18 of their real WebP portraits (17 faces
        // plus sincere toward the table), plus the seat-mate's face at ease opened on their seat
        // page in the hall (19 in all). Hedvig across still unpacked only 17.
        assert_eq!(
            owner.window.unpacked_count(Seat::B),
            19,
            "{names:?} Seat::B"
        );
        assert_eq!(
            owner.window.unpacked_count(Seat::D),
            19,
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
            let expected_row = widen(sheet_row_rect(1), 149.0, 1349.0, Reach::Right);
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
            let expected_row = widen(sheet_row_rect(2), 149.0, 1502.0, Reach::Left);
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

/// Returns `(at_ease, sincere_facing, sincere_toward_table)` WebP bytes for a club member.
fn sincere_bytes(name: &str) -> (&'static [u8], &'static [u8], Option<&'static [u8]>) {
    let it = member_called(name);
    let facing = it
        .portraits
        .others
        .iter()
        .find(|(face, _)| *face == Expression::Sincere)
        .expect("sincere")
        .1
        .bytes;
    let toward_table = it.portraits.sincere_toward_table.map(|p| p.bytes);
    (it.portraits.at_ease.bytes, facing, toward_table)
}

/// Issue #213: whole-program test with stand-ins covering sincere lines to the owner, to another
/// member and to everybody — for left, right and across seats, both with an action and standalone,
/// across multi-balloon lines and on the sheet between hands — while leaving member faces, "So
/// far", client questions and the private record unchanged.
#[test]
fn sincere_looks_at_whoever_the_words_are_for() {
    #[derive(Clone)]
    struct PlanLine {
        to: &'static str,
        words: &'static str,
        /// `true` when the line comes with a hand action; `false` for standalone `speak`.
        with_action: bool,
    }

    static PLAN: Mutex<BTreeMap<Seat, Vec<PlanLine>>> = Mutex::new(BTreeMap::new());
    static SHEET_PLAN: Mutex<BTreeMap<Seat, &'static str>> = Mutex::new(BTreeMap::new());

    fn plays_sincere(told: &str) -> Option<serde_json::Value> {
        let mut reply = answer(told, &["check", "call", "buy in"]);
        let action = reply["action"].as_str()?;
        let Some(seat) = seat_of(told) else {
            return Some(reply);
        };
        if action == "speak" && told.contains("which is over") {
            if let Some(to) = SHEET_PLAN.lock().unwrap().remove(&seat) {
                reply["say"] = json!("Between hands, meant earnestly.");
                reply["face"] = json!("sincere");
                reply["to"] = json!(to);
            }
            return Some(reply);
        }
        if matches!(action, "take your seat" | "buy in") {
            return Some(reply);
        }
        let is_action = action != "speak";
        let mut queues = PLAN.lock().unwrap();
        if let Some(queue) = queues.get_mut(&seat)
            && queue
                .first()
                .is_some_and(|next| next.with_action == is_action)
        {
            let next = queue.remove(0);
            reply["say"] = json!(next.words);
            reply["face"] = json!("sincere");
            reply["to"] = json!(next.to);
        }
        Some(reply)
    }

    const TWO_BALLOONS: &str = "Oh, that was unkind. I had such plans for those chips. \
                                A new coat. A small boat, perhaps. Deal again.";

    // Every member still has exactly 15 spoken expressions (17 faces), with one "sincere".
    for (seat_idx, client) in [
        (0, Client::ClaudeCode),
        (1, Client::Codex),
        (2, Client::ClaudeCode),
    ] {
        for character in CLUB[seat_idx] {
            let offered = member(character, client);
            assert_eq!(offered.faces.len(), 15, "{}", character.name);
            assert_eq!(
                offered
                    .faces
                    .iter()
                    .filter(|&&face| face == Expression::Sincere)
                    .count(),
                1,
                "{}",
                character.name
            );
        }
    }

    for names in [
        ["Lucian", "Hedvig", "Casimir"],
        ["Petronella", "Hedvig", "Caldra"],
    ] {
        let [left, across, right] = names;
        let seat_name = |seat| match seat {
            Seat::B => left,
            Seat::C => across,
            Seat::D => right,
            Seat::A => "Robin",
        };
        let mut owner = opens_for(names);
        {
            let mut plan = PLAN.lock().unwrap();
            plan.clear();
            // Action lines: every seat speaks sincerely to Robin, to another member, and to
            // everybody. Left seat's line to Hedvig spans two balloons.
            plan.insert(
                Seat::B,
                vec![
                    PlanLine {
                        to: "Robin",
                        words: "Action sincere to owner from left.",
                        with_action: true,
                    },
                    PlanLine {
                        to: across,
                        words: TWO_BALLOONS,
                        with_action: true,
                    },
                    PlanLine {
                        to: "everybody",
                        words: "Action sincere to everybody from left.",
                        with_action: true,
                    },
                ],
            );
            plan.insert(
                Seat::C,
                vec![
                    PlanLine {
                        to: "Robin",
                        words: "Action sincere to owner from across.",
                        with_action: true,
                    },
                    PlanLine {
                        to: left,
                        words: "Action sincere to left from across.",
                        with_action: true,
                    },
                    PlanLine {
                        to: "everybody",
                        words: "Action sincere to everybody from across.",
                        with_action: true,
                    },
                ],
            );
            plan.insert(
                Seat::D,
                vec![
                    PlanLine {
                        to: "Robin",
                        words: "Action sincere to owner from right.",
                        with_action: true,
                    },
                    PlanLine {
                        to: across,
                        words: "Action sincere to across from right.",
                        with_action: true,
                    },
                    PlanLine {
                        to: "everybody",
                        words: "Action sincere to everybody from right.",
                        with_action: true,
                    },
                ],
            );
            SHEET_PLAN.lock().unwrap().clear();
        }
        owner.clients.play(plays_sincere);
        owner.sits_down();

        let expected_lines: [(&str, Seat, bool); 9] = [
            ("Action sincere to owner from left.", Seat::B, true),
            ("Oh, that was unkind.", Seat::B, false),
            ("Action sincere to everybody from left.", Seat::B, false),
            ("Action sincere to owner from across.", Seat::C, true),
            ("Action sincere to left from across.", Seat::C, true),
            ("Action sincere to everybody from across.", Seat::C, true),
            ("Action sincere to owner from right.", Seat::D, true),
            ("Action sincere to across from right.", Seat::D, false),
            ("Action sincere to everybody from right.", Seat::D, false),
        ];

        let mut verified = BTreeSet::new();
        for _ in 0..3_000 {
            if owner.window.on_show("balloon") {
                let shown = owner.window.words().join(" ").replace('\n', " ");
                for &(snippet, seat, expect_facing) in &expected_lines {
                    if shown.contains(snippet) {
                        let (at_ease, facing, toward_table) = sincere_bytes(seat_name(seat));
                        let (wanted, unwanted) = match (expect_facing, toward_table) {
                            (true, other) => (facing, other),
                            (false, Some(tbl)) => (tbl, Some(facing)),
                            (false, None) => (facing, None),
                        };
                        assert_eq!(
                            owner.window.wears_picture(seat, wanted),
                            1,
                            "{names:?} {snippet}"
                        );
                        if let Some(other) = unwanted {
                            assert_eq!(
                                owner.window.wears_picture(seat, other),
                                0,
                                "{names:?} {snippet} should not show alternate"
                            );
                        }
                        if snippet == "Oh, that was unkind." {
                            // Advance from balloon 1 to balloon 2 and verify the picture stays.
                            assert!(owner.says("1 of 2"), "{names:?} multi-balloon 1");
                            owner.window.click("next");
                            assert!(owner.says("2 of 2"), "{names:?} multi-balloon 2");
                            assert_eq!(
                                owner.window.wears_picture(seat, wanted),
                                1,
                                "{names:?} multi-balloon 2 kept picture"
                            );
                            if let Some(other) = unwanted {
                                assert_eq!(owner.window.wears_picture(seat, other), 0);
                            }
                            owner.window.click("next");
                            assert!(!owner.window.on_show("balloon"));
                            assert_eq!(
                                owner.window.wears_picture(seat, at_ease),
                                1,
                                "{names:?} returned to at ease after multi-balloon"
                            );
                            verified.insert(snippet);
                            continue;
                        }
                        verified.insert(snippet);
                    }
                }
                if owner.window.on_show("balloon") {
                    owner.window.click("next");
                }
                continue;
            }
            if verified.len() == expected_lines.len() && owner.window.offered().contains(&"check")
                || (verified.len() == expected_lines.len()
                    && owner.window.offered().contains(&"call"))
            {
                break;
            }
            let offered = owner.window.offered();
            let goes_on = ["check", "call", "continue", "buy in", "deal"];
            match goes_on.iter().find(|it| offered.contains(it)) {
                Some(control) => owner.window.click(control),
                None => owner.waits(),
            }
        }
        assert_eq!(
            verified.len(),
            expected_lines.len(),
            "{names:?} verified {verified:?}"
        );

        // Standalone lines at the owner's decision: left seat speaks sincerely to Robin, then to
        // Hedvig, then to everybody; right seat speaks sincerely to Robin and to Hedvig; across
        // speaks sincerely to everybody.
        for (seat, prompt, to, words, expect_facing) in [
            (
                Seat::B,
                format!("{left}, a word?"),
                "Robin",
                "Standalone sincere to owner.",
                true,
            ),
            (
                Seat::B,
                format!("{left}, tell {across}."),
                across,
                "Standalone sincere to another.",
                false,
            ),
            (
                Seat::B,
                format!("{left}, tell the room."),
                "everybody",
                "Standalone sincere to all.",
                false,
            ),
            (
                Seat::D,
                format!("{right}, a word?"),
                "Robin",
                "Right standalone to owner.",
                true,
            ),
            (
                Seat::D,
                format!("{right}, tell {across}."),
                across,
                "Right standalone to another.",
                false,
            ),
            (
                Seat::C,
                format!("{across}, tell the room."),
                "everybody",
                "Across standalone to all.",
                true,
            ),
        ] {
            PLAN.lock().unwrap().insert(
                seat,
                vec![PlanLine {
                    to,
                    words,
                    with_action: false,
                }],
            );
            owner.window.fill("reply", &prompt);
            owner.window.enter();
            while !owner.window.on_show("balloon") {
                owner.waits();
            }
            let shown = owner.window.words().join(" ").replace('\n', " ");
            assert!(
                shown.contains(words),
                "{names:?} standalone {words}: {shown}"
            );
            let (at_ease, facing, toward_table) = sincere_bytes(seat_name(seat));
            let (wanted, unwanted) = match (expect_facing, toward_table) {
                (true, other) => (facing, other),
                (false, Some(tbl)) => (tbl, Some(facing)),
                (false, None) => (facing, None),
            };
            assert_eq!(
                owner.window.wears_picture(seat, wanted),
                1,
                "{names:?} standalone {words}"
            );
            if let Some(other) = unwanted {
                assert_eq!(owner.window.wears_picture(seat, other), 0);
            }
            owner.window.click("next");
            assert_eq!(owner.window.wears_picture(seat, at_ease), 1);
        }

        // Sheet between hands: left speaks sincerely to Robin (faces owner), right speaks
        // sincerely to Hedvig (looks toward table), across speaks sincerely to everybody (her one
        // picture). Both the row tile and miniature table show the right picture (count == 2).
        {
            let mut sheet = SHEET_PLAN.lock().unwrap();
            sheet.insert(Seat::B, "Robin");
            sheet.insert(Seat::C, "everybody");
            sheet.insert(Seat::D, across);
        }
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

        let mut sheet_seen = BTreeSet::new();
        for _ in 0..40 {
            if owner.window.offered().contains(&"next") {
                for (seat, expect_facing) in [(Seat::B, true), (Seat::C, true), (Seat::D, false)] {
                    let (at_ease, facing, toward_table) = sincere_bytes(seat_name(seat));
                    if owner.window.wears_picture(seat, at_ease) == 0 {
                        let (wanted, unwanted) = match (expect_facing, toward_table) {
                            (true, other) => (facing, other),
                            (false, Some(tbl)) => (tbl, Some(facing)),
                            (false, None) => (facing, None),
                        };
                        assert_eq!(
                            owner.window.wears_picture(seat, wanted),
                            2,
                            "sheet {names:?} {seat:?}"
                        );
                        if let Some(other) = unwanted {
                            assert_eq!(owner.window.wears_picture(seat, other), 0);
                        }
                        sheet_seen.insert(seat);
                    }
                }
                owner.window.click("next");
            } else if sheet_seen.len() == 3 {
                break;
            } else if owner.is_awaiting() {
                owner.waits();
            } else {
                owner.window.later(Duration::from_secs(1));
            }
        }
        assert_eq!(
            sheet_seen,
            BTreeSet::from([Seat::B, Seat::C, Seat::D]),
            "sheet sincere {names:?}"
        );

        // Nothing changed for "So far", other sessions' questions, or the private record.
        let so_far = owner.window.lines_in("so far").join("\n");
        assert!(so_far.contains("sincere, to you"), "{so_far}");
        assert!(
            so_far.contains(&format!("sincere, to {across}")),
            "{so_far}"
        );
        assert!(!so_far.contains("sincere-table"), "{so_far}");

        let hedvig_told = owner.sent_to(across).join("\n");
        assert!(hedvig_told.contains("sincere, to Robin"), "{hedvig_told}");
        assert!(hedvig_told.contains("sincere, to you"), "{hedvig_told}");
        assert!(!hedvig_told.contains("sincere-table"), "{hedvig_told}");

        owner.window.click("leave");
        owner.window.click("end it");
        for file in owner.record() {
            assert!(
                file.contains("sincere, to you"),
                "record missing owner sincere"
            );
            assert!(
                file.contains(&format!("sincere, to {across}")),
                "record missing member sincere"
            );
            assert!(
                file.contains("sincere, to everybody"),
                "record missing everybody sincere"
            );
            assert!(!file.contains("sincere-table"));
        }
    }
}
