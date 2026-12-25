//! The sheet between two hands, and how an evening ends there: by closing the window, and by
//! itself. "Leave", and a mark made during the hand, are in `evening.rs`.
//!
//! Issue #87 says what these journeys have to do with a real mouse and keyboard.

use super::desk::{Desk, NEW_SCENE, Screen};
use super::place;

/// Plays the first hand of the worked cards with a call and checks. Everybody pays 2, and Bram's
/// three sixes win 8.
pub fn to_the_end_of_the_first_hand(desk: &mut Desk) -> Screen {
    for (round, button) in [
        ("You have 1 in.", "call"),
        ("The flop: ", "check"),
        ("The turn: ", "check"),
        ("The river: ", "check"),
    ] {
        desk.watch_for(round);
        let yours = desk.watch_for("Your decision");
        desk.press(&yours, button);
    }
    let end = desk.watch_for("Hand 1 is over.");
    end.expect("Bram wins 8 with three of a kind");
    end
}

/// What was typed for the table stands on the sheet too. The picture opens the table as the
/// hand left it, "Back" returns, and only what is bought changes anything.
pub fn topping_up_and_seeing_the_table_again(desk: &mut Desk) {
    let end = to_the_end_of_the_first_hand(desk);
    let end = desk.type_into(&end, "reply", "Three six");
    let sheet = desk.go(&end, "continue");
    sheet
        .expect("AFTER HAND 1")
        .expect("Bram won 8 with three of a kind")
        .expect("staying")
        .expect("Leave with 198");
    assert_eq!(sheet.words_in("top up"), "Top up 2");
    // What was typed at the table has come along.
    assert_eq!(sheet.typed_in("reply"), "Three six");
    desk.keep(&sheet, "the-sheet");
    // The keys do nothing here.
    desk.keys(&["space", "Return"]);
    assert!(desk.look().frame == sheet.frame, "no key changes the sheet");
    let paused = desk.press(&sheet, "pause");
    paused.expect("Paused").expect("The next hand, what you ");
    desk.keep(&paused, "the-sheet-paused");
    let resumed = desk.press(&paused, "resume");
    assert!(resumed.frame == sheet.frame, "the sheet is as it was");

    let topped_up = desk.press(&sheet, "top up");
    topped_up
        .expect("bought in for 202")
        .expect("Leave with 200");
    assert_eq!(topped_up.control("top up"), None);
    desk.keep(&topped_up, "topped-up");

    let table = desk.go(&topped_up, "see the table");
    table.expect("Bram wins 8 with three of a kind");
    assert_eq!(table.typed_in("reply"), "Three six");
    desk.keep(&table, "back-at-the-table");
    let earlier = desk.press(&table, "look back");
    earlier.expect("LOOKING BACK");
    let now = desk.press(&earlier, "back to now");
    let help = desk.press(&now, "help");
    let now = desk.press(&help, "close help");
    assert!(now.frame == table.frame, "the table is as it was");
    let sheet = desk.go(&now, "back");
    assert!(sheet.frame == topped_up.frame, "the sheet is as it was");

    // Closing the window asks once, and so does "Leave".
    for closes in [true, false] {
        let asked = match closes {
            true => desk.ask_to_close(&sheet),
            false => desk.go(&sheet, "leave"),
        };
        asked
            .expect("End the evening for everyone?")
            .expect("You leave with 200");
        desk.keep(&asked, "the-question");
        let stayed = desk.go(&asked, "stay");
        assert!(stayed.frame == sheet.frame, "nothing has changed");
    }
    let asked = desk.ask_to_close(&sheet);
    let totals = desk.go(&asked, "end it");
    totals
        .expect("THE EVENING IS OVER")
        .expect("You leave with 200, which is 2 down.")
        .expect("+6")
        .expect("stayed to the end");
    desk.keep(&totals, "the-totals");
    desk.close();
}

/// Everybody goes all-in, and Bram wins it. The owner buys in again and deals while Calla and Dorn
/// still have to say whether they stay. Rules, "Sit down and leave".
pub fn buying_in_again_and_dealing_early(desk: &mut Desk) {
    let yours = desk.watch_for("Your decision");
    desk.press(&yours, "call");
    let end = desk.watch_for("Hand 1 is over.");
    end.expect("Bram wins 800");
    let sheet = desk.go(&end, "continue");
    sheet
        .expect("You have no chips left. Buy in again, or leave.")
        .expect("Leave with 0")
        .expect("DECIDING")
        .expect("buy in again, or go home?");
    assert_eq!(sheet.words_in("buy in"), "Buy in again for 200");
    assert_eq!(sheet.control("deal"), None, "closed without chips");
    desk.keep(&sheet, "without-chips");
    let bought = desk.press(&sheet, "buy in");
    bought.expect("bought in for 400");
    let dealt = desk.go(&bought, "deal");
    dealt
        .expect("Hand 2 is next")
        .expect("waits for Calla and Dorn. Press to take it back.");
    desk.keep(&dealt, "a-deal-that-waits");
    let taken_back = desk.go(&dealt, "take back");
    taken_back.expect("starts once ");
    desk.go(&taken_back, "deal");
    // Calla says that she stays, then Dorn, and the hand starts by itself.
    desk.watch_for("waits for Dorn. Press to take it back.");
    let second = desk.watch_for("Blinds 1 / 2 \u{b7} Hand 2");
    second.expect("Leave after this hand");

    // In the middle of the hand the window asks before it closes.
    let yours = desk.watch_for("Your decision");
    let asked = desk.ask_to_close(&yours);
    asked.expect("Hand 2 is not over. If the evening ends now, it will count for nobody");
    desk.keep(&asked, "the-question-in-the-middle-of-a-hand");
    let stayed = desk.go(&asked, "stay");
    assert!(stayed.frame == yours.frame, "the decision is as it was");
    let asked = desk.ask_to_close(&stayed);
    let totals = desk.go(&asked, "end it");
    // Bram's 800, and the 200 that each of the others has bought again.
    totals
        .expect("Hand 2 was not finished.")
        .expect("You leave with 200, which is 200 down.")
        .expect("+600");
    assert_eq!(totals.control("see the table"), None);
    desk.keep(&totals, "the-totals-after-an-unfinished-hand");
    desk.press_to_close(&totals, "close");
}

/// Dorn leaves after the first hand, Calla after the second and Bram after the third, which ends
/// the evening.
pub fn the_others_go_home_one_by_one(desk: &mut Desk) {
    let end = to_the_end_of_the_first_hand(desk);
    let sheet = desk.go(&end, "continue");
    desk.keep(&sheet, "before-anyone-leaves");
    let mut sheet = desk.watch_for("left after hand 1");
    sheet.expect("LEFT").expect("everyone is ready");
    desk.keep(&sheet, "dorn-has-left");
    for hand in [2, 3] {
        // Who has left stays on show for a second, and then the hand starts.
        desk.go(&sheet, "deal");
        let dealt = desk.watch_for(&format!("Blinds 1 / 2 \u{b7} Hand {hand}"));
        dealt.expect_no("Dorn");
        if hand == 3 {
            dealt.expect_no("Calla");
        }
        let yours = desk.watch_for("Your decision");
        desk.keep(&yours, &format!("hand-{hand}-with-fewer"));
        let button = ["bet", "raise"].into_iter();
        let button = button.clone().find(|it| yours.control(it).is_some());
        place(desk, &yours, button.expect("a bet or a raise"), "30");
        let over = desk.watch_for(&format!("Hand {hand} is over."));
        over.expect("You win ").expect(": everyone else folded");
        if hand == 2 {
            desk.go(&over, "continue").expect("AFTER HAND 2");
            sheet = desk.watch_for("left after hand 2");
        }
    }
    let over = desk.watch_for("On to everyone\u{2019}s totals.");
    desk.let_pass(NEW_SCENE);
    let totals = desk.go(&over, "continue");
    totals
        .expect("THE EVENING IS OVER")
        .expect("Everybody else has gone home.")
        .expect("left after hand 1")
        .expect("left after hand 2")
        .expect("left after hand 3");
    desk.keep(&totals, "the-totals");
    desk.press_to_close(&totals, "close");
}
