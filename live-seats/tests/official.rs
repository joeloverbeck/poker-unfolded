//! End-to-end tests of Poker's real [`Official`] client adapter, `InAWindow`, `Terminals`,
//! `live_seats::launch`, `live_seats::serve`, `Desk`, `LiveSeats`, `Hall` and `RunningEvening`,
//! using local fake `claude` and `codex` clients inside isolated tmux windows and isolated
//! temporary data folders.
//!
//! Skips by default so `scripts/check` stays offline and needs no `tmux`. Run with:
//!
//! ```sh
//! cargo test --locked --package live-seats --test official -- run
//! ```
//!
//! Pass one or more substrings after `run` to run matching scenarios alone.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant, UNIX_EPOCH};

use live_seats::{
    Client, Clients, GAME, Launch, LiveSeats, Member, Official, Request, Rooms, Start, Told,
};
use poker_unfolded::{Action, Card, Choice, Evening, Seat, Seed, StagedDeal, StagedTable};
use poker_words::mark;
use running_evening::{
    Answer, Arrival, Dozing, Expression, Expressions, Hall, Introduction, News, Question, Refused,
    RunningEvening, Seats, Sent, WaitsFor, Wake, Who,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use unfolded_client_launch::{Launcher, Machine, started_path};
use unfolded_client_terminals::Terminals;

const NEVER: Duration = Duration::from_secs(30);
const SIGNAL_TIMEOUT: Duration = Duration::from_secs(120);

const CASES: &[(&str, fn())] = &[
    (
        "hall_lineup_change_and_sit_down_start_each_member_once",
        case_hall_lineup_change_and_sit_down_start_each_member_once,
    ),
    (
        "empty_opening_window_closes_when_game_disappears",
        case_empty_opening_window_closes_when_game_disappears,
    ),
    (
        "wake_cancelled_by_answer_before_typing_counts_once_with_no_reminder",
        case_wake_cancelled_by_answer_before_typing_counts_once_with_no_reminder,
    ),
    (
        "wake_when_idle_sends_one_returning_line_and_requires_host_call_to_recover",
        case_wake_when_idle_sends_one_returning_line_and_requires_host_call_to_recover,
    ),
    (
        "wake_on_busy_client_sends_no_line_and_reports_still_thinking",
        case_wake_on_busy_client_sends_no_line_and_reports_still_thinking,
    ),
    (
        "lost_client_resumes_same_session_and_replaces_with_fresh",
        case_lost_client_resumes_same_session_and_replaces_with_fresh,
    ),
    (
        "unreadable_record_end_credits_no_earlier_requests",
        case_unreadable_record_end_credits_no_earlier_requests,
    ),
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] => {
            println!("official adapter tests: skipped (needs tmux). Run with `-- run`.");
            ExitCode::SUCCESS
        }
        ["launch", how, file] => match Launch::start_named(how) {
            Some(start) => run_launch(Path::new(file), start),
            None => {
                eprintln!("unknown start: {how}");
                ExitCode::FAILURE
            }
        },
        ["seat", file] => match live_seats::serve(Path::new(file)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(why) => {
                eprintln!("{why}");
                ExitCode::FAILURE
            }
        },
        ["fake-client", control, kind, rest @ ..] => {
            run_fake_client(Path::new(control), kind, rest)
        }
        ["lost-game-open", data, seat] => {
            run_lost_game_open(Path::new(data), seat);
            ExitCode::FAILURE
        }
        ["run-case", name] => {
            let Some((_, func)) = CASES.iter().find(|(n, _)| n == name) else {
                eprintln!("unknown case: {name}");
                return ExitCode::FAILURE;
            };
            func();
            ExitCode::SUCCESS
        }
        ["run", filters @ ..] => run_all_cases(filters),
        _ => {
            eprintln!("unexpected arguments: {args:?}");
            ExitCode::FAILURE
        }
    }
}

/// Runs `live_seats::launch` against the isolated data folder derived from the launch's session
/// folder (`<data>/sessions/<evening>/<window>`), never touching the owner's real data folder.
fn run_launch(file: &Path, start: Start) -> ExitCode {
    let launch = match Launch::read(file) {
        Ok(launch) => launch,
        Err(why) => {
            eprintln!("{why}");
            return ExitCode::FAILURE;
        }
    };
    let Some(data) = launch
        .folder
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
    else {
        eprintln!("cannot derive isolated data dir from {:?}", launch.folder);
        return ExitCode::FAILURE;
    };
    let program = std::env::current_exe().expect("test executable");
    match live_seats::launch(file, start, &program, data) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// Runs matching cases in parallel child processes (up to 4 at once), each with its own isolated
/// `TempDir`, `PATH`, `HOME`, `XDG_DATA_HOME`, and tmux server.
fn run_all_cases(filters: &[&str]) -> ExitCode {
    let selected: Vec<&str> = CASES
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| filters.is_empty() || filters.iter().any(|f| name.contains(f)))
        .collect();
    println!("running {} official adapter tests", selected.len());
    let exe = std::env::current_exe().expect("test executable");
    let queue = Arc::new(Mutex::new(selected.into_iter().collect::<Vec<_>>()));
    struct CaseResult {
        ok: bool,
        detail: String,
    }
    let results: Arc<Mutex<Vec<CaseResult>>> = Arc::default();
    let workers = 4.min(queue.lock().unwrap().len().max(1));
    let mut handles = Vec::new();
    for _ in 0..workers {
        let exe = exe.clone();
        let queue = Arc::clone(&queue);
        let results = Arc::clone(&results);
        handles.push(thread::spawn(move || {
            loop {
                let next = {
                    let mut guard = queue.lock().unwrap();
                    if guard.is_empty() {
                        None
                    } else {
                        Some(guard.remove(0))
                    }
                };
                let Some(name) = next else {
                    break;
                };
                let started = Instant::now();
                let output = Command::new(&exe)
                    .args(["run-case", name])
                    .output()
                    .expect("spawn case child");
                let elapsed = started.elapsed();
                let ok = output.status.success();
                let status = if ok { "ok" } else { "FAILED" };
                println!("test {name} ... {status} ({:.1}s)", elapsed.as_secs_f32());
                let detail = if ok {
                    String::new()
                } else {
                    format!(
                        "--- {name} stdout ---\n{}\n--- {name} stderr ---\n{}",
                        String::from_utf8_lossy(&output.stdout),
                        String::from_utf8_lossy(&output.stderr),
                    )
                };
                results.lock().unwrap().push(CaseResult { ok, detail });
            }
        }));
    }
    for handle in handles {
        handle.join().expect("worker");
    }
    let results = results.lock().unwrap();
    let failed: Vec<_> = results.iter().filter(|r| !r.ok).collect();
    for r in &failed {
        eprintln!("{}", r.detail);
    }
    let passed = results.len() - failed.len();
    println!(
        "\nofficial adapter result: {}. {} passed; {} failed",
        if failed.is_empty() { "ok" } else { "FAILED" },
        passed,
        failed.len()
    );
    if failed.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

// ---- Isolated fake client (runs inside real tmux panes via `live_seats::launch`) ----

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct WindowPlan {
    /// If true, show the prompt and wait for `<window>.go.list` before calling `tools/list`.
    #[serde(default)]
    wait_before_list: bool,
    /// Behavior on the first decision this window receives (`"It is your turn."`).
    #[serde(default)]
    on_decision: DecisionPlan,
    /// If true, send three illegal raises in a row so the seat reaches `KeptBeingRefused`.
    #[serde(default)]
    refuse_three_times: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
enum DecisionPlan {
    #[default]
    Normal,
    /// Show `esc to interrupt` working screen, wait for `<window>.go.answer`, then answer and go
    /// to idle prompt.
    BusyThenAnswerAfterSignal,
    /// Show `esc to interrupt` working screen until `<window>.go.idle`, then switch to the idle
    /// prompt, wait for a typed returning line, log it, wait for `<window>.go.recover`, and call
    /// `wait_for_question`.
    BusyThenIdleThenWaitForWake,
    /// Show prompt + `esc to interrupt` (unfolded-tabletop#319 static busy screen) until
    /// `<window>.go.exit` or closed.
    StayBusy,
    /// Show `esc to interrupt` working screen, wait for `<window>.go.exit`, then exit immediately
    /// so the tmux window disappears.
    BusyThenExitOnSignal,
    /// Exit immediately upon receiving the decision (simulates client crash).
    CrashImmediately,
    /// Drop to idle prompt without answering, log any typed wake line, wait for
    /// `<window>.go.stale_answer`, then send a real `answer` tool call through `live_seats::serve`
    /// using this session's previously-joined identity and exit.
    IdleSilentThenStaleAnswer,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
enum ClientEvent {
    Started {
        #[serde(default)]
        cli_prompt: Option<String>,
    },
    Listed,
    Typed {
        line: String,
    },
    Told {
        words: String,
    },
    Busy,
    IdleWaitingWake,
    ReceivedWakeLine {
        line: String,
    },
    StayingBusy,
    IdleSilent,
    StaleAnswerReply {
        words: String,
        is_error: bool,
    },
    Exiting,
}

fn append_event(control: &Path, window: &str, event: &ClientEvent) {
    let path = control.join(format!("{window}.events.jsonl"));
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("open events log");
    writeln!(file, "{}", serde_json::to_string(event).expect("JSON")).expect("write event");
    let _ = file.flush();
}

fn read_events(control: &Path, window: &str) -> Vec<ClientEvent> {
    let path = control.join(format!("{window}.events.jsonl"));
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

fn write_plan(control: &Path, window: &str, plan: &WindowPlan) {
    let path = control.join(format!("{window}.plan.json"));
    let tmp = control.join(format!("{window}.plan.tmp"));
    fs::write(&tmp, serde_json::to_string(plan).expect("JSON")).expect("write plan");
    fs::rename(&tmp, &path).expect("rename plan");
}

fn read_plan(control: &Path, window: &str) -> WindowPlan {
    let path = control.join(format!("{window}.plan.json"));
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn signal_path(control: &Path, window: &str, name: &str) -> PathBuf {
    control.join(format!("{window}.go.{name}"))
}

fn send_signal(control: &Path, window: &str, name: &str) {
    fs::write(signal_path(control, window, name), "go\n").expect("write signal");
}

fn wait_for_signal(control: &Path, window: &str, name: &str) {
    let path = signal_path(control, window, name);
    let deadline = Instant::now() + SIGNAL_TIMEOUT;
    while !path.exists() {
        assert!(
            Instant::now() < deadline,
            "timed out waiting for signal {name:?} on {window}"
        );
        thread::sleep(Duration::from_millis(20));
    }
}

fn run_fake_client(control: &Path, kind: &str, args: &[&str]) -> ExitCode {
    match (kind, args) {
        ("claude", ["--version"]) => {
            println!("{} (Claude Code)", GAME.claude_code.version);
            ExitCode::SUCCESS
        }
        ("claude", ["auth", "status"]) => {
            let dir = std::env::var("CLAUDE_CONFIG_DIR").unwrap_or_default();
            println!(
                "{}",
                json!({
                    "loggedIn": true,
                    "authMethod": "claude.ai",
                    "apiProvider": "firstParty",
                    "subscriptionType": "max",
                    "configDirectory": dir,
                })
            );
            ExitCode::SUCCESS
        }
        ("codex", ["--version"]) => {
            println!("codex-cli {}", GAME.codex.version);
            ExitCode::SUCCESS
        }
        ("codex", ["login", "status"]) => {
            eprintln!("Logged in using ChatGPT");
            ExitCode::SUCCESS
        }
        ("codex", ["debug", ..]) => {
            println!(
                "{}",
                json!({
                    "models": [{
                        "slug": GAME.codex.model,
                        "display_name": "GPT",
                        "tool_mode": "code_mode_only",
                        "apply_patch_tool_type": "freeform",
                        "supports_search_tool": true,
                        "experimental_supported_tools": ["clock"],
                    }]
                })
            );
            ExitCode::SUCCESS
        }
        ("claude", _) => {
            run_fake_session(control, Client::ClaudeCode, args);
            ExitCode::SUCCESS
        }
        ("codex", _) => {
            run_fake_session(control, Client::Codex, args);
            ExitCode::SUCCESS
        }
        _ => ExitCode::FAILURE,
    }
}

/// Discovers the seat's MCP tool server command, arguments, and environment from the real profile
/// files written by `unfolded-client-launch`.
fn discover_mcp_server(
    client: Client,
    args: &[&str],
) -> (PathBuf, Vec<String>, Vec<(String, String)>) {
    match client {
        Client::ClaudeCode => {
            let text = fs::read_to_string("mcp.json").expect("read mcp.json");
            let doc: Value = serde_json::from_str(&text).expect("parse mcp.json");
            let server = &doc["mcpServers"][GAME.server];
            let command = PathBuf::from(server["command"].as_str().expect("mcp command"));
            let srv_args = server["args"]
                .as_array()
                .expect("mcp args")
                .iter()
                .map(|v| v.as_str().expect("arg str").to_owned())
                .collect();
            let env = server["env"]
                .as_object()
                .expect("mcp env")
                .iter()
                .map(|(k, v)| (k.clone(), v.as_str().expect("env str").to_owned()))
                .collect();
            (command, srv_args, env)
        }
        Client::Codex => {
            let profile = args
                .windows(2)
                .find(|w| w[0] == "--profile")
                .map(|w| w[1])
                .expect("codex --profile");
            let home = PathBuf::from(std::env::var("CODEX_HOME").expect("CODEX_HOME"));
            let text = fs::read_to_string(home.join(format!("{profile}.config.toml")))
                .expect("read codex profile");
            let section_header = format!("[mcp_servers.{}]", GAME.server);
            let (_, after) = text
                .split_once(&section_header)
                .expect("mcp_servers section");
            let mut command = None;
            let mut srv_args = None;
            let mut env = Vec::new();
            for line in after.lines().skip(1) {
                let line = line.trim();
                if line.starts_with('[') {
                    break;
                }
                if let Some(rest) = line.strip_prefix("command = ") {
                    let s: String = serde_json::from_str(rest).expect("command string");
                    command = Some(PathBuf::from(s));
                } else if let Some(rest) = line.strip_prefix("args = ") {
                    let a: Vec<String> = serde_json::from_str(rest).expect("args array");
                    srv_args = Some(a);
                } else if let Some(rest) = line.strip_prefix("env = ") {
                    env.extend(parse_toml_inline_string_table(rest));
                }
            }
            (
                command.expect("codex mcp command"),
                srv_args.expect("codex mcp args"),
                env,
            )
        }
    }
}

/// Parses a TOML inline table of string values, such as `{ A = "1", B = "two" }`.
fn parse_toml_inline_string_table(raw: &str) -> Vec<(String, String)> {
    let inner = raw
        .trim()
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .expect("inline env table")
        .trim();
    if inner.is_empty() {
        return Vec::new();
    }
    let mut entries = Vec::new();
    let mut rest = inner;
    while !rest.is_empty() {
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }
        let (key_part, after_eq) = rest.split_once('=').expect("env key = value");
        let key = key_part.trim();
        let key = if key.starts_with('"') {
            serde_json::from_str::<String>(key).expect("quoted env key")
        } else {
            key.to_owned()
        };
        let after_eq = after_eq.trim_start();
        let mut de = serde_json::Deserializer::from_str(after_eq).into_iter::<String>();
        let val = de
            .next()
            .expect("env string value")
            .expect("valid env string value");
        let consumed = de.byte_offset();
        entries.push((key, val));
        rest = after_eq[consumed..].trim_start();
        if let Some(more) = rest.strip_prefix(',') {
            rest = more;
        } else if !rest.is_empty() {
            panic!("unexpected trailing text in TOML inline env table: {rest:?}");
        }
    }
    entries
}

struct McpClient {
    child: std::process::Child,
    stdin: std::process::ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
    next_id: u64,
}

impl McpClient {
    fn spawn(command: &Path, args: &[String], env: &[(String, String)]) -> Self {
        let mut cmd = Command::new(command);
        cmd.args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        for (k, v) in env {
            cmd.env(k, v);
        }
        let mut child = cmd.spawn().expect("spawn MCP tool server");
        let stdin = child.stdin.take().expect("mcp stdin");
        let stdout = BufReader::new(child.stdout.take().expect("mcp stdout"));
        Self {
            child,
            stdin,
            stdout,
            next_id: 1,
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Option<Value> {
        let id = self.next_id;
        self.next_id += 1;
        let msg = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        });
        writeln!(self.stdin, "{msg}").ok()?;
        self.stdin.flush().ok()?;
        let mut line = String::new();
        loop {
            line.clear();
            let read = self.stdout.read_line(&mut line).ok()?;
            if read == 0 {
                return None;
            }
            let val: Value = serde_json::from_str(&line).ok()?;
            if val.get("id").and_then(Value::as_u64) == Some(id) {
                return Some(val);
            }
        }
    }

    fn notify(&mut self, method: &str) {
        let msg = json!({
            "jsonrpc": "2.0",
            "method": method,
        });
        let _ = writeln!(self.stdin, "{msg}");
        let _ = self.stdin.flush();
    }

    fn call_tool_raw(&mut self, name: &str, arguments: Value) -> Option<(String, bool)> {
        let reply = self.request(
            "tools/call",
            json!({
                "name": name,
                "arguments": arguments,
            }),
        )?;
        let text = reply["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let is_error = reply["result"]["isError"].as_bool().unwrap_or(false);
        Some((text, is_error))
    }

    fn call_tool(&mut self, name: &str, arguments: Value) -> Option<String> {
        self.call_tool_raw(name, arguments).map(|(text, _)| text)
    }
}

impl Drop for McpClient {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn draw_idle(client: Client) {
    let prompt = match client {
        Client::ClaudeCode => "\u{276f} ",
        Client::Codex => "\u{203a} ",
    };
    print!("\x1b[2J\x1b[H{prompt}");
    let _ = std::io::stdout().flush();
}

fn draw_busy(client: Client) {
    let prompt = match client {
        Client::ClaudeCode => "\u{276f} ",
        Client::Codex => "\u{203a} ",
    };
    print!("\x1b[2J\x1b[H{prompt}\nWorking (esc to interrupt)\n");
    let _ = std::io::stdout().flush();
}

fn question_number(told: &str) -> u32 {
    if let Some((_, after)) = told.rsplit_once("QUESTION ") {
        after
            .split('\n')
            .next()
            .expect("question line")
            .parse::<u32>()
            .expect("question number after QUESTION")
    } else {
        let (_, after) = told
            .split_once("question ")
            .expect("refusal question number");
        after
            .split(' ')
            .next()
            .expect("question token")
            .parse::<u32>()
            .expect("question number after refusal")
    }
}

fn answer_for(told: &str) -> Value {
    let offered = |action: &&&str| told.contains(&format!("\n- {action}:"));
    let action = match ["check", "call", "buy in"].iter().find(offered) {
        Some(action) => *action,
        None if told.contains("\u{201c}take your seat\u{201d}") => "take your seat",
        None => "speak",
    };
    json!({"question": question_number(told), "action": action})
}

fn run_fake_session(control: &Path, client: Client, args: &[&str]) {
    let cwd = std::env::current_dir().expect("cwd");
    let window = cwd
        .file_name()
        .expect("window name")
        .to_string_lossy()
        .into_owned();
    let is_continued = args.contains(&"--continue") || args.first() == Some(&"resume");
    let cli_prompt = if client == Client::Codex && !is_continued {
        args.last().map(|s| (*s).to_owned())
    } else {
        None
    };

    append_event(
        control,
        &window,
        &ClientEvent::Started {
            cli_prompt: cli_prompt.clone(),
        },
    );

    let (srv_cmd, srv_args, srv_env) = discover_mcp_server(client, args);
    let mut mcp = McpClient::spawn(&srv_cmd, &srv_args, &srv_env);
    let _ = mcp.request(
        "initialize",
        json!({
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": {"name": "fake-client", "version": "1.0"},
        }),
    );
    mcp.notify("notifications/initialized");

    let plan = read_plan(control, &window);
    if plan.wait_before_list {
        draw_idle(client);
        wait_for_signal(control, &window, "list");
    }

    let _ = mcp.request("tools/list", json!({}));
    append_event(control, &window, &ClientEvent::Listed);
    draw_idle(client);

    // Spawn background stdin reader so every typed line is always logged even while waiting on
    // signals or busy screens.
    let (tx, rx) = mpsc::channel::<String>();
    let control_for_stdin = control.to_owned();
    let window_for_stdin = window.clone();
    thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            let Ok(line) = line else {
                break;
            };
            let trimmed = line.trim_end_matches('\r').to_owned();
            if trimmed.is_empty() {
                continue;
            }
            append_event(
                &control_for_stdin,
                &window_for_stdin,
                &ClientEvent::Typed {
                    line: trimmed.clone(),
                },
            );
            let _ = tx.send(trimmed);
        }
    });

    // Wait for opening/returning trigger: CLI prompt (fresh Codex) or typed line (Claude or
    // continued Codex).
    if cli_prompt.is_none() && rx.recv().is_err() {
        return;
    }

    let mut next_tool = ("wait_for_question".to_owned(), json!({}));
    let mut handled_special_decision = false;
    let mut refused_count = 0u32;

    while let Some(told) = mcp.call_tool(&next_tool.0, next_tool.1) {
        append_event(
            control,
            &window,
            &ClientEvent::Told {
                words: told.clone(),
            },
        );
        if told.contains("The evening is over") || told.contains("Another session has your place") {
            break;
        }
        let plan = read_plan(control, &window);
        let is_decision = told.contains("It is your turn.");

        if plan.refuse_three_times
            && (is_decision || told.contains("The question is still open."))
            && refused_count < 3
        {
            refused_count += 1;
            let number = question_number(&told);
            next_tool = (
                "answer".to_owned(),
                json!({"question": number, "action": "raise", "total": 5000}),
            );
            continue;
        }

        if is_decision && !handled_special_decision {
            match plan.on_decision {
                DecisionPlan::Normal => {}
                DecisionPlan::BusyThenAnswerAfterSignal => {
                    handled_special_decision = true;
                    draw_busy(client);
                    append_event(control, &window, &ClientEvent::Busy);
                    wait_for_signal(control, &window, "answer");
                    let args = answer_for(&told);
                    draw_idle(client);
                    next_tool = ("answer".to_owned(), args);
                    continue;
                }
                DecisionPlan::BusyThenIdleThenWaitForWake => {
                    handled_special_decision = true;
                    draw_busy(client);
                    append_event(control, &window, &ClientEvent::Busy);
                    wait_for_signal(control, &window, "idle");
                    draw_idle(client);
                    append_event(control, &window, &ClientEvent::IdleWaitingWake);
                    let Ok(line) = rx.recv() else {
                        break;
                    };
                    append_event(control, &window, &ClientEvent::ReceivedWakeLine { line });
                    wait_for_signal(control, &window, "recover");
                    next_tool = ("wait_for_question".to_owned(), json!({}));
                    continue;
                }
                DecisionPlan::StayBusy => {
                    draw_busy(client);
                    append_event(control, &window, &ClientEvent::StayingBusy);
                    wait_for_signal(control, &window, "exit");
                    break;
                }
                DecisionPlan::BusyThenExitOnSignal => {
                    draw_busy(client);
                    append_event(control, &window, &ClientEvent::Busy);
                    wait_for_signal(control, &window, "exit");
                    std::process::exit(0);
                }
                DecisionPlan::CrashImmediately => {
                    std::process::exit(0);
                }
                DecisionPlan::IdleSilentThenStaleAnswer => {
                    let stale_question = question_number(&told);
                    draw_idle(client);
                    append_event(control, &window, &ClientEvent::IdleSilent);
                    // Wait until signalled after replacement; any typed line is logged by the
                    // stdin reader thread. Then issue a real late `answer` through this session's
                    // running `live_seats::serve` (holding its previously-joined identity).
                    wait_for_signal(control, &window, "stale_answer");
                    let (words, is_error) = mcp
                        .call_tool_raw(
                            "answer",
                            json!({"question": stale_question, "action": "fold"}),
                        )
                        .expect("stale answer tool reply");
                    append_event(
                        control,
                        &window,
                        &ClientEvent::StaleAnswerReply { words, is_error },
                    );
                    break;
                }
            }
        }

        if told.contains("Come back to your seat") || told.contains("QUESTION ") {
            let args = answer_for(&told);
            next_tool = ("answer".to_owned(), args);
        } else {
            next_tool = ("wait_for_question".to_owned(), json!({}));
        }
    }

    append_event(control, &window, &ClientEvent::Exiting);
}

// ---- Isolated test environment & Official table harness ----

fn bash_single_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

struct IsolatedEnv {
    _dir: tempfile::TempDir,
    data: PathBuf,
    control: PathBuf,
    terminals: Terminals,
}

impl IsolatedEnv {
    fn setup() -> Self {
        let dir = tempfile::Builder::new()
            .prefix("pk-")
            .tempdir()
            .expect("tempdir");
        let [bin, home, data, control] = ["bin", "home", "data", "control"].map(|name| {
            let path = dir.path().join(name);
            fs::create_dir(&path).expect("create dir");
            path
        });
        let exe = std::env::current_exe().expect("test executable");
        let quoted_control = bash_single_quote(&control.to_string_lossy());
        let quoted_exe = bash_single_quote(&exe.to_string_lossy());
        for kind in ["claude", "codex"] {
            let script = format!(
                "#!/usr/bin/env bash\n\
if [[ -f {quoted_control}/\"$(basename \"$PWD\").ignore_sigint\" ]]; then\n\
  trap '' INT\n\
fi\n\
exec {quoted_exe} fake-client {quoted_control} {} \"$@\"\n",
                bash_single_quote(kind),
            );
            let path = bin.join(kind);
            fs::write(&path, script).expect("write fake binary");
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod");
        }

        // Prepend our fake `bin` to PATH and isolate HOME/XDG_DATA_HOME in this case's dedicated
        // child process (each case runs in its own child process via `run-case`).
        let orig_path = std::env::var_os("PATH").unwrap_or_default();
        let mut paths = vec![bin];
        paths.extend(std::env::split_paths(&orig_path));
        let joined_path = std::env::join_paths(&paths).expect("join PATH");
        // SAFETY: Each `run-case` executes in a single-threaded child process before any worker
        // threads spawn.
        unsafe {
            std::env::set_var("PATH", &joined_path);
            std::env::set_var("HOME", &home);
            std::env::set_var("XDG_DATA_HOME", dir.path().join("xdg"));
        }

        // Record valid confirmations and current-profile checks in this isolated `data` folder.
        let launcher = Launcher {
            game: GAME,
            machine: Machine::this(&data),
        };
        let at = UNIX_EPOCH + Duration::from_secs(1_798_000_000);
        for client in Client::ALL {
            launcher.confirm_no_charges(client, at).expect("confirm");
            launcher.record_check(client, at).expect("record check");
        }
        // Empty Codex root auth.json so seat symlinks point to an existing file.
        let codex_auth = launcher.machine.home(Client::Codex).join("auth.json");
        fs::write(&codex_auth, "{}\n").expect("codex auth");
        fs::set_permissions(&codex_auth, fs::Permissions::from_mode(0o600)).expect("chmod auth");

        let rooms = Rooms {
            data: data.clone(),
            evening: "tonight".to_owned(),
        };
        let terminals = Terminals::of(&rooms.terminals());
        Self {
            _dir: dir,
            data,
            control,
            terminals,
        }
    }
}

impl Drop for IsolatedEnv {
    fn drop(&mut self) {
        self.terminals.end();
    }
}

fn cards<const N: usize>(written: [&str; N]) -> [Card; N] {
    written.map(|card| card.parse().expect("a card"))
}

const DEALT: [(Seat, [&str; 2]); 4] = [
    (Seat::A, ["A♣", "9♦"]),
    (Seat::B, ["6♥", "5♥"]),
    (Seat::C, ["A♦", "8♣"]),
    (Seat::D, ["7♣", "2♠"]),
];

fn diagnostic_deal() -> StagedDeal {
    StagedDeal {
        private_cards: DEALT.map(|(seat, pair)| (seat, cards(pair))).into(),
        board: cards(["A♥", "J♠", "6♣", "K♦", "6♠"]),
    }
}

struct OfficialTable {
    seats: LiveSeats,
    rung: mpsc::Receiver<()>,
    now: Duration,
    sent: Vec<Sent>,
    answers: Vec<Answer>,
    asked: Vec<Question>,
}

impl OfficialTable {
    fn new(env: &IsolatedEnv, evening: &str, with_alternate_seat_b: bool) -> Self {
        let exe = std::env::current_exe().expect("test executable");
        let clients = Arc::new(Official::new(&env.data, exe, "the-side-pot".to_owned()));
        let rooms = Rooms {
            data: env.data.clone(),
            evening: evening.to_owned(),
        };
        let member = |name: &str, client| Member {
            name: name.to_owned(),
            client,
            brief: format!("{name} plays patiently."),
            faces: Expressions::new([Expression::Sly], &[]),
        };
        let mut seat_b = vec![member("Lucian Vale", Client::ClaudeCode)];
        if with_alternate_seat_b {
            seat_b.push(member("Bettina Frost", Client::ClaudeCode));
        }
        let members: BTreeMap<Seat, Vec<Member>> = [
            (Seat::B, seat_b),
            (Seat::C, vec![member("Hedvig Storm", Client::Codex)]),
            (Seat::D, vec![member("Casimir Roth", Client::ClaudeCode)]),
        ]
        .into();
        let company = Arc::new(|who: Who, others: &[Who]| format!("{who:?} knows of {others:?}."));
        let (rings, rung) = mpsc::channel();
        let mut seats = LiveSeats::new(rooms, members, company, clients);
        let bell_rings = Mutex::new(rings);
        seats.rings(Arc::new(move || {
            let _ = bell_rings.lock().unwrap().send(());
        }));
        Self {
            seats,
            rung,
            now: Duration::ZERO,
            sent: Vec::new(),
            answers: Vec::new(),
            asked: Vec::new(),
        }
    }

    fn arrive_hall(&mut self, hall: &mut Hall) {
        let deadline = Instant::now() + NEVER;
        loop {
            hall.pass(self.now, self);
            if [Seat::B, Seat::C, Seat::D]
                .into_iter()
                .all(|seat| hall.arrival(seat) == Arrival::Here)
            {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "hall arrivals timed out: {:?}",
                [Seat::B, Seat::C, Seat::D].map(|s| (s, hall.arrival(s)))
            );
            let _ = self.rung.recv_timeout(Duration::from_millis(50));
        }
    }

    fn drive_until(
        &mut self,
        evening: &mut RunningEvening,
        timeout: Duration,
        advance_clock: bool,
        done: impl Fn(&RunningEvening, &OfficialTable) -> bool,
    ) {
        let deadline = Instant::now() + timeout;
        loop {
            evening.pass(self.now, self);
            if done(evening, self) {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "timed out at {:?}, waits_for={:?}, dozing={:?}",
                evening.view().moment,
                evening.waits_for(),
                [Seat::B, Seat::C, Seat::D].map(|s| (s, evening.dozing(s)))
            );
            if let Some(line) = evening.unread().map(|it| it.number) {
                evening.read(line);
                continue;
            }
            let waits_for = evening.waits_for();
            if waits_for == WaitsFor::YourDecision {
                let decision = evening.view().decision.expect("yours").moment;
                let choices = evening.view().choices.as_ref().expect("yours");
                let action = match choices.check {
                    Choice::Offered(_) => Action::Check,
                    Choice::Closed(_) => Action::Call,
                };
                evening.submit(decision, action).expect("legal action");
                continue;
            }
            if waits_for == WaitsFor::Time {
                self.now += Duration::from_millis(500);
                continue;
            }
            let _ = self.rung.recv_timeout(Duration::from_millis(50));
            if advance_clock {
                self.now += Duration::from_millis(500);
            }
        }
    }
}

impl Seats for OfficialTable {
    fn call(&mut self, seat: Seat, member: usize, now: Duration) {
        self.seats.call(seat, member, now);
    }

    fn wake(&mut self, seat: Seat, how: Wake, now: Duration) {
        self.seats.wake(seat, how, now);
    }

    fn stop_waking(&mut self, seat: Seat) {
        self.seats.stop_waking(seat);
    }

    fn news(&mut self, now: Duration) -> Vec<(Seat, News)> {
        self.seats.news(now)
    }

    fn ask(&mut self, question: &Question, now: Duration) {
        self.asked.push(question.clone());
        self.seats.ask(question, now);
    }

    fn withdraw(&mut self, question: u32) {
        self.seats.withdraw(question);
    }

    fn answers(&mut self, now: Duration) -> Vec<Answer> {
        let answers = self.seats.answers(now);
        self.answers.extend(answers.iter().cloned());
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

    fn sent(&mut self) -> Vec<Sent> {
        let sent = self.seats.sent();
        self.sent.extend(sent.iter().cloned());
        sent
    }
}

fn make_hall(with_alternate_seat_b: bool) -> Hall {
    let intro = |name: &str| {
        Introduction::new(name, &format!("{name} is glad to be here.")).expect("intro")
    };
    let mut seat_b = vec![intro("Lucian Vale")];
    if with_alternate_seat_b {
        seat_b.push(intro("Bettina Frost"));
    }
    Hall::open(
        Seat::A,
        [
            seat_b,
            vec![intro("Hedvig Storm")],
            vec![intro("Casimir Roth")],
        ],
    )
}

fn sit_down(hall: Hall) -> RunningEvening {
    let yours = Introduction::new("Ada", "Ada mends clocks.").expect("intro");
    hall.sit_down(yours, Seed::recorded(3), Seed::recorded(5))
}

fn start_dealt(table: &mut OfficialTable, deal: StagedDeal) -> RunningEvening {
    for seat in [Seat::B, Seat::C, Seat::D] {
        table.call(seat, 0, Duration::ZERO);
    }
    let deadline = Instant::now() + NEVER;
    let mut here = BTreeSet::new();
    while here.len() < 3 {
        for (seat, news) in table.news(Duration::ZERO) {
            if news == News::Here {
                here.insert(seat);
            }
        }
        if here.len() == 3 {
            break;
        }
        assert!(Instant::now() < deadline, "seats never arrived: {here:?}");
        let _ = table.rung.recv_timeout(Duration::from_millis(50));
    }
    let names = ["Ada", "Lucian Vale", "Hedvig Storm", "Casimir Roth"].map(str::to_owned);
    let staged = StagedTable::for_a_new_evening(names, Seat::A, Seat::D);
    let evening = Evening::staged(staged, deal).expect("legal deal");
    RunningEvening::start(evening, Seat::A)
}

fn wait_for_event(
    control: &Path,
    window: &str,
    what: &str,
    matches: impl Fn(&ClientEvent) -> bool,
    timeout: Duration,
) {
    let deadline = Instant::now() + timeout;
    loop {
        if read_events(control, window).iter().any(&matches) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "{window} never logged event {what}; seen: {:?}",
            read_events(control, window)
        );
        thread::sleep(Duration::from_millis(30));
    }
}

fn typed_lines(control: &Path, window: &str) -> Vec<String> {
    read_events(control, window)
        .into_iter()
        .filter_map(|ev| match ev {
            ClientEvent::Typed { line } => Some(line),
            _ => None,
        })
        .collect()
}

// ---- Scenarios ----

/// Scenario 1 (unfolded-tabletop#336): Change lineup in the hall. Claude waits connected with no
/// prompt. Fresh Codex passes checks and starts on Sit down. No model gets a prompt before Sit
/// down, and each selected member starts once.
fn case_hall_lineup_change_and_sit_down_start_each_member_once() {
    let env = IsolatedEnv::setup();
    let mut table = OfficialTable::new(&env, "tonight", true);
    let mut hall = make_hall(true);

    table.arrive_hall(&mut hall);

    // Claude seats are open and connected in the hall with no prompt typed; fresh Codex has not
    // opened a window yet.
    assert!(env.terminals.is_open("lucian-1"));
    assert!(env.terminals.is_open("casimir-1"));
    assert!(!env.terminals.is_open("hedvig-1"));
    for claude in ["lucian-1", "casimir-1"] {
        wait_for_event(
            &env.control,
            claude,
            "Listed",
            |e| matches!(e, ClientEvent::Listed),
            NEVER,
        );
        assert!(
            typed_lines(&env.control, claude).is_empty(),
            "{claude} got a prompt before Sit down"
        );
        assert!(
            read_events(&env.control, claude)
                .iter()
                .all(|e| !matches!(e, ClientEvent::Told { .. })),
            "{claude} called the table before Sit down"
        );
    }
    assert!(
        read_events(&env.control, "hedvig-1").is_empty(),
        "Codex must not start in the hall"
    );

    // Change Seat B from Lucian to Bettina in the hall before sitting down.
    assert!(hall.ask_instead(Seat::B, 1));
    table.arrive_hall(&mut hall);
    let close_deadline = Instant::now() + NEVER;
    while env.terminals.is_open("lucian-1") {
        assert!(Instant::now() < close_deadline, "lucian-1 never closed");
        thread::sleep(Duration::from_millis(50));
    }
    assert!(env.terminals.is_open("bettina-1"));
    assert!(typed_lines(&env.control, "lucian-1").is_empty());
    assert!(typed_lines(&env.control, "bettina-1").is_empty());
    assert!(typed_lines(&env.control, "casimir-1").is_empty());
    assert!(!env.terminals.is_open("hedvig-1"));

    // Sit down and finish the first hand.
    let mut evening = sit_down(hall);
    table.drive_until(&mut evening, NEVER, true, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });

    // Each selected member started once; Lucian never got a prompt; Claude got OPENING typed once;
    // Codex got OPENING on its CLI launch and no typed lines.
    for (window, expected_typed) in [
        ("bettina-1", vec![GAME.opening.to_owned()]),
        ("casimir-1", vec![GAME.opening.to_owned()]),
        ("hedvig-1", vec![]),
    ] {
        let events = read_events(&env.control, window);
        let starts: Vec<_> = events
            .iter()
            .filter_map(|e| match e {
                ClientEvent::Started { cli_prompt } => Some(cli_prompt.as_deref()),
                _ => None,
            })
            .collect();
        assert_eq!(
            starts.len(),
            1,
            "{window} started more than once: {starts:?}"
        );
        assert_eq!(
            typed_lines(&env.control, window),
            expected_typed,
            "{window}"
        );
        if window == "hedvig-1" {
            assert_eq!(starts[0], Some(GAME.opening));
        }
    }
    assert!(typed_lines(&env.control, "lucian-1").is_empty());
    assert!(
        read_events(&env.control, "lucian-1")
            .iter()
            .all(|e| !matches!(e, ClientEvent::Told { .. }))
    );
}

/// Helper invoked inside a killed child process for Scenario 2 (unfolded-tabletop#321).
fn run_lost_game_open(data: &Path, seat: &str) {
    let exe = std::env::current_exe().expect("test executable");
    let official = Official::new(data, exe, "the-side-pot".to_owned());
    let rooms = Rooms {
        data: data.to_owned(),
        evening: "lost".to_owned(),
    };
    rooms.make().expect("rooms");
    let launch = Launch::new(
        &rooms,
        (seat, 1),
        Client::ClaudeCode,
        "You play a member.".to_owned(),
        &Expressions::default(),
    )
    .expect("launch");
    launch.write().expect("write launch");
    let result = official.start(&launch, &|| false);
    panic!(
        "expected child to be killed while opening: {:?}",
        result.err()
    );
}

/// Scenario 2 (unfolded-tabletop#321): If the game disappears during opening, an empty window
/// closes by itself after about ten seconds and never runs the launching program.
fn case_empty_opening_window_closes_when_game_disappears() {
    let env = IsolatedEnv::setup();
    let wrapper_dir = tempfile::tempdir().expect("wrapper dir");
    let orig_path = std::env::var_os("PATH").unwrap_or_default();
    let real_tmux = std::env::split_paths(&orig_path)
        .map(|dir| dir.join("tmux"))
        .find(|p| p.is_file())
        .expect("real tmux on PATH");

    let tmux_wrapper = wrapper_dir.path().join("tmux");
    let script = "#!/usr/bin/env bash\n\
case \" $* \" in\n\
  *' new-session '* | *' new-window '*) \"$REAL_TMUX\" \"$@\" && kill -KILL \"$PPID\" ;;\n\
  *) exec \"$REAL_TMUX\" \"$@\" ;;\n\
esac\n";
    fs::write(&tmux_wrapper, script).expect("write tmux wrapper");
    fs::set_permissions(&tmux_wrapper, fs::Permissions::from_mode(0o700)).expect("chmod wrapper");

    let mut wrapped_paths = vec![wrapper_dir.path().to_owned()];
    wrapped_paths.extend(std::env::split_paths(&orig_path));
    let wrapped_path = std::env::join_paths(&wrapped_paths).expect("join wrapped PATH");
    let exe = std::env::current_exe().expect("test executable");

    let mut lucian_opened = None;
    for seat in ["lucian", "casimir"] {
        let before = Instant::now();
        let out = Command::new(&exe)
            .args(["lost-game-open", env.data.to_str().unwrap(), seat])
            .env("REAL_TMUX", &real_tmux)
            .env("PATH", &wrapped_path)
            .output()
            .expect("spawn lost-game child");
        assert_eq!(out.status.signal(), Some(9), "expected SIGKILL: {out:?}");
        if seat == "lucian" {
            lucian_opened = Some(before);
        }
    }
    let lucian_opened = lucian_opened.expect("lucian opened");

    // Both empty windows must actually have opened and stay open past 2 seconds under the ~10s
    // opening guard.
    let open_after_kill = env.terminals.seats();
    assert!(
        open_after_kill.contains(&"lucian-1".to_owned())
            && open_after_kill.contains(&"casimir-1".to_owned()),
        "both empty opening windows must have opened: {open_after_kill:?}"
    );
    thread::sleep(Duration::from_secs(2));
    let open_after_2s = env.terminals.seats();
    assert!(
        open_after_2s.contains(&"lucian-1".to_owned())
            && open_after_2s.contains(&"casimir-1".to_owned()),
        "both empty opening windows should still be open after 2s: {open_after_2s:?}"
    );

    // Send Ctrl-C to `casimir-1` as `Terminals::close` would, and verify both windows close
    // within 20s while the plain-timeout window (`lucian-1`) holds for at least ~8s.
    let status = Command::new(&real_tmux)
        .args([
            "-L",
            env.terminals.server(),
            "send-keys",
            "-t",
            "=seats:=casimir-1",
            "C-c",
        ])
        .status()
        .expect("send Ctrl-C");
    assert!(status.success());

    let wait_started = Instant::now();
    let mut lucian_closed = None;
    while !env.terminals.seats().is_empty() {
        let open = env.terminals.seats();
        if lucian_closed.is_none() && !open.contains(&"lucian-1".to_owned()) {
            lucian_closed = Some(Instant::now());
        }
        assert!(
            wait_started.elapsed() < Duration::from_secs(20),
            "empty opening windows stayed open: {open:?}"
        );
        thread::sleep(Duration::from_millis(50));
    }
    let lucian_elapsed = lucian_closed
        .unwrap_or_else(Instant::now)
        .duration_since(lucian_opened);
    assert!(
        lucian_elapsed >= Duration::from_secs(8),
        "plain-timeout opening guard closed too early: {lucian_elapsed:?}"
    );

    for seat in ["lucian-1", "casimir-1"] {
        let folder = env.data.join("sessions/lost").join(seat);
        assert!(
            !started_path(&folder).exists(),
            "{seat} ran its launcher despite lost game"
        );
        assert!(read_events(&env.control, seat).is_empty());
    }
}

/// Scenario 3 (unfolded-tabletop#336): An answer arriving during Wake cancels `wake_when_idle`
/// before typing, counts once, sends no reminder to the client, and records no returning line.
fn case_wake_cancelled_by_answer_before_typing_counts_once_with_no_reminder() {
    let env = IsolatedEnv::setup();
    write_plan(
        &env.control,
        "hedvig-1",
        &WindowPlan {
            on_decision: DecisionPlan::BusyThenAnswerAfterSignal,
            ..WindowPlan::default()
        },
    );
    let mut table = OfficialTable::new(&env, "tonight", false);
    let mut evening = start_dealt(&mut table, diagnostic_deal());

    // Wait until Hedvig reaches her first decision and shows the working screen.
    table.drive_until(&mut evening, NEVER, false, |_, _| {
        read_events(&env.control, "hedvig-1")
            .iter()
            .any(|e| matches!(e, ClientEvent::Busy))
    });

    // Advance clock past two minutes so Hedvig counts as dozed off (Silent).
    table.now += Duration::from_secs(125);
    evening.pass(table.now, &mut table);
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::Silent));

    // Press Wake: `InAWindow::go_on` enters `wake_when_idle` while Hedvig is busy.
    assert!(evening.wake(Seat::C));
    evening.pass(table.now, &mut table);
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::BeingWoken));
    thread::sleep(Duration::from_millis(600));
    evening.pass(table.now, &mut table);
    assert_eq!(
        evening.dozing(Seat::C),
        Some(Dozing::BeingWoken),
        "wake_when_idle must still be waiting while client is busy"
    );

    // Hedvig answers while Wake is waiting -> answer counts once and cancels Wake before typing.
    send_signal(&env.control, "hedvig-1", "answer");
    table.drive_until(&mut evening, NEVER, true, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });

    // Wait past the 2-second idle check window so any uncancelled `wake_when_idle` would type.
    thread::sleep(Duration::from_secs(3));
    assert_eq!(evening.dozing(Seat::C), None);
    let typed = typed_lines(&env.control, "hedvig-1");
    assert!(
        !typed.iter().any(|l| l.contains(GAME.returning)),
        "cancelled Wake must not type a reminder: {typed:?}"
    );
    assert!(
        !table
            .sent
            .iter()
            .any(|s| s.seat == Seat::C && s.words.contains(GAME.returning)),
        "cancelled Wake must not log a returning line"
    );
    let decision_question = table
        .asked
        .iter()
        .find(|q| q.seat == Seat::C && matches!(q.asks, running_evening::Asks::Decide(_)))
        .expect("Hedvig was asked to decide")
        .number;
    let hedvig_decision_answers = table
        .answers
        .iter()
        .filter(|a| a.seat == Seat::C && a.question == decision_question)
        .count();
    assert_eq!(
        hedvig_decision_answers, 1,
        "decision answer must count exactly once"
    );
}

/// Scenario 4 (unfolded-tabletop#336): A client that starts busy and then becomes idle receives
/// ONE returning line through `wake_when_idle`, logged once. Sending that line alone never
/// establishes recovery until a new call reaches the host. Also confirms an already-waiting
/// session needs no reminder.
fn case_wake_when_idle_sends_one_returning_line_and_requires_host_call_to_recover() {
    let env = IsolatedEnv::setup();
    write_plan(
        &env.control,
        "lucian-1",
        &WindowPlan {
            on_decision: DecisionPlan::BusyThenIdleThenWaitForWake,
            ..WindowPlan::default()
        },
    );
    let mut table = OfficialTable::new(&env, "tonight", false);
    let mut evening = start_dealt(&mut table, diagnostic_deal());

    table.drive_until(&mut evening, NEVER, true, |_, _| {
        read_events(&env.control, "lucian-1")
            .iter()
            .any(|e| matches!(e, ClientEvent::Busy))
    });

    table.now += Duration::from_secs(125);
    evening.pass(table.now, &mut table);
    assert_eq!(evening.dozing(Seat::B), Some(Dozing::Silent));

    // Press Wake while `lucian-1` is busy (`esc to interrupt`): `wake_when_idle` must wait without
    // typing a returning line.
    assert!(evening.wake(Seat::B));
    evening.pass(table.now, &mut table);
    thread::sleep(Duration::from_millis(800));
    evening.pass(table.now, &mut table);
    assert_eq!(evening.dozing(Seat::B), Some(Dozing::BeingWoken));
    assert!(
        !typed_lines(&env.control, "lucian-1")
            .iter()
            .any(|l| l == GAME.returning),
        "wake_when_idle must not type while client is still busy"
    );

    // Switch `lucian-1` from busy to idle: `wake_when_idle` now sees the idle prompt and types
    // `GAME.returning` once.
    send_signal(&env.control, "lucian-1", "idle");
    wait_for_event(
        &env.control,
        "lucian-1",
        "ReceivedWakeLine",
        |e| matches!(e, ClientEvent::ReceivedWakeLine { .. }),
        NEVER,
    );

    // Let `Task::GoOn` deliver its `Done` message, without letting `lucian-1` call the host yet.
    for _ in 0..10 {
        let _ = table.rung.recv_timeout(Duration::from_millis(50));
        evening.pass(table.now, &mut table);
    }

    // Sending a line alone must NEVER establish recovery.
    assert_eq!(
        evening.dozing(Seat::B),
        Some(Dozing::BeingWoken),
        "sending a line alone must not establish recovery"
    );
    let typed = typed_lines(&env.control, "lucian-1");
    let returning_typed = typed
        .iter()
        .filter(|l| l.as_str() == GAME.returning)
        .count();
    assert_eq!(returning_typed, 1, "expected one returning line: {typed:?}");
    let returning_logged = table
        .sent
        .iter()
        .filter(|s| s.seat == Seat::B && s.words == GAME.returning)
        .count();
    assert_eq!(returning_logged, 1, "returning line must enter record once");

    // Now let Lucian call `wait_for_question` through `live_seats::serve` -> `Desk`.
    send_signal(&env.control, "lucian-1", "recover");
    table.drive_until(&mut evening, NEVER, true, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    assert_eq!(evening.dozing(Seat::B), None);
    let typed_after = typed_lines(&env.control, "lucian-1");
    assert_eq!(
        typed_after
            .iter()
            .filter(|l| l.as_str() == GAME.returning)
            .count(),
        1,
        "only one returning line must ever be typed: {typed_after:?}"
    );

    // Second part: an already waiting session (e.g. `KeptBeingRefused`) needs no reminder.
    write_plan(
        &env.control,
        "hedvig-1",
        &WindowPlan {
            refuse_three_times: true,
            ..WindowPlan::default()
        },
    );
    assert!(evening.deal(1, Seed::recorded(77)));
    table.drive_until(&mut evening, NEVER, true, |evening, _| {
        evening.dozing(Seat::C) == Some(Dozing::KeptBeingRefused)
    });
    // Allow Hedvig to answer normally once woken.
    write_plan(&env.control, "hedvig-1", &WindowPlan::default());
    assert!(evening.wake(Seat::C));
    table.drive_until(&mut evening, NEVER, true, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    assert!(
        !typed_lines(&env.control, "hedvig-1")
            .iter()
            .any(|l| l.contains(GAME.returning)),
        "already waiting session must receive no reminder"
    );
    assert!(
        !table
            .sent
            .iter()
            .any(|s| s.seat == Seat::C && s.words.contains(GAME.returning)),
        "already waiting session must record no returning line"
    );
}

/// Scenario 5 (unfolded-tabletop#319 & unfolded-tabletop#336): A busy client showing
/// `esc to interrupt` receives NO returning line across the full 90-second `TO_BE_IDLE` wait,
/// records no returning line, leaves the decision open, and shows the owner that the member is
/// still thinking.
fn case_wake_on_busy_client_sends_no_line_and_reports_still_thinking() {
    let env = IsolatedEnv::setup();
    write_plan(
        &env.control,
        "hedvig-1",
        &WindowPlan {
            on_decision: DecisionPlan::StayBusy,
            ..WindowPlan::default()
        },
    );
    let mut table = OfficialTable::new(&env, "tonight", false);
    let mut evening = start_dealt(&mut table, diagnostic_deal());

    table.drive_until(&mut evening, NEVER, false, |_, _| {
        read_events(&env.control, "hedvig-1")
            .iter()
            .any(|e| matches!(e, ClientEvent::StayingBusy))
    });
    let decision = evening.view().decision;

    table.now += Duration::from_secs(125);
    evening.pass(table.now, &mut table);
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::Silent));

    let wake_wall = Instant::now();
    let wake_now = table.now;
    assert!(evening.wake(Seat::C));
    evening.pass(table.now, &mut table);
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::BeingWoken));

    // Wait for `wake_when_idle` to exhaust the real 90-second `TO_BE_IDLE` patience and return
    // `NotWoken::Busy` (`WentOn::AtWork`). Keep the game clock below `TO_COME` until `Task::GoOn`
    // transitions the attempt to `Stage::ToCome` (indicated by `next_answer()` returning `Some`).
    let busy_deadline = Instant::now() + Duration::from_secs(115);
    loop {
        evening.pass(table.now, &mut table);
        if table.next_answer().is_some() {
            break;
        }
        assert!(
            Instant::now() < busy_deadline,
            "wake_when_idle did not finish its 90s busy wait"
        );
        let _ = table.rung.recv_timeout(Duration::from_millis(250));
    }
    let elapsed = wake_wall.elapsed();
    assert!(
        elapsed >= Duration::from_secs(88),
        "90s busy limit returned too early: {elapsed:?}"
    );

    // Advance the game clock to `TO_COME` (110s) so `Task::AskWhy` reports `"still thinking"`.
    table.now = wake_now + Duration::from_secs(110);
    table.drive_until(&mut evening, NEVER, false, |evening, _| {
        matches!(evening.dozing(Seat::C), Some(Dozing::NotWoken(Some(_))))
    });
    let Some(Dozing::NotWoken(Some(why))) = evening.dozing(Seat::C) else {
        panic!("expected NotWoken(Some), got {:?}", evening.dozing(Seat::C));
    };
    assert!(
        why.why.contains("still thinking"),
        "expected 'still thinking', got: {why:?}"
    );
    assert!(
        !why.why.contains("allowance"),
        "busy client must not blame allowance: {why:?}"
    );
    assert_eq!(evening.view().decision, decision, "decision stays open");
    assert!(
        typed_lines(&env.control, "hedvig-1").is_empty(),
        "busy client must receive no line"
    );
    assert!(
        !table
            .sent
            .iter()
            .any(|s| s.seat == Seat::C && s.words.contains(GAME.returning)),
        "busy client must record no returning line"
    );
    send_signal(&env.control, "hedvig-1", "exit");
}

/// Scenario 6 (unfolded-tabletop#324 & unfolded-tabletop#336):
/// - First Wake on a crashed client resumes the SAME session (`Start::Continued`), honoring
///   unfolded-tabletop#324 (earlier session's `tools/list` in `<folder>.jsonl` does not satisfy
///   `Connected`).
/// - Losing a window during `wake_when_idle` (`NotWoken::Gone`) leaves the decision open, logs no
///   returning line, and reports ended rather than "still thinking", before a 2nd Wake brings a
///   fresh session (`lucian-2`).
/// - Further Wake on a silent session replaces `hedvig-1` with `hedvig-2`, rejecting a real late
///   `answer` call from `hedvig-1`'s previously-joined identity while hand 2's decision is still
///   open for `hedvig-2`, committing `hedvig-2`'s single choice, and keeping seat privacy intact.
fn case_lost_client_resumes_same_session_and_replaces_with_fresh() {
    let env = IsolatedEnv::setup();
    write_plan(
        &env.control,
        "hedvig-1",
        &WindowPlan {
            on_decision: DecisionPlan::CrashImmediately,
            ..WindowPlan::default()
        },
    );
    write_plan(
        &env.control,
        "lucian-1",
        &WindowPlan {
            on_decision: DecisionPlan::BusyThenExitOnSignal,
            ..WindowPlan::default()
        },
    );
    let mut table = OfficialTable::new(&env, "tonight", false);
    let mut evening = start_dealt(&mut table, diagnostic_deal());

    let hedvig1_launch =
        verify_same_session_resume_ignores_prior_tools_list(&env, &mut table, &mut evening);
    verify_lost_window_during_wake_and_fresh_replacement(&env, &mut table, &mut evening);
    verify_silent_replacement_rejects_stale_answer_and_preserves_privacy(
        &env,
        &mut table,
        &mut evening,
        &hedvig1_launch,
    );
}

fn verify_same_session_resume_ignores_prior_tools_list(
    env: &IsolatedEnv,
    table: &mut OfficialTable,
    evening: &mut RunningEvening,
) -> Launch {
    // Wait for Hedvig to crash on her decision -> `SessionEnded`, decision stays open.
    table.drive_until(evening, NEVER, false, |evening, _| {
        evening.dozing(Seat::C) == Some(Dozing::SessionEnded)
    });
    assert!(evening.view().decision.is_some());

    // Verify `hedvig-1.jsonl` ALREADY holds session 1's `tools/list` and `tools/call`.
    let hedvig1_folder = env.data.join("sessions/tonight/hedvig-1");
    let hedvig1_record = hedvig1_folder.with_extension("jsonl");
    let before_record = fs::read_to_string(&hedvig1_record).expect("hedvig-1.jsonl exists");
    assert!(before_record.contains("tools/list"), "{before_record}");
    assert!(before_record.contains("tools/call"), "{before_record}");
    let hedvig1_launch =
        Launch::read(&hedvig1_folder.with_extension("seat")).expect("read hedvig-1.seat");

    // Reconfigure `hedvig-1` so the continued launch delays `tools/list` until signalled
    // (unfolded-tabletop#324), and ignores Ctrl-C so Part C can issue a real late `answer`
    // through `hedvig-1`'s running `live_seats::serve` right after replacement before exiting.
    fs::write(env.control.join("hedvig-1.ignore_sigint"), "1\n").expect("write ignore_sigint");
    write_plan(
        &env.control,
        "hedvig-1",
        &WindowPlan {
            wait_before_list: true,
            on_decision: DecisionPlan::Normal,
            ..WindowPlan::default()
        },
    );

    // 1st Wake for Hedvig: resumes the SAME session (`hedvig-1`, `Start::Continued`).
    assert!(evening.wake(Seat::C));
    evening.pass(table.now, table);

    // Wait until the continued process starts (second `Started` event).
    let deadline = Instant::now() + NEVER;
    loop {
        let starts = read_events(&env.control, "hedvig-1")
            .into_iter()
            .filter(|e| matches!(e, ClientEvent::Started { .. }))
            .count();
        if starts >= 2 {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "hedvig-1 continued never started"
        );
        evening.pass(table.now, table);
        thread::sleep(Duration::from_millis(50));
    }
    // Give `Terminals::arrive` time to poll while `hedvig-1` has NOT sent its new `tools/list`.
    // Because of unfolded-tabletop#324 (`Record::requests_from_now`), session 1's old `tools/list`
    // must NOT make it look Connected or trigger typing `GAME.returning` prematurely.
    thread::sleep(Duration::from_millis(1200));
    evening.pass(table.now, table);
    assert!(
        typed_lines(&env.control, "hedvig-1").is_empty(),
        "unfolded-tabletop#324: earlier session's tools/list must not trigger premature typing"
    );

    // Now let the continued session send its new `tools/list` -> receives RETURNING once, calls
    // host, takes seat, and commits Hedvig's decision once.
    send_signal(&env.control, "hedvig-1", "list");

    // Wait for Lucian (Seat B) to reach his decision and enter busy state.
    table.drive_until(evening, NEVER, true, |_, _| {
        read_events(&env.control, "lucian-1")
            .iter()
            .any(|e| matches!(e, ClientEvent::Busy))
    });
    assert_eq!(
        evening.dozing(Seat::C),
        None,
        "Hedvig recovered via same session"
    );
    assert_eq!(
        typed_lines(&env.control, "hedvig-1"),
        vec![GAME.returning.to_owned()]
    );
    hedvig1_launch
}

fn verify_lost_window_during_wake_and_fresh_replacement(
    env: &IsolatedEnv,
    table: &mut OfficialTable,
    evening: &mut RunningEvening,
) {
    // Advance clock >2m -> Lucian is Silent; press Wake, then make Lucian's window vanish while
    // `wake_when_idle` is waiting (`NotWoken::Gone`).
    let lucian_decision = evening.view().decision;
    table.now += Duration::from_secs(125);
    evening.pass(table.now, table);
    assert_eq!(evening.dozing(Seat::B), Some(Dozing::Silent));
    assert!(evening.wake(Seat::B));
    evening.pass(table.now, table);
    thread::sleep(Duration::from_millis(500));
    send_signal(&env.control, "lucian-1", "exit");

    table.drive_until(evening, NEVER, false, |evening, _| {
        matches!(evening.dozing(Seat::B), Some(Dozing::NotWoken(Some(_))))
    });
    let Some(Dozing::NotWoken(Some(why))) = evening.dozing(Seat::B) else {
        panic!("expected NotWoken(Some), got {:?}", evening.dozing(Seat::B));
    };
    assert!(
        why.why.contains("has ended since"),
        "lost window must report ended, got: {why:?}"
    );
    assert!(
        !why.why.contains("still thinking"),
        "lost window must not claim still thinking: {why:?}"
    );
    assert_eq!(
        evening.view().decision,
        lucian_decision,
        "decision stays open"
    );
    assert!(
        !table
            .sent
            .iter()
            .any(|s| s.seat == Seat::B && s.words.contains(GAME.returning)),
        "lost window must not log a returning line"
    );

    // 2nd Wake for Lucian brings `lucian-2` (fresh session) and finishes hand 1.
    assert!(evening.wake(Seat::B));
    table.drive_until(evening, NEVER, true, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    assert!(env.terminals.is_open("lucian-2"));
}

fn verify_silent_replacement_rejects_stale_answer_and_preserves_privacy(
    env: &IsolatedEnv,
    table: &mut OfficialTable,
    evening: &mut RunningEvening,
    hedvig1_launch: &Launch,
) {
    // Deal hand 2: `hedvig-1`'s continued session used `DecisionPlan::Normal` in hand 1, so it
    // will apply `IdleSilentThenStaleAnswer` on hand 2's first decision.
    write_plan(
        &env.control,
        "hedvig-1",
        &WindowPlan {
            on_decision: DecisionPlan::IdleSilentThenStaleAnswer,
            ..WindowPlan::default()
        },
    );
    assert!(evening.deal(1, Seed::recorded(77)));
    table.drive_until(evening, NEVER, true, |_, _| {
        read_events(&env.control, "hedvig-1")
            .iter()
            .any(|e| matches!(e, ClientEvent::IdleSilent))
    });
    let hand2_decision = evening.view().decision;
    assert!(evening.view().members.contains_key(&Seat::C));

    // Advance clock >2m -> Hedvig is Silent.
    table.now += Duration::from_secs(125);
    evening.pass(table.now, table);
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::Silent));

    // 1st Wake (`SameSession`): sends one returning line, Hedvig stays silent -> `NotWoken`.
    let wake1_now = table.now;
    assert!(evening.wake(Seat::C));
    table.drive_until(evening, NEVER, false, |_, _| {
        typed_lines(&env.control, "hedvig-1")
            .iter()
            .filter(|l| l.as_str() == GAME.returning)
            .count()
            >= 2
    });
    table.now = wake1_now + Duration::from_secs(115);
    table.drive_until(evening, NEVER, false, |evening, _| {
        matches!(evening.dozing(Seat::C), Some(Dozing::NotWoken(Some(_))))
    });
    assert_eq!(evening.view().decision, hand2_decision);

    // Hold `hedvig-2` on hand 2's decision until after we verify `hedvig-1`'s stale `answer` is
    // rejected while hand 2's decision is still open.
    write_plan(
        &env.control,
        "hedvig-2",
        &WindowPlan {
            on_decision: DecisionPlan::BusyThenAnswerAfterSignal,
            ..WindowPlan::default()
        },
    );

    // 2nd Wake (`FreshSession(2)`): replaces `hedvig-1` with `hedvig-2`.
    let hand2_your_cards = evening.view().private_cards.expect("owner's hand 2 cards");
    let hand2_moment = hand2_decision.expect("hand 2 decision").moment;
    assert!(evening.wake(Seat::C));
    table.drive_until(evening, NEVER, false, |_, _| {
        read_events(&env.control, "hedvig-2")
            .iter()
            .any(|e| matches!(e, ClientEvent::Busy))
    });
    assert!(env.terminals.is_open("hedvig-2"));
    assert_eq!(evening.dozing(Seat::C), None, "hedvig-2 now holds Seat C");
    assert_eq!(
        evening.view().decision,
        hand2_decision,
        "hand 2 decision must still be open for hedvig-2"
    );

    let hand2_decision_questions: BTreeSet<u32> = table
        .asked
        .iter()
        .filter(|q| q.seat == Seat::C && q.asks == running_evening::Asks::Decide(hand2_moment))
        .map(|q| q.number)
        .collect();

    // While hand 2's decision is STILL OPEN for `hedvig-2`, let `hedvig-1` send a real late
    // `answer` through its running `live_seats::serve` (using `hedvig-1`'s real previously-joined
    // identity). `Desk` must reject it with `Told::Unseated` -> refusal, and leave hand 2's
    // decision untouched.
    send_signal(&env.control, "hedvig-1", "stale_answer");
    table.drive_until(evening, NEVER, false, |_, _| {
        read_events(&env.control, "hedvig-1")
            .iter()
            .any(|e| matches!(e, ClientEvent::StaleAnswerReply { .. }))
    });
    let stale_reply = read_events(&env.control, "hedvig-1")
        .into_iter()
        .find_map(|e| match e {
            ClientEvent::StaleAnswerReply { words, is_error } => Some((words, is_error)),
            _ => None,
        })
        .expect("hedvig-1 received stale answer reply");
    assert!(
        stale_reply.1 && stale_reply.0.contains("Another session has your place"),
        "stale Answer from hedvig-1's real identity must be refused: {stale_reply:?}"
    );
    assert_eq!(
        evening.view().decision,
        hand2_decision,
        "stale Answer must not settle hand 2's open decision"
    );
    assert!(
        !table
            .answers
            .iter()
            .any(|a| a.seat == Seat::C && hand2_decision_questions.contains(&a.question)),
        "stale Answer must not record any committed answer"
    );

    // Stale Join with `hedvig-1`'s old key is also refused on the host socket.
    let stale_join = send_socket_request(
        table,
        &hedvig1_launch.socket,
        &Request::Join {
            key: hedvig1_launch.key.clone(),
        },
    );
    assert!(
        matches!(stale_join, Told::Refused { ref words } if words.contains("Another session has your place")),
        "stale Join must be refused: {stale_join:?}"
    );

    // Now let `hedvig-2` answer and finish hand 2, proving exactly one choice committed by
    // session 2.
    send_signal(&env.control, "hedvig-2", "answer");
    table.drive_until(evening, NEVER, true, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    let close_deadline = Instant::now() + NEVER;
    while env.terminals.is_open("hedvig-1") {
        assert!(Instant::now() < close_deadline, "hedvig-1 never closed");
        thread::sleep(Duration::from_millis(50));
    }

    let hand2_hedvig_answers: Vec<_> = table
        .answers
        .iter()
        .filter(|a| a.seat == Seat::C && hand2_decision_questions.contains(&a.question))
        .collect();
    assert_eq!(
        hand2_hedvig_answers.len(),
        1,
        "hand 2 decision must be committed once: {hand2_hedvig_answers:?}"
    );
    assert_eq!(
        hand2_hedvig_answers[0].session, 2,
        "hand 2 decision must come from fresh session 2"
    );

    verify_seat_privacy(&env.control, hand2_your_cards);
}

fn verify_seat_privacy(control: &Path, hand2_your_cards: [Card; 2]) {
    // Neither fresh replacement (`hedvig-2` or `lucian-2`) sees another member's unrevealed
    // private cards before a showdown. For `hedvig-2` (woken in hand 2), inspect from `THE TABLE`
    // onward in the comeback recap (excluding hand 1's already-revealed showdown summary) and all
    // subsequent messages before any hand-2 showdown.
    let hedvig2_hand2_pre_showdown: String = read_events(control, "hedvig-2")
        .into_iter()
        .filter_map(|e| match e {
            ClientEvent::Told { words } => Some(words),
            _ => None,
        })
        .map(|w| match w.split_once("THE TABLE") {
            Some((_, after)) if w.contains("Come back to your seat") => format!("THE TABLE{after}"),
            _ => w,
        })
        .take_while(|w| !w.contains(" shows "))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        hedvig2_hand2_pre_showdown.contains("Your cards:"),
        "hedvig-2 must receive its own hand 2 cards: {hedvig2_hand2_pre_showdown}"
    );
    for card in hand2_your_cards {
        assert!(
            !hedvig2_hand2_pre_showdown.contains(&mark(card)),
            "privacy violation: hedvig-2 saw owner's hand 2 card {} before showdown",
            mark(card)
        );
    }
    let lucian2_pre_showdown: String = read_events(control, "lucian-2")
        .into_iter()
        .filter_map(|e| match e {
            ClientEvent::Told { words } => Some(words),
            _ => None,
        })
        .take_while(|w| !w.contains(" shows "))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        lucian2_pre_showdown.contains("6♥ 5♥"),
        "lucian-2 must receive its own cards: {lucian2_pre_showdown}"
    );
    for (other_seat, pair) in DEALT {
        if other_seat == Seat::B {
            continue;
        }
        for card in cards(pair) {
            assert!(
                !lucian2_pre_showdown.contains(&mark(card)),
                "privacy violation: lucian-2 saw {:?}'s card {} before showdown",
                other_seat,
                mark(card)
            );
        }
    }
}

/// Scenario 7 (unfolded-tabletop#324): An existing record whose end cannot be established at
/// opening credits NO requests even if the record later becomes readable with an earlier session's
/// `tools/list` and `tools/call`.
fn case_unreadable_record_end_credits_no_earlier_requests() {
    let env = IsolatedEnv::setup();
    let unreadable_rooms = Rooms {
        data: env.data.clone(),
        evening: "unreadable".to_owned(),
    };
    unreadable_rooms.make().expect("unreadable rooms");
    write_plan(
        &env.control,
        "dorn-1",
        &WindowPlan {
            wait_before_list: true,
            on_decision: DecisionPlan::Normal,
            ..WindowPlan::default()
        },
    );
    let unreadable_launch = Launch::new(
        &unreadable_rooms,
        ("dorn", 1),
        Client::ClaudeCode,
        "You play Dorn.".to_owned(),
        &Expressions::default(),
    )
    .expect("unreadable launch");
    unreadable_launch.write().expect("write unreadable launch");
    // Minimal socket listener accepting `Runs` and `Wanted` so the real launcher stays open and
    // launches the fake client (which pauses before `tools/list`).
    let _ = fs::remove_file(&unreadable_launch.socket);
    let listener = std::os::unix::net::UnixListener::bind(&unreadable_launch.socket)
        .expect("bind unreadable socket");
    listener.set_nonblocking(true).expect("nonblocking");
    let socket_done = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let socket_done_bg = Arc::clone(&socket_done);
    let socket_thread = thread::spawn(move || {
        let mut held = Vec::new();
        while !socket_done_bg.load(std::sync::atomic::Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let mut line = String::new();
                    let _ = BufReader::new(&stream).read_line(&mut line);
                    if let Ok(Request::Wanted { .. }) = serde_json::from_str(&line) {
                        let _ = writeln!(
                            stream,
                            "{}",
                            serde_json::to_string(&Told::Wanted).expect("JSON")
                        );
                    } else {
                        held.push(stream);
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });

    let record_path = unreadable_launch.folder.with_extension("jsonl");
    // Place a directory at `<folder>.jsonl` so `Record::requests_from_now()` cannot establish the
    // record end when `Terminals::open` runs inside `Official::start`.
    fs::create_dir(&record_path).expect("unreadable record dir");

    let exe = std::env::current_exe().expect("test executable");
    let official = Official::new(&env.data, exe, "the-side-pot".to_owned());
    let control_bg = env.control.clone();
    let record_path_bg = record_path.clone();
    let stop_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_bg = Arc::clone(&stop_flag);
    let replaced_at = Arc::new(Mutex::new(None::<Instant>));
    let replaced_at_bg = Arc::clone(&replaced_at);
    let replacer = thread::spawn(move || {
        // Wait until the fake client has actually started (so `Terminals::open` has already marked
        // the unreadable record end), then replace the directory with an earlier session's record.
        wait_for_event(
            &control_bg,
            "dorn-1",
            "Started",
            |e| matches!(e, ClientEvent::Started { .. }),
            NEVER,
        );
        fs::remove_dir(&record_path_bg).expect("remove unreadable dir");
        let earlier = "{\"session\":1}\n\
{\"received\":{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}}\n\
{\"received\":{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"wait_for_question\"}}}\n";
        fs::write(&record_path_bg, earlier).expect("write old record");
        *replaced_at_bg.lock().unwrap() = Some(Instant::now());
        // Let `Official::start` (`Terminals::arrive`) poll for 1.5s against the now-readable file.
        thread::sleep(Duration::from_millis(1500));
        stop_bg.store(true, std::sync::atomic::Ordering::Relaxed);
    });
    let start_result = official.start(&unreadable_launch, &|| {
        stop_flag.load(std::sync::atomic::Ordering::Relaxed)
    });
    let finished_at = Instant::now();
    replacer.join().expect("replacer");
    socket_done.store(true, std::sync::atomic::Ordering::Relaxed);
    let _ = socket_thread.join();

    // `Official::start` must NOT have returned early upon seeing the old `tools/list` after the
    // directory was replaced: it must have waited the full 1.5s until `stop_flag` cancelled it,
    // and typed no line.
    let replaced = replaced_at
        .lock()
        .unwrap()
        .expect("record was replaced after start");
    assert!(
        finished_at.saturating_duration_since(replaced) >= Duration::from_millis(1300),
        "unfolded-tabletop#324: Official::start returned early on old requests after unreadable record end ({:?})",
        start_result.err()
    );
    assert!(
        typed_lines(&env.control, "dorn-1").is_empty(),
        "unfolded-tabletop#324: unreadable record must not allow typing"
    );
}

fn send_socket_request(table: &mut OfficialTable, socket: &Path, request: &Request) -> Told {
    let socket = socket.to_owned();
    let request = request.clone();
    let handle = thread::spawn(move || {
        let mut stream = UnixStream::connect(&socket).expect("connect table");
        writeln!(stream, "{}", serde_json::to_string(&request).expect("JSON"))
            .expect("write request");
        let mut line = String::new();
        BufReader::new(stream)
            .read_line(&mut line)
            .expect("read reply");
        serde_json::from_str::<Told>(&line).expect("parse Told")
    });
    let deadline = Instant::now() + NEVER;
    while !handle.is_finished() {
        let _ = table.seats.news(table.now);
        let _ = table.seats.answers(table.now);
        assert!(Instant::now() < deadline, "socket request timed out");
        let _ = table.rung.recv_timeout(Duration::from_millis(20));
    }
    handle.join().expect("socket request thread")
}
