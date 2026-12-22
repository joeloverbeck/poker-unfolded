//! Input that places nothing: amounts that are no legal total, a press out of turn, and a press
//! on an action that is placed already. The window says so each time.

use super::desk::Desk;
use super::{go_on, to_the_flop};

/// `house-rules.md`: "with a target of 30 and 10 already committed, raising by 20 means raising
/// to 50 and adding 40 chips." A checks, Calla opens for 10, A calls, and Bram, who had
/// checked, raises all-in to 30.
pub fn a_raise_over_30_adds_to_the_10_already_in(desk: &mut Desk) {
    let flop = to_the_flop(desk);
    let checked = desk.press(&flop, "check");
    checked.expect("You check.").expect("Bram decides.");
    assert_eq!(checked.words_in("placed"), "Check placed");

    // Bram's decision is not A's to make, and A's check counts once.
    let out_of_turn = desk.press(&checked, "bet or raise, not now");
    out_of_turn.expect("Not placed. Bram decides now. Nothing changed.");
    let so_far = checked.area_of("so far");
    assert_eq!(out_of_turn.changed(&checked, so_far), 0.0);
    desk.keep(&out_of_turn, "out-of-turn");
    let twice = desk.press(&out_of_turn, "placed");
    twice.expect("Already placed. Your check counts once.");
    assert_eq!(twice.changed(&checked, so_far), 0.0);
    desk.keep(&twice, "already-placed");

    let bram = go_on(desk, &twice, "Bram checks.");
    let calla = go_on(desk, &bram, "Calla bets 10.");
    let dorn = go_on(desk, &calla, "Dorn folds.");
    let called = desk.press(&dorn, "call");
    let raised = go_on(desk, &called, "Bram raises to 30, adding 30, all-in.");
    let mut screen = raised;
    while screen.control("call").is_none() {
        screen = desk.press(&screen, "continue");
    }
    screen.expect("You have 10 in.");
    assert_eq!(screen.words_in("call"), "Call 20 30 in \u{b7} 168 left");

    let empty = desk.type_into(&screen, "amount", "");
    assert_eq!(empty.words_in("raise"), "Raise no amount");
    empty.expect("Type whole chips.");
    let refused = desk.press(&empty, "raise");
    refused.expect("Not placed. Type a whole number of chips. Nothing changed.");
    desk.keep(&refused, "no-amount");
    // The field takes digits alone, so a minus and a point never reach it.
    let digits = desk.type_into(&refused, "amount", "-4.9");
    assert_eq!(digits.words_in("amount"), "49");
    digits
        .expect("The least here is 50.")
        .expect_no("Not placed");
    let refused = desk.press(&digits, "raise");
    refused.expect("Not placed. The least here is 50. Nothing changed.");
    let above = desk.type_into(&refused, "amount", "999999999");
    let refused = desk.press(&above, "raise");
    refused.expect("Not placed. All your chips make 198. Nothing changed.");
    refused.expect("188");
    desk.keep(&refused, "above-the-stack");

    let sized = desk.type_into(&refused, "amount", "50");
    assert_eq!(sized.words_in("raise"), "Raise to 50 \u{b7} 148 left");
    sized.expect("by 20 \u{b7} adds 40").expect("188");
    desk.keep(&sized, "raise-to-50-on-show");
    let raise = desk.press(&sized, "raise");
    raise.expect("You raise to 50, adding 40.").expect("148");
    desk.keep(&raise, "you-raised-to-50");
}
