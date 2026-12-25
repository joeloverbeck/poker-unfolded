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

mod lines;
mod script;

use std::time::Duration;

use running_evening::{Answer, Asks, Question, Refused, Reply, Seats};
use unfolded_random::SeededRandom;

use lines::Talk;

/// The shortest and the longest time that an answer takes.
pub const TAKES: (Duration, Duration) = (Duration::from_secs(4), Duration::from_secs(14));

pub struct ScriptedMembers {
    chance: SeededRandom,
    takes: (Duration, Duration),
    talk: Talk,
    /// The answer on its way, and when it comes.
    coming: Option<(Duration, Answer)>,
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
            coming: None,
        }
    }
}

impl Seats for ScriptedMembers {
    fn ask(&mut self, question: &Question, now: Duration) {
        let (shortest, longest) = self.takes;
        let between = longest.saturating_sub(shortest).as_millis() as usize;
        let more = self.chance.index(between + 1) as u64;
        let mut chance = || self.chance.index(100) as u32;
        let reply = match question.asks {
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
        let at = now + shortest + Duration::from_millis(more);
        self.coming = Some((at, answer));
    }

    fn withdraw(&mut self, _question: u32) {
        self.coming = None;
    }

    fn answers(&mut self, now: Duration) -> Vec<Answer> {
        let come = self.coming.take_if(|(at, _)| *at <= now);
        come.into_iter().map(|(_, answer)| answer).collect()
    }

    /// The script never tries again, so whoever gave the answer is seen to doze off.
    fn refuse(&mut self, _answer: &Answer, _why: Refused, _now: Duration) {}

    fn next_answer(&self) -> Option<Duration> {
        self.coming.as_ref().map(|(at, _)| *at)
    }
}
