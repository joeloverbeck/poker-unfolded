//! The club's hall, before an evening: the owner introduces themselves while the members arrive,
//! and nobody is asked anything before they sit down.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use poker_unfolded::{Evening, Seat, Seed};

use crate::evening::RunningEvening;
use crate::introduction::Introduction;
use crate::open::{Open, PATIENCE, State};
use crate::seats::{Answer, News, Question, Refused, Seats, TurnedAway, Who};
use crate::talk::Expressions;
use crate::waking::Dozing;

pub(crate) const SEATS: [Seat; 4] = [Seat::A, Seat::B, Seat::C, Seat::D];

/// How far a member has come tonight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arrival {
    OnTheWay,
    /// They have arrived, and are asked to take their seat once the owner has sat down.
    Here,
    /// They have been asked to take their seat.
    TakingTheirSeat(State),
    /// They sit at the table.
    Seated,
    /// They can be called again.
    UnableToCome(Absence),
}

/// Why somebody is unable to come.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Absence {
    /// They had not arrived two minutes after they were called. If they do arrive, they are here.
    NotInTime,
    TurnedAway(TurnedAway),
    /// Their session ended before they had taken their seat.
    SessionEnded,
}

/// The hall before the owner sits down.
pub struct Hall {
    you: Seat,
    /// Everybody who takes each seat, as they introduce themselves.
    members: BTreeMap<Seat, Vec<Introduction>>,
    /// Which expressions a member has, where they are not those that everybody has.
    expressions: BTreeMap<Who, Expressions>,
    arrivals: Arrivals,
}

impl Hall {
    /// Opens the hall for the owner, who will sit at `you`. `members` are the introductions of
    /// everybody who takes each other seat, at least one for each, clockwise from the seat after
    /// the owner's. The first of each comes tonight, until somebody else is asked. They are called
    /// as soon as time passes.
    pub fn open(you: Seat, members: [Vec<Introduction>; 3]) -> Self {
        let seats = SEATS.into_iter().filter(|seat| *seat > you);
        let seats = seats.chain(SEATS.into_iter().filter(|seat| *seat < you));
        let members: BTreeMap<Seat, Vec<Introduction>> = seats.zip(members).collect();
        assert!(
            members.values().all(|it| !it.is_empty()),
            "somebody takes each seat"
        );
        Hall {
            you,
            arrivals: Arrivals::of(members.keys().copied()),
            members,
            expressions: BTreeMap::new(),
        }
    }

    /// These members, each named by their seat and their place among everybody who takes it, have
    /// these expressions. Whoever is not named has
    /// [`Expression::EVERYBODYS`](crate::Expression::EVERYBODYS).
    pub fn with_expressions(self, expressions: BTreeMap<Who, Expressions>) -> Self {
        Hall {
            expressions,
            ..self
        }
    }

    /// Who comes tonight, by their place among everybody who takes this seat.
    pub fn tonight(&self, seat: Seat) -> usize {
        self.arrivals.tonight(seat)
    }

    /// Asks the member at this place among everybody who takes this seat to come tonight, instead of
    /// whoever would have. Says whether they are called now. They are not if they come already.
    pub fn ask_instead(&mut self, seat: Seat, member: usize) -> bool {
        let there = self.members.get(&seat);
        there.is_some_and(|it| member < it.len()) && self.arrivals.ask_instead(seat, member)
    }

    /// Lets time pass up to `now`: calls whoever is to be called, and hears who has arrived. It
    /// asks nobody anything.
    pub fn pass(&mut self, now: Duration, seats: &mut dyn Seats) {
        self.arrivals.call(now, seats);
        for (seat, news) in seats.news(now) {
            // Nobody has been asked anything yet, so no question is withdrawn.
            self.arrivals.hear(seat, news);
        }
        self.arrivals.give_up();
    }

    /// When [`Self::pass`] has something to do without anything else happening before.
    pub fn due(&self, seats: &dyn Seats) -> Option<Duration> {
        let due = [self.arrivals.due(), seats.next_answer()];
        due.into_iter().flatten().min()
    }

    /// How far this member has come. The owner, who has no way to come, is here.
    pub fn arrival(&self, seat: Seat) -> Arrival {
        self.arrivals.arrival(seat).unwrap_or(Arrival::Here)
    }

    /// Calls a member who is unable to come once more. Says whether they are called.
    pub fn call_again(&mut self, seat: Seat) -> bool {
        self.arrivals.call_again(seat)
    }

    /// The owner sits down with this introduction, which holds for the evening. Whoever is here is
    /// asked to take their seat as soon as time passes, and whoever comes later as they come.
    ///
    /// `button` picks the first button and `deck` shuffles the first hand, as in
    /// [`Evening::live`]. That hand is dealt once everybody has taken their seat.
    pub fn sit_down(self, yours: Introduction, button: Seed, deck: Seed) -> RunningEvening {
        let Hall {
            you,
            members,
            expressions,
            arrivals,
        } = self;
        let theirs = members.into_iter();
        let theirs = theirs.map(|(seat, mut it)| (seat, it.swap_remove(arrivals.tonight(seat))));
        let mut introductions: BTreeMap<Seat, Introduction> = theirs.collect();
        introductions.insert(you, yours);
        let expressions = expressions.into_iter();
        let expressions = expressions
            .filter(|((seat, member), _)| arrivals.tonight(*seat) == *member)
            .map(|((seat, _), theirs)| (seat, theirs))
            .collect();
        let names = SEATS.map(|seat| introductions[&seat].name().to_owned());
        let seeds = [button.number(), deck.number()];
        let evening = Evening::live(names, you, button, deck);
        RunningEvening::from_the_hall(evening, seeds, you, arrivals, introductions, expressions)
    }
}

// ---- Who has come ----

/// The members on their way to the table, from the first call until each has taken their seat.
pub(crate) struct Arrivals {
    members: BTreeMap<Seat, Stage>,
    /// Which of the members who take each seat comes tonight.
    tonight: BTreeMap<Seat, usize>,
    now: Duration,
}

enum Stage {
    /// They are to be called as soon as time passes.
    ToBeCalled,
    OnTheWay {
        called_at: Duration,
    },
    Here,
    Asked(Box<Open>),
    Seated,
    Unable(Absence),
}

impl Arrivals {
    fn of(members: impl Iterator<Item = Seat>) -> Self {
        let members: BTreeMap<_, _> = members.map(|seat| (seat, Stage::ToBeCalled)).collect();
        Arrivals {
            tonight: members.keys().map(|&seat| (seat, 0)).collect(),
            members,
            now: Duration::ZERO,
        }
    }

    fn tonight(&self, seat: Seat) -> usize {
        self.tonight.get(&seat).copied().unwrap_or_default()
    }

    /// Has this member called instead of whoever it was for this seat, before anybody is asked.
    fn ask_instead(&mut self, seat: Seat, member: usize) -> bool {
        let another = self.tonight(seat) != member;
        if another {
            self.tonight.insert(seat, member);
            self.members.insert(seat, Stage::ToBeCalled);
        }
        another
    }

    pub(crate) fn arrival(&self, seat: Seat) -> Option<Arrival> {
        Some(match self.members.get(&seat)? {
            Stage::ToBeCalled | Stage::OnTheWay { .. } => Arrival::OnTheWay,
            Stage::Here => Arrival::Here,
            Stage::Asked(open) => Arrival::TakingTheirSeat(open.state(self.now)),
            Stage::Seated => Arrival::Seated,
            Stage::Unable(absence) => Arrival::UnableToCome(absence.clone()),
        })
    }

    /// Whoever has not taken their seat.
    pub(crate) fn awaited(&self) -> BTreeSet<Seat> {
        let members = self.members.iter();
        let awaited = members.filter(|(_, stage)| !matches!(stage, Stage::Seated));
        awaited.map(|(&seat, _)| seat).collect()
    }

    /// Whoever has arrived and not been asked to take their seat.
    pub(crate) fn here(&self) -> Vec<Seat> {
        let members = self.members.iter();
        let here = members.filter(|(_, stage)| matches!(stage, Stage::Here));
        here.map(|(&seat, _)| seat).collect()
    }

    /// Whether anybody has been asked to take their seat and has not answered.
    pub(crate) fn has_asked(&self) -> bool {
        let mut members = self.members.values();
        members.any(|stage| matches!(stage, Stage::Asked(_)))
    }

    pub(crate) fn call_again(&mut self, seat: Seat) -> bool {
        match self.members.get_mut(&seat) {
            Some(stage @ Stage::Unable(_)) => {
                *stage = Stage::ToBeCalled;
                true
            }
            _ => false,
        }
    }

    /// Why this member has dozed off over the question to take their seat, if they have.
    pub(crate) fn dozing(&self, seat: Seat) -> Option<Dozing> {
        match self.members.get(&seat)? {
            Stage::Asked(open) => open.dozing(self.now),
            _ => None,
        }
    }

    /// Has a member who has dozed off over the question to take their seat called once more. Gives
    /// that question, which no longer matters: they are asked afresh once they are here.
    pub(crate) fn wake(&mut self, seat: Seat) -> Option<u32> {
        let stage = self.members.get_mut(&seat)?;
        let Stage::Asked(open) = stage else {
            return None;
        };
        open.dozing(self.now)?;
        let question = open.question.number;
        *stage = Stage::ToBeCalled;
        Some(question)
    }

    /// Lets time pass up to `now`, and calls whoever is to be called.
    pub(crate) fn call(&mut self, now: Duration, seats: &mut dyn Seats) {
        self.now = self.now.max(now);
        for (&seat, stage) in &mut self.members {
            if matches!(stage, Stage::ToBeCalled) {
                seats.call(seat, self.tonight[&seat], self.now);
                *stage = Stage::OnTheWay {
                    called_at: self.now,
                };
            }
        }
    }

    /// Hears what has become of a member. Gives the question that no longer matters, if they had
    /// been asked to take their seat and cannot any more.
    pub(crate) fn hear(&mut self, seat: Seat, news: News) -> Option<u32> {
        let stage = self.members.get_mut(&seat)?;
        let why = match (news, &stage) {
            (News::Here, Stage::OnTheWay { .. } | Stage::Unable(_)) => {
                *stage = Stage::Here;
                return None;
            }
            (_, Stage::Seated) | (News::Here, _) => return None,
            (News::TurnedAway(why), _) => Absence::TurnedAway(why),
            (News::Ended { .. }, Stage::Here | Stage::Asked(_)) => Absence::SessionEnded,
            (News::Ended { .. }, _) => return None,
        };
        let asked = match stage {
            Stage::Asked(open) => Some(open.question.number),
            _ => None,
        };
        *stage = Stage::Unable(why);
        asked
    }

    /// Whoever has not come in all that time is unable to.
    pub(crate) fn give_up(&mut self) {
        for stage in self.members.values_mut() {
            if let Stage::OnTheWay { called_at } = stage
                && self.now >= *called_at + PATIENCE
            {
                *stage = Stage::Unable(Absence::NotInTime);
            }
        }
    }

    /// When somebody is to be called, is unable to come, or counts as dozed off at their seat.
    pub(crate) fn due(&self) -> Option<Duration> {
        let due = self.members.values().filter_map(|stage| match stage {
            Stage::ToBeCalled => Some(self.now),
            Stage::OnTheWay { called_at } => Some(*called_at + PATIENCE),
            Stage::Asked(open) => open.dozes_off(self.now),
            Stage::Here | Stage::Seated | Stage::Unable(_) => None,
        });
        due.min()
    }

    /// This member has been asked to take their seat.
    pub(crate) fn asked(&mut self, open: Open) -> &Question {
        let seat = open.question.seat;
        self.members.insert(seat, Stage::Asked(Box::new(open)));
        match &self.members[&seat] {
            Stage::Asked(open) => &open.question,
            _ => unreachable!("they have just been asked"),
        }
    }

    /// Takes an answer to one of these questions, or refuses it and changes nothing. Nothing comes
    /// back where it answers none of them, and otherwise who has taken their seat, who has `theirs`
    /// to wear.
    pub(crate) fn take(
        &mut self,
        answer: &Answer,
        theirs: &Expressions,
    ) -> Option<Result<Seat, Refused>> {
        let stage = self.members.values_mut().find(
            |stage| matches!(stage, Stage::Asked(open) if open.question.number == answer.question),
        )?;
        let Stage::Asked(open) = stage else {
            return None;
        };
        let seat = open.question.seat;
        if let Err(why) = open.takes_the_seat(answer, theirs) {
            return Some(Err(why));
        }
        *stage = Stage::Seated;
        Some(Ok(seat))
    }

    /// Takes back every question that is open. Whoever was asked is here again.
    pub(crate) fn withdraw(&mut self) -> Vec<u32> {
        let mut withdrawn = Vec::new();
        for stage in self.members.values_mut() {
            if let Stage::Asked(open) = stage {
                withdrawn.push(open.question.number);
                *stage = Stage::Here;
            }
        }
        withdrawn
    }
}
