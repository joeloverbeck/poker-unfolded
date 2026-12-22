//! The staged hand of `docs/rules/first-hand.md`, as the owner plays it from seat A.
//!
//! [`StagedHand`] starts one fresh [`Evening`] with the worked deal, seats Bram, Calla and Dorn,
//! and shows the hand one [`Moment`] at a time, always as A's own [`View`]. The owner's action
//! goes in through [`StagedHand::submit`]. The others answer with the [prepared
//! responses](prepared), each from their own view, and the game judges every action alike.
//!
//! This is a fixture for one labelled hand. It supplies no opponents: where nothing is prepared,
//! play stops at the pending decision and says so.

mod deal;
mod responses;
mod talk;

use poker_unfolded::{
    Action, Cost, Evening, Moment, Preview, Refusal, Seat, StagedDeal, StagedTable, StagingError,
    Submission, View,
};

pub use deal::{cards, table};
pub use responses::{Responses, prepared};
pub use talk::{Speech, prepared_talk};

/// The seat the owner plays.
pub const YOU: Seat = Seat::A;

/// One try at the staged hand, from the opening stacks. Another try is another `StagedHand`.
pub struct StagedHand {
    evening: Evening,
    responses: Responses,
    /// A's view at the moment on show, which can be earlier than the evening's latest.
    view: View,
    stopped: Option<Stopped>,
}

/// What the hand waits for at the moment on show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// The owner can go on to the next public moment.
    Continue,
    /// The owner's own decision, which only [`StagedHand::submit`] answers.
    YourDecision,
    /// A stand-in's decision that got no legal response. It stays pending.
    Stopped(Stopped),
    /// Nothing: the last award is made.
    HandOver,
}

/// Why play cannot go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stopped {
    /// Whose decision stays pending.
    pub seat: Seat,
    pub why: Why,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Nothing is prepared for this member at this point.
    NoResponse,
    /// The game refused the prepared action.
    Refused(Action, Refusal),
}

impl StagedHand {
    /// The worked deal and its prepared responses, before the blinds are posted.
    pub fn start() -> Self {
        Self::with(table(), cards(), prepared).expect("the worked deal is legal")
    }

    /// Another hand with A at the same seat, for tests: with cards that nobody should notice,
    /// the stacks of a short case, or a response that is missing or illegal.
    pub fn with(
        table: StagedTable,
        cards: StagedDeal,
        responses: Responses,
    ) -> Result<Self, StagingError> {
        let evening = Evening::staged(table, cards)?;
        let opening = Moment {
            hand: 1,
            position: 0,
        };
        Ok(StagedHand {
            view: seen(&evening, opening),
            evening,
            responses,
            stopped: None,
        })
    }

    /// What A may know at the moment on show, and nothing from any later one.
    pub fn view(&self) -> &View {
        &self.view
    }

    pub fn next(&self) -> Next {
        match (self.stopped, self.view.decision) {
            (Some(stopped), _) => Next::Stopped(stopped),
            (None, Some(decision)) if decision.seat == YOU => Next::YourDecision,
            (None, None) if self.is_live() => Next::HandOver,
            _ => Next::Continue,
        }
    }

    /// Shows the next public moment. When the hand waits for a stand-in, they respond first. It
    /// never answers for the owner, and does nothing unless [`Self::next`] is
    /// [`Next::Continue`].
    pub fn go_on(&mut self) {
        if self.next() != Next::Continue {
            return;
        }
        if self.is_live()
            && let Err(stopped) = self.respond()
        {
            self.stopped = Some(stopped);
            return;
        }
        self.show_next();
    }

    /// What `action` would cost the owner at this decision, or why the game would refuse it.
    pub fn check(&self, decision: Moment, action: Action) -> Result<Cost, Refusal> {
        self.up_to_date()?;
        self.evening.check(yours(decision, action))
    }

    /// What `action` would cost the owner at this decision and where the betting would stand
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

    /// What `action` would have cost the owner at a decision on show or an earlier one, and where
    /// the betting would then have stood, as the game worked it out from that moment's facts.
    /// It places nothing, and a decision that is past stays answered.
    pub fn preview_then(&self, decision: Moment, action: Action) -> Result<Preview, Refusal> {
        if !self.shown_by_now(decision) {
            return Err(Refusal::NotThePendingDecision);
        }
        self.evening.preview_at(yours(decision, action))
    }

    fn shown_by_now(&self, moment: Moment) -> bool {
        let shown = self.view.moment;
        moment.hand == shown.hand && moment.position <= shown.position
    }

    /// The owner's action for the decision they were shown. The game accepts it once, for the
    /// pending decision, and a refusal changes nothing.
    pub fn submit(&mut self, decision: Moment, action: Action) -> Result<Cost, Refusal> {
        self.up_to_date()?;
        let cost = self.evening.submit(yours(decision, action))?;
        self.show_next();
        Ok(cost)
    }

    /// The evening can already wait for the owner's next decision while an earlier moment is on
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

    /// The pending stand-in responds from their own view, and the game judges the response.
    fn respond(&mut self) -> Result<(), Stopped> {
        let decision = self
            .view
            .decision
            .expect("a stand-in's decision is pending");
        let seat = decision.seat;
        let own = self.evening.view(seat).expect("the stand-in is seated");
        let stopped = |why| Stopped { seat, why };
        let action = (self.responses)(&own).ok_or(stopped(Why::NoResponse))?;
        let submission = Submission {
            decision: decision.moment,
            seat,
            action,
        };
        let judged = self.evening.submit(submission);
        judged.map_err(|refusal| stopped(Why::Refused(action, refusal)))?;
        Ok(())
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
