use crate::between_hands::ClosedBetweenHands;
use crate::pots::{Pot, Return};
use crate::table::{BettingRound, Chips, Moment, Seat};

/// The one decision that is pending, and whose it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decision {
    /// The moment that waits for the decision. It names the decision in a [`Submission`].
    pub moment: Moment,
    pub seat: Seat,
}

/// What a member may do at a decision. All-in is a bet, call or raise that uses the whole
/// stack. An amount is always the member's total for the betting round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Check,
    Bet { to: Chips },
    Call,
    Raise { to: Chips },
    Fold,
}

/// One member's action for one decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Submission {
    /// The decision this answers, by its [`Decision::moment`].
    pub decision: Moment,
    /// The member who submits it.
    pub seat: Seat,
    pub action: Action,
}

/// The four numbers of an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cost {
    /// Chips the member already has in for this betting round.
    pub already_in: Chips,
    pub to_add: Chips,
    /// The member's resulting total for this betting round.
    pub total: Chips,
    /// Chips left in the member's stack afterwards.
    pub left: Chips,
}

/// Every action at a decision, each one offered or closed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choices {
    pub check: Choice<Cost>,
    pub bet: Choice<Sizes>,
    pub call: Choice<Call>,
    pub raise: Choice<Sizes>,
    /// The rules never close a fold, even when a check is free.
    pub fold: Cost,
}

/// Something a member may do now, or the rule that closes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice<T, Rule = ClosedBy> {
    Offered(T),
    Closed(Rule),
}

/// The least and the most a member may bet or raise to. Every whole total between them is
/// legal. They are equal when only the whole stack will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sizes {
    pub least: Cost,
    pub most: Cost,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub cost: Cost,
    /// What the member calls for, when the call takes their whole stack.
    pub whole_stack: Option<WholeStackCall>,
}

/// What an all-in call would leave to win.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WholeStackCall {
    /// The pots the caller could win, from the main pot up, as they are right after the call.
    pub can_win: Vec<Pot>,
    /// Whose answer to come can still add chips to those pots, in the order they decide. The
    /// amounts are final when this is empty. A member who already has as much in as the caller
    /// is not here, even if they still have a decision: the caller can win no more from them.
    pub can_still_add: Vec<Seat>,
    /// The rival's chips that would go back at once, because nobody could match them any
    /// more.
    pub returned: Option<Return>,
}

/// Where the betting of a hand stands: who still has a decision in this betting round, or what
/// comes once nobody has. Everyone's view holds the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Betting {
    /// Everyone who still has a decision in this betting round, in the order they decide, with
    /// the pending decision first. Each has the choices that would be theirs if nothing changed
    /// before their turn. These are rights as things stand, and no promise: a raise can give a
    /// member another decision, and a fold or a call can leave nobody to answer them.
    Decisions(Vec<Outstanding>),
    /// Nobody has a decision left in this betting round. The board cards of `next` come, and
    /// there is betting on them.
    RoundOver { next: BettingRound },
    /// Nobody can bet any more in this hand. Any board cards still to come are dealt, and
    /// everyone still in shows their cards.
    Over,
    /// Everyone else has folded. This member takes the chips without showing any card.
    Uncontested { seat: Seat },
}

/// A member who still has a decision in this betting round.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outstanding {
    pub seat: Seat,
    /// What they could do if their decision came with nothing changed before it.
    pub choices: Choices,
}

/// What an action would cost, and where the betting would stand after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    pub cost: Cost,
    pub betting: Betting,
    /// How far a bet or a raise would put the target up: a raise to 50 against a target of 30
    /// puts it up by 20. Nothing for an action that leaves the target as it is.
    pub raises_target_by: Option<Chips>,
}

/// The rule that closes an action, with its numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClosedBy {
    /// No check: the target is above what the member has in.
    TargetToMatch { target: Chips, already_in: Chips },
    /// No bet: this betting round already has a target. A raise would increase it.
    RoundAlreadyOpen { target: Chips },
    /// No call: the member has already matched the target.
    NothingToCall { target: Chips },
    /// No raise: nobody has bet in this betting round.
    NothingToRaise,
    /// No raise: the whole stack does not go above the target.
    StackWithinTarget {
        whole_stack_to: Chips,
        target: Chips,
    },
    /// No raise: every rival still in the hand is all-in.
    NoRivalCanRespond,
    /// No raise: since the member last acted the target has risen by less than the full
    /// increment.
    NotReopened {
        risen_by: Chips,
        full_increment: Chips,
    },
}

/// Why a submission was refused. A refusal changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The submission names a decision that is not pending. It came late, or it was sent
    /// twice.
    NotThePendingDecision,
    /// The pending decision is another member's.
    NotThisMembersDecision { deciding: Seat },
    /// The rules do not let this member take this action now.
    ClosedAction(ClosedBy),
    /// The total is below the least one offered, and is not all-in.
    BelowTheLeast { least: Chips },
    /// The total is more than the member's whole stack makes.
    AboveTheStack { most: Chips },
    /// A betting action, but no hand is being played.
    BetweenHands,
    /// The rules do not let this member make this choice between hands.
    ClosedBetweenHands(ClosedBetweenHands),
    /// A top-up, a rebuy or a departure, but a hand is being played.
    HandBeingPlayed,
    /// A choice between hands that names another hand than the last one. It came late.
    NotTheLastHand { last: u32 },
    /// A choice between hands for a seat that stands empty.
    NotAtTheTable,
    /// Anything at all, once the evening is over.
    EveningOver,
}

impl Choices {
    pub(crate) fn cost_of(&self, action: Action) -> Result<Cost, Refusal> {
        match action {
            Action::Check => self.check.offered().copied(),
            Action::Call => self.call.offered().map(|call| call.cost),
            Action::Fold => Ok(self.fold),
            Action::Bet { to } => self.bet.offered()?.cost_of(to),
            Action::Raise { to } => self.raise.offered()?.cost_of(to),
        }
    }
}

impl<T, Rule: Copy + Into<Refusal>> Choice<T, Rule> {
    pub(crate) fn offered(&self) -> Result<&T, Refusal> {
        match self {
            Choice::Offered(offer) => Ok(offer),
            Choice::Closed(rule) => Err((*rule).into()),
        }
    }
}

impl From<ClosedBy> for Refusal {
    fn from(rule: ClosedBy) -> Self {
        Refusal::ClosedAction(rule)
    }
}

impl Sizes {
    fn cost_of(&self, total: Chips) -> Result<Cost, Refusal> {
        let Sizes { least, most } = self;
        if total < least.total {
            return Err(Refusal::BelowTheLeast { least: least.total });
        }
        if total > most.total {
            return Err(Refusal::AboveTheStack { most: most.total });
        }
        Ok(Cost {
            already_in: most.already_in,
            to_add: total - most.already_in,
            total,
            left: most.total - total,
        })
    }
}
