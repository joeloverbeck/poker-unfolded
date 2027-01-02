//! The pictures that a member brings along, one for each of their faces, and where each is on show.
//!
//! Issue #96 says when a face is worn. `running-evening` decides that and tests it for every case.
//! Here it is the picture that counts. Test pictures are in-memory PNGs whose pixel dimensions
//! distinguish every face and match the painted 1200 × 1502 proportions.

use std::sync::OnceLock;

use bevy::prelude::{Rect, UVec2, Vec2};
use running_evening::{Asks, Expression, Face, Line, State, To};

use super::at_the_table::{as_on_the_board, table_with};
use super::in_the_hall::{a_folder, at_once, tonight, tonight_of};
use super::reacting::everybody_speaks;
use super::*;
use crate::answers::{Says, Wears};
use crate::portraits::{Portrait, Portraits, Reach};
use crate::tonight::{Page, Tonight};

// Exact 1200 × 1502 proportions (`600 × 751` and `1200 × 1502`) for normal faces that assert exact
// layout boxes, plus smaller distinct sizes for faces checked via `wears()`.
const AT_EASE: UVec2 = UVec2::new(600, 751);
const SLY: UVec2 = UVec2::new(1200, 1502);
const EXAMINING: UVec2 = UVec2::new(240, 300);
const BORED: UVec2 = UVec2::new(360, 450);
const THINKING: UVec2 = UVec2::new(160, 200);
const DOZED_OFF: UVec2 = UVec2::new(200, 250);
const SINCERE_FACING: UVec2 = UVec2::new(280, 350);
const SINCERE_TABLE: UVec2 = UVec2::new(320, 400);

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

fn bored_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, BORED)
}

fn thinking_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, THINKING)
}

fn dozed_off_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, DOZED_OFF)
}

pub fn wide_right_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, WIDE_RIGHT)
}

pub fn wide_left_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, WIDE_LEFT)
}

fn another_wide_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, ANOTHER_WIDE)
}

fn sincere_facing_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, SINCERE_FACING)
}

fn sincere_table_png() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    blank_png(&BYTES, SINCERE_TABLE)
}

/// A picture for each face of somebody, with a single sincere picture.
pub fn pictures() -> Portraits {
    Portraits {
        at_ease: Portrait::new(at_ease_png()),
        thinking: Portrait::new(thinking_png()),
        dozed_off: Portrait::new(dozed_off_png()),
        others: [
            (Expression::Sly, Portrait::new(sly_png())),
            (Expression::Examining, Portrait::new(examining_png())),
            (Expression::Bored, Portrait::new(bored_png())),
            (Expression::Sincere, Portrait::new(sincere_facing_png())),
        ]
        .into(),
        only_with_a_line: &[],
        sincere_toward_table: None,
        balloon_further: 0.0,
    }
}

/// A side-seat member's pictures: two for sincere (facing the owner and looking toward the table).
fn side_pictures() -> Portraits {
    Portraits {
        sincere_toward_table: Some(Portrait::new(sincere_table_png())),
        ..pictures()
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
        // She thinks while the cards are still dealt.
        hand.stop_within(SECOND);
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

/// Issue #232: The faces beside a side pot "are those of the moment on show". Calla thinks about Dorn's all-in,
/// and calls.
#[test]
fn the_face_beside_a_side_pot_is_the_one_at_the_table() {
    let table = table_with(Seat::A, [235, 310, 260, 60]);
    // She thinks for longer than it takes until the chips lie in the pan.
    let sends = |question: &Question, refused: u32| {
        let sends = as_on_the_board(question, refused).into_iter();
        sends.map(|(_, reply)| (9 * SECOND, reply)).collect()
    };
    let members = Answers::of(sends, |_| None);
    let mut hand = Played::evening(Underway {
        portraits: [(Seat::C, pictures())].into(),
        ..underway(table, staged_hand::cards(), members)
    });
    while hand.pans().is_empty() {
        hand.goes_on(calls);
    }
    // Once beside the pan, and once at her place.
    assert_eq!(hand.table().waits_for(), Some((Seat::C, State::Thinking)));
    assert_eq!(hand.wears(Seat::C), [THINKING; 2]);
    hand.until_due();
    assert_eq!(hand.wears(Seat::C), [AT_EASE; 2]);
    let faces = hand.pans().remove(0).faces;
    let shown: Vec<&str> = faces.iter().map(|it| &*it.1).collect();
    assert_eq!(shown, ["B", "a portrait", "you"]);
}

/// Issue #234: On Help's page after a hand "the faces are those of the moment when Help was opened". Calla thinks of
/// something to say then, and nothing has come of it after two minutes with the page open.
#[test]
fn the_faces_in_help_after_a_hand_stay_as_they_were_when_it_was_opened() {
    let sends = |question: &Question, refused: u32| match question.asks {
        Asks::Speak if question.seat == Seat::C => Vec::new(),
        _ => slowly(question, refused),
    };
    let mut hand = calla_brings_pictures(sends, |_| None);
    hand.play_to_the_end(calls);
    while hand.wears(Seat::C) != [THINKING] {
        hand.until_due();
    }
    hand.presses(Press::OpenHelp);
    // Once at her place under the page, and once in her row.
    assert_eq!(hand.wears(Seat::C), [THINKING; 2]);
    hand.until_due();
    assert_eq!(hand.table().face(Seat::C), Some(Face::AT_EASE));
    // Everything on show is drawn anew for the question whether to end the evening.
    hand.asks_to_close();
    let mut wears = hand.wears(Seat::C);
    wears.sort_by_key(|it| *it != THINKING);
    assert_eq!(wears, [THINKING, AT_EASE]);
}

/// Issue #234: "Each row has the member's face", also of somebody who has lost everything and gone home since.
/// Nobody asks anything of them any more, so they look as they usually do.
#[test]
fn whoever_has_gone_home_still_has_their_face_in_help_after_the_hand() {
    let leaves = |view: &View| (view.seat == Seat::C).then_some(Afterwards::Leave);
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let deal = cards(["A♣ A♦", "7♣ 2♠", "6♥ 5♥", "8♣ 3♦"], "A♥ J♠ 6♣ K♦ 6♠");
    let mut hand = Played::evening(Underway {
        portraits: [(Seat::C, pictures())].into(),
        ..underway(table, deal, Answers::of(all_in, leaves))
    });
    hand.play_to_the_end(most);
    hand.watch_for(|event| matches!(event, Event::Left { .. }));
    assert_eq!(hand.wears(Seat::C), []);
    hand.presses(Press::OpenHelp);
    assert_eq!(hand.wears(Seat::C), [AT_EASE]);
    let rows = hand.rows_in_help();
    let row = rows.iter().find(|it| it.words[0] == "Calla");
    assert_eq!(row.expect("their row").net(), Some(-200));
}

/// Issue #173: "A member without pictures of their own [...] gets a plain place without a face." Their
/// name stands where it always does, at the table and on the sheet. Issue #206: on the wall they have
/// "a plain place with their name in a frame".
#[test]
fn whoever_brings_no_pictures_has_a_plain_place_with_their_name() {
    let place = a_folder();
    let (mut tonight, _) = tonight(place.path(), at_once, |_| None);
    tonight.members[1][0].portraits = Some(pictures());
    let mut table = Played::in_the_hall(tonight);
    // C is the only one who brings pictures along, and every picture counts here, not only those.
    let pictures_in =
        |table: &mut Played, places: [Rect; 3]| places.map(|it| table.pictures_in(it));
    let on_the_wall = [220.0, 636.0, 1052.0].map(|top| Rect::new(88.0, top, 252.0, top + 214.0));
    assert_eq!(pictures_in(&mut table, on_the_wall), [0, 1, 0], "wall");
    // Without one, the name stands in the frame as well as under it.
    assert_eq!(
        ["Bram", "Calla", "Dorn"].map(|it| table.times(it)),
        [2, 1, 2]
    );
    for (seat, there, sits) in [
        (Seat::B, 0, "Sits at your left tonight."),
        (Seat::C, 1, "Sits across from you tonight."),
        (Seat::D, 0, "Sits at your right tonight."),
    ] {
        table.presses(Press::Open(Page::Of(seat, 0)));
        assert!(table.on_show("portrait") && table.says(sits), "{seat:?}");
        let on_the_page = Rect::new(2036.0, 290.0, 2326.0, 653.0);
        assert_eq!(table.pictures_in(on_the_page), there, "page of {seat:?}");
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
    let on_the_sheet = [1, 2, 3].map(|row| square(86.0, 1093.0 + 152.0 * row as f32, 108.0));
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

/// Issue #276: "A face that came without words shows together with what its member did, never before." It stands at
/// the table and, once the hand is over, "on the sheet between hands and in its small picture of the table". Looking
/// back is as before.
#[test]
fn a_face_stands_at_the_table_and_on_the_sheet_without_a_word() {
    let wears: Wears = |question| match question.asks {
        Asks::Decide(_) => Some(Expression::Sly),
        _ => Some(Expression::Bored),
    };
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let members = Answers::of(slowly, |_| None).who_wear(wears);
    let mut hand = Played::evening(Underway {
        portraits: [(Seat::C, pictures())].into(),
        ..underway(table, staged_hand::cards(), members)
    });
    let mut room = hand.speakers();
    while !matches!(
        hand.table().view().history.last(),
        Some(Event::Acted { seat: Seat::C, .. })
    ) {
        assert_ne!(hand.wears(Seat::C), [SLY], "not before her call");
        hand.stop_within(Duration::ZERO);
        hand.until_due();
        room.play(&mut [0.; 1024]);
        assert!(room.starts().iter().all(|s| s.sound == "pot-in"));
        hand.next();
    }
    assert_eq!(hand.wears(Seat::C), [SLY]);
    assert!(!hand.on_show("balloon") && !hand.on_show("next"));
    hand.presses(Press::Earlier);
    assert_eq!(hand.wears(Seat::C), [AT_EASE]);
    hand.presses(Press::BackToNow);
    assert_eq!(hand.wears(Seat::C), [SLY]);

    hand.plays_up_to_the_sheet(calls);
    while hand.wears(Seat::C) != [BORED; 2] {
        // She is asked for a word, and has none.
        assert!([[SLY; 2], [THINKING; 2]].contains(&hand.wears(Seat::C)[..].try_into().unwrap()));
        hand.until_due();
        room.play(&mut [0.; 1024]);
        assert!(room.starts().is_empty());
    }
    assert!(hand.table().at_the_sheet());
}

/// Spec #275: "Sincere at a side seat, to me and to somebody else, and then a standing face: three different
/// pictures, in the right order." Dorn sits at the right, and speaks before the flop and on it.
#[test]
fn a_standing_face_follows_either_sincere_picture() {
    let says: Says = |question| {
        let to = match question.view.board.len() {
            0 => To::Member(Seat::A),
            3 => To::Member(Seat::B),
            _ => return None,
        };
        let says = question.seat == Seat::D && matches!(question.asks, Asks::Decide(_));
        says.then(|| Line {
            to,
            words: "On my honour.".to_owned(),
            expression: Expression::Sincere,
        })
    };
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let members = Answers::of(slowly, |_| None).who_say(says);
    let members = members.who_wear(|_| Some(Expression::Sly));
    let mut hand = Played::evening(Underway {
        portraits: [(Seat::D, side_pictures())].into(),
        ..underway(table, staged_hand::cards(), members)
    });
    for sincere in [SINCERE_FACING, SINCERE_TABLE] {
        while !hand.on_show("balloon") {
            hand.goes_on(calls);
        }
        assert_eq!(hand.wears(Seat::D), [sincere]);
        hand.read();
        assert_eq!(hand.wears(Seat::D), [SLY]);
    }
}

/// Issue #276: "No picture is late the first time that it is worn, also when everybody changes their face within
/// one hand." Each is there before the moment that brings it on show.
#[test]
fn every_picture_is_there_before_it_is_worn() {
    let wears: Wears = |question| {
        Some(match question.view.board.len() {
            0 => Expression::Sly,
            _ => Expression::Bored,
        })
    };
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let members = Answers::of(slowly, |_| None).who_wear(wears);
    let hand = underway(table, staged_hand::cards(), members);
    let mut hand = Played::evening(all_bring_pictures(hand));
    let members = [Seat::B, Seat::C, Seat::D];
    let mut worn = members.map(|seat| (seat, vec![AT_EASE]));
    while !hand.table().hand_is_over() {
        let faces = [(SLY, sly_png()), (BORED, bored_png())];
        let faces = faces.into_iter().chain([(THINKING, thinking_png())]);
        let ready: Vec<(Seat, UVec2)> = members
            .into_iter()
            .flat_map(|seat| faces.clone().map(move |(size, bytes)| (seat, size, bytes)))
            .filter(|&(seat, _, bytes)| hand.has_ready(seat, bytes))
            .map(|(seat, size, _)| (seat, size))
            .collect();
        hand.goes_on(calls);
        for (seat, before) in &mut worn {
            let wears = hand.wears(*seat)[0];
            if !before.contains(&wears) {
                assert!(ready.contains(&(*seat, wears)), "{seat:?} wears {wears}");
                before.push(wears);
            }
        }
    }
    assert!(worn.iter().all(|(_, it)| it.len() == 4), "{worn:?}");
}

/// The same as they sit down, all three with a face of their choice.
#[test]
fn the_first_picture_is_there_before_anybody_sits_down() {
    let place = a_folder();
    let members = Answers::of(slowly, |_| None).who_come(at_once);
    let (mut tonight, _) = tonight_of(place.path(), members.who_wear(|_| Some(Expression::Sly)));
    for seat in &mut tonight.members {
        seat[0].portraits = Some(pictures());
    }
    let mut table = Played::in_the_hall(tonight);
    table.writes("your name", "Robin");
    table.presses(Press::SitDown);
    for seat in [Seat::B, Seat::C, Seat::D] {
        assert_eq!(table.wears(seat), [], "{seat:?} has not sat down yet");
        assert!(table.has_ready(seat, sly_png()), "{seat:?}");
        assert!(table.has_ready(seat, bored_png()), "{seat:?}");
    }
    while table.wears(Seat::D).is_empty() {
        table.until_due();
    }
    assert_eq!(table.wears(Seat::D), [SLY]);
}

/// The same when somebody is woken while a line of somebody else waits to be read. Of the one who begins to think
/// then, every picture is wanted, and of the one who spoke the next.
#[test]
fn the_face_after_a_line_is_there_although_somebody_else_begins_to_think() {
    fn says_after_the_hand(question: &Question) -> Option<Line> {
        let speaks = question.asks == Asks::Speak && question.seat != Seat::B;
        speaks.then(|| Line {
            to: To::Table,
            words: "Quiet tonight.".to_owned(),
            expression: Expression::Sly,
        })
    }
    fn bram_ends_after_the_hand(question: &Question) -> Option<Duration> {
        let speaks = question.asks == Asks::Speak && question.session == 1;
        (question.seat == Seat::B && speaks).then_some(SECOND)
    }
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::B);
    let members = Answers::of(slowly, |_| None).who_say(says_after_the_hand);
    let members = members.who_doze(bram_ends_after_the_hand, |_, _| Some((SECOND, Ok(()))));
    let members = members.who_wear(|question| match question.asks {
        Asks::Speak => Some(Expression::Bored),
        _ => Some(Expression::AtEase),
    });
    let hand = underway(table, staged_hand::cards(), members);
    let mut hand = Played::evening(all_bring_pictures(hand));
    hand.plays_up_to_the_sheet(calls);
    while !(hand.on_show("wake") && hand.table().unread().is_some()) {
        match hand.table().unread() {
            Some(_) => hand.read(),
            None => hand.until_due(),
        }
    }
    let speaker = hand.table().unread().expect("a line").by;
    hand.presses(Press::Wake(Seat::B));
    while hand.wears(Seat::B) != [THINKING; 2] {
        hand.until_due();
    }
    assert!(hand.has_ready(speaker, bored_png()));
    hand.read();
    assert_eq!(hand.wears(speaker), [BORED; 2]);
}

/// In the hall the wall and the page have the face at ease. At the table C greets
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
    assert_eq!(table.wears(Seat::C), [AT_EASE; 2]);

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
    portrait_rect(left, old_top - width * (62.0 / 1200.0), width)
}

/// A 1200 × 1502 portrait from its left edge, top and width.
const fn portrait_rect(left: f32, top: f32, width: f32) -> Rect {
    Rect {
        min: Vec2::new(left, top),
        max: Vec2::new(left + width, top + width * (1502.0 / 1200.0)),
    }
}

/// Round 6 fills an opening with the standard portrait, centred and 12% down, and draws that 1.22
/// times as large about a point 22% down. This is the opening of 164 × 214 in the frame that hangs
/// here.
const fn in_the_frame(left: f32, top: f32) -> Rect {
    portrait_rect(left + 18.0 - 22.3, top + 18.0 - 10.4, 208.6)
}

/// The same for the page, whose opening is 290 × 363 at 2036, 290.
const ON_THE_PAGE: Rect = portrait_rect(2036.0 - 31.9, 290.0 - 17.6, 353.8);

/// The three places of `art/rounds/05-overhaul/README.md#places`.
pub const SELECTED_PLACES: [(Seat, Rect); 3] = [
    (Seat::B, portrait_rect(-70.0, 98.0, 850.0)),
    (Seat::C, portrait_rect(1176.0, 186.0, 720.0)),
    (Seat::D, portrait_rect(2292.0, 98.0, 850.0)),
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

/// Checks the room against `expected_room` and the three table portraits in physical pixels
/// against the places of round 5 scaled to that room. At 3072 × 1728 (scale 1), Taffy rounds
/// fractional coordinates (from 1502/1200) to whole physical pixels (at most 1 px per edge).
fn assert_table_portraits(hand: &mut Played, expected_room: Rect, tolerance: f32, context: &str) {
    let room = hand.room_area();
    assert_rect_within(room, expected_room, tolerance, &format!("room {context}"));
    let scale = room.width() / crate::paint::STILL.x;
    assert!(scale > 0.0, "{context}: the room has no size: {room:?}");
    assert!(
        (room.height() / crate::paint::STILL.y - scale).abs() < 1e-3,
        "{context}: the room keeps 16:9 proportions: {room:?}"
    );
    for (seat, expected) in SELECTED_PLACES {
        let areas = hand.portrait_areas(seat);
        assert_eq!(areas.len(), 1, "{context} {seat:?}: {areas:?}");
        let expected_physical = Rect {
            min: room.min + expected.min * scale,
            max: room.min + expected.max * scale,
        };
        assert_rect_within(
            areas[0],
            expected_physical,
            tolerance,
            &format!("{context} {seat:?}"),
        );
    }
}

/// Issue #182: "All three members at the place and size of round 5."
#[test]
fn the_three_portraits_stand_at_the_places_of_round_5() {
    let full_still = Rect::from_corners(Vec2::ZERO, crate::paint::STILL);

    let mut hand = Played::evening(all_bring_pictures(shuffled(0, slowly)));
    assert_table_portraits(&mut hand, full_still, 1.0, "on the selected still");
}

/// Issue #182: "From back to front: the room, the portraits, the table's edge and felt, then
/// everything else. No portrait's lower edge can be seen."
#[test]
fn the_table_lies_over_the_lower_edge_of_every_portrait() {
    let mut hand = Played::evening(all_bring_pictures(shuffled(0, slowly)));
    for deals in [false, true] {
        if deals {
            hand.watch();
        }
        assert_eq!(hand.first_drawn(), ["room", "B", "C", "D", "table"]);
        for (seat, _) in SELECTED_PLACES {
            assert!(hand.ends_behind_the_table(seat), "{seat:?}");
        }
    }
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
        let expected_room = Rect::from_corners(expected_origin, expected_origin + expected_size);
        let label = format!("{width}x{height}@{scale_factor}");
        assert_table_portraits(&mut hand, expected_room, 1.0, &label);
    }
}

/// Issue #182: "Balloons stand beside their speaker, cover no face and no other member's name, and
/// can be read on." Which places no face reaches into was measured on all portraits.
/// `balloon_place` names the tip of an ear and the bits of a horn that do, and the fur under a
/// pointer.
#[test]
fn balloons_stand_beside_the_three_portraits() {
    let full_still = Rect::from_corners(Vec2::ZERO, crate::paint::STILL);
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let members = Answers::of(slowly, |_| None).who_say(everybody_speaks);
    let hand = underway(table, staged_hand::cards(), members);
    let mut hand = Played::evening(all_bring_pictures(hand));
    // C decides first, then D, and B after the owner's call.
    for (seat, expected_balloon, points_left) in [
        (Seat::C, Rect::new(644.0, 170.0, 1284.0, 610.0), false),
        (Seat::D, Rect::new(1732.0, 216.0, 2372.0, 656.0), false),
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

/// Issue #266: a balloon stands where its speaker's own face needs it. Somebody with a wide head
/// has theirs further away, and nobody else's moves for that.
#[test]
fn a_wide_head_has_its_balloon_further_away() {
    let wide = |balloon_further| Portraits {
        balloon_further,
        ..pictures()
    };
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let members = Answers::of(slowly, |_| None).who_say(everybody_speaks);
    let mut hand = Played::evening(Underway {
        portraits: [
            (Seat::B, wide(80.0)),
            (Seat::C, pictures()),
            (Seat::D, wide(30.0)),
        ]
        .into(),
        ..underway(table, staged_hand::cards(), members)
    });
    // C decides first, then D, and B after the owner's call.
    for (seat, left) in [(Seat::C, 644.0), (Seat::D, 1702.0), (Seat::B, 682.0)] {
        while !hand.on_show("balloon") {
            hand.goes_on(calls);
        }
        assert_eq!(hand.area_of("balloon").min.x, left, "{seat:?}");
        hand.read();
    }
}

/// Issue #206 & #180: on the wall and on a member's page a face lies in its frame as the page of
/// round 6 draws it, and on the sheet between hands it is cut from the same place of the picture as
/// before.
#[test]
fn the_wall_the_page_and_the_sheet_keep_their_portrait_places() {
    let place = a_folder();
    let (tonight, _) = tonight(place.path(), at_once, |_| None);
    let mut hall = Played::in_the_hall(with_faces(tonight));
    for (top, seat) in [(202.0, Seat::B), (618.0, Seat::C), (1034.0, Seat::D)] {
        hall.presses(Press::Open(Page::Of(seat, 0)));
        let areas = hall.portrait_areas(seat);
        assert_eq!(areas.len(), 2, "in the hall for {seat:?}: {areas:?}");
        let framed = in_the_frame(70.0, top);
        assert_rect_within(areas[0], framed, 1.0, &format!("wall {seat:?}"));
        assert_rect_within(areas[1], ON_THE_PAGE, 1.0, &format!("page {seat:?}"));
    }

    let mut hand = Played::evening(all_bring_pictures(shuffled(0, slowly)));
    hand.plays_up_to_the_sheet(calls);
    for (row_index, seat) in [(1, Seat::B), (2, Seat::C), (3, Seat::D)] {
        let areas = hand.portrait_areas(seat);
        assert_eq!(areas.len(), 1, "sheet row for {seat:?}: {areas:?}");
        let row_top = 1077.0 + 152.0 * row_index as f32;
        let expected_row = painted_rect(64.0 + 22.0 - 20.0, row_top + 16.0 - 18.0, 149.0);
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

    let widen = |base: Rect, width: f32, source_width: f32, reach: Reach| -> Rect {
        let extra = width * (source_width - 1200.0) / 1200.0;
        match reach {
            Reach::Right => Rect::new(base.min.x, base.min.y, base.max.x + extra, base.max.y),
            Reach::Left => Rect::new(base.min.x - extra, base.min.y, base.max.x, base.max.y),
        }
    };

    // C (1502×1502 left, +181.2 px left), D (1440×1502 left, +170 px left), B (1349×1502 right).
    let expected_wide = [
        (
            Seat::C,
            widen(SELECTED_PLACES[1].1, 720.0, 1502.0, Reach::Left),
            SELECTED_PLACES[1].1,
        ),
        (
            Seat::D,
            widen(SELECTED_PLACES[2].1, 850.0, 1440.0, Reach::Left),
            SELECTED_PLACES[2].1,
        ),
        (
            Seat::B,
            widen(SELECTED_PLACES[0].1, 850.0, 1349.0, Reach::Right),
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
    // anchored so the 108 × 108 tile cuts the exact same head region as for a 1200 × 1502 face.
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
            let (row_index, seat, source_width, reach, table_index, table_width) = match by {
                Seat::B => (1, Seat::B, 1349.0, Reach::Right, 0, 850.0),
                Seat::C => (2, Seat::C, 1502.0, Reach::Left, 1, 720.0),
                Seat::D => (3, Seat::D, 1440.0, Reach::Left, 2, 850.0),
                Seat::A => continue,
            };
            let row_top = 1077.0 + 152.0 * row_index as f32;
            let base = painted_rect(64.0 + 22.0 - 20.0, row_top + 16.0 - 18.0, 149.0);
            let expected = widen(base, 149.0, source_width, reach);
            let areas = hand.portrait_areas(seat);
            assert_eq!(areas.len(), 1, "sheet wide {seat:?}");
            assert_rect_within(areas[0], expected, 1.0, &format!("sheet wide {seat:?}"));

            // And in the small picture of the table on the sheet.
            let picture = hand.area_of("picture");
            let scale = picture.width() / crate::paint::STILL.x;
            let wide_table = widen(
                SELECTED_PLACES[table_index].1,
                table_width,
                source_width,
                reach,
            );
            let expected_mini = Rect::new(
                picture.min.x + wide_table.min.x * scale,
                picture.min.y + wide_table.min.y * scale,
                picture.min.x + wide_table.max.x * scale,
                picture.min.y + wide_table.max.y * scale,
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

    // In the hall too, a wide portrait is cut like the others inside every clipped opening.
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
    let areas = hall.portrait_areas(Seat::B);
    for (area, base, standard, what) in [
        (areas[0], in_the_frame(70.0, 202.0), 208.6, "wall"),
        (areas[1], ON_THE_PAGE, 353.8, "page"),
    ] {
        let expected = widen(base, standard, 1349.0, Reach::Right);
        assert_rect_within(area, expected, 1.0, &format!("{what} wide right"));
    }

    hall.presses(Press::Open(Page::Of(Seat::C, 0)));
    let areas = hall.portrait_areas(Seat::C);
    for (area, base, standard, what) in [
        (areas[0], in_the_frame(70.0, 618.0), 208.6, "wall"),
        (areas[1], ON_THE_PAGE, 353.8, "page"),
    ] {
        let expected = widen(base, standard, 1502.0, Reach::Left);
        assert_rect_within(area, expected, 1.0, &format!("{what} wide left"));
    }
}

/// Checks that `seat` is wearing the expected sincere picture (`facing_owner` vs toward-table)
/// and not the alternate picture.
fn assert_sincere_picture(hand: &mut Played, seat: Seat, expect_facing: bool, context: &str) {
    let (expected_size, expected_bytes, other_bytes) = if expect_facing {
        (SINCERE_FACING, sincere_facing_png(), sincere_table_png())
    } else {
        (SINCERE_TABLE, sincere_table_png(), sincere_facing_png())
    };
    assert_eq!(hand.wears(seat), [expected_size], "{context}");
    assert_eq!(hand.wears_picture(seat, expected_bytes), 1, "{context}");
    assert_eq!(hand.wears_picture(seat, other_bytes), 0, "{context}");
}

/// Issue #213: at a side seat (left or right), sincere faces the owner only when the line is said
/// to the owner by name; otherwise it looks toward the table. Across the table, the one sincere
/// picture always shows. Holds for lines said with an action and lines said by themselves.
#[test]
fn sincere_faces_the_owner_only_when_spoken_to_them_at_a_side_seat() {
    use std::sync::Mutex;

    // Each seat says sincere lines to:
    //   1) the owner alone (`Member(Seat::A)`)
    //   2) another member (`Member(other)`)
    //   3) everybody (`Table`)
    //   4) several members including the owner (`Members([Seat::A, other])`)
    static PLAN: Mutex<std::collections::BTreeMap<Seat, Vec<To>>> =
        Mutex::new(std::collections::BTreeMap::new());

    fn next_line(question: &Question, want_action: bool) -> Option<Line> {
        let is_action = matches!(question.asks, Asks::Decide(_));
        if is_action != want_action {
            return None;
        }
        let mut plan = PLAN.lock().unwrap();
        let queue = plan.get_mut(&question.seat)?;
        let to = queue.first().cloned()?;
        queue.remove(0);
        Some(Line {
            to,
            words: "I mean that.".to_owned(),
            expression: Expression::Sincere,
        })
    }

    let action_says: Says = |question| next_line(question, true);
    let standalone_says: Says = |question| next_line(question, false);

    let cases = |seat: Seat| -> Vec<(To, bool)> {
        let other = match seat {
            Seat::B => Seat::C,
            Seat::C => Seat::D,
            Seat::D => Seat::B,
            Seat::A => unreachable!(),
        };
        vec![
            (To::Member(Seat::A), true),
            (To::Member(other), false),
            (To::Table, false),
            (To::Members(vec![Seat::A, other]), false),
        ]
    };

    let open_table = |says: Says| {
        let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
        let members = Answers::of(slowly, |_| None).who_say(says);
        Played::evening(Underway {
            portraits: [
                (Seat::B, side_pictures()),
                (Seat::C, pictures()),
                (Seat::D, side_pictures()),
            ]
            .into(),
            ..underway(table, staged_hand::cards(), members)
        })
    };

    // Action lines: queue one listener case at a time for each seat and play decisions.
    let mut hand = open_table(action_says);
    for case_index in 0..4 {
        {
            let mut plan = PLAN.lock().unwrap();
            plan.clear();
            for seat in [Seat::B, Seat::C, Seat::D] {
                plan.insert(seat, vec![cases(seat)[case_index].0.clone()]);
            }
        }
        let mut checked = std::collections::BTreeSet::new();
        while checked.len() < 3 {
            if hand.on_show("balloon") {
                let unread = hand.table().unread().expect("action sincere line").clone();
                if unread.with_action {
                    let (_, facing_at_side) = cases(unread.by)[case_index];
                    let expect_facing = unread.by == Seat::C || facing_at_side;
                    assert_sincere_picture(
                        &mut hand,
                        unread.by,
                        expect_facing,
                        &format!("action {:?} to {:?}", unread.by, unread.to),
                    );
                    checked.insert(unread.by);
                }
                hand.read();
            } else if hand.table().hand_is_over() {
                hand.plays_up_to_the_sheet(calls);
                hand.presses(Press::Deal {
                    after: hand.table().view().moment.hand,
                });
            } else {
                hand.goes_on(calls);
            }
        }
    }

    // Standalone lines: reach the owner's decision, then address each seat in turn so every
    // sincere line comes from Asks::Speak rather than an action.
    PLAN.lock().unwrap().clear();
    let mut hand = open_table(standalone_says);
    while hand.table().choices().is_none() {
        hand.goes_on(calls);
    }
    for (seat, name) in [(Seat::B, "Bram"), (Seat::C, "Calla"), (Seat::D, "Dorn")] {
        for (to, facing_at_side) in cases(seat) {
            PLAN.lock().unwrap().insert(seat, vec![to.clone()]);
            hand.writes("reply", &format!("{name}, a word?"));
            hand.enter();
            hand.next();
            while !hand.on_show("balloon") {
                hand.until_due();
            }
            let unread = hand.table().unread().expect("standalone sincere line");
            assert_eq!((unread.by, unread.with_action), (seat, false));
            let expect_facing = seat == Seat::C || facing_at_side;
            assert_sincere_picture(
                &mut hand,
                seat,
                expect_facing,
                &format!("standalone {seat:?} to {to:?}"),
            );
            hand.read();
            assert_eq!(hand.wears(seat), [AT_EASE]);
        }
    }
}

/// Issue #213: a multi-balloon sincere line keeps the same picture through all its balloons;
/// before and after it, faces are as today, and looking back returns to at ease and back again.
#[test]
fn sincere_keeps_the_same_picture_across_balloons_and_returns_to_normal() {
    const LONG_WORDS: &str = "Oh, that was unkind. I had such plans for those chips. A new coat. \
                              A small boat, perhaps. Deal again.";
    assert_eq!(crate::talk::balloons(LONG_WORDS).len(), 2);

    fn sincere_long(question: &Question, to: To) -> Option<Line> {
        (question.seat == Seat::B && question.asks == Asks::Speak).then(|| Line {
            to,
            words: LONG_WORDS.to_owned(),
            expression: Expression::Sincere,
        })
    }

    let cases: [(&str, Says, UVec2, &'static [u8]); 3] = [
        (
            "to owner",
            |q| sincere_long(q, To::Member(Seat::A)),
            SINCERE_FACING,
            sincere_facing_png(),
        ),
        (
            "to member",
            |q| sincere_long(q, To::Member(Seat::C)),
            SINCERE_TABLE,
            sincere_table_png(),
        ),
        (
            "to table",
            |q| sincere_long(q, To::Table),
            SINCERE_TABLE,
            sincere_table_png(),
        ),
    ];

    for (label, says_to, expected_size, expected_bytes) in cases {
        let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
        let members = Answers::of(slowly, |_| None).who_say(says_to);
        let mut hand = Played::evening(Underway {
            portraits: [(Seat::B, side_pictures())].into(),
            ..underway(table, staged_hand::cards(), members)
        });
        while hand.table().choices().is_none() {
            hand.goes_on(calls);
        }
        assert_eq!(hand.wears(Seat::B), [AT_EASE]);

        hand.writes("reply", "Bram, tell me.");
        hand.enter();
        hand.next();
        assert_eq!(hand.wears(Seat::B), [THINKING], "before line ({label})");

        while !hand.on_show("balloon") {
            hand.until_due();
        }
        assert_eq!(hand.wears(Seat::B), [expected_size], "balloon 1 ({label})");
        assert_eq!(hand.wears_picture(Seat::B, expected_bytes), 1);

        // Looking back restores at ease; returning to now keeps the same sincere picture.
        hand.presses(Press::Earlier);
        assert_eq!(hand.wears(Seat::B), [AT_EASE]);
        hand.presses(Press::BackToNow);
        assert_eq!(hand.wears(Seat::B), [expected_size]);

        // Advance to balloon 2: same picture stays on show.
        hand.read();
        assert!(hand.on_show("balloon"), "second balloon ({label})");
        assert_eq!(hand.wears(Seat::B), [expected_size], "balloon 2 ({label})");
        assert_eq!(hand.wears_picture(Seat::B, expected_bytes), 1);

        // Advance past the last balloon: returns immediately to at ease.
        hand.read();
        assert!(!hand.on_show("balloon"));
        assert_eq!(hand.wears(Seat::B), [AT_EASE], "after line ({label})");
    }
}

/// Issue #213: on the sheet between hands, both the row tile and the small picture of the table
/// follow the listener for sincere lines.
#[test]
fn sincere_follows_the_listener_on_the_sheet_between_hands() {
    let sheet_sincere: Says = |question| {
        if question.asks != Asks::Speak || question.view.settlement.is_none() {
            return None;
        }
        let to = match question.seat {
            Seat::B => To::Member(Seat::A),
            Seat::C => To::Table,
            Seat::D => To::Member(Seat::C),
            Seat::A => return None,
        };
        Some(Line {
            to,
            words: "After the hand.".to_owned(),
            expression: Expression::Sincere,
        })
    };

    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let members = Answers::of(slowly, |_| None).who_say(sheet_sincere);
    let mut hand = Played::evening(Underway {
        portraits: [
            (Seat::B, side_pictures()),
            (Seat::C, pictures()),
            (Seat::D, side_pictures()),
        ]
        .into(),
        ..underway(table, staged_hand::cards(), members)
    });
    hand.plays_up_to_the_sheet(calls);

    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..30 {
        if let Some(unread) = hand.table().unread().cloned() {
            let (expected_size, expected_bytes) = match unread.by {
                Seat::B => (SINCERE_FACING, sincere_facing_png()),
                Seat::C => (SINCERE_FACING, sincere_facing_png()),
                Seat::D => (SINCERE_TABLE, sincere_table_png()),
                Seat::A => unreachable!(),
            };
            assert_eq!(
                hand.wears(unread.by),
                [expected_size, expected_size],
                "sheet {:?} to {:?}",
                unread.by,
                unread.to
            );
            assert_eq!(hand.wears_picture(unread.by, expected_bytes), 2);
            seen.insert(unread.by);
            hand.read();
            assert_eq!(hand.wears(unread.by), [AT_EASE, AT_EASE]);
        } else if hand.table().due().is_some() {
            hand.until_due();
        } else {
            break;
        }
    }
    assert_eq!(
        seen,
        std::collections::BTreeSet::from([Seat::B, Seat::C, Seat::D])
    );
}

/// Issue #213: "A member who brings only one sincere picture shows that one to everybody."
#[test]
fn a_side_member_with_one_sincere_picture_shows_it_to_everybody() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static TURN: AtomicUsize = AtomicUsize::new(0);
    TURN.store(0, Ordering::SeqCst);

    let one_picture_talk: Says = |question| {
        if question.seat != Seat::B || question.asks != Asks::Speak {
            return None;
        }
        let to = match TURN.fetch_add(1, Ordering::SeqCst) % 3 {
            0 => To::Member(Seat::A),
            1 => To::Member(Seat::C),
            _ => To::Table,
        };
        Some(Line {
            to,
            words: "One picture only.".to_owned(),
            expression: Expression::Sincere,
        })
    };

    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let members = Answers::of(slowly, |_| None).who_say(one_picture_talk);
    let mut hand = Played::evening(Underway {
        portraits: [(Seat::B, pictures())].into(),
        ..underway(table, staged_hand::cards(), members)
    });
    while hand.table().choices().is_none() {
        hand.goes_on(calls);
    }
    let mut listeners = Vec::new();
    for _ in 0..3 {
        hand.writes("reply", "Bram?");
        hand.enter();
        hand.next();
        while !hand.on_show("balloon") {
            hand.until_due();
        }
        listeners.push(hand.table().unread().expect("sincere line").to.clone());
        assert_eq!(hand.wears(Seat::B), [SINCERE_FACING]);
        assert_eq!(hand.wears_picture(Seat::B, sincere_facing_png()), 1);
        hand.read();
    }
    assert_eq!(
        listeners,
        [To::Member(Seat::A), To::Member(Seat::C), To::Table]
    );
}
