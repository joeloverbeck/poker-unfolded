use std::collections::BTreeMap;

use crate::cards::Card;
use crate::decision::{Action, Choices, Cost, Decision};
use crate::facts::PublicFacts;
use crate::settlement::award;
use crate::staging::StagedDeal;
use crate::table::{BettingRound, Blind, Blinds, Moment, Seat};
use crate::view::{Event, Member, View};

/// One hand: its concealed deal and its public history.
///
/// The history is the only record of what happened. The facts of any moment are worked out
/// from the entries before it, so an earlier view cannot be rewritten by what came later.
pub(crate) struct Hand {
    number: u32,
    opening: PublicFacts,
    /// Who must post the small blind.
    small_blind: Seat,
    /// Who must post the big blind.
    big_blind: Seat,
    deal: StagedDeal,
    history: Vec<Event>,
}

impl Hand {
    /// Starts a hand, posts the blinds and stops at the first decision.
    ///
    /// `members` have their opening stacks, and the button is at an occupied seat.
    pub(crate) fn start(
        number: u32,
        button: Seat,
        members: BTreeMap<Seat, Member>,
        deal: StagedDeal,
    ) -> Self {
        let after = |seat: Seat| {
            seat.clockwise()
                .into_iter()
                .find(|next| members.contains_key(next))
                .expect("a hand has members")
        };
        // With two members the button posts the small blind.
        let small_blind = if members.len() == 2 {
            button
        } else {
            after(button)
        };
        let big_blind = after(small_blind);
        let mut hand = Hand {
            number,
            opening: PublicFacts::opening(button, members),
            small_blind,
            big_blind,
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
        if !facts.members.contains_key(&seat) {
            return None;
        }
        let to_act = facts.to_act();
        Some(View {
            seat,
            moment,
            // The cards are dealt once the big blind, the last to post, is in.
            private_cards: facts.big_blind.map(|_| self.deal.private_cards[&seat]),
            choices: (to_act == Some(seat)).then(|| facts.choices(seat)),
            decision: to_act.map(|seat| Decision { moment, seat }),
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
            settlement: facts.settlement(),
            board: facts.board,
            members: facts.members,
            history: history.to_vec(),
        })
    }

    pub(crate) fn now(&self) -> Moment {
        Moment {
            hand: self.number,
            position: self.history.len(),
        }
    }

    /// The pending decision with its choices.
    pub(crate) fn pending(&self) -> Option<(Decision, Choices)> {
        let facts = self.facts(&self.history);
        let seat = facts.to_act()?;
        let moment = self.now();
        Some((Decision { moment, seat }, facts.choices(seat)))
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
            let (seat, blind, full) = if facts.small_blind.is_none() {
                (self.small_blind, Blind::Small, Blinds::HOUSE.small)
            } else {
                (self.big_blind, Blind::Big, Blinds::HOUSE.big)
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
        let board = &self.deal.board;
        match round {
            BettingRound::BeforeTheFlop => Some((BettingRound::Flop, &board[..3])),
            BettingRound::Flop => Some((BettingRound::Turn, &board[3..4])),
            BettingRound::Turn => Some((BettingRound::River, &board[4..])),
            BettingRound::River => None,
        }
    }
}
