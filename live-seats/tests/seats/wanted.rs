//! Issue #145: a client starts only when the table still wants its session.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

use live_seats::{
    Client, Clients, Launch, LiveSeats, Member, Request, Rooms, Running, Stopped, Told, WentOn, why,
};
use poker_unfolded::{Evening, Seat, Seed};
use running_evening::{
    Asks, Expression, Expressions, News, Question, Seats, TurnedAway, Wake, Who,
};

use crate::support::names;

const NEVER: Duration = Duration::from_secs(5);

/// Lucian Vale and Bettina Frost share a seat.
fn members() -> BTreeMap<Seat, Vec<Member>> {
    let member = |name: &str, client| Member {
        name: name.to_owned(),
        client,
        brief: format!("{name} plays patiently."),
        faces: Expressions::default(),
    };
    [
        (
            Seat::B,
            vec![
                member("Lucian Vale", Client::ClaudeCode),
                member("Bettina Frost", Client::ClaudeCode),
            ],
        ),
        (Seat::C, vec![member("Hedvig Storm", Client::Codex)]),
        (Seat::D, vec![member("Casimir Roth", Client::ClaudeCode)]),
    ]
    .into()
}

fn live_table(
    evening: &str,
    clients: Arc<dyn Clients>,
    rings: mpsc::Sender<()>,
) -> (LiveSeats, tempfile::TempDir) {
    let data = tempfile::tempdir().expect("a folder");
    let rooms = Rooms {
        data: data.path().to_owned(),
        evening: evening.to_owned(),
    };
    let nothing = Arc::new(|_: Who, _: &[Who]| String::new());
    let mut seats = LiveSeats::new(rooms, members(), nothing, clients);
    let bell_rings = Mutex::new(rings);
    seats.rings(Arc::new(move || {
        let _ = bell_rings.lock().unwrap().send(());
    }));
    (seats, data)
}

fn send_request(socket: &Path, request: &Request) -> UnixStream {
    let mut stream = UnixStream::connect(socket).expect("table listens");
    let line = serde_json::to_string(request).expect("JSON");
    writeln!(stream, "{line}").expect("write request");
    stream
}

fn read_told(stream: UnixStream) -> Told {
    let mut answer = String::new();
    BufReader::new(stream)
        .read_line(&mut answer)
        .expect("read answer");
    serde_json::from_str(&answer).expect("valid Told JSON")
}

/// Hands each `Launch` to the test without starting a client, so the test can send socket messages
/// in any order it chooses.
#[derive(Clone)]
struct Recorded {
    launches: Arc<Mutex<Vec<Launch>>>,
    rings: mpsc::Sender<()>,
}

impl Recorded {
    fn new(rings: mpsc::Sender<()>) -> Self {
        Self {
            launches: Arc::default(),
            rings,
        }
    }

    fn get(&self, index: usize) -> Option<Launch> {
        self.launches.lock().unwrap().get(index).cloned()
    }
}

impl Clients for Recorded {
    fn clear(&self, _: &Rooms) {}

    fn check(&self, _: Client) -> Result<(), TurnedAway> {
        Ok(())
    }

    fn silent(&self, client: Client) -> TurnedAway {
        why::silent(client, "the-side-pot")
    }

    fn start(&self, launch: &Launch, _: Stopped) -> Result<Arc<dyn Running>, TurnedAway> {
        self.launches.lock().unwrap().push(launch.clone());
        let _ = self.rings.send(());
        Ok(Arc::new(NoOp))
    }
}

struct NoOp;

impl Running for NoOp {
    fn begin(&self, _: Stopped) -> Result<bool, TurnedAway> {
        Ok(true)
    }

    fn go_on(&self, _: Stopped) -> Result<WentOn, TurnedAway> {
        Ok(WentOn::Stopped)
    }
}

/// Holds a wanted start's `Runs` stream open until the client is dropped or explicitly closed, so
/// `Desk` does not see a spurious `POLLHUP` crash while the seat is still wanted.
struct HeldRun {
    _runs: UnixStream,
}

impl Running for HeldRun {
    fn begin(&self, _: Stopped) -> Result<bool, TurnedAway> {
        Ok(true)
    }

    fn go_on(&self, _: Stopped) -> Result<WentOn, TurnedAway> {
        Ok(WentOn::Stopped)
    }
}

struct SocketTable {
    seats: LiveSeats,
    recorded: Recorded,
    rung: mpsc::Receiver<()>,
    _data: tempfile::TempDir,
}

impl SocketTable {
    fn new() -> Self {
        let (rings, rung) = mpsc::channel();
        let recorded = Recorded::new(rings.clone());
        let (seats, data) = live_table("wanted", Arc::new(recorded.clone()), rings);
        Self {
            seats,
            recorded,
            rung,
            _data: data,
        }
    }

    fn wait_launch(&mut self, index: usize) -> Launch {
        let deadline = Instant::now() + NEVER;
        loop {
            let _ = self.seats.news(Duration::ZERO);
            if let Some(launch) = self.recorded.get(index) {
                return launch;
            }
            assert!(Instant::now() < deadline, "launch {index} never came");
            let _ = self.rung.recv_timeout(Duration::from_millis(50));
        }
    }

    /// Sends one request on a new connection while pumping the table until the answer arrives.
    fn ask(&mut self, socket: &Path, request: &Request) -> Told {
        let socket = socket.to_owned();
        let request = request.clone();
        let handle = std::thread::spawn(move || read_told(send_request(&socket, &request)));
        let deadline = Instant::now() + NEVER;
        while !handle.is_finished() {
            let _ = self.seats.news(Duration::ZERO);
            let _ = self.seats.answers(Duration::ZERO);
            assert!(Instant::now() < deadline, "table never answered");
            let _ = self.rung.recv_timeout(Duration::from_millis(20));
        }
        handle.join().expect("request thread")
    }

    fn wanted(&mut self, launch: &Launch) -> Told {
        self.ask(
            &launch.socket,
            &Request::Wanted {
                key: launch.key.clone(),
            },
        )
    }

    fn send_runs(&mut self, launch: &Launch) -> UnixStream {
        send_request(
            &launch.socket,
            &Request::Runs {
                key: launch.key.clone(),
            },
        )
    }

    fn pump_briefly(&mut self) {
        let _ = self.rung.recv_timeout(Duration::from_millis(50));
        let _ = self.seats.news(Duration::ZERO);
        let _ = self.seats.answers(Duration::ZERO);
    }

    fn wait_closed(&mut self, runs: &mut UnixStream) {
        runs.set_read_timeout(Some(Duration::from_millis(50)))
            .expect("timeout");
        let deadline = Instant::now() + NEVER;
        let mut buf = [0u8; 64];
        loop {
            let _ = self.seats.news(Duration::ZERO);
            match runs.read(&mut buf) {
                Ok(_) => return,
                Err(error)
                    if error.kind() == std::io::ErrorKind::WouldBlock
                        || error.kind() == std::io::ErrorKind::TimedOut =>
                {
                    assert!(Instant::now() < deadline, "runs connection was not closed");
                }
                Err(error) => panic!("unexpected read error: {error}"),
            }
        }
    }
}

fn speak_question(seat: Seat, number: u32) -> Question {
    let evening = Evening::live(names(), Seat::A, Seed::recorded(1), Seed::recorded(2));
    Question {
        number,
        seat,
        session: 1,
        asks: Asks::Speak,
        view: evening.view(seat).expect("view"),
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

#[test]
fn wanted_rests_on_having_a_place_in_either_order() {
    let mut table = SocketTable::new();
    table.seats.call(Seat::B, 0, Duration::ZERO);
    let lucian = table.wait_launch(0);
    table.seats.call(Seat::D, 0, Duration::ZERO);
    let casimir = table.wait_launch(1);

    // Order 1: Wanted before Runs.
    assert!(matches!(table.wanted(&lucian), Told::Wanted));
    let mut lucian_runs = table.send_runs(&lucian);
    table.pump_briefly();
    assert!(matches!(table.wanted(&lucian), Told::Wanted));

    // Order 2: Runs before Wanted.
    let mut casimir_runs = table.send_runs(&casimir);
    table.pump_briefly();
    assert!(matches!(table.wanted(&casimir), Told::Wanted));

    // An unknown key is not wanted.
    assert!(matches!(
        table.ask(
            &lucian.socket,
            &Request::Wanted {
                key: "unknown".to_owned()
            }
        ),
        Told::Refused { .. }
    ));

    // Taking back a seat after the yes still closes its client, in both orders.
    table.seats.goes_home(Seat::B);
    table.seats.goes_home(Seat::D);
    table.wait_closed(&mut lucian_runs);
    table.wait_closed(&mut casimir_runs);

    // Afterwards, Wanted answers no.
    assert!(matches!(table.wanted(&lucian), Told::Refused { .. }));
    assert!(matches!(table.wanted(&casimir), Told::Refused { .. }));

    // Taking back a seat after Wanted said yes, even before Runs arrives, still closes Runs.
    table.seats.call(Seat::B, 0, Duration::ZERO);
    let lucian_again = table.wait_launch(2);
    assert!(matches!(table.wanted(&lucian_again), Told::Wanted));
    table.seats.goes_home(Seat::B);
    let mut late_runs = table.send_runs(&lucian_again);
    table.wait_closed(&mut late_runs);
}

#[test]
fn a_session_going_on_in_a_new_client_is_wanted_until_taken_back() {
    let mut table = SocketTable::new();
    table.seats.call(Seat::C, 0, Duration::ZERO);
    let deadline = Instant::now() + NEVER;
    while !table
        .seats
        .news(Duration::ZERO)
        .contains(&(Seat::C, News::Here))
    {
        assert!(Instant::now() < deadline, "Hedvig never became ready");
        let _ = table.rung.recv_timeout(Duration::from_millis(20));
    }
    table.seats.ask(&speak_question(Seat::C, 1), Duration::ZERO);
    let hedvig = table.wait_launch(0);

    // First client runs, joins, and waits so the session sits at the table.
    let first_runs = table.send_runs(&hedvig);
    let Told::Joined { identity } = table.ask(
        &hedvig.socket,
        &Request::Join {
            key: hedvig.key.clone(),
        },
    ) else {
        panic!("Hedvig did not join");
    };
    let wait_stream = send_request(&hedvig.socket, &Request::Wait { identity });
    table.pump_briefly();

    // First client crashes; LiveSeats reports News::Ended while the session keeps its place.
    let _ = first_runs.shutdown(Shutdown::Both);
    let _ = wait_stream.shutdown(Shutdown::Both);
    let deadline = Instant::now() + NEVER;
    loop {
        if table
            .seats
            .news(Duration::ZERO)
            .contains(&(Seat::C, News::Ended { session: 1 }))
        {
            break;
        }
        assert!(Instant::now() < deadline, "never heard Ended");
        let _ = table.rung.recv_timeout(Duration::from_millis(50));
    }

    // Owner wakes the same session in a new client. Wanted says yes before and after Runs.
    table.seats.wake(Seat::C, Wake::SameSession, Duration::ZERO);
    let continued = table.wait_launch(1);
    assert_eq!(continued.key, hedvig.key, "same session reuses its key");
    assert!(matches!(table.wanted(&continued), Told::Wanted));
    let mut second_runs = table.send_runs(&continued);
    table.pump_briefly();
    assert!(matches!(table.wanted(&continued), Told::Wanted));

    // Taking the seat back closes the continued client and turns Wanted to no.
    table.seats.goes_home(Seat::C);
    table.wait_closed(&mut second_runs);
    assert!(matches!(table.wanted(&continued), Told::Refused { .. }));
}

#[test]
fn no_wanted_start_is_turned_away_when_runs_and_wanted_race() {
    let mut table = SocketTable::new();
    for round in 0..24 {
        table.seats.call(Seat::B, 0, Duration::ZERO);
        let launch = table.wait_launch(round);
        let socket = launch.socket.clone();
        let key = launch.key.clone();
        let runs_first = round % 2 == 0;
        let run_thread = std::thread::spawn({
            let socket = socket.clone();
            let key = key.clone();
            move || {
                if !runs_first {
                    std::thread::sleep(Duration::from_millis(2));
                }
                send_request(&socket, &Request::Runs { key })
            }
        });
        let wanted_thread = std::thread::spawn(move || {
            if runs_first {
                std::thread::sleep(Duration::from_millis(2));
            }
            read_told(send_request(&socket, &Request::Wanted { key }))
        });
        let deadline = Instant::now() + NEVER;
        while !wanted_thread.is_finished() || !run_thread.is_finished() {
            let _ = table.seats.news(Duration::ZERO);
            assert!(Instant::now() < deadline, "round {round} stalled");
            let _ = table.rung.recv_timeout(Duration::from_millis(10));
        }
        let told = wanted_thread.join().unwrap();
        assert!(
            matches!(told, Told::Wanted),
            "round {round} (runs_first={runs_first}) turned away wanted start: {told:?}"
        );
        let _keep_runs = run_thread.join().unwrap();
    }
}

/// A client starter that pauses before asking `Wanted`, so each test can take the seat back while
/// the start is in flight, and then lets it ask `Wanted` and fail as an ended launch.
#[derive(Clone)]
struct PausedStart {
    state: Arc<(Mutex<PausedState>, Condvar)>,
    rings: mpsc::Sender<()>,
}

#[derive(Default)]
struct PausedState {
    paused: Vec<Launch>,
    released: Vec<String>,
    ran: Vec<String>,
    refused_by_table: Vec<String>,
}

impl PausedStart {
    fn new(rings: mpsc::Sender<()>) -> Self {
        Self {
            state: Arc::default(),
            rings,
        }
    }

    fn release(&self, key: &str) {
        let mut guard = self.state.0.lock().unwrap();
        guard.released.push(key.to_owned());
        self.state.1.notify_all();
    }
}

impl Clients for PausedStart {
    fn clear(&self, _: &Rooms) {}

    fn check(&self, _: Client) -> Result<(), TurnedAway> {
        Ok(())
    }

    fn silent(&self, client: Client) -> TurnedAway {
        why::silent(client, "the-side-pot")
    }

    fn start(&self, launch: &Launch, _: Stopped) -> Result<Arc<dyn Running>, TurnedAway> {
        let runs = send_request(
            &launch.socket,
            &Request::Runs {
                key: launch.key.clone(),
            },
        );
        {
            let mut guard = self.state.0.lock().unwrap();
            guard.paused.push(launch.clone());
            let _ = self.rings.send(());
            guard = self
                .state
                .1
                .wait_while(guard, |s| !s.released.contains(&launch.key))
                .unwrap();
            let pos = guard
                .released
                .iter()
                .position(|it| it == &launch.key)
                .expect("released");
            guard.released.remove(pos);
            drop(guard);
        }
        let told = read_told(send_request(
            &launch.socket,
            &Request::Wanted {
                key: launch.key.clone(),
            },
        ));
        let mut guard = self.state.0.lock().unwrap();
        if matches!(told, Told::Wanted) {
            guard.ran.push(launch.key.clone());
            drop(guard);
            let _ = self.rings.send(());
            Ok(Arc::new(HeldRun { _runs: runs }))
        } else {
            guard.refused_by_table.push(launch.key.clone());
            drop(guard);
            let _ = self.rings.send(());
            Err(why::ended(launch.client()))
        }
    }
}

struct PausedTable {
    seats: LiveSeats,
    clients: PausedStart,
    rung: mpsc::Receiver<()>,
    _data: tempfile::TempDir,
}

impl PausedTable {
    fn new() -> Self {
        let (rings, rung) = mpsc::channel();
        let clients = PausedStart::new(rings.clone());
        let (seats, data) = live_table("paused", Arc::new(clients.clone()), rings);
        Self {
            seats,
            clients,
            rung,
            _data: data,
        }
    }

    fn wait_paused(&mut self, index: usize) -> Launch {
        let deadline = Instant::now() + NEVER;
        loop {
            let _ = self.seats.news(Duration::ZERO);
            if let Some(launch) = self.clients.state.0.lock().unwrap().paused.get(index) {
                return launch.clone();
            }
            assert!(Instant::now() < deadline, "start {index} never paused");
            let _ = self.rung.recv_timeout(Duration::from_millis(50));
        }
    }

    fn wait_news(&mut self, seat: Seat, expected: News) {
        let deadline = Instant::now() + NEVER;
        loop {
            if self
                .seats
                .news(Duration::ZERO)
                .contains(&(seat, expected.clone()))
            {
                return;
            }
            assert!(Instant::now() < deadline, "never heard {expected:?}");
            let _ = self.rung.recv_timeout(Duration::from_millis(50));
        }
    }

    fn release_and_drain_refused(&mut self, key: &str) -> Vec<(Seat, News)> {
        self.clients.release(key);
        let deadline = Instant::now() + NEVER;
        let mut collected = Vec::new();
        loop {
            collected.extend(self.seats.news(Duration::ZERO));
            let refused = self
                .clients
                .state
                .0
                .lock()
                .unwrap()
                .refused_by_table
                .iter()
                .any(|it| it == key);
            if refused {
                // Let the worker thread deliver its `Done` message and ring the bell.
                let _ = self.rung.recv_timeout(Duration::from_millis(50));
                collected.extend(self.seats.news(Duration::ZERO));
                return collected;
            }
            assert!(Instant::now() < deadline, "unwanted start never finished");
            let _ = self.rung.recv_timeout(Duration::from_millis(50));
        }
    }
}

#[test]
fn taking_back_a_called_seat_while_starting_tells_the_owner_nothing() {
    let mut table = PausedTable::new();
    table.seats.call(Seat::B, 0, Duration::ZERO);
    let first = table.wait_paused(0);
    table.seats.goes_home(Seat::B);
    let news = table.release_and_drain_refused(&first.key);
    assert!(
        news.is_empty(),
        "owner heard news of unwanted start: {news:?}"
    );
    assert!(table.clients.state.0.lock().unwrap().ran.is_empty());
}

#[test]
fn replacing_a_call_while_starting_tells_the_owner_nothing_and_lets_the_new_one_arrive() {
    let mut table = PausedTable::new();
    table.seats.call(Seat::B, 0, Duration::ZERO);
    let replaced = table.wait_paused(0);
    table.seats.call(Seat::B, 0, Duration::ZERO);
    let replacement = table.wait_paused(1);

    let news = table.release_and_drain_refused(&replaced.key);
    assert!(
        news.is_empty(),
        "replaced start told the owner something: {news:?}"
    );

    table.clients.release(&replacement.key);
    let deadline = Instant::now() + NEVER;
    let mut arrived = Vec::new();
    while !arrived.contains(&(Seat::B, News::Here)) {
        arrived.extend(table.seats.news(Duration::ZERO));
        assert!(Instant::now() < deadline, "replacement never arrived");
        let _ = table.rung.recv_timeout(Duration::from_millis(50));
    }
    assert!(
        !arrived
            .iter()
            .any(|(_, n)| matches!(n, News::TurnedAway(_))),
        "never shows as unable to come: {arrived:?}"
    );
    assert_eq!(table.clients.state.0.lock().unwrap().ran, [replacement.key]);
}

/// Issue #153: "Asking back and forth faster than a client starts leaves one client for the seat,
/// that of the member who was asked last", and nobody hears of the others.
#[test]
fn asking_back_and_forth_while_clients_start_leaves_that_of_the_last() {
    let mut table = PausedTable::new();
    table.seats.call(Seat::B, 1, Duration::ZERO);
    let bettina = table.wait_paused(0);
    table.seats.call(Seat::B, 0, Duration::ZERO);
    let lucian = table.wait_paused(1);
    table.seats.call(Seat::B, 1, Duration::ZERO);
    let bettina_again = table.wait_paused(2);
    let windows = [&bettina, &lucian, &bettina_again].map(|it| it.window.as_str());
    assert_eq!(windows, ["bettina-1", "lucian-1", "bettina-2"]);

    for replaced in [&lucian, &bettina] {
        let news = table.release_and_drain_refused(&replaced.key);
        assert!(news.is_empty(), "{}: {news:?}", replaced.window);
    }
    table.clients.release(&bettina_again.key);
    table.wait_news(Seat::B, News::Here);
    let state = table.clients.state.0.lock().unwrap();
    assert_eq!(state.ran, [bettina_again.key]);
}

#[test]
fn leaving_while_codex_starts_after_sitting_down_tells_the_owner_nothing() {
    let mut table = PausedTable::new();
    table.seats.call(Seat::C, 0, Duration::ZERO);
    table.wait_news(Seat::C, News::Here);
    table.seats.ask(&speak_question(Seat::C, 1), Duration::ZERO);
    let codex_start = table.wait_paused(0);
    table.seats.goes_home(Seat::C);
    let news = table.release_and_drain_refused(&codex_start.key);
    assert!(
        news.is_empty(),
        "leaving while Codex started told the owner something: {news:?}"
    );
    assert!(table.clients.state.0.lock().unwrap().ran.is_empty());
}

#[test]
fn stopping_a_fresh_session_while_starting_tells_the_owner_nothing() {
    let mut table = PausedTable::new();
    table.seats.call(Seat::C, 0, Duration::ZERO);
    table.wait_news(Seat::C, News::Here);
    table
        .seats
        .wake(Seat::C, Wake::FreshSession(2), Duration::ZERO);
    let fresh = table.wait_paused(0);
    table.seats.stop_waking(Seat::C);
    let news = table.release_and_drain_refused(&fresh.key);
    assert!(
        news.is_empty(),
        "cancelled fresh start told the owner something: {news:?}"
    );
    assert!(table.clients.state.0.lock().unwrap().ran.is_empty());
}

#[test]
fn replacing_a_fresh_session_while_starting_tells_the_owner_nothing_and_starts_the_new_one() {
    let mut table = PausedTable::new();
    table.seats.call(Seat::C, 0, Duration::ZERO);
    table.wait_news(Seat::C, News::Here);
    table
        .seats
        .wake(Seat::C, Wake::FreshSession(2), Duration::ZERO);
    let old_fresh = table.wait_paused(0);
    table
        .seats
        .wake(Seat::C, Wake::FreshSession(3), Duration::ZERO);
    let new_fresh = table.wait_paused(1);

    let news = table.release_and_drain_refused(&old_fresh.key);
    assert!(
        news.is_empty(),
        "replaced fresh session told the owner something: {news:?}"
    );

    table.clients.release(&new_fresh.key);
    let deadline = Instant::now() + NEVER;
    loop {
        let extra = table.seats.news(Duration::ZERO);
        assert!(
            !extra.iter().any(|(_, n)| matches!(n, News::TurnedAway(_))),
            "unexpected TurnedAway: {extra:?}"
        );
        if table
            .clients
            .state
            .0
            .lock()
            .unwrap()
            .ran
            .contains(&new_fresh.key)
        {
            break;
        }
        assert!(Instant::now() < deadline, "newer fresh session never ran");
        let _ = table.rung.recv_timeout(Duration::from_millis(50));
    }
    assert_eq!(table.clients.state.0.lock().unwrap().ran, [new_fresh.key]);
}

#[test]
fn taking_back_a_continued_session_while_restarting_tells_the_owner_nothing() {
    let mut table = PausedTable::new();
    table.seats.call(Seat::C, 0, Duration::ZERO);
    table.wait_news(Seat::C, News::Here);
    table.seats.ask(&speak_question(Seat::C, 1), Duration::ZERO);
    let first = table.wait_paused(0);
    table.clients.release(&first.key);
    let deadline = Instant::now() + NEVER;
    while !table
        .clients
        .state
        .0
        .lock()
        .unwrap()
        .ran
        .contains(&first.key)
    {
        let _ = table.seats.news(Duration::ZERO);
        assert!(Instant::now() < deadline, "first start never ran");
        let _ = table.rung.recv_timeout(Duration::from_millis(50));
    }

    // First session joins and waits so `sits` holds it, then its client crashes.
    let join_thread = std::thread::spawn({
        let socket = first.socket.clone();
        let key = first.key.clone();
        move || {
            let Told::Joined { identity } =
                read_told(send_request(&socket, &Request::Join { key }))
            else {
                panic!("did not join");
            };
            let _wait = send_request(&socket, &Request::Wait { identity });
        }
    });
    let deadline = Instant::now() + NEVER;
    while !join_thread.is_finished() {
        let _ = table.seats.news(Duration::ZERO);
        assert!(Instant::now() < deadline, "join never finished");
        let _ = table.rung.recv_timeout(Duration::from_millis(20));
    }
    join_thread.join().unwrap();

    // Replace the `Runs` stream with a freshly closed one so `Desk` sees `Ended` for session 1.
    let closed_runs = send_request(
        &first.socket,
        &Request::Runs {
            key: first.key.clone(),
        },
    );
    let _ = closed_runs.shutdown(Shutdown::Both);
    table.wait_news(Seat::C, News::Ended { session: 1 });

    // Wake the same session in a new client, then take the seat back before `Wanted`.
    table.seats.wake(Seat::C, Wake::SameSession, Duration::ZERO);
    let continued = table.wait_paused(1);
    assert_eq!(continued.key, first.key);
    table.seats.goes_home(Seat::C);
    let news = table.release_and_drain_refused(&continued.key);
    assert!(
        news.is_empty(),
        "unwanted continued start told the owner something: {news:?}"
    );
    assert_eq!(table.clients.state.0.lock().unwrap().ran, [first.key]);
}
