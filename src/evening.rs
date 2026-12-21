use crate::decision::{Cost, Refusal, Submission};
use crate::hand::Hand;
use crate::staging::{self, StagedDeal, StagedTable, StagingError};
use crate::table::{Moment, Seat};
use crate::view::{Member, Status, View};

/// One evening at The Side Pot, and the only way to play it.
pub struct Evening {
    hand: Hand,
}

impl Evening {
    /// Starts an evening at a staged first hand. The blinds are posted, the cards are dealt
    /// and the first decision is pending.
    pub fn staged(table: StagedTable, deal: StagedDeal) -> Result<Self, StagingError> {
        staging::check(&table, &deal)?;
        let members = table
            .members
            .into_iter()
            .map(|(seat, staged)| {
                let member = Member {
                    name: staged.name,
                    stack: staged.stack,
                    commitment: 0,
                    contribution: 0,
                    status: Status::In,
                    holds_concealed_cards: false,
                    revealed_cards: None,
                };
                (seat, member)
            })
            .collect();
        Ok(Evening {
            hand: Hand::start(1, table.button, members, deal),
        })
    }

    /// The view that the member at `seat` has now. An empty seat has none.
    pub fn view(&self, seat: Seat) -> Option<View> {
        self.view_at(seat, self.hand.now())
    }

    /// The view that the member at `seat` had at an earlier moment. There is none for an
    /// empty seat or for a moment that has not come.
    ///
    /// One submission can pass several moments, such as a return, the river and the
    /// showdown. Read them here, from the last moment seen up to the one of [`Self::view`].
    pub fn view_at(&self, seat: Seat, moment: Moment) -> Option<View> {
        self.hand.view(seat, moment)
    }

    /// What committing the submission would cost, or the refusal it would get. Changes
    /// nothing.
    pub fn check(&self, submission: Submission) -> Result<Cost, Refusal> {
        let (decision, choices) = self
            .hand
            .pending()
            .filter(|(decision, _)| decision.moment == submission.decision)
            .ok_or(Refusal::NotThePendingDecision)?;
        if decision.seat != submission.seat {
            return Err(Refusal::NotThisMembersDecision {
                deciding: decision.seat,
            });
        }
        choices.cost_of(submission.action)
    }

    /// Commits an action for the pending decision, with everything that follows from it up to
    /// the next decision. Returns what the action cost.
    pub fn submit(&mut self, submission: Submission) -> Result<Cost, Refusal> {
        let cost = self.check(submission)?;
        self.hand.commit(submission.seat, submission.action, cost);
        Ok(cost)
    }
}
