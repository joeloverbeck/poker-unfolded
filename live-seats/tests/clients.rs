//! Each pinned client with Poker's own launch profile, launching program, tool server and table,
//! against a model that is a fake. `unfolded-client-check` runs it and says what it holds a client
//! to. It uses no sign-in of the owner's and no allowance, and takes about two minutes.
//!
//! ```sh
//! cargo test -p live-seats --test clients -- check claude codex --record
//! ```
//!
//! With `--record`, a client that passed every part may play on this computer from then on. Without
//! `check` as its first word, or with `check` alone, it skips. After `check` and a client's name,
//! the names of parts hold it to those alone (`--record` with a named part is refused).
//!
//! This program is also what launches a client (`launch`) and serves its session's tools (`seat`), as
//! Poker's own program does it.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use live_seats::{
    Client, Clients, GAME, Launch, LiveSeats, MARKER, Member, Rooms, Running, Start, Stopped,
    WentOn,
};
use poker_files::Folder;
use poker_unfolded::{Card, Evening, Seat, StagedDeal, StagedTable};
use poker_words::mark;
use running_evening::{
    Answer, Asks, Expression, Expressions, Introduction, LONGEST_INTRODUCTION, News, Question,
    Said, Seats, To, TurnedAway, Wake, Who,
};
use serde_json::json;
use unfolded_client_check::{Call, Check, Handed, Moment, Owner, Part, Stuck, Table};
use unfolded_client_launch::{Launcher, Machine, admission_path, started};
use unfolded_client_terminals::{Terminals, Window};

/// Where the club's data is, from the owner's home.
const DATA: &str = ".local/share/poker-unfolded";

/// What the owner says while the first member waits.
const SAID: &str = "Good evening, Lucian.";

/// The two members whom this client plays here. The first can say something, and the second decides.
const PLAYED: [(Seat, &str); 2] = [(Seat::B, "Lucian"), (Seat::C, "Hedvig")];

/// A third member whose place is taken back before their client launches, to check that an unwanted
/// start sends the fake model no request.
const TAKEN_BACK: (Seat, &str) = (Seat::D, "Casimir");

/// How many words the sessions here are told of the others with their first question: as many as a
/// session may be given of its character in all, so more than any real one gets with a question.
const TOLD_OF_THE_OTHERS: usize = 2_061;

/// What this member is told of these others. It has as many lines as the real parts have, or more.
fn company(seat: Seat, others: &[Seat]) -> String {
    let words = format!("Whoever sits at {seat:?} has known {others:?} for years and");
    let mut words = words.split(' ').map(str::to_owned).collect::<Vec<_>>();
    let more = words.len()..TOLD_OF_THE_OTHERS;
    words.extend(more.map(|number| format!("remembers{number}")));
    let lines = words.chunks(30).map(|line| line.join(" "));
    lines.collect::<Vec<_>>().join("\n\n")
}

/// The four of the table, each with the longest introduction that there can be.
fn introductions() -> BTreeMap<Seat, Introduction> {
    let seats = [Seat::A, Seat::B, Seat::C, Seat::D].into_iter();
    let introduced = seats.zip(["Ada", "Lucian", "Hedvig", "Casimir"]);
    let introduced = introduced.map(|(seat, name)| {
        let words = format!("{name} says good evening. ").repeat(30);
        let words: String = words.chars().take(LONGEST_INTRODUCTION).collect();
        (seat, Introduction::new(name, words.trim()).expect("words"))
    });
    introduced.collect()
}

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
        looked: Vec::new(),
        faces: BTreeMap::new(),
        awaited: [].into(),
        going_home: [].into(),
        introductions: BTreeMap::new(),
        recalls: None,
        invitation: None,
        wears: Expression::AtEase,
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
    fn begin(&self, _: Stopped) -> Result<bool, TurnedAway> {
        Ok(true)
    }

    fn go_on(&self, _: Stopped) -> Result<WentOn, TurnedAway> {
        Ok(WentOn::Stopped)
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
    /// The stand-in owner's environment for launching an unwanted start against the same fake
    /// model.
    env: Vec<(String, String)>,
    /// Whether an unwanted continued start has been checked while `second-again` is open.
    checked_continued: bool,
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
            faces: Expressions::default(),
        };
        let mut members: BTreeMap<Seat, Member> =
            PLAYED.map(|(seat, name)| (seat, member(name))).into();
        if part == Part::Sitting {
            members.insert(TAKEN_BACK.0, member(TAKEN_BACK.1));
        }
        let clients = Arc::new(handed.clone());
        let members = members.into_iter().map(|(seat, it)| (seat, vec![it]));
        let company = |(seat, _): Who, others: &[Who]| {
            let others: Vec<Seat> = others.iter().map(|(seat, _)| *seat).collect();
            company(seat, &others)
        };
        let seats = LiveSeats::new(rooms, members.collect(), Arc::new(company), clients);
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
            env: owner.env(),
            checked_continued: false,
        };
        for (seat, name) in PLAYED {
            tonight.prepare_seat(seat, name)?;
        }
        if part == Part::Sitting {
            tonight.prepare_seat(TAKEN_BACK.0, TAKEN_BACK.1)?;
            tonight.heard().seats.goes_home(TAKEN_BACK.0);
        }
        Ok(tonight)
    }

    fn prepare_seat(&self, seat: Seat, name: &str) -> Result<(), Stuck> {
        self.heard().seats.call(seat, 0, Duration::ZERO);
        self.hears(seat, "is here", |news| *news == News::Here)?;
        let asks = match seat {
            Seat::C => {
                let decision = hand().view(seat).and_then(|view| view.decision);
                Asks::Decide(decision.expect("Hedvig decides first").moment)
            }
            _ => Asks::Speak,
        };
        let number = seat as u32;
        self.asks(&Question {
            introductions: introductions(),
            ..question(number, seat, asks)
        });
        let window = format!("{}-1", name.to_lowercase());
        self.waits(&format!("no session for {name}"), || {
            self.handed.0.lock().unwrap().contains_key(&window)
        })
    }

    /// Runs `live_seats::launch` inside the check's own environment and fake-model setup for a
    /// session whose place was already taken back, and checks that it prepares the session, exits
    /// without recording a started client, and leaves no owner news. Because this runs while an
    /// active seat of `Part::Sitting` is open, any client launch or request to the fake model also
    /// fails `unfolded-client-check`'s own client-count and turn-count checks without touching any
    /// private files of the check harness.
    fn check_unwanted(
        &self,
        tag: &str,
        seat: Seat,
        window: &str,
        start: Start,
    ) -> Result<(), Stuck> {
        let launch = self
            .handed
            .0
            .lock()
            .unwrap()
            .get(window)
            .cloned()
            .ok_or_else(|| format!("{tag}: no launch for {window}"))?;
        let started_before = started(&launch.folder)
            .map_err(|why| format!("{tag}: cannot read started record: {why:?}"))?;
        let _ = fs::remove_file(admission_path(&launch.folder));

        let program = std::env::current_exe().expect("this program");
        let mut command: Vec<OsString> = vec!["env".into(), "-i".into()];
        for (key, value) in &self.env {
            command.push(format!("{key}={value}").into());
        }
        command.extend(launch.command(&program, start));

        let terminals = Terminals::of(&launch.terminals);
        struct EndTerminals(Terminals);
        impl Drop for EndTerminals {
            fn drop(&mut self) {
                self.0.end();
            }
        }
        let _end = EndTerminals(terminals.clone());
        let _arriving = terminals
            .open(&Window {
                seat: &launch.window,
                client: launch.client(),
                start,
                folder: &launch.folder,
                launcher: &command,
                marker: MARKER,
            })
            .map_err(|error| format!("{tag}: no window: {error}"))?;

        let deadline = Instant::now() + Duration::from_secs(30);
        while terminals.is_open(&launch.window) {
            if Instant::now() >= deadline {
                let _ = terminals.close(std::slice::from_ref(&launch.window));
                return Err(format!("{tag}: unwanted start did not exit in time"));
            }
            thread::sleep(Duration::from_millis(50));
        }

        if !admission_path(&launch.folder).exists() {
            return Err(format!(
                "{tag}: launcher did not prepare the session before asking wanted"
            ));
        }
        let started_after = started(&launch.folder)
            .map_err(|why| format!("{tag}: cannot read started record after: {why:?}"))?;
        if started_after != started_before {
            return Err(format!(
                "{tag}: unwanted launch changed the seat's started record"
            ));
        }
        if self.heard().news.iter().any(|(of, _)| *of == seat) {
            return Err(format!("{tag}: unwanted start produced news for the owner"));
        }
        Ok(())
    }

    /// Runs the unwanted continued-start check once, while `second-again` is open so any stray
    /// client launch or fake-model request is caught by `unfolded-client-check`.
    fn check_unwanted_continued(&mut self, seat: Seat) -> Option<String> {
        if self.part != Part::Sitting || !self.returned || seat != Seat::C || self.checked_continued
        {
            return None;
        }
        self.checked_continued = true;
        self.heard().seats.goes_home(Seat::B);
        self.check_unwanted("unwanted-continued", Seat::B, "lucian-1", Start::Continued)
            .err()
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
        // The first question reaches the model whole, however long it is.
        if !(self.returned && seat == Seat::C) {
            problems.extend(self.judge_the_company(seat, told));
        }
        problems
    }

    /// Whether this member was told all that comes with a first question.
    fn judge_the_company(&self, seat: Seat, told: &str) -> Option<String> {
        let there = PLAYED.into_iter();
        let there = there.chain((self.part == Part::Sitting).then_some(TAKEN_BACK));
        let there = there.map(|(it, _)| it);
        let others: Vec<Seat> = there.filter(|it| *it != seat).collect();
        let introductions = introductions();
        let introductions = introductions.values().map(|it| it.words().to_owned());
        let lines = company(seat, &others);
        let lines = lines.split("\n\n").map(str::to_owned);
        let mut lacks = introductions.chain(lines).filter(|it| !told.contains(it));
        let first = lacks.next()?;
        let more = lacks.count();
        Some(format!(
            "{seat:?} was not told {first:?} and {more} lines more"
        ))
    }
}

impl Table for Tonight {
    fn seats(&self) -> Vec<Handed> {
        let program = std::env::current_exe().expect("this program");
        let launches = self.handed.0.lock().unwrap();
        let handed = self.played().iter().map(|(_, name)| {
            let launch = &launches[&format!("{}-1", name.to_lowercase())];
            Handed {
                seat: launch.seat(&program),
                fresh: launch.command(&program, Start::Fresh).into(),
                continued: launch.command(&program, Start::Continued).into(),
            }
        });
        handed.collect()
    }

    /// The first member's answer has been taken, and then the owner says something.
    fn release(&mut self) -> Result<String, Stuck> {
        self.waits("no answer from Lucian", || !self.heard().answers.is_empty())?;
        self.check_unwanted("unwanted-fresh", TAKEN_BACK.0, "casimir-1", Start::Fresh)?;
        let mut next = question(11, Seat::B, Asks::Speak);
        next.said.push(Said {
            number: 1,
            at: next.view.moment,
            with_action: false,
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
            Moment::Looked(told) => {
                let mut problems = self.judge_what_was_told(seat, told);
                problems.extend(self.check_unwanted_continued(seat));
                return problems;
            }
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

fn record(client: Client) -> Result<String, String> {
    let data =
        Folder::of_the_owner().ok_or_else(|| "cannot find the owner's home folder".to_owned())?;
    let launcher = Launcher {
        game: GAME,
        machine: Machine::this(data.path()),
    };
    let checked = launcher
        .record_check(client, SystemTime::now())
        .map_err(|why| {
            let turned = live_seats::why::not_kept(&why, client, "the-side-pot");
            format!("{} {}", turned.why, turned.remedy)
        })?;
    Ok(format!("recorded for version {}", checked.version))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["launch", how, file] => Launch::start_named(how).map(|start| {
            let data = Folder::of_the_owner().expect("a home folder");
            let program = std::env::current_exe().expect("this program");
            live_seats::launch(Path::new(file), start, &program, data.path())
        }),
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
    check.command(&words, record).into()
}
