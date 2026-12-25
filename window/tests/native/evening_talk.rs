//! What the others say in an evening, and what the owner says to them, with a real mouse and
//! keyboard: a line that is read, answered, played through, or arrives while the owner types, and
//! the talk on the sheet between two hands.
//!
//! Issue #88 names each of these.

use super::between_hands::to_the_end_of_the_first_hand;
use super::desk::{Desk, Screen};

fn in_table_talk(screen: &Screen, line: &str) {
    let talk = screen.words_in("table talk");
    assert!(talk.contains(line), "{line:?} is not in {talk:?}");
}

/// Types into the reply field, which is empty, and sends nothing yet.
fn types(desk: &mut Desk, screen: &Screen, words: &str) -> Screen {
    desk.click(screen, "reply", 1);
    desk.type_text(words);
    let typed = desk.look();
    assert_eq!(typed.typed_in("reply"), words);
    typed
}

/// The first hand up to the turn, with a line or two at every step.
pub fn lines_are_read_answered_and_played_through(desk: &mut Desk) {
    // The line comes with its action, in one picture, and play stops at it.
    let calla = desk.watch_for("You look like a man with a six.");
    calla
        .expect("Calla calls 2.")
        .expect("Calla has said something.")
        .expect("What you have read comes here.");
    assert!(calla.words_in("balloon").contains("sly, to Bram"));
    desk.keep(&calla, "a-line-with-its-action");
    desk.asleep();
    assert!(desk.look().frame == calla.frame, "nothing goes on");

    let read = desk.press(&calla, "next");
    read.expect("Bram is thinking of an answer\u{2026}")
        .expect("Thinking");
    assert_eq!(read.control("balloon"), None);
    in_table_talk(&read, "You look like a man with a six.");
    desk.keep(&read, "somebody-looks-for-an-answer");

    // Bram speaks to the owner, who answers him, and he has one more thing to say.
    let bram = desk.watch_for("Is she always like this?");
    assert!(bram.words_in("balloon").contains("amused, to you"));
    let typed = types(desk, &bram, "Since the day we met.");
    desk.keep(&typed, "you-write-while-a-line-waits");
    desk.keys(&["Return"]);
    let sent = desk.after(&typed);
    in_table_talk(&sent, "Since the day we met.");
    sent.expect("Bram is thinking of an answer\u{2026}");
    assert_eq!(sent.control("balloon"), None, "the reply reads his line");
    assert_eq!(sent.typed_in("reply"), "");
    let bram = desk.watch_for("That explains a lot.");

    // Space goes on once the keyboard is out of the field. Dorn answers a second later, so where a
    // picture takes longer his story is on show already, in a balloon of its own. That Bram's line
    // is read shows in Table Talk, which has no line before that.
    desk.click(&bram, "so far", 1);
    desk.keys(&["space"]);
    let read = desk.after(&bram);
    in_table_talk(&read, "That explains a lot.");

    // Dorn's story comes just before the owner's turn, one sentence at a time.
    desk.watch_for("I had a six once.");
    let first = desk.watch_for("Your decision");
    first.expect("1 of 3");
    assert_eq!(first.control("line scrollbar"), None);
    desk.keep(&first, "a-story-at-its-first-sentence");
    let second = desk.press(&first, "next");
    second.expect("I bet the house on it.").expect("2 of 3");
    // Its last sentence is longer than the balloon.
    let last = desk.press(&second, "next");
    last.expect("3 of 3");
    let talk = last.words_in("table talk");
    assert!(
        !talk.contains("I had a six"),
        "it is not read yet: {talk:?}"
    );
    assert!(last.control("line scrollbar").is_some());
    desk.keep(&last, "a-story-at-its-last-sentence");
    let end = desk.wheel(&last, "line", true, 10);
    let line = last.area_of("line");
    assert!(end.changed(&last, line) > 0.02, "the sentence scrolls");
    desk.keep(&end, "the-end-of-the-story");
    let called = desk.press(&end, "call");
    assert_eq!(called.control("balloon"), None, "the call goes past it");
    called.expect("You call 1.");
}

/// A line arrives on the flop while the owner types. Then they look at what was said before.
pub fn a_line_arrives_while_you_type(desk: &mut Desk) {
    let mut screen = desk.watch_for("You look like a man with a six.");
    for next in ["Is she always like this?", "I had a six once"] {
        desk.press(&screen, "next");
        screen = desk.watch_for(next);
    }
    let yours = desk.watch_for("Your decision");
    desk.press(&yours, "call");
    desk.watch_for("The flop: ");
    let flop = desk.watch_for("Your decision");
    let checked = desk.press(&flop, "check");

    let typed = types(desk, &checked, "Not a six again");
    let bram = desk.watch_for("Careful, friend.");
    assert_eq!(bram.typed_in("reply"), "Not a six again");
    desk.type_text("!");
    let more = desk.after(&bram);
    assert_eq!(more.typed_in("reply"), "Not a six again!");
    desk.keep(&more, "a-line-arrives-while-you-write");
    assert!(more.changed(&typed, more.area_of("balloon")) > 0.1);
    desk.keys(&["Return"]);
    let sent = desk.after(&more);
    in_table_talk(&sent, "Not a six again!");
    assert!(sent.words_in("balloon").contains("Careful, friend."));

    // What was said before stands above, and stays there when the next line is read.
    let above = desk.wheel_up(&sent, "table talk", 2);
    assert!(above.control("talk scrollbar").is_some());
    desk.keep(&above, "table-talk-scrolled");
    let there = above.words_in("table talk");
    let read = desk.press(&above, "next");
    assert_eq!(read.words_in("table talk"), there);
    let next = desk.watch_for_one_of(&["I am careful.", "That explains a lot."]);
    assert_eq!(next.words_in("table talk"), there);
}

/// The talk after a hand: a line on the sheet, a reply there, and a deal that waits for nobody who
/// only looks for something to say.
pub fn talking_and_dealing_on_the_sheet(desk: &mut Desk) {
    let end = to_the_end_of_the_first_hand(desk);
    let sheet = desk.go(&end, "continue");
    sheet
        .expect("TABLE TALK")
        .expect("Hand 1 ended")
        .expect("Bram is thinking of something to say\u{2026}")
        .expect("THINKING");
    desk.keep(&sheet, "somebody-looks-for-words-on-the-sheet");
    let bram = desk.watch_for("Three sixes. Nobody respects the six.");
    bram.expect_no("is thinking of").expect("everyone is ready");
    assert!(bram.words_in("line on show").contains("smug"));
    desk.keep(&bram, "a-line-on-the-sheet");

    let typed = types(desk, &bram, "Calla, you had one too?");
    desk.keep(&typed, "you-write-on-the-sheet");
    desk.keys(&["Return"]);
    let sent = desk.after(&typed);
    in_table_talk(&sent, "Three sixes. Nobody respects the six.");
    in_table_talk(&sent, "Calla, you had one too?");
    sent.expect("Calla is thinking of an answer\u{2026}");
    let calla = desk.watch_for("I had almost forgotten them.");
    desk.click(&calla, "table talk", 1);
    desk.keys(&["space"]);
    let read = desk.after(&calla);
    in_table_talk(&read, "I had almost forgotten them.");

    // Dorn is still looking for something to say, and the hand starts at once.
    read.expect("Dorn is thinking of something to say\u{2026}");
    let second = desk.go(&read, "deal");
    second
        .expect("Blinds 1 / 2 \u{b7} Hand 2")
        .expect_no("is thinking of");
    in_table_talk(&second, "I had almost forgotten them.");
    desk.keep(&second, "dealt-during-the-talk");
}
