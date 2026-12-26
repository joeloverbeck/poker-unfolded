//! Issue #94: the club's hall in the window's own app, the table before the first hand, and the
//! practice hand between them.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use bevy::math::Vec2;
use poker_files::{Draft, Folder};
use running_evening::{Answer, Asks, Expression, Introduction, Line, Refused, Seats, TurnedAway};
use staged_hand::StagedHand;
use tempfile::TempDir;

use super::*;
use crate::answers::{Comes, Says};
use crate::play::Table;
use crate::tonight::{Expected, Page, Tonight};

const NOTHING_WRONG: Vec<String> = Vec::new();

/// Longer than there is room for beside the rows.
const LEAVES: &str = "Claude plays Bram and Dorn, and GPT plays Calla. When you sit down, \
    Anthropic and OpenAI both get your name and your introduction. Then each gets what is said and \
    played at the table, and the cards of the members that it plays. Your cards go out only if a \
    showdown reveals them. Help and what you type but don’t send never do. Claude Code also tells \
    Claude the email address of your Anthropic account.";

// ---- Who comes, and how ----

type Come = Option<(Duration, Result<(), TurnedAway>)>;

fn at_once(_: Seat, _: u32) -> Come {
    Some((Duration::ZERO, Ok(())))
}

/// Dorn needs half a minute.
fn dorn_late(seat: Seat, _: u32) -> Come {
    let takes = if seat == Seat::D { 30 } else { 0 };
    Some((takes * SECOND, Ok(())))
}

fn dorn_never(seat: Seat, _: u32) -> Come {
    (seat != Seat::D).then_some((Duration::ZERO, Ok(())))
}

/// All three are turned away at the first call, each for a reason that fills several lines.
fn nobody_at_first(_: Seat, call: u32) -> Come {
    let away = TurnedAway {
        why: "The program that plays them is another one than the club has checked, and nobody \
              has looked yet at whether it still keeps its own files and its web search shut away \
              from the evening."
            .to_owned(),
        remedy: "Look for a newer version of the club, or go back to the program that it names in \
                 its README, and then call again."
            .to_owned(),
    };
    let how = if call == 1 { Err(away) } else { Ok(()) };
    Some((Duration::ZERO, how))
}

/// Members who say nothing and keep a list of what they were asked.
struct Noting {
    members: Answers,
    asked: Asked,
}

/// Who was asked what, with the introductions that came along.
type Asked = Arc<Mutex<Vec<(Seat, Asks, Vec<Introduction>)>>>;

impl Seats for Noting {
    fn call(&mut self, seat: Seat, now: Duration) {
        self.members.call(seat, now);
    }

    fn arrivals(&mut self, now: Duration) -> Vec<(Seat, Result<(), TurnedAway>)> {
        self.members.arrivals(now)
    }

    fn ask(&mut self, question: &Question, now: Duration) {
        let introductions = question.introductions.values().cloned().collect();
        let mut asked = self.asked.lock().unwrap();
        asked.push((question.seat, question.asks, introductions));
        self.members.ask(question, now);
    }

    fn withdraw(&mut self, question: u32) {
        self.members.withdraw(question);
    }

    fn answers(&mut self, now: Duration) -> Vec<Answer> {
        self.members.answers(now)
    }

    fn refuse(&mut self, answer: &Answer, why: Refused, now: Duration) {
        self.members.refuse(answer, why, now);
    }

    fn next_answer(&self) -> Option<Duration> {
        self.members.next_answer()
    }
}

/// Where the club keeps its files, with nothing in it yet.
fn a_folder() -> TempDir {
    tempfile::tempdir().expect("a folder for the test")
}

/// What the file in this folder holds.
fn kept(place: &Path) -> Option<Draft> {
    Folder::at(place).introduction().expect("it can be read")
}

fn keep(place: &Path, name: &str, words: &str) {
    let draft = Draft {
        name: name.to_owned(),
        words: words.to_owned(),
    };
    Folder::at(place).keep(&draft).expect("it can be kept");
}

/// Everybody takes their seat and plays after a second each, and has a line only as `says` tells.
fn tonight(place: &Path, comes: Comes, says: Says) -> (Tonight, Asked) {
    let asked = Asked::default();
    let answers = |question: &Question, _: u32| vec![(SECOND, reply(question, calls))];
    let members = Answers::of(answers, |_| None).who_say(says);
    let expected = |name: &str, words: &str| Expected {
        introduction: Introduction::new(name, words).unwrap(),
        played_by: "Played by a test.".to_owned(),
    };
    let long = "I carry letters.\n".repeat(30);
    let mut numbers = 1..;
    let tonight = Tonight {
        members: [
            expected("Bram", long.trim()),
            expected("Calla", "Calla. I say little."),
            expected("Dorn", "Dorn. I came for the olives."),
        ],
        seats: Box::new(Noting {
            members: members.who_come(comes),
            asked: Arc::clone(&asked),
        }),
        seeds: Box::new(move || numbers.next().map(Seed::recorded)),
        label: Label {
            pill: "Test evening",
            line: "the members answer as a test tells them",
        },
        leaves: LEAVES.to_owned(),
        folder: Some(Folder::at(place)),
        practice: Arc::new(StagedHand::start),
    };
    (tonight, asked)
}

fn hall(place: &Path, comes: Comes) -> Played {
    Played::in_the_hall(tonight(place, comes, |_| None).0)
}

impl Played {
    fn says_each(&mut self, all: &[&str]) {
        for one in all {
            assert!(self.says(one), "no {one:?} in {:#?}", self.words());
        }
    }

    fn writes(&mut self, field: &str, words: &str) {
        self.fill(field, words);
        self.next();
    }

    /// Clicks this once, and lets the time pass in which another click would still count for what
    /// was there before.
    fn chooses(&mut self, control: &str) {
        self.click(control);
        self.next();
        self.later(crate::JUST_NOW);
    }

    fn is_in_the_hall(&self) -> bool {
        self.table().hall().is_some()
    }
}

// ---- The sheet ----

#[test]
fn the_hall_opens_on_the_owners_page_and_says_who_is_here() {
    let place = a_folder();
    let mut hall = hall(place.path(), dorn_late);
    hall.says_each(&["TONIGHT", "Two are here, one is on the way"]);
    hall.says_each(&[
        "YOUR NAME",
        "YOUR INTRODUCTION",
        "WHAT LEAVES THIS COMPUTER",
    ]);
    hall.says_each(&["0 of 24 characters", "0 of 600 characters"]);
    let here = hall.words().iter().filter(|it| *it == "HERE").count();
    assert_eq!((here, hall.says("ON THE WAY")), (2, true));
    // Nothing is filled in, and the owner can begin to write at once.
    assert_eq!(
        [
            hall.typed_in("your name"),
            hall.typed_in("your introduction")
        ],
        ["", ""]
    );
    assert_eq!(hall.has_the_keyboard(), Some("your name"));
    let offered = [
        "first page",
        "not tonight",
        "practice hand",
        "second page",
        "sit down",
        "third page",
        "your introduction",
        "your name",
        "your page",
    ];
    assert_eq!(hall.offered(), offered);
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    hall.until_due();
    assert!(hall.says("Everybody is here"));
}

#[test]
fn a_members_page_tells_of_them_and_scrolls_at_its_full_size() {
    let place = a_folder();
    let mut hall = hall(place.path(), dorn_late);
    for (page, tells) in [
        ("first page", ["Bram", "Sits at your left.", "HERE"]),
        ("second page", ["Calla", "Sits across from you.", "HERE"]),
        ("third page", ["Dorn", "Sits at your right.", "ON THE WAY"]),
    ] {
        hall.chooses(page);
        hall.says_each(&tells);
        hall.says_each(&[
            "INTRODUCTION",
            "Played by a test.",
            "WHAT LEAVES THIS COMPUTER",
        ]);
        assert!(hall.on_show("portrait"), "{page}");
        // The fields are of the owner's page alone.
        assert!(!hall.on_show("your name") && !hall.on_show("your introduction"));
        assert!(!hall.says("YOUR NAME"));
        assert_eq!(hall.unreadable(), NOTHING_WRONG, "{page}");
    }
    assert!(!hall.on_show("introduction scrollbar"), "Dorn's is short");
    hall.chooses("first page");
    assert!(hall.on_show("introduction scrollbar"));
    assert_eq!(hall.size_of("I carry letters."), 42.0);
    hall.turn_the_wheel("introduction", 2.0);
    let read = hall.scrolled("introduction");
    assert!(read > 0.0);
    // Dorn's arrival pulls nothing away.
    hall.until_due();
    assert!(hall.says("Everybody is here"));
    assert_eq!(hall.scrolled("introduction"), read);
    // The next page begins at its top.
    hall.chooses("second page");
    hall.chooses("first page");
    assert_eq!(hall.scrolled("introduction"), 0.0);
}

/// The full account of the second proposed answer of #85, on every page.
#[test]
fn what_leaves_the_computer_stands_in_sight_on_every_page() {
    let place = a_folder();
    let mut hall = hall(place.path(), nobody_at_first);
    for page in ["your page", "first page", "second page", "third page"] {
        hall.chooses(page);
        assert!(hall.on_show("what leaves"), "{page}");
        assert_eq!(hall.lines_in("what leaves"), [LEAVES], "{page}");
        assert!(hall.on_show("what leaves scrollbar"), "{page}");
    }
    assert_eq!(hall.scrolled("what leaves"), 0.0);
    hall.turn_the_wheel("what leaves", 3.0);
    let read = hall.scrolled("what leaves");
    assert!(read > 0.0);
    hall.chooses("your page");
    assert_eq!(
        hall.scrolled("what leaves"),
        read,
        "it stays where it was read"
    );
}

// ---- What the owner writes ----

#[test]
fn nobody_sits_down_without_a_name() {
    let place = a_folder();
    let (tonight, asked) = tonight(place.path(), at_once, |_| None);
    let mut hall = Played::in_the_hall(tonight);
    hall.says_each(&["You need a name to sit down", "you need a name first"]);
    hall.writes("your introduction", "Tall, in a grey jumper.");
    hall.chooses("first page");
    hall.chooses("sit down");
    assert!(hall.is_in_the_hall());
    assert_eq!(
        hall.table().hall().unwrap().page,
        Page::Yours,
        "it says why"
    );
    hall.writes("your name", "   ");
    hall.chooses("sit down");
    assert!(hall.is_in_the_hall(), "spaces are no name");
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    assert!(asked.lock().unwrap().is_empty());
    hall.writes("your name", "Robin");
    assert!(!hall.says("You need a name") && hall.says("everybody is here"));
    hall.chooses("sit down");
    assert!(!hall.is_in_the_hall());
}

/// "Each length shows against its limit." A longer text is not lost, and is not shared.
#[test]
fn both_lengths_show_and_a_longer_text_is_neither_cut_nor_taken() {
    let place = a_folder();
    let mut hall = hall(place.path(), at_once);
    // Letters are counted, and not their bytes.
    let (name, words) = ("Zoë of the Longest Stair", "é".repeat(600));
    assert_eq!(name.chars().count(), 24);
    hall.writes("your name", name);
    hall.writes("your introduction", &words);
    hall.says_each(&["24 of 24 characters", "600 of 600 characters"]);
    assert!(!hall.says("too long"));
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    let long = format!("{words}{words}");
    hall.writes("your introduction", &long);
    hall.says_each(&["1200 of 600 characters", "your page says what is wrong"]);
    assert_eq!(hall.typed_in("your introduction"), long);
    hall.chooses("sit down");
    assert!(hall.is_in_the_hall());
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    hall.writes("your introduction", "");
    hall.writes("your name", &format!("{name}!"));
    assert!(hall.says("25 of 24 characters"));
    hall.chooses("sit down");
    assert!(hall.is_in_the_hall());
    // The introduction may stay empty.
    hall.writes("your name", name);
    hall.chooses("sit down");
    assert!(!hall.is_in_the_hall());
}

/// Tab and Enter lead from the name to the words, where Enter begins a line. Whoever arrives takes
/// neither the keyboard nor the caret.
#[test]
fn an_arrival_does_not_disturb_the_writing() {
    let place = a_folder();
    let mut hall = hall(place.path(), dorn_late);
    hall.keys("Robin\nTall\nGrey");
    hall.next();
    assert_eq!(hall.typed_in("your name"), "Robin");
    assert_eq!(hall.has_the_keyboard(), Some("your introduction"));
    hall.until_due();
    assert!(hall.says("Everybody is here"));
    hall.keys(" jumper");
    hall.next();
    assert_eq!(hall.typed_in("your introduction"), "Tall\nGrey jumper");
    assert!(hall.says("16 of 600 characters"));
    // The keyboard goes with the page, and what was written stays.
    hall.chooses("second page");
    hall.keys("lost");
    hall.next();
    hall.chooses("your page");
    assert_eq!(hall.typed_in("your introduction"), "Tall\nGrey jumper");
}

/// "A long text scrolls beside a visible scrollbar", also the owner's own.
#[test]
fn the_owners_long_words_scroll_by_the_wheel_the_bar_and_the_caret() {
    let place = a_folder();
    let lines: Vec<String> = (1..=30).map(|line| format!("line {line}")).collect();
    keep(place.path(), "Robin", &lines.join("\n"));
    let mut hall = hall(place.path(), at_once);
    let bar = "your introduction scrollbar";
    assert!(hall.on_show(bar));
    let top = hall.scrolled_in("your introduction");
    assert_eq!(top, 0.0, "it opens at its beginning");
    hall.turn_the_wheel("your introduction", 2.0);
    let down = hall.scrolled_in("your introduction");
    assert_eq!(down, 2.0 * 68.0, "a line at each notch");
    // A click below the thumb goes on by a page. The words and the bar stay together.
    let area = hall.area_of(bar);
    hall.click_at(Vec2::new(area.center().x, area.max.y - 4.0));
    hall.next();
    let further = hall.scrolled_in("your introduction");
    assert!(further > down, "{further}");
    hall.turn_the_wheel("your introduction", 40.0);
    let end = hall.scrolled_in("your introduction");
    assert_eq!(end, 18.0 * 68.0, "30 lines, of which 12 show");
    hall.turn_the_wheel("your introduction", -40.0);
    assert_eq!(hall.scrolled_in("your introduction"), 0.0);
    // The caret has stayed at the end, and what is typed there comes into view.
    hall.fill("your introduction", &format!("{}!", lines.join("\n")));
    hall.next();
    assert_eq!(hall.scrolled_in("your introduction"), 18.0 * 68.0);
    // The text fits again, and the bar goes.
    hall.writes("your introduction", "One line.");
    assert_eq!(hall.scrolled_in("your introduction"), 0.0);
    assert!(!hall.on_show(bar));
}

// ---- What is kept ----

/// "The only text that is ever offered is what the owner wrote here before." It is kept whenever
/// they leave the hall.
#[test]
fn what_was_written_is_kept_at_every_door_and_offered_the_next_time() {
    for (door, stays) in [
        ("sit down", true),
        ("practice hand", true),
        ("not tonight", false),
        ("the title bar", false),
    ] {
        let place = a_folder();
        let mut hall = hall(place.path(), at_once);
        hall.writes("your name", "Robin");
        hall.writes("your introduction", "Tall.\nInk on one cuff.");
        assert_eq!(kept(place.path()), None, "nothing is kept while they write");
        match door {
            "the title bar" => hall.asks_to_close(),
            _ => hall.chooses(door),
        }
        assert_eq!(!hall.table().left, stays, "{door}");
        let there = kept(place.path()).expect(door);
        assert_eq!(there.name, "Robin", "{door}");
        assert_eq!(there.words, "Tall.\nInk on one cuff.", "{door}");
        drop(hall);
        let mut hall = self::hall(place.path(), at_once);
        assert_eq!(hall.typed_in("your name"), "Robin");
        assert_eq!(
            hall.typed_in("your introduction"),
            "Tall.\nInk on one cuff."
        );
        assert_eq!(hall.has_the_keyboard(), None, "nothing is missing");
        assert!(hall.says("5 of 24 characters") && hall.says("22 of 600 characters"));
    }
}

/// Lets files be made in the folder, or not.
fn writable(place: &Path, can: bool) {
    let mode = if can { 0o700 } else { 0o500 };
    fs::set_permissions(place, fs::Permissions::from_mode(mode)).expect("the folder's owner");
}

/// "A file that can't be read or written is reported in plain words, and nothing typed is lost."
#[test]
fn a_file_that_cannot_be_written_is_told_once_and_holds_nobody_back() {
    for (door, again) in [
        ("sit down", "Press Sit down again"),
        ("practice hand", "Press Practice hand again"),
        ("not tonight", "Press Not tonight again"),
        ("the title bar", "Close the window again"),
    ] {
        let place = a_folder();
        let mut hall = hall(place.path(), at_once);
        hall.writes("your name", "Robin");
        hall.writes("your introduction", "Tall.");
        hall.chooses("first page");
        writable(place.path(), false);
        let goes = |hall: &mut Played| match door {
            "the title bar" => hall.presses_the_title_bar(),
            _ => hall.click(door),
        };
        // The second click of two is not yet the owner's answer.
        goes(&mut hall);
        goes(&mut hall);
        hall.next();
        assert!(hall.is_in_the_hall() && !hall.table().left, "{door}");
        assert!(hall.says("can’t be kept"), "{door}: {:#?}", hall.words());
        assert!(hall.says(again), "{door}: {:#?}", hall.words());
        assert_eq!(hall.unreadable(), NOTHING_WRONG);
        assert_eq!(hall.typed_in("your introduction"), "Tall.");
        hall.later(crate::JUST_NOW);
        goes(&mut hall);
        hall.next();
        assert!(!hall.is_in_the_hall() || hall.table().left, "{door}");
        writable(place.path(), true);
        assert_eq!(kept(place.path()), None);
    }
}

#[test]
fn a_file_that_cannot_be_read_is_told_and_stays_as_it_is() {
    let place = a_folder();
    keep(place.path(), "Robin", "Tall.");
    let file = Folder::at(place.path()).introduction_file();
    fs::write(&file, [0xff, 0xfe, 0x00]).unwrap();
    let mut hall = hall(place.path(), at_once);
    assert!(hall.says("can’t be read"), "{:#?}", hall.words());
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    assert_eq!(
        [
            hall.typed_in("your name"),
            hall.typed_in("your introduction")
        ],
        ["", ""]
    );
    // Whoever only looks in and goes leaves it alone.
    hall.chooses("not tonight");
    assert!(hall.table().left);
    assert_eq!(fs::read(&file).unwrap(), [0xff, 0xfe, 0x00]);
}

// ---- Arriving ----

#[test]
fn whoever_cannot_come_says_why_and_can_be_called_again() {
    let place = a_folder();
    let mut hall = hall(place.path(), nobody_at_first);
    hall.writes("your name", "Robin");
    hall.says_each(&[
        "Nobody can come",
        "CAN’T COME",
        "the first hand waits for all three",
    ]);
    for (page, seat) in [("first page", Seat::B), ("third page", Seat::D)] {
        assert!(!hall.on_show("call again"), "only on their own page");
        hall.chooses(page);
        let why = hall.lines_in("absence").concat();
        assert!(
            why.contains("another one than the club has checked"),
            "{why}"
        );
        assert!(why.contains("go back to the program"), "{why}");
        assert!(hall.on_show("absence scrollbar"));
        assert_eq!(hall.unreadable(), NOTHING_WRONG);
        hall.clicks(Press::CallAgain(seat), 1);
        assert!(!hall.on_show("absence"));
        hall.later(SECOND);
    }
    hall.says_each(&["Two are here, one can’t come", "HERE"]);
}

/// "Whoever hasn't arrived after two minutes is unable to come."
#[test]
fn after_two_minutes_somebody_cannot_come() {
    let place = a_folder();
    let mut hall = hall(place.path(), dorn_never);
    hall.chooses("third page");
    hall.later(119 * SECOND);
    assert!(hall.says("ON THE WAY") && !hall.on_show("call again"));
    hall.later(SECOND);
    hall.says_each(&["CAN’T COME", "Two minutes"]);
    hall.click("call again");
    hall.next();
    assert!(hall.says("ON THE WAY") && !hall.on_show("call again"));
}

/// The second click of two that open a page is not taken for a press on what that page has.
#[test]
fn a_press_made_for_another_page_calls_nobody() {
    let place = a_folder();
    let mut hall = hall(place.path(), nobody_at_first);
    hall.chooses("third page");
    let button = hall.area_of("call again").center();
    hall.click("second page");
    hall.click_at(button);
    hall.next();
    assert_eq!(hall.table().hall().unwrap().page, Page::Of(Seat::C));
    assert!(hall.on_show("call again"), "Calla was not called");
    hall.later(crate::JUST_NOW);
    hall.click_at(button);
    hall.next();
    assert!(!hall.on_show("call again"), "now she was");
}

// ---- Sitting down ----

/// The first row of #85's end-to-end check, and the second as far as it needs the window: "before
/// the owner sits down nobody was asked anything, two members get all four introductions and
/// nothing else about the owner while the third is on the way, and the first hand then has 1 and 2
/// posted and 800 in chips and pots together."
#[test]
fn the_owner_sits_down_early_and_the_first_hand_waits_for_the_last() {
    let place = a_folder();
    let (tonight, asked) = tonight(place.path(), dorn_late, |_| None);
    let mut table = Played::in_the_hall(tonight);
    table.writes("your name", "Robin");
    table.writes("your introduction", "Tall.");
    table.chooses("practice hand");
    table.chooses("back to the hall");
    table.later(5 * SECOND);
    assert!(
        asked.lock().unwrap().is_empty(),
        "nobody was asked anything"
    );
    table.chooses("sit down");
    assert!(!table.is_in_the_hall());
    let first = std::mem::take(&mut *asked.lock().unwrap());
    let whom: Vec<_> = first.iter().map(|(seat, asks, _)| (*seat, *asks)).collect();
    assert_eq!(whom, [(Seat::B, Asks::TakeSeat), (Seat::C, Asks::TakeSeat)]);
    for (_, _, introductions) in &first {
        let names: Vec<&str> = introductions.iter().map(Introduction::name).collect();
        assert_eq!(names, ["Robin", "Bram", "Calla", "Dorn"]);
        assert_eq!(introductions[0].words(), "Tall.");
    }
    table.says_each(&[
        "Taking a seat",
        "On the way",
        "before the first hand",
        "No cards yet",
    ]);
    table.says_each(&[
        "The first hand waits for Bram, Calla and Dorn.",
        "Test evening",
    ]);
    // Nobody has a face at the table before they sit there, and nothing lies on it.
    let faces = |table: &mut Played| [Seat::B, Seat::C, Seat::D].map(|it| table.faces(it));
    assert_eq!((faces(&mut table), table.buttons()), ([0, 0, 0], 0));
    assert_eq!(table.unreadable(), NOTHING_WRONG);
    assert!(!table.on_show("your name") && !table.on_show("your introduction"));
    // Bram and Calla have nothing to say. The owner has the time to say something.
    while faces(&mut table) != [1, 1, 0] {
        table.until_due();
    }
    while !table.says("The first hand waits for Dorn.") {
        table.until_due();
    }
    assert_eq!(table.unreadable(), NOTHING_WRONG);
    table.writes("reply", "Evening, all");
    table.enter();
    table.next();
    assert!(table.says("Evening, all"));
    while table.table().is_arriving() {
        assert!(!table.says("Hand 1"), "nothing is dealt before that");
        table.until_due();
    }
    assert!(table.says("Hand 1"));
    while table.table().live_view().history.len() < 2 {
        table.until_due();
    }
    let view = table.table().live_view();
    let posted = view.history.iter().map(|event| match event {
        Event::BlindPosted { amount, .. } => *amount,
        other => panic!("{other:?} comes before the blinds"),
    });
    assert_eq!(posted.collect::<Vec<_>>(), [1, 2]);
    let chips: u32 = view.members.values().map(|it| it.stack).sum();
    assert_eq!(view.pot.total() + chips, 800);
    assert_eq!((faces(&mut table), table.buttons()), ([1, 1, 1], 1));
}

/// Bram greets the owner by name. The first hand waits until that is read.
#[test]
fn a_word_before_the_first_hand_is_read_first() {
    let place = a_folder();
    let greets: Says = |question| {
        (question.asks == Asks::Speak && question.seat == Seat::B).then(|| Line {
            to: running_evening::To::Member(Seat::A),
            words: format!("Evening, {}.", question.view.members[&Seat::A].name),
            expression: Expression::AtEase,
        })
    };
    let mut table = Played::in_the_hall(tonight(place.path(), at_once, greets).0);
    table.writes("your name", "Robin");
    table.chooses("sit down");
    while !table.says("Evening, Robin.") {
        table.until_due();
    }
    assert_eq!(table.unreadable(), NOTHING_WRONG);
    table.later(60 * SECOND);
    assert!(table.table().is_arriving(), "it waits to be read");
    table.read();
    while table.table().is_arriving() {
        table.until_due();
    }
    assert!(table.says("Hand 1"));
    // The window goes on calling the owner "You".
    assert!(table.words().iter().any(|it| it == "You"));
}

#[test]
fn whoever_cannot_come_is_called_again_from_the_table() {
    let place = a_folder();
    let mut table = hall(place.path(), nobody_at_first);
    table.writes("your name", "Robin");
    table.chooses("sit down");
    for (left, name) in [(3, "Bram"), (2, "Calla"), (1, "Dorn")] {
        let why = table.lines_in("settled");
        assert_eq!(why.len(), left, "{why:?}");
        assert_eq!(table.unreadable(), NOTHING_WRONG);
        let button = format!("Call {name} again");
        assert!(table.says(&button));
        let seat = match name {
            "Bram" => Seat::B,
            "Calla" => Seat::C,
            _ => Seat::D,
        };
        table.clicks(Press::CallAgain(seat), 1);
        assert!(!table.says(&button), "one attempt at a time");
        table.later(SECOND);
    }
    while table.table().is_arriving() {
        table.until_due();
    }
}

/// Before the first hand the owner can leave, after one question, and takes 200 home.
#[test]
fn the_owner_can_leave_before_the_first_hand() {
    let place = a_folder();
    let mut table = hall(place.path(), dorn_never);
    table.writes("your name", "Robin");
    table.chooses("sit down");
    table.click("leave");
    table.next();
    table.says_each(&[
        "End the evening for everyone?",
        "No hand has been dealt yet.",
    ]);
    assert_eq!(table.unreadable(), NOTHING_WRONG);
    table.later(crate::JUST_NOW);
    table.click("end it");
    table.next();
    table.says_each(&["THE EVENING IS OVER", "No hand was dealt."]);
    assert!(!table.says("Robin"), "they are You in their own window");
    assert_eq!(table.unreadable(), NOTHING_WRONG);
}

// ---- Practice, and not tonight ----

#[test]
fn practice_leads_back_to_the_hall_and_asks_nobody_anything() {
    let place = a_folder();
    let (tonight, asked) = tonight(place.path(), dorn_late, |_| None);
    let mut hall = Played::in_the_hall(tonight);
    hall.writes("your name", "Robin");
    hall.chooses("second page");
    hall.chooses("practice hand");
    hall.says_each(&["Staged hand", "Back to the hall", "Hand 1"]);
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    assert!(!hall.says("Leave"));
    // The practice hand plays as ever, and members arrive meanwhile.
    hall.reach_the_bet();
    hall.later(30 * SECOND);
    // Dorn has been heard, so nothing goes on waking the window for him.
    assert_eq!(hall.table().due(), None);
    hall.chooses("back to the hall");
    assert!(hall.says("Everybody is here"));
    assert_eq!(hall.table().hall().unwrap().page, Page::Of(Seat::C));
    hall.chooses("your page");
    assert_eq!(hall.typed_in("your name"), "Robin");
    // Each time it begins afresh.
    hall.chooses("practice hand");
    assert!(hall.says("No cards yet"));
    // Closing the window there asks nothing either: no evening has begun.
    hall.asks_to_close();
    assert!(hall.table().left);
    assert!(asked.lock().unwrap().is_empty());
}

#[test]
fn the_practice_hand_can_be_played_again_and_still_leads_back() {
    let place = a_folder();
    let mut hall = hall(place.path(), at_once);
    hall.chooses("practice hand");
    hall.go_on();
    hall.act(Action::Fold);
    hall.go_on();
    assert!(hall.on_show("play again") && hall.on_show("back to the hall"));
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    hall.chooses("play again");
    assert!(hall.says("No cards yet") && !hall.is_in_the_hall());
    hall.chooses("back to the hall");
    assert!(hall.is_in_the_hall());
}

// ---- A second window ----

#[test]
fn a_second_window_offers_only_practice_until_the_first_evening_ends() {
    let place = a_folder();
    let mut first = hall(place.path(), at_once);
    let mut second = hall(place.path(), at_once);
    second.says_each(&["An evening is already on", "Practice hand"]);
    assert_eq!(second.offered(), ["not tonight", "practice hand"]);
    assert_eq!(second.unreadable(), NOTHING_WRONG);
    assert_eq!(second.table().due(), None, "it calls nobody");
    second.chooses("practice hand");
    second.reach_the_bet();
    second.chooses("back to the hall");
    assert_eq!(second.offered(), ["not tonight", "practice hand"]);
    // The first evening goes from the hall to its totals.
    first.writes("your name", "Robin");
    first.chooses("sit down");
    second.gets_the_keyboard_back();
    assert_eq!(second.offered(), ["not tonight", "practice hand"]);
    first.chooses("leave");
    first.chooses("end it");
    assert!(first.says("THE EVENING IS OVER"));
    second.gets_the_keyboard_back();
    assert!(second.on_show("sit down"));
    // What the owner wrote in the first window has been kept by then.
    assert_eq!(second.typed_in("your name"), "Robin");
    assert!(second.says("Everybody is here"));
}

#[test]
fn an_evening_that_nobody_can_answer_for_does_not_begin() {
    let place = a_folder();
    let nowhere = place.path().join("a file");
    fs::write(&nowhere, "").unwrap();
    let mut hall = hall(&nowhere, at_once);
    hall.says_each(&["No evening can begin here", "Practice hand"]);
    assert_eq!(hall.offered(), ["not tonight", "practice hand"]);
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    hall.chooses("not tonight");
    assert!(hall.table().left);
}

/// Without a seed nobody sits down, and the page says so.
#[test]
fn an_evening_that_cannot_be_shuffled_stays_in_the_hall() {
    let place = a_folder();
    let (mut tonight, asked) = tonight(place.path(), at_once, |_| None);
    let mut tries = 0;
    tonight.seeds = Box::new(move || {
        tries += 1;
        (tries > 1).then(|| Seed::recorded(tries))
    });
    let mut hall = Played::in_the_hall(tonight);
    hall.writes("your name", "Robin");
    hall.chooses("sit down");
    assert!(hall.is_in_the_hall());
    assert!(hall.says("Not dealt."), "{:#?}", hall.words());
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    assert!(asked.lock().unwrap().is_empty());
    hall.chooses("sit down");
    assert!(!hall.is_in_the_hall());
}

/// A table that is not in the hall has no page to write on.
#[test]
fn the_owners_own_program_has_no_hall() {
    let hand = Played::dealt();
    let table: &Table = hand.table();
    assert!(table.hall().is_none() && !table.practises());
}
