use bevy::app::AppExit;
use poker_unfolded::{Evening, NoFreshSeed, Seat, Seed};
use poker_window::{Label, Options, Underway, run_evening};
use running_evening::RunningEvening;
use scripted_members::ScriptedMembers;

const OPENS: &str = "Opens an evening at The Side Pot against three scripted members. Nobody live \
                     plays, and what they say was written beforehand.";

fn main() -> AppExit {
    let options = match Options::parse("scripted-evening", OPENS, std::env::args().skip(1)) {
        Ok(options) => options,
        Err(usage) => {
            eprintln!("{usage}");
            return AppExit::from_code(2);
        }
    };
    match evening() {
        Ok(evening) => run_evening(options, evening),
        Err(error) => {
            eprintln!("scripted-evening: {error}");
            AppExit::error()
        }
    }
}

/// Every seed is drawn when it is needed, so no two evenings are the same.
fn evening() -> Result<Underway, NoFreshSeed> {
    let names = ["You", "Bram", "Calla", "Dorn"].map(str::to_owned);
    let evening = Evening::live(names, Seat::A, Seed::fresh()?, Seed::fresh()?);
    Ok(Underway {
        evening: RunningEvening::start(evening, Seat::A),
        seats: Box::new(ScriptedMembers::new(Seed::fresh()?.number())),
        seeds: Box::new(|| Seed::fresh().ok()),
        label: Label {
            pill: "Scripted members",
            line: "Bram, Calla and Dorn play and talk by a script",
        },
    })
}
