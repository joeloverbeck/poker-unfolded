use std::collections::BTreeMap;

use crate::account::Account;
use crate::between_hands::{BetweenHands, ChoicesBetweenHands, SubmissionBetweenHands};
use crate::decision::{Cost, Preview, Refusal, Submission};
use crate::hand::Hand;
use crate::positions::Positions;
use crate::seed::Seed;
use crate::staging::{self, NoNextHand, StagedDeal, StagedTable, StagingError};
use crate::table::{Chips, Moment, Seat};
use crate::view::{Event, Member, View};

/// One evening at The Side Pot, and the only way to play it.
///
/// A hand is being played while a decision is pending. Otherwise the last hand is over, and
/// the members may top up, rebuy or leave until the next one starts. The evening is over once
/// nobody is left at the table.
pub struct Evening {
    /// Where the human member sits, or sat.
    human: Seat,
    /// Every hand so far, each with everything that can be read of it. What members do between
    /// hands is recorded with the hand before.
    hands: Vec<Hand>,
}

impl Evening {
    /// Starts an evening as every live evening begins, with four members and 200 for each. The
    /// first button is at a random seat, the blinds are posted, a shuffled deck is dealt and the
    /// first decision is pending.
    ///
    /// `names` go clockwise from seat A. `evening_seed` picks the button and nothing else, and
    /// `hand_seed` shuffles the first hand. Take both from [`Seed::fresh`].
    pub fn live(names: [String; 4], human: Seat, evening_seed: Seed, hand_seed: Seed) -> Self {
        let button = evening_seed.first_button();
        let table = StagedTable::for_a_new_evening(names, human, button);
        let deal = hand_seed.deal(button, &Seat::ALL);
        Self::staged(table, deal).expect("a new evening's table and one deck can be staged")
    }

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
        let positions = match table.previous_big_blind {
            None => Positions::first(table.button, &members),
            Some(seat) => Positions::staged_after(seat, table.button, &members)?,
        };
        Ok(Evening {
            human: table.human,
            hands: vec![Hand::start(1, positions, members, deal)],
        })
    }

    /// Starts the next hand between everyone still at the table, with a deck shuffled from
    /// `hand_seed`. Take a new one for each hand from [`Seed::fresh`].
    ///
    /// The stacks are those of the evening so far, and the rules place the button and the
    /// blinds. An evening can hold live and staged hands in any order.
    pub fn next_live_hand(&mut self, hand_seed: Seed) -> Result<(), NoNextHand> {
        let (positions, members) = self.ready_for_the_next_hand()?;
        let seats: Vec<Seat> = members.keys().copied().collect();
        let deal = hand_seed.deal(positions.button, &seats);
        self.deal_the_next_hand(positions, members, deal);
        Ok(())
    }

    /// Starts the next hand as [`Self::next_live_hand`] does, but with these cards.
    pub fn next_staged_hand(&mut self, deal: StagedDeal) -> Result<(), NoNextHand> {
        let (positions, members) = self.ready_for_the_next_hand()?;
        staging::check_deal(members.keys(), &deal).map_err(NoNextHand::Staging)?;
        self.deal_the_next_hand(positions, members, deal);
        Ok(())
    }

    /// Whether the evening is over, because the human has left or fewer than two members
    /// remained. Everyone still there then left with their stack as well.
    pub fn is_over(&self) -> bool {
        self.last().members_afterwards().is_empty()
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
        if self.is_over() {
            return Err(Refusal::EveningOver);
        }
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

    /// What committing the submission would cost and where the betting would stand after it, or
    /// the refusal it would get. Changes nothing.
    ///
    /// It works from the public facts alone, so it is the same for every member who could ask.
    pub fn preview(&self, submission: Submission) -> Result<Preview, Refusal> {
        let cost = self.check(submission)?;
        let betting = self
            .last()
            .betting_after(submission.seat, submission.action, cost);
        Ok(Preview { cost, betting })
    }

    /// The same for a decision of this evening that can be pending or long answered: what the
    /// action would have cost then, and where the betting would then have stood. It works from
    /// the public facts of that moment alone, so a look back at a decision learns nothing that
    /// came later. Changes nothing.
    pub fn preview_at(&self, submission: Submission) -> Result<Preview, Refusal> {
        let Submission {
            decision,
            seat,
            action,
        } = submission;
        let mut hands = self.hands.iter();
        let hand = hands.find(|hand| hand.now().hand == decision.hand);
        let hand = hand.ok_or(Refusal::NotThePendingDecision)?;
        hand.preview_at(decision, seat, action)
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
        if self.is_over() {
            return Err(Refusal::EveningOver);
        }
        let hand = self.last();
        if hand.pending().is_some() {
            return Err(Refusal::HandBeingPlayed);
        }
        let last = hand.now().hand;
        if submission.after_hand != last {
            return Err(Refusal::NotTheLastHand { last });
        }
        let members = hand.members_afterwards();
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
        let event = match submission.choice {
            BetweenHands::TopUp => Event::ToppedUp { seat, amount },
            BetweenHands::Rebuy => Event::Rebought { seat, amount },
            BetweenHands::Leave => Event::Left {
                taken_away: self.departure_of(seat),
            },
        };
        self.last_mut().record_between_hands(event);
        Ok(amount)
    }

    /// The account of the member who sat down at `seat`, also after they have left. There is
    /// none for a seat that was empty when the evening started.
    pub fn account(&self, seat: Seat) -> Option<Account> {
        let mut account = Account {
            buy_ins: vec![self.hands[0].opening_stack(seat)?],
            taken_away: None,
        };
        for event in self.hands.iter().flat_map(Hand::history) {
            match event {
                Event::ToppedUp { seat: who, amount } | Event::Rebought { seat: who, amount }
                    if *who == seat =>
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

    /// Who leaves when the member at `seat` does, with their stacks. When that ends the
    /// evening, everyone does.
    fn departure_of(&self, seat: Seat) -> BTreeMap<Seat, Chips> {
        let members = self.last().members_afterwards();
        let ends_the_evening = seat == self.human || members.len() <= 2;
        members
            .into_iter()
            .filter(|(other, _)| *other == seat || ends_the_evening)
            .map(|(seat, member)| (seat, member.stack))
            .collect()
    }

    /// Where the button and the blinds stand in the next hand and who plays it, or what keeps it
    /// from starting.
    fn ready_for_the_next_hand(&self) -> Result<(Positions, BTreeMap<Seat, Member>), NoNextHand> {
        if self.is_over() {
            return Err(NoNextHand::EveningOver);
        }
        if self.last().pending().is_some() {
            return Err(NoNextHand::HandBeingPlayed);
        }
        let members = self.last().members_afterwards();
        match members.iter().find(|(_, member)| member.stack == 0) {
            Some((seat, _)) => Err(NoNextHand::RebuyOrDeparturePending(*seat)),
            None => Ok((self.last().positions().next(&members), members)),
        }
    }

    fn deal_the_next_hand(
        &mut self,
        positions: Positions,
        members: BTreeMap<Seat, Member>,
        deal: StagedDeal,
    ) {
        let number = self.last().now().hand + 1;
        self.hands
            .push(Hand::start(number, positions, members, deal));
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
