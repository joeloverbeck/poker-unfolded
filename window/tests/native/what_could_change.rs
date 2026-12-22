//! Help on who still has a decision and what each of A's choices would leave, and on what the
//! next card could do for A's cards or against them.
//!
//! Who still decides is the key's, "Turn order and amounts". What the next card could do is
//! derived by hand from "High-hand order" in the rules, with the order of examples of spec #36,
//! "The two answers in #29": a card that both improves and is a danger first, one that loses a
//! lead and ties another before the rest, and the lower rank among examples alike, holdings
//! included.

use super::desk::{Desk, STILLS, Screen};
use super::{go_on, place, to_the_flop};

/// Opens Help over `screen`, keeps a picture of it, and closes it again.
fn in_help(desk: &mut Desk, screen: &Screen, step: &str, said: &[&str]) -> Screen {
    let help = desk.press(screen, "help");
    for words in said {
        help.expect(words);
    }
    desk.keep(&help, step);
    let closed = desk.press(&help, "close help");
    closed.expect_no("WHAT COULD CHANGE");
    help
}

/// The flop's A♣ 9♦ on A♥ J♠ 6♣ make A A J 9 6. A six makes A A 6 6 J with both sixes on the
/// board, so everyone could use it, and the nine drops out. Six-two, a pair of sixes now, makes
/// three sixes; ace-two, A A J 6 2 now and behind the nine, then ties at A A 6 6 J. No lower
/// card improves A, so the six leads.
const SIX_ON_THE_FLOP: &str = "A six would give you two pair, aces and sixes, and everyone could \
     use it, but a rival holding a six and a two would beat you. Your nine would drop out, \
     turning your lead over an ace and a two into a tie.";

/// Key, "Turn order and amounts", from the flop to the turn, and the turn's lead example. On
/// the turn A A K J 9 meet the same six as on the flop: two pair with the king, and the nine
/// drops out (#36: "A six could improve A yet lose to six-five and tie ace-seven after leading
/// both", of which six-two and ace-two are the lowest).
pub fn help_says_who_still_decides_and_what_a_card_could_do(desk: &mut Desk) {
    let flop = to_the_flop(desk);
    let help = desk.press(&flop, "help");
    help.expect("WHAT COULD CHANGE").expect(SIX_ON_THE_FLOP);
    // Key, "Turn order and amounts": "On the flop A acts first and can check, fold or bet
    // 2–198", and every other member answers what A does.
    help.expect("Check: free. You add nothing and keep 198. Then Bram can check or bet 2 to 30");
    desk.keep(&help, "help-on-the-flop");
    let another = desk.press(&help, "another example");
    another.expect_no(SIX_ON_THE_FLOP);
    another.expect("would beat you now.");
    desk.keep(&another, "another-example");
    let closed = desk.press(&another, "close help");

    let bet = place(desk, &closed, "bet", "20");
    let raised = go_on(desk, &bet, "Bram raises to 30, adding 30, all-in.");
    in_help(
        desk,
        &raised,
        "calla-dorn-and-you-to-decide",
        &[
            "There is nothing for you to decide now.",
            "Still to decide in this round, in order: Calla can call 30 or raise to 50 to 98; \
             then Dorn can call 30 or raise to 50 to 198; then you can only call 10 or fold, as \
             the bet rose by only 10 since you acted, less than a full raise of 20.",
        ],
    );
    let called = go_on(desk, &raised, "Calla calls 30.");
    in_help(
        desk,
        &called,
        "dorn-and-you-to-decide",
        &[
            "Still to decide in this round, in order: Dorn can call 30 or raise to 50 to 198; \
           then you can only call 10 or fold",
        ],
    );
    let decision = go_on(desk, &called, "Dorn folds.");
    in_help(
        desk,
        &decision,
        "help-at-88",
        &[
            "You keep 168. Then nobody else has a decision in this round, and the turn comes.",
            // Key, "If A folds instead": "no further betting decision is needed".
            "can win no pot. Then nobody can bet any more in this hand: the rest of the board \
             comes, and the hands still in are shown.",
        ],
    );

    let call = desk.press(&decision, "call");
    let turn = go_on(desk, &call, "The turn: king of diamonds.");
    let twenty = desk.type_into(&turn, "amount", "20");
    desk.click(&twenty, "so far", 1);
    let twenty = desk.after(&twenty);
    let six_on_the_turn = SIX_ON_THE_FLOP;
    // Author-derived: the opening of 20 sets the full increment to 20, so Calla can raise to
    // 40 up to her 68.
    in_help(
        desk,
        &twenty,
        "turn-with-20",
        &[
            six_on_the_turn,
            "At 20 you add 20 and keep 148. Then Calla can call 20 or raise to 40 to 68.",
        ],
    );
    let eighty = desk.type_into(&twenty, "amount", "80");
    desk.click(&eighty, "so far", 1);
    let eighty = desk.after(&eighty);
    // Key: "C has only 68 and may call all-in for 68 or fold, with no raise available."
    let help = in_help(
        desk,
        &eighty,
        "turn-with-80",
        &["At 80 you add 80 and keep 88. Then Calla can only call all-in for 68 or fold."],
    );
    help.expect_no("raise to 40");
    // Neither preview placed anything.
    eighty.expect("Your decision");

    let bet = desk.press(&eighty, "bet");
    bet.expect("You bet 80.");
    let called = go_on(desk, &bet, "Calla calls 68, all-in.");
    let back = go_on(desk, &called, "12 go back to you");
    let river = go_on(desk, &back, "The river: six of spades.");
    // "Once the river arrives, stop proposing future draws."
    let help = in_help(
        desk,
        &river,
        "help-on-the-river",
        &["Nobody can bet any more in this hand: the hands still in are shown."],
    );
    help.expect_no("WHAT COULD CHANGE")
        .expect_no("would give you");
}

/// Key, "If A folds instead": A keeps the cards and Help, and has no more choices or pot.
pub fn after_a_fold_help_keeps_your_cards_and_who_still_decides(desk: &mut Desk) {
    let flop = to_the_flop(desk);
    let bet = place(desk, &flop, "bet", "20");
    let raised = go_on(desk, &bet, "Bram raises to 30, adding 30, all-in.");
    let called = go_on(desk, &raised, "Calla calls 30.");
    let decision = go_on(desk, &called, "Dorn folds.");
    let folded = desk.press(&decision, "fold");
    let help = in_help(
        desk,
        &folded,
        "help-after-a-fold",
        &[
            "Your best five make a pair of aces.",
            "You have folded, so no card to come can win you a pot.",
            "Nobody can bet any more in this hand: the rest of the board comes, and the hands \
             still in are shown.",
        ],
    );
    help.expect_no("would beat you").expect_no("into a tie");
}

/// Opens the window on `hand` and plays the key's line to A's decision on the turn, or on the
/// flop.
fn on(hand: &str, journey: &'static str, turn: bool) -> (Desk, Screen) {
    let mut desk = Desk::open_on(hand, journey, STILLS);
    let mut screen = desk.look();
    for _ in 0..4 {
        screen = desk.press(&screen, "continue");
    }
    screen = desk.press(&screen, "call");
    screen = go_on(&mut desk, &screen, "Bram checks.");
    screen = go_on(&mut desk, &screen, "The flop: ");
    if turn {
        screen = place(&mut desk, &screen, "bet", "20");
        for _ in 0..3 {
            screen = desk.press(&screen, "continue");
        }
        screen = desk.press(&screen, "call");
        screen = go_on(&mut desk, &screen, "The turn: ");
    }
    screen.expect("Your decision");
    (desk, screen)
}

/// Opens Help and shows one example after another until one says `said`.
fn example_saying(desk: &mut Desk, screen: &Screen, said: &str, step: &str) -> Screen {
    let mut help = desk.press(screen, "help");
    for _ in 0..40 {
        if help.words().iter().any(|line| line.contains(said)) {
            desk.keep(&help, step);
            return help;
        }
        help = desk.press(&help, "another example");
    }
    panic!("no example says {said:?}: {:#?}", help.words());
}

/// Spec #36, "Dangers", first row: A♣ K♦ on A♥ 8♠ 7♦ Q♣. A four leaves A A K Q 8 alone, and
/// gives six-five, high card now, the straight 8 7 6 5 4.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_danger_that_leaves_your_five_alone() {
    let journey = "a_danger_that_leaves_your_five_alone";
    let (mut desk, turn) = on("danger-leaves-your-five", journey, true);
    let help = example_saying(
        &mut desk,
        &turn,
        "With a four, a rival holding a six and a five would beat you.",
        "a-four",
    );
    help.expect_no("A four would give you");
}

/// Spec #36, "Dangers", second row: A♣ Q♦ against A♠ Q♠ on A♥ K♠ 7♠ 2♦, a tie now. The 3♠
/// gives A♠ Q♠ a flush.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_danger_that_breaks_a_tie() {
    let journey = "a_danger_that_breaks_a_tie";
    let (mut desk, turn) = on("danger-breaks-a-tie", journey, true);
    example_saying(
        &mut desk,
        &turn,
        "A rival holding the ace of spades and the queen of spades, who ties you now, would beat \
         you too.",
        "the-three-of-spades",
    )
    .expect("With the three of spades, a rival holding");
}

/// Spec #36, "Dangers", third row: T♣ 2♥ on 9♣ 8♥ 7♦ 6♠. A ten puts T 9 8 7 6 on the board,
/// and two twos, behind A's straight now, then tie it.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_danger_that_puts_your_straight_on_the_board() {
    let journey = "a_danger_that_puts_your_straight_on_the_board";
    let (mut desk, turn) = on("danger-on-the-board", journey, true);
    example_saying(
        &mut desk,
        &turn,
        "turn your lead over two twos into a tie.",
        "a-ten",
    )
    .expect("With a ten, a rival holding a queen and a jack would beat you.");
}

/// Spec #36, "Dangers", last row: A♠ K♠ on Q♠ J♠ T♠, a royal flush, which nothing improves or
/// catches.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn no_danger_to_a_royal_flush() {
    let journey = "no_danger_to_a_royal_flush";
    let (mut desk, flop) = on("no-danger", journey, false);
    let help = example_saying(
        &mut desk,
        &flop,
        "No next card would make your best five stronger, or cost you a lead or a tie.",
        "a-royal-flush",
    );
    assert_eq!(help.control("another example"), None);
}
