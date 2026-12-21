use bevy::app::AppExit;
use poker_window::{Options, run};
use staged_hand::StagedHand;

fn main() -> AppExit {
    match Options::parse(std::env::args().skip(1)) {
        Ok(options) => run(options, StagedHand::start()),
        Err(usage) => {
            eprintln!("{usage}");
            AppExit::from_code(2)
        }
    }
}
