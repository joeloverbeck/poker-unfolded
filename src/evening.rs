use std::collections::BTreeMap;

use crate::between_hands::{BetweenHands, SubmissionBetweenHands};
use crate::decision::{Cost, Refusal, Submission};
use crate::hand::Hand;
use crate::positions::Positions;
use crate::staging::{self, NoNextHand, StagedDeal, StagedTable, StagingError};
use crate::table::{Chips, Moment, Seat};
use crate::view::{Event, Member, View};

/// One evening at The Side Pot, and the only way to play it.
pub struct Evening {
    /// Every hand so far, each with everything that can be read of it. The last one is being
    /// played or has just been.
    hands: Vec<Hand>,
}

impl Evening {
    /// Starts an evening at a staged first hand. The blinds are posted, the cards are dealt
    /// and the first decision is pending.
    pub fn staged(table: StagedTable, deal: StagedDeal) -> Result<Self, StagingError> {
        staging::check_table(&table)?;
        staging::check_deal(table.members.keys(), &deal)?;
        let members = table
            .members
            .into_iter()
            .map(|(seat, staged)| (seat, Member::before_a_hand(staged.name, staged.stack)))
            .collect();
        let positions = Positions::first(table.button, &members);
        Ok(Evening {
            hands: vec![Hand::start(1, positions, members, deal)],
        })
    }

    /// Starts the next hand between everyone still at the table, with their stacks as they
    /// are. The rules place the button and the blinds, so only the cards are named.
    pub fn next_staged_hand(&mut self, deal: StagedDeal) -> Result<(), NoNextHand> {
        let last = self.last();
        if last.pending().is_some() {
            return Err(NoNextHand::HandBeingPlayed);
        }
        let members = last.members_afterwards();
        staging::check_deal(members.keys(), &deal).map_err(NoNextHand::Staging)?;
        let number = last.now().hand + 1;
        let positions = last.positions().next(&members);
        self.hands
            .push(Hand::start(number, positions, members, deal));
        Ok(())
    }

    /// The view that the member at `seat` has now. An empty seat has none.
    pub fn view(&self, seat: Seat) -> Option<View> {
        self.view_at(seat, self.last().now())
    }

    /// The view that the member at `seat` had at an earlier moment of the evening. There is
    /// none for a seat that was empty then or for a moment that has not come.
    ///
    /// One submission can pass several moments, such as a return, the river and the
    /// showdown. Read them here, from the last moment seen up to the one of [`Self::view`].
    pub fn view_at(&self, seat: Seat, moment: Moment) -> Option<View> {
        self.hands.iter().find_map(|hand| hand.view(seat, moment))
    }

    /// What committing the submission would cost, or the refusal it would get. Changes
    /// nothing.
    pub fn check(&self, submission: Submission) -> Result<Cost, Refusal> {
        let (decision, choices) = self
            .last()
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
        self.last_mut()
            .commit(submission.seat, submission.action, cost);
        Ok(cost)
    }

    /// Commits a choice between two hands. Returns the chips that the member takes away.
    pub fn submit_between_hands(
        &mut self,
        submission: SubmissionBetweenHands,
    ) -> Result<Chips, Refusal> {
        let SubmissionBetweenHands { seat, choice, .. } = submission;
        let stack = self.last().members_afterwards()[&seat].stack;
        let event = match choice {
            BetweenHands::Leave => Event::Left {
                taken_away: BTreeMap::from([(seat, stack)]),
            },
        };
        self.last_mut().record_between_hands(event);
        Ok(stack)
    }

    fn last(&self) -> &Hand {
        self.hands.last().expect("an evening starts with a hand")
    }

    fn last_mut(&mut self) -> &mut Hand {
        self.hands
            .last_mut()
            .expect("an evening starts with a hand")
    }
}
