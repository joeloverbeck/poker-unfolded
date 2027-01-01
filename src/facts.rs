use std::collections::{BTreeMap, BTreeSet};

use crate::cards::Card;
use crate::decision::{
    Action, Betting, Call, Choice, Choices, ClosedBy, Cost, Outstanding, Preview, Refusal, Sizes,
    WholeStackCall,
};
use crate::pots::{self, Pot, Return, Unmatched};
use crate::settlement::{AwardedPot, Settlement};
use crate::table::{BettingRound, Blind, Blinds, Chips, Seat};
use crate::view::{Event, Member, PotTotal, Status, TargetSetter, Wager};

/// What everyone at the table may know of a hand at one moment, and the betting rules that
/// follow from it.
///
/// Concealed cards never enter here. That is what keeps them out of every view: a view is
/// these facts and one member's own cards.
#[derive(Clone)]
pub(crate) struct PublicFacts {
    pub(crate) button: Seat,
    pub(crate) small_blind: Option<Seat>,
    pub(crate) big_blind: Option<Seat>,
    pub(crate) round: BettingRound,
    pub(crate) board: Vec<Card>,
    /// Everyone dealt into the hand, also those who have left since.
    pub(crate) members: BTreeMap<Seat, Member>,
    /// Who has left the table since the hand ended.
    gone: BTreeSet<Seat>,
    pub(crate) full_increment: Chips,
    pub(crate) target_set_by: Option<TargetSetter>,
    /// The target before asking who is left to match it. Read it through [`Self::target`].
    nominal_target: Chips,
    /// The target each member last acted on in this betting round.
    acted_on: BTreeMap<Seat, Chips>,
    /// The next decision is looked for clockwise from here.
    decision_after: Seat,
    returns: Vec<Return>,
    /// The pots awarded so far, from the highest side pot down.
    awarded: Vec<AwardedPot>,
    /// How the hand ended, once nothing is left in the middle.
    pub(crate) settlement: Option<Settlement>,
}

impl PublicFacts {
    /// A hand before its blinds. `members` have their opening stacks.
    pub(crate) fn opening(button: Seat, members: BTreeMap<Seat, Member>) -> Self {
        PublicFacts {
            button,
            small_blind: None,
            big_blind: None,
            round: BettingRound::BeforeTheFlop,
            board: Vec::new(),
            members,
            gone: BTreeSet::new(),
            full_increment: Blinds::HOUSE.big,
            nominal_target: 0,
            target_set_by: None,
            acted_on: BTreeMap::new(),
            decision_after: button,
            returns: Vec::new(),
            awarded: Vec::new(),
            settlement: None,
        }
    }

    /// Moves on by one entry of the public history. Nothing else changes these facts.
    pub(crate) fn apply(&mut self, event: &Event) {
        match event {
            Event::BlindPosted {
                seat,
                blind,
                amount,
                ..
            } => {
                self.put_in(*seat, *amount);
                match blind {
                    Blind::Small => self.small_blind = Some(*seat),
                    Blind::Big => {
                        self.big_blind = Some(*seat);
                        self.decision_after = *seat;
                        // Even when the big blind is short, the others play for a full one.
                        self.set_target(*seat, Wager::BigBlind, Blinds::HOUSE.big);
                        // The big blind is the last to post, so the private cards come now.
                        for member in self.members.values_mut() {
                            member.holds_concealed_cards = true;
                        }
                    }
                }
            }
            Event::Acted { seat, action, cost } => {
                self.put_in(*seat, cost.to_add);
                match action {
                    Action::Bet { to } => self.set_target(*seat, Wager::Bet, *to),
                    Action::Raise { to } => self.set_target(*seat, Wager::Raise, *to),
                    Action::Fold => {
                        let member = self.member_mut(*seat);
                        member.status = Status::Folded;
                        member.holds_concealed_cards = false;
                    }
                    Action::Check | Action::Call => {}
                }
                self.acted_on.insert(*seat, self.nominal_target);
                self.decision_after = *seat;
            }
            Event::BoardDealt { round, cards } => {
                self.round = *round;
                self.board.extend(cards);
                self.close_betting_round();
                self.acted_on.clear();
                self.decision_after = self.button;
            }
            Event::Returned(returned) => {
                let Return { seat, amount } = *returned;
                let member = self.member_mut(seat);
                member.stack += amount;
                member.commitment -= amount;
                member.contribution -= amount;
                // Even a member who bet the whole stack has chips behind again.
                member.status = Status::In;
                self.returns.push(*returned);
                self.settle_if_nothing_is_left();
            }
            Event::Showdown { private_cards } => {
                for (seat, cards) in private_cards {
                    let member = self.member_mut(*seat);
                    member.revealed_cards = Some(*cards);
                    member.holds_concealed_cards = false;
                }
            }
            Event::PotAwarded(awarded) => {
                self.close_betting_round();
                for award in &awarded.awards {
                    self.member_mut(award.seat).stack += award.amount;
                }
                self.awarded.push(awarded.clone());
                self.settle_if_nothing_is_left();
            }
            Event::ToppedUp { seat, amount } | Event::Rebought { seat, amount } => {
                self.member_mut(*seat).stack += amount;
            }
            Event::Left { taken_away } => {
                for seat in taken_away.keys() {
                    self.member_mut(*seat).stack = 0;
                    self.gone.insert(*seat);
                }
            }
        }
    }

    /// Ends the hand once the middle is empty. That comes with the last award, or with the
    /// return of a big blind that nobody called when nobody posted the small blind.
    fn settle_if_nothing_is_left(&mut self) {
        if self.pot().total() > 0 {
            return;
        }
        self.close_betting_round();
        let members = self.members.iter();
        self.settlement = Some(Settlement {
            returns: self.returns.clone(),
            pots: self.awarded.clone(),
            closing_stacks: members.map(|(seat, m)| (*seat, m.stack)).collect(),
        });
    }

    /// Everyone who has not left.
    pub(crate) fn at_the_table(&self) -> BTreeMap<Seat, Member> {
        let mut members = self.members.clone();
        members.retain(|seat, _| !self.gone.contains(seat));
        members
    }

    /// Everyone who played this hand and has left since.
    pub(crate) fn departed(&self) -> BTreeMap<Seat, Member> {
        let mut members = self.members.clone();
        members.retain(|seat, _| self.gone.contains(seat));
        members
    }

    /// Moves everyone's commitments into the middle.
    fn close_betting_round(&mut self) {
        for member in self.members.values_mut() {
            member.commitment = 0;
        }
        self.full_increment = Blinds::HOUSE.big;
        self.nominal_target = 0;
        self.target_set_by = None;
    }

    fn put_in(&mut self, seat: Seat, chips: Chips) {
        let member = self.member_mut(seat);
        member.stack -= chips;
        member.commitment += chips;
        member.contribution += chips;
        if member.stack == 0 {
            member.status = Status::AllIn;
        }
    }

    /// Raises the target to `target`, by a wager whose chips are already in.
    fn set_target(&mut self, seat: Seat, by: Wager, target: Chips) {
        // A smaller increase, which only an all-in can make, leaves the full increment.
        let increase = target - self.nominal_target;
        self.full_increment = self.full_increment.max(increase);
        self.nominal_target = target;
        let member = &self.members[&seat];
        self.target_set_by = Some(TargetSetter {
            seat,
            by,
            total: member.commitment,
            all_in: member.status == Status::AllIn,
        });
    }

    fn member_mut(&mut self, seat: Seat) -> &mut Member {
        self.members
            .get_mut(&seat)
            .expect("only seated members appear in the public history")
    }

    /// What a member must have in for this betting round to stay in the hand.
    pub(crate) fn target(&self) -> Chips {
        if self.funded().count() > 1 {
            return self.nominal_target;
        }
        // With one funded member left, only the chips really put in can be matched. A big
        // blind that could not post in full is worth no more than it posted.
        let most_in = self.members.values().map(|member| member.commitment).max();
        self.nominal_target.min(most_in.unwrap_or(0))
    }

    pub(crate) fn pot(&self) -> PotTotal {
        let contributions: Chips = self.members.values().map(|m| m.contribution).sum();
        let awarded: Chips = self.awarded.iter().map(|awarded| awarded.pot.amount).sum();
        let this_round = self.members.values().map(|m| m.commitment).sum();
        PotTotal {
            earlier_rounds: contributions - awarded - this_round,
            this_round,
        }
    }

    /// The matched chips not yet awarded as pots, from the main pot up.
    pub(crate) fn pots(&self) -> Vec<Pot> {
        let mut pots = pots::pots(&self.members);
        // The highest pot is awarded first.
        pots.truncate(pots.len() - self.awarded.len());
        pots
    }

    pub(crate) fn unmatched(&self) -> Option<Return> {
        pots::unmatched(&self.members)
    }

    /// The unmatched chips with the members who can still play for them.
    pub(crate) fn still_to_match(&self) -> Option<Unmatched> {
        let Return { seat, amount } = self.unmatched()?;
        let matched = self.members[&seat].contribution - amount;
        let mut eligible = self.has_to_answer(seat);
        // A short stack may end below what others have matched already.
        eligible.retain(|rival| {
            let rival = &self.members[rival];
            rival.contribution + rival.stack > matched
        });
        eligible.push(seat);
        eligible.sort_unstable();
        Some(Unmatched {
            seat,
            amount,
            eligible,
        })
    }

    /// The rivals who still have to answer what this member has in, clockwise from them: those with chips left
    /// and less in.
    fn has_to_answer(&self, seat: Seat) -> Vec<Seat> {
        let most = self.members[&seat].contribution;
        let mut rivals = seat.clockwise().to_vec();
        rivals.retain(|rival| {
            let rival = self.members.get(rival);
            rival.is_some_and(|it| it.status == Status::In && it.contribution < most)
        });
        rivals
    }

    /// The members who have not folded.
    pub(crate) fn still_in(&self) -> impl Iterator<Item = (Seat, &Member)> {
        self.members
            .iter()
            .filter(|(_, member)| member.status != Status::Folded)
            .map(|(seat, member)| (*seat, member))
    }

    /// The members still in the hand who have chips left to wager.
    fn funded(&self) -> impl Iterator<Item = Seat> {
        self.members
            .iter()
            .filter(|(_, member)| member.status == Status::In)
            .map(|(seat, _)| *seat)
    }

    /// The member who must decide now, if anyone must.
    pub(crate) fn to_act(&self) -> Option<Seat> {
        let mut seats = self.decision_after.clockwise().into_iter();
        seats.find(|seat| self.has_a_decision(*seat))
    }

    /// Whether the member at `seat` has a decision to come in this betting round, as things
    /// stand.
    fn has_a_decision(&self, seat: Seat) -> bool {
        if self.big_blind.is_none() || self.still_in().count() < 2 {
            return false;
        }
        let several_funded = self.funded().count() > 1;
        self.members.get(&seat).is_some_and(|member| {
            let owes = member.commitment < self.target();
            // Nobody could answer a bet from the only funded member, so that member is
            // asked only to match what is already in.
            let not_yet_asked = several_funded && !self.acted_on.contains_key(&seat);
            member.status == Status::In && (owes || not_yet_asked)
        })
    }

    /// Where the betting stands, from the moment the blinds are in until the hand is settled.
    pub(crate) fn betting(&self) -> Option<Betting> {
        if self.big_blind.is_none() || self.settlement.is_some() {
            return None;
        }
        if let Some(first) = self.to_act() {
            // The rest follow clockwise from the pending decision.
            let then = first.clockwise().into_iter().take(3);
            let seats = std::iter::once(first).chain(then);
            let outstanding = seats.filter(|seat| self.has_a_decision(*seat));
            let outstanding = outstanding.map(|seat| Outstanding {
                seat,
                choices: self.choices(seat),
            });
            return Some(Betting::Decisions(outstanding.collect()));
        }
        let still_in: Vec<Seat> = self.still_in().map(|(seat, _)| seat).collect();
        if let [seat] = still_in[..] {
            return Some(Betting::Uncontested { seat });
        }
        let mut later = BettingRound::ON_THE_BOARD.into_iter();
        let next = later.find(|later| *later > self.round);
        Some(match next {
            Some(next) if self.funded().count() > 1 => Betting::RoundOver { next },
            _ => Betting::Over,
        })
    }

    /// What `action` would cost the member at `seat` if the pending decision were theirs, and
    /// where the betting would stand after it.
    pub(crate) fn preview(&self, seat: Seat, action: Action) -> Result<Preview, Refusal> {
        let cost = self.choices(seat).cost_of(action)?;
        // An offered bet or raise always goes above the target.
        let raises_target_by = match action {
            Action::Bet { to } | Action::Raise { to } => Some(to - self.target()),
            Action::Check | Action::Call | Action::Fold => None,
        };
        Ok(Preview {
            cost,
            betting: self.betting_after(seat, action, cost),
            raises_target_by,
        })
    }

    /// Where the betting would stand after the member at `seat` took `action` for `cost`.
    fn betting_after(&self, seat: Seat, action: Action, cost: Cost) -> Betting {
        let mut after = self.clone();
        after.apply(&Event::Acted { seat, action, cost });
        after
            .betting()
            .expect("an action leaves the hand unsettled")
    }

    /// What the member at `seat` may do if the pending decision is theirs.
    pub(crate) fn choices(&self, seat: Seat) -> Choices {
        let member = &self.members[&seat];
        let target = self.target();
        let already_in = member.commitment;
        let whole_stack_to = already_in + member.stack;
        let owes = already_in < target;
        let cost = |total: Chips| Cost {
            already_in,
            to_add: total - already_in,
            total,
            left: whole_stack_to - total,
        };
        // A member who cannot reach a full bet or raise may still go all-in.
        let sizes = Sizes {
            least: cost(whole_stack_to.min(target + self.full_increment)),
            most: cost(whole_stack_to),
        };
        Choices {
            check: if owes {
                Choice::Closed(ClosedBy::TargetToMatch { target, already_in })
            } else {
                Choice::Offered(cost(already_in))
            },
            bet: if target == 0 {
                Choice::Offered(sizes)
            } else {
                Choice::Closed(ClosedBy::RoundAlreadyOpen { target })
            },
            call: if owes {
                Choice::Offered(self.call(seat, cost(whole_stack_to.min(target))))
            } else {
                Choice::Closed(ClosedBy::NothingToCall { target })
            },
            raise: match self.raise_closed_by(seat, whole_stack_to) {
                None => Choice::Offered(sizes),
                Some(rule) => Choice::Closed(rule),
            },
            fold: cost(already_in),
        }
    }

    fn call(&self, seat: Seat, cost: Cost) -> Call {
        let whole_stack = (cost.left == 0).then(|| {
            let mut called = self.clone();
            called.apply(&Event::Acted {
                seat,
                action: Action::Call,
                cost,
            });
            // While someone can still answer, the rival's extra chips may yet be matched.
            let settled = called.to_act().is_none();
            let mut can_win = called.pots();
            can_win.retain(|pot| pot.eligible.contains(&seat));
            WholeStackCall {
                can_win,
                // Whoever has chips left and less in than the caller has to answer the target.
                can_still_add: called.has_to_answer(seat),
                returned: called.unmatched().filter(|_| settled),
            }
        });
        Call { cost, whole_stack }
    }

    fn raise_closed_by(&self, seat: Seat, whole_stack_to: Chips) -> Option<ClosedBy> {
        let target = self.target();
        if target == 0 {
            return Some(ClosedBy::NothingToRaise);
        }
        if whole_stack_to <= target {
            return Some(ClosedBy::StackWithinTarget {
                whole_stack_to,
                target,
            });
        }
        if self.funded().all(|funded| funded == seat) {
            return Some(ClosedBy::NoRivalCanRespond);
        }
        // Until a member acts they have their full raising right. Afterwards only a target
        // that has gone up by the full increment, in one raise or several, gives it back.
        let risen_by = target - self.acted_on.get(&seat)?;
        let full_increment = self.full_increment;
        (risen_by < full_increment).then_some(ClosedBy::NotReopened {
            risen_by,
            full_increment,
        })
    }
}
