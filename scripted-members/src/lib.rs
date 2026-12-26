//! Three members who play by a script and take their time over it.
//!
//! They stand behind the same [`Seats`] as anybody else, and are asked the same questions. Each
//! answer is worked out from the question alone, so from what its member may know. The script is a
//! rough one: stronger cards put in more chips, and chance decides the close cases. It is no advice
//! and no opponent worth beating. It exists so that an evening can be played at the pace of members
//! who think.
//!
//! They talk too, from lines written for that, and often have nothing to say. No line depends on
//! anybody's cards.
//!
//! How each of them comes to the club is part of the script as well: see [`Arrives`].

mod lines;
mod script;

use std::collections::BTreeMap;
use std::time::Duration;

use poker_unfolded::Seat;
use running_evening::{Answer, Asks, Question, Refused, Reply, Seats, TurnedAway};
use unfolded_random::SeededRandom;

use lines::Talk;

/// The shortest and the longest time that an answer takes.
pub const TAKES: (Duration, Duration) = (Duration::from_secs(4), Duration::from_secs(14));

/// How a member comes to the club when they are called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrives {
    AtOnce,
    /// So long after each call.
    After(Duration),
    /// They are turned away at the first call, and at once here at the next.
    WhenCalledAgain,
    /// They stay on the way for ever, however often they are called.
    Never,
}

pub struct ScriptedMembers {
    chance: SeededRandom,
    takes: (Duration, Duration),
    talk: Talk,
    /// How each member comes. Whoever is not in it does so at once.
    arrives: BTreeMap<Seat, Arrives>,
    called: BTreeMap<Seat, u32>,
    /// Who arrives or is turned away, and when.
    news: Vec<(Duration, Seat, Result<(), TurnedAway>)>,
    /// The answers on their way, and when each comes.
    coming: Vec<(Duration, Answer)>,
}

impl ScriptedMembers {
    /// The same seed gives the same answers after the same times to the same questions.
    pub fn new(seed: u64) -> Self {
        Self::taking(seed, TAKES)
    }

    /// Members whose answers take between these two times.
    pub fn taking(seed: u64, takes: (Duration, Duration)) -> Self {
        ScriptedMembers {
            chance: SeededRandom::new(seed),
            takes,
            talk: Talk::default(),
            arrives: BTreeMap::new(),
            called: BTreeMap::new(),
            news: Vec::new(),
            coming: Vec::new(),
        }
    }

    /// The same members, who come to the club in these ways.
    pub fn arriving(self, arrives: BTreeMap<Seat, Arrives>) -> Self {
        ScriptedMembers { arrives, ..self }
    }
}

/// Takes out what has come by now, in the order it came.
fn come<T>(coming: &mut Vec<T>, now: Duration, at: impl Fn(&T) -> Duration) -> Vec<T> {
    coming.sort_by_key(&at);
    let later = coming.partition_point(|it| at(it) <= now);
    coming.drain(..later).collect()
}

impl Seats for ScriptedMembers {
    fn call(&mut self, seat: Seat, now: Duration) {
        let called = self.called.entry(seat).or_default();
        *called += 1;
        self.news.retain(|(_, of, _)| *of != seat);
        let (at, how) = match self.arrives.get(&seat).unwrap_or(&Arrives::AtOnce) {
            Arrives::AtOnce => (now, Ok(())),
            Arrives::After(wait) => (now + *wait, Ok(())),
            Arrives::WhenCalledAgain if *called > 1 => (now, Ok(())),
            Arrives::WhenCalledAgain => {
                let turned_away = TurnedAway {
                    why: "The script turns them away the first time.".to_owned(),
                    remedy: "Call again, and they come.".to_owned(),
                };
                (now, Err(turned_away))
            }
            Arrives::Never => return,
        };
        self.news.push((at, seat, how));
    }

    fn arrivals(&mut self, now: Duration) -> Vec<(Seat, Result<(), TurnedAway>)> {
        let news = come(&mut self.news, now, |(at, ..)| *at);
        news.into_iter().map(|(_, seat, how)| (seat, how)).collect()
    }

    fn ask(&mut self, question: &Question, now: Duration) {
        let (shortest, longest) = self.takes;
        let between = longest.saturating_sub(shortest).as_millis() as usize;
        let more = self.chance.index(between + 1) as u64;
        let at = now + shortest + Duration::from_millis(more);
        let mut chance = || self.chance.index(100) as u32;
        let reply = match question.asks {
            Asks::TakeSeat => {
                self.coming.push((at, taking_a_seat(question)));
                return;
            }
            Asks::Speak => Reply::Speak,
            _ => script::reply(&question.view, chance()),
        };
        // They say what they mean to do while the hand is still on.
        let afterwards = match question.asks {
            Asks::Decide(_) => script::afterwards(&question.view, chance()),
            _ => None,
        };
        let answer = Answer {
            question: question.number,
            seat: question.seat,
            reply,
            line: self.talk.line(question, reply, (chance(), chance())),
            afterwards,
        };
        self.coming.push((at, answer));
    }

    fn withdraw(&mut self, question: u32) {
        self.coming
            .retain(|(_, answer)| answer.question != question);
    }

    fn answers(&mut self, now: Duration) -> Vec<Answer> {
        let answers = come(&mut self.coming, now, |(at, _)| *at);
        answers.into_iter().map(|(_, answer)| answer).collect()
    }

    /// The script never tries again, so whoever gave the answer is seen to doze off.
    fn refuse(&mut self, _answer: &Answer, _why: Refused, _now: Duration) {}

    fn next_answer(&self) -> Option<Duration> {
        let answers = self.coming.iter().map(|(at, _)| *at);
        answers.chain(self.news.iter().map(|(at, ..)| *at)).min()
    }
}

/// Nobody says anything with it.
fn taking_a_seat(question: &Question) -> Answer {
    Answer {
        question: question.number,
        seat: question.seat,
        reply: Reply::TakeSeat,
        line: None,
        afterwards: None,
    }
}
