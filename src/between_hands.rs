use crate::table::Seat;

/// What a member may do between hands, when no decision is pending.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BetweenHands {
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
