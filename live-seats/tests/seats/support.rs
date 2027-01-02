//! An evening that waits for the stand-ins, on a clock that the test moves.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use live_seats::{Client, LiveSeats, Member, Rooms};
use poker_unfolded::{Action, Card, Choice, Evening, Seat, Seed, StagedDeal, StagedTable};
use running_evening::{
    Answer, Asks, Dozing, Expression, Expressions, Hall, Introduction, News, Question, Refused,
    RunningEvening, Seats, Sent, WaitsFor, Wake, Who,
};

use crate::stand_ins::{Plays, StandIns, calls};

pub const MEMBERS: [Seat; 3] = [Seat::B, Seat::C, Seat::D];

/// Far longer than a stand-in takes. A test that waits so long has failed.
const NEVER: Duration = Duration::from_secs(5);

pub fn seconds(seconds: f32) -> Duration {
    Duration::from_secs_f32(seconds)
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
    /// The club's folder, which is there until the test is over.
    data: Arc<tempfile::TempDir>,
}

/// Lucian at Seat B and Casimir at Seat D have Claude Code, and Hedvig at Seat C has Codex.
pub fn table(plays: Plays) -> Table {
    let data = tempfile::tempdir().expect("a folder");
    an_evening(plays, "tonight", Arc::new(data))
}

/// A later evening in the same club.
pub fn the_next_evening(after: &Table) -> Table {
    an_evening(calls, "later", Arc::clone(&after.data))
}

fn an_evening(plays: Plays, evening: &str, data: Arc<tempfile::TempDir>) -> Table {
    let rooms = Rooms {
        data: data.path().to_owned(),
        evening: evening.to_owned(),
    };
    let member = |name: &str, client| Member {
        name: name.to_owned(),
        client,
        brief: format!("{name} plays patiently."),
        faces: Expressions::new(
            [Expression::Sly, Expression::Laughing, Expression::Bored],
            &[],
        ),
    };
    let members = [
        (Seat::B, member("Lucian Vale", Client::ClaudeCode)),
        (Seat::C, member("Hedvig Storm", Client::Codex)),
        (Seat::D, member("Casimir Roth", Client::ClaudeCode)),
    ];
    let (rings, rung) = mpsc::channel();
    let clients = StandIns::new(plays, rings.clone());
    let names = members
        .each_ref()
        .map(|(seat, it)| (*seat, it.name.clone()));
    let names = BTreeMap::from(names);
    let company = move |(seat, _): Who, others: &[Who]| {
        let others: Vec<&str> = others.iter().map(|it| names[&it.0].as_str()).collect();
        format!("{} knows of {}.", names[&seat], others.join(" and "))
    };
    let clients_of_theirs = Arc::new(clients.clone());
    let members = members.map(|(seat, member)| (seat, vec![member]));
    let mut seats = LiveSeats::new(rooms, members.into(), Arc::new(company), clients_of_theirs);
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
        data,
    }
}

pub fn names() -> [String; 4] {
    ["Ada", "Lucian Vale", "Hedvig Storm", "Casimir Roth"].map(str::to_owned)
}

pub fn the_hall() -> Hall {
    let [_, lucian, hedvig, casimir] = names();
    let members = [lucian, hedvig, casimir].map(|name| {
        let words = format!("{name} is glad to be here.");
        vec![Introduction::new(&name, &words).expect("words")]
    });
    Hall::open(Seat::A, members)
}

pub fn sit_down(hall: Hall) -> RunningEvening {
    let yours = Introduction::new("Ada", "Ada mends clocks.").expect("words");
    hall.sit_down(yours, Seed::recorded(3), Seed::recorded(5))
}

pub fn cards<const N: usize>(written: [&str; N]) -> [Card; N] {
    written.map(|card| card.parse().expect("a card"))
}

/// The lines of the "WHAT HAPPENED AND WAS SAID" section in a question.
pub fn list_lines(told: &str) -> Vec<&str> {
    let (_, after) = told
        .split_once("\nWHAT HAPPENED AND WAS SAID\n")
        .unwrap_or_else(|| panic!("no unified list in:\n{told}"));
    let (section, _) = after
        .split_once("\nTHE TABLE\n")
        .unwrap_or_else(|| panic!("no THE TABLE in:\n{told}"));
    section.lines().collect()
}

/// The complete diagnostic deal of `docs/rules/worked-answers.md`.
pub fn diagnostic_deal() -> StagedDeal {
    StagedDeal {
        private_cards: [
            (Seat::A, cards(["A♣", "9♦"])),
            (Seat::B, cards(["6♥", "5♥"])),
            (Seat::C, cards(["A♦", "8♣"])),
            (Seat::D, cards(["7♣", "2♠"])),
        ]
        .into(),
        board: cards(["A♥", "J♠", "6♣", "K♦", "6♠"]),
    }
}

/// An evening that starts at once with this deal, and members who are ready to be asked.
pub fn dealt(table: &mut Table, deal: StagedDeal) -> RunningEvening {
    for seat in MEMBERS {
        table.call(seat, 0, Duration::ZERO);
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
                self.clients.is_silent(&window)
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

    /// A question to this member about a table where nothing has been dealt.
    pub fn a_question(&self, seat: Seat, asks: Asks) -> Question {
        let evening = Evening::live(names(), Seat::A, Seed::recorded(1), Seed::recorded(2));
        Question {
            number: 1,
            seat,
            session: 1,
            asks,
            view: evening.view(seat).expect("they sit there"),
            since: Vec::new(),
            said: Vec::new(),
            looked: Vec::new(),
            faces: BTreeMap::new(),
            awaited: BTreeSet::new(),
            going_home: BTreeSet::new(),
            introductions: BTreeMap::new(),
            recalls: None,
            invitation: None,
            wears: Expression::AtEase,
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
            && told.any(|(window, it)| {
                (seen.quiet.contains(window) || seen.thinks(window)) && it.contains(&words)
            })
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

    /// Asks `LiveSeats` directly to wake `seat` on the same session.
    pub fn seats_wake_same_session(&mut self, seat: Seat) {
        self.seats.wake(seat, Wake::SameSession, self.now);
    }
}

/// The live seats do the work, and this notes it.
impl Seats for Table {
    fn call(&mut self, seat: Seat, member: usize, now: Duration) {
        self.expected.insert(seat);
        self.seats.call(seat, member, now);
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
