use bevy::app::AppExit;
use poker_window::{no_options, run};
use staged_hand::StagedHand;

const OPENS: &str = "Opens the staged hand at The Side Pot.";

fn main() -> AppExit {
    match no_options("poker-window", OPENS, std::env::args().skip(1)) {
        Ok(()) => run(StagedHand::start),
        Err(usage) => {
            eprintln!("{usage}");
            AppExit::from_code(2)
        }
    }
}
