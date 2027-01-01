//! How what scrolls glides to its place.
//!
//! The quotes are from issue #241.

use bevy::input::ButtonState::{Pressed, Released};
use bevy::text::TextEdit;

use super::in_the_hall::{self, a_folder, at_once, keep};
use super::moving::seconds;
use super::talking::{calla_and_bram, chatter, who_say};
use super::*;

/// How long it glides, and how much of the way it has come after half of that.
const GLIDES: f32 = 0.25;
const HALFWAY: f32 = 0.9375;

/// The heights of a line in "So far" on the sheet and in the owner's own words.
const LINE: f32 = 60.0;
const OWN_LINE: f32 = 52.0;

impl Played {
    /// Turns the wheel, and stops at the first moment of what comes of it.
    fn first_moment_of_the_wheel(&mut self, over: &str, notches: f32) {
        self.stop_within(Duration::ZERO);
        self.turn_the_wheel(over, notches);
    }

    fn until_a_line_waits(&mut self) {
        while !self.waits_to_be_read() {
            self.until_due();
        }
    }
}

#[track_caller]
fn assert_near(is: f32, should_be: f32) {
    assert!((is - should_be).abs() < 1.0, "{is}, not {should_be}");
}

/// A hand whose talk is longer than its place on the sheet.
fn at_a_long_talk() -> Played {
    let mut hand = who_say(chatter);
    hand.goes_to_the_sheet();
    assert!(hand.on_show("so far scrollbar"));
    hand
}

/// "Scrolling glides with the wheel".
#[test]
fn the_wheel_has_a_column_glide() {
    let mut hand = at_a_long_talk();
    let end = hand.scrolled("so far");
    hand.first_moment_of_the_wheel("so far", -2.0);
    assert_near(hand.scrolled("so far"), end);
    hand.on_to(seconds(0.5 * GLIDES));
    let halfway = end - 2.0 * LINE * HALFWAY;
    assert_near(hand.scrolled("so far"), halfway);

    // The next notch goes on from there, and leads a line further than the last one.
    hand.first_moment_of_the_wheel("so far", -1.0);
    assert_near(hand.scrolled("so far"), halfway);
    hand.next();
    assert_near(hand.scrolled("so far"), end - 3.0 * LINE);
    assert!(!hand.frame(), "nothing moves");

    // A click finishes it, as it finishes everything.
    hand.first_moment_of_the_wheel("so far", 1.0);
    assert_near(hand.scrolled("so far"), end - 3.0 * LINE);
    hand.stop_within(Duration::ZERO);
    let list = hand.area_of("so far");
    hand.click_at(list.center());
    hand.next();
    assert_near(hand.scrolled("so far"), end - 2.0 * LINE);
}

/// A touchpad counts in pixels, and moves a column as the fingers do.
#[test]
fn a_touchpad_moves_a_column_at_once() {
    let mut hand = at_a_long_talk();
    let end = hand.scrolled("so far");
    hand.stop_within(Duration::ZERO);
    hand.on_the_touchpad("so far", -25.0);
    assert_near(hand.scrolled("so far"), end - 25.0);
}

/// "'So far''s jump to the latest entry" glides, for whoever reads the end. In no picture does it leap ahead. Whoever
/// reads further up stays there.
#[test]
fn so_far_glides_to_the_latest_entry() {
    let mut hand = at_a_long_talk();
    hand.until_a_line_waits();
    // How much of the latest entry still lies below what shows. A line is an entry once it is read.
    let lacks = |hand: &mut Played| {
        let last = hand.texts_in("so far").pop().expect("an entry").0;
        last.max.y - hand.area_of("so far").max.y
    };
    let rest = lacks(&mut hand);
    hand.stop_within(Duration::ZERO);
    hand.read();
    let mut lacked = vec![lacks(&mut hand) - rest];
    assert!(
        lacked[0] > 0.5 * LINE,
        "it is there, and out of sight: {lacked:?}"
    );
    for moved in 1..25 {
        hand.on_to(seconds(0.01 * moved as f32));
        lacked.push(lacks(&mut hand) - rest);
    }
    assert!(lacked.is_sorted_by(|one, next| one >= next), "{lacked:?}");
    assert!(lacked[2] > 1.0, "it takes its time: {lacked:?}");
    hand.next();
    assert_near(lacks(&mut hand), rest);

    hand.until_a_line_waits();
    hand.turn_the_wheel("so far", -3.0);
    let read = hand.scrolled("so far");
    hand.stop_within(Duration::ZERO);
    hand.read();
    assert_near(hand.scrolled("so far"), read);
    hand.next();
    assert_near(hand.scrolled("so far"), read);
}

/// "A dragged scrollbar follows the hand without delay." A press beside the part that moves goes on by a page, and
/// glides.
#[test]
fn a_dragged_scrollbar_follows_the_hand_without_delay() {
    let mut hand = at_a_long_talk();
    hand.turn_the_wheel("so far", -100.0);
    assert_eq!(hand.scrolled("so far"), 0.0);
    let bar = hand.area_of("so far scrollbar");
    let at = |y: f32| bevy::math::Vec2::new(bar.center().x, bar.min.y + y);
    hand.move_to(at(6.0));
    hand.mouse(Pressed);
    let mut before = 0.0;
    for down in [20.0, 60.0, 100.0] {
        hand.move_to(at(6.0 + down));
        hand.frame();
        let now = hand.scrolled("so far");
        assert!(now > before, "{down} down: {now} after {before}");
        assert!(!hand.frame(), "nothing moves after it");
        assert_near(hand.scrolled("so far"), now);
        before = now;
    }
    hand.mouse(Released);
    hand.next();
    assert_near(hand.scrolled("so far"), before);

    hand.turn_the_wheel("so far", -100.0);
    hand.click_at(at(bar.height() - 6.0));
    hand.on_to(Duration::ZERO);
    assert_near(hand.scrolled("so far"), 0.0);
    hand.next();
    assert!(hand.scrolled("so far") > 100.0, "a page");
}

/// A column that comes on show stands at its place while the sheet still grows, and can be scrolled by then.
#[test]
fn what_has_just_opened_does_not_glide() {
    let mut hand = who_say(calla_and_bram);
    hand.reads_up_to(4);
    hand.play_to_the_end(calls);
    hand.click("open so far");
    hand.next();
    let (place, end) = (hand.area_of("so far"), hand.scrolled("so far"));
    assert!(end > 0.0);
    hand.click("close so far");
    hand.next();
    hand.click("open so far");
    hand.on_to(Duration::ZERO);
    assert_near(hand.scrolled("so far"), end);
    hand.move_to(place.center());
    hand.turns_the_wheel(-1.0);
    hand.next();
    assert_near(hand.scrolled("so far"), end - 40.0);
}

/// The owner's own words in the hall glide by the wheel and by "the keys", and follow the scrollbar.
#[test]
fn the_owners_words_glide_by_the_wheel_and_the_keys() {
    let place = a_folder();
    let lines: Vec<String> = (1..=30).map(|line| format!("line {line}")).collect();
    keep(place.path(), "Robin", &lines.join("\n"));
    let mut hall = in_the_hall::hall(place.path(), at_once);
    let (words, bar) = ("your introduction", "your introduction scrollbar");
    assert_eq!(hall.scrolled_in(words), 0.0);
    hall.first_moment_of_the_wheel(words, 2.0);
    assert_near(hall.scrolled_in(words), 0.0);
    hall.on_to(seconds(0.5 * GLIDES));
    assert_near(hall.scrolled_in(words), 2.0 * OWN_LINE * HALFWAY);
    hall.next();
    assert_near(hall.scrolled_in(words), 2.0 * OWN_LINE);

    // The caret is at the end, out of sight.
    let end = 18.0 * OWN_LINE;
    hall.edits(words, [TextEdit::Left(false)]);
    hall.on_to(Duration::ZERO);
    assert_near(hall.scrolled_in(words), 2.0 * OWN_LINE);
    hall.on_to(seconds(0.5 * GLIDES));
    let halfway = 2.0 * OWN_LINE + HALFWAY * (end - 2.0 * OWN_LINE);
    assert_near(hall.scrolled_in(words), halfway);
    hall.next();
    assert_near(hall.scrolled_in(words), end);

    let bar = hall.area_of(bar);
    let at = |y: f32| bevy::math::Vec2::new(bar.center().x, y);
    hall.move_to(at(bar.max.y - 6.0));
    hall.mouse(Pressed);
    hall.move_to(at(bar.max.y - 66.0));
    hall.frame();
    hall.frame();
    let dragged = hall.scrolled_in(words);
    assert!(dragged < end - 30.0, "{dragged}");
    hall.later(seconds(0.5));
    assert_near(hall.scrolled_in(words), dragged);
    hall.mouse(Released);

    // A page glides, and so does the part of the scrollbar that moves.
    hall.edits(words, [TextEdit::TextStart(false)]);
    hall.next();
    let thumb = hall.thumb_of("your introduction scrollbar");
    hall.click_at(at(bar.max.y - 6.0));
    hall.on_to(Duration::ZERO);
    assert_eq!(hall.thumb_of("your introduction scrollbar"), thumb);
    hall.next();
    assert!(hall.scrolled_in(words) > 5.0 * OWN_LINE, "a page");
    assert!(hall.thumb_of("your introduction scrollbar").min.y > thumb.min.y + 10.0);
}
