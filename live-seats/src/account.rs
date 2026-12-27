//! What the owner does once for each client, with a command in a terminal: they sign the club in, and
//! confirm that their account allows no charges past their plan. The club has homes of its own for
//! the clients, so neither changes how the owner uses them otherwise.

use std::path::Path;
use std::process::Command;
use std::time::SystemTime;

use running_evening::TurnedAway;
use unfolded_client_launch::{Client, Found, Launcher, Machine, Readiness, Refusal};

use crate::profile::GAME;
use crate::why::{self, CONFIRM, SIGN_IN};

/// Runs the client's own way to sign in, in this terminal, for its home in the folder `data`. The
/// owner started this program as `called`.
fn sign_in(client: Client, data: &Path, called: &str) -> Result<String, TurnedAway> {
    let launcher = launcher(data);
    let before = launcher.readiness(client);
    if is_signed_in(&before) {
        return Ok(format!(
            "{} is signed in for the club already.{}",
            client.title(),
            what_is_left(&before, called)
        ));
    }
    let cannot_run = |it: &Refusal| {
        matches!(
            it,
            Refusal::NotInstalled | Refusal::VersionUnread | Refusal::OtherVersion { .. }
        )
    };
    if before.refused.iter().any(cannot_run) {
        return Err(why::not_ready(&before, called));
    }
    let sign_in = launcher.machine.sign_in(client);
    let [program, arguments @ ..] = sign_in.command else {
        unreachable!("a command has a program")
    };
    let ran = Command::new(program)
        .args(arguments)
        .env(sign_in.variable, sign_in.home)
        .status();
    let after = launcher.readiness(client);
    match ran {
        Ok(_) if is_signed_in(&after) => Ok(format!(
            "{} is signed in for the club.{}",
            client.title(),
            what_is_left(&after, called)
        )),
        _ => Err(why::not_ready(&after, called)),
    }
}

/// Keeps the owner's word that this client's account allows no charges past the plan, for the version
/// that Poker was checked with.
fn confirm_no_charges(client: Client, data: &Path, called: &str) -> Result<String, TurnedAway> {
    let confirmed = launcher(data).confirm_no_charges(client, SystemTime::now());
    let version = confirmed.map_err(|error| why::not_kept(&error, client, called))?;
    Ok(format!(
        "Noted for {} {version}: your account allows no charges past your plan. {} If you ever \
         change that, change it back before you play.",
        client.title(),
        why::charges_setting(client)
    ))
}

fn launcher(data: &Path) -> Launcher {
    Launcher {
        game: GAME,
        machine: Machine::this(data),
    }
}

fn is_signed_in(found: &Readiness) -> bool {
    let mut found = found.found.iter();
    found.any(|it| matches!(it, Found::SignedIn { .. }))
}

/// The one step that may still be the owner's.
fn what_is_left(found: &Readiness, called: &str) -> String {
    let unconfirmed = |it: &Refusal| matches!(it, Refusal::ChargesUnconfirmed);
    match found.refused.iter().any(unconfirmed) {
        true => format!(
            " {} Once that is so, type \u{201c}{called} {CONFIRM} {}\u{201d}.",
            why::charges_setting(found.client),
            found.client.name()
        ),
        false => String::new(),
    }
}

/// The two commands, for a program that reads what it was started with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    SignIn,
    ConfirmNoCharges,
}

impl Step {
    pub fn named(word: &str) -> Option<Self> {
        match word {
            SIGN_IN => Some(Step::SignIn),
            CONFIRM => Some(Step::ConfirmNoCharges),
            _ => None,
        }
    }

    pub fn take(self, client: Client, data: &Path, called: &str) -> Result<String, TurnedAway> {
        match self {
            Step::SignIn => sign_in(client, data, called),
            Step::ConfirmNoCharges => confirm_no_charges(client, data, called),
        }
    }
}
