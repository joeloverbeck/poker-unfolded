//! What the program does as the owner's clients run it, and not the owner: it launches a client in
//! the window that was opened for it, and it serves the tools of that client's session.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;

use serde_json::Value;
use unfolded_agent_players::client::Unanswered;
use unfolded_client_launch::{Launcher, RunError, Start};
use unfolded_client_terminals::Terminals;
use unfolded_tool_server::{Answer, Cancelled, Offer, Protocol, Record, Served, Server, Unserved};

use crate::clients::launcher;
use crate::desk::{CLOSED, Request, Told};
use crate::launch::Launch;
use crate::profile::{GAME, MARKER};
use crate::{tools, why};

/// Runs the client of the session whose launch stands in `file`, in this terminal, until it ends or
/// the table closes it. `start` says whether it is fresh or continued. `program` is this program.
/// `data` is the folder with the clients' homes.
///
/// Once the session is prepared, it asks the table whether this start is still wanted, and runs the
/// client only on a yes. The table hears that the client runs, and hears its end, by the call that
/// this keeps open.
pub fn launch(file: &Path, start: Start, program: &Path, data: &Path) -> Result<(), String> {
    launch_with(file, start, program, &launcher(data))
}

fn launch_with(
    file: &Path,
    start: Start,
    program: &Path,
    launcher: &Launcher,
) -> Result<(), String> {
    let launch = Launch::read(file)?;
    // A client is only started for a table that is there.
    let table = runs(&launch).map_err(|error| format!("The table is gone: {error}"))?;
    let session = launcher.start(launch.client(), &launch.seat(program), start);
    let session = session.map_err(|found| {
        let why = why::not_ready(&found, "the-side-pot");
        format!("{} {}", why.why, why.remedy)
    })?;
    if !wanted(&launch) {
        return Err("The table wants no client for this session any more.".to_owned());
    }
    if let Some(line) = session.typed {
        println!("{MARKER}{line}");
    }
    let terminals = Terminals::of(&launch.terminals);
    std::thread::spawn(move || {
        // Whatever comes, and also the end of the table, means that the client is to be closed.
        let _ = BufReader::new(table).read_line(&mut String::new());
        terminals.close(&[launch.window]);
    });
    session.run().map(drop).map_err(|error| match error {
        RunError::Record { error, .. } => format!("The session could not be recorded: {error}"),
        error => format!("{error:?}"),
    })
}

/// Whether the table still wants a client for this session.
fn wanted(launch: &Launch) -> bool {
    let asked = || -> std::io::Result<Told> {
        let key = launch.key.clone();
        let table = send(launch, &Request::Wanted { key })?;
        let mut answer = String::new();
        BufReader::new(table).read_line(&mut answer)?;
        serde_json::from_str(&answer).map_err(std::io::Error::from)
    };
    matches!(asked(), Ok(Told::Wanted))
}

/// Tells the table that this session's client runs, for as long as the connection is open.
fn runs(launch: &Launch) -> std::io::Result<UnixStream> {
    let key = launch.key.clone();
    send(launch, &Request::Runs { key })
}

/// Sends one request line to the table on a connection of its own.
fn send(launch: &Launch, request: &Request) -> std::io::Result<UnixStream> {
    let mut line = serde_json::to_string(request)?;
    line.push('\n');
    let mut table = UnixStream::connect(&launch.socket)?;
    table.write_all(line.as_bytes())?;
    Ok(table)
}

/// Serves the tools of the session whose launch stands in `file`, on standard input and output,
/// until its client ends. It serves only the session that was admitted after its client passed every
/// check.
pub fn serve(file: &Path) -> Result<(), String> {
    let launch = Launch::read(file)?;
    server(&launch).run().map_err(|error| match error {
        Unserved::NotAdmitted => "This is for the clients that the table starts itself.".to_owned(),
        error => error.to_string(),
    })
}

/// The tool server of one session.
pub(crate) fn server(launch: &Launch) -> Server<Call> {
    Server {
        offer: Offer {
            name: GAME.server.to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            instructions: "The table at which you sit tonight.".to_owned(),
            tools: tools::offered(launch),
        },
        protocol: Call {
            key: launch.key.clone(),
        },
        socket: launch.socket.clone(),
        record: Record::of(&launch.folder),
        served: Served::launched(launch.client(), GAME.admission),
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
            Told::Wanted => Err("The table gave no answer.".to_owned()),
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
            Told::Joined { .. } | Told::Wanted => {
                Answer::Refused("The table gave no answer.".to_owned())
            }
        }
    }

    fn unanswered(&self, _: &Unanswered<Cancelled>) -> String {
        CLOSED.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::process::Command;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, UNIX_EPOCH};

    use running_evening::Expressions;
    use unfolded_client_launch::{Client, Machine, admission_path, started_path};

    use super::*;
    use crate::launch::Rooms;

    const CHILD_LAUNCH: &str = "POKER_SERVE_TEST_LAUNCH";

    /// A stand-in machine inside a temporary folder so `launcher.start` never touches `/tmp` or
    /// the owner's real clients.
    struct StandInMachine {
        dir: tempfile::TempDir,
        launcher: Launcher,
        ran_marker: PathBuf,
    }

    impl StandInMachine {
        fn new() -> Self {
            let dir = tempfile::Builder::new()
                .prefix("s")
                .tempdir()
                .expect("tempdir");
            let [bin, home, data, tmp] = ["bin", "home", "data", "tmp"].map(|name| {
                let path = dir.path().join(name);
                fs::create_dir(&path).expect("dir");
                path
            });
            let _ = tmp;
            let ran_marker = dir.path().join("ran");

            let claude = format!(
                r#"#!/bin/sh
case "$1" in
  --version) printf '%s (Claude Code)\n' '{}' ;;
  auth)
    printf '{{"loggedIn": true, "authMethod": "claude.ai", "apiProvider": "firstParty", "subscriptionType": "max", "configDirectory": "%s"}}\n' "$CLAUDE_CONFIG_DIR" ;;
  *) printf 'ran\n' >> '{}' ;;
esac
"#,
                GAME.claude_code.version,
                ran_marker.display()
            );
            let codex_models = format!(
                r#"{{"models": [{{"slug": "{}", "display_name": "GPT", "tool_mode": "code_mode_only", "apply_patch_tool_type": "freeform", "supports_search_tool": true, "experimental_supported_tools": ["clock"]}}]}}"#,
                GAME.codex.model
            );
            let codex = format!(
                r#"#!/bin/sh
case "$1" in
  --version) printf 'codex-cli %s\n' '{}' ;;
  login) printf 'Logged in using ChatGPT\n' >&2 ;;
  debug) printf '%s\n' '{}' ;;
  *) printf 'ran\n' >> '{}' ;;
esac
"#,
                GAME.codex.version,
                codex_models,
                ran_marker.display()
            );
            for (name, script) in [("claude", claude), ("codex", codex)] {
                let path = bin.join(name);
                fs::write(&path, script).expect("write script");
                fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod");
            }

            let env = [
                ("PATH", bin.display().to_string()),
                ("HOME", home.display().to_string()),
            ]
            .map(|(k, v)| (OsString::from(k), OsString::from(v)))
            .into();
            let launcher = Launcher {
                game: GAME,
                machine: Machine {
                    env,
                    root: dir.path().to_owned(),
                    data,
                },
            };
            let at = UNIX_EPOCH + Duration::from_secs(1_798_000_000);
            for client in Client::ALL {
                launcher.confirm_no_charges(client, at).expect("confirm");
                launcher.record_check(client, at).expect("record");
            }
            Self {
                dir,
                launcher,
                ran_marker,
            }
        }

        fn make_launch(&self, name: &str, client: Client) -> Launch {
            let rooms = Rooms {
                data: self.launcher.machine.data.clone(),
                evening: "e".to_owned(),
            };
            rooms.make().expect("rooms");
            let launch = Launch::new(
                &rooms,
                (name, 1),
                client,
                "You play a member.".to_owned(),
                &Expressions::default(),
            )
            .expect("launch");
            launch.write().expect("write launch");
            launch
        }

        fn runtime_entries(&self) -> Vec<PathBuf> {
            fs::read_dir(self.dir.path().join("tmp"))
                .expect("tmp")
                .flatten()
                .map(|entry| entry.path())
                .collect()
        }
    }

    #[derive(Clone)]
    enum WantedReply {
        /// Send this exact line on the `Wanted` connection.
        Line(String),
        /// Accept the `Wanted` connection, read the request, and close without replying.
        DropConnection,
        /// Stop listening immediately after receiving `Runs` (table closed before `Wanted`).
        CloseBeforeWanted,
    }

    impl WantedReply {
        fn told(told: &Told) -> Self {
            Self::Line(serde_json::to_string(told).expect("Told is JSON"))
        }
    }

    #[derive(Debug)]
    struct SeenRequest {
        line: String,
        admitted: bool,
    }

    type SeenRequests = Arc<Mutex<Vec<SeenRequest>>>;

    /// Runs a small Unix-socket stand-in table that accepts `Runs`, answers the next `Wanted`
    /// request according to `reply`, and then holds `Runs` open briefly until the client finishes.
    fn stand_in_table(
        socket: &Path,
        admission: PathBuf,
        reply: WantedReply,
    ) -> (SeenRequests, std::thread::JoinHandle<()>) {
        let _ = fs::remove_file(socket);
        let listener = UnixListener::bind(socket).expect("bind socket");
        listener.set_nonblocking(true).expect("nonblocking");
        let accept = |listener: &UnixListener| -> Option<UnixStream> {
            let deadline = std::time::Instant::now() + Duration::from_secs(3);
            while std::time::Instant::now() < deadline {
                match listener.accept() {
                    Ok((stream, _)) => {
                        stream.set_nonblocking(false).expect("blocking");
                        return Some(stream);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => return None,
                }
            }
            None
        };
        let seen = Arc::new(Mutex::new(Vec::new()));
        let seen_thread = Arc::clone(&seen);
        let socket_path = socket.to_owned();
        let handle = std::thread::spawn(move || {
            // First connection: Runs.
            let Some(runs_stream) = accept(&listener) else {
                return;
            };
            let mut runs_line = String::new();
            let _ = BufReader::new(&runs_stream).read_line(&mut runs_line);
            seen_thread.lock().unwrap().push(SeenRequest {
                line: runs_line.trim().to_owned(),
                admitted: admission.exists(),
            });

            if matches!(reply, WantedReply::CloseBeforeWanted) {
                drop(runs_stream);
                drop(listener);
                let _ = fs::remove_file(&socket_path);
                return;
            }

            // Second connection: Wanted.
            let Some(mut wanted_stream) = accept(&listener) else {
                return;
            };
            let mut wanted_line = String::new();
            let _ = BufReader::new(&wanted_stream).read_line(&mut wanted_line);
            seen_thread.lock().unwrap().push(SeenRequest {
                line: wanted_line.trim().to_owned(),
                admitted: admission.exists(),
            });
            match reply {
                WantedReply::Line(line) => {
                    let _ = writeln!(wanted_stream, "{line}");
                }
                WantedReply::DropConnection => {}
                WantedReply::CloseBeforeWanted => unreachable!(),
            }
            drop(wanted_stream);
            let mut buf = [0u8; 1];
            let _ = runs_stream.set_read_timeout(Some(Duration::from_millis(200)));
            let _ = std::io::Read::read(&mut &runs_stream, &mut buf);
        });
        (seen, handle)
    }

    /// Runs `launch_with` in a dedicated child process when `Session::run` will execute, so its
    /// `SIGINT`/`SIGQUIT`/`SIGHUP` ignore and closer thread never outlive or alter the test runner.
    #[test]
    fn runs_wanted_launch_in_child() {
        let Ok(spec) = std::env::var(CHILD_LAUNCH) else {
            return;
        };
        let [how, root, data, file]: [String; 4] =
            serde_json::from_str(&spec).expect("valid launch spec");
        let start = Launch::start_named(&how).expect("start");
        let root = PathBuf::from(root);
        let env = [
            ("PATH", root.join("bin").display().to_string()),
            ("HOME", root.join("home").display().to_string()),
        ]
        .map(|(k, v)| (OsString::from(k), OsString::from(v)))
        .into();
        let launcher = Launcher {
            game: GAME,
            machine: Machine {
                env,
                root,
                data: PathBuf::from(data),
            },
        };
        launch_with(
            Path::new(&file),
            start,
            Path::new("/opt/the-side-pot"),
            &launcher,
        )
        .expect("wanted launch succeeds");
    }

    /// Issue #276: "The tool for answering asks for the standing face with every answer", and
    /// "lists only those of this member that can stand, and says that it may be the very face of
    /// the line."
    #[test]
    fn the_tool_for_answering_lists_the_faces_that_can_stand() {
        let machine = StandInMachine::new();
        let launch = machine.make_launch("a-1", Client::ClaudeCode);
        let offered = server(&launch).offer.tools;
        let answer = offered.iter().find(|it| it.name == tools::ANSWER);
        let arguments = &answer.expect("the tool for answering").arguments;
        let required = arguments["required"].as_array().expect("a list");
        assert!(required.iter().any(|it| it == "face_from_then_on"));
        let lists = |field: &str, face: &str| {
            let faces = arguments["properties"][field]["enum"].as_array();
            faces.expect("a list").iter().any(|it| it == face)
        };
        for (face, can_stand) in [
            ("at ease", true),
            ("sad", true),
            ("laughing", false),
            ("surprised", false),
            ("sincere", false),
        ] {
            assert!(lists("face", face), "{face}");
            assert_eq!(lists("face_from_then_on", face), can_stand, "{face}");
        }
        let says = arguments["properties"]["face_from_then_on"]["description"].as_str();
        assert!(
            says.expect("words")
                .contains("the very face that you spoke with")
        );
    }

    #[test]
    fn launch_asks_wanted_after_preparing_and_runs_only_on_yes_for_fresh_and_continued() {
        let exe = std::env::current_exe().expect("test executable");
        for (client, start, how, name) in [
            (Client::ClaudeCode, Start::Fresh, "fresh", "lucian"),
            (Client::Codex, Start::Fresh, "fresh", "hedvig"),
            (Client::ClaudeCode, Start::Continued, "continued", "casimir"),
            (Client::Codex, Start::Continued, "continued", "petronella"),
        ] {
            let machine = StandInMachine::new();
            let launch = machine.make_launch(name, client);
            let (seen, server) = stand_in_table(
                &launch.socket,
                admission_path(&launch.folder),
                WantedReply::told(&Told::Wanted),
            );

            let spec = serde_json::to_string(&[
                how.to_owned(),
                machine.dir.path().display().to_string(),
                machine.launcher.machine.data.display().to_string(),
                launch.file().display().to_string(),
            ])
            .expect("JSON");
            let output = Command::new(&exe)
                .args(["--exact", "serve::tests::runs_wanted_launch_in_child"])
                .env(CHILD_LAUNCH, spec)
                .output()
                .expect("run child launch");
            assert!(
                output.status.success(),
                "{client:?} {start:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            server.join().expect("server");

            let requests = seen.lock().unwrap();
            assert_eq!(requests.len(), 2, "{client:?} {start:?}: {requests:?}");
            assert!(requests[0].line.contains(r#""op":"runs""#));
            assert!(
                !requests[0].admitted,
                "{client:?} {start:?}: Runs comes before session preparation"
            );
            assert!(requests[1].line.contains(r#""op":"wanted""#));
            assert!(
                requests[1].admitted,
                "{client:?} {start:?}: Wanted must be asked after session preparation completed"
            );
            assert!(
                machine.ran_marker.exists(),
                "{client:?} {start:?}: client should have run"
            );
            assert!(
                started_path(&launch.folder).exists(),
                "{client:?} {start:?}: start should be recorded"
            );
            assert!(
                machine.runtime_entries().is_empty(),
                "{client:?} {start:?}: runtime folder should be removed"
            );
        }
    }

    #[test]
    fn launch_does_not_run_client_when_taken_back_closed_missing_or_unreadable() {
        let taken_back = WantedReply::told(&Told::Refused {
            words: "taken back".to_owned(),
        });
        let cases: &[(&str, Client, Start, Option<WantedReply>)] = &[
            ("no-table", Client::Codex, Start::Fresh, None),
            (
                "taken-back-fresh-codex",
                Client::Codex,
                Start::Fresh,
                Some(taken_back.clone()),
            ),
            (
                "taken-back-fresh-claude",
                Client::ClaudeCode,
                Start::Fresh,
                Some(taken_back.clone()),
            ),
            (
                "taken-back-continued-codex",
                Client::Codex,
                Start::Continued,
                Some(taken_back.clone()),
            ),
            (
                "taken-back-continued-claude",
                Client::ClaudeCode,
                Start::Continued,
                Some(taken_back),
            ),
            (
                "table-closed-before-wanted",
                Client::Codex,
                Start::Fresh,
                Some(WantedReply::CloseBeforeWanted),
            ),
            (
                "table-closed-during-wanted",
                Client::Codex,
                Start::Fresh,
                Some(WantedReply::DropConnection),
            ),
            (
                "unreadable-json",
                Client::Codex,
                Start::Fresh,
                Some(WantedReply::Line("not json at all".to_owned())),
            ),
            (
                "empty-answer",
                Client::Codex,
                Start::Fresh,
                Some(WantedReply::Line(String::new())),
            ),
            (
                "wrong-status-told",
                Client::Codex,
                Start::Fresh,
                Some(WantedReply::told(&Told::Told {
                    words: "wanted".to_owned(),
                })),
            ),
            (
                "wrong-status-joined",
                Client::Codex,
                Start::Fresh,
                Some(WantedReply::told(&Told::Joined {
                    identity: "1".to_owned(),
                })),
            ),
        ];

        for (label, client, start, reply) in cases {
            let machine = StandInMachine::new();
            let launch = machine.make_launch(label, *client);
            let server = reply
                .as_ref()
                .map(|r| stand_in_table(&launch.socket, admission_path(&launch.folder), r.clone()));

            let result = launch_with(
                &launch.file(),
                *start,
                Path::new("/opt/the-side-pot"),
                &machine.launcher,
            );
            assert!(result.is_err(), "{label}: expected refusal, got {result:?}");
            assert!(
                !machine.ran_marker.exists(),
                "{label}: client must not have run"
            );
            assert!(
                !started_path(&launch.folder).exists(),
                "{label}: start must not be recorded"
            );
            assert!(
                machine.runtime_entries().is_empty(),
                "{label}: runtime folder must be cleaned up"
            );
            if reply.is_some() {
                assert!(
                    admission_path(&launch.folder).exists(),
                    "{label}: session should have been prepared before asking wanted"
                );
            }
            if let Some((_, handle)) = server {
                handle.join().expect("server");
            }
        }
    }
}
