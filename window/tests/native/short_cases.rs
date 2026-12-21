//! Hands that the owner is never dealt: two short cases of the key, and prepared responses that
//! are missing or illegal. They run at the still's size alone.

use super::desk::{Desk, STILLS};
use super::{go_on, help_opens_and_closes, to_the_flop, to_your_first_decision};

/// Key, "Short cases", "Incomplete opening": "A call followed by D's call leaves A facing 1;
/// under the full-size reopening rule A may call 1 or fold, with no raise."
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_called_opening_of_1_leaves_no_raise() {
    let journey = "a_called_opening_of_1_leaves_no_raise";
    let desk = &mut Desk::open_on("short-opening-called", journey, STILLS);
    let flop = to_the_flop(desk);
    let checked = desk.press(&flop, "check");
    let opened = go_on(desk, &checked, "Bram bets 1, all-in.");
    let calla = go_on(desk, &opened, "Calla calls 1.");
    let decision = go_on(desk, &calla, "Dorn calls 1.");
    assert_eq!(decision.words_in("call"), "Call 1 1 in \u{b7} 49 left");
    decision.expect("The bet rose by only 1 since you acted. A full raise adds at least 2.");
    let refused = desk.press(&decision, "closed raise");
    refused.expect("Not placed. A raise is not open here. Nothing changed.");
    desk.keep(&refused, "raise-refused");
}

/// The same case: "If C raises to 3 and D calls, A may fold, call for 3 (47 left) or raise to
/// 5–50 because a full increase came back around."
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_full_raise_over_an_opening_of_1_lets_you_raise() {
    let journey = "a_full_raise_over_an_opening_of_1_lets_you_raise";
    let desk = &mut Desk::open_on("short-opening-raised", journey, STILLS);
    let flop = to_the_flop(desk);
    let checked = desk.press(&flop, "check");
    let opened = go_on(desk, &checked, "Bram bets 1, all-in.");
    let calla = go_on(desk, &opened, "Calla raises to 3, adding 3.");
    let decision = go_on(desk, &calla, "Dorn calls 3.");
    assert_eq!(decision.words_in("call"), "Call 3 3 in \u{b7} 47 left");
    assert_eq!(decision.words_in("least"), "Least 5");
    assert_eq!(decision.words_in("most"), "Most 50");
    assert_eq!(decision.words_in("raise"), "Raise to 5 \u{b7} 45 left");
    desk.keep(&decision, "raise-from-5-to-50");
}

/// Key, "Short cases", "Short big blind": B "posts the available 1", the call "is still 2 and
/// its legal full raise is to 4–20".
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_big_blind_of_1_still_asks_for_2() {
    let journey = "a_big_blind_of_1_still_asks_for_2";
    let desk = &mut Desk::open_on("short-big-blind", journey, STILLS);
    let decision = to_your_first_decision(desk);
    decision.expect("ALL-IN");
    assert_eq!(decision.words_in("call"), "Call 1 2 in \u{b7} 18 left");
    assert_eq!(decision.words_in("least"), "Least 4");
    assert_eq!(decision.words_in("most"), "Most 20");
    desk.keep(&decision, "raise-from-4-to-20");
}

/// Spec #36: a missing response "visibly" stops the hand and leaves the decision where it was.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn play_stops_where_no_response_is_prepared() {
    let journey = "play_stops_where_no_response_is_prepared";
    let desk = &mut Desk::open_on("no-response", journey, STILLS);
    let flop = to_the_flop(desk);
    let checked = desk.press(&flop, "check");
    checked.expect("Bram decides").expect_no("No response");
    let stopped = desk.press(&checked, "continue");
    stopped.expect("No response is prepared for Bram at this decision.");
    stopped.expect("The decision stays with Bram.");
    stopped.expect("8 before the flop");
    assert_eq!(stopped.control("continue"), None);
    desk.keep(&stopped, "stopped");
    let help = help_opens_and_closes(desk, &stopped, "help");
    help.expect("No response is prepared for Bram");
}

/// The same for a response that the rules do not allow: Bram's is to check against a bet.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn play_stops_where_a_prepared_response_is_illegal() {
    let journey = "play_stops_where_a_prepared_response_is_illegal";
    let desk = &mut Desk::open_on("illegal-response", journey, STILLS);
    let flop = to_the_flop(desk);
    let bet = desk.press(&flop, "bet");
    let stopped = desk.press(&bet, "continue");
    stopped.expect("The response prepared for Bram, to check, is not legal here");
    stopped.expect("There are 2 to match, and Bram has 0 in.");
    stopped.expect("no chips have moved").expect("30");
    assert_eq!(stopped.control("continue"), None);
    desk.keep(&stopped, "stopped");
}
