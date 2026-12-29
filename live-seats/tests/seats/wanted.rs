//! Issue #145: a client starts only when the table still wants its session.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

use live_seats::{
    Client, Clients, Launch, LiveSeats, Member, Request, Rooms, Running, Stopped, Told, why,
};
use poker_unfolded::{Evening, Seat, Seed};
use running_evening::{Asks, Expression, News, Question, Seats, TurnedAway, Wake};

const NEVER: Duration = Duration::from_secs(5);

/// Hands each `Launch` to the test without starting a client, so the test can send socket messages
/// in any order it chooses.
#[derive(Clone, Default)]
struct Recorded {
    launches: Arc<Mutex<Vec<Launch>>>,
    rings: Option<mpsc::Sender<()>>,
}

impl Recorded {
    fn new(rings: mpsc::Sender<()>) -> Self {
        Self {
            launches: Arc::default(),
            rings: Some(rings),
        }
    }

    fn take(&self, index: usize) -> Option<Launch> {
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
        if let Some(rings) = &self.rings {
            let _ = rings.send(());
        }
        Ok(Arc::new(NoOp))
    }
}

struct NoOp;

impl Running for NoOp {
    fn begin(&self, _: Stopped) -> Result<(), TurnedAway> {
        Ok(())
    }

    fn go_on(&self, _: Stopped) -> Result<bool, TurnedAway> {
        Ok(false)
    }
}

struct Harness {
    seats: LiveSeats,
    recorded: Recorded,
    rung: mpsc::Receiver<()>,
    _data: tempfile::TempDir,
}

impl Harness {
    fn new() -> Self {
        let data = tempfile::tempdir().expect("a folder");
        let rooms = Rooms {
            data: data.path().to_owned(),
            evening: "wanted".to_owned(),
        };
        let member = |name: &str, client| Member {
            name: name.to_owned(),
            client,
            brief: format!("{name} plays patiently."),
            faces: vec![Expression::AtEase],
        };
        let members = [
            (Seat::B, member("Lucian Vale", Client::ClaudeCode)),
            (Seat::C, member("Hedvig Storm", Client::Codex)),
            (Seat::D, member("Casimir Roth", Client::ClaudeCode)),
        ];
        let (rings, rung) = mpsc::channel();
        let recorded = Recorded::new(rings.clone());
        let mut seats = LiveSeats::new(rooms, members.into(), Arc::new(recorded.clone()));
        let bell_rings = Mutex::new(rings);
        seats.rings(Arc::new(move || {
            let _ = bell_rings.lock().unwrap().send(());
        }));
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
            if let Some(launch) = self.recorded.take(index) {
                return launch;
            }
            assert!(Instant::now() < deadline, "launch {index} never came");
            let _ = self.rung.recv_timeout(Duration::from_millis(50));
        }
    }

    /// Sends one request on a new connection while pumping the table until the answer arrives.
    fn ask(&mut self, socket: &std::path::Path, request: &Request) -> Told {
        let socket = socket.to_owned();
        let line = serde_json::to_string(request).expect("JSON");
        let handle = std::thread::spawn(move || {
            let mut stream = UnixStream::connect(&socket).expect("table listens");
            writeln!(stream, "{line}").expect("write request");
            let mut answer = String::new();
            BufReader::new(stream)
                .read_line(&mut answer)
                .expect("read answer");
            serde_json::from_str::<Told>(&answer).expect("valid Told JSON")
        });
        let deadline = Instant::now() + NEVER;
        while !handle.is_finished() {
            let _ = self.seats.news(Duration::ZERO);
            let _ = self.seats.answers(Duration::ZERO);
            assert!(
                Instant::now() < deadline,
                "table never answered {request:?}"
            );
            let _ = self.rung.recv_timeout(Duration::from_millis(20));
        }
        handle.join().expect("request thread")
    }

    /// Opens a `Runs` connection and pumps the table once so it can be received.
    fn send_runs(&mut self, launch: &Launch) -> UnixStream {
        let mut stream = UnixStream::connect(&launch.socket).expect("table listens");
        let line = serde_json::to_string(&Request::Runs {
            key: launch.key.clone(),
        })
        .expect("JSON");
        writeln!(stream, "{line}").expect("write runs");
        stream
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
    let names = ["Ada", "Lucian Vale", "Hedvig Storm", "Casimir Roth"].map(str::to_owned);
    let evening = Evening::live(names, Seat::A, Seed::recorded(1), Seed::recorded(2));
    Question {
        number,
        seat,
        session: 1,
        asks: Asks::Speak,
        view: evening.view(seat).expect("view"),
        since: Vec::new(),
        said: Vec::new(),
        awaited: [].into(),
        going_home: [].into(),
        introductions: BTreeMap::new(),
        recalls: None,
        may_be_from: None,
    }
}

#[test]
fn wanted_rests_on_having_a_place_in_either_order() {
    let mut h = Harness::new();
    h.seats.call(Seat::B, Duration::ZERO);
    let lucian = h.wait_launch(0);
    h.seats.call(Seat::D, Duration::ZERO);
    let casimir = h.wait_launch(1);

    // Order 1: Wanted before Runs.
    assert!(matches!(
        h.ask(
            &lucian.socket,
            &Request::Wanted {
                key: lucian.key.clone()
            }
        ),
        Told::Wanted
    ));
    let mut lucian_runs = h.send_runs(&lucian);
    h.pump_briefly();
    assert!(matches!(
        h.ask(
            &lucian.socket,
            &Request::Wanted {
                key: lucian.key.clone()
            }
        ),
        Told::Wanted
    ));

    // Order 2: Runs before Wanted.
    let mut casimir_runs = h.send_runs(&casimir);
    h.pump_briefly();
    assert!(matches!(
        h.ask(
            &casimir.socket,
            &Request::Wanted {
                key: casimir.key.clone()
            }
        ),
        Told::Wanted
    ));

    // An unknown key is not wanted.
    assert!(matches!(
        h.ask(
            &lucian.socket,
            &Request::Wanted {
                key: "unknown".to_owned()
            }
        ),
        Told::Refused { .. }
    ));

    // Taking back a seat after the yes still closes its client, in both orders.
    h.seats.goes_home(Seat::B);
    h.seats.goes_home(Seat::D);
    h.wait_closed(&mut lucian_runs);
    h.wait_closed(&mut casimir_runs);

    // Afterwards, Wanted answers no.
    assert!(matches!(
        h.ask(
            &lucian.socket,
            &Request::Wanted {
                key: lucian.key.clone()
            }
        ),
        Told::Refused { .. }
    ));
    assert!(matches!(
        h.ask(
            &casimir.socket,
            &Request::Wanted {
                key: casimir.key.clone()
            }
        ),
        Told::Refused { .. }
    ));

    // Taking back a seat after Wanted said yes, even before Runs arrives, still closes Runs.
    h.seats.call(Seat::B, Duration::ZERO);
    let lucian_again = h.wait_launch(2);
    assert!(matches!(
        h.ask(
            &lucian_again.socket,
            &Request::Wanted {
                key: lucian_again.key.clone()
            }
        ),
        Told::Wanted
    ));
    h.seats.goes_home(Seat::B);
    let mut late_runs = h.send_runs(&lucian_again);
    h.wait_closed(&mut late_runs);
}

#[test]
fn a_session_going_on_in_a_new_client_is_wanted_until_taken_back() {
    let mut h = Harness::new();
    h.seats.call(Seat::C, Duration::ZERO);
    // Codex checks readiness without starting a client yet; ask triggers start.
    let deadline = Instant::now() + NEVER;
    while !h
        .seats
        .news(Duration::ZERO)
        .contains(&(Seat::C, News::Here))
    {
        assert!(Instant::now() < deadline, "Hedvig never became ready");
        let _ = h.rung.recv_timeout(Duration::from_millis(20));
    }
    h.seats.ask(&speak_question(Seat::C, 1), Duration::ZERO);
    let hedvig = h.wait_launch(0);

    // First client runs, joins, and waits so the session sits at the table.
    let first_runs = h.send_runs(&hedvig);
    let Told::Joined { identity } = h.ask(
        &hedvig.socket,
        &Request::Join {
            key: hedvig.key.clone(),
        },
    ) else {
        panic!("Hedvig did not join");
    };
    let mut wait_stream = UnixStream::connect(&hedvig.socket).expect("connect");
    writeln!(
        wait_stream,
        "{}",
        serde_json::to_string(&Request::Wait { identity }).unwrap()
    )
    .unwrap();
    h.pump_briefly();

    // First client crashes; LiveSeats reports News::Ended while the session keeps its place.
    let _ = first_runs.shutdown(Shutdown::Both);
    let _ = wait_stream.shutdown(Shutdown::Both);
    let deadline = Instant::now() + NEVER;
    loop {
        if h.seats
            .news(Duration::ZERO)
            .contains(&(Seat::C, News::Ended { session: 1 }))
        {
            break;
        }
        assert!(Instant::now() < deadline, "never heard Ended");
        let _ = h.rung.recv_timeout(Duration::from_millis(50));
    }

    // Owner wakes the same session in a new client. Wanted says yes before and after Runs.
    h.seats.wake(Seat::C, Wake::SameSession, Duration::ZERO);
    let continued = h.wait_launch(1);
    assert_eq!(continued.key, hedvig.key, "same session reuses its key");
    assert!(matches!(
        h.ask(
            &continued.socket,
            &Request::Wanted {
                key: continued.key.clone()
            }
        ),
        Told::Wanted
    ));
    let mut second_runs = h.send_runs(&continued);
    h.pump_briefly();
    assert!(matches!(
        h.ask(
            &continued.socket,
            &Request::Wanted {
                key: continued.key.clone()
            }
        ),
        Told::Wanted
    ));

    // Taking the seat back closes the continued client and turns Wanted to no.
    h.seats.goes_home(Seat::C);
    h.wait_closed(&mut second_runs);
    assert!(matches!(
        h.ask(
            &continued.socket,
            &Request::Wanted {
                key: continued.key.clone()
            }
        ),
        Told::Refused { .. }
    ));
}

#[test]
fn no_wanted_start_is_turned_away_when_runs_and_wanted_race() {
    let mut h = Harness::new();
    for round in 0..24 {
        h.seats.call(Seat::B, Duration::ZERO);
        let launch = h.wait_launch(round);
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
                let mut stream = UnixStream::connect(&socket).expect("connect runs");
                writeln!(
                    stream,
                    "{}",
                    serde_json::to_string(&Request::Runs { key }).unwrap()
                )
                .unwrap();
                stream
            }
        });
        let wanted_thread = std::thread::spawn(move || {
            if runs_first {
                std::thread::sleep(Duration::from_millis(2));
            }
            let mut stream = UnixStream::connect(&socket).expect("connect wanted");
            writeln!(
                stream,
                "{}",
                serde_json::to_string(&Request::Wanted { key }).unwrap()
            )
            .unwrap();
            let mut answer = String::new();
            BufReader::new(stream).read_line(&mut answer).unwrap();
            serde_json::from_str::<Told>(&answer).unwrap()
        });
        let deadline = Instant::now() + NEVER;
        while !wanted_thread.is_finished() || !run_thread.is_finished() {
            let _ = h.seats.news(Duration::ZERO);
            assert!(Instant::now() < deadline, "round {round} stalled");
            let _ = h.rung.recv_timeout(Duration::from_millis(10));
        }
        let told = wanted_thread.join().unwrap();
        assert!(
            matches!(told, Told::Wanted),
            "round {round} (runs_first={runs_first}) turned away wanted start: {told:?}"
        );
        let _keep_runs = run_thread.join().unwrap();
    }
}

/// A client starter that pauses before asking `Wanted`, so the test can take the seat back while
/// the start is in flight, and then lets it ask `Wanted` and fail as an ended launch.
#[derive(Clone, Default)]
struct PausedStart {
    state: Arc<(Mutex<PausedState>, Condvar)>,
}

#[derive(Default)]
struct PausedState {
    /// Launches paused inside `start`, waiting for release.
    paused: Vec<Launch>,
    /// Keys allowed to proceed past the pause.
    released: Vec<String>,
    /// Keys for which a client would have started (i.e. `Wanted` returned yes).
    ran: Vec<String>,
    /// Keys for which `start` finished after `Wanted` returned no.
    refused_by_table: Vec<String>,
}

impl PausedStart {
    fn wait_paused(&self, seats: &mut LiveSeats, index: usize) -> Launch {
        let deadline = Instant::now() + NEVER;
        loop {
            let _ = seats.news(Duration::ZERO);
            let guard = self.state.0.lock().unwrap();
            if let Some(launch) = guard.paused.get(index).cloned() {
                return launch;
            }
            drop(guard);
            assert!(Instant::now() < deadline, "start {index} never paused");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn release(&self, key: &str) {
        let mut guard = self.state.0.lock().unwrap();
        guard.released.push(key.to_owned());
        self.state.1.notify_all();
    }

    fn wait_refused(&self, seats: &mut LiveSeats, key: &str) -> Vec<(Seat, News)> {
        let deadline = Instant::now() + NEVER;
        let mut collected = Vec::new();
        loop {
            collected.extend(seats.news(Duration::ZERO));
            if self
                .state
                .0
                .lock()
                .unwrap()
                .refused_by_table
                .iter()
                .any(|it| it == key)
            {
                // Drain one more time so any news queued by the worker thread would show up.
                std::thread::sleep(Duration::from_millis(20));
                collected.extend(seats.news(Duration::ZERO));
                return collected;
            }
            assert!(Instant::now() < deadline, "unwanted start never finished");
            std::thread::sleep(Duration::from_millis(10));
        }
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
        // Open Runs before preparing, just as `live_seats::launch` does.
        let mut runs = UnixStream::connect(&launch.socket).expect("connect runs");
        writeln!(
            runs,
            "{}",
            serde_json::to_string(&Request::Runs {
                key: launch.key.clone()
            })
            .unwrap()
        )
        .unwrap();
        // Pause while "preparing" so the test can take the seat back.
        {
            let mut guard = self.state.0.lock().unwrap();
            guard.paused.push(launch.clone());
            guard = self
                .state
                .1
                .wait_while(guard, |s| !s.released.contains(&launch.key))
                .unwrap();
            drop(guard);
        }
        // Now ask Wanted on its own connection.
        let mut ask = UnixStream::connect(&launch.socket).expect("connect wanted");
        writeln!(
            ask,
            "{}",
            serde_json::to_string(&Request::Wanted {
                key: launch.key.clone()
            })
            .unwrap()
        )
        .unwrap();
        let mut answer = String::new();
        let _ = BufReader::new(ask).read_line(&mut answer);
        let ok = matches!(serde_json::from_str::<Told>(&answer), Ok(Told::Wanted));
        let mut guard = self.state.0.lock().unwrap();
        if ok {
            guard.ran.push(launch.key.clone());
            Ok(Arc::new(NoOp))
        } else {
            guard.refused_by_table.push(launch.key.clone());
            Err(why::ended(launch.client()))
        }
    }
}

#[test]
fn an_unwanted_start_tells_the_owner_nothing() {
    let data = tempfile::tempdir().expect("a folder");
    let rooms = Rooms {
        data: data.path().to_owned(),
        evening: "unwanted-news".to_owned(),
    };
    let member = |name: &str, client| Member {
        name: name.to_owned(),
        client,
        brief: format!("{name} plays patiently."),
        faces: vec![Expression::AtEase],
    };
    let members = [
        (Seat::B, member("Lucian Vale", Client::ClaudeCode)),
        (Seat::C, member("Hedvig Storm", Client::Codex)),
        (Seat::D, member("Casimir Roth", Client::ClaudeCode)),
    ];
    let clients = PausedStart::default();
    let mut seats = LiveSeats::new(rooms, members.into(), Arc::new(clients.clone()));

    // 1. Seat B is called, then taken back by goes_home while starting: no news reaches the owner.
    seats.call(Seat::B, Duration::ZERO);
    let first = clients.wait_paused(&mut seats, 0);
    seats.goes_home(Seat::B);
    clients.release(&first.key);
    let news = clients.wait_refused(&mut seats, &first.key);
    assert!(
        news.is_empty(),
        "owner heard news of unwanted start: {news:?}"
    );

    // 2. Seat B is called, then replaced by another call before the first finishes:
    //    the first is refused silently and only the replacement arrives as Here.
    seats.call(Seat::B, Duration::ZERO);
    let replaced = clients.wait_paused(&mut seats, 1);
    seats.call(Seat::B, Duration::ZERO);
    let replacement = clients.wait_paused(&mut seats, 2);
    clients.release(&replaced.key);
    let news = clients.wait_refused(&mut seats, &replaced.key);
    assert!(
        news.is_empty(),
        "replaced start told the owner something: {news:?}"
    );
    clients.release(&replacement.key);
    let deadline = Instant::now() + NEVER;
    let mut arrived = Vec::new();
    while !arrived.contains(&(Seat::B, News::Here)) {
        arrived.extend(seats.news(Duration::ZERO));
        assert!(Instant::now() < deadline, "replacement never arrived");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        !arrived
            .iter()
            .any(|(_, n)| matches!(n, News::TurnedAway(_))),
        "never shows as unable to come: {arrived:?}"
    );

    // 3. Leaving right after sitting down while Codex starts: no news reaches the owner.
    seats.call(Seat::C, Duration::ZERO);
    let deadline = Instant::now() + NEVER;
    while !seats.news(Duration::ZERO).contains(&(Seat::C, News::Here)) {
        assert!(Instant::now() < deadline, "Hedvig never became ready");
        std::thread::sleep(Duration::from_millis(10));
    }
    seats.ask(&speak_question(Seat::C, 1), Duration::ZERO);
    let codex_start = clients.wait_paused(&mut seats, 3);
    seats.goes_home(Seat::C);
    clients.release(&codex_start.key);
    let news = clients.wait_refused(&mut seats, &codex_start.key);
    assert!(
        news.is_empty(),
        "leaving while Codex started told the owner something: {news:?}"
    );

    // 4. A fresh Codex session starts and is cancelled by stop_waking before Wanted: no news.
    seats.wake(Seat::C, Wake::FreshSession(2), Duration::ZERO);
    let fresh = clients.wait_paused(&mut seats, 4);
    seats.stop_waking(Seat::C);
    clients.release(&fresh.key);
    let news = clients.wait_refused(&mut seats, &fresh.key);
    assert!(
        news.is_empty(),
        "cancelled fresh start told the owner something: {news:?}"
    );

    // 5. A fresh session is replaced by a newer fresh session while starting: no news of the old
    //    one, and the newer one is wanted.
    seats.wake(Seat::C, Wake::FreshSession(3), Duration::ZERO);
    let old_fresh = clients.wait_paused(&mut seats, 5);
    seats.wake(Seat::C, Wake::FreshSession(4), Duration::ZERO);
    let new_fresh = clients.wait_paused(&mut seats, 6);
    clients.release(&old_fresh.key);
    let news = clients.wait_refused(&mut seats, &old_fresh.key);
    assert!(
        news.is_empty(),
        "replaced fresh session told the owner something: {news:?}"
    );
    clients.release(&new_fresh.key);
    let deadline = Instant::now() + NEVER;
    loop {
        let _ = seats.news(Duration::ZERO);
        if clients.state.0.lock().unwrap().ran.contains(&new_fresh.key) {
            break;
        }
        assert!(Instant::now() < deadline, "newer fresh session never ran");
        std::thread::sleep(Duration::from_millis(10));
    }

    let state = clients.state.0.lock().unwrap();
    assert_eq!(state.ran, [replacement.key, new_fresh.key]);
}
