//! What Bram, Calla and Dorn say aloud in the staged hand: a few authored lines, each said on a
//! public event that everyone at the table saw. Nothing here reads a private card, so the talk
//! is the same whatever the concealed cards are, and it tells the owner nothing the table does
//! not show. A claim in it is only a claim: Dorn did not throw away a six.
//!
//! Nobody advises anyone, and nobody speaks for the owner. The lines are stand-ins' lines for one
//! staged hand. They are no member's voice.

use poker_unfolded::{Action, BettingRound, Event, Rank, Seat, Status, View};

/// One member's turn to speak: their lines, to be read one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Speech {
    pub speaker: Seat,
    pub lines: &'static [&'static str],
}

const BRAM_ALL_IN: &[&str] = &["All of it, then."];

const CALLA_CALLS: &[&str] = &["I\u{2019}ll look."];

/// The chosen still has the first sentence. The second is longer than any the still holds.
const DORN_FOLDS: &[&str] = &[
    "I threw away a six, and now the board shows me its twin.",
    "My grandmother always said that whoever folds first gets to tell the longest story \
     afterwards.",
    "So take your time, all of you, because I have nowhere else to be tonight.",
];

const BRAM_WATCHES: &[&str] = &["Nothing left for me to do now but watch."];

/// What a stand-in says on the latest public event of `view`, if anything.
pub fn prepared_talk(view: &View) -> Option<Speech> {
    let all_in = |seat| {
        let member = view.members.get(&seat);
        member.is_some_and(|member| member.status == Status::AllIn)
    };
    let six_on_the_board = view.board.iter().any(|card| card.rank == Rank::Six);
    let (speaker, lines) = match view.history.last()? {
        Event::Acted { seat: Seat::B, .. } if all_in(Seat::B) => (Seat::B, BRAM_ALL_IN),
        Event::Acted {
            seat: Seat::C,
            action: Action::Call,
            ..
        } if view.board.len() == 3 => (Seat::C, CALLA_CALLS),
        Event::Acted {
            seat: Seat::D,
            action: Action::Fold,
            ..
        } if six_on_the_board => (Seat::D, DORN_FOLDS),
        Event::BoardDealt {
            round: BettingRound::Turn,
            ..
        } if all_in(Seat::B) => (Seat::B, BRAM_WATCHES),
        _ => return None,
    };
    Some(Speech { speaker, lines })
}
