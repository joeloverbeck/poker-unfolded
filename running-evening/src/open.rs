//! A question that has no answer yet, and how it is with whoever has been asked.

use std::time::Duration;

use crate::seats::{Answer, Asks, Question, Refused, Reply};
use crate::talk::Expressions;
use crate::waking::Dozing;

/// How long a member can be silent before they count as dozed off, and how long they can be on
/// their way, or an attempt to wake them can take, before nothing comes of it.
pub(crate) const PATIENCE: Duration = Duration::from_secs(120);

/// How many answers to one question can be refused before the member counts as dozed off.
const TRIES: u32 = 3;

/// How it is with a member who has been asked something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Thinking,
    /// Why is told by [`Dozing`]. Nothing is decided for them, and an answer that still comes
    /// counts.
    DozedOff,
}

pub(crate) struct Open {
    pub(crate) question: Question,
    pub(crate) asked_at: Duration,
    pub(crate) refused: u32,
}

impl Open {
    /// Whether they have dozed off over this question.
    pub(crate) fn dozing(&self, now: Duration) -> Option<Dozing> {
        if self.refused >= TRIES {
            return Some(Dozing::KeptBeingRefused);
        }
        (now >= self.asked_at + PATIENCE).then_some(Dozing::Silent)
    }

    pub(crate) fn state(&self, now: Duration) -> State {
        match self.dozing(now) {
            Some(_) => State::DozedOff,
            None => State::Thinking,
        }
    }

    /// When they count as dozed off, if they do not yet.
    pub(crate) fn dozes_off(&self, now: Duration) -> Option<Duration> {
        (self.state(now) == State::Thinking).then(|| self.asked_at + PATIENCE)
    }

    /// Takes the answer to this question if it is one to take a seat or to come back to it, or
    /// refuses it. Such an answer brings nothing else along but one of `theirs` to wear.
    pub(crate) fn takes_the_seat(
        &mut self,
        answer: &Answer,
        theirs: &Expressions,
    ) -> Result<(), Refused> {
        debug_assert!(matches!(
            self.question.asks,
            Asks::TakeSeat | Asks::ComeBack
        ));
        if answer.seat != self.question.seat {
            return Err(Refused::NotAskedOfYou);
        }
        let why = match answer.reply {
            Reply::TakeSeat if answer.line.is_none() => match answer.wears {
                Some(it) if let Err(why) = theirs.can_wear(it) => Refused::Unwearable(why),
                _ => return Ok(()),
            },
            Reply::Unclear(_) => Refused::Unclear,
            _ => Refused::NotWhatWasAsked,
        };
        self.refused += 1;
        Err(why)
    }
}
