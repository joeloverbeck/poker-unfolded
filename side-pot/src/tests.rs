//! Issue #99: the owner's evening in the window, which nothing draws, with stand-ins for the clients.
//! The stand-ins call the table as the real clients' tool servers do. Issue #149: each session is told
//! of tonight's company, and a note remembers the matters. No test shows a part of a brief when it
//! fails, because the owner has chosen not to read the spoilers.

#[path = "../../live-seats/tests/seats/stand_ins.rs"]
#[allow(dead_code)]
mod stand_ins;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use live_seats::Launch;
use poker_files::Folder;
use poker_members::{Matter, TO_COME, past};
use poker_unfolded::Seat;
use poker_window::undrawn::Undrawn;
use running_evening::{Answer, Bell, News, Question, Refused, Seats, Sent, TurnedAway, Wake};
use tempfile::TempDir;

use self::stand_ins::{StandIns, calls};
use super::*;

/// Longer than anything of these tests takes. It is only waited for when a test fails.
const NEVER: Duration = Duration::from_secs(10);

/// The window of the first session that plays this member.
fn window_of(member: &Character) -> String {
    format!("{}-1", member.name.to_lowercase())
}

// ---- The owner at their window ----

struct Owner {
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

/// Opens the owner's program in its hall. `refused` are the clients that may not play, and why.
fn opens(refused: &[(&'static str, TurnedAway)]) -> Owner {
    opens_in(&a_club(), 1, refused)
}

/// The same in a club where there may have been evenings before. `chance` says how the matters fall.
fn opens_in(place: &Arc<TempDir>, chance: u64, refused: &[(&'static str, TurnedAway)]) -> Owner {
    let [lucian, hedvig, casimir] = &AT_THE_FIRST_TABLE;
    opens_with([&[lucian], &[hedvig], &[casimir]], place, chance, refused)
}

/// The same with these who take each seat, clockwise from the owner's left.
fn opens_with(
    club: [&[&'static Character]; 3],
    place: &Arc<TempDir>,
    chance: u64,
    refused: &[(&'static str, TurnedAway)],
) -> Owner {
    let (rings, rung) = mpsc::channel();
    let clients = StandIns::new(calls, rings.clone());
    clients.seen.lock().unwrap().refused = refused.iter().cloned().collect();
    let awaited: Arc<Mutex<Awaited>> = Arc::default();
    let folder = Folder::at(place.path());
    let mut tonight = tonight(folder, Arc::new(clients.clone()), cast(club), chance);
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
        place: Arc::clone(place),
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

    /// The matters of these two that either of them was told of.
    fn matters_of(&self, one: &str, other: &str) -> Vec<Matter> {
        let matters = past(one, other).expect("a past").matters();
        let told = |it: &Matter| {
            let seen = self.clients.seen.lock().unwrap();
            seen.told
                .iter()
                .any(|(_, words)| words.contains(it.happened()))
        };
        matters.into_iter().filter(told).collect()
    }

    /// The one matter that each pair has tonight, once Lucian, Hedvig and Casimir have been told.
    fn matters(&self) -> Vec<Matter> {
        self.matters_among(["Lucian", "Hedvig", "Casimir"])
    }

    /// The same for the three who sit there, clockwise from the owner's left.
    fn matters_among(&self, [left, across, right]: [&str; 3]) -> Vec<Matter> {
        let of = [(left, across), (left, right), (across, right)]
            .map(|(one, other)| self.matters_of(one, other));
        assert!(
            of.iter().all(|it| it.len() == 1),
            "one for each pair: {of:?}"
        );
        of.concat()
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

/// "Lucian sits at the owner's left on Claude Code, Hedvig across on Codex and Casimir at the right
/// on Claude Code. [...] their page says who plays them."
#[test]
fn each_page_says_who_sits_where_and_who_plays_them() {
    let mut owner = opens(&[]);
    owner.waits_until_it_says("Everybody is here");
    let claude = "Played by Claude Opus 5.6, in Claude Code.";
    let gpt = "Played by GPT-6.2 Sol, in Codex.";
    for (page, name, place, played_by) in [
        ("first page", "Lucian", "Sits at your left tonight.", claude),
        (
            "second page",
            "Hedvig",
            "Sits across from you tonight.",
            gpt,
        ),
        (
            "third page",
            "Casimir",
            "Sits at your right tonight.",
            claude,
        ),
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
        let window = window_of(member);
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
    // "The full record of an evening holds what each session was sent, the second part included. The
    // record to read holds none of it."
    for matter in owner.matters() {
        for of in matter.between {
            for words in [matter.happened(), matter.to(of)] {
                assert!(full.contains(words), "{matter:?}");
                assert!(!to_read.contains(words), "{matter:?}");
            }
        }
    }
}

/// The evening of an owner who has seen a hand to its end, so that everybody has been asked something.
fn after_a_hand() -> Owner {
    let mut owner = opens(&[]);
    owner.waits_until_it_says("Everybody is here");
    owner.sits_down();
    owner.plays_until(|owner| owner.says("Hand 2"));
    owner
}

/// "Nothing of the second part is sent before the owner sits down." And "the own part names no other
/// member".
#[test]
fn whoever_waits_in_the_hall_has_heard_of_nobody_else() {
    let mut owner = opens(&[]);
    owner.waits_until_it_says("Everybody is here");
    let started = owner.started();
    assert_eq!(started.len(), 2);
    for launch in &started {
        for member in &AT_THE_FIRST_TABLE {
            let theirs = launch.window == window_of(member);
            let named = launch.instructions.contains(member.name);
            assert_eq!(named, theirs, "{} of {}", launch.window, member.name);
        }
    }
    assert!(owner.clients.seen.lock().unwrap().told.is_empty());
}

/// "With its first question, right after the introductions, a session gets its part about each other
/// member", and with no later one. Spec #147, story 54: the two of a pair hear the same of what
/// happened, and nobody "is told what a matter is to the other one".
#[test]
fn both_of_a_pair_are_told_the_same_matter_and_nobody_else_is() {
    let owner = after_a_hand();
    let matters = owner.matters();
    for member in &AT_THE_FIRST_TABLE {
        let name = member.name;
        let told = owner.clients.told(&window_of(member));
        let (first, later) = told.split_first().expect("a question");
        let at = |words: &str| {
            let found = first.find(words);
            found.unwrap_or_else(|| panic!("{name} lacks it"))
        };
        let introduced = AT_THE_FIRST_TABLE.iter().map(|it| at(it.name)).max();
        assert!(introduced < Some(at("THE REST OF YOUR BRIEF")), "{name}");
        for matter in &matters {
            let hears = |words: &str| first.contains(words);
            let theirs = matter.between.contains(&name);
            assert_eq!(hears(matter.happened()), theirs, "{name}: {matter:?}");
            for of in matter.between {
                assert_eq!(hears(matter.to(of)), of == name, "{name}: {matter:?}");
            }
            let again = later.iter().any(|it| it.contains(matter.happened()));
            assert!(!again, "{name} is told once: {matter:?}");
        }
    }
}

/// Nobody is told "what another member keeps from the table" or "which client plays whom".
#[test]
fn nobody_hears_what_another_keeps_or_who_plays_whom() {
    let owner = after_a_hand();
    for member in &AT_THE_FIRST_TABLE {
        let name = member.name;
        let told = owner.clients.told(&window_of(member));
        let hears = |words: &str| told.iter().any(|it| it.contains(words));
        for client in ["Claude", "Codex", "GPT", "Anthropic", "OpenAI"] {
            assert!(!hears(client), "{name}: {client}");
        }
        for other in AT_THE_FIRST_TABLE.iter().filter(|it| it.name != name) {
            let brief = other.brief();
            let (_, kept) = brief
                .split_once("## What you keep to yourself")
                .expect("it");
            let (kept, _) = kept.split_once("\n## ").expect("another part");
            let kept = kept.split("\n\n").map(str::trim);
            for kept in kept.filter(|it| !it.is_empty()) {
                assert!(!hears(kept), "{name} hears what {} keeps", other.name);
            }
        }
    }
}

// ---- The note on the last evening ----

/// "One matter is drawn for each pair [...]. It is never the one that this pair had when they last sat
/// together". The note holds tonight's as soon as the owner sits down, and nothing else.
#[test]
fn two_who_meet_again_have_another_matter() {
    let club = a_club();
    let mut before: Vec<&str> = Vec::new();
    let mut bill_rests = false;
    for chance in 1..=4 {
        let mut owner = opens_in(&club, chance, &[]);
        let note = owner.note();
        owner.waits_until_it_says("Everybody is here");
        assert_eq!(owner.note(), note, "looking in changes nothing");
        owner.sits_down();
        let kept = owner.note().expect("a note");
        owner.plays_until(|owner| {
            let told = |it: &Character| owner.clients.told(&window_of(it)).is_empty();
            !AT_THE_FIRST_TABLE.iter().any(told)
        });
        let matters = owner.matters();
        let lines = matters.iter().map(|it| {
            let [one, other] = it.between;
            format!("{one} and {other}: {}\n", it.name)
        });
        assert_eq!(kept, lines.collect::<String>());
        let names: Vec<&str> = matters.iter().map(|it| it.name).collect();
        for (last, now) in before.iter().zip(&names) {
            assert_ne!(last, now, "evening {chance}");
        }
        bill_rests |= !names.contains(&"The bill");
        before = names;
    }
    assert!(bill_rests);
}

/// "One matter is drawn for each pair, by the source of chance that the deck uses. It is never the
/// one that this pair had when they last sat together".
#[test]
fn every_matter_but_the_last_can_come() {
    let club = a_club();
    let folder = Folder::at(club.path());
    let matters_of = |of: [&str; 2]| past(of[0], of[1]).expect("a past").matters();
    let there = AT_THE_FIRST_TABLE.each_ref();
    let mut first = Matters::new(folder.clone(), 1);
    first.draw(&there);
    // Who had which matter last, and which came next.
    let mut came: BTreeSet<(&str, &str)> = BTreeSet::new();
    for chance in 2..=80 {
        let next = Matters::new(folder.clone(), chance);
        assert!(next.tonight().is_empty(), "nothing is drawn yet");
        next.draw(&there);
        let both = first.tonight().iter().zip(next.tonight());
        came.extend(both.map(|(last, now)| (last.name, now.name)));
        first = next;
    }
    for matter in first.tonight() {
        let all = matters_of(matter.between);
        for (last, now) in all
            .iter()
            .flat_map(|it| all.iter().map(move |now| (it, now)))
        {
            let can = came.contains(&(last.name, now.name));
            assert_eq!(can, last.name != now.name, "{now:?} after {last:?}");
        }
    }
}

/// "'Not tonight', closing the window in the hall, the practice hand [...] leave it as it is." The
/// window's own tests have the title bar.
#[test]
fn whoever_does_not_sit_down_leaves_the_note_as_it_is() {
    for there in [None, Some("Lucian and Hedvig: The griffon\n")] {
        for door in ["not tonight", "practice hand"] {
            let club = a_club();
            if let Some(note) = there {
                Folder::at(club.path())
                    .keep_last_evening_note(note)
                    .unwrap();
            }
            let mut owner = opens_in(&club, 1, &[]);
            owner.waits_until_it_says("Everybody is here");
            owner.window.fill("your name", "Robin");
            owner.window.click(door);
            assert_eq!(owner.note().as_deref(), there, "{door}");
        }
    }
}

/// "If it is missing, cut short, holds something else or can't be kept, the evening goes on and the
/// hall doesn't mention it."
#[test]
fn a_damaged_note_keeps_nobody_from_playing() {
    let whole = "Lucian and Hedvig: The griffon\nLucian and Casimir: The bill\n";
    let something_else = [0xff, 0xfe, 0x00];
    let mut hall = None;
    for (what, bytes) in [
        ("missing", None),
        ("cut short", Some(&whole.as_bytes()[..45])),
        ("something else", Some(&something_else[..])),
        ("empty", Some(&[][..])),
        ("a folder", None),
    ] {
        let club = a_club();
        let file = Folder::at(club.path()).last_evening_note_file();
        if let Some(bytes) = bytes {
            fs::write(&file, bytes).unwrap();
        }
        if what == "a folder" {
            fs::create_dir(&file).unwrap();
        }
        let mut owner = opens_in(&club, 3, &[]);
        owner.waits_until_it_says("Everybody is here");
        let words = owner.window.words();
        assert_eq!(*hall.get_or_insert(words.clone()), words, "{what}");
        owner.sits_down();
        owner.plays_until(|owner| owner.says("Hand 1"));
        owner.plays_until(|owner| !owner.clients.told("lucian-1").is_empty());
        assert_eq!(owner.matters_of("Lucian", "Casimir").len(), 1, "{what}");
        assert_eq!(owner.note().is_some(), what != "a folder", "{what}");
    }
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
    is_woken_with_a_fresh_session(&mut owner, &AT_THE_FIRST_TABLE[2]);
}

/// The client of this member ends for good in the middle of a hand, and the owner wakes them twice.
fn is_woken_with_a_fresh_session(owner: &mut Owner, member: &Character) {
    owner.plays_until(|owner| owner.window.offered().contains(&"check"));
    let gone = window_of(member);
    let afresh = gone.replace("-1", "-2");
    owner.clients.seen.lock().unwrap().gone.insert(gone.clone());
    owner.clients.crash(&gone);
    owner.plays_until(|owner| owner.window.offered().contains(&"wake"));
    owner.window.click("wake");
    owner.plays_until(|owner| owner.says("It would not start again."));
    owner.window.click("wake");
    owner.plays_until(|owner| !owner.clients.told(&afresh).is_empty());
    let started = owner.started();
    let fresh = started.iter().find(|it| it.window == afresh);
    // "A fresh session gets the same company and the same matters with its first question."
    let company = |window: &str| {
        let told = owner.clients.told(window);
        let (_, company) = told[0].split_once("THE REST OF YOUR BRIEF").expect("it");
        let (company, _) = company.split_once("\nTHE TABLE").expect("the table");
        let of_the_evening = company.find("\nYou have been playing here tonight");
        company[..of_the_evening.unwrap_or(company.len())]
            .trim()
            .to_owned()
    };
    assert!(company(&gone) == company(&afresh));
    let brief = member.brief();
    assert!(
        fresh
            .expect("a fresh client")
            .instructions
            .contains(brief.trim())
    );
    owner.plays_until(|owner| owner.says("Hand 2"));
}

// ---- Somebody else for a seat ----

/// Issue #153: Petronella also takes the seat at the left, and Caldra the one at the right. Nobody
/// brings them to the owner's own program yet.
fn opens_with_five(place: &Arc<TempDir>) -> Owner {
    let [lucian, hedvig, casimir] = &AT_THE_FIRST_TABLE;
    let [petronella, caldra] = &TO_COME;
    let club: [&[&Character]; 3] = [&[lucian, petronella], &[hedvig], &[casimir, caldra]];
    opens_with(club, place, 1, &[])
}

/// "Asking back and forth faster than a client starts leaves one client for the seat, that of the
/// member who was asked last." "The other two stay as they are. Their clients aren't started again."
/// "Nothing goes to a model before the owner sits down, however often the lineup changes."
#[test]
fn asking_back_and_forth_leaves_the_client_of_whoever_was_asked_last() {
    let mut owner = opens_with_five(&a_club());
    owner.window.click("first page");
    // Petronella, Lucian, Petronella, without waiting for any of them.
    for face in ["second face", "first face", "second face"] {
        owner.window.click(face);
        owner.window.click("ask tonight");
    }
    owner.waits_until_it_says("Everybody is here");
    // Whoever was replaced may only now hear that their client is not wanted.
    let open = |owner: &Owner| {
        let seen = owner.clients.seen.lock().unwrap();
        let started = seen.started.iter().map(|it| it.window.clone());
        let open = started.filter(|it| !seen.closed.contains(it));
        open.collect::<Vec<_>>()
    };
    while open(&owner).len() > 2 {
        owner.rung.recv_timeout(NEVER).expect("the clients close");
        owner.window.later(Duration::ZERO);
    }
    // Codex starts when the owner sits down.
    assert_eq!(open(&owner), ["casimir-1", "petronella-2"]);
    let started = owner.started();
    let casimirs = started.iter().filter(|it| it.window.starts_with("casimir"));
    assert_eq!(casimirs.count(), 1);
    owner.says_each(&["Everybody is here", "Sits at your left tonight."]);
    assert!(owner.clients.seen.lock().unwrap().told.is_empty());

    owner.sits_down();
    owner.plays_until(|owner| owner.says("Hand 2"));
    let seen = owner.clients.seen.lock().unwrap();
    let told: BTreeSet<&str> = seen.told.iter().map(|(of, _)| of.as_str()).collect();
    assert_eq!(
        told,
        BTreeSet::from(["casimir-1", "hedvig-1", "petronella-2"])
    );
}

/// "The heading of the list, the names under 'Sit down', what leaves this computer and the label at the
/// table are made from the lineup on show." "Whoever sits there is told of the company that really
/// came. Their portrait, faces, name and client are right at the table, on the sheet, after waking and
/// in the record."
#[test]
fn whoever_was_asked_plays_the_evening_with_the_company_that_really_came() {
    let club = a_club();
    let mut owner = opens_with_five(&club);
    owner.waits_until_it_says("Everybody is here");
    owner.says_each(&["Claude plays Lucian and Casimir, and GPT plays Hedvig. When you sit down"]);
    for page in ["first page", "third page"] {
        owner.window.click(page);
        owner.window.click("second face");
        owner.window.click("ask tonight");
    }
    let who_plays = "Claude plays Petronella and Caldra, and GPT plays Hedvig";
    owner.says_each(&[&format!("{who_plays}. When you sit down")]);
    owner.sits_down();
    owner.plays_until(|owner| owner.says("Hand 2"));
    owner.says_each(&[who_plays, "Petronella", "Hedvig", "Caldra"]);

    let there = [&TO_COME[0], &AT_THE_FIRST_TABLE[1], &TO_COME[1]];
    let away = [AT_THE_FIRST_TABLE[0].name, AT_THE_FIRST_TABLE[2].name];
    for (member, (_, client)) in there.iter().zip(PLAYED) {
        let (name, window) = (member.name, window_of(member));
        let started = owner.started();
        let launch = started.iter().find(|it| it.window == window);
        let launch = launch.expect("their own client");
        assert_eq!(launch.client(), client);
        assert!(
            launch.instructions.contains(member.brief().trim()),
            "{name}"
        );
        let told = owner.clients.told(&window);
        assert!(there.iter().all(|it| told[0].contains(it.name)), "{name}");
        let hears = |words: &str| told.iter().any(|it| it.contains(words));
        assert!(!away.iter().any(|it| hears(it)), "{name}");
    }
    let names = there.map(|it| it.name);
    let lines = owner.matters_among(names).into_iter().map(|it| {
        let [one, other] = it.between;
        format!("{one} and {other}: {}\n", it.name)
    });
    assert_eq!(owner.note(), Some(lines.collect()));

    is_woken_with_a_fresh_session(&mut owner, there[0]);
    let [to_read, _] = owner.record();
    for played in [
        "Seat B: Petronella. Played by Claude Opus 5.6, in Claude Code.\n",
        "Seat C: Hedvig. Played by GPT-6.2 Sol, in Codex.\n",
        "Seat D: Caldra. Played by Claude Opus 5.6, in Claude Code.\n",
    ] {
        assert!(to_read.contains(played), "{played}");
    }
    assert!(!away.iter().any(|it| to_read.contains(it)));
}
