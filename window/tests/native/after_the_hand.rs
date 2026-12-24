//! Looking back at earlier moments, playing the hand again and leaving the table.
//!
//! Issue #40: "Pause and review freeze public play. Show each earlier moment read-only through the
//! game's historical view [...] Never leak later knowledge. [...] Return to the live decision,
//! edits and same speaker, expression and sentence. Ignore Space and stale poker input while
//! reviewing", and "leave after the hand or replay fresh. Restart the exact staged deal from the
//! original stacks and blinds. Clear speech, replies, edits, held keys, pending events, review and
//! old submissions [...] A held Space across replay requires release."

use std::time::Duration;

use super::desk::{Area, Desk, STILLS, Screen};
use super::{go_on, place, read_help, to_the_flop};

/// A rectangle of the still: left, top, width and height.
type Rectangle = (f32, f32, f32, f32);

/// Parts of the table that an earlier moment shows as they were, in the still's pixels: the
/// board, the cards and the faces. Talk, the history's panel and the buttons are not among them.
const AS_THEY_WERE: [(&str, Rectangle); 8] = [
    ("the board", (1071.0, 1166.0, 930.0, 238.0)),
    ("Bram's cards", (610.0, 1092.0, 188.0, 126.0)),
    ("Calla's cards", (1366.0, 884.0, 188.0, 126.0)),
    ("Dorn's cards", (2400.0, 1078.0, 204.0, 130.0)),
    ("your cards", (100.0, 1384.0, 476.0, 322.0)),
    ("Bram's face", (180.0, 330.0, 380.0, 420.0)),
    ("Calla's face", (1400.0, 260.0, 260.0, 300.0)),
    ("Dorn's face", (2500.0, 420.0, 380.0, 400.0)),
];

/// Bram's two cards, face down or shown.
fn bram_cards(screen: &Screen) -> Area {
    screen.still(610.0, 1092.0, 188.0, 126.0)
}

/// The Help sheet itself, inside its rounded corners, without the veiled table around it.
fn sheet(screen: &Screen) -> Area {
    screen.still(476.0, 190.0, 2120.0, 1350.0)
}

fn as_it_was(looked_back: &Screen, live: &Screen) {
    for (what, (x, y, width, height)) in AS_THEY_WERE {
        let area = looked_back.still(x, y, width, height);
        let changed = looked_back.changed(live, area);
        assert_eq!(changed, 0.0, "{what} is as it was then");
    }
}

/// Steps back to the moment at `position` of `live`, and fails unless that is what shows.
fn back_to(desk: &mut Desk, screen: Screen, position: usize, live: usize) -> Screen {
    let at = format!("moment {position} of {live}");
    let mut screen = screen;
    while !screen.words().iter().any(|line| line.contains(&at)) {
        screen = desk.press(&screen, "earlier");
    }
    screen
}

/// Key, "Settlement" and "If A folds instead": "Revisiting the flop decision, the moment just
/// after folding or the river before reveal uses the facts and statuses from that moment".
/// The worked line has 20 moments: the river is the 17th and the decision at 88 the 11th. On the
/// flop your first decision is the 7th and Dorn's the 10th.
pub fn looking_back_after_the_hand_tells_only_what_you_knew(desk: &mut Desk) {
    let flop = to_the_flop(desk);
    let mut screen = place(desk, &flop, "bet", "20");
    for said in ["Bram raises to 30", "Calla calls 30.", "Dorn folds."] {
        screen = go_on(desk, &screen, said);
    }
    let at_88 = screen;
    let help_at_88 = desk.press(&at_88, "help");
    desk.keep(&help_at_88, "help-at-88");
    let closed = desk.press(&help_at_88, "close help");
    let call = desk.press(&closed, "call");
    let turn = go_on(desk, &call, "The turn: king of diamonds.");
    let mut screen = place(desk, &turn, "bet", "80");
    for said in [
        "Calla calls 68",
        "12 go back to you",
        "The river: six of spades.",
    ] {
        screen = go_on(desk, &screen, said);
    }
    let river = screen;
    // Key: "B and C have no chips left to wager." Author-derived: you have 100 and can only watch.
    river.expect("no more betting").expect("Continue to watch");
    let reveal = go_on(desk, &river, "Bram shows");
    let side = go_on(desk, &reveal, "The side pot, 136, is split");
    let end = go_on(desk, &side, "The main pot, 98, goes to Bram");
    assert_eq!(end.control("continue"), None, "the hand is over");

    let back = desk.press(&end, "look back");
    back.expect("LOOKING BACK").expect("moment 19 of 20");
    assert_eq!(back.control("continue"), None, "nothing goes on");
    assert!(back.control("back to now").is_some());
    let at_the_river = back_to(desk, back, 17, 20);
    at_the_river.expect("The river: six of spades.");
    at_the_river.expect("no more betting");
    at_the_river.expect_no("Continue to watch");
    for member in ["You show", "Bram shows", "Calla shows", "Dorn shows"] {
        at_the_river.expect_no(member);
    }
    as_it_was(&at_the_river, &river);
    let face_down = at_the_river.changed(&end, bram_cards(&end));
    assert!(face_down > 0.3, "Bram's cards are face down again");
    desk.keep(&at_the_river, "the-river-looked-back-at");

    let at_88_again = back_to(desk, at_the_river, 11, 20);
    as_it_was(&at_88_again, &at_88);
    assert_eq!(
        at_88_again.words_in("call"),
        "Call 10 30 in \u{b7} 168 left"
    );
    desk.keep(&at_88_again, "88-looked-back-at");
    // Help says what it said then, to the pixel, and nothing of the showdown.
    let help = desk.press(&at_88_again, "help");
    desk.keep(&help, "help-at-88-again");
    let sheet = sheet(&help);
    assert_eq!(
        help.changed(&help_at_88, sheet),
        0.0,
        "Help as it was at 88"
    );
    let read = read_help(desk, help);
    read.expect("Call: add 10 to your 20, for 30 in this round. You keep 168. Then");
    read.expect("Raise: not open. The bet rose by only 10 since you acted.");
    for later in ["THE HANDS SHOWN", "THE POTS", "three sixes", "The turn"] {
        read.expect_no(later);
    }
    read.keep(desk, "help-at-88-looked-back-at");
    let closed = desk.press(read.last(), "close help");
    // A press on a button of the time places nothing.
    let closed = desk.press_in_vain(&closed, "call");

    // Issue #40: "Show each earlier moment read-only", with "rights as they were then".
    let dorns = back_to(desk, closed, 10, 20);
    dorns.expect("Dorn decides").expect("Nothing you press");
    desk.keep(&dorns, "dorns-decision-looked-back-at");
    let yours = back_to(desk, dorns, 7, 20);
    yours.expect("Nothing you press");
    // Key: "On the flop A acts first and can check, fold or bet 2–198."
    assert_eq!(yours.words_in("bet"), "Bet to 2\u{2013}198");
    desk.keep(&yours, "your-flop-decision-looked-back-at");

    let now = desk.press(&yours, "back to now");
    assert!(now.frame == end.frame, "the end of the hand as it was left");
}

/// The key's turn: A has 98 in the middle and opens. With 80 typed and Dorn's sentence waiting,
/// A looks back at the flop and comes back to both.
pub fn looking_back_mid_hand_keeps_your_place(desk: &mut Desk) {
    let flop = to_the_flop(desk);
    let mut screen = place(desk, &flop, "bet", "20");
    for said in ["Bram raises to 30", "Calla calls 30.", "Dorn folds."] {
        screen = go_on(desk, &screen, said);
    }
    let call = desk.press(&screen, "call");
    let turn = go_on(desk, &call, "The turn: king of diamonds.");
    let typed = desk.type_into(&turn, "amount", "80");
    // A press beside the field takes the keyboard from it, and with it the caret.
    desk.click(&typed, "so far", 1);
    let before = desk.after(&typed);
    // Story 42: back to "the same decision and reading position", here a little way up the
    // history.
    let before = desk.wheel_up(&before, "history", 3);
    assert_eq!(before.words_in("bet"), "Bet to 80 \u{b7} 88 left");
    let sentence = before.words_in("balloon");
    assert!(!sentence.is_empty(), "a sentence waits");
    desk.keep(&before, "80-typed-with-a-sentence-waiting");

    let back = desk.press(&before, "look back");
    back.expect("moment 12 of 13").expect("You call 10.");
    for hidden in ["amount", "balloon", "next", "reply"] {
        assert_eq!(back.control(hidden), None, "no {hidden} while looking back");
    }
    let turn_card = back.still(1641.0, 1166.0, 170.0, 238.0);
    assert!(back.changed(&before, turn_card) > 0.3, "no turn yet");
    desk.keep(&back, "the-call-looked-back-at");
    // Space reads nothing, and a press on a button of the time places nothing.
    desk.keys(&["space"]);
    std::thread::sleep(Duration::from_millis(300));
    assert!(desk.look().frame == back.frame, "Space reads nothing");
    let back = desk.press_in_vain(&back, "fold, not now");
    let at_88 = desk.press(&back, "earlier");
    at_88.expect("moment 11 of 13");
    assert_eq!(at_88.words_in("call"), "Call 10 30 in \u{b7} 168 left");
    let at_88 = desk.press_in_vain(&at_88, "call");
    let at_88 = desk.press_in_vain(&at_88, "closed raise");

    let now = desk.press(&at_88, "back to now");
    assert!(
        now.frame == before.frame,
        "the decision, the 80 and the sentence as they were"
    );
    assert_eq!(now.words_in("balloon"), sentence);
    let bet = desk.press(&now, "bet");
    bet.expect("You bet 80.");
}

/// Plays to the end along the key's fold at 88, where Bram wins all 88.
fn fold_at_88(desk: &mut Desk) -> Screen {
    let flop = to_the_flop(desk);
    let mut screen = place(desk, &flop, "bet", "20");
    for said in ["Bram raises to 30", "Calla calls 30.", "Dorn folds."] {
        screen = go_on(desk, &screen, said);
    }
    let mut screen = desk.press(&screen, "fold");
    while screen.control("continue").is_some() {
        screen = desk.press(&screen, "continue");
    }
    screen
}

/// Playing again deals the same hand from the opening stacks, with nothing said, typed or held
/// from the first try.
pub fn playing_again_deals_the_same_hand_afresh(desk: &mut Desk) {
    let opening = desk.look();
    let end = fold_at_88(desk);
    end.expect("88 to Bram.");
    end.expect("The hand is over. Play again or leave, at the top right.");
    assert_eq!(end.words_in("leave"), "Leave");
    // Words typed and never sent.
    let typed = desk.type_into(&end, "reply", "Well played");
    desk.keep(&typed, "the-end-with-a-reply-typed");

    desk.hold("space");
    let again = desk.press(&typed, "play again");
    assert!(again.frame == opening.frame, "the hand as it first opened");
    desk.keep(&again, "dealt-afresh");
    // Bram goes all-in again and speaks while Space is still held.
    let flop = to_the_flop(desk);
    let bet = place(desk, &flop, "bet", "20");
    let bram = go_on(desk, &bet, "Bram raises to 30");
    assert!(bram.words_in("balloon").contains("All of it, then."));
    std::thread::sleep(Duration::from_millis(1500));
    assert!(
        desk.look().frame == bram.frame,
        "a held Space reads nothing"
    );
    desk.release("space");
    desk.keys(&["space"]);
    let read = desk.after(&bram);
    assert_eq!(read.control("balloon"), None, "a fresh press reads it");
    assert!(read.words_in("table talk").contains("All of it, then."));
}

/// The still's pill says that the owner leaves once the hand is over, and a second press takes
/// it back. Author-derived, as in `finish.rs`: everyone folds to A's bet of 198.
pub fn leaving_after_this_hand_closes_the_table(desk: &mut Desk) {
    let opening = desk.look();
    assert_eq!(opening.words_in("leave"), "Leave after this hand");
    let leaving = desk.press(&opening, "leave");
    assert_eq!(leaving.words_in("leave"), "Leaving after this hand");
    let staying = desk.press(&leaving, "leave");
    assert!(
        staying.frame == opening.frame,
        "a second press takes it back"
    );
    let leaving = desk.press(&staying, "leave");
    assert!(leaving.frame != opening.frame);

    let flop = to_the_flop(desk);
    assert_eq!(flop.words_in("leave"), "Leaving after this hand");
    let most = desk.press(&flop, "most");
    let mut screen = desk.press(&most, "bet");
    while screen.control("continue").is_some() {
        screen = desk.press(&screen, "continue");
    }
    screen.expect("8 to you.");
    screen.expect("The hand is over. You are leaving: Leave is at the top right.");
    assert_eq!(screen.control("play again"), None, "no other try");
    assert_eq!(screen.words_in("leave"), "Leave");
    desk.keep(&screen, "the-end-before-leaving");
    desk.press_to_close(&screen, "leave");
}

/// Spec #36: "Try Bram's Q♥ 5♥ in the test deal. Calla now wins that 88. On the call path with
/// this change, A and Calla each get 49 from the main pot and 68 from the side pot." One window
/// plays the call path, and then the fold, dealt again.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn bram_dealt_otherwise_splits_the_call_and_gives_calla_the_fold() {
    let journey = "bram_dealt_otherwise_splits_the_call_and_gives_calla_the_fold";
    let mut desk = Desk::open_on("bram-dealt-otherwise", journey, STILLS);
    let desk = &mut desk;
    let opening = desk.look();
    let flop = to_the_flop(desk);
    let mut screen = place(desk, &flop, "bet", "20");
    for said in ["Bram raises to 30", "Calla calls 30.", "Dorn folds."] {
        screen = go_on(desk, &screen, said);
    }
    let call = desk.press(&screen, "call");
    let turn = go_on(desk, &call, "The turn: king of diamonds.");
    let mut screen = place(desk, &turn, "bet", "80");
    for said in [
        "Calla calls 68",
        "12 go back to you",
        "The river: six of spades.",
        "Bram shows queen of hearts and five of hearts.",
    ] {
        screen = go_on(desk, &screen, said);
    }
    let side = go_on(desk, &screen, "The side pot, 136, is split");
    side.expect("68 each.");
    let main = go_on(desk, &side, "The main pot, 98, is split");
    main.expect("an exact tie").expect("49 each.");
    desk.keep(&main, "the-main-pot-split");
    let help = desk.press(&main, "help");
    let read = read_help(desk, help);
    read.expect("you won 117 and end with 217.");
    read.expect("Bram won nothing and ends with 0.");
    read.expect("Calla won 117 and ends with 117.");
    read.expect("All chips: 532 before the hand and 532 after it.");
    let closed = desk.press(read.last(), "close help");

    let again = desk.press(&closed, "play again");
    assert!(again.frame == opening.frame, "the hand as it first opened");
    let end = fold_at_88(desk);
    end.expect("Calla shows").expect("88 to Calla.");
    desk.keep(&end, "the-fold-gives-calla-the-88");
}
