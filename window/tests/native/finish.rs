//! Other ways for the hand to end: by folds, with a whole-stack call, and with Bram's last 30.

use super::desk::Desk;
use super::{go_on, help_opens_and_closes, place, to_the_flop, to_your_first_decision};

/// `house-rules.md`, "Ending the hand": "If all rivals folded, no board completion or showdown
/// is needed, and the winner takes the contested chips because of the folds." Author-derived:
/// A bets all 198 on the flop, they come back, and the pot is the 8 from before the flop.
pub fn a_bet_that_everyone_folds_to_ends_the_hand(desk: &mut Desk) {
    let flop = to_the_flop(desk);
    let most = desk.press(&flop, "most");
    assert_eq!(most.words_in("bet"), "Bet to 198 \u{b7} 0 left");
    let bet = desk.press(&most, "bet");
    bet.expect("You bet 198, all-in.");
    // Author-derived from "Betting decisions": "An all-in commits every remaining chip".
    bet.expect("All your chips are in");
    desk.keep(&bet, "all-in");
    let mut screen = bet;
    for said in ["Bram folds.", "Calla folds.", "Dorn folds."] {
        screen = go_on(desk, &screen, said);
    }
    screen.expect("Everyone else has folded, so the hand ends here.");
    let back = go_on(
        desk,
        &screen,
        "198 go back to you, because nobody matched them.",
    );
    let end = go_on(
        desk,
        &back,
        "The pot, 8, goes to you, because everyone else folded.",
    );
    end.expect("No cards are shown.");
    end.expect("It goes to you because everyone else folded, with no cards shown: 8 to you.");
    // Dorn's waiting sentence says that "the board shows" a six. Nobody shows cards.
    for member in ["You show", "Bram shows", "Calla shows", "Dorn shows"] {
        end.expect_no(member);
    }
    assert_eq!(end.control("continue"), None);
    // The turn and the river never come, and nobody's cards are turned.
    let undealt = flop.still(1641.0, 1166.0, 360.0, 238.0);
    assert_eq!(end.changed(&flop, undealt), 0.0, "the board stays at three");
    desk.keep(&end, "won-by-the-folds");
    let help = help_opens_and_closes(desk, &end, "help");
    help.expect("You began with 200 and put in 200, of which 198 came back; you won 8 and end");
    help.expect("Bram began with 32 and put in 2; Bram won nothing and ends with 30.");
    help.expect("Calla began with 100 and put in 2; Calla won nothing and ends with 98.");
    help.expect("Dorn began with 200 and put in 2; Dorn won nothing and ends with 198.");
    help.expect("with 206").expect_no("THE HANDS SHOWN");
}

/// `house-rules.md`: "If calling costs the entire remaining stack, identify the resulting pots
/// the caller can win, whether another player could still add chips, and any immediate return."
/// Author-derived: over a raise to 150 Dorn goes all-in to 200. Bram's 32 cap the main pot at
/// 98, with Calla's 2 in it. A and Dorn have 168 more each above that, which is 336.
pub fn a_whole_stack_call_names_its_pots(desk: &mut Desk) {
    let first = to_your_first_decision(desk);
    let raised = place(desk, &first, "raise", "150");
    raised.expect("You raise to 150, adding 149.");
    let bram = go_on(desk, &raised, "Bram calls 30, all-in.");
    let calla = go_on(desk, &bram, "Calla folds.");
    let dorn = go_on(desk, &calla, "Dorn raises to 200, adding 198, all-in.");
    assert_eq!(dorn.words_in("call"), "Call 50 200 in \u{b7} 0 left");
    dorn.expect("This call is all-in.");
    dorn.expect("the main pot of 98 and the side pot of 336");
    dorn.expect("Nobody can add to that.");
    desk.keep(&dorn, "a-call-for-everything");
    let help = help_opens_and_closes(desk, &dorn, "call");
    help.expect("That is your whole stack.");
    help.keep(desk, "help-with-the-whole-stack");
    let refused = desk.press(&dorn, "closed raise");
    refused.expect("Not placed. A raise is not open here. Nothing changed.");
    let mut screen = desk.press(&refused, "call");
    screen.expect("You call 50, all-in.");
    desk.keep(&screen, "you-are-all-in");
    for said in ["The flop: ", "The turn: ", "The river: ", "Dorn shows"] {
        screen = go_on(desk, &screen, said);
    }
    desk.keep(&screen, "three-hands-shown");
    let side = go_on(desk, &screen, "The side pot, 336, goes to you, with ");
    let main = go_on(
        desk,
        &side,
        "The main pot, 98, goes to Bram, with three sixes.",
    );
    main.expect("98 to Bram.");
    desk.keep(&main, "the-end");
    let help = help_opens_and_closes(desk, &main, "help");
    help.expect("you won 336 and end with 336.");
    help.expect("Bram won 98 and ends with 98.");
    help.expect("Calla won nothing and ends with 98.");
    help.expect("Dorn won nothing and ends with 0.");
}

/// Spec #36, "One playable hand": "if A bets 40 instead of 20, Bram can call all-in for 30."
/// A bet that Calla then calls leaves a main and a side pot already on the flop. Author-derived:
/// 8 and three times 30 are 98, and A and Calla have 10 more each.
pub fn bram_answers_a_bet_of_40_with_30(desk: &mut Desk) {
    let flop = to_the_flop(desk);
    let bet = place(desk, &flop, "bet", "40");
    bet.expect("You bet 40.").expect("158");
    let called = go_on(desk, &bet, "Bram calls 30, all-in.");
    desk.keep(&called, "bram-calls-30");
    let calla = go_on(desk, &called, "Calla calls 40.");
    calla.expect("main 98 \u{b7} side 20");
    let dorn = go_on(desk, &calla, "Dorn folds.");
    dorn.expect("Betting in this round is over.");
    let turn = go_on(desk, &dorn, "The turn: king of diamonds.");
    turn.expect("Your decision")
        .expect("118 from earlier rounds");
    desk.keep(&turn, "turn-with-two-pots");
}
