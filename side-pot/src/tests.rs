//! Issue #99: the owner's evening in the window, which nothing draws, with stand-ins for the clients.
//! The stand-ins call the table as the real clients' tool servers do.

#[path = "../../live-seats/tests/seats/stand_ins.rs"]
#[allow(dead_code)]
mod stand_ins;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use live_seats::Launch;
use poker_files::Folder;
use poker_unfolded::Seat;
use poker_window::undrawn::Undrawn;
use running_evening::{Answer, Bell, News, Question, Refused, Seats, Sent, TurnedAway, Wake};
use tempfile::TempDir;

use self::stand_ins::{StandIns, calls};
use super::*;

/// Longer than anything of these tests takes. It is only waited for when a test fails.
const NEVER: Duration = Duration::from_secs(10);

// ---- The owner at their window ----

struct Owner {
    window: Undrawn,
    clients: StandIns,
    rung: mpsc::Receiver<()>,
    awaited: Arc<Mutex<Awaited>>,
    place: TempDir,
}

/// What will be heard of the stand-ins without any time passing at the table.
#[derive(Default)]
struct Awaited {
    /// The open questions, and who is to answer.
    answers: BTreeMap<u32, Seat>,
    /// Whoever was called or is being woken.
    news: BTreeSet<Seat>,
}

/// The seats of the program, and a note of what is awaited of them.
struct Watched {
    seats: Box<dyn Seats + Send + Sync>,
    awaited: Arc<Mutex<Awaited>>,
}

impl Seats for Watched {
    fn call(&mut self, seat: Seat, now: Duration) {
        self.awaited.lock().unwrap().news.insert(seat);
        self.seats.call(seat, now);
    }

    fn wake(&mut self, seat: Seat, how: Wake, now: Duration) {
        self.awaited.lock().unwrap().news.insert(seat);
        self.seats.wake(seat, how, now);
    }

    fn stop_waking(&mut self, seat: Seat) {
        self.awaited.lock().unwrap().news.remove(&seat);
        self.seats.stop_waking(seat);
    }

    fn news(&mut self, now: Duration) -> Vec<(Seat, News)> {
        let news = self.seats.news(now);
        let mut awaited = self.awaited.lock().unwrap();
        for (seat, what) in &news {
            match what {
                News::Ended { .. } => awaited.answers.retain(|_, of| of != seat),
                _ => drop(awaited.news.remove(seat)),
            }
        }
        drop(awaited);
        news
    }

    fn ask(&mut self, question: &Question, now: Duration) {
        let mut awaited = self.awaited.lock().unwrap();
        awaited.answers.insert(question.number, question.seat);
        drop(awaited);
        self.seats.ask(question, now);
    }

    fn withdraw(&mut self, question: u32) {
        self.awaited.lock().unwrap().answers.remove(&question);
        self.seats.withdraw(question);
    }

    fn answers(&mut self, now: Duration) -> Vec<Answer> {
        let answers = self.seats.answers(now);
        let mut awaited = self.awaited.lock().unwrap();
        for answer in &answers {
            awaited.answers.remove(&answer.question);
        }
        drop(awaited);
        answers
    }

    fn refuse(&mut self, answer: &Answer, why: Refused, now: Duration) {
        self.seats.refuse(answer, why, now);
    }

    fn next_answer(&self) -> Option<Duration> {
        self.seats.next_answer()
    }

    fn goes_home(&mut self, seat: Seat) {
        self.seats.goes_home(seat);
    }

    fn rings(&mut self, bell: Bell) {
        self.seats.rings(bell);
    }

    fn sent(&mut self) -> Vec<Sent> {
        self.seats.sent()
    }
}

/// Opens the owner's program in its hall. `refused` are the clients that may not play, and why.
fn opens(refused: &[(&'static str, TurnedAway)]) -> Owner {
    let place = tempfile::tempdir().expect("a folder");
    let (rings, rung) = mpsc::channel();
    let clients = StandIns::new(calls, rings.clone());
    clients.seen.lock().unwrap().refused = refused.iter().cloned().collect();
    let awaited: Arc<Mutex<Awaited>> = Arc::default();
    let mut tonight = tonight(Folder::at(place.path()), Arc::new(clients.clone()));
    tonight.seats = Box::new(Watched {
        seats: tonight.seats,
        awaited: Arc::clone(&awaited),
    });
    // The owner's evening is shuffled afresh. These are the same each time.
    let mut seeds = (1..).map(Seed::recorded);
    tonight.seeds = Box::new(move || seeds.next());
    let mut window = Undrawn::in_the_hall(tonight);
    let rings = Mutex::new(rings);
    window.rings(Arc::new(move || {
        let _ = rings.lock().unwrap().send(());
    }));
    Owner {
        window,
        clients,
        rung,
        awaited,
        place,
    }
}

impl Owner {
    fn says(&mut self, words: &str) -> bool {
        self.window.words().iter().any(|it| it.contains(words))
    }

    fn says_each(&mut self, all: &[&str]) {
        for one in all {
            let there = self.says(one);
            assert!(there, "no {one:?} in {:#?}", self.window.words());
        }
    }

    /// Waits for what is awaited of the stand-ins. While there is nothing, the table's time passes.
    fn waits(&mut self) {
        let awaited = self.awaited.lock().unwrap();
        let nothing = awaited.answers.is_empty() && awaited.news.is_empty();
        drop(awaited);
        if nothing {
            self.window.until_due();
        } else {
            let rung = self.rung.recv_timeout(NEVER);
            rung.expect("something is heard of the members");
            self.window.later(Duration::ZERO);
        }
    }

    fn waits_until_it_says(&mut self, words: &str) {
        while !self.says(words) {
            self.waits();
        }
    }

    /// Plays on like somebody who checks, calls and stays, until this holds.
    fn plays_until(&mut self, done: impl Fn(&mut Self) -> bool) {
        for _ in 0..2_000 {
            if done(self) {
                return;
            }
            let offered = self.window.offered();
            let goes_on = ["next", "check", "call", "continue", "buy in", "deal"];
            match goes_on.iter().find(|it| offered.contains(it)) {
                Some(control) => self.window.click(control),
                None => self.waits(),
            }
        }
        panic!("it never came: {:#?}", self.window.words());
    }

    /// Writes their name, and sits down once everybody is here.
    fn sits_down(&mut self) {
        self.waits_until_it_says("Everybody is here");
        self.window.fill("your name", "Robin");
        self.window.click("sit down");
    }

    fn started(&self) -> Vec<Launch> {
        self.clients.seen.lock().unwrap().started.clone()
    }

    /// The two files of the evening's record: the one to read, and the full one.
    fn record(&self) -> [String; 2] {
        let mut evenings = fs::read_dir(self.place.path().join("evenings")).expect("a record");
        let evening = evenings.next().expect("an evening").expect("it").path();
        ["evening.txt", "evening-with-every-card.txt"]
            .map(|name| fs::read_to_string(evening.join(name)).expect("the record"))
    }
}

/// "Lucian sits at the owner's left on Claude Code, Hedvig across on Codex and Casimir at the right
/// on Claude Code. [...] their page says who plays them."
#[test]
fn each_page_says_who_sits_where_and_who_plays_them() {
    let mut owner = opens(&[]);
    owner.waits_until_it_says("Everybody is here");
    let claude = "Played by Claude Opus 5.6, in Claude Code.";
    let gpt = "Played by GPT-6.2 Sol, in Codex.";
    for (page, name, place, played_by) in [
        ("first page", "Lucian", "Sits at your left.", claude),
        ("second page", "Hedvig", "Sits across from you.", gpt),
        ("third page", "Casimir", "Sits at your right.", claude),
    ] {
        owner.window.click(page);
        owner.says_each(&[
            name,
            place,
            played_by,
            "email address of your Anthropic account",
        ]);
        assert!(owner.window.on_show("portrait"), "{page}");
    }
    // Claude Code waits in its window. Codex cannot, so it starts when the owner sits down.
    let started = owner.started().into_iter().map(|it| it.client().name());
    assert_eq!(started.collect::<Vec<_>>(), ["claude", "claude"]);
    assert!(owner.clients.seen.lock().unwrap().told.is_empty());
}

/// The owner plays two hands and leaves after the third. Everybody is themselves, on the same client from
/// the first question to the last, and the record says who that was and what they were sent.
#[test]
fn the_owner_plays_an_evening_with_the_three() {
    let mut owner = opens(&[]);
    owner.sits_down();
    owner.plays_until(|owner| owner.says("Hand 3"));
    let started = owner.started();
    assert_eq!(started.len(), 3, "a member keeps their client all evening");
    for (member, (_, client)) in AT_THE_FIRST_TABLE.iter().zip(PLAYED) {
        let window = format!("{}-1", member.name.to_lowercase());
        let launch = started.iter().find(|it| it.window == window);
        let launch = launch.expect("their own client");
        assert_eq!(launch.client(), client);
        // Without the words themselves, which would show the spoilers.
        assert!(launch.instructions.contains(member.brief().trim()));
        for other in AT_THE_FIRST_TABLE
            .iter()
            .filter(|it| it.name != member.name)
        {
            assert!(!launch.instructions.contains(other.brief().trim()));
        }
        assert!(!owner.clients.told(&window).is_empty());
    }
    // In the middle of a hand this means after it.
    owner.window.click("leave");
    owner.plays_until(|owner| owner.says("everyone\u{2019}s totals"));
    let windows = started.iter().map(|it| it.window.clone());
    let windows: BTreeSet<String> = windows.collect();
    while owner.clients.seen.lock().unwrap().closed != windows {
        owner.rung.recv_timeout(NEVER).expect("the clients close");
    }
    let [to_read, full] = owner.record();
    for played in [
        "Seat B: Lucian. Played by Claude Opus 5.6, in Claude Code.\n",
        "Seat C: Hedvig. Played by GPT-6.2 Sol, in Codex.\n",
        "Seat D: Casimir. Played by Claude Opus 5.6, in Claude Code.\n",
    ] {
        assert!(to_read.contains(played), "{played}");
    }
    let sent = "You are Hedvig, a member of The Side Pot";
    assert!(full.contains(sent) && !to_read.contains(sent));
}

/// "Why somebody can't come is said in plain words with what to do about it [...]. 'Call again'
/// makes one more attempt."
#[test]
fn whoever_cannot_come_is_called_again_from_their_page() {
    let why = TurnedAway {
        why: "Codex is not signed in for the club.".to_owned(),
        remedy: "Sign it in, and call again.".to_owned(),
    };
    let mut owner = opens(&[("codex", why.clone())]);
    owner.waits_until_it_says("CAN\u{2019}T COME");
    owner.window.click("second page");
    owner.says_each(&[&why.why, &why.remedy]);
    owner.window.click("call again");
    while !owner.awaited.lock().unwrap().news.is_empty() {
        owner.waits();
    }
    owner.says_each(&[&why.why]);
    owner.clients.seen.lock().unwrap().refused.clear();
    owner.window.click("call again");
    owner.waits_until_it_says("Everybody is here");
}

/// "The first press continues the member's own session where the client can. The next starts a fresh
/// one, which gets the right person's brief".
#[test]
fn whoever_dozes_off_is_woken_by_a_second_press_with_a_fresh_session() {
    let mut owner = opens(&[]);
    owner.sits_down();
    owner.plays_until(|owner| owner.window.offered().contains(&"check"));
    let gone = "casimir-1".to_owned();
    owner.clients.seen.lock().unwrap().gone.insert(gone.clone());
    owner.clients.crash(&gone);
    owner.plays_until(|owner| owner.window.offered().contains(&"wake"));
    owner.window.click("wake");
    owner.plays_until(|owner| owner.says("It would not start again."));
    owner.window.click("wake");
    owner.plays_until(|owner| !owner.clients.told("casimir-2").is_empty());
    let started = owner.started();
    let fresh = started.iter().find(|it| it.window == "casimir-2");
    let brief = AT_THE_FIRST_TABLE[2].brief();
    assert!(
        fresh
            .expect("a fresh client")
            .instructions
            .contains(brief.trim())
    );
    owner.plays_until(|owner| owner.says("Hand 2"));
}
