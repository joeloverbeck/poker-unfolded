//! Steps for playing an evening of several hands, shared by the tests of what carries over
//! from one hand to the next.

use poker_unfolded::{
    Action, BetweenHands, Evening, NoNextHand, Seat, StagedDeal, StagedTable, Submission,
    SubmissionBetweenHands,
};

use crate::support::{SEATS, act, cards, deciding, views};

/// Four members with these opening stacks and D on the button, so that A posts the first small
/// blind and B the first big blind, as in the key's "Button movement".
pub fn four_members(human: Seat, opening_stacks: [u32; 4]) -> Evening {
    let table = table_for_four(human, opening_stacks);
    Evening::staged(table, deal_to(SEATS)).expect("a legal staged evening")
}

/// The table of [`four_members`], before anything is dealt.
pub fn table_for_four(human: Seat, opening_stacks: [u32; 4]) -> StagedTable {
    let names = SEATS.map(|seat| format!("Member {seat:?}"));
    let mut table = StagedTable::for_a_new_evening(names, human, Seat::D);
    for (member, stack) in table.members.values_mut().zip(opening_stacks) {
        member.stack = stack;
    }
    table
}

/// Cards for a hand between the members at these seats. At a showdown B's three kings beat D's
/// three nines, which beat the high cards of A and C.
pub fn deal_to(seats: impl IntoIterator<Item = Seat>) -> StagedDeal {
    let private_cards = |seat| match seat {
        Seat::A => cards("A♣ Q♦"),
        Seat::B => cards("K♥ K♦"),
        Seat::C => cards("J♥ T♦"),
        Seat::D => cards("9♣ 9♠"),
    };
    let dealt = seats.into_iter().map(|seat| (seat, private_cards(seat)));
    StagedDeal {
        private_cards: dealt.collect(),
        board: cards("K♠ 9♥ 7♦ 4♣ 2♠"),
    }
}

/// The seats where somebody sits now.
pub fn occupied(evening: &Evening) -> Vec<Seat> {
    views(evening)[0].members.keys().copied().collect()
}

/// Every stack at the table now, by seat.
pub fn stacks(evening: &Evening) -> Vec<(Seat, u32)> {
    let members = &views(evening)[0].members;
    members.iter().map(|(seat, m)| (*seat, m.stack)).collect()
}

/// Starts the next hand for everyone still at the table.
pub fn next_hand(evening: &mut Evening) {
    let deal = deal_to(occupied(evening));
    evening
        .next_staged_hand(deal)
        .expect("nothing keeps the next hand from starting");
}

/// Everyone folds in turn until one member is left.
pub fn everyone_folds(evening: &mut Evening) {
    while let Some(seat) = deciding(evening) {
        act(evening, seat, Action::Fold);
    }
}

/// This choice of the member at `seat`, after the hand that has just been played.
pub fn choose(evening: &Evening, seat: Seat, choice: BetweenHands) -> SubmissionBetweenHands {
    SubmissionBetweenHands {
        after_hand: views(evening)[0].moment.hand,
        seat,
        choice,
    }
}

/// The member at `seat` makes this choice before the next hand.
pub fn between_hands(evening: &mut Evening, seat: Seat, choice: BetweenHands) {
    let submission = choose(evening, seat, choice);
    evening
        .submit_between_hands(submission)
        .expect("the choice is legal");
}

/// The member at `seat` leaves between hands.
pub fn leave(evening: &mut Evening, seat: Seat) {
    between_hands(evening, seat, BetweenHands::Leave);
}

/// Something that a member submitted, or the start of the next hand. The accepted steps of an
/// evening are enough to play it again.
#[derive(Clone, Copy, Debug)]
pub enum Step {
    Acted(Submission),
    BetweenHands(SubmissionBetweenHands),
    /// The start of the hand with this number.
    NextHand(u32),
}

/// Takes a step that the rules allow. `next_hand` starts the hand with the number it is given.
pub fn take_step(
    evening: &mut Evening,
    step: Step,
    next_hand: impl FnOnce(&mut Evening, u32) -> Result<(), NoNextHand>,
) {
    match step {
        Step::Acted(submission) => {
            evening.submit(submission).expect("a legal action");
        }
        Step::BetweenHands(submission) => {
            let submitted = evening.submit_between_hands(submission);
            submitted.expect("a legal choice");
        }
        Step::NextHand(hand) => {
            let started = next_hand(evening, hand);
            started.expect("nothing keeps the next hand from starting");
        }
    }
}
