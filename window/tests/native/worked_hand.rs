//! The worked line of `docs/rules/first-hand.md` to its end, and the fold it could have been.

use super::desk::{Desk, Screen};
use super::{chosen, expect_like, go_on, help_opens_and_closes, place, to_the_flop};

/// Key, "Turn order and amounts": A bets 20, B is all-in for 30, C calls 30 and D folds.
fn to_the_decision_at_88(desk: &mut Desk) -> Screen {
    let flop = to_the_flop(desk);
    let bet = place(desk, &flop, "bet", "20");
    bet.expect("You bet 20.").expect("178");
    let raised = go_on(desk, &bet, "Bram raises to 30, adding 30, all-in.");
    raised.expect("ALL-IN").expect("Calla decides.");
    let called = go_on(desk, &raised, "Calla calls 30.");
    called.expect("Dorn decides.");
    go_on(desk, &called, "Dorn folds.")
}

/// Key, "Turn order and amounts", "The hand as each member can see it" and "Settlement".
pub fn the_worked_hand_plays_to_its_end(desk: &mut Desk) {
    let flop = to_the_flop(desk);
    flop.expect("Nobody has bet in this round.");
    assert_eq!(flop.words_in("fold"), "Fold keep 198", "a free check too");
    assert_eq!(flop.words_in("check"), "Check free \u{b7} 198 left");
    let sized = desk.type_into(&flop, "amount", "20");
    assert_eq!(sized.words_in("bet"), "Bet to 20 \u{b7} 178 left");
    sized.expect("adds 20").expect("8 before the flop");
    // A press beside the field takes the keyboard from it, which Help does too.
    desk.click(&sized, "so far", 1);
    let sized = desk.after(&sized);
    let help = help_opens_and_closes(desk, &sized, "bet");
    help.expect("Fold: keep 198.");
    help.expect("Bet: to any total from 2, adding 2, up to 198, adding 198. At 20 you add 20");
    help.expect("Call, Raise: not open. Nobody has bet in this round.");
    help.expect("Both of your own cards play.");
    help.keep(desk, "help-with-a-bet-on-show");

    // The preview placed nothing, and the bet costs what it said.
    let bet = desk.press(&sized, "bet");
    bet.expect("You bet 20.").expect("178");
    bet.expect("8 before the flop + 20 now");
    bet.expect("yours, this round \u{b7} 22 this hand");
    assert_eq!(bet.words_in("placed"), "Bet to 20 \u{b7} placed");
    desk.keep(&bet, "you-bet-20");
    let raised = go_on(desk, &bet, "Bram raises to 30, adding 30, all-in.");
    raised
        .expect("ALL-IN")
        .expect("10 of it Bram\u{2019}s, unmatched");
    desk.keep(&raised, "bram-is-all-in");
    // The still has Bram's and Calla's lines read by the time A decides at 88.
    let read = desk.press(&raised, "next");
    let called = go_on(desk, &read, "Calla calls 30.");
    let read = desk.press(&called, "next");
    let decision = go_on(desk, &read, "Dorn folds.");

    decision.expect("Your decision").expect("FOLDED");
    decision.expect("Bram is all-in to 30. You have 20 in.");
    assert_eq!(decision.words_in("fold"), "Fold keep 178");
    assert_eq!(decision.words_in("call"), "Call 10 30 in \u{b7} 168 left");
    assert_eq!(decision.words_in("closed raise"), "Raise not open");
    assert_eq!(decision.control("amount"), None, "nothing to size");
    decision.expect("88").expect("8 before the flop + 80 now");
    decision.expect("The bet rose by only 10 since you acted.");
    decision.expect("32 this hand");
    desk.keep(&decision, "88-to-decide");
    // The chosen still is of this very decision.
    let still = chosen("01-table/g-round-cleared");
    for (what, area) in [
        ("Bram at 88", (200.0, 100.0, 600.0, 800.0)),
        ("Calla at 88", (1300.0, 60.0, 420.0, 640.0)),
        ("the board at 88", (1060.0, 1156.0, 952.0, 258.0)),
        ("your cards at 88", (100.0, 1384.0, 476.0, 322.0)),
        ("your best five at 88", (610.0, 1424.0, 440.0, 252.0)),
        // The chips in the pot are the window's own, as they are at 8 before the flop.
        ("the pot at 88", (2230.0, 1210.0, 170.0, 190.0)),
        ("Fold at 88", (2060.0, 1500.0, 278.0, 144.0)),
        ("Call at 88", (2346.0, 1500.0, 358.0, 144.0)),
    ] {
        expect_like(&decision, &still, what, area);
    }

    let refused = desk.press(&decision, "closed raise");
    refused.expect("Not placed. A raise is not open here. Nothing changed.");
    refused.expect("The bet rose by only 10 since you acted.");
    for part in ["fold", "call", "closed raise", "so far"] {
        let area = decision.area_of(part);
        assert_eq!(refused.changed(&decision, area), 0.0, "{part} is as it was");
    }
    desk.keep(&refused, "raise-refused");
    let help = help_opens_and_closes(desk, &refused, "call");
    help.expect("Call: add 10 to your 20, for 30 in this round. You keep 168.");
    help.expect("Raise: not open. The bet rose by only 10 since you acted.");
    help.expect("The 22 you put in stays in");
    help.keep(desk, "help-at-88");

    let call = desk.press(&refused, "call");
    call.expect("You call 10.").expect("168");
    call.expect("Betting in this round is over.");
    call.expect("yours, this round \u{b7} 32 this hand");
    desk.keep(&call, "you-called-10");
    turn_and_river(desk, &call);
}

/// From the end of the flop's betting, with 98 in the middle.
fn turn_and_river(desk: &mut Desk, call: &Screen) {
    let turn = go_on(desk, call, "The turn: king of diamonds.");
    turn.expect("the king came in, the six dropped out");
    turn.expect("98 from earlier rounds")
        .expect("Your decision");
    turn.expect("yours: 32 this hand");
    desk.keep(&turn, "turn");
    let help = help_opens_and_closes(desk, &turn, "check");
    help.expect("The king of diamonds changed your best five: the king came in, the six");
    help.keep(desk, "help-on-the-turn");

    let bet = place(desk, &turn, "bet", "80");
    bet.expect("You bet 80.").expect("88");
    let called = go_on(desk, &bet, "Calla calls 68, all-in.");
    called.expect("12 of it yours, unmatched").expect("246");
    called.expect("main 98 \u{b7} side 136");
    desk.keep(&called, "calla-is-all-in");
    let back = go_on(
        desk,
        &called,
        "12 go back to you, because nobody matched them.",
    );
    back.expect("100")
        .expect("234")
        .expect("Nobody has a wager left.");
    back.expect("12 went back to you, because nobody matched them. A return is not an award.");
    desk.keep(&back, "12-go-back");

    let river = go_on(desk, &back, "The river: six of spades.");
    river
        .expect("Two pair")
        .expect("the sixes came in, the jack and the nine dropped out");
    river.expect("The board is complete. The cards are shown next.");
    // The turn's bet belongs to the turn.
    assert_eq!(
        river.control("placed"),
        None,
        "no bet is placed on the river"
    );
    // Table Talk can hold Dorn's "the board shows me its twin". Nobody shows cards yet.
    for member in ["You show", "Bram shows", "Calla shows", "Dorn shows"] {
        river.expect_no(member);
    }
    river.expect_no("three sixes");
    desk.keep(&river, "river-before-the-reveal");
    let help = help_opens_and_closes(desk, &river, "so far");
    help.expect("Of your own cards, the ace plays and the nine sits out.");
    help.expect("The king is the fifth card.");
    help.expect_no("three of a kind, sixes");
    help.keep(desk, "help-on-the-river");

    let reveal = desk.press(&river, "continue");
    for shown in [
        "You show ace of clubs and nine of diamonds.",
        "Bram shows six of hearts and five of hearts.",
        "Calla shows ace of diamonds and eight of clubs.",
    ] {
        reveal.expect(shown);
    }
    reveal.expect_no("Dorn shows");
    let cards = |x, y| river.still(x, y, 188.0, 126.0);
    for (name, area) in [
        ("Bram", cards(610.0, 1092.0)),
        ("Calla", cards(1366.0, 884.0)),
    ] {
        assert!(reveal.changed(&river, area) > 0.3, "{name} shows two cards");
    }
    let dorn = river.still(2400.0, 1078.0, 204.0, 130.0);
    assert_eq!(reveal.changed(&river, dorn), 0.0, "Dorn shows nothing");
    desk.keep(&reveal, "reveal");

    let side = go_on(
        desk,
        &reveal,
        "The side pot, 136, is split between equal hands",
    );
    side.expect("68 to you and 68 to Calla").expect("168");
    // Key, "Settlement": "Side, 136 | A 68 + C 68 | A, C | 68 each".
    side.expect("The side pot, 136: 68 each from you and Calla. You and Calla could win it.");
    side.expect("an exact tie").expect("68 each.");
    desk.keep(&side, "side-pot");
    let main = go_on(
        desk,
        &side,
        "The main pot, 98, goes to Bram, with three sixes.",
    );
    // Key: "Main, 98 | A 32 + B 32 + C 32 + D 2 | A, B, C | B 98".
    main.expect("The main pot, 98: 32 each from you, Bram and Calla; 2 from Dorn, who folded.");
    main.expect("You, Bram and Calla could win it.")
        .expect("98 to Bram.");
    main.expect("The hand is over. Play again or leave, at the top right.");
    // Bram and Calla have chips again: neither is all-in any more.
    main.expect_no("ALL-IN");
    assert_eq!(main.control("continue"), None);
    desk.keep(&main, "main-pot-and-the-end");
    let help = help_opens_and_closes(desk, &main, "help");
    help.expect("Two pair").expect("The hand is over.");
    // Key, "Settlement": "On the turn the private nine and eight were the first difference
    // after the aces, king and jack. The river removes that difference."
    help.expect("both have A A K J, then your nine beats Calla\u{2019}s eight.");
    help.expect("you and Calla both have two pair, aces and sixes (A A 6 6 K), with the king");
    help.expect("Bram has three sixes (6 6 6 A K) against your two pair");
    help.expect("12 went back to you");
    // "Start | Committed after return | Awards | Final" and "Total | 532".
    help.expect("You began with 200 and put in 112, of which 12 came back; you won 68 and end");
    help.expect("Bram began with 32 and put in 32; Bram won 98 and ends with 98.");
    help.expect("Calla began with 100 and put in 100; Calla won 68 and ends with 68.");
    help.expect("Dorn began with 200 and put in 2; Dorn won nothing and ends with 198.");
    help.expect("All chips: 532 before the hand and 532 after it.");
    help.keep(desk, "help-at-the-end");
}

/// Key, "If A folds instead": A "retains 178", and Bram wins all 88. `house-rules.md`: a fold
/// gives up "all later decisions on that hand", and "Each member sees their own private cards,
/// even when recalling a folded hand."
pub fn folding_at_88_leaves_a_hand_to_watch(desk: &mut Desk) {
    let decision = to_the_decision_at_88(desk);
    let folded = desk.press(&decision, "fold");
    folded
        .expect("You fold.")
        .expect("178")
        .expect("Pair of aces");
    folded.expect("You have folded. You keep 178, and the 22 you put in stays in the pot.");
    for control in ["fold", "call", "closed raise", "amount"] {
        assert_eq!(folded.control(control), None);
    }
    desk.keep(&folded, "you-folded");
    let help = help_opens_and_closes(desk, &folded, "placed");
    help.expect("You have folded. You keep 178");
    help.expect("Your best five make a pair of aces.");
    help.keep(desk, "help-after-the-fold");
    let again = desk.press(&folded, "placed");
    again.expect("Already placed. Your fold counts once.");

    let turn = go_on(desk, &again, "The turn: king of diamonds.");
    turn.expect_no("Your decision")
        .expect("88 from earlier rounds");
    let mut screen = turn;
    while !screen
        .words()
        .iter()
        .any(|line| line.contains("The river:"))
    {
        screen = desk.press(&screen, "continue");
        screen.expect_no("Your decision");
    }
    screen.expect("the sixes came in");
    desk.keep(&screen, "river-after-the-fold");
    let reveal = desk.press(&screen, "continue");
    reveal.expect("Bram shows").expect("Calla shows");
    reveal.expect_no("You show").expect_no("Dorn shows");
    let end = go_on(
        desk,
        &reveal,
        "The pot, 88, goes to Bram, with three sixes.",
    );
    // Key, "If A folds instead": one pot of 88 for B and C, and "B wins with three sixes".
    end.expect("The pot, 88: 32 each from Bram and Calla; 22 from you, who folded; 2 from Dorn,");
    end.expect("Bram and Calla could win it.")
        .expect("88 to Bram.");
    desk.keep(&end, "bram-wins-88");
}
