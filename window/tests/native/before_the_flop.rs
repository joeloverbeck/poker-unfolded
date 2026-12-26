//! The owner sits down, watches the blinds and the calls, and makes the first decision.

use super::desk::Desk;
use super::{chosen, expect_like, help_opens_and_closes, to_your_first_decision};

/// Key, "Complete diagnostic deal" and "Turn order and amounts": stacks of 200, 32, 100 and
/// 200, A posts 1, B posts 2, C and D call 2 each. A calls 1 more, B checks, and the pot is 8.
pub fn calling_brings_the_flop(desk: &mut Desk) {
    let opening = desk.look();
    opening.expect("The Side Pot").expect("Staged hand");
    for (name, stack) in [("You", "200"), ("Bram", "32"), ("Calla", "100")] {
        opening.expect(name).expect(stack);
    }
    opening.expect("No cards yet").expect_no("Call 1");
    desk.keep(&opening, "opening");

    let small = desk.press(&opening, "continue");
    small.expect("You post the small blind, 1.").expect("199");
    small.expect("No cards yet");
    let yours = small.still(100.0, 1384.0, 476.0, 322.0);
    assert_eq!(small.changed(&opening, yours), 0.0, "no card is dealt yet");
    desk.keep(&small, "small-blind");

    let big = desk.press(&small, "continue");
    big.expect("Bram posts the big blind, 2.");
    big.expect("Ace and nine").expect("two suits, not a pair");
    big.expect("Calla decides first");
    assert!(big.changed(&small, yours) > 0.5, "the two cards are dealt");
    desk.keep(&big, "big-blind");

    let calla = desk.press(&big, "continue");
    calla.expect("Calla calls 2.").expect("Dorn decides");
    // Key: "A has 1 in, can fold, call for 1 more", so there is something to call.
    calla.expect("not your decision");
    let waiting = calla.words_in("check or call, not now");
    assert!(waiting.starts_with("Call"), "it says {waiting:?}");
    desk.keep(&calla, "calla-calls");

    let decision = desk.press(&calla, "continue");
    decision.expect("Dorn calls 2.").expect("Your decision");
    decision.expect("Bram\u{2019}s big blind asks for 2. You have 1 in.");
    assert_eq!(decision.words_in("fold"), "Fold keep 199");
    assert_eq!(
        decision.words_in("call"),
        "Call 1 2 in \u{b7} 198 left",
        "the key's cost of a call"
    );
    assert_eq!(decision.words_in("raise"), "Raise to 4 \u{b7} 196 left");
    decision.expect("7 this round");
    assert_eq!(decision.control("continue"), None);
    desk.keep(&decision, "your-decision");

    // The keyboard presses nothing, and the picture stays while nothing happens.
    desk.keys(&["space", "Return"]);
    assert!(desk.look().frame == decision.frame, "keys place nothing");

    let start = desk.wheel_up(&decision, "history", 12);
    let history = decision.area_of("history");
    assert!(
        start.changed(&decision, history) > 0.0,
        "the history scrolls"
    );
    let fold = decision.area_of("fold");
    assert_eq!(start.changed(&decision, fold), 0.0);
    desk.keep(&start, "history-start");

    let help = help_opens_and_closes(desk, &start, "fold");
    help.expect("You hold ace of clubs and nine of diamonds.");
    help.expect("you have no made hand before the flop");
    help.expect("Raise: to any total from 4, adding 3, up to 200, adding 199.");
    help.expect("Check: not open. There are 2 to match, and you have 1 in.");
    help.expect_no("your hand now");
    help.keep(desk, "help-before-the-flop");
    let order = (1530.0, 296.0, 1056.0, 900.0);
    let chosen_help = chosen("01-table/g-round-cleared-help");
    expect_like(&help.top, &chosen_help, "the order of hands", order);

    // A double click calls once: the second one is for a decision already made.
    desk.click(&start, "call", 2);
    let called = desk.after(&start);
    called.expect("You call 1.").expect("198");
    called.expect("Already placed. Your call of 1 counts once.");
    assert_eq!(called.words_in("placed"), "Call 1 2 in \u{b7} placed");
    assert_eq!(called.control("call"), None);
    desk.keep(&called, "you-called");

    let checked = desk.press(&called, "continue");
    checked.expect("Bram checks.").expect("8 this round");
    checked.expect_no("Already placed");
    let board = checked.still(1071.0, 1166.0, 930.0, 238.0);
    assert_eq!(checked.changed(&called, board), 0.0, "no card has come");
    desk.keep(&checked, "bram-checked");

    let flop = desk.press(&checked, "continue");
    flop.expect("The flop: ace of hearts, jack of spades and six of clubs.");
    flop.expect("Pair of aces").expect("8 before the flop");
    assert!(flop.changed(&checked, board) > 0.3, "three cards came");
    let empty = flop.still(1641.0, 1166.0, 360.0, 238.0);
    assert_eq!(flop.changed(&checked, empty), 0.0, "and only three");
    desk.keep(&flop, "flop");

    // The still shows this hand on this flop, so these parts of the table are its own.
    let still = chosen("01-table/g-round-cleared");
    for (what, area) in [
        ("Bram", (200.0, 100.0, 600.0, 800.0)),
        ("Calla", (1300.0, 60.0, 420.0, 640.0)),
        ("the board", (1060.0, 1156.0, 952.0, 258.0)),
        ("your cards", (100.0, 1384.0, 476.0, 322.0)),
        ("your best five", (610.0, 1424.0, 440.0, 252.0)),
        ("the Help control", (1062.0, 1574.0, 244.0, 82.0)),
    ] {
        expect_like(&flop, &still, what, area);
    }
    let help = help_opens_and_closes(desk, &flop, "check");
    help.expect("Your best five make a pair of aces.");
    help.keep(desk, "help-on-the-flop");
    for (what, area) in [
        ("the order of hands", (1500.0, 256.0, 1100.0, 1270.0)),
        ("the best five in Help", (488.0, 262.0, 900.0, 420.0)),
    ] {
        expect_like(&help.top, &chosen_help, what, area);
    }
}

/// Key, "Turn order and amounts": A may raise "to 4–200 (add 3–199)". Author-derived: 10 adds 9
/// to the 1 already in. Bram and Calla then add 8 each and Dorn folds, so 32 are in the pot.
pub fn only_the_button_places_a_typed_raise(desk: &mut Desk) {
    let decision = to_your_first_decision(desk);
    decision.expect("by 2 \u{b7} adds 3");

    let below = desk.type_into(&decision, "amount", "3");
    assert_eq!(below.words_in("raise"), "Raise not this amount");
    below.expect("The least here is 4.");
    let refused = desk.press(&below, "raise");
    refused.expect("Not placed. The least here is 4. Nothing changed.");
    refused.expect("199").expect("7 this round");
    desk.keep(&refused, "refused");

    let most = desk.press(&refused, "most");
    assert_eq!(most.words_in("raise"), "Raise to 200 \u{b7} 0 left");
    most.expect("by 198 \u{b7} adds 199")
        .expect_no("Not placed");
    let less = desk.press(&most, "less");
    assert_eq!(less.words_in("raise"), "Raise to 199 \u{b7} 1 left");
    let least = desk.press(&less, "least");
    let more = desk.press(&least, "more");
    assert_eq!(more.words_in("raise"), "Raise to 5 \u{b7} 195 left");

    let typed = desk.type_into(&more, "amount", "10");
    assert_eq!(typed.words_in("amount"), "10");
    assert_eq!(typed.words_in("raise"), "Raise to 10 \u{b7} 190 left");
    typed.expect("by 8 \u{b7} adds 9");
    desk.keys(&["Return"]);
    let waiting = desk.look();
    waiting.expect("199").expect("Your decision");
    assert_eq!(waiting.words_in("raise"), "Raise to 10 \u{b7} 190 left");
    desk.keep(&waiting, "raise-to-10-on-show");

    let raised = desk.press(&waiting, "raise");
    raised.expect("You raise to 10, adding 9.").expect("190");
    desk.keep(&raised, "you-raised");
    let mut screen = raised;
    for said in ["Bram calls 8.", "Calla calls 8.", "Dorn folds."] {
        screen = desk.press(&screen, "continue");
        screen.expect(said);
    }
    desk.keep(&screen, "dorn-folded");
    let flop = desk.press(&screen, "continue");
    flop.expect("FOLDED").expect("32 before the flop");
    desk.keep(&flop, "flop");
}
