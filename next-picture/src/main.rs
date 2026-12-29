//! Hands the owner one request for a picture at a time and files what they download from Gemini.
//! The tool is the family's. This names the game and says where its requests are: outside the
//! repository, where the pictures from Gemini stay.

use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(home) = std::env::home_dir() else {
        eprintln!("Error: this computer names no home folder for you");
        return ExitCode::FAILURE;
    };
    let requests = home.join(".local/share/poker-unfolded-pictures");
    unfolded_drawing_requests::run("Poker Unfolded", &requests)
}
