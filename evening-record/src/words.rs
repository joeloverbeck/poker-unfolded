//! What the two files say.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Chips, Event, Moment, Seat, View};
use poker_words::{self as say, YOU};
use running_evening::{
    Asks, CameBack, CameWith, Concealed, Ending, Introduction, Question, Refused, Said, Seen, To,
    Unwearable, Wake,
};

use crate::DateTime;

/// How both files end while the evening is on.
pub const BROKE_OFF: &str =
    "\nTHE EVENING BROKE OFF HERE, unless it is still being played at this moment.\n";

/// What the version to read says of itself.
pub const WHAT_THE_TABLE_SAW: &str =
    "This is what the table saw. A card that was not turned up for everybody is not in it.";

/// What the full file says of itself.
pub const EVERYTHING: &str = "\
This file gives the evening away: every private card is in it. The one to read is evening.txt.

It is the same account with all the rest. What the table did not see stands behind a \u{b7}.
The lines that begin with = play the same evening again. They are the seeds and everything that
the game has taken, in their order.

Where live members play, everything that was sent to them stands here word for word. Each one's
brief is among it, with what they keep from the table.";

/// How each file begins.
pub fn head(now: DateTime, about: &str) -> String {
    let date = now.strftime("%A %-d %B %Y, %H:%M");
    format!("AN EVENING AT THE SIDE POT\n{date}\n\n{about}\n")
}

/// What is needed to say the next thing.
pub struct Words {
    played_by: BTreeMap<Seat, String>,
    /// The name of everybody who sits at the table or is expected there.
    names: BTreeMap<Seat, String>,
    /// How everything stood after what happened last.
    view: Option<Box<View>>,
}

impl Words {
    pub fn new(played_by: BTreeMap<Seat, String>) -> Self {
        Words {
            played_by,
            names: BTreeMap::new(),
            view: None,
        }
    }

    // ---- What the table saw ----

    pub fn seen(&mut self, seen: &Seen, now: DateTime) -> String {
        match seen {
            Seen::SatDown {
                view,
                introductions,
            } => {
                let names = view.members.iter();
                self.names = names.map(|(&seat, it)| (seat, it.name.clone())).collect();
                self.sat_down(introductions, now)
            }
            Seen::TookTheirSeat { seat, took } => {
                let takes = format!("{} takes their seat.", self.name(*seat));
                line(now, &takes, Some(*took))
            }
            Seen::CannotCome { seat, why } => {
                line(now, &say::cannot_come(self.name(*seat), why), None)
            }
            Seen::CalledAgain(seat) => {
                line(now, &format!("You call {} again.", self.name(*seat)), None)
            }
            Seen::HandBegan(view) => {
                let said = self.hand_began(view);
                self.view = Some(view.clone());
                said
            }
            Seen::Happened { view, took, said } => {
                let event = view.history.last().expect("what has happened");
                let what = match event {
                    Event::ToppedUp { seat, amount } => {
                        let tops = self.does(*seat, "top");
                        let stack = view.members[seat].stack;
                        format!("{tops} up with {amount}, which makes {stack}.")
                    }
                    Event::Rebought { seat, amount } => {
                        format!("{} in again for {amount}.", self.does(*seat, "buy"))
                    }
                    Event::Left { taken_away } => {
                        let goes = taken_away
                            .iter()
                            .map(|(&seat, &it)| self.goes_home(seat, it));
                        goes.collect::<Vec<_>>().join(" ")
                    }
                    _ => say::happened(view, event),
                };
                let mut entry = match said {
                    Some(said) => self.with_words(now, &what, said, *took),
                    None => line(now, &what, *took),
                };
                let before = self.view.replace(view.clone());
                let settled = before.is_some_and(|it| it.settlement.is_some());
                if !settled && let Some(stacks) = say::closing_stacks(view) {
                    entry += &beneath(&say::plain(&stacks));
                }
                entry
            }
            Seen::Said { said, took } => {
                let mut how = vec![say::capital(&self.who(said.by))];
                let manner = self.manner(said);
                how.extend((!manner.is_empty()).then_some(manner));
                let words = said.words.replace('\n', " ");
                format!(
                    "{}  {}: \u{201c}{words}\u{201d}{}\n",
                    time(now),
                    how.join(", "),
                    after(*took)
                )
            }
            Seen::SaidNothing { seat, took } => {
                let nothing = format!("{} has nothing to say.", self.name(*seat));
                line(now, &nothing, Some(*took))
            }
            Seen::Looks {
                seat,
                expression,
                with,
            } => {
                let with = match with {
                    CameWith::TakingTheirSeat => "as they took their seat",
                    CameWith::ComingBack => "as they came back",
                    CameWith::WhatTheyDid => "with what they did",
                    CameWith::TheirLine => "after their line",
                    CameWith::NothingToSay => "with nothing to say",
                    CameWith::GoingHome => "as they chose to go home",
                };
                let (name, face) = (self.name(*seat), say::face(*expression));
                line(
                    now,
                    &format!("{name}\u{2019}s face now: {face}, {with}."),
                    None,
                )
            }
            Seen::DozedOff { seat, why } => {
                let (name, why) = (self.name(*seat), say::asleep(why));
                line(now, &format!("{name} dozes off: {why}."), None)
            }
            Seen::BeingWoken { seat, how } => {
                let how = match how {
                    Wake::SameSession => "Their own session is to go on.",
                    Wake::FreshSession(_) => "A fresh session is to take the place of theirs.",
                };
                line(now, &format!("You wake {}. {how}", self.name(*seat)), None)
            }
            Seen::NotWoken { seat, why } => {
                let (name, why) = (self.name(*seat), say::not_woken(why.as_ref()));
                line(now, &format!("{name} can\u{2019}t be woken. {why}"), None)
            }
            Seen::CameBack { seat, how } => {
                let name = self.name(*seat);
                let (what, took) = match *how {
                    CameBack::ByThemselves => (" is awake again, and has answered.", None),
                    CameBack::Woken { fresh: false, took } => (
                        " comes back to their seat, in the same session.",
                        Some(took),
                    ),
                    CameBack::Woken { fresh: true, took } => {
                        (" comes back to their seat, in a fresh session.", Some(took))
                    }
                };
                line(now, &format!("{name}{what}"), took)
            }
            Seen::LeftYouAlone { seat, took } => {
                let members = self.view.as_ref().map(|view| &view.members);
                let stack = members.and_then(|it| it.get(seat)).map_or(0, |it| it.stack);
                line(now, &self.goes_home(*seat, stack), *took)
            }
            Seen::Ended(ending) => self.ended(ending, now),
        }
    }

    fn sat_down(&self, introductions: &BTreeMap<Seat, Introduction>, now: DateTime) -> String {
        let mut said = "\nAT THE TABLE\n".to_owned();
        for (seat, name) in &self.names {
            let who = match self.played_by.get(seat) {
                Some(played_by) => format!(". {played_by}"),
                None => ", the owner of this record.".to_owned(),
            };
            let _ = writeln!(said, "Seat {seat:?}: {name}{who}");
        }
        if !introductions.is_empty() {
            said += "\nWHAT EVERYBODY KNOWS OF THE OTHERS\n";
        }
        for it in introductions.values() {
            let _ = writeln!(said, "{}:", it.name());
            for words in it.words().lines() {
                let _ = writeln!(said, "    {words}");
            }
        }
        said + "\n" + &line(now, "You sit down.", None)
    }

    fn hand_began(&self, view: &View) -> String {
        let button = match view.members.contains_key(&view.button) {
            true => format!("with {}", self.who(view.button)),
            false => format!("at seat {:?}, which is empty", view.button),
        };
        let chips = view.members.iter();
        let chips = chips.map(|(&seat, it)| format!("{} {}", self.who(seat), it.stack));
        let chips = chips.collect::<Vec<_>>().join(", ");
        format!(
            "\nHAND {}\nThe button is {button}. Chips: {chips}.\n",
            view.moment.hand
        )
    }

    fn ended(&self, ending: &Ending, now: DateTime) -> String {
        let mut said = match ending.unfinished {
            Some(hand) => beneath(&say::unfinished(hand)),
            None if self.view.is_none() => "No hand was dealt.\n".to_owned(),
            None => String::new(),
        };
        let _ = write!(said, "\nTHE EVENING IS OVER\n{}\n", time(now));
        let (mut bought_in, mut taken_away) = (0, 0);
        for (&seat, account) in &ending.accounts {
            let away = account.taken_away.unwrap_or(0);
            let net = say::change(account.net().unwrap_or(0));
            let left = ending.left.get(&seat);
            let left = left.map_or(String::new(), |hand| {
                format!(" They left after hand {hand}.")
            });
            let _ = writeln!(
                said,
                "{}: bought in {}, took away {away}, net {net}.{left}",
                say::capital(&self.who(seat)),
                account.total_buy_ins(),
            );
            bought_in += account.total_buy_ins();
            taken_away += away;
        }
        let net = say::change(i64::from(taken_away) - i64::from(bought_in));
        said + &format!("All together: bought in {bought_in}, took away {taken_away}, net {net}.\n")
    }

    // ---- What it did not see ----

    pub fn concealed(&self, concealed: &Concealed, now: DateTime) -> String {
        match concealed {
            Concealed::FirstButton { seed } => again(&format!("first button from seed {seed}")),
            Concealed::Dealt {
                hand,
                seed,
                private_cards,
            } => {
                let seed = seed.map(|seed| again(&format!("hand {hand} from seed {seed}")));
                let cards = private_cards.iter();
                let cards = cards.map(|(&seat, two)| {
                    let [first, second] = two.map(say::mark);
                    format!("{} {first} {second}", self.who(seat))
                });
                let cards = cards.collect::<Vec<_>>().join(", ");
                seed.unwrap_or_default()
                    + &unseen(now, &format!("Everybody\u{2019}s cards: {cards}."))
            }
            Concealed::Asked(question) => {
                let Question {
                    number, seat, asks, ..
                } = **question;
                let what = match asks {
                    Asks::TakeSeat => "to take their seat".to_owned(),
                    Asks::ComeBack => "to come back to their seat".to_owned(),
                    Asks::Decide(at) => {
                        format!(
                            "for an action at moment {} of hand {}",
                            at.position, at.hand
                        )
                    }
                    Asks::BuyInOrLeave { after_hand } => {
                        format!("to buy in again or leave after hand {after_hand}")
                    }
                    Asks::Speak => "for something to say, if they like".to_owned(),
                };
                let fresh = match question.recalls {
                    Some(_) => " It is a fresh session, which is told the whole evening so far.",
                    None => "",
                };
                unseen(
                    now,
                    &format!(
                        "Question {number} asks {} {what}.{fresh} As it was put: {question:?}",
                        self.name(seat)
                    ),
                )
            }
            Concealed::Withdrawn { question } => {
                unseen(now, &format!("Question {question} is withdrawn."))
            }
            Concealed::Answered { answer, took } => {
                let (name, number) = (self.name(answer.seat), answer.question);
                let took = after(Some(*took));
                unseen(
                    now,
                    &format!("{name} answers question {number}{took}: {answer:?}"),
                )
            }
            Concealed::Refused { answer, why } => {
                let (name, number) = (self.name(answer.seat), answer.question);
                let why = self.refused(answer.seat, *why);
                unseen(
                    now,
                    &format!("{name} answers question {number} and is refused. {why} {answer:?}"),
                )
            }
            Concealed::Sent(it) => {
                let (name, session) = (self.name(it.seat), it.session);
                let sent = unseen(now, &format!("{name} is sent this, in session {session}:"));
                let words = it.words.lines().map(|line| {
                    let line = format!("\u{b7} {line}");
                    beneath(line.trim_end())
                });
                sent + &words.collect::<String>()
            }
            Concealed::Played(it) => {
                let Moment { hand, position } = it.decision;
                let action = match it.action {
                    Action::Fold => "fold".to_owned(),
                    Action::Check => "check".to_owned(),
                    Action::Call => "call".to_owned(),
                    Action::Bet { to } => format!("bet {to}"),
                    Action::Raise { to } => format!("raise to {to}"),
                };
                again(&format!(
                    "hand {hand}, moment {position}, seat {:?}: {action}",
                    it.seat
                ))
            }
            Concealed::Chose(it) => {
                let choice = match it.choice {
                    BetweenHands::TopUp => "top up",
                    BetweenHands::Rebuy => "buy in again",
                    BetweenHands::Leave => "leave",
                };
                let (hand, seat) = (it.after_hand, it.seat);
                again(&format!("after hand {hand}, seat {seat:?}: {choice}"))
            }
        }
    }

    /// Why an answer did not count.
    fn refused(&self, seat: Seat, why: Refused) -> String {
        match why {
            Refused::Replaced => "A fresh session has taken the place of this one.".to_owned(),
            Refused::NotOpen => "That question is not open.".to_owned(),
            Refused::NotAskedOfYou => "That question is for another member.".to_owned(),
            Refused::NotWhatWasAsked => "It answers something else than what was asked.".to_owned(),
            Refused::Unclear => "It cannot be read.".to_owned(),
            Refused::ByTheGame(refusal) => match &self.view {
                Some(view) => say::plain(&say::judged(view, seat, refusal)),
                None => format!("{refusal:?}."),
            },
            Refused::Unsayable(why) => format!("{}.", say::not_said(why)),
            Refused::Unwearable(Unwearable::NotTheirFace(face)) => {
                format!("They have no such face: {}.", say::face(face))
            }
            Refused::Unwearable(Unwearable::OnlyWithALine(face)) => {
                format!("This face only goes with a line: {}.", say::face(face))
            }
        }
    }

    // ---- Parts of sentences ----

    /// The face that goes with a line and whom it was said to, with "to everybody" where none is
    /// named.
    fn manner(&self, said: &Said) -> String {
        let mut parts = Vec::new();
        let manner = say::manner(said, YOU, |seat| self.name(seat).to_owned());
        if !manner.is_empty() {
            parts.push(manner);
        }
        if said.to == To::Table {
            parts.push("to everybody".to_owned());
        }
        parts.join(", ")
    }

    /// One event and the words that came with it, on one line.
    fn with_words(&self, now: DateTime, what: &str, said: &Said, took: Option<Duration>) -> String {
        let manner = self.manner(said);
        let entry = say::with_words(what, said, YOU, &manner);
        format!("{}  {entry}{}\n", time(now), after(took))
    }

    fn goes_home(&self, seat: Seat, stack: Chips) -> String {
        let goes = match seat {
            YOU => "You go".to_owned(),
            _ => format!("{} goes", self.name(seat)),
        };
        match stack {
            0 => format!("{goes} home with nothing."),
            _ => format!("{goes} home with {stack}."),
        }
    }

    /// "You buy", "Bram buys".
    fn does(&self, seat: Seat, verb: &str) -> String {
        match seat {
            YOU => format!("You {verb}"),
            _ => format!("{} {verb}s", self.name(seat)),
        }
    }

    fn name(&self, seat: Seat) -> &str {
        self.names.get(&seat).map_or("somebody", |name| name)
    }

    /// The member's name, or "you".
    fn who(&self, seat: Seat) -> String {
        match seat {
            YOU => "you".to_owned(),
            _ => self.name(seat).to_owned(),
        }
    }
}

fn time(now: DateTime) -> String {
    now.strftime("%H:%M:%S").to_string()
}

/// One thing that happened now, and how long somebody took for it.
fn line(now: DateTime, what: &str, took: Option<Duration>) -> String {
    let what = say::plain(what);
    let what = what.trim_end_matches('.');
    format!("{}  {what}{}.\n", time(now), after(took))
}

fn after(took: Option<Duration>) -> String {
    took.map_or(String::new(), |took| format!(" (after {})", length(took)))
}

/// The same of something that the table did not see.
fn unseen(now: DateTime, what: &str) -> String {
    format!("{}  \u{b7} {what}\n", time(now))
}

/// A line from which the evening can be played again.
fn again(what: &str) -> String {
    format!("= {what}\n")
}

/// What belongs to the line above.
fn beneath(what: &str) -> String {
    format!("          {what}\n")
}

fn length(took: Duration) -> String {
    match took.as_secs() {
        0..60 => format!("{:.1} s", took.as_secs_f32()),
        seconds => format!("{} min {} s", seconds / 60, seconds % 60),
    }
}
