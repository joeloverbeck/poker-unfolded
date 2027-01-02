//! Issues #180, #213, #209, #227, #266 and #278 to #282: all painted portraits of the real members
//! unpack as WebP images in the owner's program, keep head and shoulders at the same place across
//! faces, and let Petronella's "worried", Hedvig's "examining" and all of Gottlieb's and Gundula's
//! reach further to their side at the table, in the small picture of the table and on the sheet
//! between hands. At the table the edge of it hides the lower edge of every portrait, and no
//! balloon lies over anybody, but for the tip of an ear where Leopold is annoyed, a part of the far
//! horn or its ribbon where Gundula is furious or sad, and the fur on Gottlieb's far shoulder. At a
//! side seat, sincere faces the owner only when said to the owner by name, and looks toward the
//! table otherwise.

use std::sync::Mutex;

use bevy::prelude::{Rect, UVec2, Vec2};
use running_evening::Expression;
use serde_json::json;

use super::stand_ins::answer;
use super::*;

const STANDARD: UVec2 = UVec2::new(1200, 1502);
const PETRONELLA_WORRIED: UVec2 = UVec2::new(1349, 1502);
const HEDVIG_EXAMINING: UVec2 = UVec2::new(1502, 1502);

/// How large this member's face at ease is, and all others that don't reach out further.
fn usual_size(name: &str) -> UVec2 {
    match name {
        // Their shoulders are broader (#226, #265).
        "Gottlieb" => UVec2::new(1380, 1502),
        "Gundula" => UVec2::new(1280, 1502),
        _ => STANDARD,
    }
}

/// Where a usual face of this member lies when a standard one lies here, so wide.
fn usual_area(name: &str, base: Rect, width: f32) -> Rect {
    widen(base, width, usual_size(name).x as f32, Reach::Right)
}

const fn painted_rect(left: f32, old_top: f32, width: f32) -> Rect {
    portrait_at(left, old_top - width * (62.0 / 1200.0), width)
}

/// A portrait of this width from here on, clipped or not.
const fn portrait_at(left: f32, top: f32, width: f32) -> Rect {
    let height = width * (1502.0 / 1200.0);
    Rect {
        min: Vec2::new(left, top),
        max: Vec2::new(left + width, top + height),
    }
}

const TABLE_B: Rect = portrait_at(-70.0, 98.0, 850.0);
const TABLE_C: Rect = portrait_at(1176.0, 186.0, 720.0);
const TABLE_D: Rect = portrait_at(2292.0, 98.0, 850.0);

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

/// In place of whom a line is to: the face is worn from then on, and nothing is said.
const WITHOUT_A_WORD: &str = "without a word";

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
        if to == WITHOUT_A_WORD {
            reply["face_from_then_on"] = json!(face);
            return Some(reply);
        }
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

/// In the hall, every real member's face at ease unpacks at its size and lands in the exact
/// cropped boxes. At the table, all portraits of all the members (23 for Hedvig across, and 24 for
/// each side-seat member, or 18 while the quiet ones are missing) unpack and align, with
/// Petronella's "worried" keeping its left edge and Hedvig's "examining" beginning 181 px further
/// left.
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
        (
            ["Lucian", "Hedvig", "Leopold"],
            [
                (Seat::B, vec![("at ease", "everybody")]),
                (Seat::C, vec![("at ease", "everybody")]),
                (
                    Seat::D,
                    faces_with_first("eyes on the exits", ["eyes on the exits", "both ears up"]),
                ),
            ],
        ),
        (
            ["Gottlieb", "Hedvig", "Casimir"],
            [
                (
                    Seat::B,
                    faces_with_first(
                        "delighted outrage",
                        ["licking the pencil", "delighted outrage"],
                    ),
                ),
                (Seat::C, vec![("at ease", "everybody")]),
                (Seat::D, vec![("at ease", "everybody")]),
            ],
        ),
        (
            ["Gundula", "Hedvig", "Casimir"],
            [
                (
                    Seat::B,
                    faces_with_first(
                        "over the rim of her mug",
                        ["over the rim of her mug", "a gentle no"],
                    ),
                ),
                // Gundula's balloon reaches furthest towards Hedvig, who wears each of her faces
                // that can stand while it is on show.
                (Seat::C, {
                    let all = faces_with_first("at ease", ["an examining look", "a flat stare"]);
                    let need_a_line = ["laughing", "surprised", "sincere"];
                    all.into_iter()
                        .filter(|(face, _)| !need_a_line.contains(face))
                        .map(|(face, _)| (face, WITHOUT_A_WORD))
                        .collect()
                }),
                (Seat::D, vec![("at ease", "everybody")]),
            ],
        ),
    ] {
        let cycles: Vec<Seat> = seat_faces
            .iter()
            .filter(|(_, faces)| faces.len() > 1 && faces[0].1 != WITHOUT_A_WORD)
            .map(|&(seat, _)| seat)
            .collect();
        let mut owner = opens_for(names);
        owner.waits_until_it_says("Everybody is here");

        // Hall: every member's face at ease has its size, and stands where round 6 has it.
        for (row, seat) in [Seat::B, Seat::C, Seat::D].into_iter().enumerate() {
            owner.reads_about(names[row]);
            // Everybody who takes this seat on the wall, and the open page.
            let on_the_wall = CLUB.seats[row].iter().map(|it| it.name);
            let sizes = |of: Vec<UVec2>| {
                let mut of: Vec<_> = of.iter().map(|it| it.to_array()).collect();
                of.sort_unstable();
                of
            };
            let theirs = on_the_wall.chain([names[row]]).map(usual_size).collect();
            let worn = owner.window.wears(seat);
            assert_eq!(sizes(worn), sizes(theirs), "hall {names:?} {seat:?}");
            let areas = owner.window.portrait_areas(seat);
            let there = CLUB.seats[row].len();
            assert_eq!(areas.len(), there + 1, "hall areas {seat:?}");
            for place in 0..there {
                let (left, top) = (70.0 + 232.0 * place as f32, 202.0 + 416.0 * row as f32);
                // The opening begins 18 inside the frame, and the picture reaches beyond it.
                let framed = portrait_at(left + 18.0 - 22.3, top + 18.0 - 10.4, 208.6);
                let side = ["left", "across", "right"][row];
                let under = owner.window.under_frame(&format!("{side} {}", place + 1));
                let framed = usual_area(&under[0], framed, 208.6);
                assert!(
                    areas.iter().any(|&a| rect_within(a, framed, 1.0)),
                    "on the wall {seat:?}: {areas:?} vs {framed:?}"
                );
            }
            let expected_page = portrait_at(2036.0 - 31.9, 290.0 - 17.6, 353.8);
            let expected_page = usual_area(names[row], expected_page, 353.8);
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
            for ((seat, mut list), name) in seat_faces.into_iter().zip(names) {
                if list.len() > 1 {
                    // To whom the first of them is, or that it comes without a word.
                    let to = list[0].1;
                    let quiet = quiet_faces(name).iter().map(|&face| (face, to));
                    list.splice(0..0, quiet);
                }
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
                (Seat::B, usual_area(names[0], TABLE_B, 850.0), 1),
                (Seat::C, TABLE_C, 2),
                (Seat::D, TABLE_D, 3),
            ] {
                let size_at_ease = usual_size(names[row - 1]);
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
                        assert_eq!(size, size_at_ease, "{names:?} {seat:?}");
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
                        assert_eq!(size, size_at_ease, "sheet {names:?} {seat:?}");
                        usual_area(names[row - 1], sheet_base, 149.0)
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
                // When Leopold is annoyed his ears reach furthest, and the tip of one goes under.
                let an_ear = names[2] == "Leopold" && owner.says("annoyed");
                let is_the_ear =
                    |&(seat, pixels): &(Seat, usize)| an_ear && seat == Seat::D && pixels <= 2_000;
                // The pointer at the left ends on the fur of Gottlieb's far shoulder.
                let is_the_fur = |&(seat, pixels): &(Seat, usize)| {
                    names[0] == "Gottlieb" && seat == Seat::B && pixels <= 600
                };
                // Gundula's head is the widest. Where she is furious or sad, a part of her far horn or
                // its ribbon goes under. Hedvig's tilted head and raised hand leave her no more room.
                let of_the_horn = match names[0] == "Gundula" {
                    true if owner.says("furious") => 8_500,
                    true if owner.says("sad") => 1_300,
                    _ => 0,
                };
                let is_the_horn =
                    |&(seat, pixels): &(Seat, usize)| seat == Seat::B && pixels <= of_the_horn;
                assert!(
                    covered
                        .iter()
                        .all(|it| is_the_ear(it) || is_the_fur(it) || is_the_horn(it)),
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
                Some(control) => {
                    owner.window.click(control);
                    // What somebody said meanwhile comes on show once the sheet is there. "Deal" would skip it.
                    if *control == "continue" {
                        owner.window.later(Duration::from_millis(20));
                    }
                }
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
        for (seat, name, table_box) in [
            (Seat::B, names[0], usual_area(names[0], TABLE_B, 850.0)),
            (Seat::C, names[1], TABLE_C),
            (Seat::D, names[2], TABLE_D),
        ] {
            let worn = owner.window.wears(seat);
            assert_eq!(worn, [usual_size(name)], "dozed off {seat:?}");
            assert_rect_within(
                owner.window.portrait_areas(seat)[0],
                table_box,
                1.0,
                &format!("dozed off {seat:?}"),
            );
        }
        // All portraits of whoever said a line with each face, with the quiet ones if they have them,
        // and the face at ease of everybody else in the row.
        for (index, seat, portraits) in [(0, Seat::B, 18), (1, Seat::C, 17), (2, Seat::D, 18)] {
            if !cycles.contains(&seat) {
                continue; // Another evening goes through these faces.
            }
            let quiet = quiet_faces(names[index]).len();
            let others = CLUB.seats[index].len() - 1;
            assert_eq!(
                owner.window.unpacked_count(seat),
                portraits + quiet + others,
                "{names:?} {seat:?}"
            );
        }
    }
}

/// Advances play until the sheet between hands opens, clicking "continue" as soon as it appears.
pub fn play_to_sheet(owner: &mut Owner) {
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
    play_to_sheet(&mut owner);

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

/// A club member's built-in `at_ease` and sincere portrait bytes.
struct SincerePictures {
    at_ease: &'static [u8],
    facing: &'static [u8],
    toward_table: Option<&'static [u8]>,
}

fn sincere_pictures(name: &str) -> SincerePictures {
    let it = member_called(name);
    let facing = it
        .portraits
        .others()
        .find(|(face, _)| *face == Expression::Sincere)
        .expect("sincere")
        .1
        .bytes;
    SincerePictures {
        at_ease: it.portraits.at_ease.bytes,
        facing,
        toward_table: it.portraits.sincere_toward_table.map(|p| p.bytes),
    }
}

/// Checks that `seat` (`name`) wears the right sincere picture (`expected_count` times: 1 at the
/// table, 2 on the sheet) and never the alternate sincere picture.
fn assert_wears_sincere(
    owner: &mut Owner,
    seat: Seat,
    name: &str,
    expect_facing: bool,
    expected_count: usize,
    context: &str,
) {
    let pics = sincere_pictures(name);
    let (wanted, unwanted) = match (expect_facing, pics.toward_table) {
        (true, other) => (pics.facing, other),
        (false, Some(toward_table)) => (toward_table, Some(pics.facing)),
        (false, None) => panic!("{name} has no toward-table sincere picture"),
    };
    assert_eq!(
        owner.window.wears_picture(seat, wanted),
        expected_count,
        "{context}"
    );
    if let Some(other) = unwanted {
        assert_eq!(
            owner.window.wears_picture(seat, other),
            0,
            "{context} should not show alternate"
        );
    }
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

    // Every member still has one "sincere" among the expressions that they choose from.
    for (seat_idx, client) in [
        (0, Client::ClaudeCode),
        (1, Client::Codex),
        (2, Client::ClaudeCode),
    ] {
        for character in CLUB.seats[seat_idx] {
            let offered = member(character, client);
            assert_eq!(
                offered
                    .faces
                    .all()
                    .filter(|&face| face == Expression::Sincere)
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
                        let speaker = seat_name(seat);
                        assert_wears_sincere(
                            &mut owner,
                            seat,
                            speaker,
                            expect_facing,
                            1,
                            &format!("{names:?} {snippet}"),
                        );
                        if snippet == "Oh, that was unkind." {
                            // Advance from balloon 1 to balloon 2 and verify the picture stays.
                            assert!(owner.says("1 of 2"), "{names:?} multi-balloon 1");
                            owner.window.click("next");
                            assert!(owner.says("2 of 2"), "{names:?} multi-balloon 2");
                            assert_wears_sincere(
                                &mut owner,
                                seat,
                                speaker,
                                expect_facing,
                                1,
                                &format!("{names:?} multi-balloon 2 kept picture"),
                            );
                            owner.window.click("next");
                            assert!(!owner.says("2 of 2"), "{names:?} read to its end");
                            assert_eq!(
                                owner
                                    .window
                                    .wears_picture(seat, sincere_pictures(speaker).at_ease),
                                1,
                                "{names:?} returned to at ease after multi-balloon"
                            );
                        }
                        verified.insert(snippet);
                        break;
                    }
                }
                // The next line may be here already.
                if owner.window.words().join(" ").replace('\n', " ") == shown {
                    owner.window.click("next");
                }
                continue;
            }
            let offered = owner.window.offered();
            if verified.len() == expected_lines.len()
                && (offered.contains(&"check") || offered.contains(&"call"))
            {
                break;
            }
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
        for (seat, owner_line, to, words, expect_facing) in [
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
            owner.window.fill("reply", &owner_line);
            owner.window.enter();
            while !owner.window.on_show("balloon") {
                owner.waits();
            }
            let shown = owner.window.words().join(" ").replace('\n', " ");
            assert!(
                shown.contains(words),
                "{names:?} standalone {words}: {shown}"
            );
            let speaker = seat_name(seat);
            assert_wears_sincere(
                &mut owner,
                seat,
                speaker,
                expect_facing,
                1,
                &format!("{names:?} standalone {words}"),
            );
            owner.window.click("next");
            assert_eq!(
                owner
                    .window
                    .wears_picture(seat, sincere_pictures(speaker).at_ease),
                1
            );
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
        play_to_sheet(&mut owner);

        let mut sheet_seen = BTreeSet::new();
        for _ in 0..40 {
            if owner.window.offered().contains(&"next") {
                for (seat, expect_facing) in [(Seat::B, true), (Seat::C, true), (Seat::D, false)] {
                    let speaker = seat_name(seat);
                    if owner
                        .window
                        .wears_picture(seat, sincere_pictures(speaker).at_ease)
                        == 0
                    {
                        assert_wears_sincere(
                            &mut owner,
                            seat,
                            speaker,
                            expect_facing,
                            2,
                            &format!("sheet {names:?} {seat:?}"),
                        );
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
