//! Where the members' sessions call: the evening's socket, which session has which seat, what each
//! still has to be told, and the calls that wait.
//!
//! A session is known by the key that its launch gives it, and from its first call on by an identity.
//! A question goes to the session that it is for as soon as that session has a call open, and waits
//! here until then. Once a session's place is taken back, neither its key nor its identity is known.
//!
//! The program that launches a client keeps a call of its own open for as long as the client runs.
//! So the table hears when a client ends, however that happens. And the client is closed once that
//! call is answered or the table is gone, however that happens.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use poker_unfolded::Seat;
use running_evening::{Answer, Expressions, Question, Refused, Sent};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use unfolded_agent_players::seats::{Event, Heard, Joining, Pending, Seats, Waiting};
use unfolded_agent_transport::{Incoming, Protocol, Reply, Transport, Unopened, Waker};

use crate::asked::{self, Untold};
use crate::tools::{self, Given};

/// How many answers of a session to one question are sent back at once. Why a further one does not
/// count is told with the next question, so that a session that goes on making mistakes costs no
/// more.
const SENT_BACK: u32 = 2;

/// What a session or the program that launches it asks of the table, one JSON object a line.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    /// The session with this key takes its seat.
    Join { key: String },
    /// It has ended.
    Leave { identity: String },
    /// It wants its question.
    Wait { identity: String },
    /// It answers one.
    Answer { identity: String, arguments: Value },
    /// The client of the session with this key runs for as long as this call is open.
    Runs { key: String },
    /// Whether this session still has its place, asked before its client is started.
    Wanted { key: String },
}

/// What the table answers.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Told {
    Joined {
        identity: String,
    },
    /// The session still has its place, so its client may start.
    Wanted,
    /// These words are for the session.
    Told {
        words: String,
    },
    /// So are these, and its call did nothing.
    Refused {
        words: String,
    },
    /// The table does not know the session.
    Unseated {
        words: String,
    },
}

impl Told {
    fn line(&self) -> String {
        serde_json::to_string(self).expect("words are JSON")
    }
}

/// What a session is told once the table no longer listens.
pub const CLOSED: &str = "The evening is over. End your turn, and do not call the table again.";

struct Table;

impl Protocol for Table {
    fn players(&self) -> &str {
        "The members' clients"
    }

    fn closed(&self) -> String {
        let words = CLOSED.to_owned();
        Told::Refused { words }.line()
    }
}

/// A session of a member's: the member, and its number as the evening counts them.
pub type Session = (Seat, u32);

/// What has become of a session, apart from its answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Became {
    /// It has called the table.
    Called(Session),
    /// Its client has ended.
    Ended(Session),
}

#[derive(Default)]
pub struct Desk {
    /// Where they call, from the first time that a member is called on.
    transport: Option<Transport>,
    places: BTreeMap<Session, Place>,
    /// Calls of sessions whose places were taken back. An answer would cost each another turn, so
    /// they stay open until its client is closed.
    let_go: Vec<Reply>,
    answers: Vec<Answer>,
    became: Vec<Became>,
    sent: Vec<Sent>,
    /// Everybody who has sat at the table tonight.
    names: BTreeMap<Seat, String>,
}

/// The place that one session has at the table, and what it has been told there.
struct Place {
    key: String,
    faces: Expressions,
    /// Which run of the session has it: a client that is started again calls as a new one.
    held: Seats<(), (), Reply>,
    /// That run's identity, once it has called.
    identity: Option<String>,
    /// The call of the program that launched its client, while the client runs.
    runs: Option<Reply>,
    untold: Untold,
    open: Option<Open>,
    /// What is to be told before the next question.
    notes: Vec<String>,
    /// How many answers to the open question have come to nothing.
    refused: u32,
    /// What is wrong with the last answer that could not be read.
    unclear: String,
    /// Whether it is on its way back to its seat. It is told nothing before it is asked to come back.
    returns: bool,
}

struct Open {
    question: Question,
    /// Its words, once they have been sent.
    text: Option<String>,
    /// Whether an answer to it has been handed on. Unless that is refused, the question is over.
    answered: bool,
}

impl Desk {
    pub fn is_open(&self) -> bool {
        self.transport.is_some()
    }

    pub fn open(&mut self, socket: &Path, wakes: Waker) -> Result<(), Unopened> {
        self.transport = Some(Transport::open(socket, Table, Some(wakes))?);
        Ok(())
    }

    // ---- Who has a place ----

    /// The session with this key has a place from now on.
    pub fn hand_over(&mut self, session: Session, key: &str, faces: Expressions) {
        self.take_back(session);
        let mut held = Seats::new([()]);
        held.hand_over(&());
        let place = Place {
            key: key.to_owned(),
            faces,
            held,
            identity: None,
            runs: None,
            untold: Untold::default(),
            open: None,
            notes: Vec::new(),
            refused: 0,
            unclear: String::new(),
            returns: false,
        };
        self.places.insert(session, place);
    }

    /// Nothing that this session does counts any more, and its client is closed.
    pub fn take_back(&mut self, session: Session) {
        if let Some(mut place) = self.places.remove(&session) {
            self.let_go.extend(place.end_run());
        }
    }

    /// The session is on its way back to its seat.
    pub fn returns(&mut self, session: Session) {
        if let Some(place) = self.places.get_mut(&session) {
            place.returns = true;
        }
    }

    /// It need not come back any more.
    pub fn stays(&mut self, session: Session) {
        if let Some(place) = self.places.get_mut(&session) {
            place.returns = false;
            self.tell(session);
        }
    }

    /// Whether this session has a call open.
    pub fn waits(&self, session: Session) -> bool {
        self.places.get(&session).is_some_and(Place::waits)
    }

    /// Whether its client runs.
    pub fn runs(&self, session: Session) -> bool {
        let place = self.places.get(&session);
        place.is_some_and(|it| it.runs.is_some())
    }

    /// Notes for the evening's record what was sent to a session.
    pub fn log(&mut self, (seat, session): Session, words: &str) {
        self.sent.push(Sent {
            seat,
            session,
            words: words.to_owned(),
        });
    }

    // ---- Questions ----

    /// A question has opened. `company` is what its member is told of the others with it.
    pub fn ask(&mut self, question: &Question, company: Option<String>) {
        let view = &question.view;
        for (&seat, member) in view.members.iter().chain(&view.departed) {
            self.names.insert(seat, member.name.clone());
        }
        let session = (question.seat, question.session);
        if let Some(place) = self.places.get_mut(&session) {
            place.untold.add(question, company);
            place.refused = 0;
            // Nobody who sleeps is asked anything but to come back. So whatever this asks, they are not
            // on their way any more: they may have answered before they were told to come.
            place.returns = false;
            place.open = Some(Open {
                question: question.clone(),
                text: None,
                answered: false,
            });
            self.tell(session);
        }
    }

    pub fn withdraw(&mut self, question: u32) {
        for place in self.places.values_mut() {
            place.open.take_if(|it| it.question.number == question);
        }
    }

    /// Tells the session that gave this answer why it did not count.
    pub fn refuse(&mut self, answer: &Answer, why: Refused) {
        let session = (answer.seat, answer.session);
        let Some(place) = self.places.get_mut(&session) else {
            return; // It was told when it called.
        };
        let words = match place.open.as_mut().filter(|it| it.text.is_some()) {
            Some(open) if open.question.number == answer.question && why != Refused::NotOpen => {
                open.answered = false;
                asked::refused(&open.question, why, &place.unclear)
            }
            Some(open) if !open.answered => {
                asked::another_is_open(answer.question, open.question.number)
            }
            // What it answered is over, and it waits for what comes next.
            _ => {
                place.notes.push(asked::too_late(answer.question));
                return self.tell(session);
            }
        };
        self.send_back(session, words);
    }

    /// An answer to the open question came to nothing, for this reason.
    fn send_back(&mut self, session: Session, words: String) {
        let Some(place) = self.places.get_mut(&session) else {
            return;
        };
        place.refused += 1;
        if place.refused > SENT_BACK {
            place.notes.push(words);
        } else {
            let words = format!("{words} {}", asked::AGAIN);
            self.end_call(session, Told::Refused { words });
        }
    }

    /// Gives the session its question, if there is one that it has not been given and it waits.
    fn tell(&mut self, session: Session) {
        let Some(place) = self.places.get_mut(&session) else {
            return;
        };
        let new = place.open.as_ref().is_some_and(|it| it.text.is_none());
        if new && !place.returns && place.waits() {
            let words = place.question(&self.names);
            self.end_call(session, Told::Told { words });
        }
    }

    /// Answers the call that a session has open.
    fn end_call(&mut self, session: Session, told: Told) {
        let place = self.places.get_mut(&session);
        let reply = place.and_then(|it| it.held.end_wait(it.identity.as_deref()?));
        let Some(reply) = reply else {
            return;
        };
        if let Told::Told { words } | Told::Refused { words } = &told {
            self.log(session, words);
        }
        reply.send(told.line());
    }

    // ---- Calls ----

    /// Takes in whatever has been asked of the table by now.
    pub fn look(&mut self) {
        let incoming = self.transport.as_ref().map(Transport::take);
        for incoming in incoming.into_iter().flatten() {
            self.hear(incoming);
        }
        self.let_go.retain(|it| !it.hung_up());
        for (session, place) in &mut self.places {
            let nothing = |_: &str, (): &()| std::iter::empty::<Event<()>>();
            let _ = place.held.frame(Reply::hung_up, nothing, Instant::now());
            if place.runs.take_if(|it| it.hung_up()).is_some() {
                // A client that was killed may not have let its session leave.
                self.let_go.extend(place.end_run());
                place.held.hand_over(&());
                self.became.push(Became::Ended(*session));
            }
        }
    }

    pub fn has_answers(&self) -> bool {
        !self.answers.is_empty()
    }

    pub fn answers(&mut self) -> Vec<Answer> {
        std::mem::take(&mut self.answers)
    }

    pub fn became(&mut self) -> Vec<Became> {
        std::mem::take(&mut self.became)
    }

    pub fn sent(&mut self) -> Vec<Sent> {
        std::mem::take(&mut self.sent)
    }

    fn hear(&mut self, Incoming { line, reply }: Incoming) {
        let Ok(request) = serde_json::from_str::<Request>(&line) else {
            let words = "The table did not understand that.".to_owned();
            return reply.send(Told::Refused { words }.line());
        };
        match request {
            Request::Join { key } => {
                let joined = self.with_key(&key).and_then(|(_, place)| place.join());
                let told = joined.map_or_else(replaced, |identity| Told::Joined { identity });
                reply.send(told.line());
            }
            Request::Leave { identity } => {
                if let Some((_, place)) = self.with_identity(&identity) {
                    // Whatever call it had open ends with its client.
                    let _ = place.held.leave(&identity);
                    place.identity = None;
                }
                let words = String::new();
                reply.send(Told::Told { words }.line());
            }
            Request::Runs { key } => match self.with_key(&key) {
                Some((_, place)) => place.runs = Some(reply),
                None => reply.send(replaced().line()),
            },
            Request::Wanted { key } => {
                let told = match self.with_key(&key) {
                    Some(_) => Told::Wanted,
                    None => replaced(),
                };
                reply.send(told.line());
            }
            Request::Wait { identity } => {
                if let Some(session) = self.hold(&identity, reply) {
                    self.waits_now(session);
                }
            }
            Request::Answer {
                identity,
                arguments,
            } => {
                if let Some(session) = self.hold(&identity, reply) {
                    self.answered(session, &arguments);
                }
            }
        }
    }

    fn with_key(&mut self, key: &str) -> Option<(Session, &mut Place)> {
        let mut places = self.places.iter_mut();
        let place = places.find(|(_, place)| place.key == key)?;
        Some((*place.0, place.1))
    }

    fn with_identity(&mut self, identity: &str) -> Option<(Session, &mut Place)> {
        let mut places = self.places.iter_mut();
        let of = |place: &Place| place.identity.as_deref() == Some(identity);
        let place = places.find(|(_, place)| of(place))?;
        Some((*place.0, place.1))
    }

    /// Keeps the call of this session open, if it has a place, and tells it otherwise.
    fn hold(&mut self, identity: &str, reply: Reply) -> Option<Session> {
        let now = Instant::now();
        let Some((session, place)) = self.with_identity(identity) else {
            let words = asked::REPLACED.to_owned();
            reply.send(Told::Unseated { words }.line());
            return None;
        };
        let heard = place.held.hear(identity, now);
        debug_assert!(matches!(heard, Heard::Seated(())));
        let waiting = place.held.wait(identity, reply, None, Pending::Other, now);
        if let Waiting::Held { replaced: Some(it) } | Waiting::Refused(it) = waiting {
            // Its client gave that call up, so nobody reads this.
            let words = "You have called the table again since.".to_owned();
            it.send(Told::Refused { words }.line());
        }
        self.became.push(Became::Called(session));
        Some(session)
    }

    /// The session asks for its question. It is given an open one again that it has had before.
    fn waits_now(&mut self, session: Session) {
        let place = &self.places[&session];
        let open = place.open.as_ref();
        let open = open.filter(|it| !place.returns && !it.answered);
        match open.map(|it| it.text.clone()) {
            None => {}
            Some(None) => self.tell(session),
            Some(Some(words)) => self.end_call(session, Told::Told { words }),
        }
    }

    fn answered(&mut self, session: Session, arguments: &Value) {
        let place = self.places.get_mut(&session).expect("it has just called");
        let open = place.open.as_mut();
        let given = tools::read(arguments, &self.names, &place.faces);
        let given = given.unwrap_or_else(|why| {
            place.unclear = why;
            let of = tools::question(arguments);
            Given {
                // Without a number it can only be meant for the open one.
                question: of
                    .or(open.as_ref().map(|it| it.question.number))
                    .unwrap_or(0),
                reply: running_evening::Reply::Unclear(arguments.to_string()),
                line: None,
                wears: None,
                afterwards: None,
            }
        });
        if let Some(open) = open.filter(|it| it.question.number == given.question) {
            open.answered = true;
        }
        self.answers.push(Answer {
            question: given.question,
            seat: session.0,
            session: session.1,
            reply: given.reply,
            line: given.line,
            wears: given.wears,
            afterwards: given.afterwards,
        });
    }
}

impl Place {
    /// A run of the session takes the place.
    fn join(&mut self) -> Option<String> {
        let joined = self.held.claim(&(), Joining::default(), Instant::now());
        self.identity = joined.ok();
        self.identity.clone()
    }

    /// The run that has the place ends. Gives the call that it had open.
    fn end_run(&mut self) -> Option<Reply> {
        self.identity = None;
        self.held.take_back(&(), asked::REPLACED)?.wait
    }

    fn waits(&self) -> bool {
        let identity = self.identity.as_deref();
        identity.is_some_and(|it| self.held.waits(it))
    }

    /// The words of the open question, with everything that comes before them.
    fn question(&mut self, names: &BTreeMap<Seat, String>) -> String {
        let open = self.open.as_mut().expect("a question");
        let words = asked::question(&open.question, &self.untold, names);
        self.untold = Untold::default();
        let words = self.notes.drain(..).chain([words]);
        let words = words.collect::<Vec<_>>().join("\n\n");
        open.text.insert(words).clone()
    }
}

/// What a session is told that has no place at the table.
fn replaced() -> Told {
    let words = asked::REPLACED.to_owned();
    Told::Refused { words }
}
