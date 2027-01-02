//! What an evening gives out for whoever keeps the record of it, in the order it happened.
//!
//! [`Seen`] is what everybody at the table saw or heard, and is made from what was on show. No card
//! is in it but those on the board and those that a showdown revealed, so the owner's own cards are
//! not in it either. Whatever else there is to know of the evening is [`Concealed`].

use std::collections::BTreeMap;
use std::mem;
use std::time::Duration;

use poker_unfolded::{Card, Event, Seat, Submission, SubmissionBetweenHands, View};

use crate::hall::Absence;
use crate::introduction::Introduction;
use crate::seats::{Answer, Question, Refused, Sent, TurnedAway, Wake};
use crate::standing::Ending;
use crate::talk::{Expression, Said};
use crate::waking::Dozing;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Noted {
    Seen(Seen),
    Concealed(Concealed),
}

/// What the table saw or heard. The time that a member `took` is the one from the question to their
/// answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seen {
    /// The owner has sat down. The view is theirs, with the name of everybody who is expected. The
    /// introductions are empty if the evening did not come from the hall.
    SatDown {
        view: Box<View>,
        introductions: BTreeMap<Seat, Introduction>,
    },
    /// This member has taken their seat.
    TookTheirSeat {
        seat: Seat,
        took: Duration,
    },
    /// This member cannot come, though the owner sits at the table already.
    CannotCome {
        seat: Seat,
        why: Absence,
    },
    CalledAgain(Seat),
    /// A hand begins. The view is the owner's, before the blinds.
    HandBegan(Box<View>),
    /// The last event in the history of this view of the owner's has come on show. `took` is there
    /// if it is a member's answer, and `said` if words came with it.
    Happened {
        view: Box<View>,
        took: Option<Duration>,
        said: Option<Said>,
    },
    /// Somebody said this without an action. `took` is there if a member had nothing to answer but
    /// that.
    Said {
        said: Said,
        took: Option<Duration>,
    },
    /// This member looked for something to say and found nothing.
    SaidNothing {
        seat: Seat,
        took: Duration,
    },
    /// This member wears this standing expression from now on. It stands here where it changes how
    /// they look, and after a line also where they keep the face that they spoke with.
    Looks {
        seat: Seat,
        expression: Expression,
        with: CameWith,
    },
    /// This member has dozed off, and why.
    DozedOff {
        seat: Seat,
        why: Dozing,
    },
    /// The owner tries to wake them so.
    BeingWoken {
        seat: Seat,
        how: Wake,
    },
    /// That came to nothing, and why, as [`Dozing::NotWoken`] has it.
    NotWoken {
        seat: Seat,
        why: Option<TurnedAway>,
    },
    CameBack {
        seat: Seat,
        how: CameBack,
    },
    /// This member has gone home, which leaves the owner alone and ends the evening. `took` is
    /// there if that was their answer and no line came with it.
    LeftYouAlone {
        seat: Seat,
        took: Option<Duration>,
    },
    /// The evening is over.
    Ended(Ending),
}

/// What a standing expression came with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameWith {
    TakingTheirSeat,
    /// They have come back to it.
    ComingBack,
    /// An action, or buying in again.
    WhatTheyDid,
    /// Something that they said, alone or with what they did. It has been read by now.
    TheirLine,
    /// They were asked for something to say, and had nothing.
    NothingToSay,
    GoingHome,
}

/// How a member who had dozed off came back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameBack {
    /// They have answered after all what they were asked before.
    ByThemselves,
    /// They were woken and have come back to their seat, in the session that they had or in a fresh
    /// one.
    Woken { fresh: bool, took: Duration },
}

/// What the table did not see. It gives away cards, or what somebody was asked and answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Concealed {
    /// The seed that the first button was drawn from.
    FirstButton {
        seed: u64,
    },
    /// Everybody's private cards in the hand that begins, and the seed that its deck was shuffled
    /// from, where the evening was given one.
    Dealt {
        hand: u32,
        seed: Option<u64>,
        private_cards: BTreeMap<Seat, [Card; 2]>,
    },
    /// This was put to a member.
    Asked(Box<Question>),
    /// It no longer matters.
    Withdrawn {
        question: u32,
    },
    /// This answer was taken. What comes of it is not on show yet.
    Answered {
        answer: Answer,
        took: Duration,
    },
    Refused {
        answer: Answer,
        why: Refused,
    },
    /// Whoever plays the members has sent this to one of their sessions, word for word.
    Sent(Sent),
    /// The game has taken this, the owner's own actions too. With the seeds, every one of these and
    /// of the next in their order play the same evening again.
    Played(Submission),
    Chose(SubmissionBetweenHands),
}

/// The notes that nobody has taken yet, and what is needed to make the next ones.
#[derive(Default)]
pub(crate) struct Notes {
    noted: Vec<Noted>,
    /// When each question was put, and whether it went to a fresh session.
    asked: BTreeMap<u32, (Duration, bool)>,
    /// How long the last answer of each member took, until what came of it is on show.
    took: BTreeMap<Seat, Duration>,
    whereabouts: BTreeMap<Seat, Whereabouts>,
    /// The seed of the deck of a hand that has not begun.
    deck: Option<u64>,
    ended: bool,
}

/// How it is with a member, as far as that has been noted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Whereabouts {
    /// Called, and not here yet.
    Called,
    /// Here, or at the table and awake.
    Here,
    Unable(Absence),
    Asleep(Dozing),
    /// Awake again, and on the way back to their seat.
    ComesBack,
}

/// The same view without what only its member may know.
fn in_public(view: &View) -> Box<View> {
    Box::new(View {
        private_cards: None,
        choices: None,
        choices_between_hands: None,
        ..view.clone()
    })
}

impl Notes {
    pub(crate) fn take(&mut self) -> Vec<Noted> {
        mem::take(&mut self.noted)
    }

    pub(crate) fn seen(&mut self, seen: Seen) {
        self.noted.push(Noted::Seen(seen));
    }

    pub(crate) fn concealed(&mut self, concealed: Concealed) {
        self.noted.push(Noted::Concealed(concealed));
    }

    // ---- The hands ----

    pub(crate) fn sat_down(&mut self, view: &View, introductions: &BTreeMap<Seat, Introduction>) {
        self.seen(Seen::SatDown {
            view: in_public(view),
            introductions: introductions.clone(),
        });
    }

    pub(crate) fn drew_the_button(&mut self, seed: u64) {
        self.concealed(Concealed::FirstButton { seed });
    }

    /// The deck of the hand that begins next is shuffled from this seed.
    pub(crate) fn shuffles(&mut self, seed: u64) {
        self.deck = Some(seed);
    }

    pub(crate) fn hand_began(&mut self, view: &View, private_cards: BTreeMap<Seat, [Card; 2]>) {
        let seed = self.deck.take();
        self.seen(Seen::HandBegan(in_public(view)));
        self.concealed(Concealed::Dealt {
            hand: view.moment.hand,
            seed,
            private_cards,
        });
    }

    /// The last event of this view has come on show, with any words that came with it.
    pub(crate) fn happened(&mut self, view: &View, said: Option<Said>) {
        let took = match view.history.last() {
            Some(Event::Acted { seat, .. } | Event::Rebought { seat, .. }) => {
                self.took.remove(seat)
            }
            Some(Event::Left { taken_away }) => {
                taken_away.keys().find_map(|seat| self.took.remove(seat))
            }
            _ => None,
        };
        self.seen(Seen::Happened {
            view: in_public(view),
            took,
            said,
        });
    }

    pub(crate) fn said(&mut self, said: &Said) {
        let took = self.took.remove(&said.by);
        self.seen(Seen::Said {
            said: said.clone(),
            took,
        });
    }

    pub(crate) fn left_you_alone(&mut self, seat: Seat) {
        let took = self.took.remove(&seat);
        self.seen(Seen::LeftYouAlone { seat, took });
    }

    pub(crate) fn ended(&mut self, ending: Ending) {
        self.ended = true;
        self.seen(Seen::Ended(ending));
    }

    pub(crate) fn has_ended(&self) -> bool {
        self.ended
    }

    // ---- What the members are asked and answer ----

    pub(crate) fn asked(&mut self, question: &Question, now: Duration) {
        let fresh = question.recalls.is_some();
        self.asked.insert(question.number, (now, fresh));
        self.concealed(Concealed::Asked(Box::new(question.clone())));
    }

    /// This answer has been taken. Gives how long it took.
    pub(crate) fn answered(&mut self, answer: &Answer, now: Duration) -> Duration {
        let asked_at = self.asked.get(&answer.question).map_or(now, |it| it.0);
        let took = now.saturating_sub(asked_at);
        let answer = answer.clone();
        self.concealed(Concealed::Answered { answer, took });
        took
    }

    /// What this member has answered comes on show later, and then says how long it took.
    pub(crate) fn comes_on_show(&mut self, seat: Seat, took: Duration) {
        self.took.insert(seat, took);
    }

    // ---- Who is there and awake ----

    pub(crate) fn took_their_seat(&mut self, seat: Seat, took: Duration) {
        self.whereabouts.insert(seat, Whereabouts::Here);
        self.seen(Seen::TookTheirSeat { seat, took });
    }

    /// This member has come back to their seat with the answer to this question.
    pub(crate) fn woken(&mut self, seat: Seat, question: u32, took: Duration) {
        self.whereabouts.insert(seat, Whereabouts::Here);
        let fresh = self.asked.get(&question).is_some_and(|it| it.1);
        let how = CameBack::Woken { fresh, took };
        self.seen(Seen::CameBack { seat, how });
    }

    /// This member has answered something else, so they are awake even if they had dozed off.
    pub(crate) fn is_awake(&mut self, seat: Seat) {
        let before = self.whereabouts.insert(seat, Whereabouts::Here);
        if before.is_some_and(|it| it != Whereabouts::Here) {
            let how = CameBack::ByThemselves;
            self.seen(Seen::CameBack { seat, how });
        }
    }

    /// Notes what is new in how it is with this member. `how` is the way in which they are being
    /// woken, if they are.
    pub(crate) fn is_now(&mut self, seat: Seat, now: Whereabouts, how: Option<Wake>) {
        let before = self.whereabouts.insert(seat, now.clone());
        // Everybody was called before the owner sat down.
        let before = before.unwrap_or(Whereabouts::Called);
        if before == now {
            return;
        }
        self.seen(match (now, how) {
            (Whereabouts::Called, _) => Seen::CalledAgain(seat),
            (Whereabouts::Unable(why), _) => Seen::CannotCome { seat, why },
            (Whereabouts::Asleep(Dozing::BeingWoken), Some(how)) => Seen::BeingWoken { seat, how },
            (Whereabouts::Asleep(Dozing::NotWoken(why)), _) => Seen::NotWoken { seat, why },
            (Whereabouts::Asleep(why), _) => Seen::DozedOff { seat, why },
            // It is noted once they have taken their seat, or have come back to it.
            (Whereabouts::Here | Whereabouts::ComesBack, _) => return,
        });
    }
}
