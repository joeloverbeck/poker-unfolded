//! The owner's evening in the window, which nothing draws, with stand-ins for the clients. The
//! stand-ins call the table as the real clients' tool servers do. No test shows a part of a brief when
//! it fails, because the owner has chosen not to read the spoilers.
//!
//! `hall` has what happens before the owner sits down, `evening` what comes after, and `draw` who
//! comes and what is noted of it. `whole` has the first end-to-end checks of the specs.

mod draw;
mod evening;
mod evenings;
mod hall;
mod portraits;
mod whole;

#[path = "../../live-seats/tests/seats/stand_ins.rs"]
#[allow(dead_code)]
mod stand_ins;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::sync::{Arc, LazyLock, Mutex, mpsc};
use std::time::Duration;

use live_seats::Launch;
use poker_files::Folder;
use poker_members::Matter;
use poker_unfolded::Seat;
use poker_window::Lineup;
use poker_window::undrawn::Undrawn;
use running_evening::{
    Answer, Bell, Expression, News, Question, Refused, Seats, Sent, TurnedAway, Wake,
};
use tempfile::TempDir;

use self::stand_ins::{StandIns, calls};
use super::*;

/// Longer than anything of these tests takes. It is only waited for when a test fails.
const NEVER: Duration = Duration::from_secs(10);

/// The three of a lineup by their names, clockwise from the owner's left.
type Names = [&'static str; 3];

/// All the lineups, including the first evening's three at the head of the list.
static LINEUPS: LazyLock<Vec<Names>> = LazyLock::new(|| {
    let [left, across, right] = CLUB.seats;
    let mut lineups = Vec::new();
    for b in across {
        for c in right {
            for a in left {
                lineups.push([a.name, b.name, c.name]);
            }
        }
    }
    lineups
});

/// Where these stand among those who take their seats.
fn places(names: Names) -> Lineup {
    [0, 1, 2].map(|at| {
        let mut there = CLUB.seats[at].iter();
        there.position(|it| it.name == names[at]).expect("a member")
    })
}

fn everybody() -> impl Iterator<Item = &'static Character> {
    CLUB.seats.into_iter().flatten()
}

/// How often each lineup comes in this club, including those that never do.
fn how_often(club: &TempDir, chances: u64) -> BTreeMap<Names, u32> {
    let mut often: BTreeMap<_, _> = LINEUPS.iter().map(|&names| (names, 0)).collect();
    for chance in 1..=chances {
        let drawn = Draw::new(Folder::at(club.path()), CLUB, chance)
            .draws_lineup()
            .0;
        let names = who_comes(CLUB, drawn).map(|it| it.name);
        *often.get_mut(&names).expect("a lineup") += 1;
    }
    often
}

fn member_called(name: &str) -> &'static Character {
    everybody().find(|it| it.name == name).expect("a member")
}

/// The six quiet faces of spec #275, in words.
const QUIET_FACES: [&str; 6] = [
    "a faint smile",
    "touched",
    "downcast",
    "daring",
    "impressed",
    "curious",
];

/// Those among them that this member has: all six or none. The members' own tests say who has them.
fn quiet_faces(name: &str) -> &'static [&'static str] {
    let mut theirs = member_called(name).portraits.others();
    match theirs.any(|(it, _)| it == Expression::Curious) {
        true => &QUIET_FACES,
        false => &[],
    }
}

/// The window of the first session that plays this member.
fn window_of(name: &str) -> String {
    format!("{}-1", name.to_lowercase())
}

// ---- The owner at their window ----

struct Owner {
    members: Club,
    window: Undrawn,
    clients: StandIns,
    rung: mpsc::Receiver<()>,
    awaited: Arc<Mutex<Awaited>>,
    place: Arc<TempDir>,
}

/// What will be heard of the stand-ins without any time passing at the table.
#[derive(Default)]
struct Awaited {
    /// The open questions, and who is to answer.
    answers: BTreeMap<u32, Seat>,
    /// Whoever was called or is being woken.
    news: BTreeSet<Seat>,
    /// Whoever is late: the table hears nothing of them until they are not any more.
    late: BTreeSet<Seat>,
    /// What there will be to hear of them then.
    kept: Vec<(Seat, News)>,
}

/// The seats of the program, and a note of what is awaited of them.
struct Watched {
    seats: Box<dyn Seats + Send + Sync>,
    awaited: Arc<Mutex<Awaited>>,
}

impl Seats for Watched {
    fn call(&mut self, seat: Seat, member: usize, now: Duration) {
        self.awaited.lock().unwrap().news.insert(seat);
        self.seats.call(seat, member, now);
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
        let heard = std::mem::take(&mut awaited.kept).into_iter().chain(news);
        let (kept, news): (Vec<_>, Vec<_>) = heard.partition(|(of, _)| awaited.late.contains(of));
        awaited.kept = kept;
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

/// Where the club keeps its files, with nothing in it yet.
fn a_club() -> Arc<TempDir> {
    Arc::new(tempfile::tempdir().expect("a folder"))
}

/// How the owner's program is opened.
struct Opening<'a> {
    /// The club that it opens. There may have been evenings in it before.
    club: &'a Arc<TempDir>,
    /// Says how the draws fall.
    chance: u64,
    /// The clients that may not play, and why.
    refused: BTreeMap<&'static str, TurnedAway>,
    /// Whoever comes late.
    late: BTreeSet<Seat>,
    /// The number of the first deck. The others follow it.
    decks: u64,
}

/// The program as the owner opens it, for an evening that this number draws.
fn an_evening(club: &Arc<TempDir>, chance: u64) -> Opening<'_> {
    Opening {
        club,
        chance,
        refused: BTreeMap::new(),
        late: BTreeSet::new(),
        decks: 2,
    }
}

/// A number that draws this lineup in this club.
fn chance_of(club: &TempDir, names: Names) -> u64 {
    let draws = |chance: &u64| {
        let draw = Draw::new(Folder::at(club.path()), CLUB, *chance);
        draw.draws_lineup().0 == places(names)
    };
    (1..200).find(draws).expect("it can come")
}

/// A club whose last evening was with these.
fn a_club_after(names: Names) -> Arc<TempDir> {
    let club = a_club();
    let [left, across, right] = names;
    let note = format!("Last evening: {left}, {across} and {right}\n");
    let kept = Folder::at(club.path()).keep_last_evening_note(&note);
    kept.expect("a note");
    club
}

/// Opens the program on an evening for which the club has drawn these.
fn opens_for(names: Names) -> Owner {
    let last = LINEUPS.iter().copied().find(|it| *it != names);
    let club = a_club_after(last.expect("another lineup"));
    let chance = chance_of(&club, names);
    opens(an_evening(&club, chance))
}

fn opens(how: Opening) -> Owner {
    opens_with(how, CLUB)
}

fn opens_with(how: Opening, members: Club) -> Owner {
    let (rings, rung) = mpsc::channel();
    let clients = StandIns::new(calls, rings.clone());
    clients.seen.lock().unwrap().refused = how.refused;
    let awaited = Arc::new(Mutex::new(Awaited {
        late: how.late,
        ..Awaited::default()
    }));
    let folder = Folder::at(how.club.path());
    let mut tonight = tonight(folder, Arc::new(clients.clone()), members, how.chance);
    tonight.seats = Box::new(Watched {
        seats: tonight.seats,
        awaited: Arc::clone(&awaited),
    });
    // The owner's evening is shuffled afresh. These are the same each time, the first button too.
    let mut seeds = std::iter::once(1).chain(how.decks..).map(Seed::recorded);
    tonight.seeds = Box::new(move || seeds.next());
    let mut window = Undrawn::in_the_hall(tonight);
    let rings = Mutex::new(rings);
    window.rings(Arc::new(move || {
        let _ = rings.lock().unwrap().send(());
    }));
    Owner {
        members,
        window,
        clients,
        rung,
        awaited,
        place: Arc::clone(how.club),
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

    /// Who comes tonight, by the gold lines on the wall.
    fn who_comes(&mut self) -> Names {
        let lined = self.window.comes_tonight();
        assert_eq!(lined.len(), 3, "one for each seat: {lined:?}");
        [0, 1, 2].map(|at| {
            let under = self.window.under_frame(lined[at]);
            self.members.seats[at]
                .iter()
                .find(|it| it.name == under[0])
                .expect("a member at this seat")
                .name
        })
    }

    /// Opens the page of this member, as a press on their portrait does.
    fn reads_about(&mut self, name: &str) {
        let rows = ["left", "across", "right"]
            .into_iter()
            .zip(self.members.seats);
        let places = rows.flat_map(|(row, there)| {
            (1..=there.len().min(poker_window::PLACES)).map(move |place| format!("{row} {place}"))
        });
        for place in places {
            if self.window.under_frame(&place)[0] == name {
                self.window.click(&place);
                return;
            }
        }
        panic!("no portrait of {name}");
    }

    /// Has this member come to their seat tonight instead of whoever would have.
    fn asks(&mut self, name: &str) {
        self.reads_about(name);
        self.window.click("ask tonight");
    }

    /// Whoever was late comes now.
    fn comes(&mut self, late: Seat) {
        self.awaited.lock().unwrap().late.remove(&late);
        self.window.later(Duration::ZERO);
    }

    /// Whether something will be heard of the stand-ins without any time passing.
    fn is_awaiting(&self) -> bool {
        let awaited = self.awaited.lock().unwrap();
        !awaited.answers.is_empty() || !awaited.news.is_subset(&awaited.late)
    }

    /// Waits for what is awaited of the stand-ins. While there is nothing, the table's time passes.
    fn waits(&mut self) {
        if self.is_awaiting() {
            let rung = self.rung.recv_timeout(NEVER);
            rung.expect("something is heard of the members");
            self.window.later(Duration::ZERO);
        } else {
            self.window.until_due();
        }
    }

    fn waits_until_it_says(&mut self, words: &str) {
        while !self.says(words) {
            self.waits();
        }
    }

    /// Plays on like somebody who checks, calls and stays, until this holds.
    fn plays_until(&mut self, done: impl Fn(&mut Self) -> bool) {
        self.plays_with(&["check", "call"], done);
    }

    /// The same for somebody who does the first of these that they may.
    fn plays_with(&mut self, acts: &[&str], done: impl Fn(&mut Self) -> bool) {
        for _ in 0..2_000 {
            if done(self) {
                return;
            }
            let offered = self.window.offered();
            let goes_on = ["next", "continue", "buy in", "deal"];
            let goes_on = [&goes_on[..1], acts, &goes_on[1..]].concat();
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

    /// Every client that was started for this member, the first one first.
    fn clients_of(&self, name: &str) -> Vec<Launch> {
        let theirs = format!("{}-", name.to_lowercase());
        let mut started = self.started();
        started.retain(|it| it.window.starts_with(&theirs));
        started
    }

    /// Everything that the sessions of this member were told, the brief first.
    fn sent_to(&self, name: &str) -> Vec<String> {
        let started = self.clients_of(name);
        let seen = self.clients.seen.lock().unwrap();
        let briefs = started.iter().map(|it| it.instructions.clone());
        let told = seen.told.iter();
        let told = told.filter(|(of, _)| started.iter().any(|it| it.window == *of));
        briefs.chain(told.map(|(_, words)| words.clone())).collect()
    }

    /// The matter these two heard about, if they have a shared past.
    fn matter_of(&self, one: &str, other: &str) -> Option<Matter> {
        let matters = CLUB.past(one, other)?.matters();
        let told = |it: &Matter| {
            let seen = self.clients.seen.lock().unwrap();
            seen.told
                .iter()
                .any(|(_, words)| words.contains(it.happened()))
        };
        let mut heard = matters.into_iter().filter(told);
        let matter = heard.next().expect("a matter for a shared past");
        assert!(
            heard.next().is_none(),
            "{one} and {other} heard more than one matter"
        );
        Some(matter)
    }

    /// One matter per shared past, once they have been told.
    fn matters(&self, [left, across, right]: Names) -> Vec<Matter> {
        [(left, across), (left, right), (across, right)]
            .into_iter()
            .filter_map(|(one, other)| self.matter_of(one, other))
            .collect()
    }

    /// Whether each of these has been told something.
    fn has_told(&self, names: Names) -> bool {
        let told = |name: &str| !self.clients.told(&window_of(name)).is_empty();
        names.into_iter().all(told)
    }

    /// What the note on the last evening holds.
    fn note(&self) -> Option<String> {
        fs::read_to_string(Folder::at(self.place.path()).last_evening_note_file()).ok()
    }

    /// The two files of the evening's record: the one to read, and the full one.
    fn record(&self) -> [String; 2] {
        let mut evenings = fs::read_dir(self.place.path().join("evenings")).expect("a record");
        let evening = evenings.next().expect("an evening").expect("it").path();
        ["evening.txt", "evening-with-every-card.txt"]
            .map(|name| fs::read_to_string(evening.join(name)).expect("the record"))
    }
}
