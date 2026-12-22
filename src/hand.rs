use std::collections::BTreeMap;

use crate::between_hands::ChoicesBetweenHands;
use crate::cards::Card;
use crate::decision::{Action, Betting, Choices, Cost, Decision, Preview, Refusal};
use crate::facts::PublicFacts;
use crate::positions::Positions;
use crate::settlement::award;
use crate::staging::StagedDeal;
use crate::table::{BettingRound, Blind, Blinds, Chips, Moment, Seat};
use crate::view::{Event, Member, View};

/// One hand: its concealed deal and its public history.
///
/// The history is the only record of what happened. The facts of any moment are worked out
/// from the entries before it, so an earlier view cannot be rewritten by what came later.
pub(crate) struct Hand {
    number: u32,
    opening: PublicFacts,
    positions: Positions,
    deal: StagedDeal,
    history: Vec<Event>,
}

impl Hand {
    /// Starts a hand, posts the blinds and stops at the first decision.
    ///
    /// `members` have their opening stacks.
    pub(crate) fn start(
        number: u32,
        positions: Positions,
        members: BTreeMap<Seat, Member>,
        deal: StagedDeal,
    ) -> Self {
        let mut hand = Hand {
            number,
            opening: PublicFacts::opening(positions.button, members),
            positions,
            deal,
            history: Vec::new(),
        };
        hand.run();
        hand
    }

    /// Everything the member at `seat` may know at `moment`, or nothing if there is no such
    /// moment in this hand or no such member.
    pub(crate) fn view(&self, seat: Seat, moment: Moment) -> Option<View> {
        if moment.hand != self.number {
            return None;
        }
        let history = self.history.get(..moment.position)?;
        let facts = self.facts(history);
        let members = facts.at_the_table();
        if !members.contains_key(&seat) {
            return None;
        }
        let departed = facts.departed();
        let to_act = facts.to_act();
        Some(View {
            seat,
            moment,
            // The cards are dealt once the big blind, the last to post, is in.
            private_cards: facts.big_blind.map(|_| self.deal.private_cards[&seat]),
            choices: (to_act == Some(seat)).then(|| facts.choices(seat)),
            choices_between_hands: facts
                .settlement
                .as_ref()
                .map(|_| ChoicesBetweenHands::with(members[&seat].stack)),
            decision: to_act.map(|seat| Decision { moment, seat }),
            betting: facts.betting(),
            blinds: Blinds::HOUSE,
            button: facts.button,
            small_blind: facts.small_blind,
            big_blind: facts.big_blind,
            round: facts.round,
            target: facts.target(),
            target_set_by: facts.target_set_by,
            full_increment: facts.full_increment,
            pot: facts.pot(),
            pots: facts.pots(),
            unmatched: facts.unmatched(),
            settlement: facts.settlement,
            board: facts.board,
            members,
            departed,
            history: history.to_vec(),
        })
    }

    pub(crate) fn now(&self) -> Moment {
        Moment {
            hand: self.number,
            position: self.history.len(),
        }
    }

    pub(crate) fn history(&self) -> &[Event] {
        &self.history
    }

    /// What the member at `seat` had before the blinds, if anyone sat there.
    pub(crate) fn opening_stack(&self, seat: Seat) -> Option<Chips> {
        self.opening.members.get(&seat).map(|member| member.stack)
    }

    pub(crate) fn positions(&self) -> Positions {
        self.positions
    }

    /// Everyone at the table now, ready for another hand.
    pub(crate) fn members_afterwards(&self) -> BTreeMap<Seat, Member> {
        let members = self.facts(&self.history).at_the_table().into_iter();
        members
            .map(|(seat, member)| (seat, Member::before_a_hand(member.name, member.stack)))
            .collect()
    }

    /// Records what a member does between this hand and the next.
    pub(crate) fn record_between_hands(&mut self, event: Event) {
        self.history.push(event);
    }

    /// The pending decision with its choices.
    pub(crate) fn pending(&self) -> Option<(Decision, Choices)> {
        let facts = self.facts(&self.history);
        let seat = facts.to_act()?;
        let moment = self.now();
        Some((Decision { moment, seat }, facts.choices(seat)))
    }

    /// Where the betting would stand if the member at `seat` took `action` for `cost` now.
    pub(crate) fn betting_after(&self, seat: Seat, action: Action, cost: Cost) -> Betting {
        self.facts(&self.history).betting_after(seat, action, cost)
    }

    /// What `action` would have cost the member at `seat` at the decision of `moment`, pending
    /// or answered, and where the betting would then have stood. It works from the public facts
    /// of that moment alone.
    pub(crate) fn preview_at(
        &self,
        moment: Moment,
        seat: Seat,
        action: Action,
    ) -> Result<Preview, Refusal> {
        let history = (moment.hand == self.number)
            .then(|| self.history.get(..moment.position))
            .flatten()
            .ok_or(Refusal::NotThePendingDecision)?;
        let facts = self.facts(history);
        let deciding = facts.to_act().ok_or(Refusal::NotThePendingDecision)?;
        if deciding != seat {
            return Err(Refusal::NotThisMembersDecision { deciding });
        }
        let cost = facts.choices(seat).cost_of(action)?;
        let betting = facts.betting_after(seat, action, cost);
        Ok(Preview { cost, betting })
    }

    /// Records the action and everything that follows from it, up to the next decision.
    pub(crate) fn commit(&mut self, seat: Seat, action: Action, cost: Cost) {
        self.history.push(Event::Acted { seat, action, cost });
        self.run();
    }

    fn facts(&self, history: &[Event]) -> PublicFacts {
        let mut facts = self.opening.clone();
        for event in history {
            facts.apply(event);
        }
        facts
    }

    fn run(&mut self) {
        let mut facts = self.facts(&self.history);
        while let Some(event) = self.next_event(&facts) {
            facts.apply(&event);
            self.history.push(event);
        }
    }

    /// What happens next without anyone deciding, or nothing while a decision is pending and
    /// once the hand is over.
    fn next_event(&self, facts: &PublicFacts) -> Option<Event> {
        if facts.big_blind.is_none() {
            let Positions {
                small_blind,
                big_blind,
                ..
            } = self.positions;
            // Nobody posts a small blind that has come to an empty seat.
            let small_blind_due =
                facts.small_blind.is_none() && facts.members.contains_key(&small_blind);
            let (seat, blind, full) = if small_blind_due {
                (small_blind, Blind::Small, Blinds::HOUSE.small)
            } else {
                (big_blind, Blind::Big, Blinds::HOUSE.big)
            };
            let amount = full.min(facts.members[&seat].stack);
            return Some(Event::BlindPosted {
                seat,
                blind,
                amount,
            });
        }
        if facts.to_act().is_some() {
            return None;
        }
        if let Some(excess) = facts.unmatched() {
            return Some(Event::Returned(excess));
        }
        // The last member left takes the chips at once. Otherwise the board is finished and
        // everyone still in shows both cards before any pot is awarded.
        if facts.still_in().count() > 1 {
            if let Some((round, cards)) = self.next_cards(facts.round) {
                let cards = cards.to_vec();
                return Some(Event::BoardDealt { round, cards });
            }
            if facts.still_in().any(|(_, m)| m.holds_concealed_cards) {
                let private_cards = facts
                    .still_in()
                    .map(|(seat, _)| (seat, self.deal.private_cards[&seat]))
                    .collect();
                return Some(Event::Showdown { private_cards });
            }
        }
        let highest = facts.pots().pop()?;
        Some(Event::PotAwarded(award(highest, facts)))
    }

    /// The board cards that follow `round`, with the betting round they open.
    fn next_cards(&self, round: BettingRound) -> Option<(BettingRound, &[Card])> {
        let mut later = BettingRound::ON_THE_BOARD.into_iter();
        let next = later.find(|later| *later > round)?;
        let cards = &self.deal.board[round.board_size()..next.board_size()];
        Some((next, cards))
    }
}
