//! What Poker gives the official clients: the version, the model and the effort of each, the lines
//! that begin and continue a session, and the seat that a launch profile is written for.

use std::path::Path;

use unfolded_client_launch::{Client, Example, Game, Pin};

use crate::launch::Launch;

/// The one tool server of a seat's session, by which its client names the tools.
const SERVER: &str = "side-pot";

/// The variable in which that server finds what the launch admitted.
const ADMISSION: &str = "SIDE_POT_ADMISSION";

/// What a fresh session is first asked.
pub const OPENING: &str = "The club is open: call wait_for_question.";

/// What a session is asked that is to go on.
pub const RETURNING: &str = "Go on with your evening: call wait_for_question.";

/// What stands before the line to type in the window of a client that starts idle.
pub const MARKER: &str = "Type this line into its window: ";

/// To move a pin, change it here and have `live-seats/tests/clients.rs` pass before that is merged. The
/// owner then confirms again that the account allows no charges past the plan.
pub const GAME: Game = Game {
    claude_code: Pin {
        version: "2.1.358",
        // The full name: an alias such as `opus` does not hold a seat to one model.
        model: "claude-opus-5-6",
        effort: "high",
    },
    codex: Pin {
        version: "0.180.0",
        model: "gpt-6.2-sol",
        effort: "high",
    },
    writer: "The Side Pot",
    server: SERVER,
    admission: ADMISSION,
    opening: OPENING,
    returning: RETURNING,
    examples,
};

/// Every member's seat is of one kind.
fn examples(data: &Path) -> Vec<Example> {
    let launch = Launch::example(data);
    vec![Example {
        name: "member",
        seat: launch.seat(Path::new("<the-side-pot>")),
    }]
}

/// The model that plays a member on this client, by the name that its maker gives it, and whose it
/// is.
pub fn played_by(client: Client) -> &'static str {
    match client {
        Client::ClaudeCode => "Played by Claude Opus 5.6, in Claude Code.",
        Client::Codex => "Played by GPT-6.2 Sol, in Codex.",
    }
}
