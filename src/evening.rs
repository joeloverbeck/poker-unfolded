use std::collections::BTreeMap;

use crate::account::Account;
use crate::between_hands::{BetweenHands, ChoicesBetweenHands, SubmissionBetweenHands};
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
        if let Some((seat, _)) = members.iter().find(|(_, member)| member.stack == 0) {
            return Err(NoNextHand::RebuyOrDeparturePending(*seat));
        }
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
        let (decision, choices) = self.last().pending().ok_or(Refusal::BetweenHands)?;
        if decision.moment != submission.decision {
            return Err(Refusal::NotThePendingDecision);
        }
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

    /// The chips that a choice between hands would buy or take away, or the refusal it would
    /// get. Changes nothing.
    pub fn check_between_hands(
        &self,
        submission: SubmissionBetweenHands,
    ) -> Result<Chips, Refusal> {
        let last = self.last();
        if last.pending().is_some() {
            return Err(Refusal::HandBeingPlayed);
        }
        if submission.after_hand != last.now().hand {
            return Err(Refusal::NotTheLastHand {
                last: last.now().hand,
            });
        }
        let members = last.members_afterwards();
        let member = members
            .get(&submission.seat)
            .ok_or(Refusal::NotAtTheTable)?;
        ChoicesBetweenHands::with(member.stack).chips_of(submission.choice)
    }

    /// Commits a choice between hands. Returns the chips that it buys or takes away.
    pub fn submit_between_hands(
        &mut self,
        submission: SubmissionBetweenHands,
    ) -> Result<Chips, Refusal> {
        let amount = self.check_between_hands(submission)?;
        let seat = submission.seat;
        self.last_mut()
            .record_between_hands(match submission.choice {
                BetweenHands::TopUp => Event::ToppedUp { seat, amount },
                BetweenHands::Rebuy => Event::Rebought { seat, amount },
                BetweenHands::Leave => Event::Left {
                    taken_away: BTreeMap::from([(seat, amount)]),
                },
            });
        Ok(amount)
    }

    /// The account of the member who sat down at `seat`, also after they have left. There is
    /// none for a seat that has been empty all evening.
    pub fn account(&self, seat: Seat) -> Option<Account> {
        let mut account = Account {
            buy_ins: vec![self.hands[0].opening_stack(seat)?],
            taken_away: None,
        };
        for event in self.hands.iter().flat_map(Hand::history) {
            match event {
                Event::ToppedUp { seat: s, amount } | Event::Rebought { seat: s, amount }
                    if *s == seat =>
                {
                    account.buy_ins.push(*amount);
                }
                Event::Left { taken_away } if taken_away.contains_key(&seat) => {
                    account.taken_away = Some(taken_away[&seat]);
                }
                _ => {}
            }
        }
        Some(account)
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
