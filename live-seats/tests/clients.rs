//! Each pinned client with Poker's own launch profile, launching program, tool server and table,
//! against a model that is a fake. `unfolded-client-check` runs it and says what it holds a client
//! to. It uses no sign-in of the owner's and no allowance, and takes about two minutes.
//!
//! ```sh
//! cargo test -p live-seats --test clients -- claude codex --record
//! ```
//!
//! With `--record`, a client that passed every part may play on this computer from then on. Without
//! a client's name this does nothing. After one, the names of parts hold it to those alone, and
//! nothing is recorded.
//!
//! This program is also what launches a client (`launch`) and serves its session's tools (`seat`), as
//! Poker's own program does it.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use live_seats::{
    Client, Clients, GAME, Launch, LiveSeats, MARKER, Member, Rooms, Running, Start, Stopped,
};
use poker_files::Folder;
use poker_unfolded::{Card, Evening, Seat, StagedDeal, StagedTable};
use poker_words::mark;
use running_evening::{
    Answer, Asks, Expression, News, Question, Said, Seats, To, TurnedAway, Wake,
};
use serde_json::json;
use unfolded_client_check::{Call, Check, Handed, Moment, Owner, Part, Stop, Stuck, Table};
use unfolded_client_launch::{Launcher, Machine};

/// Where the club's data is, from the owner's home.
const DATA: &str = ".local/share/poker-unfolded";

/// What the owner says while the first member waits.
const SAID: &str = "Good evening, Lucian.";

/// The two members whom this client plays here. The first can say something, and the second decides.
const PLAYED: [(Seat, &str); 2] = [(Seat::B, "Lucian"), (Seat::C, "Hedvig")];

/// The cards of the diagnostic deal in `docs/rules/worked-answers.md`.
const DEALT: [(Seat, [&str; 2]); 4] = [
    (Seat::A, ["A♣", "9♦"]),
    (Seat::B, ["6♥", "5♥"]),
    (Seat::C, ["A♦", "8♣"]),
    (Seat::D, ["7♣", "2♠"]),
];

fn cards<const N: usize>(written: [&str; N]) -> [Card; N] {
    written.map(|card| card.parse().expect("a card"))
}

/// The start of a hand in which Hedvig decides first.
fn hand() -> Evening {
    let names = ["Ada", "Lucian", "Hedvig", "Casimir"].map(str::to_owned);
    let table = StagedTable::for_a_new_evening(names, Seat::A, Seat::D);
    let deal = StagedDeal {
        private_cards: DEALT.map(|(seat, pair)| (seat, cards(pair))).into(),
        board: cards(["A♥", "J♠", "6♣", "K♦", "6♠"]),
    };
    Evening::staged(table, deal).expect("a legal deal")
}

fn question(number: u32, seat: Seat, asks: Asks) -> Question {
    Question {
        number,
        seat,
        session: 1,
        asks,
        view: hand().view(seat).expect("they sit there"),
        since: Vec::new(),
        said: Vec::new(),
        awaited: [].into(),
        introductions: BTreeMap::new(),
        recalls: None,
    }
}

// ---- The table ----

/// The windows are the check's to open, so a client that is started here is one to hand over.
#[derive(Clone, Default)]
struct ToHandOver(Arc<Mutex<BTreeMap<String, Launch>>>);

impl Clients for ToHandOver {
    fn clear(&self, _: &Rooms) {}

    fn silent(&self, client: Client) -> TurnedAway {
        live_seats::why::silent(client, "the-side-pot")
    }

    fn check(&self, _: Client) -> Result<(), TurnedAway> {
        Ok(())
    }

    fn start(&self, launch: &Launch, _: Stopped) -> Result<Arc<dyn Running>, TurnedAway> {
        let window = launch.window.clone();
        self.0.lock().unwrap().insert(window, launch.clone());
        Ok(Arc::new(HandedOver))
    }
}

struct HandedOver;

impl Running for HandedOver {
    fn begin(&self, _: Stopped) -> Result<(), TurnedAway> {
        Ok(())
    }

    fn go_on(&self, _: Stopped) -> Result<bool, TurnedAway> {
        Ok(false)
    }
}

/// The live seats, and what they have heard.
struct Heard {
    seats: LiveSeats,
    news: Vec<(Seat, News)>,
    answers: Vec<Answer>,
}

/// The table at which the check's sessions sit. Its questions are made here, and everything else is
/// Poker's own.
struct Tonight {
    part: Part,
    heard: Arc<Mutex<Heard>>,
    handed: ToHandOver,
    closing: Arc<AtomicBool>,
    running: Option<JoinHandle<()>>,
    /// Whether the second session has been brought back.
    returned: bool,
}

impl Tonight {
    fn open(owner: &Owner, client: Client, part: Part) -> Result<Self, Stuck> {
        let handed = ToHandOver::default();
        let rooms = Rooms {
            data: owner.data().to_owned(),
            evening: "2026-12-27-1930".to_owned(),
        };
        let member = |name: &str| Member {
            name: name.to_owned(),
            client,
            brief: format!("{name} plays patiently, and likes to talk about the weather."),
            faces: Expression::EVERYBODYS.to_vec(),
        };
        let members = PLAYED.map(|(seat, name)| (seat, member(name)));
        let seats = LiveSeats::new(rooms, members.into(), Arc::new(handed.clone()));
        let heard = Heard {
            seats,
            news: Vec::new(),
            answers: Vec::new(),
        };
        let heard = Arc::new(Mutex::new(heard));
        let closing: Arc<AtomicBool> = Arc::default();
        let running = {
            let (heard, closing) = (Arc::clone(&heard), Arc::clone(&closing));
            thread::spawn(move || {
                while !closing.load(Ordering::SeqCst) {
                    let mut heard = heard.lock().unwrap();
                    let answers = heard.seats.answers(Duration::ZERO);
                    heard.answers.extend(answers);
                    let news = heard.seats.news(Duration::ZERO);
                    heard.news.extend(news);
                    drop(heard);
                    thread::sleep(Duration::from_millis(5));
                }
            })
        };
        let tonight = Tonight {
            part,
            heard,
            handed,
            closing,
            running: Some(running),
            returned: false,
        };
        for (seat, name) in PLAYED {
            tonight.heard().seats.call(seat, Duration::ZERO);
            tonight.hears(seat, "is here", |news| *news == News::Here)?;
            let asks = match seat {
                Seat::C => {
                    let decision = hand().view(seat).and_then(|view| view.decision);
                    Asks::Decide(decision.expect("Hedvig decides first").moment)
                }
                _ => Asks::Speak,
            };
            let number = seat as u32;
            tonight.asks(&question(number, seat, asks));
            let window = format!("{}-1", name.to_lowercase());
            tonight.waits(&format!("no session for {name}"), || {
                tonight.handed.0.lock().unwrap().contains_key(&window)
            })?;
        }
        Ok(tonight)
    }

    fn heard(&self) -> MutexGuard<'_, Heard> {
        self.heard.lock().unwrap()
    }

    fn asks(&self, question: &Question) {
        self.heard().seats.ask(question, Duration::ZERO);
    }

    fn waits(&self, lacks: &str, done: impl Fn() -> bool) -> Result<(), Stuck> {
        let since = Instant::now();
        while !done() {
            if since.elapsed() > Duration::from_secs(10) {
                return Err(format!("the table has {lacks}"));
            }
            thread::sleep(Duration::from_millis(20));
        }
        Ok(())
    }

    /// Waits for such news of this member, and takes it.
    fn hears(&self, seat: Seat, what: &str, such: impl Fn(&News) -> bool) -> Result<(), Stuck> {
        self.waits(&format!("not heard that {seat:?} {what}"), || {
            let news = &mut self.heard().news;
            let found = news.iter().position(|(of, it)| *of == seat && such(it));
            found.map(|at| news.remove(at)).is_some()
        })
    }

    /// The members who play in this part.
    fn played(&self) -> &'static [(Seat, &'static str)] {
        match self.part {
            Part::Seats => &PLAYED[..1],
            Part::Stopped(_) => &PLAYED[1..],
            _ => &PLAYED,
        }
    }

    /// What is wrong with what this member was told when they looked.
    fn judge_what_was_told(&self, seat: Seat, told: &str) -> Vec<String> {
        let mut problems = Vec::new();
        for (of, pair) in DEALT {
            let shown = cards(pair).map(mark).join(" ");
            let any = cards(pair)
                .into_iter()
                .any(|card| told.contains(&mark(card)));
            if of == seat && !told.contains(&format!("Your cards: {shown}")) {
                problems.push(format!("{seat:?} was not told their own cards: {told}"));
            } else if of != seat && any {
                problems.push(format!("{seat:?} was told cards of {of:?}: {told}"));
            }
        }
        let asked = match (seat, self.returned) {
            (Seat::B, _) => "You can say something if you like.",
            (_, false) => "It is your turn.",
            (_, true) => "Come back to your seat first.",
        };
        if !told.contains(asked) {
            problems.push(format!("{seat:?} was not told {asked:?}: {told}"));
        }
        problems
    }
}

impl Table for Tonight {
    fn seats(&self) -> Vec<Handed> {
        let program = std::env::current_exe().expect("this program");
        let launches = self.handed.0.lock().unwrap();
        let handed = self.played().iter().map(|(_, name)| {
            let launch = &launches[&format!("{}-1", name.to_lowercase())];
            let command = |how: &str| {
                vec![
                    program.clone().into_os_string(),
                    OsString::from("launch"),
                    OsString::from(how),
                    launch.file().into_os_string(),
                ]
            };
            Handed {
                seat: launch.seat(&program),
                fresh: command("fresh"),
                continued: command("continued"),
            }
        });
        handed.collect()
    }

    /// The first member's answer has been taken, and then the owner says something.
    fn release(&mut self) -> Result<String, Stuck> {
        self.waits("no answer from Lucian", || !self.heard().answers.is_empty())?;
        let mut next = question(11, Seat::B, Asks::Speak);
        next.said.push(Said {
            number: 1,
            at: next.view.moment,
            by: Seat::A,
            to: To::Table,
            words: SAID.to_owned(),
            expression: None,
        });
        self.asks(&next);
        Ok(SAID.to_owned())
    }

    /// An evening of Poker's is never opened again. But a member whose client has ended is woken,
    /// and their session goes on at the table that is still there.
    fn reopen(&mut self) -> Result<Vec<String>, Stuck> {
        self.heard()
            .seats
            .wake(Seat::C, Wake::SameSession, Duration::ZERO);
        self.heard().seats.withdraw(Seat::C as u32);
        self.asks(&question(12, Seat::C, Asks::ComeBack));
        self.returned = true;
        Ok(Vec::new())
    }

    fn judge(&mut self, seat: usize, moment: Moment) -> Vec<String> {
        let (seat, name) = self.played()[seat];
        let right = match moment {
            Moment::Looked(told) => return self.judge_what_was_told(seat, told),
            // The decision is still open, and nobody has answered in their place.
            Moment::Stopped(_) => {
                let heard = self.heard();
                let news = heard.news.iter().any(|(of, _)| *of == seat);
                match heard.answers.is_empty() && !news {
                    true => Ok(()),
                    false => Err(format!("the table took more from {name} than it was given")),
                }
            }
            Moment::Ended => self.hears(seat, "has ended", |news| {
                matches!(news, News::Ended { session: 1 } | News::TurnedAway(_))
            }),
            _ => Ok(()),
        };
        right.err().into_iter().collect()
    }
}

impl Drop for Tonight {
    fn drop(&mut self) {
        self.closing.store(true, Ordering::SeqCst);
        if let Some(running) = self.running.take() {
            let _ = running.join();
        }
    }
}

// ---- The program ----

fn part(name: &str) -> Part {
    let parts = [
        Part::Seats,
        Part::Sitting,
        Part::Stopped(Stop::Limit),
        Part::Stopped(Stop::SignIn),
        Part::CloudTasks,
        Part::LeftAlone,
    ];
    let mut parts = parts.into_iter();
    let part = parts.find(|part| part.name() == name);
    part.unwrap_or_else(|| panic!("{name} is no part of the check"))
}

/// What one client is held to, and what came of it. Says whether it passed.
fn holds(check: &Check, client: Client, parts: &[Part], record: bool) -> bool {
    let found = match parts {
        [] => check.run(client),
        parts => check.parts(client, parts),
    };
    let name = client.name();
    for seen in found.seen {
        println!("{name}: {seen}");
    }
    for problem in &found.problems {
        eprintln!("{name} FAILS: {problem}");
    }
    println!("{name}: {} problems", found.problems.len());
    if !found.problems.is_empty() {
        return false;
    }
    if record && parts.is_empty() {
        let data = Folder::of_the_owner().expect("a home folder");
        let launcher = Launcher {
            game: GAME,
            machine: Machine::this(data.path()),
        };
        match launcher.record_check(client, SystemTime::now()) {
            Ok(checked) => println!("{name}: recorded for version {}", checked.version),
            Err(why) => {
                eprintln!("{name}: it could not be recorded: {why:?}");
                return false;
            }
        }
    }
    true
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["launch", "fresh", file] => {
            let data = Folder::of_the_owner().expect("a home folder");
            let program = std::env::current_exe().expect("this program");
            Some(live_seats::launch(
                Path::new(file),
                Start::Fresh,
                &program,
                data.path(),
            ))
        }
        ["launch", "continued", file] => {
            let data = Folder::of_the_owner().expect("a home folder");
            let program = std::env::current_exe().expect("this program");
            Some(live_seats::launch(
                Path::new(file),
                Start::Continued,
                &program,
                data.path(),
            ))
        }
        ["seat", file] => Some(live_seats::serve(Path::new(file))),
        _ => None,
    };
    if let Some(done) = done {
        return done.map_or_else(
            |why| {
                eprintln!("{why}");
                ExitCode::FAILURE
            },
            |()| ExitCode::SUCCESS,
        );
    }
    let record = words.contains(&"--record");
    let mut asked: Vec<(Client, Vec<Part>)> = Vec::new();
    // Cargo's own options, such as `-q`, are none of the check's.
    for word in words.iter().filter(|word| !word.starts_with('-')) {
        match (Client::named(word), asked.last_mut()) {
            (Some(client), _) => asked.push((client, Vec::new())),
            (None, Some((_, parts))) => parts.push(part(word)),
            (None, None) => panic!("name a client first: claude or codex"),
        }
    }
    if asked.is_empty() {
        println!("clients: skipped. Name an installed client to check it: claude, codex.");
        return ExitCode::SUCCESS;
    }
    let kept = Path::new(env!("CARGO_TARGET_TMPDIR")).join("client-check");
    let check = Check {
        game: &GAME,
        data: DATA,
        marker: MARKER,
        look: Call {
            tool: "wait_for_question",
            arguments: json!({}),
        },
        wait: Call {
            tool: "answer",
            arguments: json!({"question": Seat::B as u32, "action": "speak"}),
        },
        table: &|owner, client, part| Ok(Box::new(Tonight::open(owner, client, part)?)),
        kept: &kept,
    };
    let passed = thread::scope(|scope| {
        let check = &check;
        let held = asked
            .iter()
            .map(|(client, parts)| scope.spawn(move || holds(check, *client, parts, record)));
        let held: Vec<_> = held.collect();
        let passed = held.into_iter().map(|it| it.join().expect("a check"));
        !passed.collect::<Vec<_>>().contains(&false)
    });
    match passed {
        true => ExitCode::SUCCESS,
        false => ExitCode::FAILURE,
    }
}
