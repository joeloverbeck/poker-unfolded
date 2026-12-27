//! Stand-ins for the official clients, and an evening that waits for them.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use live_seats::{
    Client, Clients, Launch, LiveSeats, Member, Request, Rooms, Running, Stopped, Told,
};
use poker_unfolded::{Action, Choice, Evening, Seat, Seed, StagedDeal, StagedTable};
use running_evening::{
    Answer, Asks, Dozing, Expression, Hall, Introduction, News, Question, Refused, RunningEvening,
    Seats, Sent, TurnedAway, WaitsFor, Wake,
};
use serde_json::{Value, json};

pub const MEMBERS: [Seat; 3] = [Seat::B, Seat::C, Seat::D];

/// Far longer than a stand-in takes. A test that waits so long has failed.
const NEVER: Duration = Duration::from_secs(5);

pub fn seconds(seconds: f32) -> Duration {
    Duration::from_secs_f32(seconds)
}

// ---- The stand-ins ----

/// What a stand-in answers to the words that it is told, or nothing if it ends its turn there.
pub type Plays = fn(&str) -> Option<Value>;

/// Checks or calls, and buys in again. It says nothing.
pub fn calls(told: &str) -> Option<Value> {
    Some(answer(told, &["check", "call", "buy in"]))
}

/// Checks where it is free, and folds.
pub fn folds(told: &str) -> Option<Value> {
    Some(answer(told, &["check", "fold", "buy in"]))
}

/// The first of these that the question offers, and otherwise to take the seat or to say nothing.
pub fn answer(told: &str, wants: &[&str]) -> Value {
    let offered = |it: &&&str| told.contains(&format!("\n- {it}:"));
    let action = match wants.iter().find(offered) {
        Some(action) => action,
        None if told.contains("\u{201c}take your seat\u{201d}") => "take your seat",
        None => "speak",
    };
    json!({"question": number(told), "action": action})
}

/// The number of the question in these words.
pub fn number(told: &str) -> u32 {
    let (_, after) = told.rsplit_once("QUESTION ").expect("a question");
    let digits = after.split('\n').next().expect("a line");
    digits.parse().expect("a number")
}

/// Everything that the stand-ins do and hear.
#[derive(Default)]
pub struct Seen {
    /// Why a client may not play.
    pub refused: BTreeMap<&'static str, TurnedAway>,
    /// The windows whose client cannot be started again.
    pub gone: BTreeSet<String>,
    /// The launch of every client that was started, in order.
    pub started: Vec<Launch>,
    /// The windows of the sessions that were told to go on.
    pub told_to_go_on: Vec<String>,
    /// What each session was told, by its window. The brief and the lines are not among it.
    pub told: Vec<(String, String)>,
    /// The windows of the sessions that are told to go on and do nothing.
    silent: BTreeSet<String>,
    /// The windows of the sessions that end their turn when they are to decide.
    pub quiet: BTreeSet<String>,
    /// How many calls each session has made.
    pub calls: BTreeMap<String, u32>,
    /// The lines of the clients that run, by window: the launching program's, and the session's.
    lines: BTreeMap<String, Vec<UnixStream>>,
    /// The windows of the clients that the table has closed.
    pub closed: BTreeSet<String>,
}

#[derive(Clone)]
pub struct StandIns {
    pub seen: Arc<Mutex<Seen>>,
    plays: Arc<Mutex<Plays>>,
    /// Rung whenever a test may find something new.
    rings: mpsc::Sender<()>,
}

impl StandIns {
    pub fn new(plays: Plays, rings: mpsc::Sender<()>) -> Self {
        StandIns {
            seen: Arc::default(),
            plays: Arc::new(Mutex::new(plays)),
            rings,
        }
    }

    pub fn play(&self, plays: Plays) {
        *self.plays.lock().unwrap() = plays;
    }

    pub fn told(&self, window: &str) -> Vec<String> {
        let seen = self.seen.lock().unwrap();
        let told = seen.told.iter().filter(|(of, _)| of == window);
        told.map(|(_, words)| words.clone()).collect()
    }

    pub fn started(&self) -> Vec<String> {
        let seen = self.seen.lock().unwrap();
        seen.started.iter().map(|it| it.window.clone()).collect()
    }

    /// The session in this window makes no call any more, whatever it is told.
    pub fn stay_silent(&self, window: &str) {
        self.seen.lock().unwrap().silent.insert(window.to_owned());
    }

    /// The session of this window calls once more with its key. What it is told is noted.
    pub fn calls_once_more(&self, window: &str) {
        let seen = self.seen.lock().unwrap();
        let launch = seen.started.iter().find(|it| it.window == window);
        let launch = launch.expect("a client").clone();
        drop(seen);
        let clients = self.clone();
        std::thread::spawn(move || {
            let mut line = UnixStream::connect(&launch.socket).expect("the table listens");
            say(&mut line, &Request::Join { key: launch.key });
            let mut answer = String::new();
            let _ = BufReader::new(line).read_line(&mut answer);
            let mut seen = clients.seen.lock().unwrap();
            seen.told.push((launch.window, answer));
            drop(seen);
            let _ = clients.rings.send(());
        });
    }

    /// The client in this window ends at once, as when it crashes.
    pub fn crash(&self, window: &str) {
        let lines = self.seen.lock().unwrap().lines.remove(window);
        for line in lines.expect("it runs") {
            let _ = line.shutdown(Shutdown::Both);
        }
    }
}

impl Clients for StandIns {
    fn check(&self, client: Client) -> Result<(), TurnedAway> {
        let seen = self.seen.lock().unwrap();
        seen.refused.get(client.name()).cloned().map_or(Ok(()), Err)
    }

    fn start(&self, launch: &Launch, _: Stopped) -> Result<Arc<dyn Running>, TurnedAway> {
        let window = launch.window.clone();
        let mut seen = self.seen.lock().unwrap();
        if seen.gone.contains(&window) {
            return Err(TurnedAway {
                why: "It would not start again.".to_owned(),
                remedy: "Try once more.".to_owned(),
            });
        }
        let key = launch.key.clone();
        let mut runs = UnixStream::connect(&launch.socket).expect("the table listens");
        say(&mut runs, &Request::Runs { key });
        let hears = runs.try_clone().expect("a line");
        seen.started.push(launch.clone());
        seen.lines.insert(window.clone(), vec![runs]);
        let clients = self.clone();
        std::thread::spawn(move || {
            // The table answers, or is gone: the launching program closes the client.
            let _ = BufReader::new(hears).read_line(&mut String::new());
            let mut seen = clients.seen.lock().unwrap();
            for line in seen.lines.remove(&window).into_iter().flatten() {
                let _ = line.shutdown(Shutdown::Both);
            }
            seen.closed.insert(window);
            drop(seen);
            let _ = clients.rings.send(());
        });
        Ok(Arc::new(StandIn {
            clients: self.clone(),
            launch: launch.clone(),
            identity: Arc::default(),
        }))
    }
}

struct StandIn {
    clients: StandIns,
    launch: Launch,
    /// Who its session is at the table, from its first call for as long as the client runs.
    identity: Arc<Mutex<Option<String>>>,
}

impl StandIn {
    fn plays(&self) {
        let (clients, launch) = (self.clients.clone(), self.launch.clone());
        let identity = Arc::clone(&self.identity);
        std::thread::spawn(move || {
            let Ok(line) = UnixStream::connect(&launch.socket) else {
                return;
            };
            let mut seen = clients.seen.lock().unwrap();
            let Some(lines) = seen.lines.get_mut(&launch.window) else {
                return;
            };
            lines.push(line.try_clone().expect("a line"));
            drop(seen);
            let _ = session(&clients, &launch, &identity, line);
        });
    }
}

/// One turn of a session, until it ends it or its line is cut.
fn session(
    clients: &StandIns,
    launch: &Launch,
    known: &Mutex<Option<String>>,
    mut line: UnixStream,
) -> Option<()> {
    let mut hears = BufReader::new(line.try_clone().ok()?);
    let mut ask = |request: &Request| -> Option<Told> {
        say(&mut line, request);
        let mut answer = String::new();
        hears.read_line(&mut answer).ok()?;
        serde_json::from_str(&answer).ok()
    };
    let before = known.lock().unwrap().clone();
    let identity = match before {
        Some(identity) => identity,
        None => {
            let key = launch.key.clone();
            let Told::Joined { identity } = ask(&Request::Join { key })? else {
                return None;
            };
            known.lock().unwrap().insert(identity).clone()
        }
    };
    let mut request = Request::Wait {
        identity: identity.clone(),
    };
    loop {
        let window = launch.window.clone();
        let mut seen = clients.seen.lock().unwrap();
        *seen.calls.entry(window.clone()).or_default() += 1;
        drop(seen);
        let (Told::Told { words } | Told::Refused { words }) = ask(&request)? else {
            return None;
        };
        let mut seen = clients.seen.lock().unwrap();
        let quiet = seen.quiet.contains(&window) && words.contains("It is your turn.");
        seen.told.push((window, words.clone()));
        drop(seen);
        let _ = clients.rings.send(());
        if quiet {
            return None;
        }
        let plays = *clients.plays.lock().unwrap();
        request = Request::Answer {
            identity: identity.clone(),
            arguments: plays(&words)?,
        };
    }
}

fn say(line: &mut UnixStream, request: &Request) {
    let request = serde_json::to_string(request).expect("JSON");
    // A table that is gone hears nothing, and the next answer tells.
    let _ = writeln!(line, "{request}");
}

impl Running for StandIn {
    fn begin(&self, _: Stopped) -> Result<(), TurnedAway> {
        self.plays();
        Ok(())
    }

    fn go_on(&self, _: Stopped) -> Result<bool, TurnedAway> {
        let window = self.launch.window.clone();
        let mut seen = self.clients.seen.lock().unwrap();
        let silent = seen.silent.contains(&window);
        seen.told_to_go_on.push(window);
        drop(seen);
        if !silent {
            self.plays();
        }
        Ok(true)
    }
}

// ---- The evening ----

/// The live seats, and what the evening still expects of them.
pub struct Table {
    seats: LiveSeats,
    pub clients: StandIns,
    rung: mpsc::Receiver<()>,
    pub now: Duration,
    /// The questions that are open, and the last that each was.
    pub open: BTreeMap<u32, Question>,
    /// Whoever was called or is being woken, and has not been heard of.
    expected: BTreeSet<Seat>,
    pub refused: Vec<(Answer, Refused)>,
    pub news: Vec<(Seat, News)>,
    pub sent: Vec<Sent>,
    /// Keeps the club's folder until the test is over.
    _data: tempfile::TempDir,
}

/// Lucian at Seat B and Casimir at Seat D have Claude Code, and Hedvig at Seat C has Codex.
pub fn table(plays: Plays) -> Table {
    let data = tempfile::tempdir().expect("a folder");
    let rooms = Rooms {
        data: data.path().to_owned(),
        evening: "tonight".to_owned(),
    };
    let member = |name: &str, client| Member {
        name: name.to_owned(),
        client,
        brief: format!("{name} plays patiently."),
        faces: vec![Expression::AtEase, Expression::Sly],
    };
    let members = [
        (Seat::B, member("Lucian Vale", Client::ClaudeCode)),
        (Seat::C, member("Hedvig Storm", Client::Codex)),
        (Seat::D, member("Casimir Roth", Client::ClaudeCode)),
    ];
    let (rings, rung) = mpsc::channel();
    let clients = StandIns::new(plays, rings.clone());
    let seats = LiveSeats::open(rooms, members.into(), Arc::new(clients.clone()));
    let mut seats = seats.expect("the table opens");
    let rings = Mutex::new(rings);
    seats.rings(Arc::new(move || {
        let _ = rings.lock().unwrap().send(());
    }));
    Table {
        seats,
        clients,
        rung,
        now: Duration::ZERO,
        open: BTreeMap::new(),
        expected: BTreeSet::new(),
        refused: Vec::new(),
        news: Vec::new(),
        sent: Vec::new(),
        _data: data,
    }
}

pub fn names() -> [String; 4] {
    ["Ada", "Lucian Vale", "Hedvig Storm", "Casimir Roth"].map(str::to_owned)
}

pub fn the_hall() -> Hall {
    let [_, lucian, hedvig, casimir] = names();
    let members = [lucian, hedvig, casimir].map(|name| {
        let words = format!("{name} is glad to be here.");
        Introduction::new(&name, &words).expect("words")
    });
    Hall::open(Seat::A, members)
}

pub fn sit_down(hall: Hall) -> RunningEvening {
    let yours = Introduction::new("Ada", "Ada mends clocks.").expect("words");
    hall.sit_down(yours, Seed::recorded(3), Seed::recorded(5))
}

/// An evening that starts at once with this deal, and members who are ready to be asked.
pub fn dealt(table: &mut Table, deal: StagedDeal) -> RunningEvening {
    for seat in MEMBERS {
        table.call(seat, Duration::ZERO);
    }
    while table.is_expecting() {
        table.wait();
        table.news(Duration::ZERO);
    }
    let staged = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let evening = Evening::staged(staged, deal).expect("a legal deal");
    RunningEvening::start(evening, Seat::A)
}

impl Table {
    /// Whether something is to come of the stand-ins without any more time passing.
    fn is_expecting(&self) -> bool {
        let mut asked = self.open.values();
        let mut expected = self.expected.iter();
        // Of a session that is silent there is something to hear once its time is over.
        let waits_for_time = |seat: &Seat| {
            self.seats.next_answer().is_some() && {
                let window = self.window(*seat);
                self.clients.seen.lock().unwrap().silent.contains(&window)
            }
        };
        expected.any(|seat| !waits_for_time(seat)) || asked.any(|it| !self.is_quiet_about(it))
    }

    /// Waits until there is something to hear.
    pub fn wait(&self) {
        let rung = self.rung.recv_timeout(NEVER);
        let open = self.open.values().map(|it| (it.number, it.seat, it.asks));
        rung.unwrap_or_else(|_| panic!("nothing comes: {:?}", open.collect::<Vec<_>>()));
    }

    /// Lets the hall go on until nobody is on the way any more.
    pub fn arrive(&mut self, hall: &mut Hall) {
        loop {
            hall.pass(self.now, self);
            if !self.is_expecting() {
                return;
            }
            self.wait();
        }
    }

    /// Lets the evening go on until this holds. The owner calls or checks, and reads what is said.
    pub fn until(
        &mut self,
        evening: &mut RunningEvening,
        done: impl Fn(&RunningEvening, &Table) -> bool,
    ) {
        for _ in 0..50_000 {
            evening.pass(self.now, self);
            if done(evening, self) {
                return;
            }
            if let Some(line) = evening.unread().map(|it| it.number) {
                evening.read(line);
            } else if self.is_expecting() {
                self.wait();
            } else if evening.waits_for() == WaitsFor::YourDecision {
                let decision = evening.view().decision.expect("yours").moment;
                let choices = evening.view().choices.as_ref().expect("yours");
                let action = match choices.check {
                    Choice::Offered(_) => Action::Check,
                    Choice::Closed(_) => Action::Call,
                };
                evening.submit(decision, action).expect("a legal action");
            } else {
                self.now += seconds(0.5);
            }
        }
        panic!("it never came, at {:?}", evening.view().moment);
    }

    /// This member's client crashes and does not start again, so the owner wakes them twice.
    pub fn takes_a_fresh_session(&mut self, evening: &mut RunningEvening, seat: Seat) {
        let window = self.window(seat);
        self.clients
            .seen
            .lock()
            .unwrap()
            .gone
            .insert(window.clone());
        self.loses(evening, &window, seat);
        for _ in 0..2 {
            assert!(evening.wake(seat));
            self.until(evening, |evening, _| {
                evening.dozing(seat) != Some(Dozing::BeingWoken)
            });
        }
        assert_eq!(evening.dozing(seat), None);
    }

    /// The client in this window ends, and the evening hears of it.
    pub fn loses(&mut self, evening: &mut RunningEvening, window: &str, seat: Seat) {
        self.clients.crash(window);
        while evening.dozing(seat) != Some(Dozing::SessionEnded) {
            self.wait();
            evening.pass(self.now, self);
        }
    }

    /// The window of the client that was started last for this member.
    pub fn window(&self, seat: Seat) -> String {
        let name = match seat {
            Seat::B => "lucian",
            Seat::C => "hedvig",
            _ => "casimir",
        };
        let started = self.clients.started();
        let of = started.into_iter().rfind(|it| it.starts_with(name));
        of.expect("a client was started for them")
    }

    /// The question that this member is asked now.
    pub fn asked(&self, seat: Seat) -> Option<&Question> {
        self.open.values().find(|it| it.seat == seat)
    }

    /// Whether this member has been told to decide, and has ended their turn there.
    pub fn is_quiet(&self, seat: Seat) -> bool {
        self.asked(seat).is_some_and(|it| self.is_quiet_about(it))
    }

    fn is_quiet_about(&self, question: &Question) -> bool {
        let seen = self.clients.seen.lock().unwrap();
        let words = format!("QUESTION {}\n", question.number);
        let mut told = seen.told.iter();
        matches!(question.asks, Asks::Decide(_))
            && told.any(|(window, it)| seen.quiet.contains(window) && it.contains(&words))
    }

    /// The session in this window ends its turn when it is to decide.
    pub fn is_to_be_quiet(&self, window: &str) {
        let mut seen = self.clients.seen.lock().unwrap();
        seen.quiet.insert(window.to_owned());
    }

    /// The table is closed, as when the program ends. The bell goes on ringing for the stand-ins.
    pub fn close(self) -> (StandIns, mpsc::Receiver<()>) {
        drop(self.seats);
        (self.clients, self.rung)
    }

    /// Lets the live seats hear what comes until this holds. No time passes.
    pub fn waits_until(&mut self, done: impl Fn(&Table) -> bool) {
        while !done(self) {
            self.wait();
            self.seats.answers(self.now);
        }
    }
}

/// The live seats do the work, and this notes it.
impl Seats for Table {
    fn call(&mut self, seat: Seat, now: Duration) {
        self.expected.insert(seat);
        self.seats.call(seat, now);
    }

    fn wake(&mut self, seat: Seat, how: Wake, now: Duration) {
        self.expected.insert(seat);
        self.seats.wake(seat, how, now);
    }

    fn stop_waking(&mut self, seat: Seat) {
        self.expected.remove(&seat);
        self.seats.stop_waking(seat);
    }

    fn news(&mut self, now: Duration) -> Vec<(Seat, News)> {
        let news = self.seats.news(now);
        for (seat, _) in &news {
            self.expected.remove(seat);
        }
        self.news.extend(news.iter().cloned());
        news
    }

    fn ask(&mut self, question: &Question, now: Duration) {
        self.open.insert(question.number, question.clone());
        self.seats.ask(question, now);
    }

    fn withdraw(&mut self, question: u32) {
        self.open.remove(&question);
        self.seats.withdraw(question);
    }

    fn answers(&mut self, now: Duration) -> Vec<Answer> {
        let answers = self.seats.answers(now);
        for answer in &answers {
            self.open.remove(&answer.question);
        }
        answers
    }

    fn refuse(&mut self, answer: &Answer, why: Refused, now: Duration) {
        self.refused.push((answer.clone(), why));
        self.seats.refuse(answer, why, now);
    }

    fn next_answer(&self) -> Option<Duration> {
        self.seats.next_answer()
    }

    fn goes_home(&mut self, seat: Seat) {
        self.seats.goes_home(seat);
    }

    fn sent(&mut self) -> Vec<Sent> {
        let sent = self.seats.sent();
        self.sent.extend(sent.iter().cloned());
        sent
    }
}
