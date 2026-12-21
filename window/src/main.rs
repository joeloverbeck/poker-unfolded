use bevy::app::AppExit;
use poker_window::{Options, run};

fn main() -> AppExit {
    match Options::parse(std::env::args().skip(1)) {
        Ok(options) => run(options),
        Err(usage) => {
            eprintln!("{usage}");
            AppExit::from_code(2)
        }
    }
}
