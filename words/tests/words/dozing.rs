//! Whoever has dozed off, and what the owner can do about it.

use poker_unfolded::Seat;
use poker_words as words;
use running_evening::{Dozing, TurnedAway};
use staged_hand::StagedHand;

use crate::support::expect;

/// Spec #85, story 50: a silent member dozes off "with play held at their decision and nothing
/// decided for them".
#[test]
fn a_member_who_is_waited_for_after_silence_is_named() {
    let hand = StagedHand::start();
    let view = hand.view();
    let dozed_off = words::dozed_off(view, Seat::C, &Dozing::Silent);
    expect(&dozed_off, &["Calla has dozed off", "stays with Calla"]);
    let woken = words::dozed_off(view, Seat::C, &Dozing::BeingWoken);
    expect(&woken, &["Calla is being woken", "stays with Calla"]);
    let play_waits = words::play_waits(view, Seat::C, &Dozing::Silent);
    expect(&play_waits, &["waits for Calla", "nobody answers for them"]);
    // Issue #97: "During a hand the owner can wake them again or end the evening."
    expect(&play_waits, &["You can wake them, or end the evening."]);
    let meanwhile = words::play_waits(view, Seat::C, &Dozing::BeingWoken);
    expect(&meanwhile, &["You can end the evening."]);
}

/// Issue #97: "When waking fails, the member's place says why in plain words, as far as the program
/// knows".
#[test]
fn a_place_says_why_somebody_sleeps_and_why_waking_failed() {
    let away = TurnedAway {
        why: "Their client is signed out.".to_owned(),
        remedy: "Sign in and wake them again.".to_owned(),
    };
    let said = "Their client is signed out. Sign in and wake them again.";
    assert_eq!(words::not_woken(Some(&away)), said);
    let said = "Two minutes have passed without a sign of them. Wake them again, and they get two \
                more.";
    assert_eq!(words::not_woken(None), said);
    let asleep = [
        (Dozing::Silent, "no answer for 2 minutes"),
        (Dozing::KeptBeingRefused, "three answers refused"),
        (Dozing::SessionEnded, "their session has ended"),
        (Dozing::BeingWoken, "being woken"),
        (Dozing::NotWoken(Some(away)), "couldn\u{2019}t be woken"),
    ];
    for (dozing, said) in asleep {
        assert_eq!(words::asleep(&dozing), said);
    }
}

/// As on direction M of `art/rounds/02-evening`: "starts once Bram and Dorn are ready".
#[test]
fn a_deal_names_who_has_to_be_awake() {
    let names = ["Bram", "Dorn"].map(str::to_owned);
    let both = words::starts_once_ready(&names);
    assert_eq!(both, "starts once Bram and Dorn are ready");
    let one = words::starts_once_ready(&names[1..]);
    assert_eq!(one, "starts once Dorn is ready");
}
