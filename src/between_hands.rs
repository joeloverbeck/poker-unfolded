use crate::decision::{Choice, Refusal};
use crate::table::{BUY_IN, Chips, Seat};

/// What a member may do between hands, when no decision is pending. Nobody has to do anything,
/// except that a member with no chips must rebuy or leave before the next hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BetweenHands {
    /// Buys the chips that bring a stack below 200 back to 200.
    TopUp,
    /// Buys 200 chips after losing the whole stack.
    Rebuy,
    /// Leaves the table for the rest of the evening, with the whole stack.
    Leave,
}

/// One member's choice between two hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubmissionBetweenHands {
    /// The number of the hand that has just been played. A choice made after an earlier hand
    /// comes too late.
    pub after_hand: u32,
    /// The member who submits it.
    pub seat: Seat,
    pub choice: BetweenHands,
}

/// What one member may do between hands, each choice with its chips or the rule that closes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoicesBetweenHands {
    /// The chips a top-up buys.
    pub top_up: Choice<Chips, ClosedBetweenHands>,
    /// The chips a rebuy buys.
    pub rebuy: Choice<Chips, ClosedBetweenHands>,
    /// The whole stack, which the member takes away. The rules never close a departure.
    pub leave: Chips,
}

/// The rule that closes a choice between hands, with the numbers behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClosedBetweenHands {
    /// No top-up: the stack is already 200 or more.
    StackAtBuyIn { stack: Chips },
    /// No top-up: the whole stack is gone, so only a rebuy brings in new chips.
    NoChipsLeft,
    /// No rebuy: the member still has chips.
    ChipsLeft { stack: Chips },
}

impl From<ClosedBetweenHands> for Refusal {
    fn from(rule: ClosedBetweenHands) -> Self {
        Refusal::ClosedBetweenHands(rule)
    }
}

impl ChoicesBetweenHands {
    pub(crate) fn with(stack: Chips) -> Self {
        ChoicesBetweenHands {
            top_up: match stack {
                0 => Choice::Closed(ClosedBetweenHands::NoChipsLeft),
                1..BUY_IN => Choice::Offered(BUY_IN - stack),
                _ => Choice::Closed(ClosedBetweenHands::StackAtBuyIn { stack }),
            },
            rebuy: match stack {
                0 => Choice::Offered(BUY_IN),
                _ => Choice::Closed(ClosedBetweenHands::ChipsLeft { stack }),
            },
            leave: stack,
        }
    }

    pub(crate) fn chips_of(&self, choice: BetweenHands) -> Result<Chips, Refusal> {
        match choice {
            BetweenHands::TopUp => self.top_up.offered().copied(),
            BetweenHands::Rebuy => self.rebuy.offered().copied(),
            BetweenHands::Leave => Ok(self.leave),
        }
    }
}
