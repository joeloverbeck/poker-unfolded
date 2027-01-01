//! What comes softly on the table or goes, beside the cards and the chips that move there: the labels on the
//! plates, the numbers under the names, what is said beside the owner's cards, the headline and "Continue". It says
//! what comes with an event and how that looks. [`moving`](crate::moving) has the time for it.
//!
//! What can be pressed is there from the first moment, and only how it looks comes later.

use std::time::Duration;

use bevy::prelude::*;
use poker_unfolded::{Event, Seat, View};
use poker_words::YOU;

use crate::fading::There;
use crate::moving::{Moving, in_and_out, ms, part};
use crate::table::{self, Mark};
use crate::tonight::MEMBERS;
use crate::tossing::{Counted, Tossing};

/// Something that comes or goes with everything in it.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(There(1.0))]
pub enum Soft {
    /// The label on the plate of whoever sits here.
    Mark(Seat),
    /// What they have put in during this betting round.
    Commitment(Seat),
    /// What stood there before. At rest nothing is seen of these.
    MarkBefore(Seat),
    CommitmentBefore(Seat),
    HeadlineBefore,
    HandBefore,
    Headline,
    /// What is said beside the owner's cards of the hand that they have.
    Hand,
    /// What "Continue" looks like.
    WayOn,
}

/// How something is seen on its way: how much of it, how far from where it stands at rest in pixels of the still, and
/// how large for its size there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Softly {
    pub there: f32,
    pub off: Vec2,
    pub large: f32,
}

/// How something comes or goes.
#[derive(Clone, Copy, PartialEq)]
enum How {
    /// A little too large at first.
    Settles,
    /// From so far below, or from above if that is less than 0, and at first so large.
    Rises {
        from: f32,
        large: f32,
    },
    /// It was there already, so far to the right.
    Slides(f32),
    Goes,
}

/// What it waits for.
#[derive(Clone, Copy, PartialEq)]
enum After {
    Nothing,
    /// The pot has come to whoever won it, or is gone from the middle.
    ThePot,
    /// The first chip from this seat counts.
    TheirBet(Seat),
    /// It is gone as the last chip that flies back arrives at this seat.
    TheirChips(Seat),
}

/// Something that comes with an event or goes, and when.
pub struct Comes {
    what: Soft,
    how: How,
    after: After,
    begins: Duration,
    takes: Duration,
}

const MARK: Duration = ms(500);
const COMMITMENT: Duration = ms(500);
const SLIDES: Duration = ms(350);
const GOES: Duration = ms(300);
const HEADLINE: Duration = ms(800);
/// What is said beside the owner's cards comes for the next hand as soon as their last ones are on their way.
const HAND_LATER: Duration = ms(500);
const HAND: Duration = ms(400);
/// So long after the headline "Continue" comes.
const WAY_ON_LATER: Duration = ms(500);
const WAY_ON: Duration = ms(500);

/// A soft landing after a quick start.
pub fn lands(part: f32) -> f32 {
    1.0 - (1.0 - part).powi(4)
}

impl Softly {
    const AT_REST: Softly = Softly {
        there: 1.0,
        off: Vec2::ZERO,
        large: 1.0,
    };

    /// How this is seen where nothing moves any more.
    fn at_rest(what: Soft) -> Self {
        let is_gone = matches!(
            what,
            Soft::MarkBefore(_)
                | Soft::CommitmentBefore(_)
                | Soft::HeadlineBefore
                | Soft::HandBefore
        );
        Softly {
            there: if is_gone { 0.0 } else { 1.0 },
            ..Self::AT_REST
        }
    }

    /// Both at once.
    fn and(self, other: Self) -> Self {
        Softly {
            there: self.there * other.there,
            off: self.off + other.off,
            large: self.large * other.large,
        }
    }
}

impl Comes {
    fn new(what: Soft, how: How, after: After, begins: Duration, takes: Duration) -> Self {
        Comes {
            what,
            how,
            after,
            begins,
            takes,
        }
    }

    /// Everything that comes or goes as the view before becomes this one.
    pub fn with(was: &View, view: &View) -> Vec<Comes> {
        let none = Duration::ZERO;
        let mut all = Vec::new();
        for seat in std::iter::once(YOU).chain(MEMBERS) {
            let [mark, had] = [view, was].map(|it| Mark::of(it, seat));
            if mark.is_some() && mark != had {
                let mark = Soft::Mark(seat);
                all.push(Comes::new(mark, How::Settles, After::Nothing, none, MARK));
            }
            let [chips, lay] = [view, was].map(|it| table::commitment_of(it, seat));
            let its = Soft::Commitment(seat);
            if chips > 0 && lay == 0 {
                // From behind the plate.
                let from = if seat == YOU { 24.0 } else { -24.0 };
                let how = How::Rises { from, large: 1.0 };
                all.push(Comes::new(
                    its,
                    how,
                    After::TheirBet(seat),
                    none,
                    COMMITMENT,
                ));
            } else if lay > 0 && chips == 0 && table::flies_back(view, seat) {
                let after = After::TheirChips(seat);
                all.push(Comes::new(its, How::Goes, after, none, GOES));
            }
            let (mark, chips) = table::what_goes(was, view, seat);
            let mark = mark.map(|_| match view.history.last() {
                // Whoever wins has chips again once the pot has come.
                Some(Event::PotAwarded(_)) => (Soft::MarkBefore(seat), After::ThePot),
                _ => (Soft::MarkBefore(seat), After::Nothing),
            });
            let chips = chips.map(|_| (Soft::CommitmentBefore(seat), After::Nothing));
            let goes = mark.into_iter().chain(chips);
            all.extend(goes.map(|(what, after)| Comes::new(what, How::Goes, after, none, GOES)));
        }
        if table::is_the_next_hand(was, view) {
            let goes = |what| Comes::new(what, How::Goes, After::Nothing, none, GOES);
            all.extend([goes(Soft::HeadlineBefore), goes(Soft::HandBefore)]);
            let how = How::Rises {
                from: 0.0,
                large: 1.0,
            };
            all.push(Comes::new(
                Soft::Hand,
                how,
                After::Nothing,
                HAND_LATER,
                HAND,
            ));
        }
        // What stands above your plate stays centred there.
        let middles = [was, view].map(table::middles_above_yours);
        let yours = [Soft::Mark(YOU), Soft::Commitment(YOU)];
        for (index, what) in yours.into_iter().enumerate() {
            if let [Some(before), Some(now)] = middles.map(|it| it[index])
                && (before - now).abs() > 0.5
                && !all.iter().any(|it| it.what == what)
            {
                let how = How::Slides(before - now);
                all.push(Comes::new(what, how, After::Nothing, none, SLIDES));
            }
        }
        if view.settlement.is_some() && was.settlement.is_none() {
            let rises = |from, large| How::Rises { from, large };
            let pot = After::ThePot;
            all.extend([
                Comes::new(Soft::Headline, rises(26.0, 0.94), pot, none, HEADLINE),
                Comes::new(Soft::WayOn, rises(34.0, 1.0), pot, WAY_ON_LATER, WAY_ON),
            ]);
        }
        all
    }

    /// Lets it wait for what it follows, once it is known how long the chips take. By `told` the pot has gone.
    pub fn wait(&mut self, told: Duration, tossing: Option<&Tossing>) {
        self.begins += match self.after {
            After::Nothing => Duration::ZERO,
            After::ThePot => told,
            After::TheirBet(seat) => {
                let counted = Counted::Commitment(seat);
                let first = tossing.and_then(|it| it.counts_from(counted));
                Duration::from_secs_f32(first.unwrap_or(0.0))
            }
            After::TheirChips(seat) => {
                let counted = Counted::Commitment(seat);
                let last = tossing.and_then(|it| it.changes_last(counted));
                Duration::from_secs_f32(last.unwrap_or(0.0)).saturating_sub(self.takes)
            }
        };
    }

    pub fn ends(&self) -> Duration {
        self.begins + self.takes
    }

    fn at(&self, time: Duration) -> Softly {
        let part = part(time.saturating_sub(self.begins), self.takes);
        let rest = Softly::AT_REST;
        // It is whole a little before it stands still.
        let there = (1.2 * lands(part)).min(1.0);
        let left = 1.0 - lands(part);
        match self.how {
            How::Settles => Softly {
                there,
                large: 1.0 + 0.3 * left,
                ..rest
            },
            How::Rises { from, large } => Softly {
                there,
                off: Vec2::new(0.0, from * left),
                large: 1.0 - (1.0 - large) * left,
            },
            How::Slides(from) => Softly {
                off: Vec2::new(from * (1.0 - in_and_out(part)), 0.0),
                ..rest
            },
            How::Goes => Softly {
                there: 1.0 - in_and_out(part),
                ..rest
            },
        }
    }

    /// How this is seen so long after the movement has begun in which all of these come and go.
    pub fn seen(all: &[Comes], what: Soft, time: Duration) -> Softly {
        let its = all.iter().filter(|it| it.what == what);
        its.map(|it| it.at(time))
            .reduce(Softly::and)
            .unwrap_or(Softly::at_rest(what))
    }
}

/// Puts everything that comes or goes where it is by now, as much of it as can be seen.
pub fn put(
    moving: Res<Moving>,
    mut soft: Query<(&Soft, &mut UiTransform, &mut There, &mut Visibility)>,
) {
    for (what, mut at, mut there, mut seen) in &mut soft {
        let now = match moving.movement() {
            Some(movement) => movement.softly(*what),
            None => Softly::at_rest(*what),
        };
        at.set_if_neq(UiTransform {
            translation: Val2::px(now.off.x, now.off.y),
            scale: Vec2::splat(now.large),
            ..default()
        });
        there.set_if_neq(There(now.there));
        seen.set_if_neq(match now.there > 0.0 {
            true => Visibility::Inherited,
            false => Visibility::Hidden,
        });
    }
}
