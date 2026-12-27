//! Why a member's client cannot play, and what the owner can do about it, in plain words. The owner
//! reads them on the member's page.
//!
//! What a client's own window shows is never among them, because it can hold the member's cards.

use unfolded_client_launch::{Client, NotRecorded, Readiness, Refusal, SettingsFault};
use unfolded_client_terminals::Unopened;

use running_evening::TurnedAway;

use crate::profile::GAME;

/// The commands of the program that the owner started, which their words name.
pub const SIGN_IN: &str = "sign-in";
pub const CONFIRM: &str = "confirm-no-charges";

/// Why this client may not play now, for whoever started `program`.
pub fn not_ready(found: &Readiness, program: &str) -> TurnedAway {
    let of_the_version = |it: &&Refusal| matches!(it, Refusal::OtherVersion { .. });
    // Another version has to be checked first, and everything else follows from that.
    let causes: Vec<&Refusal> = match found.refused.iter().find(of_the_version) {
        Some(version) => vec![version],
        None => found.refused.iter().collect(),
    };
    let said = causes.iter().map(|it| cause(it, found.client, program));
    let (why, mut remedy): (Vec<String>, Vec<String>) = said.unzip();
    remedy.dedup();
    TurnedAway {
        why: why.join(" "),
        remedy: remedy.join(" "),
    }
}

/// Why the owner's confirmation or a passed check could not be kept.
pub fn not_kept(why: &NotRecorded, client: Client, program: &str) -> TurnedAway {
    match why {
        NotRecorded::NoVersion(found) => not_ready(found, program),
        NotRecorded::OtherVersion { installed } => said(other_version(client, installed)),
        NotRecorded::Refused(why) => said(cause(why, client, program)),
    }
}

/// Why no window could be opened for a client.
pub fn no_window(why: &Unopened) -> TurnedAway {
    said(match why {
        Unopened::Tmux(_) => (
            "The members\u{2019} clients run in windows of the program tmux, and it is not \
             installed."
                .to_owned(),
            "Install tmux.".to_owned(),
        ),
        other => (
            format!("The window for their client could not be opened: {other}."),
            START_AGAIN.to_owned(),
        ),
    })
}

/// The clients have no place where they can call.
pub fn no_table(why: &unfolded_agent_transport::Unopened) -> TurnedAway {
    said((
        format!("The members\u{2019} clients would not find the table: {why}."),
        START_AGAIN.to_owned(),
    ))
}

/// Their client ended before they were at the table, at once or after a while in the hall.
pub fn ended(client: Client) -> TurnedAway {
    said((
        format!("{} started, but has ended since.", client.title()),
        "Try once more. If it ends again, Poker has to be looked at with this client.".to_owned(),
    ))
}

/// Their client runs, and its session has no tools to sit at the table with.
pub fn no_tools(client: Client) -> TurnedAway {
    said((
        format!(
            "{} started, but its connection to the table never came about.",
            client.title()
        ),
        "Try once more. If it fails again, Poker has to be looked at with this client.".to_owned(),
    ))
}

/// Their client runs, and its session does not come to the table. Several things look like this from
/// here, so the owner reads of each what they can do.
pub fn silent(client: Client, program: &str) -> TurnedAway {
    let (title, page) = (client.title(), usage_page(client));
    said((
        format!(
            "{title} is running, but nothing has come from it. It looks like this when your plan\u{2019}s \
             allowance is used up for now, when your sign-in no longer holds, when the session has \
             ended its conversation, or when the service does not answer."
        ),
        format!(
            "See at {page} what is left. If nothing is, wait until your allowance is renewed. If \
             something is, try once more, which brings a fresh session. If that does not help, sign \
             in again. {} Poker never goes on at a price.",
            sign_in(client, program)
        ),
    ))
}

/// Their session is at work, so it could not be told to go on.
pub fn at_work(client: Client) -> TurnedAway {
    said((
        format!(
            "They are still thinking: {} is at work on what they were asked.",
            client.title()
        ),
        "Give them more time. If they answer, they are awake again. Or try once more, which has a \
         fresh session take over."
            .to_owned(),
    ))
}

/// Their client runs and never came to where it can be told something.
pub fn not_up(client: Client) -> TurnedAway {
    said((
        format!("{} started, but never got ready.", client.title()),
        "Try once more. If it fails again, Poker has to be looked at with this client.".to_owned(),
    ))
}

/// The owner broke off a new sign-in where there is one already.
pub fn not_signed_in_again(client: Client, program: &str) -> TurnedAway {
    said((
        format!(
            "{} was not signed in anew. The club still has the sign-in from before.",
            client.title()
        ),
        sign_in(client, program),
    ))
}

/// How the owner signs this client in for the club.
fn sign_in(client: Client, program: &str) -> String {
    let with = match client {
        Client::ClaudeCode => "your Claude subscription",
        Client::Codex => "ChatGPT",
    };
    let name = client.name();
    format!(
        "In a terminal, type \u{201c}{program} {SIGN_IN} {name}\u{201d}, and sign in with {with}."
    )
}

/// Nothing could be kept for a session.
pub fn no_file(why: &std::io::Error) -> TurnedAway {
    said((
        format!("The club\u{2019}s folder on this computer could not be written: {why}."),
        "Make room there, or see who may write to it.".to_owned(),
    ))
}

const START_AGAIN: &str = "Close Poker and start it again.";

fn said((why, remedy): (String, String)) -> TurnedAway {
    TurnedAway { why, remedy }
}

fn usage_page(client: Client) -> &'static str {
    match client {
        Client::ClaudeCode => "claude.ai, under Settings and Usage,",
        Client::Codex => "chatgpt.com, under Settings and Usage,",
    }
}

/// Where the account's setting for charges past the plan is, and how it has to be.
pub fn charges_setting(client: Client) -> &'static str {
    match client {
        Client::ClaudeCode => {
            "At claude.ai, under Settings and Usage, extra usage (usage credits) has to be off."
        }
        Client::Codex => {
            "At chatgpt.com, under Settings and Usage, the balance of credits has to be zero and \
             automatic reload off."
        }
    }
}

fn other_version(client: Client, installed: &str) -> (String, String) {
    let (title, pinned) = (client.title(), GAME.pin(client).version);
    (
        format!(
            "{title} {installed} is installed, and Poker has only been checked with {title} \
             {pinned}."
        ),
        format!(
            "Poker has to be checked with {title} {installed} first. Ask for that in a development \
             session. Afterwards you confirm again that your account allows no charges."
        ),
    )
}

/// One cause, and what can be done about it.
fn cause(cause: &Refusal, client: Client, program: &str) -> (String, String) {
    let (title, name) = (client.title(), client.name());
    let sign_in = || sign_in(client, program);
    let check = || {
        format!(
            "Poker has to be checked with {title} first. Ask for that in a development session."
        )
    };
    let take_away = |file: &std::path::Path| format!("Take {} away.", file.display());
    match cause {
        Refusal::NotInstalled => (
            format!("{title} is not installed."),
            format!("Install {title} {}.", GAME.pin(client).version),
        ),
        Refusal::VersionUnread => (
            format!("{title} did not say which version it is."),
            format!("See whether \u{201c}{name} --version\u{201d} works in a terminal."),
        ),
        Refusal::OtherVersion { installed } => other_version(client, installed),
        Refusal::SignInUnread => (
            format!("{title} did not say whether it is signed in for the club."),
            sign_in(),
        ),
        Refusal::SignedOut => (format!("{title} is not signed in for the club."), sign_in()),
        Refusal::OtherSignIn { .. } | Refusal::ApiKey | Refusal::NotChatGpt => (
            format!(
                "{title} is signed in for the club in a way that can cost money for every use."
            ),
            sign_in(),
        ),
        Refusal::ChargesUnconfirmed => (
            format!(
                "You have not confirmed for this version of {title} that your account allows no \
                 charges past your plan."
            ),
            format!(
                "{} Once that is so, type \u{201c}{program} {CONFIRM} {name}\u{201d} in a terminal.",
                charges_setting(client)
            ),
        ),
        Refusal::Unchecked => (
            format!("Poker has not been checked with {title} on this computer."),
            check(),
        ),
        Refusal::CheckedAtOtherVersion { checked } => (
            format!("Poker has only been checked with {title} {checked} on this computer."),
            check(),
        ),
        Refusal::CheckedWithOtherProfile => (
            format!("The way in which Poker starts {title} has changed since it was checked."),
            check(),
        ),
        Refusal::ClaudeCodeSettings { file } | Refusal::CodexSettings { file } => (
            format!(
                "Settings in {} hold for every session of {title} on this computer, and Poker \
                 cannot tell what they would do.",
                file.display()
            ),
            take_away(file),
        ),
        Refusal::HomeSettings { file, fault } => (
            match fault {
                SettingsFault::Sets { key } => format!(
                    "The club\u{2019}s settings of {title} in {} set {key}, which Poker did not \
                     write there.",
                    file.display()
                ),
                _ => format!(
                    "The club\u{2019}s settings of {title} in {} are not as Poker wrote them.",
                    file.display()
                ),
            },
            take_away(file),
        ),
        Refusal::ProfilesHeld { folder } => (
            format!(
                "The club\u{2019}s folder {} holds another way for {title} to sign in.",
                folder.display()
            ),
            format!("Empty {}.", folder.display()),
        ),
        Refusal::SeatSignIn { link, .. } => (
            format!("{title} is signed in for this member in another way than by your sign-in."),
            take_away(link),
        ),
        Refusal::OtherHome => (
            format!("{title} did not keep to the club\u{2019}s own folder."),
            check(),
        ),
        Refusal::CatalogUnread { .. } | Refusal::CatalogRefused | Refusal::ModelMissing => (
            format!("{title} does not offer the model that Poker was checked with."),
            check(),
        ),
        Refusal::File { path, error, .. } => (
            format!("{} could not be used: {error}.", path.display()),
            START_AGAIN.to_owned(),
        ),
        Refusal::RuntimeRemoved { .. } => (
            "Their last session was still ending.".to_owned(),
            "Try once more.".to_owned(),
        ),
        Refusal::RuntimeNotPrivate { folder } => (
            format!("{} is open to others on this computer.", folder.display()),
            take_away(folder),
        ),
        Refusal::StateUnread { file } => (
            format!("{} could not be read.", file.display()),
            take_away(file),
        ),
        other => (
            format!("{title} could not be started ({other:?})."),
            check(),
        ),
    }
}
