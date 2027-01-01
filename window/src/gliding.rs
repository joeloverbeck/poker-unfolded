//! How what scrolls glides to its place instead of leaping there.
//!
//! What counts is where it shall come to, and that is known at once. Until it is there it is shown a little before,
//! by what it still lacks. So the next notch of the wheel goes on from where the last one leads, and the words go on
//! from where they are seen. A click finishes this, but no key, because keys scroll too. Nothing waits for it.

use std::time::Duration;

use bevy::prelude::*;

use crate::moving::{ms, part, still_moves};
use crate::play::THE_END;
use crate::scrolling::LongText;
use crate::softly::lands;

const GLIDES: Duration = ms(250);

/// What something still lacks to its place.
#[derive(Clone, Copy, Debug, Default)]
pub struct Glide {
    lacked: f32,
    since: Duration,
}

impl Glide {
    /// It sets out now, and lacks this much.
    pub fn from(lacked: f32, now: Duration) -> Self {
        Glide { lacked, since: now }
    }

    /// Its place is now further on by so much.
    pub fn goes_on_by(&mut self, by: f32, now: Duration) {
        *self = Glide::from(self.lacks(now) + by, now);
    }

    pub fn lacks(&self, now: Duration) -> f32 {
        let gone = part(now.saturating_sub(self.since), GLIDES);
        self.lacked * (1.0 - lands(gone))
    }

    /// Whether it [still moves](still_moves) by now.
    pub fn moves(&self, now: Duration) -> Option<(Duration, Duration)> {
        still_moves(self.since, GLIDES, now).filter(|_| self.lacked != 0.0)
    }
}

/// A column as it was laid out: how high it was made, how much shows in it and how high all is that it holds. The
/// first two differ by what rounding to whole pixels takes.
#[derive(Clone, Copy)]
pub struct Laid {
    pub made: f32,
    pub shows: f32,
    pub holds: f32,
}

impl Laid {
    fn hidden(self) -> f32 {
        (self.holds - self.shows).max(0.0)
    }
}

/// A column on show.
struct Shown {
    which: LongText,
    /// Where the owner is reading.
    place: f32,
    laid: Laid,
    glide: Glide,
}

/// The columns on show. One that has just come on show stands where it is read.
#[derive(Resource, Default)]
pub struct Gliding {
    columns: Vec<Shown>,
    looked_back: bool,
}

impl Gliding {
    /// The owner reads this column here from now on, which is further on by so much. It glides there from now, or is
    /// there at once where it follows the hand.
    pub fn read_on(&mut self, which: LongText, place: f32, by: f32, glides: Option<Duration>) {
        if let Some(it) = self.columns.iter_mut().find(|it| it.which == which) {
            it.place = place;
            match glides {
                Some(now) => it.glide.goes_on_by(by, now),
                None => it.glide = Glide::default(),
            }
        }
    }

    /// Where a column that is read here, and made so high, is to be shown by now. What has been added at its end is
    /// known only once it is laid out, and lies below until then.
    pub fn shown(&self, which: LongText, place: f32, made: f32, now: Duration) -> f32 {
        let it = self.columns.iter().find(|it| it.which == which);
        let Some(it) = it.filter(|it| it.place == place) else {
            return place;
        };
        let shows = it.laid.shows + made - it.laid.made;
        let end = Laid { shows, ..it.laid }.hidden();
        let place = if place == THE_END { end } else { place };
        (place - it.glide.lacks(now)).max(0.0)
    }

    /// Notes every column on show as it was laid out, with where it is read. One that is read at its end glides on
    /// to what was added there, but not to another moment that the owner looks at.
    pub fn laid_out(
        &mut self,
        columns: impl Iterator<Item = (LongText, f32, Laid)>,
        looking_back: bool,
        now: Duration,
    ) {
        let looked_back = std::mem::replace(&mut self.looked_back, looking_back);
        let before = std::mem::take(&mut self.columns);
        for (which, place, laid) in columns {
            let same = before.iter().find(|it| it.which == which);
            let same = same.filter(|it| it.place == place);
            let mut glide = same.map_or(Glide::default(), |it| it.glide);
            if let Some(before) = same.filter(|_| place == THE_END && !looked_back && !looking_back)
            {
                let held = Laid {
                    holds: before.laid.holds,
                    ..laid
                };
                let added = laid.hidden() - held.hidden();
                if added != 0.0 {
                    glide.goes_on_by(added, now);
                }
            }
            self.columns.push(Shown {
                which,
                place,
                laid,
                glide,
            });
        }
    }

    /// Has every column come to where it is read.
    pub fn finish(&mut self) {
        for it in &mut self.columns {
            it.glide = Glide::default();
        }
    }

    /// Everything that [still moves](still_moves) by now.
    pub fn moves(&self, now: Duration) -> impl Iterator<Item = (Duration, Duration)> {
        self.columns
            .iter()
            .filter_map(move |it| it.glide.moves(now))
    }
}
