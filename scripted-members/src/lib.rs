//! Three members who play by a script and take their time over it.
//!
//! They stand behind the same [`Seats`] as anybody else, and are asked the same questions. Each
//! answer is worked out from the question alone, so from what its member may know. The script is a
//! rough one: stronger cards put in more chips, and chance decides the close cases. It is no advice
//! and no opponent worth beating. It exists so that an evening can be played at the pace of members
//! who think.
//!
//! They talk too, from lines written for that, and often have nothing to say. With every answer
//! they choose the face that they wear from then on. No line and no face depends on anybody's
//! cards.
//!
//! How each of them comes to the club is part of the script as well, and whether they doze off
//! there: see [`Arrives`] and [`Dozes`].

mod lines;
mod script;

use std::collections::BTreeMap;
use std::time::Duration;

use poker_unfolded::Seat;
use running_evening::{Answer, Asks, News, Question, Refused, Reply, Seats, TurnedAway, Wake};
use unfolded_random::SeededRandom;

use lines::Talk;

/// The shortest and the longest time that an answer takes.
pub const TAKES: (Duration, Duration) = (Duration::from_secs(4), Duration::from_secs(14));

/// How long an attempt to wake somebody takes.
const WAKES: Duration = Duration::from_secs(3);

/// How a member comes to the club when they are called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrives {
    AtOnce,
    /// So long after each call.
    After(Duration),
    /// They are turned away at the first call, and at once here at the next.
    WhenCalledAgain,
    /// They never arrive, however often they are called.
    Never,
}

/// How the session of a member ends, which happens once in an evening, and what it takes to wake
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dozes {
    /// It ends over their second decision. It goes on as soon as they are woken.
    UntilWoken,
    /// It ends there too. The first attempt to wake them fails, and the next brings a fresh one.
    /// After that the first one still answers what it was asked.
    UntilAFreshSession,
    /// It ends when they are first asked something after a hand, and nothing wakes them.
    ForGood,
}

pub struct ScriptedMembers {
    chance: SeededRandom,
    /// What decides on their faces.
    faces: SeededRandom,
    takes: (Duration, Duration),
    talk: Talk,
    /// How each member comes. Whoever is not in it does so at once.
    arrives: BTreeMap<Seat, Arrives>,
    called: BTreeMap<Seat, u32>,
    /// Whose session ends and has not yet.
    dozes: BTreeMap<Seat, Dozes>,
    /// What it takes to wake those whose session has ended.
    asleep: BTreeMap<Seat, Dozes>,
    /// How many decisions each member has been asked for.
    decisions: BTreeMap<Seat, u32>,
    /// What a session was still going to answer when it ended.
    unsaid: BTreeMap<Seat, Answer>,
    /// What there is to hear of the members, and when.
    news: Vec<(Duration, Seat, News)>,
    /// The answers on their way, and when each comes.
    coming: Vec<(Duration, Answer)>,
    /// Those of sessions that have been replaced. They come although nobody asks any more.
    too_late: Vec<(Duration, Answer)>,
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
            faces: SeededRandom::new(!seed),
            takes,
            talk: Talk::default(),
            arrives: BTreeMap::new(),
            called: BTreeMap::new(),
            dozes: BTreeMap::new(),
            asleep: BTreeMap::new(),
            decisions: BTreeMap::new(),
            unsaid: BTreeMap::new(),
            news: Vec::new(),
            coming: Vec::new(),
            too_late: Vec::new(),
        }
    }

    /// The same members, who come to the club in these ways.
    pub fn arriving(self, arrives: BTreeMap<Seat, Arrives>) -> Self {
        ScriptedMembers { arrives, ..self }
    }

    /// The same members, whose sessions end in these ways.
    pub fn dozing(self, dozes: BTreeMap<Seat, Dozes>) -> Self {
        ScriptedMembers { dozes, ..self }
    }

    /// Whether the session that is asked this ends over it.
    fn ends_over(&mut self, question: &Question) -> bool {
        let decisions = self.decisions.entry(question.seat).or_default();
        if matches!(question.asks, Asks::Decide(_)) {
            *decisions += 1;
        }
        let ends = match self.dozes.get(&question.seat) {
            Some(Dozes::UntilWoken | Dozes::UntilAFreshSession) => *decisions == 2,
            Some(Dozes::ForGood) => question.view.settlement.is_some(),
            None => false,
        };
        if ends && let Some(how) = self.dozes.remove(&question.seat) {
            self.asleep.insert(question.seat, how);
        }
        ends
    }

    /// Their answer to a question, after the time that it takes them.
    fn answer(&mut self, question: &Question) -> (Duration, Answer) {
        let (shortest, longest) = self.takes;
        let between = longest.saturating_sub(shortest).as_millis() as usize;
        let more = self.chance.index(between + 1) as u64;
        let takes = shortest + Duration::from_millis(more);
        let silent = Answer {
            wears: Some(script::face(question, self.faces.index(100) as u32)),
            ..taking_a_seat(question)
        };
        let mut chance = || self.chance.index(100) as u32;
        let reply = match question.asks {
            Asks::TakeSeat | Asks::ComeBack => return (takes, silent),
            Asks::Speak => Reply::Speak,
            _ => script::reply(&question.view, chance()),
        };
        // They say what they mean to do while the hand is still on.
        let afterwards = match question.asks {
            Asks::Decide(_) => script::afterwards(&question.view, chance()),
            _ => None,
        };
        let answer = Answer {
            line: self.talk.line(question, &reply, (chance(), chance())),
            reply,
            afterwards,
            ..silent
        };
        (takes, answer)
    }
}

/// Takes out what has come by now, in the order it came.
fn come<T>(coming: &mut Vec<T>, now: Duration, at: impl Fn(&T) -> Duration) -> Vec<T> {
    coming.sort_by_key(&at);
    let later = coming.partition_point(|it| at(it) <= now);
    coming.drain(..later).collect()
}

impl Seats for ScriptedMembers {
    fn call(&mut self, seat: Seat, _: usize, now: Duration) {
        let called = self.called.entry(seat).or_default();
        *called += 1;
        self.news.retain(|(_, of, _)| *of != seat);
        let (at, how) = match self.arrives.get(&seat).unwrap_or(&Arrives::AtOnce) {
            Arrives::AtOnce => (now, News::Here),
            Arrives::After(wait) => (now + *wait, News::Here),
            Arrives::WhenCalledAgain if *called > 1 => (now, News::Here),
            Arrives::WhenCalledAgain => {
                let turned_away = TurnedAway {
                    why: "The script turns them away the first time.".to_owned(),
                    remedy: "Call again, and they come.".to_owned(),
                };
                (now, News::TurnedAway(turned_away))
            }
            Arrives::Never => return,
        };
        self.news.push((at, seat, how));
    }

    fn wake(&mut self, seat: Seat, how: Wake, now: Duration) {
        self.stop_waking(seat);
        let news = match (self.asleep.get(&seat), how) {
            (Some(Dozes::ForGood), _) => return,
            (Some(Dozes::UntilAFreshSession), Wake::SameSession) => News::TurnedAway(TurnedAway {
                why: "The script has them sleep through the first attempt.".to_owned(),
                remedy: "Wake them again, and they come back.".to_owned(),
            }),
            _ => News::Here,
        };
        if let Wake::FreshSession(_) = how
            && let Some(unsaid) = self.unsaid.remove(&seat)
        {
            let after_that = now + WAKES + Duration::from_secs(1);
            self.too_late.push((after_that, unsaid));
        }
        self.news.push((now + WAKES, seat, news));
    }

    fn stop_waking(&mut self, seat: Seat) {
        self.news.retain(|(_, of, _)| *of != seat);
    }

    fn news(&mut self, now: Duration) -> Vec<(Seat, News)> {
        let news = come(&mut self.news, now, |(at, ..)| *at);
        news.into_iter()
            .map(|(_, seat, news)| (seat, news))
            .collect()
    }

    fn ask(&mut self, question: &Question, now: Duration) {
        let (takes, answer) = self.answer(question);
        if self.ends_over(question) {
            let session = question.session;
            self.unsaid.insert(question.seat, answer);
            let ended = News::Ended { session };
            self.news.push((now + takes, question.seat, ended));
        } else {
            self.coming.push((now + takes, answer));
        }
    }

    fn withdraw(&mut self, question: u32) {
        self.coming
            .retain(|(_, answer)| answer.question != question);
    }

    fn answers(&mut self, now: Duration) -> Vec<Answer> {
        let answers = come(&mut self.coming, now, |(at, _)| *at).into_iter();
        let too_late = come(&mut self.too_late, now, |(at, _)| *at);
        answers.chain(too_late).map(|(_, answer)| answer).collect()
    }

    /// The script never tries again, so whoever gave the answer is seen to doze off.
    fn refuse(&mut self, _answer: &Answer, _why: Refused, _now: Duration) {}

    fn next_answer(&self) -> Option<Duration> {
        let answers = self.coming.iter().chain(&self.too_late).map(|(at, _)| *at);
        answers.chain(self.news.iter().map(|(at, ..)| *at)).min()
    }
}

/// They take their seat or come back to it, and say nothing with it.
fn taking_a_seat(question: &Question) -> Answer {
    Answer {
        question: question.number,
        seat: question.seat,
        session: question.session,
        reply: Reply::TakeSeat,
        line: None,
        wears: None,
        afterwards: None,
    }
}
