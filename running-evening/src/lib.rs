//! One evening at The Side Pot as it runs, for the owner and three members who answer in their
//! own time.
//!
//! The way to an evening leads through the [`Hall`], where the owner writes their
//! [`Introduction`] while the members arrive. Sitting down begins the [`RunningEvening`], whose
//! first hand is dealt once everybody has taken their seat.
//!
//! [`RunningEvening`] holds the [`Evening`](poker_unfolded::Evening) and decides everything
//! around it that is no rule of poker: whom to ask, when the next public event comes on show, and
//! who has stopped answering. The owner sees one [`Moment`](poker_unfolded::Moment) at a time.
//! Play goes on from what is on show, so the next member is asked only once the owner has seen
//! everything before.
//!
//! A member is asked a [`Question`] and gives one [`Answer`]. Whoever plays the members stands
//! behind [`Seats`], and nothing here can tell what they are. The game judges every action alike.
//!
//! A [`Line`] can come with an answer. Play stops at it until the owner has read it, also at their
//! own decision. Whoever it is said to may answer first, then anyone mentioned by name. How much
//! is said before play goes on is decided here too. Words change nothing else.
//!
//! Everybody at the table sees a [`Face`] on each member, which [`RunningEvening::face`] tells: the
//! [`Expression`] that they chose for the line on show, or that they think or have dozed off, and
//! otherwise the one that stands. They choose that with every answer, and it comes on show together
//! with what they did, or once their line is read. A member may have expressions of their own, by
//! [`Hall::with_expressions`], and [`Expressions`] says which of them can stand. A question tells
//! its member how the others look, and where a face has changed ([`Looked`]).
//!
//! Whoever does not answer dozes off, and at once when their session has ended. Nobody decides
//! anything for them. The owner wakes them with [`RunningEvening::wake`], one attempt at a time:
//! first the same session goes on, and then a fresh one takes its place. A fresh one is told what
//! its member could know of the evening ([`Recalls`]), and nothing counts any more that the one
//! before it answers. Between hands the owner can go on without them.
//!
//! [`RunningEvening::so_far`] has everything that was done and said, hand by hand. Each line knows
//! whether it came with an action, so its words can stand below that.
//!
//! Whoever keeps a record of the evening gets everything that is new in it, in the order it happened,
//! from [`RunningEvening::take_notes`]. What everybody at the table saw is one kind of these notes,
//! and all the rest another.
//!
//! It opens no file and reads no clock. [`RunningEvening::pass`] is told the time, counted from any
//! start, and [`RunningEvening::due`] says when to call it next.

mod evening;
mod hall;
mod introduction;
mod noted;
mod open;
mod seats;
mod so_far;
mod standing;
mod talk;
mod waking;

pub use evening::{Draft, NotPlaced, RunningEvening, WaitsFor};
pub use hall::{Absence, Arrival, Hall};
pub use introduction::{Introduction, LONGEST_INTRODUCTION, LONGEST_NAME, NotAnIntroduction};
pub use noted::{CameBack, CameWith, Concealed, Noted, Seen};
pub use open::State;
pub use seats::{
    Afterwards, Answer, Asks, Bell, GoesWith, Happened, Looked, News, Question, Recalls, Refused,
    Reply, Seats, Sent, TurnedAway, Wake, Who,
};
pub use so_far::{Entry, HandSoFar};
pub use standing::{Doing, Ending, Standing};
pub use talk::{
    Expression, Expressions, Face, Invitation, LETTERS, LONGEST_LINE, Line, Said, To, Unsayable,
    Unwearable,
};
pub use waking::Dozing;
