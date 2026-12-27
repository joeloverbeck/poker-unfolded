//! What the owner reads about somebody who cannot come. Issue #99: it is "said in plain words, with
//! what the owner can do about it", and the commands are named there.

use live_seats::{Client, why};
use unfolded_client_launch::{Readiness, Refusal};

fn refused(client: Client, refused: Vec<Refusal>) -> [String; 2] {
    let found = Readiness {
        client,
        version: Some("9.9.9".to_owned()),
        found: Vec::new(),
        refused,
    };
    let said = why::not_ready(&found, "/opt/poker/the-side-pot");
    [said.why, said.remedy]
}

/// "The page says that Poker has to be checked with the new version first": a development session
/// does that, "and then the owner confirms again". That nobody has confirmed anything for it yet
/// follows from it, and is not said besides.
#[test]
fn another_version_has_to_be_checked_first() {
    let installed = "9.9.9".to_owned();
    let causes = vec![
        Refusal::OtherVersion { installed },
        Refusal::ChargesUnconfirmed,
        Refusal::Unchecked,
    ];
    let [why, remedy] = refused(Client::Codex, causes);
    assert_eq!(
        why,
        "Codex 9.9.9 is installed, and Poker has only been checked with Codex 0.180.0."
    );
    assert_eq!(
        remedy,
        "Poker has to be checked with Codex 9.9.9 first. Ask for that in a development session. \
         Afterwards you confirm again that your account allows no charges."
    );
}

/// The first evening on a computer: both steps that the owner has to take are named at once, each
/// with the command as the owner started the program.
#[test]
fn signing_in_and_confirming_are_named_with_their_commands() {
    let causes = vec![Refusal::SignedOut, Refusal::ChargesUnconfirmed];
    let [why, remedy] = refused(Client::ClaudeCode, causes);
    assert!(why.contains("Claude Code is not signed in for the club."));
    assert!(why.contains("no charges past your plan"), "{why}");
    for command in ["sign-in claude", "confirm-no-charges claude"] {
        let command = format!("\u{201c}/opt/poker/the-side-pot {command}\u{201d}");
        assert!(remedy.contains(&command), "{remedy}");
    }
    assert!(remedy.contains("extra usage"), "{remedy}");
}

/// A sign-in that could cost money for every use is never used.
#[test]
fn a_paid_way_to_sign_in_is_refused() {
    let [why, remedy] = refused(Client::Codex, vec![Refusal::ApiKey]);
    assert!(why.contains("can cost money for every use"), "{why}");
    assert!(remedy.contains("sign in with ChatGPT"), "{remedy}");
}
