//! Plants a fault in the code, runs a check on it and puts the code back, to show that the
//! check fails when what it guards is broken. It is the family's `plant-fault`, at the
//! revision `Cargo.toml` pins. For all it does and refuses:
//! `cargo run --locked --quiet --example plant-fault -- --help`.

use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::from(unfolded_dev_tools::planted_fault::run_from(
        std::env::args_os(),
    ))
}
