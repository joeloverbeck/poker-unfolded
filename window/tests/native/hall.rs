//! Issue #94: from the club's hall to the first hand, with a real mouse and keyboard. The hall is
//! compared with the stills of direction M that the owner chose. No board draws a line for the
//! name, the table before the first hand or anybody who is unable to come.

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::time::Duration;

use super::desk::{Desk, NEW_SCENE, STILLS, Screen};
use super::{chosen, expect_like};

/// The file with the owner's introduction, in the folder of this window.
fn introduction_file(desk: &Desk) -> PathBuf {
    desk.kept_in().join("poker-unfolded/introduction.txt")
}

/// Turns the wheel to the end of a column that is longer than its room, and gives what then shows.
fn read_to_the_end(desk: &mut Desk, screen: &Screen, column: &str) -> Screen {
    let bar = format!("{column} scrollbar");
    assert!(
        screen.control(&bar).is_some(),
        "{column:?} says that it scrolls"
    );
    let end = desk.wheel(screen, column, true, 30);
    assert!(end.frame != screen.frame, "{column:?} scrolls");
    let again = desk.wheel(&end, column, true, 3);
    assert!(again.frame == end.frame, "{column:?} ends there");
    end
}

/// Goes to another page. What only that page has can be pressed after a moment.
fn turn_to(desk: &mut Desk, screen: &Screen, page: &str) -> Screen {
    let there = desk.press(screen, page);
    desk.let_pass(NEW_SCENE);
    there
}

/// Waits until Bram, who sits at the table, has a word for the owner, and reads it.
fn read_the_greeting(desk: &mut Desk) -> Screen {
    let first = desk.watch_for("Evening, Robin.");
    desk.keep(&first, "a-word-before-the-first-hand");
    let second = desk.press(&first, "next");
    second.expect("The kettle is on.");
    desk.press(&second, "next");
    second
}

/// The owner reads who is here, writes their introduction and sits down before Dorn has come. The
/// others take their seats, Bram has a word for them, and the first hand is dealt once Dorn sits.
pub fn the_owner_introduces_themselves_and_sits_down_early(desk: &mut Desk) {
    let hall = desk.look();
    hall.expect("Two are here, one is on the way")
        .expect("0 of 24 characters")
        .expect("you need a name first");
    assert_eq!(hall.typed_in("your name"), "", "nothing is filled in");
    // The line for the name has the keyboard at once.
    desk.type_text("Robin");
    let named = desk.look();
    named
        .expect("5 of 24 characters")
        .expect("the first hand waits for Dorn");
    desk.keep(&named, "the-owners-page");
    let still = chosen("02-evening/m-table-and-sheet-arriving");
    expect_like(&named, &still, "the door", (1970.0, 0.0, 1102.0, 1360.0));
    expect_like(
        &named,
        &still,
        "the members' rows",
        (150.0, 512.0, 545.0, 590.0),
    );
    // The full account of the second proposed answer of #85 scrolls where the board has it.
    let read = read_to_the_end(desk, &named, "what leaves");
    read.expect("Claude the email address of your Anthropic account.");
    desk.keep(&read, "all-that-leaves");

    let bram = turn_to(desk, &read, "first page");
    bram.expect("Sits at your left.")
        .expect("Played by Claude, at Anthropic.")
        .expect("you should never lend me money before midnight.")
        .expect("WHAT LEAVES THIS COMPUTER");
    let still = chosen("02-evening/m-table-and-sheet-arriving-guest");
    expect_like(&bram, &still, "Bram's page", (734.0, 312.0, 1168.0, 470.0));
    expect_like(&bram, &still, "Bram's row", (150.0, 512.0, 545.0, 190.0));
    desk.keep(&bram, "a-members-page");
    let dorn = turn_to(desk, &bram, "third page");
    dorn.expect("Dorn. I came for the olives.")
        .expect_no("I carry letters");

    let yours = turn_to(desk, &dorn, "your page");
    assert_eq!(yours.typed_in("your name"), "Robin");
    desk.click(&yours, "your introduction", 1);
    desk.type_text("Tall, in a grey jumper.\nInk on one cuff.");
    let written = desk.look();
    let words = "Tall, in a grey jumper. Ink on one cuff.";
    assert_eq!(written.typed_in("your introduction"), words);
    written.expect("40 of 600 characters");
    desk.keep(&written, "written");
    assert!(
        !introduction_file(desk).exists(),
        "it is not kept while they write"
    );

    let table = desk.go(&written, "sit down");
    table
        .expect("before the first hand")
        .expect("The first hand waits for Bram, Calla and Dorn.")
        .expect("Taking a seat")
        .expect("On the way")
        .expect("Nothing has been dealt yet.");
    desk.keep(&table, "nobody-sits-yet");
    let file = introduction_file(desk);
    let kept = std::fs::read_to_string(&file).expect("the introduction is kept");
    assert_eq!(kept, "Robin\nTall, in a grey jumper.\nInk on one cuff.");
    let mode = std::fs::metadata(&file).expect("the file").permissions();
    assert_eq!(mode.mode() & 0o777, 0o600, "the owner alone can read it");

    // Bram and Calla take their seats, and Bram has a word for the owner.
    let greeted = read_the_greeting(desk);
    greeted.expect("On the way").expect_no("Hand 1");
    let waits = desk.watch_for("The first hand waits for Dorn.");
    desk.keep(&waits, "it-waits-for-dorn");
    // Without any input the last one comes, and the hand is dealt.
    let dealt = desk.watch_for("Hand 1");
    dealt.expect_no("before the first hand");
    let blinds = desk.watch_for("the big blind, 2.");
    blinds.expect("the small blind, 1.");
    let yours = desk.watch_for("Your decision");
    desk.keep(&yours, "the-first-hand");

    let asked = desk.ask_to_close(&yours);
    asked.expect("End the evening for everyone?");
    let totals = desk.go(&asked, "end it");
    desk.press_to_close(&totals, "close");
    // The next evening offers what was written, and nothing else.
    let mut next = Desk::open_beside(desk, "hall", "what_was_written_is_offered_again");
    let hall = next.look();
    assert_eq!(hall.typed_in("your name"), "Robin");
    assert_eq!(hall.typed_in("your introduction"), words);
    next.press_to_close(&hall, "not tonight");
}

/// "Practice hand" leads to the staged hand and back, and "Not tonight" goes home without a
/// question. After that the owner's own long words scroll, by the bar, the wheel and the keys.
pub fn practice_leads_back_and_not_tonight_goes_home(desk: &mut Desk) {
    let hall = desk.look();
    desk.type_text("Robin");
    let named = desk.after(&hall);
    let practice = desk.go(&named, "practice hand");
    practice
        .expect("Staged hand")
        .expect("Hand 1")
        .expect_no("Leave");
    desk.keep(&practice, "practice");
    let blind = desk.press(&practice, "continue");
    let hall = desk.go(&blind, "back to the hall");
    assert_eq!(hall.typed_in("your name"), "Robin");
    hall.expect("Two are here, one is on the way");
    desk.press_to_close(&hall, "not tonight");
    let file = introduction_file(desk);
    let kept = std::fs::read_to_string(&file).expect("the name is kept");
    assert_eq!(kept, "Robin\n");

    let lines: Vec<String> = (1..=30).map(|line| format!("Line {line}.")).collect();
    std::fs::write(&file, format!("Robin\n{}", lines.join("\n"))).expect("a long introduction");
    let journey = "the_owners_own_long_words_scroll";
    let desk = &mut Desk::open_beside(desk, "hall", journey);
    let hall = desk.look();
    let bar = hall.area_of("your introduction scrollbar");
    desk.keep(&hall, "the-first-lines");
    let top = desk.wheel(&hall, "your introduction", false, 3);
    let words = top.area_of("your introduction");
    assert!(
        top.changed(&hall, words) == 0.0,
        "it opens at its beginning"
    );
    let x = bar.x + bar.width / 2.0;
    let (from, to) = (bar.y + 0.1 * bar.height, bar.y + bar.height);
    let end = desk.drag(&top, (x, from), (x, to));
    desk.keep(&end, "the-last-lines");
    let stays = desk.wheel(&end, "your introduction", true, 3);
    assert!(stays.frame == end.frame, "the bar went to the end");
    let above = desk.wheel_up(&end, "your introduction", 30);
    assert!(above.frame == top.frame, "the same lines as before");
    // What is typed goes where the caret is, and the words follow it there.
    desk.click(&above, "your introduction", 1);
    desk.keys(&["ctrl+End"]);
    desk.type_text(" The end.");
    let typed = desk.look();
    assert!(
        typed
            .typed_in("your introduction")
            .ends_with("Line 30. The end.")
    );
    let last = desk.wheel(&typed, "your introduction", true, 30);
    let words = last.area_of("your introduction");
    assert!(last.changed(&typed, words) < 0.01, "they show the caret");
}

/// Dorn is turned away at first. The owner reads why, and calls him again.
pub fn whoever_cannot_come_is_called_again(desk: &mut Desk) {
    let hall = desk.watch_for("Two are here, one can\u{2019}t come");
    desk.type_text("Robin");
    let named = desk.after(&hall);
    let dorn = turn_to(desk, &named, "third page");
    dorn.expect("Claude Code is not signed in on this computer.")
        .expect("Run claude auth login in a terminal, and then call him again.");
    desk.keep(&dorn, "why-dorn-cannot-come");
    let called = desk.press(&dorn, "call again");
    called.expect("ON THE WAY").expect_no("not signed in");
    let here = desk.watch_for("Everybody is here");
    let table = desk.go(&here, "sit down");
    table.expect("The first hand waits for Bram, Calla and Dorn.");
    read_the_greeting(desk);
    desk.watch_for("Hand 1");
}

/// "Whoever hasn't arrived after two minutes is unable to come." The owner calls Dorn again from
/// the table, and then leaves before any hand is dealt.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn after_two_minutes_the_owner_calls_again_from_the_table_or_leaves() {
    let journey = "after_two_minutes_the_owner_calls_again_from_the_table_or_leaves";
    let mut desk = Desk::open_on("hall-where-dorn-never-comes", journey, STILLS);
    let desk = &mut desk;
    let hall = desk.look();
    desk.type_text("Robin");
    let named = desk.after(&hall);
    let table = desk.go(&named, "sit down");
    table.expect("On the way");
    read_the_greeting(desk);
    desk.watch_for("The first hand waits for Dorn.");
    desk.let_pass(Duration::from_secs(120));
    let absent = desk.look();
    absent
        .expect("Can\u{2019}t come")
        .expect("Two minutes have passed without a sign of them.");
    desk.keep(&absent, "dorn-is-unable-to-come");
    let called = desk.press(&absent, "call again");
    called.expect("On the way").expect_no("Two minutes");
    let asked = desk.go(&called, "leave");
    asked.expect("No hand has been dealt yet.");
    desk.keep(&asked, "leaving-before-the-first-hand");
    let totals = desk.go(&asked, "end it");
    totals
        .expect("THE EVENING IS OVER")
        .expect("No hand was dealt.");
    desk.keep(&totals, "the-totals-without-a-hand");
    desk.press_to_close(&totals, "close");
}

/// "A second window says that an evening is already on and offers only practice. When the first
/// ends, however it ends, a new one can begin."
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_second_window_waits_until_the_first_is_gone() {
    let journey = "a_second_window_waits_until_the_first_is_gone";
    let mut first = Desk::open_on("hall", journey, STILLS);
    first.look().expect("Two are here");
    let mut second = Desk::open_beside(&first, "hall", "the_second_window");
    let on = second.look();
    on.expect("An evening is already on")
        .expect("Practice hand");
    assert_eq!(
        [on.control("sit down"), on.control("your name")],
        [None, None]
    );
    second.keep(&on, "an-evening-is-already-on");
    let practice = second.go(&on, "practice hand");
    let still_on = second.go(&practice, "back to the hall");
    still_on.expect("An evening is already on");
    first.kill();
    second.focus_away();
    second.focus();
    let free = second.watch_for("YOUR NAME");
    assert!(free.control("sit down").is_some());
}

/// The program that the owner tries the hall and the pace of an evening with, on the machine's own
/// clock: it says that a script plays them and that nothing leaves the computer, and its members
/// act by themselves.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn the_scripted_evening_says_what_it_is() {
    let mut desk = Desk::open_scripted("the_scripted_evening_says_what_it_is", STILLS);
    let desk = &mut desk;
    let hall = desk.watch_for("Two are here, one is on the way");
    hall.expect(
        "Nothing. A script on this computer plays Bram, Calla and Dorn, and what they say was \
         written beforehand. Your name and your introduction are kept in a private file here, and \
         nobody else gets them.",
    );
    desk.type_text("Robin");
    let mut page = desk.after(&hall);
    desk.keep(&page, "the-scripted-hall");
    for (press, name) in [
        ("first page", "Bram. "),
        ("second page", "Calla. "),
        ("third page", "Dorn. "),
    ] {
        page = turn_to(desk, &page, press);
        page.expect("Played by a script.").expect(name);
        desk.keep(&page, name.trim_end_matches(". "));
    }
    // Dorn comes after twenty seconds, with no input at all.
    desk.watch_for("Everybody is here");
    let here = desk.look();
    let table = desk.go(&here, "sit down");
    table
        .expect("Scripted members")
        .expect("Bram, Calla and Dorn play and talk by a script");
    // Each takes a seat after four to fourteen seconds. Then the hand is dealt, or somebody has
    // something to say first.
    let played = desk.watch_for_one_of(&["has said something.", "Hand 1"]);
    played.expect("Scripted members");
}
