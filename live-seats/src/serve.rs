//! What the program does as the owner's clients run it, and not the owner: it launches a client in
//! the window that was opened for it, and it serves the tools of that client's session.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::SystemTime;

use serde_json::Value;
use unfolded_agent_players::client::Unanswered;
use unfolded_client_launch::{Launcher, Machine, admitted};
use unfolded_client_terminals::{Terminals, start_of};
use unfolded_tool_server::{Answer, Cancelled, Offer, Protocol, Record, Server};

use crate::desk::{CLOSED, Request, Told};
use crate::launch::Launch;
use crate::profile::{GAME, MARKER};
use crate::{tools, why};

/// Runs the client of the session whose launch stands in `file`, in this terminal, until it ends or
/// the table closes it. `program` is this program. `data` is the folder with the clients' homes.
///
/// The table hears that the client runs, and hears its end, by the call that this keeps open.
pub fn launch(file: &Path, program: &Path, data: &Path) -> Result<(), String> {
    let launch = Launch::read(file)?;
    // A client is only started for a table that is there.
    let table = runs(&launch).map_err(|error| format!("The table is gone: {error}"))?;
    let launcher = Launcher {
        game: GAME,
        machine: Machine::this(data),
    };
    let start = start_of(&launch.folder);
    let session = launcher.start(launch.client(), &launch.seat(program), start);
    let session = session.map_err(|found| {
        let why = why::not_ready(&found, "the-side-pot");
        format!("{} {}", why.why, why.remedy)
    })?;
    Record::of(&launch.folder)
        .starting(&session.command(), SystemTime::now())
        .map_err(|error| format!("The session could not be recorded: {error}"))?;
    if let Some(line) = session.typed {
        println!("{MARKER}{line}");
    }
    let terminals = Terminals::of(&launch.terminals);
    std::thread::spawn(move || {
        // Whatever comes, and also the end of the table, means that the client is to be closed.
        let _ = BufReader::new(table).read_line(&mut String::new());
        terminals.close(&[launch.window]);
    });
    session
        .run()
        .map(drop)
        .map_err(|error| format!("{error:?}"))
}

/// Tells the table that this session's client runs, for as long as the connection is open.
fn runs(launch: &Launch) -> std::io::Result<UnixStream> {
    let key = launch.key.clone();
    let mut request = serde_json::to_string(&Request::Runs { key })?;
    request.push('\n');
    let mut table = UnixStream::connect(&launch.socket)?;
    table.write_all(request.as_bytes())?;
    Ok(table)
}

/// Serves the tools of the session whose launch stands in `file`, on standard input and output,
/// until its client ends. It serves only the session that was admitted after its client passed every
/// check.
pub fn serve(file: &Path) -> Result<(), String> {
    let launch = Launch::read(file)?;
    let given = std::env::var(GAME.admission).ok();
    if !admitted(launch.client(), &launch.folder, given.as_deref()) {
        return Err("This is for the clients that the table starts itself.".to_owned());
    }
    server(&launch).run().map_err(|error| error.to_string())
}

/// The tool server of one session.
pub(crate) fn server(launch: &Launch) -> Server<Call> {
    Server {
        offer: Offer {
            name: GAME.server.to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            instructions: "The table at which you sit tonight.".to_owned(),
            tools: tools::offered(&launch.faces),
        },
        protocol: Call {
            key: launch.key.clone(),
        },
        socket: launch.socket.clone(),
        record: Record::of(&launch.folder),
    }
}

/// How a session's calls go to the table.
pub(crate) struct Call {
    key: String,
}

impl Call {
    fn line(request: &Request) -> String {
        serde_json::to_string(request).expect("a request is JSON")
    }
}

fn read(answer: &str) -> Told {
    serde_json::from_str(answer).unwrap_or_else(|_| Told::Refused {
        words: "The table gave no answer that can be read.".to_owned(),
    })
}

impl Protocol for Call {
    /// Nothing for the question, and otherwise what the model gave as its answer.
    type Call = Option<Value>;

    fn join(&self) -> String {
        let key = self.key.clone();
        Self::line(&Request::Join { key })
    }

    fn joined(&self, answer: &str) -> Result<String, String> {
        match read(answer) {
            Told::Joined { identity } => Ok(identity),
            Told::Told { words } | Told::Refused { words } | Told::Unseated { words } => Err(words),
        }
    }

    fn leave(&self, identity: &str) -> String {
        let identity = identity.to_owned();
        Self::line(&Request::Leave { identity })
    }

    fn call(&self, tool: &str, arguments: &Value) -> Result<Self::Call, String> {
        Ok((tool == tools::ANSWER).then(|| arguments.clone()))
    }

    fn request(&self, call: &Self::Call, identity: &str) -> String {
        let identity = identity.to_owned();
        Self::line(&match call.clone() {
            None => Request::Wait { identity },
            Some(arguments) => Request::Answer {
                identity,
                arguments,
            },
        })
    }

    fn answer(&self, _: &Self::Call, answer: &str) -> Answer {
        match read(answer) {
            Told::Told { words } => Answer::Told(words),
            Told::Unseated { words } => Answer::Unseated(words),
            Told::Refused { words } => Answer::Refused(words),
            Told::Joined { .. } => Answer::Refused("The table gave no answer.".to_owned()),
        }
    }

    fn unanswered(&self, _: &Unanswered<Cancelled>) -> String {
        CLOSED.to_owned()
    }
}
