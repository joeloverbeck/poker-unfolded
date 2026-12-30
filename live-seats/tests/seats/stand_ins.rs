//! Stand-ins for the official clients. Only tests can start them, these ones and those of the program
//! that brings the members to the window. A session of theirs calls the table over its real socket,
//! as the tool server of a real one does.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Condvar, Mutex, mpsc};

use live_seats::{Client, Clients, Launch, Request, Rooms, Running, Stopped, Told, WentOn};
use running_evening::TurnedAway;
use serde_json::{Value, json};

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
    /// The windows of the sessions that think about their next decision until they are let.
    thinking: BTreeSet<String>,
    /// The windows whose `begin` waits until `stopped()` returns `true` and then reports that no
    /// line was attempted (`Ok(false)`).
    pub begin_waits: BTreeSet<String>,
    /// The windows whose `begin` has started running.
    pub begin_entered: BTreeSet<String>,
    /// The windows whose `go_on` waits until `stopped()` returns `true`.
    pub go_on_waits: BTreeSet<String>,
    /// The windows whose `go_on` has started running.
    pub go_on_entered: BTreeSet<String>,
    /// The windows whose `go_on` starts playing immediately and then pauses before returning
    /// `Ok(WentOn::Told)` until `StandIns::release_go_on` releases them.
    pub go_on_holds_after_play: BTreeSet<String>,
    /// The windows whose `go_on` fails as if the tmux window vanished (`NotWoken::Gone`).
    pub window_lost: BTreeSet<String>,
    /// The windows whose `start` has the session call the table before returning its `Running`
    /// handle (as fresh Codex can do before `Terminals::arrive` polls `tools/list`).
    pub calls_during_start: BTreeSet<String>,
    /// How many calls each session has made.
    pub calls: BTreeMap<String, u32>,
    /// The lines of the clients that run, by window: the launching program's, and the session's. With
    /// them stands which start it was, because one that ended can be started again.
    lines: BTreeMap<String, (usize, Vec<UnixStream>)>,
    /// The windows of the clients that the table has closed.
    pub closed: BTreeSet<String>,
}

impl Seen {
    /// Whether the session in this window thinks for as long as it is not let decide.
    pub fn thinks(&self, window: &str) -> bool {
        self.thinking.contains(window)
    }
}

#[derive(Clone)]
pub struct StandIns {
    pub seen: Arc<Mutex<Seen>>,
    plays: Arc<Mutex<Plays>>,
    /// Rung when somebody may have thought for long enough.
    lets: Arc<Condvar>,
    /// Rung whenever a test may find something new.
    rings: mpsc::Sender<()>,
}

impl StandIns {
    pub fn new(plays: Plays, rings: mpsc::Sender<()>) -> Self {
        StandIns {
            lets: Arc::default(),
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

    /// Whether nothing comes of this session without more time.
    pub fn is_silent(&self, window: &str) -> bool {
        let seen = self.seen.lock().unwrap();
        seen.silent.contains(window) || seen.thinking.contains(window)
    }

    /// The session in this window thinks about its next decision until it is let.
    pub fn thinks_long(&self, window: &str) {
        self.seen.lock().unwrap().thinking.insert(window.to_owned());
    }

    /// The session in this window has thought for long enough.
    pub fn lets_decide(&self, window: &str) {
        self.seen.lock().unwrap().thinking.remove(window);
        self.lets.notify_all();
    }

    /// Lets a `go_on` paused in `go_on_holds_after_play` return `Ok(WentOn::Told)`.
    pub fn release_go_on(&self, window: &str) {
        self.seen
            .lock()
            .unwrap()
            .go_on_holds_after_play
            .remove(window);
        self.lets.notify_all();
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
        for line in lines.expect("it runs").1 {
            let _ = line.shutdown(Shutdown::Both);
        }
    }
}

impl Clients for StandIns {
    fn clear(&self, _: &Rooms) {}

    fn check(&self, client: Client) -> Result<(), TurnedAway> {
        let seen = self.seen.lock().unwrap();
        seen.refused.get(client.name()).cloned().map_or(Ok(()), Err)
    }

    fn silent(&self, client: Client) -> TurnedAway {
        live_seats::why::silent(client, "the-side-pot")
    }

    fn start(&self, launch: &Launch, stopped: Stopped) -> Result<Arc<dyn Running>, TurnedAway> {
        let window = launch.window.clone();
        let mut seen = self.seen.lock().unwrap();
        if seen.gone.contains(&window) {
            return Err(TurnedAway {
                why: "It would not start again.".to_owned(),
                remedy: "Try once more.".to_owned(),
            });
        }
        let calls_during_start = seen.calls_during_start.contains(&window);
        let key = launch.key.clone();
        let mut runs = UnixStream::connect(&launch.socket).expect("the table listens");
        say(&mut runs, &Request::Runs { key });
        let hears = runs.try_clone().expect("a line");
        seen.started.push(launch.clone());
        let start = seen.started.len();
        seen.lines.insert(window.clone(), (start, vec![runs]));
        let clients = self.clone();
        std::thread::spawn(move || {
            // The table answers, or is gone: the launching program closes the client.
            let _ = BufReader::new(hears).read_line(&mut String::new());
            let mut seen = clients.seen.lock().unwrap();
            match seen.lines.get(&window) {
                Some((other, _)) if *other != start => return,
                _ => {}
            }
            for line in seen.lines.remove(&window).into_iter().flat_map(|it| it.1) {
                let _ = line.shutdown(Shutdown::Both);
            }
            seen.closed.insert(window);
            drop(seen);
            let _ = clients.rings.send(());
        });
        drop(seen);
        let running = Arc::new(StandIn {
            clients: self.clone(),
            launch: launch.clone(),
            identity: Arc::default(),
        });
        if calls_during_start {
            running.plays();
            while !stopped() {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        Ok(running)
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
            let Some((_, lines)) = seen.lines.get_mut(&launch.window) else {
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
        let decides = words.contains("It is your turn.");
        let quiet = seen.quiet.contains(&window) && decides;
        seen.told.push((window.clone(), words.clone()));
        let _ = clients.rings.send(());
        if quiet {
            return None;
        }
        let thinks = |seen: &mut Seen| decides && seen.thinking.contains(&window);
        drop(clients.lets.wait_while(seen, thinks).unwrap());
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
    fn begin(&self, stopped: Stopped) -> Result<bool, TurnedAway> {
        let window = self.launch.window.clone();
        let mut seen = self.clients.seen.lock().unwrap();
        seen.begin_entered.insert(window.clone());
        let _ = self.clients.rings.send(());
        if seen.begin_waits.contains(&window) {
            drop(seen);
            while !stopped() {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            return Ok(false);
        }
        drop(seen);
        self.plays();
        Ok(true)
    }

    fn go_on(&self, stopped: Stopped) -> Result<WentOn, TurnedAway> {
        let window = self.launch.window.clone();
        let mut seen = self.clients.seen.lock().unwrap();
        seen.go_on_entered.insert(window.clone());
        let _ = self.clients.rings.send(());
        if seen.go_on_waits.contains(&window) {
            drop(seen);
            while !stopped() {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            return Ok(WentOn::Stopped);
        }
        if seen.window_lost.contains(&window) {
            return Err(live_seats::why::ended(self.launch.client()));
        }
        let silent = seen.silent.contains(&window);
        let holds_after_play = seen.go_on_holds_after_play.contains(&window);
        if seen.thinking.contains(&window) {
            return Ok(WentOn::AtWork);
        }
        seen.told_to_go_on.push(window.clone());
        drop(seen);
        if !silent {
            self.plays();
        }
        if holds_after_play {
            let seen = self.clients.seen.lock().unwrap();
            drop(
                self.clients
                    .lets
                    .wait_while(seen, |it| it.go_on_holds_after_play.contains(&window))
                    .unwrap(),
            );
        }
        Ok(WentOn::Told)
    }
}
