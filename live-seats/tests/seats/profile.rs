//! Isolated client-check record checks across the launch profile update (unfolded-tabletop#336).

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use live_seats::{Client, Clients, GAME, Official, why};
use serde_json::json;
use unfolded_client_launch::{Found, Launcher, Machine, Refusal};

/// Launch profile fingerprints produced by `unfolded-client-launch` at the previous pin
/// (`c809cd08907c7d384555d9b51d55c2cfb5790671`), before `syncClaudeAiPlugins` and
/// `syncClaudeAiSkills` were added to Claude Code's home settings (unfolded-tabletop#322).
///
/// Codex's launch profile did not change across `c809cd0 -> 7fbc4b0`, so pinning
/// `PREVIOUS_CODEX_FINGERPRINT` verifies that an already-recorded Codex pass from `c809cd0` keeps
/// admitting a seat and catches any accidental Codex profile drift.
const PREVIOUS_CLAUDE_FINGERPRINT: &str =
    "da4d0f2fae56a1b76601465dbac982070648f60f958006eee422de62bf224f5d";
const PREVIOUS_CODEX_FINGERPRINT: &str =
    "58a167d5de6f103bad442fd6048a4cd83a886170c3693dc04a79bc0bd5c47662";

fn write_fake_clients(bin: &Path) {
    let claude = format!(
        r#"#!/usr/bin/env bash
case "$1" in
  --version) printf '%s (Claude Code)\n' '{}' ;;
  auth)
    printf '{{"loggedIn": true, "authMethod": "claude.ai", "apiProvider": "firstParty", "subscriptionType": "max", "configDirectory": "%s"}}\n' "$CLAUDE_CONFIG_DIR" ;;
  *) exit 1 ;;
esac
"#,
        GAME.claude_code.version
    );
    let codex = format!(
        r#"#!/usr/bin/env bash
case "$1" in
  --version) printf 'codex-cli %s\n' '{}' ;;
  login) printf 'Logged in using ChatGPT\n' >&2 ;;
  *) exit 1 ;;
esac
"#,
        GAME.codex.version
    );
    for (name, script) in [("claude", claude), ("codex", codex)] {
        let path = bin.join(name);
        fs::write(&path, script).expect("write fake client");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod fake client");
    }
}

fn write_previous_check(home: &Path, version: &str, fingerprint: &str) {
    fs::create_dir_all(home).expect("client home");
    let record = json!({
        "version": version,
        "fingerprint": fingerprint,
        "seconds": 1_798_000_000u64,
    });
    fs::write(home.join("client-check.json"), record.to_string()).expect("write client-check");
}

#[test]
fn previous_claude_pass_no_longer_admits_while_valid_codex_pass_still_holds() {
    let claude_now = GAME
        .profile(Client::ClaudeCode)
        .expect("claude profile")
        .fingerprint();
    let codex_now = GAME
        .profile(Client::Codex)
        .expect("codex profile")
        .fingerprint();
    assert_ne!(
        claude_now, PREVIOUS_CLAUDE_FINGERPRINT,
        "current claude={claude_now} codex={codex_now}"
    );
    assert_eq!(
        codex_now, PREVIOUS_CODEX_FINGERPRINT,
        "current claude={claude_now} codex={codex_now}"
    );

    let dir = tempfile::tempdir().expect("tempdir");
    let [bin, home, data] = ["bin", "home", "data"].map(|name| {
        let path = dir.path().join(name);
        fs::create_dir(&path).expect("dir");
        path
    });
    write_fake_clients(&bin);

    let path_env = format!("{}:/usr/bin:/bin", bin.display());
    let env: Vec<(OsString, OsString)> = [
        ("PATH", path_env.as_str()),
        ("HOME", &home.display().to_string()),
    ]
    .map(|(k, v)| (OsString::from(k), OsString::from(v)))
    .into();
    let launcher = Launcher {
        game: GAME,
        machine: Machine {
            env: env.clone(),
            root: dir.path().to_owned(),
            data: data.clone(),
        },
    };
    let at = UNIX_EPOCH + Duration::from_secs(1_798_000_000);
    for client in Client::ALL {
        launcher.confirm_no_charges(client, at).expect("confirm");
    }
    write_previous_check(
        &launcher.machine.home(Client::ClaudeCode),
        GAME.claude_code.version,
        PREVIOUS_CLAUDE_FINGERPRINT,
    );
    write_previous_check(
        &launcher.machine.home(Client::Codex),
        GAME.codex.version,
        PREVIOUS_CODEX_FINGERPRINT,
    );

    let claude = launcher.readiness(Client::ClaudeCode);
    assert!(!claude.ready(), "previous Claude pass must not admit");
    assert!(
        claude
            .refused
            .iter()
            .any(|it| matches!(it, Refusal::CheckedWithOtherProfile)),
        "expected CheckedWithOtherProfile, got {:?}",
        claude.refused
    );
    assert!(
        claude
            .found
            .iter()
            .any(|it| matches!(it, Found::SignedIn { .. })),
        "Claude sign-in must stay intact: {:?}",
        claude.found
    );
    assert!(
        claude.found.contains(&Found::NoFurtherCharges),
        "Claude charge confirmation must stay intact: {:?}",
        claude.found
    );
    let turned = why::not_ready(&claude, "the-side-pot");
    assert!(
        turned.why.contains(
            "The way in which Poker starts Claude Code has changed since it was checked."
        ),
        "{turned:?}"
    );

    let codex = launcher.readiness(Client::Codex);
    assert!(
        codex.ready(),
        "valid Codex pass from previous pin must still hold: {:?}",
        codex.refused
    );
    assert!(codex.found.contains(&Found::Checked));
    assert!(codex.found.contains(&Found::NoFurtherCharges));
    assert!(
        codex
            .found
            .iter()
            .any(|it| matches!(it, Found::SignedIn { .. }))
    );

    // Also verify through `Official::check` using an isolated `XDG_DATA_HOME` and fake clients on
    // `PATH`, without touching the owner's real data folder.
    let exe = std::env::current_exe().expect("test executable");
    let xdg = dir.path().join("xdg");
    let xdg_data = xdg.join("poker-unfolded");
    fs::create_dir_all(&xdg_data).expect("xdg data");
    let xdg_launcher = Launcher {
        game: GAME,
        machine: Machine {
            env,
            root: dir.path().to_owned(),
            data: xdg_data,
        },
    };
    for (client, fp) in [
        (Client::ClaudeCode, PREVIOUS_CLAUDE_FINGERPRINT),
        (Client::Codex, PREVIOUS_CODEX_FINGERPRINT),
    ] {
        xdg_launcher
            .confirm_no_charges(client, at)
            .expect("confirm");
        write_previous_check(
            &xdg_launcher.machine.home(client),
            GAME.pin(client).version,
            fp,
        );
    }
    let mut cmd = std::process::Command::new(&exe);
    cmd.args([
        "--exact",
        "profile::official_check_in_isolated_xdg_child",
        "--nocapture",
    ])
    .env_clear()
    .env("PATH", &path_env)
    .env("HOME", &home)
    .env("XDG_DATA_HOME", &xdg)
    .env("POKER_PROFILE_CHILD", "1");
    if let Some(tmpdir) = std::env::var_os("TMPDIR") {
        cmd.env("TMPDIR", tmpdir);
    }
    let output = cmd.output().expect("run Official::check child");
    assert!(
        output.status.success(),
        "Official::check child failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

#[test]
fn official_check_in_isolated_xdg_child() {
    if std::env::var_os("POKER_PROFILE_CHILD").is_none() {
        return;
    }
    let folder = poker_files::Folder::of_the_owner().expect("isolated XDG_DATA_HOME folder");
    let official = Official::new(
        folder.path(),
        std::path::PathBuf::from("the-side-pot"),
        "the-side-pot".to_owned(),
    );
    let claude = official
        .check(Client::ClaudeCode)
        .expect_err("previous Claude pass must not admit a seat");
    assert!(
        claude.why.contains(
            "The way in which Poker starts Claude Code has changed since it was checked."
        ),
        "{claude:?}"
    );
    official
        .check(Client::Codex)
        .expect("valid Codex pass from previous pin must still admit a seat");
}
