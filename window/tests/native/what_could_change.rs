//! Help on who still has a decision and what each of A's choices would leave, on what the next
//! card could do for A's cards or against them, and on what could beat them on the river.
//!
//! Who still decides is the key's, "Turn order and amounts". What the next card could do is
//! derived by hand from "High-hand order" in the rules, with the order of examples of spec #36,
//! "The two answers in #29": a card that both improves and is a danger first, one that loses a
//! lead and ties another before the rest, and the lower rank among examples alike, holdings
//! included.

use std::time::Duration;

use image::Rgb;

use super::desk::{Desk, STILLS, Screen};
use super::{Read, TO_THE_END, go_on, place, read_help, to_the_flop};

/// Help's left column, which scrolls.
const COLUMN: &str = "your hand in help";

/// Opens Help over `screen`, reads it to the end of its column, keeps pictures of it, and closes
/// it again.
fn in_help(desk: &mut Desk, screen: &Screen, step: &str, said: &[&str]) -> Read {
    let open = desk.press(screen, "help");
    let help = read_help(desk, open);
    for words in said {
        help.expect(words);
    }
    help.keep(desk, step);
    let closed = desk.press(help.last(), "close help");
    closed.expect_no("YOUR HAND NOW");
    help
}

/// Where the scrollbar's thumb lies along its track, as parts of the track: from its top, and
/// how long. The thumb is drawn in LILAC on a darker track.
fn thumb(screen: &Screen) -> (f32, f32) {
    let track = screen.area_of("help scrollbar");
    let x = (track.x + track.width / 2.0) as u32;
    let lilac = Rgb([0xd9, 0xcd, 0xf0]);
    let near = |pixel: &Rgb<u8>| pixel.0.iter().zip(lilac.0).all(|(a, b)| a.abs_diff(b) < 24);
    let rows = (track.y as u32..(track.y + track.height) as u32)
        .filter(|y| near(screen.frame.get_pixel(x, *y)));
    let (first, last) = rows.fold((u32::MAX, 0), |(first, last), y| {
        (first.min(y), last.max(y))
    });
    assert!(first <= last, "the thumb is drawn");
    let start = (first as f32 - track.y) / track.height;
    (start, (last - first + 1) as f32 / track.height)
}

/// Fails unless the band at the foot of the column is empty: no line is cut by its edge.
fn nothing_cut_at_the_foot(screen: &Screen) {
    let column = screen.area_of(COLUMN);
    let band = (column.height * 0.012).max(8.0);
    let top = (column.y + column.height - band) as u32;
    let bottom = (column.y + column.height - 2.0) as u32;
    let (left, right) = (column.x as u32, (column.x + column.width) as u32);
    let ground = *screen.frame.get_pixel(left, top);
    for y in top..bottom {
        for x in left..right {
            assert_eq!(
                *screen.frame.get_pixel(x, y),
                ground,
                "a line is cut at the foot"
            );
        }
    }
}

/// Opens Help where its column holds more than shows, and shows how it scrolls: the scrollbar
/// appears, its first view holds `top`, the wheel reaches the column's end, which holds `end`
/// with nothing cut, and the order of hands stays where it was.
fn scrolls(desk: &mut Desk, screen: &Screen, step: &str, top: &[&str], end: &[&str]) -> Read {
    let open = desk.press(screen, "help");
    let (start, length) = thumb(&open);
    assert!(start < 0.01, "the thumb starts at the top: {start}");
    assert!(
        length < 0.98,
        "the thumb is shorter than its track: {length}"
    );
    for words in top {
        open.expect(words);
    }
    let hands = open.still(1500.0, 200.0, 1100.0, 1330.0);
    let help = read_help(desk, open);
    let last = help.last();
    for words in end {
        last.expect(words);
    }
    let (start, after) = thumb(last);
    assert!(
        (start + after - 1.0).abs() < 0.01,
        "the thumb reaches the end: {start}"
    );
    assert!((after - length).abs() < 0.01, "the thumb keeps its length");
    assert_eq!(
        last.changed(&help.top, hands),
        0.0,
        "the order of hands stays"
    );
    nothing_cut_at_the_foot(last);
    let further = desk.wheel(last, COLUMN, true, 5);
    assert!(further.frame == last.frame, "the column ends there");
    help.keep(desk, step);
    let closed = desk.press(last, "close help");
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
    // Key, "Turn order and amounts": "On the flop A acts first and can check, fold or bet
    // 2–198", and every other member answers what A does.
    scrolls(
        desk,
        &flop,
        "help-on-the-flop",
        &["Pair of aces", "WHAT COULD CHANGE", SIX_ON_THE_FLOP],
        &["Check: free. You add nothing and keep 198. Then Bram can check or bet 2 to 30"],
    );
    let help = desk.press(&flop, "help");
    // A little way down, the column keeps its place through a loss of focus and another
    // example: the hand above the example does not move. Two turns leave more of the column
    // below than the next example, a single line, takes away; at the column's end it would
    // end higher instead.
    let down = desk.wheel(&help, COLUMN, true, 2);
    assert!(down.frame != help.frame, "the wheel scrolls the column");
    let above = down.still(480.0, 262.0, 960.0, 230.0);
    desk.focus_away();
    desk.focus();
    let back = desk.look();
    assert_eq!(
        back.changed(&down, above),
        0.0,
        "focus leaves the column where it was"
    );
    desk.keep(&back, "scrolled-a-little");
    // The next example, a holding that beats A now, is two lines shorter, so the control
    // below it comes up by two lines of 42 px.
    let another = desk.press(&back, "another example");
    another.expect_no(SIX_ON_THE_FLOP);
    another.expect("would beat you now.");
    assert_eq!(
        another.changed(&back, above),
        0.0,
        "another example leaves the column where it was"
    );
    let (was, is) = (
        back.area_of("another example"),
        another.area_of("another example"),
    );
    let two_lines = back.still(0.0, 0.0, 0.0, 84.0).height;
    assert_eq!(
        (is.x, is.y),
        (was.x, was.y - two_lines),
        "another example comes up by as much as the example is shorter"
    );
    desk.keep(&another, "another-example");
    let closed = desk.press(&another, "close help");
    // Opened anew, Help starts at the top and with the first example.
    let again = desk.press(&closed, "help");
    again.expect(SIX_ON_THE_FLOP).expect("YOUR HAND NOW");
    let closed = desk.press(&again, "close help");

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
    scrolls(
        desk,
        &decision,
        "help-at-88",
        &["Pair of aces", SIX_ON_THE_FLOP],
        &[
            "You keep 168. Then nobody else has a decision in this round, and the turn comes.",
            // Key, "If A folds instead": "no further betting decision is needed".
            "can win no pot. Then nobody can bet any more in this hand: the rest of the board \
             comes, and the hands still in are shown.",
            "Raise: not open. The bet rose by only 10 since you acted.",
        ],
    );
    // Dragging the thumb to the foot of its track scrolls as far as the wheel does.
    let help = desk.press(&decision, "help");
    let wheeled = desk.wheel(&help, COLUMN, true, TO_THE_END);
    let top = desk.wheel(&wheeled, COLUMN, false, TO_THE_END);
    assert!(
        top.frame == help.frame,
        "the wheel brings the column back to its top"
    );
    let track = top.area_of("help scrollbar");
    let (start, length) = thumb(&top);
    let middle = track.y + (start + length / 2.0) * track.height;
    let x = track.x + track.width / 2.0;
    let dragged = desk.drag(&top, (x, middle), (x, track.y + track.height + 40.0));
    assert!(
        dragged.frame == wheeled.frame,
        "the thumb drags the column to its end"
    );
    desk.press(&dragged, "close help");

    let call = desk.press(&decision, "call");
    let turn = go_on(desk, &call, "The turn: king of diamonds.");
    let twenty = desk.type_into(&turn, "amount", "20");
    desk.click(&twenty, "so far", 1);
    let twenty = desk.after(&twenty);
    let six_on_the_turn = SIX_ON_THE_FLOP;
    // Author-derived: the opening of 20 sets the full increment to 20, so Calla can raise to
    // 40 up to her 68.
    scrolls(
        desk,
        &twenty,
        "turn-with-20",
        &["Pair of aces", six_on_the_turn],
        &["At 20 you add 20 and keep 148. Then Calla can call 20 or raise to 40 to 68."],
    );
    let eighty = desk.type_into(&twenty, "amount", "80");
    desk.click(&eighty, "so far", 1);
    let eighty = desk.after(&eighty);
    // Key: "C has only 68 and may call all-in for 68 or fold, with no raise available." #36:
    // "Include why a raise is closed".
    let help = scrolls(
        desk,
        &eighty,
        "turn-with-80",
        &["Pair of aces", six_on_the_turn],
        &[
            "At 80 you add 80 and keep 88. Then Calla can only call all-in for 68 or fold, as \
             Calla has only 68 in all, not more than the 80 to match.",
        ],
    );
    help.expect_no("raise to 40");
    // Neither preview placed anything.
    eighty.expect("Your decision");

    let bet = desk.press(&eighty, "bet");
    bet.expect("You bet 80.");
    let called = go_on(desk, &bet, "Calla calls 68, all-in.");
    let back = go_on(desk, &called, "12 go back to you");
    let river = go_on(desk, &back, "The river: six of spades.");
    // "Once the river arrives, stop proposing future draws." What a rival could hold is still
    // open until the cards are shown (#47).
    let help = in_help(
        desk,
        &river,
        "help-on-the-river",
        &[
            "WHAT COULD BEAT YOUR HAND",
            "would beat you now.",
            "Nobody can bet any more in this hand: the hands still in are shown.",
        ],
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
    // It all shows at once, so there is no scrollbar.
    assert!(help.below.is_empty(), "the column fits");
    assert_eq!(help.top.control("help scrollbar"), None);
    // The key's fold branch still names what beats A's cards: the next example is one.
    let open = desk.press(&folded, "help");
    let another = desk.press(&open, "another example");
    another.expect("would beat your cards now.");
    desk.keep(&another, "help-after-a-fold-another-example");
    let closed = desk.press(&another, "close help");
    assert!(closed.frame == folded.frame, "the table is as it was");
}

/// On a busy machine the window can get no processor time for longer than a look waits for the
/// picture to stay the same. What a turn of the wheel shows is then still what the window shows
/// once it has handled the turn, and never the picture from before it (#52).
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_window_that_is_held_up_still_scrolls() {
    let held_up = Duration::from_secs(4);
    let mut desk = Desk::open("a_window_that_is_held_up_still_scrolls", STILLS);
    let flop = to_the_flop(&mut desk);
    let help = desk.press(&flop, "help");
    desk.hold_up(held_up);
    let end = desk.wheel(&help, COLUMN, true, TO_THE_END);
    assert!(end.frame != help.frame, "the wheel scrolls the column");
    // Key, "Turn order and amounts", as in the journey above: the column's last choices.
    end.expect("Then Bram can check or bet 2 to 30");
    // At the column's end a turn changes nothing, however late the window handles it.
    desk.hold_up(held_up);
    let further = desk.wheel(&end, COLUMN, true, 5);
    assert!(further.frame == end.frame, "the column ends there");
    desk.hold_up(held_up);
    let top = desk.wheel(&further, COLUMN, false, TO_THE_END);
    assert!(top.frame == help.frame, "the wheel brings the column back");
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
