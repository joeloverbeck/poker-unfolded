//! The live members as the running evening knows them. It calls them, asks them and hears them
//! through [`Seats`], and here that comes to a client for each session.
//!
//! What takes a while has a thread of its own that tells what came of it. So nothing here waits
//! for a client, except to end those that an earlier evening left.

use std::collections::BTreeMap;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::Duration;

use poker_unfolded::Seat;
use poker_words as say;
use running_evening::{
    Answer, Bell, Expression, News, Question, Refused, Seats, Sent, TurnedAway, Wake, Who,
};
use unfolded_client_launch::{Client, Start};

use crate::asked;
use crate::clients::{Clients, Running, WentOn};
use crate::desk::{Became, Desk, Session};
use crate::launch::{Launch, Rooms};
use crate::profile::{OPENING, RETURNING};
use crate::why;

/// How long a session may take to come to the table. It is a little less than the evening waits, so
/// that the owner can read what is known about one that does not come.
const TO_COME: Duration = Duration::from_secs(110);

/// A member and the client that plays them all evening.
#[derive(Clone, Debug)]
pub struct Member {
    pub name: String,
    pub client: Client,
    /// Everything that whoever plays them has to know of them, whoever else comes.
    pub brief: String,
    /// The faces that they can put on.
    pub faces: Vec<Expression>,
}

/// What this member is told of these others. It is asked for with the first question that a session
/// gets, so never before the owner has sat down.
pub type Company = Arc<dyn Fn(Who, &[Who]) -> String + Send + Sync>;

/// The members of an evening, played by the official clients.
pub struct LiveSeats {
    desk: Desk,
    clients: Arc<dyn Clients>,
    rooms: Rooms,
    seats: BTreeMap<Seat, Played>,
    /// How many sessions there have been, by the name that their windows begin with.
    sessions: BTreeMap<String, u32>,
    company: Company,
    news: Vec<(Seat, News)>,
    /// What came of the work on the clients.
    done: Mutex<mpsc::Receiver<Done>>,
    tells: mpsc::Sender<Done>,
    /// How many attempts there have been, with whomever.
    attempts: u32,
    bell: Arc<Mutex<Option<Bell>>>,
}

struct Played {
    /// Everybody who takes this seat.
    members: Vec<Member>,
    /// Which of them was called last. All the rest here is about them.
    called: usize,
    /// The session that plays them, once it has come to the table.
    sits: Option<Sitting>,
    /// The attempt to bring them to the table, or back to it.
    attempt: Option<Attempt>,
}

impl Played {
    fn member(&self) -> &Member {
        &self.members[self.called]
    }

    /// Clears the sitting client handle if `session` currently sits here, returning whether it
    /// matched.
    fn clear_client(&mut self, session: Session) -> bool {
        let Some(sits) = self.sits.as_mut().filter(|it| it.session == session) else {
            return false;
        };
        sits.client = None;
        true
    }
}

/// A session that has a place at the table.
#[derive(Clone)]
struct Sitting {
    session: Session,
    launch: Launch,
    /// Its client, once one has been started for it.
    client: Option<Arc<dyn Running>>,
    /// The attempt that is starting or restarting its client, if none is held yet.
    started_by: Option<u32>,
}

struct Attempt {
    number: u32,
    how: How,
    /// The session that is to come.
    brings: Sitting,
    since: Duration,
    stage: Stage,
    /// Whether its client has ended meanwhile.
    ended: bool,
    /// Whether its session was at work and so could not be told to go on.
    at_work: bool,
    given_up: Arc<AtomicBool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum How {
    /// The member is called to the club.
    Called,
    /// The session that plays them goes on.
    Same,
    /// A fresh session takes over from the one that plays them.
    Fresh,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// A thread is at work on it.
    AtWork(Task),
    /// The client is ready for the owner to sit down.
    Ready,
    /// The session has everything that it needs to come.
    ToCome,
    /// It did not come in time. If it still does, it is here.
    Late,
}

/// What a thread does for an attempt.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Task {
    /// Checks the client, and starts one that can wait at its prompt.
    Prepare,
    /// Has the session begin, or begin again, in a client that is started for it where none runs.
    Begin { line: &'static str },
    /// Has the session go on in the client that it has.
    GoOn,
    /// Finds out why the session does not come.
    AskWhy,
}

struct Done {
    seat: Seat,
    session: Session,
    attempt: u32,
    came: Came,
}

enum Came {
    Started(Arc<dyn Running>),
    /// `Task::Prepare` finished.
    Prepared,
    /// `Task::Begin` finished; carries its opening or returning line iff it was attempted.
    Begun(Option<&'static str>),
    /// `Task::GoOn` finished with this outcome.
    WentOn(WentOn),
    Nothing(TurnedAway),
}

impl LiveSeats {
    /// Seats for these members, everybody who takes each seat. Nothing is opened, checked or started
    /// before the first is called.
    pub fn new(
        rooms: Rooms,
        members: BTreeMap<Seat, Vec<Member>>,
        company: Company,
        clients: Arc<dyn Clients>,
    ) -> Self {
        let (tells, done) = mpsc::channel();
        let seats = members.into_iter().map(|(seat, members)| {
            let played = Played {
                members,
                called: 0,
                sits: None,
                attempt: None,
            };
            (seat, played)
        });
        LiveSeats {
            desk: Desk::default(),
            clients,
            rooms,
            seats: seats.collect(),
            sessions: BTreeMap::new(),
            company,
            news: Vec::new(),
            done: Mutex::new(done),
            tells,
            attempts: 0,
            bell: Arc::default(),
        }
    }

    /// Opens the table for the clients, unless it is open.
    fn open(&mut self) -> Result<(), TurnedAway> {
        if self.desk.is_open() {
            return Ok(());
        }
        self.rooms.make().map_err(|error| why::no_file(&error))?;
        let opened = self.desk.open(&self.rooms.socket(), ringing(&self.bell));
        opened.map_err(|error| why::no_table(&error))?;
        // This is the only table now, so whatever still runs was left by one that is gone.
        self.clients.clear(&self.rooms);
        Ok(())
    }

    fn played(&mut self, seat: Seat) -> &mut Played {
        self.seats.get_mut(&seat).expect("a member of tonight")
    }

    /// What the member is told who gets this question of the others whose introductions come with it.
    /// The owner is nobody of whom a member's brief tells.
    fn company(&self, question: &Question) -> Option<String> {
        let who = |seat: &Seat| Some((*seat, self.seats.get(seat)?.called));
        let others = question.introductions.keys();
        let others = others.filter(|it| **it != question.seat).filter_map(who);
        let others: Vec<Who> = others.collect();
        if others.is_empty() {
            return None;
        }
        let words = (self.company)(who(&question.seat)?, &others);
        (!words.trim().is_empty()).then_some(words)
    }

    // ---- Attempts ----

    /// Begins an attempt with a session that has a place already.
    fn begin(&mut self, how: How, mut brings: Sitting, task: Task, now: Duration) {
        self.attempts += 1;
        if brings.client.is_none() {
            brings.started_by = Some(self.attempts);
        }
        let seat = brings.session.0;
        let attempt = Attempt {
            number: self.attempts,
            how,
            brings,
            since: now,
            stage: Stage::AtWork(task),
            ended: false,
            at_work: false,
            given_up: Arc::default(),
        };
        self.played(seat).attempt = Some(attempt);
        self.work(seat, task);
    }

    /// Begins an attempt with a session that the member has not had.
    fn begin_with_a_new_one(&mut self, how: How, session: Session, task: Task, now: Duration) {
        let seat = session.0;
        match self.a_new_launch(seat) {
            Ok(launch) => {
                let faces = self.played(seat).member().faces.clone();
                self.desk.hand_over(session, &launch.key, faces);
                let client = None;
                let brings = Sitting {
                    session,
                    launch,
                    client,
                    started_by: None,
                };
                self.begin(how, brings, task, now);
            }
            Err(error) => {
                let why = why::no_file(&error);
                self.news.push((seat, News::TurnedAway(why)));
            }
        }
    }

    fn a_new_launch(&mut self, seat: Seat) -> io::Result<Launch> {
        let member = self.seats[&seat].member();
        let first_name = member.name.split_whitespace().next().unwrap_or("member");
        let first_name = first_name.to_lowercase();
        let sessions = self.sessions.entry(first_name.clone()).or_default();
        *sessions += 1;
        let faces = member.faces.iter().map(|it| say::face(*it).to_owned());
        let launch = Launch::new(
            &self.rooms,
            (&first_name, *sessions),
            member.client,
            asked::seat_brief(&member.name, &member.brief),
            faces.collect(),
        )?;
        launch.write()?;
        Ok(launch)
    }

    /// Ends the attempt that is under way, if there is one. Nothing is heard of it any more.
    fn give_up(&mut self, seat: Seat) {
        let Some(attempt) = self.played(seat).attempt.take() else {
            return;
        };
        attempt.given_up.store(true, Ordering::Relaxed);
        match attempt.how {
            How::Same => self.desk.stays(attempt.brings.session),
            How::Called | How::Fresh => self.desk.take_back(attempt.brings.session),
        }
    }

    /// The session has come to the table, and plays its member from now on.
    fn comes(&mut self, seat: Seat) {
        let played = self.played(seat);
        let Some(attempt) = played.attempt.take() else {
            return;
        };
        attempt.given_up.store(true, Ordering::Relaxed);
        let session = attempt.brings.session;
        let begun = match attempt.stage {
            Stage::AtWork(Task::Begin { line }) => {
                Some((attempt.brings.launch.instructions.clone(), line))
            }
            _ => None,
        };
        let before = played.sits.replace(attempt.brings);
        if let Some((brief, line)) = begun {
            self.desk.log(session, &brief);
            self.desk.log(session, line);
        }
        if let Some(before) = before.filter(|it| it.session != session) {
            self.desk.take_back(before.session);
        }
        // Whoever was called has been here since their client was ready.
        if attempt.how != How::Called {
            self.news.push((seat, News::Here));
        }
    }

    /// The attempt has come to nothing.
    fn comes_to_nothing(&mut self, seat: Seat, why: TurnedAway) {
        if let Some(attempt) = &mut self.played(seat).attempt {
            match attempt.how {
                How::Same => attempt.stage = Stage::Late,
                How::Called | How::Fresh => self.give_up(seat),
            }
            self.news.push((seat, News::TurnedAway(why)));
        }
    }

    // ---- Work on the clients ----

    /// Has a thread do this for the attempt that is under way.
    fn work(&mut self, seat: Seat, task: Task) {
        let (tells, ring) = (self.tells.clone(), ringing(&self.bell));
        let clients = Arc::clone(&self.clients);
        let Some(attempt) = &mut self.played(seat).attempt else {
            return;
        };
        attempt.stage = Stage::AtWork(task);
        let (number, ended, at_work) = (attempt.number, attempt.ended, attempt.at_work);
        let given_up = Arc::clone(&attempt.given_up);
        let Sitting {
            session,
            launch,
            client,
            ..
        } = attempt.brings.clone();
        std::thread::spawn(move || {
            let tell = |came| {
                // Nobody hears it any more once the evening is gone.
                let _ = tells.send(Done {
                    seat,
                    session,
                    attempt: number,
                    came,
                });
                ring();
            };
            let stopped = || given_up.load(Ordering::Relaxed);
            let started = || match &client {
                Some(client) => Ok(Arc::clone(client)),
                None => {
                    clients.check(launch.client())?;
                    let client = clients.start(&launch, &stopped)?;
                    tell(Came::Started(Arc::clone(&client)));
                    Ok(client)
                }
            };
            let came = match task {
                Task::Prepare if launch.client().starts_idle(Start::Fresh) => {
                    started().map(|_| Came::Prepared)
                }
                Task::Prepare => clients.check(launch.client()).map(|()| Came::Prepared),
                Task::Begin { line } => started()
                    .and_then(|client| client.begin(&stopped))
                    .map(|attempted| Came::Begun(attempted.then_some(line))),
                Task::GoOn => started()
                    .and_then(|client| client.go_on(&stopped))
                    .map(Came::WentOn),
                Task::AskWhy => Err(match clients.check(launch.client()) {
                    Err(why) => why,
                    Ok(()) if ended => why::ended(launch.client()),
                    Ok(()) if at_work => why::at_work(launch.client()),
                    Ok(()) => clients.silent(launch.client()),
                }),
            };
            tell(came.unwrap_or_else(Came::Nothing));
        });
    }

    fn hear_done(
        &mut self,
        Done {
            seat,
            session,
            attempt,
            came,
        }: Done,
    ) {
        if let Came::Started(client) = came {
            let runs = self.desk.runs(session);
            let played = self.played(seat);
            if let Some(current) = played
                .attempt
                .as_mut()
                .filter(|it| it.number == attempt && !it.ended)
            {
                current.brings.client = Some(client);
            } else if runs
                && let Some(sits) = played
                    .sits
                    .as_mut()
                    .filter(|it| it.started_by == Some(attempt) && it.client.is_none())
            {
                sits.client = Some(client);
            }
            return;
        }
        // An attempted returning line from `Task::GoOn` always enters the record once, even if the
        // woken client called the table or answered before this completion arrived and cleared
        // `played.attempt`.
        if matches!(came, Came::WentOn(WentOn::Told)) {
            self.desk.log(session, RETURNING);
        }
        let current = self.played(seat).attempt.as_mut();
        let Some(current) = current.filter(|it| it.number == attempt) else {
            return;
        };
        match came {
            Came::Started(_) => unreachable!("handled above"),
            Came::Nothing(why) => {
                if current.stage == Stage::AtWork(Task::GoOn) {
                    self.played(seat).clear_client(session);
                }
                self.comes_to_nothing(seat, why);
            }
            Came::Prepared => {
                current.at_work = false;
                current.stage = Stage::Ready;
                if current.ended {
                    self.work(seat, Task::AskWhy);
                } else {
                    self.news.push((seat, News::Here));
                }
            }
            Came::Begun(line) => {
                current.at_work = false;
                current.stage = Stage::ToCome;
                let ended = current.ended;
                if let Some(line) = line {
                    let brief = current.brings.launch.instructions.clone();
                    self.desk.log(session, &brief);
                    self.desk.log(session, line);
                }
                if ended {
                    self.work(seat, Task::AskWhy);
                }
            }
            Came::WentOn(went) => {
                current.at_work = went == WentOn::AtWork;
                current.stage = Stage::ToCome;
                if current.ended {
                    self.work(seat, Task::AskWhy);
                }
            }
        }
    }

    // ---- What there is to hear ----

    /// Takes in everything that has come by now.
    fn hear(&mut self) {
        let done = self.done.get_mut().unwrap_or_else(PoisonError::into_inner);
        for done in done.try_iter().collect::<Vec<_>>() {
            self.hear_done(done);
        }
        self.desk.look();
        for became in self.desk.became() {
            let (Became::Called(session) | Became::Ended(session)) = became;
            let Some(played) = self.seats.get_mut(&session.0) else {
                continue;
            };
            let attempt = played.attempt.as_mut();
            match (became, attempt.filter(|it| it.brings.session == session)) {
                (Became::Called(_), Some(_)) => self.comes(session.0),
                (Became::Called(_), None) => {}
                (Became::Ended(_), Some(attempt)) => {
                    attempt.ended = true;
                    // Whatever the thread is at has no client any more to do it with.
                    attempt.given_up.store(true, Ordering::Relaxed);
                    let ask = matches!(attempt.stage, Stage::Ready | Stage::ToCome);
                    played.clear_client(session);
                    if ask {
                        self.work(session.0, Task::AskWhy);
                    }
                }
                (Became::Ended(_), None) => {
                    if played.clear_client(session) {
                        self.news
                            .push((session.0, News::Ended { session: session.1 }));
                    }
                }
            }
        }
    }
}

impl Seats for LiveSeats {
    fn call(&mut self, seat: Seat, member: usize, now: Duration) {
        self.goes_home(seat);
        self.news.retain(|(of, _)| *of != seat);
        self.played(seat).called = member;
        if let Err(why) = self.open() {
            self.news.push((seat, News::TurnedAway(why)));
            return;
        }
        self.begin_with_a_new_one(How::Called, (seat, 1), Task::Prepare, now);
    }

    fn wake(&mut self, seat: Seat, how: Wake, now: Duration) {
        self.hear();
        self.give_up(seat);
        let begin = |line| Task::Begin { line };
        let sits = self.played(seat).sits.clone();
        match (how, sits) {
            (Wake::SameSession, Some(sits)) => {
                let session = sits.session;
                self.desk.returns(session);
                if self.desk.waits(session) {
                    self.news.push((seat, News::Here));
                    return;
                }
                let task = match self.desk.runs(session) {
                    true => Task::GoOn,
                    false => begin(RETURNING),
                };
                self.begin(How::Same, sits, task, now);
            }
            (Wake::SameSession, None) => {
                self.begin_with_a_new_one(How::Fresh, (seat, 1), begin(OPENING), now);
            }
            (Wake::FreshSession(number), _) => {
                self.begin_with_a_new_one(How::Fresh, (seat, number), begin(OPENING), now);
            }
        }
    }

    fn stop_waking(&mut self, seat: Seat) {
        self.give_up(seat);
    }

    fn news(&mut self, now: Duration) -> Vec<(Seat, News)> {
        self.hear();
        let late = self.seats.iter().filter(|(_, played)| {
            let attempt = played.attempt.as_ref();
            attempt.is_some_and(|it| it.stage == Stage::ToCome && now >= it.since + TO_COME)
        });
        for seat in late.map(|(seat, _)| *seat).collect::<Vec<_>>() {
            self.work(seat, Task::AskWhy);
        }
        std::mem::take(&mut self.news)
    }

    fn ask(&mut self, question: &Question, now: Duration) {
        let company = self.company(question);
        self.desk.ask(question, company);
        // Whoever was called begins with the first question that they get, and not before.
        if let Some(attempt) = &mut self.played(question.seat).attempt
            && attempt.stage == Stage::Ready
        {
            attempt.since = now;
            self.work(question.seat, Task::Begin { line: OPENING });
        }
    }

    fn withdraw(&mut self, question: u32) {
        self.desk.withdraw(question);
    }

    fn answers(&mut self, _: Duration) -> Vec<Answer> {
        self.hear();
        self.desk.answers()
    }

    fn refuse(&mut self, answer: &Answer, why: Refused, _: Duration) {
        self.desk.refuse(answer, why);
    }

    fn next_answer(&self) -> Option<Duration> {
        if self.desk.has_answers() {
            return Some(Duration::ZERO);
        }
        let attempts = self.seats.values().filter_map(|it| it.attempt.as_ref());
        let to_come = attempts.filter(|it| it.stage == Stage::ToCome);
        to_come.map(|it| it.since + TO_COME).min()
    }

    fn goes_home(&mut self, seat: Seat) {
        self.give_up(seat);
        if let Some(sits) = self.played(seat).sits.take() {
            self.desk.take_back(sits.session);
        }
    }

    fn sent(&mut self) -> Vec<Sent> {
        self.desk.sent()
    }

    fn rings(&mut self, bell: Bell) {
        // Something may have come before there was anything to ring.
        bell();
        let mut hung = self.bell.lock().unwrap_or_else(PoisonError::into_inner);
        *hung = Some(bell);
    }
}

impl Drop for LiveSeats {
    /// No thread starts a client for an evening that is gone. Those that run are closed by the
    /// programs that launched them, once the table no longer listens.
    fn drop(&mut self) {
        for attempt in self.seats.values().filter_map(|it| it.attempt.as_ref()) {
            attempt.given_up.store(true, Ordering::Relaxed);
        }
    }
}

/// Rings the bell that hangs there at that moment, if one does.
fn ringing(bell: &Arc<Mutex<Option<Bell>>>) -> Bell {
    let bell = Arc::clone(bell);
    Arc::new(move || {
        let bell = bell.lock().unwrap_or_else(PoisonError::into_inner).clone();
        if let Some(bell) = bell {
            bell();
        }
    })
}
