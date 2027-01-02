//! What a member is asked and what they answer. It is the same for whoever plays them.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Card, Event, Moment, Refusal, Seat, View};

use crate::introduction::Introduction;
use crate::talk::{Expression, Invitation, Line, Said, Unsayable, Unwearable};

/// What one member is asked. There is one open question at a time, but for those to take a seat or to
/// come back to it: everybody who is here gets one at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// Its number in the evening, counted from 1. An answer names it.
    pub number: u32,
    /// The member it is for.
    pub seat: Seat,
    /// The session of theirs that it is for. The one that they came to the club with is the first,
    /// and a fresh one gets the next number.
    pub session: u32,
    pub asks: Asks,
    /// Everything this member may know now: their own cards, the public facts, and what they may
    /// answer with what it costs.
    pub view: View,
    /// What happened in public since this member was last asked, or since the evening began. Whoever
    /// comes back to their seat is told what happened since they last answered, because the question
    /// after that may never have reached them. A fresh session is told all of it first.
    pub since: Vec<Happened>,
    /// What has been said since then, by anybody. Nobody is told what was said before they came to
    /// the table.
    pub said: Vec<Said>,
    /// How anybody has come to look another way since then, this member too, in the order it came
    /// on show. Nobody is told of that from before they came to the table either.
    pub looked: Vec<Looked>,
    /// How each of the others looks at the moment on show. The owner is not in it, because they
    /// have no face, and nor is whoever has not taken their seat. That somebody thinks or has dozed
    /// off is told to nobody: they are in it with the face that was seen last.
    pub faces: BTreeMap<Seat, Expression>,
    /// Whoever else has not taken their seat yet. Nobody can speak to them.
    /// The view has them all the same, with the chips that wait for them.
    pub awaited: BTreeSet<Seat>,
    /// Whoever has said they go home after this hand and still sits at the table until the talk
    /// ends or the next hand starts. They can still be spoken to and answer.
    pub going_home: BTreeSet<Seat>,
    /// What everybody at the table lets the others know about themselves, this member too, in their
    /// exact words. It comes with the first question that a session gets, and with any other it is
    /// empty.
    pub introductions: BTreeMap<Seat, Introduction>,
    /// What a fresh session has to know of itself, with the first question that it gets.
    pub recalls: Option<Recalls>,
    /// Why this member is invited to answer a line. It can already have been delivered,
    /// and other lines in `said` may belong to a previous exchange.
    pub invitation: Option<Invitation>,
    /// The standing expression that this member chose last.
    pub wears: Expression,
}

impl Question {
    /// Who said an unnamed line that may be meant for this member. It stays to the table.
    pub fn may_be_from(&self) -> Option<Seat> {
        match self.invitation {
            Some(Invitation::MayBeFrom(by)) => Some(by),
            _ => None,
        }
    }
}

/// What only this member knows of the evening so far, for a fresh session of theirs. The rest is in
/// the [`Question`]: the introductions, public play, and what they heard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recalls {
    /// Their own private cards in each hand so far, by the number of the hand.
    pub cards: BTreeMap<u32, [Card; 2]>,
    /// What they said last that they mean to do after the hand on show.
    pub afterwards: Option<Afterwards>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    /// To take their seat, now that the owner has sat down. It is the first that anybody is asked,
    /// and the answer brings no line.
    TakeSeat,
    /// To come back to it after they have been woken. That answer brings no line either. What they
    /// had been asked before is asked again afterwards, if it still matters.
    ComeBack,
    /// An action for this decision.
    Decide(Moment),
    /// Whether to buy in again or leave, after losing every chip in the hand with this number.
    BuyInOrLeave { after_hand: u32 },
    /// Something to say, if they like. Silence is as good an answer.
    Speak,
}

/// One public event and the moment it led to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Happened {
    pub at: Moment,
    pub event: Event,
}

/// A member has come to look another way for everybody at the table. A face that stays as it was last
/// seen, with a line or without one, is no such change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Looked {
    pub seat: Seat,
    /// The standing expression that they wear from then on.
    pub expression: Expression,
    pub with: GoesWith,
    /// The moment on show when it changed.
    pub at: Moment,
    /// The number of the last line that had been said by then, or 0.
    pub after_line: u32,
}

/// The one thing that a member did or said with the answer that changed their face, for whoever
/// puts the two together. [`CameWith`](crate::CameWith) has the kind of that answer, for the record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoesWith {
    /// The event of theirs that led to this moment, which came without a word.
    Event(Moment),
    /// The line of theirs with this number, alone or with what they did.
    Line(u32),
    /// Nothing that the table saw or heard.
    Nothing,
}

/// What a member answers. It counts once, for the open question it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub question: u32,
    /// The member who gives it.
    pub seat: Seat,
    /// The session of theirs that it comes from.
    pub session: u32,
    pub reply: Reply,
    /// What they say with it, if anything. It comes on show together with what they do.
    pub line: Option<Line>,
    /// Their standing expression from now on, until they answer again. It comes on show together
    /// with what they do, and after a line once that is read. If they name none, the one of their
    /// line stands, or at ease where that one cannot, and without a line they look as they did.
    pub wears: Option<Expression>,
    /// What they mean to do once the hand they are playing is over, if they say so.
    pub afterwards: Option<Afterwards>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Takes the seat, or comes back to it.
    TakeSeat,
    Act(Action),
    BetweenHands(BetweenHands),
    /// Nothing but the line, or silence where there is none.
    Speak,
    /// Something that cannot be read as any of these, as it came. It never counts.
    Unclear(String),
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
    /// It comes from a session whose place a fresh one has taken.
    Replaced,
    /// The question it names is not open: it has its answer, was withdrawn or was never asked.
    NotOpen,
    /// The open question is for another member.
    NotAskedOfYou,
    /// It answers something else than what was asked. The question stays open.
    NotWhatWasAsked,
    /// It cannot be read. The question stays open.
    Unclear,
    /// The game does not allow it. The question stays open.
    ByTheGame(Refusal),
    /// Its line may not be said, and so its action does not count either. The question stays open.
    Unsayable(Unsayable),
    /// Its standing expression cannot be worn, and so nothing else of it counts either. The
    /// question stays open.
    Unwearable(Unwearable),
}

/// Why somebody who was called cannot come, or cannot be woken, for the owner to read. Whoever plays
/// the members knows it, and says it in plain words of their own. What a client's own window says is
/// never among them, because that can hold the member's cards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnedAway {
    pub why: String,
    /// What the owner can do about it before they try again.
    pub remedy: String,
}

/// How a member who has dozed off is to be woken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wake {
    /// The session that plays them goes on.
    SameSession,
    /// A fresh one takes its place, with this number.
    FreshSession(u32),
}

/// What there is to hear of a member, apart from their answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    /// They have arrived, or are awake again. They can be asked.
    Here,
    /// The call, or the attempt to wake them, came to nothing.
    TurnedAway(TurnedAway),
    /// Their session with this number has ended.
    Ended { session: u32 },
}

/// Words that went to one session of a member. They can hold the member's cards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    pub seat: Seat,
    pub session: u32,
    pub words: String,
}

/// A member by the seat that they take, and their place, counted from 0, among everybody who takes
/// it.
pub type Who = (Seat, usize);

/// What makes time pass at once. See [`Seats::rings`].
pub type Bell = Arc<dyn Fn() + Send + Sync>;

/// Whoever plays the members.
///
/// Every time is counted from the same start as the one that
/// [`RunningEvening::pass`](crate::RunningEvening::pass) is given.
pub trait Seats {
    /// A member is called to the club: the one at this place, counted from 0, among everybody who
    /// takes this seat. It is one attempt to bring them. What was under way for this seat before
    /// ends, and nothing is heard of it any more, whoever it was for.
    ///
    /// Everything else that is said of this seat is about the member who was called last.
    fn call(&mut self, seat: Seat, member: usize, now: Duration);

    /// This member has dozed off and is to be woken so. It is one attempt, and nothing is heard of an
    /// earlier one any more.
    ///
    /// A session keeps its place until the fresh one is here. From then on nothing that it answers
    /// counts.
    fn wake(&mut self, seat: Seat, how: Wake, now: Duration);

    /// The attempt to wake this member no longer matters, because they have answered after all or
    /// have left. Nothing is heard of it any more.
    fn stop_waking(&mut self, seat: Seat);

    /// What has happened by now to whom, and was not told before, in the order it happened.
    fn news(&mut self, now: Duration) -> Vec<(Seat, News)>;

    /// A question has opened.
    fn ask(&mut self, question: &Question, now: Duration);

    /// The question no longer matters. An answer to it comes too late.
    fn withdraw(&mut self, question: u32);

    /// The answers that have come by now and were not handed over before, in the order they came.
    fn answers(&mut self, now: Duration) -> Vec<Answer>;

    /// The answer did not count, and only the session that gave it is told why. While its question
    /// is open, another can follow.
    fn refuse(&mut self, answer: &Answer, why: Refused, now: Duration);

    /// When the next answer or the next news comes, where that is known in advance.
    fn next_answer(&self) -> Option<Duration>;

    /// This member has gone home, or the evening is over. They are asked nothing more, and nothing is
    /// heard of them any more. It is told once.
    fn goes_home(&mut self, _seat: Seat) {}

    /// This bell can be rung from now on, from any thread, whenever there is something to hear. Then
    /// time passes at once, also where nothing was due.
    fn rings(&mut self, _bell: Bell) {}

    /// The exact words that went to the sessions and were not handed over before, in the order they
    /// went. Only whoever puts a question into words has any.
    fn sent(&mut self) -> Vec<Sent> {
        Vec::new()
    }
}
