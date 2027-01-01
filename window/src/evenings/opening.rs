//! How Help and the other sheets grow out of the button that opens them and go back into it, and how a warning
//! opens in its place.
//!
//! The quotes are from issue #241, and the numbers from
//! `art/rounds/08-pot-and-movement/movement-around-it.mp4` and the page it was filmed from.

use bevy::prelude::{Rect, Vec2};

use super::moving::{near, seconds};
use super::*;
use crate::opening::Sheet;
use crate::played::LaidSheet;

/// How long a sheet takes to open, and to close.
const OPENS: f32 = 0.4;
const CLOSES: f32 = 0.24;

/// Help's sheet at rest, and the middle of the button that opens it.
const HELP: Rect = Rect {
    min: Vec2::new(438.0, 14.0),
    max: Vec2::new(2634.0, 1364.0),
};
const HELPS_BUTTON: Vec2 = Vec2::new(459.0, 1407.0);

/// The worked cards at the owner's first decision, where nothing moves.
fn to_decide() -> Played {
    let mut hand = known(plays_anything_slowly);
    hand.watch();
    hand.next();
    assert!(!hand.moves());
    hand
}

/// Calls after more time than any sheet takes.
fn plays_anything_slowly(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    vec![(9 * SECOND, reply(question, calls))]
}

impl LaidSheet {
    /// Whether so much is seen of it, and so much of its veil if it has one.
    fn is_seen(&self, there: f32, veil: f32) -> bool {
        let near = |one: f32, other: f32| (one - other).abs() < 0.01;
        near(self.there, there) && self.veil.is_none_or(|it| near(it, veil))
    }
}

impl Played {
    fn sheet(&mut self, which: Sheet) -> LaidSheet {
        let sheet = self.sheet_on_show(which);
        sheet.unwrap_or_else(|| panic!("{which:?} is not on show"))
    }

    /// Clicks this and stays at the first moment of what that begins.
    fn first_moment_after(&mut self, control: &str) {
        self.click(control);
        self.on_to(Duration::ZERO);
    }

    /// This sheet grows out of this point to where it lies at rest, and goes back there. It says where that is.
    fn grows_out_of(&mut self, which: Sheet, button: Vec2, [opens, closes]: [&str; 2]) -> Rect {
        assert_eq!(self.sheet_on_show(which), None);
        self.first_moment_after(opens);
        let first = self.sheet(which);
        assert!(first.is_seen(0.0, 0.0), "{first:?}");
        self.on_to(seconds(0.25 * OPENS));
        let quarter = self.sheet(which);
        self.on_to(seconds(0.95 * OPENS));
        let late = self.sheet(which);
        self.next();
        let rest = self.sheet(which);
        assert!(rest.is_seen(1.0, 1.0), "{rest:?}");
        // By a quarter of its time it has come most of the way, and it lands softly.
        for (seen, large) in [(first, 0.06), (quarter, 0.703), (late, 1.0)] {
            self.is_drawn_around(button, &seen, &rest, large);
        }
        assert!(quarter.is_seen(0.75, 0.156), "{quarter:?}");

        self.first_moment_after(closes);
        assert_eq!(self.sheet(which), rest, "it goes from where it lay");
        self.on_to(seconds(0.5 * CLOSES));
        let halfway = self.sheet(which);
        self.is_drawn_around(button, &halfway, &rest, 0.53);
        assert!(halfway.is_seen(1.0, 0.5), "{halfway:?}");
        self.on_to(seconds(0.9 * CLOSES));
        let last = self.sheet(which);
        assert!(last.is_seen(0.3, 0.028), "{last:?}");
        self.next();
        assert_eq!(self.sheet_on_show(which), None, "it has gone");
        rest.area
    }

    /// It is drawn so large while this point of it stays where it is.
    fn is_drawn_around(&self, point: Vec2, seen: &LaidSheet, rest: &LaidSheet, large: f32) {
        let is = seen.area.size() / rest.area.size();
        assert!((is - large).abs().max_element() < 0.005, "{is}: {seen:?}");
        for (corner, at_rest) in [
            (seen.area.min, rest.area.min),
            (seen.area.max, rest.area.max),
        ] {
            let there = point + (at_rest - point) * is;
            assert!(there.distance(corner) < 1.5, "{corner} for {there}");
        }
    }
}

/// "Help grows from its button in 0.4 seconds and goes back in 0.24, during a hand, while looking back and after a
/// hand."
#[test]
fn help_grows_out_of_its_button_and_goes_back_into_it() {
    let mut hand = to_decide();
    let button = hand.area_of("help").center();
    assert!(near(button, HELPS_BUTTON), "{button}");
    let clicks = ["help", "close help"];
    let lies = hand.grows_out_of(Sheet::Help, HELPS_BUTTON, clicks);
    assert_eq!(lies, HELP, "during a hand");

    hand.click("look back");
    hand.next();
    assert!(hand.table().looking_back().is_some());
    let lies = hand.grows_out_of(Sheet::Help, HELPS_BUTTON, clicks);
    assert_eq!(lies, HELP, "while looking back");
    hand.click("back to now");
    hand.next();

    hand.play_to_the_end(calls);
    hand.next();
    let lies = hand.grows_out_of(Sheet::Help, HELPS_BUTTON, clicks);
    assert_eq!(lies, HELP, "after a hand");
}

/// "'So far', the paused board and the question before leaving do the same from their own buttons."
#[test]
fn every_other_sheet_grows_out_of_its_own_button() {
    let mut hand = to_decide();
    for (which, clicks) in [
        (Sheet::SoFar, ["open so far", "close so far"]),
        (Sheet::Paused, ["pause", "resume"]),
    ] {
        let button = hand.area_of(clicks[0]).center();
        hand.grows_out_of(which, button, clicks);
    }
    // The button "So far" stands elsewhere then.
    hand.click("look back");
    hand.next();
    let button = hand.area_of("open so far").center();
    hand.grows_out_of(Sheet::SoFar, button, ["open so far", "close so far"]);
    hand.click("back to now");
    hand.next();

    hand.play_to_the_end(calls);
    let after = hand.table().live_view().moment.hand;
    hand.presses(Press::ToTheSheet { after });
    for (which, clicks) in [
        (Sheet::Paused, ["pause", "resume"]),
        (Sheet::Question, ["leave", "stay"]),
    ] {
        let button = hand.area_of(clicks[0]).center();
        hand.grows_out_of(which, button, clicks);
    }
}

/// "A question that no button opened, as when the window is closed by its title bar, opens in its place."
#[test]
fn a_question_that_no_button_opened_comes_in_its_place() {
    let mut hand = to_decide();
    hand.stop_within(seconds(0.25 * OPENS));
    hand.presses_the_title_bar();
    let quarter = hand.sheet(Sheet::Question);
    hand.next();
    let rest = hand.sheet(Sheet::Question);
    let moved = quarter.area.center().distance(rest.area.center());
    assert!(moved < 5.0, "it is there already: {moved}");
    let large = quarter.area.size() / rest.area.size();
    assert!(large.min_element() > 0.9, "{large}");
    assert!(quarter.is_seen(0.75, 0.156), "{quarter:?}");
    assert!(rest.is_seen(1.0, 1.0), "{rest:?}");
    hand.first_moment_after("stay");
    hand.on_to(seconds(0.5 * CLOSES));
    let halfway = hand.sheet(Sheet::Question);
    let moved = halfway.area.center().distance(rest.area.center());
    assert!(moved < 5.0, "it goes where it stood: {moved}");
    hand.next();
    assert_eq!(hand.sheet_on_show(Sheet::Question), None);
}

/// It comes over whatever still opens, and nothing goes on moving behind it.
#[test]
fn a_question_has_what_still_opens_behind_it_come_to_rest() {
    let mut hand = to_decide();
    hand.fill("amount", "3");
    hand.next();
    hand.first_moment_after("raise");
    assert_eq!(hand.controls_on_their_way("warning")[0].there, 0.0);
    hand.stop_within(Duration::ZERO);
    hand.presses_the_title_bar();
    assert_eq!(hand.controls_on_their_way("warning")[0].there, 1.0);
    hand.next();
    hand.later(crate::JUST_NOW);
    hand.click("stay");
    hand.next();

    hand.later(crate::JUST_NOW);
    hand.first_moment_after("help");
    hand.on_to(seconds(0.25 * OPENS));
    hand.stop_within(Duration::ZERO);
    hand.presses_the_title_bar();
    assert!(hand.sheet(Sheet::Question).is_seen(0.0, 0.0), "it begins");
    let help = hand.sheet(Sheet::Help);
    assert!(help.is_seen(1.0, 1.0), "{help:?}");
    assert!(near(help.area.min, HELP.min) && near(help.area.max, HELP.max));
}

/// Once its words are said, the field gets lower while "So far" goes. That stays as it lay, and only gets smaller.
#[test]
fn so_far_goes_as_it_lay_while_the_field_gets_lower() {
    let mut hand = to_decide();
    hand.click("open so far");
    hand.next();
    hand.fill("reply", super::growing::THREE_ROWS);
    hand.next();
    let lay = hand.sheet(Sheet::SoFar);
    hand.first_moment_after("say");
    assert!(!hand.table().so_far_open);
    assert_eq!(hand.sheet(Sheet::SoFar), lay);
}

/// The pots on Help's page after a hand come and go with the rest of it, and with all their chips.
#[test]
fn the_chips_in_help_are_as_faint_as_their_sheet() {
    let mut hand = known(slowly);
    hand.play_to_the_end(calls);
    hand.next();
    hand.first_moment_after("help");
    for part in [0.0, 0.1, 0.25] {
        hand.on_to(seconds(part * OPENS));
        let there = hand.sheet(Sheet::Help).there;
        let chips = hand.chips_seen_in("pot in help");
        assert!(!chips.is_empty() && there < 1.0);
        assert!(chips.iter().all(|it| *it == there), "{chips:?} {there}");
        let others = hand.chips_seen_in("pot");
        assert!(others.iter().all(|it| *it == 1.0), "on the table");
    }
    hand.next();
    assert!(
        hand.chips_seen_in("pot in help")
            .iter()
            .all(|it| *it == 1.0)
    );
}

/// A picture can take longer than a sheet takes to open. What is clicked meanwhile is still found in its place.
#[test]
fn a_click_after_a_very_slow_picture_finds_its_button() {
    let mut hand = to_decide();
    hand.click("help");
    hand.next();
    let close = hand.area_of("close help").center();
    hand.click("close help");
    hand.next();
    hand.first_moment_after("help");
    hand.pass(SECOND);
    hand.click_at(close);
    hand.next();
    assert!(!hand.table().help_open);
}

/// Any press finishes what opens or comes, also one that does nothing else.
#[test]
fn a_press_finishes_a_warning_that_opens() {
    let mut hand = to_decide();
    hand.fill("amount", "3");
    hand.next();
    hand.first_moment_after("raise");
    hand.stop_within(Duration::ZERO);
    hand.click_at(Vec2::new(1500.0, 1150.0));
    hand.next();
    assert_eq!(hand.controls_on_their_way("warning")[0].there, 1.0);
}

/// "Everything on a sheet can be used as soon as it is there, and closing it needs no wait." "Opening and closing
/// quickly ends as the last press says."
#[test]
fn a_sheet_can_be_used_and_closed_before_it_has_grown() {
    let mut hand = to_decide();
    hand.click("help");
    hand.next();
    let close = hand.area_of("close help").center();
    hand.click("close help");
    hand.next();

    hand.first_moment_after("help");
    hand.on_to(seconds(0.1 * OPENS));
    assert!(hand.sheet(Sheet::Help).area.width() < 0.6 * HELP.width());
    hand.click_at(close);
    hand.next();
    assert!(!hand.table().help_open, "where the button will stand");
    assert_eq!(hand.sheet_on_show(Sheet::Help), None);

    // The table is in reach again from the first moment.
    hand.click("help");
    hand.next();
    hand.first_moment_after("close help");
    assert!(hand.sheet_on_show(Sheet::Help).is_some(), "it still goes");
    assert!(!hand.on_show("close help") && !hand.on_show("help sheet"));
    let before = hand.position();
    hand.click("call");
    hand.stop_within(Duration::ZERO);
    hand.next();
    assert_eq!(hand.position(), before + 1, "the call is placed");
    assert_eq!(hand.sheet_on_show(Sheet::Help), None, "a press finishes it");

    // Quickly one after the other, each in a frame of its own or not.
    hand.next();
    let button = hand.area_of("open so far").center();
    for (presses, ends_open) in [(2, false), (3, true), (2, true), (1, false)] {
        for _ in 0..presses {
            hand.click_at(button);
            hand.frame();
        }
        hand.next();
        assert_eq!(hand.table().so_far_open, ends_open, "{presses} presses");
        assert_eq!(hand.on_show("so far panel"), ends_open);
    }
}

/// "A press that was meant for what lay there before does nothing new, as today."
#[test]
fn nothing_under_a_sheet_that_grows_can_be_pressed() {
    let mut hand = to_decide();
    let there = hand.position();
    let call = hand.area_of("call").center();
    for (which, opens, back) in [
        (Sheet::Help, "help", Press::CloseHelp),
        (Sheet::Paused, "pause", Press::Resume),
    ] {
        let button = hand.area_of(opens).center();
        for second in [button, call] {
            hand.first_moment_after(opens);
            hand.on_to(seconds(0.1 * OPENS));
            hand.click_at(second);
            hand.next();
            assert!(hand.sheet_on_show(which).is_some(), "{which:?} stays open");
            hand.does(back);
            assert_eq!(hand.sheet_on_show(which), None);
            assert_eq!(hand.position(), there, "nothing is placed");
        }
    }
    // The member at the right lies under the panel.
    let under = hand.area_of("open so far").center() - Vec2::new(300.0, 200.0);
    hand.first_moment_after("open so far");
    hand.on_to(seconds(0.1 * OPENS));
    let panel = hand.sheet(Sheet::SoFar).area;
    assert!(!panel.contains(under), "it is not drawn there yet");
    hand.click_at(under);
    hand.next();
    assert!(hand.table().so_far_open);
    assert!(hand.sheet(Sheet::SoFar).area.contains(under));
}

/// "A warning, such as why nothing was placed, opens softly in its place."
#[test]
fn a_warning_opens_softly_in_its_place() {
    let mut hand = to_decide();
    assert!(!hand.on_show("warning"));
    hand.fill("amount", "3");
    hand.next();
    hand.first_moment_after("raise");
    assert!(hand.says("Not placed"), "it is there at once");
    let first = hand.controls_on_their_way("warning");
    assert_eq!(first[0].there, 0.0);
    hand.on_to(seconds(0.25 * OPENS));
    let quarter = hand.controls_on_their_way("warning")[0];
    assert!((quarter.there - 0.75).abs() < 0.01 && quarter.large > 0.9);
    hand.next();
    let rest = hand.controls_on_their_way("warning")[0];
    assert_eq!((rest.there, rest.large), (1.0, 1.0));

    // The same once more is there already.
    hand.stop_within(Duration::ZERO);
    hand.click("raise");
    hand.next();
    assert_eq!(hand.controls_on_their_way("warning"), [rest]);

    // Another comes in its place.
    hand.fill("reply", "write to me at a@b.example");
    hand.enter();
    hand.on_to(Duration::ZERO);
    assert!(hand.says("Not said"));
    assert_eq!(hand.controls_on_their_way("warning")[0].there, 0.0);
    hand.next();

    // One that is there already does not open again as the owner comes back to it.
    hand.click("look back");
    hand.next();
    assert!(!hand.on_show("warning"));
    hand.stop_within(Duration::ZERO);
    hand.click("to now");
    hand.next();
    assert_eq!(hand.controls_on_their_way("warning")[0].there, 1.0);
}
