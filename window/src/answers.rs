//! Members of an evening who arrive and answer as a test tells them.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Choice, Seat, View};
use running_evening::{
    Afterwards, Answer, Asks, Expression, Line, News, Question, Refused, Reply, Seats, TurnedAway,
    Wake, Who,
};

/// The answers that a member sends, and how long each takes, once they are asked or the game has
/// refused what they sent. The number says how often it has refused them at this question.
pub type Sends = fn(&Question, u32) -> Vec<(Duration, Reply)>;

/// What a member says with an answer that they mean to do after the hand.
pub type Means = fn(&View) -> Option<Afterwards>;

/// The line that comes with an answer.
pub type Says = fn(&Question) -> Option<Line>;

/// The face that a member wears from an answer on.
pub type Wears = fn(&Question) -> Option<Expression>;

/// How a member comes to the club at this call to their seat, counted from 1, and how long that takes.
/// Without an answer they never do.
pub type Comes = fn(Seat, u32) -> Option<(Duration, Result<(), TurnedAway>)>;

/// Whether the session of whoever is asked this ends, and after how long. What it would have
/// answered later than that never comes.
pub type Ends = fn(&Question) -> Option<Duration>;

/// How this attempt to wake a member goes, and how long that takes. Without an answer nothing is
/// ever heard of it.
pub type Wakes = fn(Seat, Wake) -> Option<(Duration, Result<(), TurnedAway>)>;

/// The full account that live members need, from the second proposed answer of #85. Nothing of it
/// is true in a test. It is here for how much room it takes, more than there is beside the rows.
pub const ALL_THAT_LEAVES: &str = "Claude plays Bram and Dorn, and GPT plays Calla. When you sit \
    down, Anthropic and OpenAI both get your name and your introduction. Then each gets what is \
    said and played at the table, and the cards of the members that it plays. Your cards go out \
    only if a showdown reveals them. Help and what you type but don’t send never do. Claude Code \
    also tells Claude the email address of your Anthropic account.";

/// Who was called, in their order.
pub type Called = Arc<Mutex<Vec<Who>>>;

pub struct Answers {
    sends: Sends,
    means: Means,
    says: Says,
    wears: Wears,
    comes: Comes,
    ends: Ends,
    wakes: Wakes,
    called: Called,
    news: Vec<(Duration, Seat, News)>,
    /// The questions that are open, and how often each has been refused.
    asked: Vec<(Question, u32)>,
    coming: Vec<(Duration, Answer)>,
}

impl Answers {
    /// Members who say nothing, and who are at ease whatever they do.
    pub fn of(sends: Sends, means: Means) -> Self {
        Answers {
            sends,
            means,
            says: |_| None,
            wears: |_| Some(Expression::AtEase),
            comes: |_, _| Some((Duration::ZERO, Ok(()))),
            ends: |_| None,
            wakes: |_, _| Some((Duration::ZERO, Ok(()))),
            called: Called::default(),
            news: Vec::new(),
            asked: Vec::new(),
            coming: Vec::new(),
        }
    }

    /// Whoever will have been called by the time that a test looks.
    pub fn called(&self) -> Called {
        Arc::clone(&self.called)
    }

    /// The same members, who also talk.
    pub fn who_say(self, says: Says) -> Self {
        Answers { says, ..self }
    }

    /// The same members, who choose the face that stands.
    pub fn who_wear(self, wears: Wears) -> Self {
        Answers { wears, ..self }
    }

    /// The same members, who come to the club in this way.
    pub fn who_come(self, comes: Comes) -> Self {
        Answers { comes, ..self }
    }

    /// The same members, whose sessions end so and who are woken so.
    pub fn who_doze(self, ends: Ends, wakes: Wakes) -> Self {
        Answers {
            ends,
            wakes,
            ..self
        }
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
                session: question.session,
                reply,
                // Whoever comes back to their seat says nothing with it.
                line: match question.asks {
                    Asks::ComeBack => None,
                    _ => (self.says)(question),
                },
                wears: (self.wears)(question),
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

/// What is heard of somebody who comes, or is turned away.
fn heard(how: Result<(), TurnedAway>) -> News {
    match how {
        Ok(()) => News::Here,
        Err(why) => News::TurnedAway(why),
    }
}

impl Seats for Answers {
    fn call(&mut self, seat: Seat, member: usize, now: Duration) {
        self.stop_waking(seat);
        let mut called = self.called.lock().unwrap();
        called.push((seat, member));
        let calls = called.iter().filter(|(of, _)| *of == seat).count();
        if let Some((takes, how)) = (self.comes)(seat, calls as u32) {
            self.news.push((now + takes, seat, heard(how)));
        }
    }

    fn wake(&mut self, seat: Seat, how: Wake, now: Duration) {
        self.stop_waking(seat);
        if let Some((takes, how)) = (self.wakes)(seat, how) {
            self.news.push((now + takes, seat, heard(how)));
        }
    }

    fn stop_waking(&mut self, seat: Seat) {
        self.news.retain(|(_, of, _)| *of != seat);
    }

    fn news(&mut self, now: Duration) -> Vec<(Seat, News)> {
        let news = come(&mut self.news, |(at, ..)| *at <= now);
        news.into_iter()
            .map(|(_, seat, news)| (seat, news))
            .collect()
    }

    fn ask(&mut self, question: &Question, now: Duration) {
        // There is one at a time, but for those to take a seat or to come back to it.
        let together = |asks| matches!(asks, Asks::TakeSeat | Asks::ComeBack);
        self.asked.retain(|(it, _)| together(it.asks));
        self.asked.push((question.clone(), 0));
        self.send(question.number, now);
        if let Some(takes) = (self.ends)(question) {
            let (ends, session) = (now + takes, question.session);
            let too_late = |at: Duration, of: u32| of == question.number && at >= ends;
            self.coming.retain(|(at, it)| !too_late(*at, it.question));
            let ended = News::Ended { session };
            self.news.push((ends, question.seat, ended));
        }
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
        Asks::TakeSeat | Asks::ComeBack => Reply::TakeSeat,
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
