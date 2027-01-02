//! The session that plays each member at the table, from when they have taken their seat: whether it
//! has ended, how they are woken, and which session has taken its place.

use std::collections::BTreeMap;
use std::time::Duration;

use poker_unfolded::Seat;

use crate::open::{Open, PATIENCE};
use crate::seats::{Answer, News, Question, Refused, Seats, TurnedAway, Wake};
use crate::talk::Expressions;

/// Why a member has dozed off, or how far the owner has come with waking them. They sleep until they
/// answer after all or come back to their seat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dozing {
    /// They have not answered for two minutes.
    Silent,
    /// Three answers to one question were refused.
    KeptBeingRefused,
    /// Whoever plays them says that their session has ended.
    SessionEnded,
    /// An attempt to wake them is running.
    BeingWoken,
    /// The last attempt came to nothing, and why. `None` stands for two minutes in which nothing was
    /// heard of it. If they are awake after all, they are here.
    NotWoken(Option<TurnedAway>),
}

/// The sessions of the members. Whoever is not in it still has their first, and is awake.
#[derive(Default)]
pub(crate) struct Sessions(BTreeMap<Seat, Session>);

struct Session {
    /// Its number, counted from 1 for each member.
    number: u32,
    /// The highest number that any of theirs has been given.
    highest: u32,
    stage: Stage,
    /// The question to come back to their seat, until it is answered or another session takes over.
    asked: Option<Box<Open>>,
    /// Whether the owner has tried to wake them since they last answered.
    tried: bool,
    /// Whether it has not been told anything yet.
    knows_nothing: bool,
}

enum Stage {
    /// It is asked whatever its member is asked.
    Awake,
    Ended,
    /// An attempt to wake them runs since then, or begins as soon as time passes.
    Waking {
        how: Wake,
        since: Option<Duration>,
    },
    NotWoken {
        how: Wake,
        why: Option<TurnedAway>,
    },
    /// It is here, and is asked to come back to its seat as soon as time passes.
    Here,
    /// It has been asked that.
    ComingBack,
}

impl Session {
    /// Whether whoever plays its member is at work on waking them, however long that takes.
    fn runs(&self) -> bool {
        matches!(
            self.stage,
            Stage::Waking { since: Some(_), .. } | Stage::NotWoken { why: None, .. }
        )
    }
}

impl Default for Session {
    fn default() -> Self {
        Session {
            number: 1,
            highest: 1,
            stage: Stage::Awake,
            asked: None,
            tried: false,
            knows_nothing: false,
        }
    }
}

/// What has become of a member's session that the evening has to do something about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Became {
    Ended,
    /// They are awake, by the same session or by a fresh one.
    Awake,
}

impl Sessions {
    pub(crate) fn number(&self, seat: Seat) -> u32 {
        self.0.get(&seat).map_or(1, |it| it.number)
    }

    /// Whether this member can be asked whatever comes next.
    pub(crate) fn is_awake(&self, seat: Seat) -> bool {
        let session = self.0.get(&seat);
        session.is_none_or(|it| matches!(it.stage, Stage::Awake))
    }

    /// Whether their session is a fresh one that has not been told anything yet.
    pub(crate) fn knows_nothing(&self, seat: Seat) -> bool {
        self.0.get(&seat).is_some_and(|it| it.knows_nothing)
    }

    /// Why this member sleeps, as far as their session says.
    pub(crate) fn dozing(&self, seat: Seat, now: Duration) -> Option<Dozing> {
        let session = self.0.get(&seat)?;
        match &session.stage {
            Stage::Awake | Stage::Here => None,
            Stage::Ended => Some(Dozing::SessionEnded),
            Stage::Waking { .. } => Some(Dozing::BeingWoken),
            Stage::NotWoken { why, .. } => Some(Dozing::NotWoken(why.clone())),
            Stage::ComingBack => session.asked.as_ref()?.dozing(now),
        }
    }

    /// How this member is being woken, if they are.
    pub(crate) fn being_woken(&self, seat: Seat) -> Option<Wake> {
        match self.0.get(&seat)?.stage {
            Stage::Waking { how, .. } => Some(how),
            _ => None,
        }
    }

    /// The owner wakes this member, who sleeps: the first time their session goes on, and a fresh
    /// one takes its place whenever that was not enough.
    pub(crate) fn wake(&mut self, seat: Seat) {
        let session = self.0.entry(seat).or_default();
        let how = match session.tried {
            false => Wake::SameSession,
            true => {
                session.highest += 1;
                Wake::FreshSession(session.highest)
            }
        };
        session.tried = true;
        session.stage = Stage::Waking { how, since: None };
    }

    /// Begins the attempts that the owner has asked for.
    pub(crate) fn begin(&mut self, now: Duration, seats: &mut dyn Seats) {
        for (&seat, session) in &mut self.0 {
            if let Stage::Waking { how, since } = &mut session.stage
                && since.is_none()
            {
                *since = Some(now);
                seats.wake(seat, *how, now);
            }
        }
    }

    /// Counts the attempts of which nothing has been heard in all that time as failed. What still
    /// comes of them is heard all the same.
    pub(crate) fn give_up(&mut self, now: Duration) {
        for session in self.0.values_mut() {
            if let Stage::Waking {
                how,
                since: Some(since),
            } = session.stage
                && now >= since + PATIENCE
            {
                session.stage = Stage::NotWoken { how, why: None };
            }
        }
    }

    /// Hears what has become of this member, and says what the evening has to do about it. What it
    /// no longer asks goes to `withdrawn`.
    pub(crate) fn hear(
        &mut self,
        seat: Seat,
        news: News,
        withdrawn: &mut Vec<u32>,
    ) -> Option<Became> {
        let session = self.0.entry(seat).or_default();
        match (news, &session.stage) {
            (News::Here, Stage::Waking { how, .. } | Stage::NotWoken { how, .. }) => {
                let how = *how;
                session.stage = Stage::Here;
                withdrawn.extend(session.asked.take().map(|open| open.question.number));
                if let Wake::FreshSession(number) = how {
                    session.number = number;
                    session.knows_nothing = true;
                }
                Some(Became::Awake)
            }
            (News::TurnedAway(why), Stage::Waking { how, .. } | Stage::NotWoken { how, .. }) => {
                let (how, why) = (*how, Some(why));
                session.stage = Stage::NotWoken { how, why };
                None
            }
            // An attempt that runs or has failed says more than that.
            (News::Ended { session: number }, Stage::Awake | Stage::Here | Stage::ComingBack)
                if number == session.number =>
            {
                session.stage = Stage::Ended;
                Some(Became::Ended)
            }
            _ => None,
        }
    }

    /// Whoever is awake again and has not been asked to come back to their seat.
    pub(crate) fn here(&self) -> Vec<Seat> {
        let here = self.0.iter();
        let here = here.filter(|(_, session)| matches!(session.stage, Stage::Here));
        here.map(|(&seat, _)| seat).collect()
    }

    /// This member has been asked to come back to their seat.
    pub(crate) fn asked(&mut self, open: Open) -> &Question {
        let session = self.0.entry(open.question.seat).or_default();
        session.stage = Stage::ComingBack;
        session.knows_nothing = false;
        &session.asked.insert(Box::new(open)).question
    }

    /// Takes an answer to one of these questions, or refuses it and changes nothing. Nothing comes
    /// back where it answers none of them, and otherwise who has come back, who has `theirs` to
    /// wear.
    pub(crate) fn take(
        &mut self,
        answer: &Answer,
        theirs: &Expressions,
    ) -> Option<Result<Seat, Refused>> {
        let mut sessions = self.0.values_mut();
        let asked = sessions.find_map(|session| {
            let asked = session.asked.as_ref()?.question.number;
            (asked == answer.question).then_some(&mut session.asked)
        })?;
        let open = asked.as_mut()?;
        let seat = open.question.seat;
        let taken = open.takes_the_seat(answer, theirs);
        if taken.is_ok() {
            *asked = None;
        }
        Some(taken.map(|()| seat))
    }

    /// This member has answered, so they are awake, whatever has been tried. Until they have done
    /// more than to `come_back`, the next attempt to wake them takes a fresh session all the same.
    /// What they are no longer asked goes to `withdrawn`. Says whether an attempt still runs.
    pub(crate) fn answered(
        &mut self,
        seat: Seat,
        come_back: bool,
        withdrawn: &mut Vec<u32>,
    ) -> bool {
        let Some(session) = self.0.get_mut(&seat) else {
            return false;
        };
        let runs = session.runs();
        session.stage = Stage::Awake;
        session.tried &= come_back;
        withdrawn.extend(session.asked.take().map(|open| open.question.number));
        runs
    }

    /// This member is no longer at the table, or the evening is over. As with
    /// [`Self::answered`], what they are no longer asked goes to `withdrawn`.
    pub(crate) fn leaves(&mut self, seat: Seat, withdrawn: &mut Vec<u32>) -> bool {
        let Some(session) = self.0.remove(&seat) else {
            return false;
        };
        let runs = session.runs();
        withdrawn.extend(session.asked.map(|open| open.question.number));
        runs
    }

    /// Everybody who sleeps or is only just being woken.
    pub(crate) fn not_awake(&self) -> Vec<Seat> {
        let seats = self.0.keys().copied();
        seats.filter(|seat| !self.is_awake(*seat)).collect()
    }

    /// When an attempt begins or comes to nothing, or somebody counts as dozed off again.
    pub(crate) fn due(&self, now: Duration) -> Option<Duration> {
        let due = self.0.values().filter_map(|session| match &session.stage {
            Stage::Waking { since, .. } => Some(since.map_or(now, |since| since + PATIENCE)),
            Stage::ComingBack => session.asked.as_ref()?.dozes_off(now),
            Stage::Awake | Stage::Ended | Stage::NotWoken { .. } | Stage::Here => None,
        });
        due.min()
    }
}
