//! Members of an evening who answer as a test tells them. The fast tests and the program of the
//! native test both use them.

use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Choice, View};
use running_evening::{Afterwards, Answer, Asks, Line, Question, Refused, Reply, Seats};

/// The answers that a member sends, and how long each takes, once they are asked or the game has
/// refused what they sent. The number says how often it has refused them at this question.
pub type Sends = fn(&Question, u32) -> Vec<(Duration, Reply)>;

/// What a member says with an answer that they mean to do after the hand.
pub type Means = fn(&View) -> Option<Afterwards>;

/// The line that comes with an answer.
pub type Says = fn(&Question) -> Option<Line>;

pub struct Answers {
    sends: Sends,
    means: Means,
    says: Says,
    asked: Option<(Question, u32)>,
    coming: Vec<(Duration, Answer)>,
}

impl Answers {
    pub fn of(sends: Sends, means: Means) -> Self {
        Answers {
            sends,
            means,
            says: |_| None,
            asked: None,
            coming: Vec::new(),
        }
    }

    /// The same members, who also talk.
    pub fn who_say(self, says: Says) -> Self {
        Answers { says, ..self }
    }

    fn send(&mut self, now: Duration) {
        let Some((question, refused)) = &self.asked else {
            return;
        };
        for (takes, reply) in (self.sends)(question, *refused) {
            let answer = Answer {
                question: question.number,
                seat: question.seat,
                reply,
                line: (self.says)(question),
                afterwards: (self.means)(&question.view),
            };
            self.coming.push((now + takes, answer));
        }
    }
}

impl Seats for Answers {
    fn ask(&mut self, question: &Question, now: Duration) {
        self.asked = Some((question.clone(), 0));
        self.send(now);
    }

    fn withdraw(&mut self, _question: u32) {
        self.asked = None;
    }

    fn answers(&mut self, now: Duration) -> Vec<Answer> {
        let coming = std::mem::take(&mut self.coming);
        let (come, coming): (Vec<_>, Vec<_>) = coming.into_iter().partition(|(at, _)| *at <= now);
        self.coming = coming;
        come.into_iter().map(|(_, answer)| answer).collect()
    }

    fn refuse(&mut self, _answer: &Answer, why: Refused, now: Duration) {
        if let (Refused::ByTheGame(_), Some((_, refused))) = (why, &mut self.asked) {
            *refused += 1;
            self.send(now);
        }
    }

    fn next_answer(&self) -> Option<Duration> {
        self.coming.iter().map(|(at, _)| *at).min()
    }
}

/// Plays this at a decision, and buys in again between hands.
pub fn reply(question: &Question, plays: impl Fn(&View) -> Action) -> Reply {
    match question.asks {
        Asks::Decide(_) => Reply::Act(plays(&question.view)),
        Asks::BuyInOrLeave { .. } => Reply::BetweenHands(BetweenHands::Rebuy),
        Asks::Speak => Reply::Speak,
    }
}

/// Raises everything, or checks or calls where that is closed.
pub fn most(view: &View) -> Action {
    match view.choices.as_ref().expect("a decision").raise {
        Choice::Offered(sizes) => Action::Raise {
            to: sizes.most.total,
        },
        Choice::Closed(_) => calls(view),
    }
}

/// Checks or calls whatever comes.
pub fn calls(view: &View) -> Action {
    let choices = view.choices.as_ref().expect("a decision");
    match choices.check {
        Choice::Offered(_) => Action::Check,
        Choice::Closed(_) => Action::Call,
    }
}
