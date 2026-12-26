//! Members of an evening who arrive and answer as a test tells them. The fast tests and the program
//! of the native test both use them.

use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Choice, Seat, View};
use running_evening::{
    Afterwards, Answer, Asks, Line, Question, Refused, Reply, Seats, TurnedAway,
};

/// The answers that a member sends, and how long each takes, once they are asked or the game has
/// refused what they sent. The number says how often it has refused them at this question.
pub type Sends = fn(&Question, u32) -> Vec<(Duration, Reply)>;

/// What a member says with an answer that they mean to do after the hand.
pub type Means = fn(&View) -> Option<Afterwards>;

/// The line that comes with an answer.
pub type Says = fn(&Question) -> Option<Line>;

/// How a member comes to the club at this call, counted from 1, and how long that takes. Without an
/// answer they never do.
pub type Comes = fn(Seat, u32) -> Option<(Duration, Result<(), TurnedAway>)>;

/// The full account that live members need, from the second proposed answer of #85. Nothing of it
/// is true in a test. It is here for how much room it takes, more than there is beside the rows.
pub const ALL_THAT_LEAVES: &str = "Claude plays Bram and Dorn, and GPT plays Calla. When you sit \
    down, Anthropic and OpenAI both get your name and your introduction. Then each gets what is \
    said and played at the table, and the cards of the members that it plays. Your cards go out \
    only if a showdown reveals them. Help and what you type but don’t send never do. Claude Code \
    also tells Claude the email address of your Anthropic account.";

pub struct Answers {
    sends: Sends,
    means: Means,
    says: Says,
    comes: Comes,
    called: Vec<Seat>,
    news: Vec<(Duration, Seat, Result<(), TurnedAway>)>,
    /// The questions that are open, and how often each has been refused.
    asked: Vec<(Question, u32)>,
    coming: Vec<(Duration, Answer)>,
}

impl Answers {
    pub fn of(sends: Sends, means: Means) -> Self {
        Answers {
            sends,
            means,
            says: |_| None,
            comes: |_, _| Some((Duration::ZERO, Ok(()))),
            called: Vec::new(),
            news: Vec::new(),
            asked: Vec::new(),
            coming: Vec::new(),
        }
    }

    /// The same members, who also talk.
    pub fn who_say(self, says: Says) -> Self {
        Answers { says, ..self }
    }

    /// The same members, who come to the club in this way.
    pub fn who_come(self, comes: Comes) -> Self {
        Answers { comes, ..self }
    }

    fn send(&mut self, question: u32, now: Duration) {
        let mut asked = self.asked.iter();
        let Some((question, refused)) = asked.find(|(it, _)| it.number == question) else {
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

/// Takes out what has come by now.
fn come<T>(coming: &mut Vec<T>, has: impl Fn(&T) -> bool) -> Vec<T> {
    let all = std::mem::take(coming);
    let (come, later) = all.into_iter().partition(has);
    *coming = later;
    come
}

impl Seats for Answers {
    fn call(&mut self, seat: Seat, now: Duration) {
        self.called.push(seat);
        let calls = self.called.iter().filter(|it| **it == seat).count();
        if let Some((takes, how)) = (self.comes)(seat, calls as u32) {
            self.news.push((now + takes, seat, how));
        }
    }

    fn arrivals(&mut self, now: Duration) -> Vec<(Seat, Result<(), TurnedAway>)> {
        let news = come(&mut self.news, |(at, ..)| *at <= now);
        news.into_iter().map(|(_, seat, how)| (seat, how)).collect()
    }

    fn ask(&mut self, question: &Question, now: Duration) {
        // There is one at a time, but for those to take a seat.
        self.asked.retain(|(it, _)| it.asks == Asks::TakeSeat);
        self.asked.push((question.clone(), 0));
        self.send(question.number, now);
    }

    fn withdraw(&mut self, question: u32) {
        self.asked.retain(|(it, _)| it.number != question);
    }

    fn answers(&mut self, now: Duration) -> Vec<Answer> {
        let answers = come(&mut self.coming, |(at, _)| *at <= now);
        answers.into_iter().map(|(_, answer)| answer).collect()
    }

    fn refuse(&mut self, answer: &Answer, why: Refused, now: Duration) {
        let mut asked = self.asked.iter_mut();
        let asked = asked.find(|(it, _)| it.number == answer.question);
        if let (Refused::ByTheGame(_), Some((_, refused))) = (why, asked) {
            *refused += 1;
            self.send(answer.question, now);
        }
    }

    fn next_answer(&self) -> Option<Duration> {
        let answers = self.coming.iter().map(|(at, _)| *at);
        answers.chain(self.news.iter().map(|(at, ..)| *at)).min()
    }
}

/// Plays this at a decision, and buys in again between hands.
pub fn reply(question: &Question, plays: impl Fn(&View) -> Action) -> Reply {
    match question.asks {
        Asks::TakeSeat => Reply::TakeSeat,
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
