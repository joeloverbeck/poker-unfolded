//! What a member is asked and what they answer. It is the same for whoever plays them.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Event, Moment, Refusal, Seat, View};

use crate::introduction::Introduction;
use crate::talk::{Line, Said, Unsayable};

/// What one member is asked. There is one open question at a time, but for the one to take a seat:
/// everybody who is here gets that at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// Its number in the evening, counted from 1. An answer names it.
    pub number: u32,
    /// The member it is for.
    pub seat: Seat,
    pub asks: Asks,
    /// Everything this member may know now: their own cards, the public facts, and what they may
    /// answer with what it costs.
    pub view: View,
    /// What happened in public since this member was last asked, or since the evening began.
    pub since: Vec<Happened>,
    /// What has been said since then, by anybody. Nobody is told what was said before they came to
    /// the table.
    pub said: Vec<Said>,
    /// Whoever else has not taken their seat yet. They hear nothing, and nobody can speak to them.
    /// The view has them all the same, with the chips that wait for them.
    pub awaited: BTreeSet<Seat>,
    /// With the question to take a seat, what everybody at the table lets the others know about
    /// themselves, this member too, in their exact words. With any other it is empty.
    pub introductions: BTreeMap<Seat, Introduction>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    /// To take their seat, now that the owner has sat down. It is the first that anybody is asked,
    /// and the answer brings no line.
    TakeSeat,
    /// An action for this decision.
    Decide(Moment),
    /// Whether to buy in again or leave, after losing every chip in the hand with this number.
    BuyInOrLeave { after_hand: u32 },
    /// Something to say, if they like. Silence is as good an answer.
    Speak,
}

/// One public event and the number of its hand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Happened {
    pub hand: u32,
    pub event: Event,
}

/// What a member answers. It counts once, for the open question it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub question: u32,
    /// The member who gives it.
    pub seat: Seat,
    pub reply: Reply,
    /// What they say with it, if anything. It comes on show together with what they do.
    pub line: Option<Line>,
    /// What they mean to do once the hand they are playing is over, if they say so.
    pub afterwards: Option<Afterwards>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    TakeSeat,
    Act(Action),
    BetweenHands(BetweenHands),
    /// Nothing but the line, or silence where there is none.
    Speak,
}

/// What a member means to do after the hand. It holds until they say something else, and until
/// they say anything they stay. Nobody else learns of it before the hand is settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Afterwards {
    /// Stays with the chips they have.
    Stay,
    /// Tops up to 200 if they have fewer. It says nothing of what they do without any chips, so
    /// they are asked that all the same.
    TopUp,
    /// Goes home with the whole stack, also when that is nothing.
    Leave,
}

/// Why an answer does not count. It changed nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The question it names is not open: it has its answer, was withdrawn or was never asked.
    NotOpen,
    /// The open question is for another member.
    NotAskedOfYou,
    /// It answers something else than what was asked. The question stays open.
    NotWhatWasAsked,
    /// The game does not allow it. The question stays open.
    ByTheGame(Refusal),
    /// Its line may not be said, and so its action does not count either. The question stays open.
    Unsayable(Unsayable),
}

/// Why somebody who was called cannot come, for the owner to read. Whoever plays the members knows
/// it, and says it in plain words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnedAway {
    pub why: String,
    /// What the owner can do about it before they call again.
    pub remedy: String,
}

/// Whoever plays the members.
///
/// Every time is counted from the same start as the one that
/// [`RunningEvening::pass`](crate::RunningEvening::pass) is given.
pub trait Seats {
    /// This member is called to the club. It is one attempt to bring them, and nothing is heard of
    /// an earlier one any more.
    fn call(&mut self, seat: Seat, now: Duration);

    /// Who has arrived by now, or been turned away, and was not told before, in the order it
    /// happened. Somebody who has arrived can be asked.
    fn arrivals(&mut self, now: Duration) -> Vec<(Seat, Result<(), TurnedAway>)>;

    /// A question has opened.
    fn ask(&mut self, question: &Question, now: Duration);

    /// The question no longer matters. An answer to it comes too late.
    fn withdraw(&mut self, question: u32);

    /// The answers that have come by now and were not handed over before, in the order they came.
    fn answers(&mut self, now: Duration) -> Vec<Answer>;

    /// The answer did not count. While its question is open, another can follow.
    fn refuse(&mut self, answer: &Answer, why: Refused, now: Duration);

    /// When the next answer or the next arrival comes, where that is known in advance.
    fn next_answer(&self) -> Option<Duration>;
}
