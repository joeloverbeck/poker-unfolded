use bevy::app::AppExit;
use poker_window::{Options, run};
use staged_hand::StagedHand;

const OPENS: &str = "Opens the staged hand at The Side Pot.";

fn main() -> AppExit {
    match Options::parse("poker-window", OPENS, std::env::args().skip(1)) {
        Ok(options) => run(options, StagedHand::start),
        Err(usage) => {
            eprintln!("{usage}");
            AppExit::from_code(2)
        }
    }
}
