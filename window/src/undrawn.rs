//! The window's own app without a display, for the tests of a program that brings its own members to
//! an evening. A test sets its clock, presses its controls by their names and reads what it says.

use std::time::Duration;

use bevy::prelude::{Rect, UVec2};
use poker_unfolded::Seat;
use running_evening::Bell;

use crate::played::Played;
use crate::tonight::Tonight;

pub struct Undrawn(Played);

impl Undrawn {
    /// The club's hall. Its clock stands still until [`Self::later`], and goes on by itself only while
    /// something moves.
    pub fn in_the_hall(tonight: Tonight) -> Self {
        Undrawn(Played::in_the_hall(tonight))
    }

    /// Lets this much time pass at once, and then shows what the window shows. No time at all is
    /// what passes when an answer wakes the window. What moves then takes more time.
    pub fn later(&mut self, time: Duration) {
        self.0.later(time);
    }

    /// Lets time pass up to when the evening goes on by itself, and until what moves then has come to rest.
    pub fn until_due(&mut self) {
        self.0.until_due();
    }

    /// Whoever plays the members rings this when there is something to hear, in place of what wakes
    /// a window on a display.
    pub fn rings(&mut self, bell: Bell) {
        self.0.rings(bell);
    }

    /// Clicks the control with this name, which has to be on show, and lets the moment pass in which
    /// another click would still count for what was there before. What the click has set moving takes some of
    /// that time.
    pub fn click(&mut self, control: &str) {
        let clicked = self.0.now();
        self.0.click(control);
        self.0.next();
        let passed = self.0.now() - clicked;
        self.0.later(crate::JUST_NOW.saturating_sub(passed));
    }

    /// The controls on show that a click does something to.
    pub fn offered(&mut self) -> Vec<&'static str> {
        self.0.offered()
    }

    /// Whether the table's edge hides the lower edge of the portrait at this place.
    pub fn ends_behind_the_table(&mut self, seat: Seat) -> bool {
        self.0.ends_behind_the_table(seat)
    }

    /// Whose portraits the balloon on show lies over, and over how many of their pixels.
    pub fn covered_by_the_balloon(&mut self) -> Vec<(Seat, usize)> {
        self.0.covered_by_the_balloon()
    }

    /// Whether a named part of the window is on show.
    pub fn on_show(&mut self, name: &str) -> bool {
        self.0.on_show(name)
    }

    /// Every line of words on show, wherever it stands.
    pub fn words(&mut self) -> Vec<String> {
        self.0.words()
    }

    /// Types this in place of what stands in a field.
    pub fn fill(&mut self, field: &str, words: &str) {
        self.0.fill(field, words);
        self.0.next();
    }

    /// Presses Enter in the field that has the keyboard.
    pub fn enter(&mut self) {
        self.0.enter();
        self.0.next();
    }

    /// Whether all three actions at the owner's decision look closed.
    pub fn buttons_are_closed(&mut self) -> bool {
        self.0.buttons_are_closed()
    }

    /// The lines of a scrolling column in reading order.
    pub fn lines_in(&mut self, column: &str) -> Vec<String> {
        self.0.lines_in(column)
    }

    /// The pixel size of each portrait on show that whoever sits here brought along.
    pub fn wears(&mut self, seat: Seat) -> Vec<UVec2> {
        self.0.wears(seat)
    }

    /// Who comes tonight, by the portraits that have the gold line on the wall: "left 1" for the first
    /// at the owner's left, and "across" and "right" for the other two seats.
    pub fn comes_tonight(&mut self) -> Vec<&'static str> {
        self.0.lined("tonight")
    }

    /// Whose page is open, by the portrait on the wall with the pale line, or "your page".
    pub fn page_open(&mut self) -> Vec<&'static str> {
        self.0.lined("open")
    }

    /// What stands under the frame here, from the name down.
    pub fn under_frame(&mut self, place: &str) -> Vec<String> {
        let mut area = self.0.area_of(place);
        area.min.y = area.max.y - 100.0;
        let mut lines = self.0.lines_on(area);
        lines.sort_by(|a, b| a.0.min.y.total_cmp(&b.0.min.y));
        lines.into_iter().map(|(_, words)| words).collect()
    }

    /// How many visible portraits of `seat` on show right now use this exact built-in picture.
    pub fn wears_picture(&mut self, seat: Seat, bytes: &'static [u8]) -> usize {
        self.0.wears_picture(seat, bytes)
    }

    /// Every visible full-size portrait of whoever sits here, in physical pixels, narrowest first.
    pub fn portrait_areas(&mut self, seat: Seat) -> Vec<Rect> {
        self.0.portrait_areas(seat)
    }

    /// Every visible scaled-down portrait of whoever sits here (such as in the small picture of
    /// the table on the sheet), in physical pixels.
    pub fn miniature_portrait_areas(&mut self, seat: Seat) -> Vec<Rect> {
        self.0.miniature_portrait_areas(seat)
    }

    /// How many distinct pictures of whoever takes `seat` have been unpacked so far.
    pub fn unpacked_count(&self, seat: Seat) -> usize {
        self.0.unpacked_count(seat)
    }

    /// Where this named control lies, in logical pixels.
    pub fn area_of(&mut self, control: &str) -> Rect {
        self.0.area_of(control)
    }
}
