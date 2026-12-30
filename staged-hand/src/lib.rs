//! The staged hand of `docs/rules/first-hand.md`, for tests alone. No program plays it.
//!
//! The [`cards`] and the [`table`] are the worked ones. [`StagedHand`] starts one fresh [`Evening`] with
//! them and shows the hand one [`Moment`] at a time, always as A's own [`View`]. A's action goes in
//! through [`StagedHand::submit`]. Bram, Calla and Dorn answer with prepared responses, each from their
//! own view, and the game judges every action alike.

mod deal;
mod responses;

use poker_unfolded::{
    Action, Cost, Evening, Moment, Preview, Refusal, Seat, StagedDeal, StagedTable, StagingError,
    Submission, View,
};

pub use deal::{cards, table};
use responses::prepared;

/// The seat that the test plays.
pub const YOU: Seat = Seat::A;

/// The staged hand once, from the opening stacks.
pub struct StagedHand {
    evening: Evening,
    /// A's view at the moment on show, which can be earlier than the evening's latest.
    view: View,
}

/// What the hand waits for at the moment on show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// The next public moment, which [`StagedHand::go_on`] shows.
    Continue,
    /// A's own decision, which only [`StagedHand::submit`] answers.
    YourDecision,
    /// Nothing: the last award is made.
    HandOver,
}

impl StagedHand {
    /// The worked deal and its prepared responses, before the blinds are posted.
    pub fn start() -> Self {
        Self::with(table(), cards()).expect("the worked deal is legal")
    }

    /// Another hand with A at the same seat: with cards that nobody should notice, or the stacks of a
    /// short case.
    pub fn with(table: StagedTable, cards: StagedDeal) -> Result<Self, StagingError> {
        let evening = Evening::staged(table, cards)?;
        let opening = Moment {
            hand: 1,
            position: 0,
        };
        Ok(StagedHand {
            view: seen(&evening, opening),
            evening,
        })
    }

    /// What A may know at the moment on show, and nothing from any later one.
    pub fn view(&self) -> &View {
        &self.view
    }

    pub fn next(&self) -> Next {
        match self.view.decision {
            Some(decision) if decision.seat == YOU => Next::YourDecision,
            None if self.is_live() => Next::HandOver,
            _ => Next::Continue,
        }
    }

    /// Shows the next public moment. When the hand waits for one of the others, they respond first. It
    /// never answers for A, and does nothing unless [`Self::next`] is
    /// [`Next::Continue`].
    pub fn go_on(&mut self) {
        if self.next() != Next::Continue {
            return;
        }
        if self.is_live() {
            self.respond();
        }
        self.show_next();
    }

    /// What `action` would cost A at this decision, or why the game would refuse it.
    pub fn check(&self, decision: Moment, action: Action) -> Result<Cost, Refusal> {
        self.up_to_date()?;
        self.evening.check(yours(decision, action))
    }

    /// What `action` would cost A at this decision and where the betting would stand
    /// after it, or why the game would refuse it.
    pub fn preview(&self, decision: Moment, action: Action) -> Result<Preview, Refusal> {
        self.up_to_date()?;
        self.evening.preview(yours(decision, action))
    }

    /// What A knew at `moment`, if it is the moment on show or an earlier one of this hand.
    /// Nothing later is told, even where the game has already reached it.
    pub fn view_then(&self, moment: Moment) -> Option<View> {
        self.shown_by_now(moment)
            .then(|| self.evening.view_at(YOU, moment))
            .flatten()
    }

    fn shown_by_now(&self, moment: Moment) -> bool {
        let shown = self.view.moment;
        moment.hand == shown.hand && moment.position <= shown.position
    }

    /// A's action for the decision they were shown. The game accepts it once, for the
    /// pending decision, and a refusal changes nothing.
    pub fn submit(&mut self, decision: Moment, action: Action) -> Result<Cost, Refusal> {
        self.up_to_date()?;
        let cost = self.evening.submit(yours(decision, action))?;
        self.show_next();
        Ok(cost)
    }

    /// The evening can already wait for A's next decision while an earlier moment is on
    /// show. Nobody answers a decision they have not been shown, so it is not pending yet.
    fn up_to_date(&self) -> Result<(), Refusal> {
        let live = self.is_live();
        live.then_some(()).ok_or(Refusal::NotThePendingDecision)
    }

    /// Whether the moment on show is the evening's latest.
    fn is_live(&self) -> bool {
        let latest = self.evening.view(YOU).expect("A stays seated");
        latest.moment == self.view.moment
    }

    /// Whoever decides responds from their own view, and the game judges the response.
    fn respond(&mut self) {
        let decision = self
            .view
            .decision
            .expect("a decision of one of the others is pending");
        let seat = decision.seat;
        let own = self.evening.view(seat).expect("whoever decides is seated");
        let action = prepared(&own).expect("a response is prepared for every decision");
        let submission = Submission {
            decision: decision.moment,
            seat,
            action,
        };
        let judged = self.evening.submit(submission);
        judged.unwrap_or_else(|refusal| panic!("{action:?} of {seat:?}: {refusal:?}"));
    }

    fn show_next(&mut self) {
        let shown = self.view.moment;
        let next = Moment {
            position: shown.position + 1,
            ..shown
        };
        self.view = seen(&self.evening, next);
    }
}

fn seen(evening: &Evening, moment: Moment) -> View {
    evening.view_at(YOU, moment).expect("the moment has come")
}

fn yours(decision: Moment, action: Action) -> Submission {
    Submission {
        decision,
        seat: YOU,
        action,
    }
}
