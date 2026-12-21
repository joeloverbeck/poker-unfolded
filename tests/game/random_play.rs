//! Many evenings of random legal play. [`RandomEvening`] checks each of them at every step.

use crate::random_evenings::{RandomEvening, Tally};
use crate::support::{accounts, everything_readable};

/// Plays these evenings and says how often each case came up.
///
/// Each one is then played again from its seeds and its accepted steps. Everything that anyone
/// can read is the same, so none of the refused submissions left a trace anywhere.
fn play_evenings(numbers: std::ops::Range<u64>) -> Tally {
    let mut tally = Tally::new();
    for number in numbers {
        let played = RandomEvening::play(number);
        let replayed = played.replayed();
        assert_eq!(accounts(&replayed), accounts(&played.evening));
        let expected = everything_readable(&played.evening);
        assert_eq!(everything_readable(&replayed), expected);
        for (case, times) in played.tally {
            *tally.entry(case).or_insert(0) += times;
        }
    }
    println!("{tally:#?}");
    tally
}

/// The invariants come from the rules: "Finish by reconciling all awards and returns with the
/// total chips committed and the opening/closing stacks", "Only a legal commitment at the
/// current decision changes chips, turn and the action record", and "Reject illegal, duplicate,
/// stale and out-of-turn submissions without affecting the current decision".
#[test]
fn whole_evenings_of_random_legal_play_lose_no_chip_and_double_no_decision() {
    let tally = play_evenings(0..80);
    let rare = [
        "dead buttons",
        "evenings that ended with one member left",
        "evenings that the human ended",
        "hands with three pots",
        "hands with two members",
        "missing small blinds",
        "odd chips",
        "opening bets of 1",
        "raises closed after acting",
        "short big blinds",
        "small blinds that took the whole stack",
    ];
    let missed: Vec<_> = rare.iter().filter(|c| !tally.contains_key(*c)).collect();
    assert!(missed.is_empty(), "never came up: {missed:?}");
}

/// Run it by hand after a change to betting, pots or the deal, with
/// `cargo test --release --test game larger_sweep -- --ignored --nocapture`.
#[test]
#[ignore = "takes six minutes or more in a release build"]
fn a_larger_sweep_of_random_evenings() {
    play_evenings(1_000..101_000);
}
