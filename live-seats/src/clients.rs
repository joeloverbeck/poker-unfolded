//! The official clients that play the members. Each session's client runs in a window of its own that
//! nobody has to look at.
//!
//! The evening speaks to them through [`Clients`] and [`Running`]. There is one real kind,
//! [`Official`]. The only others are the stand-ins of the tests.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use running_evening::TurnedAway;
use unfolded_client_launch::{Client, Launcher, Machine, start_of};
use unfolded_client_terminals::{Arriving, Heard, Missing, NotWoken, Terminals, Window};

use crate::launch::{Launch, Rooms};
use crate::profile::{GAME, MARKER, RETURNING};
use crate::why;

/// How long a client may take to start and to have its tools.
const TO_START: Duration = Duration::from_secs(60);

/// How long a session may be at work before it is told to go on.
const TO_BE_IDLE: Duration = Duration::from_secs(90);

/// Whether an attempt has been given up.
pub type Stopped<'a> = &'a (dyn Fn() -> bool + Sync);

/// What the evening asks of the clients. Each of these can take a while, so each has a thread of its
/// own. Only `clear` has none: it is over at once, and nothing may start before it.
pub trait Clients: Send + Sync + 'static {
    /// Ends every client that an earlier evening in these rooms has left behind.
    fn clear(&self, rooms: &Rooms);

    /// Whether this client may play now. It asks no model anything.
    fn check(&self, client: Client) -> Result<(), TurnedAway>;

    /// What the owner reads where this client may play and runs, and nothing comes from its session.
    fn silent(&self, client: Client) -> TurnedAway;

    /// Starts a client for the session of this launch, or starts it again where it has run before.
    ///
    /// For a client that starts idle (`client.starts_idle(start)`), this waits until the client has
    /// its tools and holds it at its prompt with nothing sent to a model yet. For a client that
    /// begins at launch (`!client.starts_idle(start)`, such as fresh Codex), this opens its window
    /// and returns the handle at once so the handle is kept even if the session calls the table
    /// immediately; [`Running::begin`] then waits for tools and startup.
    fn start(&self, launch: &Launch, stopped: Stopped) -> Result<Arc<dyn Running>, TurnedAway>;
}

/// What became of telling a running client to go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WentOn {
    /// Its returning line was typed into its window.
    Told,
    /// It stayed at work until the wait ran out, so nothing was typed.
    AtWork,
    /// The attempt was given up before anything was typed, or could not type without knowing that
    /// the client had ended or was at work.
    Stopped,
}

/// A client that has been started for one session, whether it still runs or not.
pub trait Running: Send + Sync {
    /// Gives it its first line if it starts idle, or waits until it has its tools and is up if its
    /// first line went at launch. Returns `Ok(true)` once the line was attempted (or a launch-time
    /// client reached `Up`), and `Ok(false)` if `stopped` cancelled the wait beforehand.
    fn begin(&self, stopped: Stopped) -> Result<bool, TurnedAway>;

    /// Waits for a running client to be idle and tells its session to go on. One that is still at
    /// work is left to finish, and a lost window is reported as ended.
    fn go_on(&self, stopped: Stopped) -> Result<WentOn, TurnedAway>;
}

/// The clients on this computer.
pub struct Official {
    launcher: Launcher,
    /// The program that launches a client and serves its session's tools.
    program: PathBuf,
    /// The same as the owner started it, for the words that they read.
    called: String,
}

/// What checks and starts the clients that have their homes in the folder `data`.
pub(crate) fn launcher(data: &std::path::Path) -> Launcher {
    Launcher {
        game: GAME,
        machine: Machine::this(data),
    }
}

impl Official {
    /// The clients with the homes that they have in the folder `data`.
    pub fn new(data: &std::path::Path, program: PathBuf, called: String) -> Self {
        Official {
            launcher: launcher(data),
            program,
            called,
        }
    }
}

impl Clients for Official {
    fn clear(&self, rooms: &Rooms) {
        Terminals::of(&rooms.terminals()).end();
    }

    fn check(&self, client: Client) -> Result<(), TurnedAway> {
        let found = self.launcher.readiness(client);
        match found.ready() {
            true => Ok(()),
            false => Err(why::not_ready(&found, &self.called)),
        }
    }

    fn silent(&self, client: Client) -> TurnedAway {
        why::silent(client, &self.called)
    }

    fn start(&self, launch: &Launch, stopped: Stopped) -> Result<Arc<dyn Running>, TurnedAway> {
        let client = launch.client();
        let terminals = Terminals::of(&launch.terminals);
        let start = start_of(&launch.folder);
        let launcher = launch.command(&self.program, start);
        let window = Window {
            seat: &launch.window,
            client,
            start,
            folder: &launch.folder,
            launcher: &launcher,
            marker: MARKER,
        };
        let arriving = terminals
            .open(&window)
            .map_err(|error| why::no_window(&error))?;
        let window = InAWindow {
            terminals,
            arriving,
        };
        // A client that waits at its prompt is held there until it is to begin. One that begins at
        // launch starts its session right away, so `begin` waits for it once the handle is kept.
        if client.starts_idle(start) {
            window.arrives(false, stopped)?;
        }
        Ok(Arc::new(window))
    }
}

struct InAWindow {
    terminals: Terminals,
    arriving: Arriving,
}

impl InAWindow {
    /// Hears the client start, and has it `begin` or only waits until it has its tools.
    /// Returns `Ok(true)` when `Heard::Up(_)` (for `begin`) or `Heard::Connected` (otherwise) was
    /// observed, and `Ok(false)` if `stopped` cancelled the wait beforehand.
    fn arrives(&self, begin: bool, stopped: Stopped) -> Result<bool, TurnedAway> {
        let client = self.arriving.client;
        let connected = std::cell::Cell::new(false);
        let mut up = false;
        let mut came = Ok(());
        let enough = || stopped() || (!begin && connected.get());
        self.terminals.arrive(
            &self.arriving,
            TO_START,
            &enough,
            &mut |heard| match heard {
                Heard::Connected => connected.set(true),
                Heard::Up(_) => up = true,
                Heard::Ended => came = Err(why::ended(client)),
                Heard::NotReady(Missing::Tools) => came = Err(why::no_tools(client)),
                Heard::NotReady(_) => came = Err(why::not_up(client)),
                _ => {}
            },
        );
        came.map(|()| if begin { up } else { connected.get() })
    }
}

impl Running for InAWindow {
    fn begin(&self, stopped: Stopped) -> Result<bool, TurnedAway> {
        self.arrives(true, stopped)
    }

    fn go_on(&self, stopped: Stopped) -> Result<WentOn, TurnedAway> {
        let (seat, client) = (&self.arriving.seat, self.arriving.client);
        match self
            .terminals
            .wake_when_idle(seat, client, RETURNING, TO_BE_IDLE, stopped)
        {
            Ok(_) => Ok(WentOn::Told),
            Err(NotWoken::Busy) => Ok(WentOn::AtWork),
            Err(NotWoken::Cancelled) => Ok(WentOn::Stopped),
            Err(NotWoken::Gone) => Err(why::ended(client)),
            Err(_) => Ok(WentOn::Stopped),
        }
    }
}
