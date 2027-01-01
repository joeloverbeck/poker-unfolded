//! How the field for words grows with its lines, and what gives way to it.
//!
//! The quotes are from issue #241.

use bevy::prelude::{Rect, Vec2};

use super::moving::{near, seconds};
use super::saying::LONG;
use super::*;
use crate::pieces::Piece;

/// How long the field takes to grow or shrink, and how much of the way it has come after half of that.
const GROWS: f32 = 0.2;
const HALFWAY: f32 = 0.9375;

const NOTHING_WRONG: Vec<String> = Vec::new();

/// The way from one row to the next.
const ROW: f32 = 44.0;

/// More than one row and no more than three, at the table.
pub const THREE_ROWS: &str = "I had a hand like that once, on a night when the snow came through the roof, and \
    I have been sorry about it ever since, which is a long time.";

impl Played {
    fn where_all_stands(&mut self, names: &[&str]) -> Vec<Rect> {
        names.iter().map(|it| self.area_of(it)).collect()
    }

    /// The box of the field has grown by so much from where it stood with a single row, and only upwards.
    #[track_caller]
    fn has_grown_by(&mut self, single: Rect, rows: f32) {
        let now = self.area_of("field");
        assert_eq!(now.max, single.max, "its lower edge stays");
        let grown = single.min.y - now.min.y;
        assert!((grown - rows * ROW).abs() < 1.0, "{rows} rows, not {grown}");
    }
}

/// "The field for words grows softly with its lines. What is typed stands there at once, and the buttons don't move."
#[test]
fn the_field_grows_softly_with_its_lines() {
    let mut hand = known(slowly);
    hand.watch();
    hand.next();
    let buttons = ["fold", "call", "raise", "amount"];
    let stand = hand.where_all_stands(&buttons);
    let single = hand.area_of("field");
    let so_far = hand.area_of("open so far");

    hand.fill("reply", THREE_ROWS);
    hand.on_to(Duration::ZERO);
    hand.has_grown_by(single, 0.0);
    let words = hand.area_of("reply");
    assert!((words.height() - 3.0 * ROW).abs() < 1.0, "{words:?}");
    hand.on_to(seconds(0.5 * GROWS));
    hand.has_grown_by(single, 2.0 * HALFWAY);
    assert_eq!(hand.area_of("reply"), words, "they stand there already");
    let up = so_far.min.y - hand.area_of("open so far").min.y;
    assert!(
        (up - 2.0 * HALFWAY * ROW).abs() < 1.0,
        "it goes along: {up}"
    );
    hand.next();
    hand.has_grown_by(single, 2.0);
    assert_eq!(hand.area_of("reply"), words);
    let up = so_far.min.y - hand.area_of("open so far").min.y;
    assert!((up - 2.0 * ROW).abs() < 1.0, "{up}");

    // The next letter doesn't cut it off.
    hand.fill("reply", "Short.");
    hand.on_to(seconds(0.5 * GROWS));
    hand.has_grown_by(single, 2.0 * (1.0 - HALFWAY));
    hand.keys("x");
    hand.frame();
    hand.has_grown_by(single, 2.0 * (1.0 - HALFWAY));
    hand.next();
    hand.has_grown_by(single, 0.0);
    assert_eq!(hand.where_all_stands(&buttons), stand, "the buttons stay");
    assert_eq!(hand.area_of("open so far"), so_far);
}

/// The words stand where they will stay, but are seen only where the box already is: none of them on the table above it.
#[test]
fn the_box_uncovers_the_rows_that_it_grows_to() {
    let mut hand = known(slowly);
    hand.watch();
    hand.next();
    hand.fill("reply", THREE_ROWS);
    hand.on_to(Duration::ZERO);
    let words = hand.area_of("reply");
    let row = |index: u8| {
        Vec2::new(
            words.center().x,
            words.min.y + (f32::from(index) + 0.5) * ROW,
        )
    };
    let seen = |hand: &mut Played| [0, 1, 2].map(|it| hand.is_seen_at("reply", row(it)));
    assert_eq!(
        seen(&mut hand),
        [false, false, true],
        "the last is typed on"
    );
    for part in [0.05, 0.1, 0.2, 0.4, 0.8] {
        hand.on_to(seconds(part * GROWS));
        let above = hand.area_of("field").min - Vec2::Y;
        let above = Vec2::new(words.center().x, above.y);
        assert!(!hand.is_seen_at("reply", above), "{part}");
    }
    hand.next();
    assert_eq!(seen(&mut hand), [true; 3]);
}

/// Words that are said are gone at once, and the box comes down softly after them.
#[test]
fn the_field_comes_down_softly_once_its_words_are_said() {
    let mut hand = known(slowly);
    hand.watch();
    hand.next();
    let single = hand.area_of("field");
    // The round ends of its board, which lies in it.
    let ends = |hand: &mut Played| {
        let on = hand.area_of("field");
        let pieces = hand.pieces().into_iter();
        let mut boards = pieces.filter(|it| it.piece == Piece::Plate && it.area.min == on.min);
        boards.next().expect("its board").corner
    };
    let round = ends(&mut hand);
    hand.writes("reply", THREE_ROWS);
    hand.has_grown_by(single, 2.0);
    hand.click("say");
    hand.on_to(Duration::ZERO);
    assert_eq!(hand.typed_in("reply"), "");
    hand.has_grown_by(single, 2.0);
    let board = hand.seen_by_name("behind the line");
    assert_eq!(board.len(), 1, "the line above still has its board");
    assert_eq!(board[0].1, 1.0);
    hand.on_to(seconds(0.5 * GROWS));
    hand.has_grown_by(single, 2.0 * (1.0 - HALFWAY));
    let board = hand.seen_by_name("behind the line");
    assert!(0.0 < board[0].1 && board[0].1 < 0.5, "it goes: {board:?}");
    assert!(near(ends(&mut hand), round), "as round as in a single row");
    hand.next();
    hand.has_grown_by(single, 0.0);
    assert_eq!(hand.seen_by_name("behind the line"), []);
    assert!(hand.talk_has(THREE_ROWS));
}

/// A click finishes it, and so does a question that comes up. Nothing moves behind a sheet.
#[test]
fn a_click_has_the_field_stand_at_its_height() {
    for presses in [
        |hand: &mut Played| hand.click("help"),
        |hand: &mut Played| hand.click_at(Vec2::new(1500.0, 1150.0)),
        |hand: &mut Played| hand.presses_the_title_bar(),
    ] {
        let mut hand = known(slowly);
        hand.watch();
        hand.next();
        let single = hand.area_of("field");
        hand.fill("reply", THREE_ROWS);
        hand.on_to(Duration::ZERO);
        hand.has_grown_by(single, 0.0);
        hand.stop_within(Duration::ZERO);
        presses(&mut hand);
        hand.next();
        hand.has_grown_by(single, 2.0);
    }
}

/// "So far" gives way to it, at the table and on the sheet.
#[test]
fn so_far_ends_above_the_field_as_it_grows() {
    let mut hand = known(slowly);
    hand.watch();
    hand.click("open so far");
    hand.next();
    let panel = hand.area_of("so far panel");
    hand.fill("reply", THREE_ROWS);
    hand.on_to(seconds(0.5 * GROWS));
    let halfway = hand.area_of("so far panel");
    assert_eq!(halfway.min, panel.min);
    let shorter = panel.height() - halfway.height();
    assert!((shorter - 2.0 * HALFWAY * ROW).abs() < 1.0, "{shorter}");
    hand.next();
    assert_eq!(hand.unreadable(), NOTHING_WRONG);

    hand.fill("reply", "");
    hand.play_to_the_end(calls);
    let after = hand.table().live_view().moment.hand;
    hand.presses(Press::ToTheSheet { after });
    let single = hand.area_of("field");
    let list = hand.area_of("so far");
    hand.fill("reply", LONG);
    hand.on_to(Duration::ZERO);
    hand.has_grown_by(single, 0.0);
    assert_eq!(hand.area_of("so far"), list);
    hand.next();
    let [field, now] = ["field", "so far"].map(|it| hand.area_of(it));
    let (grown, shorter) = (single.min.y - field.min.y, list.max.y - now.max.y);
    assert!(
        grown > ROW && (grown - shorter).abs() < 1.0,
        "{grown} {shorter}"
    );
    assert_eq!(now.min, list.min);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}
