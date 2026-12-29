//! Issue #94: the club's hall in the window's own app, the table before the first hand, and the
//! practice hand between them.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use bevy::math::{Rect, Vec2};
use poker_files::{Draft, Folder};
use running_evening::{
    Answer, Asks, Expression, Introduction, LONGEST_NAME, Line, News, Refused, Seats, TurnedAway,
    Wake,
};
use staged_hand::StagedHand;
use tempfile::TempDir;

use super::*;
use crate::answers::{ALL_THAT_LEAVES, Comes, Says, Sends};
use crate::art::{CORAL, CORAL_WORDS};
use crate::hall;
use crate::play::Table;
use crate::tonight::{Expected, Notice, Page, Tonight};

const NOTHING_WRONG: Vec<String> = Vec::new();

// ---- Who comes, and how ----

type Come = Option<(Duration, Result<(), TurnedAway>)>;

pub fn at_once(_: Seat, _: u32) -> Come {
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
    fn call(&mut self, seat: Seat, member: usize, now: Duration) {
        self.members.call(seat, member, now);
    }

    fn wake(&mut self, seat: Seat, how: Wake, now: Duration) {
        self.members.wake(seat, how, now);
    }

    fn stop_waking(&mut self, seat: Seat) {
        self.members.stop_waking(seat);
    }

    fn news(&mut self, now: Duration) -> Vec<(Seat, News)> {
        self.members.news(now)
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
pub fn a_folder() -> TempDir {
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
pub fn tonight(place: &Path, comes: Comes, says: Says) -> (Tonight, Asked) {
    let after_a_second = |question: &Question, _: u32| vec![(SECOND, reply(question, calls))];
    tonight_with(place, comes, says, after_a_second)
}

fn tonight_with(place: &Path, comes: Comes, says: Says, answers: Sends) -> (Tonight, Asked) {
    let members = Answers::of(answers, |_| None).who_say(says);
    tonight_of(place, members.who_come(comes))
}

/// A member who plays by a test and brings no pictures along.
pub fn expected(name: &str, words: &str) -> Expected {
    Expected {
        introduction: Introduction::new(name, words).unwrap(),
        played_by: "Played by a test.".to_owned(),
        portraits: None,
    }
}

/// An evening with these members.
pub fn tonight_of(place: &Path, members: Answers) -> (Tonight, Asked) {
    let asked = Asked::default();
    let long = "I carry letters.\n".repeat(30);
    let mut numbers = 1..;
    let tonight = Tonight {
        members: [
            vec![expected("Bram", long.trim())],
            vec![expected("Calla", "Calla. I say little.")],
            vec![expected("Dorn", "Dorn. I came for the olives.")],
        ],
        seats: Box::new(Noting {
            members,
            asked: Arc::clone(&asked),
        }),
        seeds: Box::new(move || numbers.next().map(Seed::recorded)),
        notice: Box::new(|_| Notice {
            leaves: ALL_THAT_LEAVES.to_owned(),
            label: Label {
                pill: "Test evening",
                line: "the members answer as a test tells them".into(),
            },
        }),
        folder: Some(Folder::at(place)),
        practice: Arc::new(StagedHand::start),
        draws: Box::new(|| [0; 3]),
        sits_down: Box::new(|_| ()),
    };
    (tonight, asked)
}

fn hall(place: &Path, comes: Comes) -> Played {
    Played::in_the_hall(tonight(place, comes, |_| None).0)
}

impl Played {
    pub fn says_each(&mut self, all: &[&str]) {
        for one in all {
            assert!(self.says(one), "no {one:?} in {:#?}", self.words());
        }
    }

    pub fn writes(&mut self, field: &str, words: &str) {
        self.fill(field, words);
        self.next();
    }

    /// Clicks this once, and lets the time pass in which another click would still count for what
    /// was there before.
    pub fn chooses(&mut self, control: &str) {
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
        ("first page", ["Bram", "Sits at your left tonight.", "HERE"]),
        (
            "second page",
            ["Calla", "Sits across from you tonight.", "HERE"],
        ),
        (
            "third page",
            ["Dorn", "Sits at your right tonight.", "ON THE WAY"],
        ),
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
    // "Only the list tells who is here yet", and Dorn is dimmed nowhere else.
    let mut shows = hall.shows_in_the_hall(Seat::D);
    shows.sort_by(f32::total_cmp);
    assert_eq!(shows, [0.55, 1.0, 1.0]);
    assert!(!hall.on_show("introduction scrollbar"), "Dorn's is short");
    hall.chooses("first page");
    assert!(hall.on_show("introduction scrollbar"));
    assert_eq!(hall.size_of("I carry letters."), 40.0);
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
        assert_eq!(hall.lines_in("what leaves"), [ALL_THAT_LEAVES], "{page}");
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

/// Every word on the owner's page, on the page of somebody who cannot come and at the table before
/// the first hand, so that none of it says something else by accident.
#[test]
fn every_word_before_the_first_hand_is_the_one_meant() {
    let place = a_folder();
    let mut hall = hall(place.path(), dorn_never);
    hall.writes("your name", "Robin");
    hall.writes("your introduction", "Tall.");
    let hint = "Write how you look, and what the others would know of you, or leave it empty.\n\
                They get your name and exactly these words when you sit down.";
    let yours = [
        "5 of 24 characters",
        "5 of 600 characters",
        "Bram",
        "Calla",
        ALL_THAT_LEAVES,
        "Dorn",
        "HERE",
        "HERE",
        "Not tonight",
        "ON THE WAY",
        "Practice hand",
        "R",
        "Sit down",
        "TONIGHT",
        "The Side Pot",
        "Two are here, one is on the way",
        "WHAT LEAVES THIS COMPUTER",
        hint,
        "YOUR INTRODUCTION",
        "YOUR NAME",
        "You",
        "laid out in advance, nothing is sent",
        "the first hand waits for Dorn",
        "your introduction",
    ];
    assert_eq!(hall.words(), yours);
    hall.chooses("third page");
    hall.later(120 * SECOND);
    let late = "Dorn can’t come. Two minutes have passed without a sign of them. Call again, and \
                they get two more.";
    let dorns = [
        "AT YOUR RIGHT",
        "Bram",
        "CAN’T COME",
        "Call again",
        "Calla",
        ALL_THAT_LEAVES,
        "Dorn",
        "Dorn",
        "Dorn",
        late,
        "Dorn. I came for the olives.",
        "HERE",
        "HERE",
        "INTRODUCTION",
        "Not tonight",
        "Practice hand",
        "R",
        "Sit down",
        "Sits at your right tonight.\nPlayed by a test.",
        "TONIGHT",
        "The Side Pot",
        "Two are here, one can’t come",
        "WHAT LEAVES THIS COMPUTER",
        "You",
        "laid out in advance, nothing is sent",
        "the first hand waits for Dorn",
        "tonight",
        "your introduction",
    ];
    assert_eq!(hall.words(), dorns);
    hall.chooses("sit down");
    let at_the_table = [
        "200",
        "?",
        "Blinds 1 / 2 · before the first hand",
        "Bram",
        "Call Dorn again",
        "Calla",
        "Can’t come",
        "Dorn",
        late,
        "Help",
        "Leave",
        "No cards yet",
        "Nobody has spoken yet.",
        "Nothing has been dealt yet.",
        "Pause",
        "SO FAR",
        "Say something to the table…",
        "TABLE TALK",
        "Taking a seat",
        "Taking a seat",
        "Test evening",
        "The Side Pot",
        "The first hand waits for Bram, Calla and Dorn.",
        "You",
        "the first hand is still to come",
        "the members answer as a test tells them",
    ];
    assert_eq!(hall.words(), at_the_table);
    hall.chooses("pause");
    hall.says_each(&[
        "Nothing moves on while the table is paused. The first hand, what you have typed and what \
         is being said wait as they are.",
    ]);
}

/// The same where no evening can begin.
#[test]
fn every_word_of_a_hall_without_an_evening_is_the_one_meant() {
    let place = a_folder();
    let mut first = hall(place.path(), at_once);
    let mut second = hall(place.path(), at_once);
    let [title, why] = poker_words::ALREADY_ON;
    let nothing_is_sent = "laid out in advance, nothing is sent";
    let on = [
        title,
        why,
        "Not tonight",
        "Practice hand",
        "TONIGHT",
        "The Side Pot",
        nothing_is_sent,
    ];
    assert_eq!(second.words(), on);
    first.chooses("not tonight");
    let (mut tonight, _) = tonight(place.path(), at_once, |_| None);
    tonight.folder = None;
    let nowhere = "It can’t be told whether an evening is already on: no folder is named for what \
                   the club keeps. The practice hand can be played all the same.";
    let unknown = [
        nowhere,
        "No evening can begin here",
        "Not tonight",
        "Practice hand",
        "TONIGHT",
        "The Side Pot",
        nothing_is_sent,
    ];
    let mut hall = Played::in_the_hall(tonight);
    assert_eq!(hall.words(), unknown);
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
}

/// It is as long as a name may be.
#[test]
fn a_long_name_fits_on_its_row_its_page_and_its_plate() {
    let place = a_folder();
    let (mut tonight, _) = tonight(place.path(), dorn_late, |_| None);
    let name = "Margaret Mountwarrington";
    assert_eq!(name.chars().count(), LONGEST_NAME);
    tonight.members[1][0].introduction = Introduction::new(name, "Tall.").unwrap();
    let mut hall = Played::in_the_hall(tonight);
    hall.writes("your name", "Robin");
    hall.chooses("second page");
    let [row, page] = hall.widths_of(name)[..] else {
        panic!("the name stands on the row and on the page");
    };
    assert!(
        row < 330.0 && page < 694.0,
        "{row} on the row, {page} on the page"
    );
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    hall.chooses("sit down");
    assert!(hall.says("Taking a seat"));
    let plate = hall.widths_of(name);
    assert!(
        plate.len() == 1 && plate[0] < 388.0,
        "{plate:?} on the plate"
    );
}

/// Issue #167: the `Sit down` button's waiting note stays inside its button (clear of its padding
/// and border) for Petronella + Casimir/Caldra and for two 24-letter wide/all-caps names.
#[test]
fn sit_down_note_stays_inside_its_button_with_long_names() {
    fn first_two_late(seat: Seat, _: u32) -> Come {
        let takes = if seat == Seat::D { 0 } else { 30 };
        Some((takes * SECOND, Ok(())))
    }
    let cases = [
        ["Petronella", "Casimir", "Hedvig"],
        ["Petronella", "Caldra", "Hedvig"],
        [
            "Wolframmwintersteinbrook",
            "Margaret Mountwarrington",
            "Hedvig",
        ],
        [
            "WWWWWWWWWWWWWWWWWWWWWWWW",
            "BARTHOLOMEW FEATHERSTONE",
            "Hedvig",
        ],
    ];
    for names in cases {
        let place = a_folder();
        let (mut evening, _) = tonight(place.path(), first_two_late, |_| None);
        for (seat, name) in names.into_iter().enumerate() {
            evening.members[seat][0].introduction = Introduction::new(name, "Tall.").unwrap();
        }
        let mut hall = Played::in_the_hall(evening);
        hall.writes("your name", "Robin");
        let expected = format!("the first hand waits for {} and {}", names[0], names[1]);
        let note = hall
            .place_of(&expected)
            .unwrap_or_else(|| panic!("missing Sit down note {expected:?}"));
        let button = hall.area_of("sit down");
        assert!(
            note.min.x >= button.min.x + 32.0 && note.max.x <= button.max.x - 32.0,
            "{expected:?} ({note:?}) leaves Sit down interior ({button:?})"
        );
        assert!(
            note.min.y >= button.min.y + 4.0 && note.max.y <= button.max.y - 4.0,
            "{expected:?} ({note:?}) leaves Sit down vertically ({button:?})"
        );
        assert_eq!(hall.unreadable(), NOTHING_WRONG, "{names:?}");
    }
}

/// Issue #167: `coming` plates keep Petronella at full 48 px and fit wide/all-caps 24-letter names
/// cleanly inside their 460 px plates.
#[test]
fn coming_plate_fits_wide_and_all_caps_names() {
    let names = [
        "Petronella",
        "WWWWWWWWWWWWWWWWWWWWWWWW",
        "BARTHOLOMEW FEATHERSTONE",
    ];
    assert_eq!(names[1].chars().count(), LONGEST_NAME);
    assert_eq!(names[2].chars().count(), LONGEST_NAME);
    let place = a_folder();
    let mut table = seated_with(place.path(), nobody_at_first, names);
    assert_eq!(table.size_of("Petronella"), 48.0);
    for name in names {
        let widths = table.widths_of(name);
        assert!(
            widths.len() == 1 && widths[0] < 388.0,
            "{name} plate widths {widths:?}"
        );
    }
    assert_eq!(table.unreadable(), NOTHING_WRONG);
}

/// Sits down at the table with these three rivals.
fn seated_with(place: &Path, comes: Comes, names: [&str; 3]) -> Played {
    let (mut evening, _) = tonight(place, comes, |_| None);
    for (seat, name) in names.into_iter().enumerate() {
        evening.members[seat][0].introduction = Introduction::new(name, "Tall.").unwrap();
    }
    let mut table = Played::in_the_hall(evening);
    table.writes("your name", "Robin");
    table.chooses("sit down");
    table
}

/// Plays on from sitting down until the owner's decision on the flop, where all three rivals sit
/// with chips on their plates.
fn play_to_the_flop(table: &mut Played) {
    while table.table().is_arriving()
        || table.table().view().board.is_empty()
        || table.table().choices().is_none()
    {
        table.goes_on(calls);
    }
}

/// Issue #164: a rival's name on their plate stays clear of their chips, as large as it can be.
#[test]
fn long_names_stay_clear_of_the_chips_on_their_plates() {
    let place = a_folder();
    let names = [
        "Petronella",
        "Wolframmwintersteinbrook",
        "Margaret Mountwarrington",
    ];
    assert_eq!(names[1].chars().count(), LONGEST_NAME);
    assert_eq!(names[2].chars().count(), LONGEST_NAME);
    let mut table = seated_with(place.path(), at_once, names);
    play_to_the_flop(&mut table);
    assert!(table.says("Hand 1"));
    for name in names {
        let label = table.place_of(name).expect("the name on the plate");
        let chip = table.chip_beside(name);
        let size = table.size_of(name);
        let gap = chip.min.x - label.max.x;
        assert!(
            label.max.x < chip.min.x,
            "{name} ({}..{}, size {size}) reaches its chip at {}",
            label.min.x,
            label.max.x,
            chip.min.x
        );
        // Fits as large as it can be, keeping a modest gap before the chip rather than over-shrinking.
        assert!(
            gap <= 18.0,
            "{name} left {gap} px before its chip (size {size})"
        );
    }
    let petronella = table.size_of("Petronella");
    assert!(
        (43.0..48.0).contains(&petronella),
        "Petronella size {petronella}"
    );
    assert_eq!(table.unreadable(), NOTHING_WRONG);

    // Wide mixed-case, all-caps, and widest-glyph 24-letter names also stay clear of their chips.
    let wide = [
        "WWWWWWWWWWWWWWWWWWWWWWWW",
        "Gwendolyn Montgomery-Wow",
        "Humphrey",
    ];
    assert_eq!(wide[0].chars().count(), LONGEST_NAME);
    assert_eq!(wide[1].chars().count(), LONGEST_NAME);
    let place = a_folder();
    let mut table = seated_with(place.path(), at_once, wide);
    play_to_the_flop(&mut table);
    for name in wide {
        let label = table.place_of(name).expect("the name on the plate");
        let chip = table.chip_beside(name);
        let size = table.size_of(name);
        assert!(
            label.max.x < chip.min.x,
            "{name} ({}..{}, size {size}) reaches its chip at {}",
            label.min.x,
            label.max.x,
            chip.min.x
        );
    }
    assert_eq!(table.unreadable(), NOTHING_WRONG);

    // Shorter club names and narrow longer names stay at their full size of 48, while an all-caps
    // 24-letter name shrinks to clear its chip.
    for group in [
        ["Lucian", "Hedvig", "Casimir"],
        ["Caldra", "BARTHOLOMEW FEATHERSTONE", "Lillianna"],
    ] {
        let place = a_folder();
        let mut table = seated_with(place.path(), at_once, group);
        play_to_the_flop(&mut table);
        for name in group {
            let label = table.place_of(name).expect("the name on the plate");
            let chip = table.chip_beside(name);
            assert!(label.max.x < chip.min.x, "{name}");
            if name.chars().count() < LONGEST_NAME {
                assert_eq!(table.size_of(name), 48.0, "{name}");
            }
        }
        assert_eq!(table.unreadable(), NOTHING_WRONG);
    }
}

/// Issue #164: "The first hand waits for …" stays in its place with three names of 24 letters,
/// without lying on the line below it.
#[test]
fn waiting_for_three_longest_names_stays_in_its_place() {
    let sets = [
        [
            "Wolframmwintersteinbrook",
            "Margaret Mountwarrington",
            "Bartholomew Featherstone",
        ],
        [
            "WOLFRAMMWINTERSTEINBROOK",
            "MARGARET MOUNTWARRINGTON",
            "BARTHOLOMEW FEATHERSTONE",
        ],
        [
            "WWWWWWWWWWWWWWWWWWWWWWWW",
            "MMMMMMMMMMMMMMMMMMMMMMMM",
            "BARTHOLOMEW FEATHERSTONE",
        ],
    ];
    for names in sets {
        for name in names {
            assert_eq!(name.chars().count(), LONGEST_NAME, "{name}");
        }
        let waits = format!(
            "The first hand waits for {}, {} and {}.",
            names[0], names[1], names[2]
        );
        for comes in [at_once as Comes, nobody_at_first as Comes] {
            let place = a_folder();
            let mut table = seated_with(place.path(), comes, names);
            let line = table.place_of(&waits).expect("the waiting line");
            let below = match table.place_of(poker_words::WHILE_THEY_COME) {
                Some(meanwhile) => meanwhile,
                None => table.area_of("settled"),
            };
            assert!(
                line.max.y < below.min.y,
                "{line:?} lies on what stands below it ({below:?})"
            );
            assert!(line.max.x <= 3022.0, "{line:?} leaves its place");
            assert_eq!(table.unreadable(), NOTHING_WRONG);
        }
    }

    // Two names of 24 letters stay on one line in the same place, and the_talk in arriving stays
    // in place for the widest 24-letter name too.
    fn two_late(seat: Seat, _: u32) -> Come {
        let takes = if seat == Seat::B { 0 } else { 30 };
        Some((takes * SECOND, Ok(())))
    }
    let place = a_folder();
    let mut table = seated_with(
        place.path(),
        two_late,
        [
            "WWWWWWWWWWWWWWWWWWWWWWWW",
            "WOLFRAMMWINTERSTEINBROOK",
            "MARGARET MOUNTWARRINGTON",
        ],
    );
    while table.table().looks_for_words().is_none() {
        table.until_due();
    }
    let thinking = "WWWWWWWWWWWWWWWWWWWWWWWW is thinking of something to say\u{2026}";
    let arriving_line = table
        .lines_on(Rect::new(2068.0, 1440.0, 3072.0, 1500.0))
        .into_iter()
        .find(|(_, words)| words == thinking)
        .expect("thinking line in arriving")
        .0;
    assert!(arriving_line.max.x <= 3022.0, "{arriving_line:?}");
    assert_eq!(table.unreadable(), NOTHING_WRONG);

    let waits_two =
        "The first hand waits for WOLFRAMMWINTERSTEINBROOK and MARGARET MOUNTWARRINGTON.";
    while !table.says(waits_two) {
        table.until_due();
    }
    let line = table.place_of(waits_two).expect("waiting for two");
    let below = table
        .place_of(poker_words::WHILE_THEY_COME)
        .expect("meanwhile");
    assert!(line.max.y < below.min.y, "{line:?} lies on {below:?}");
    assert!(line.max.x <= 3022.0, "{line:?} leaves its place");
    assert_eq!(table.unreadable(), NOTHING_WRONG);

    // Shorter club names keep size 32.
    let place = a_folder();
    let mut table = seated_with(place.path(), at_once, ["Petronella", "Hedvig", "Caldra"]);
    assert_eq!(
        table.size_of("The first hand waits for Petronella, Hedvig and Caldra."),
        32.0
    );
    assert_eq!(table.unreadable(), NOTHING_WRONG);
}

/// Issue #164: "… is thinking of something to say…" and "… is thinking of an answer…" stay inside
/// the Table Talk panel even with the widest 24-letter names, while shorter club names stay at 20.
#[test]
fn thinking_beside_table_talk_stays_in_the_panel_with_longest_name() {
    let beside_panel = |table: &mut Played, expected: &str| {
        let heading = table.place_of("TABLE TALK").expect("TABLE TALK heading");
        let (area, _) = table
            .lines_on(Rect::new(1400.0, 1516.0, 2020.0, 1560.0))
            .into_iter()
            .find(|(_, words)| words == expected)
            .unwrap_or_else(|| panic!("no {expected:?} beside TABLE TALK"));
        assert!(area.min.x > heading.max.x, "{area:?} meets {heading:?}");
        assert!(area.max.x < 2018.0, "{area:?} leaves Table Talk");
        assert_eq!(table.unreadable(), NOTHING_WRONG);
    };

    // Seat B (widest 24 W's) and Seat C (all-caps 24 letters, tighter tag below its plate) each
    // think of something to say on arrival, and then Seat B thinks of an answer to the owner.
    let place = a_folder();
    let names = [
        "WWWWWWWWWWWWWWWWWWWWWWWW",
        "WOLFRAMMWINTERSTEINBROOK",
        "MARGARET MOUNTWARRINGTON",
    ];
    let mut table = seated_with(place.path(), at_once, names);
    let mut saw_b = false;
    let mut saw_c = false;
    while !(saw_b && saw_c) {
        if let Some((seat, line)) = table.table().looks_for_words() {
            if seat == Seat::B && !saw_b {
                assert_eq!(
                    line,
                    format!("{} is thinking of something to say\u{2026}", names[0])
                );
                beside_panel(&mut table, &line);
                saw_b = true;
            } else if seat == Seat::C && !saw_c {
                assert_eq!(
                    line,
                    format!("{} is thinking of something to say\u{2026}", names[1])
                );
                beside_panel(&mut table, &line);
                saw_c = true;
            }
        }
        table.until_due();
    }

    // Ask Seat B a question so "… is thinking of an answer…" shows beside TABLE TALK.
    table.writes("reply", &format!("Evening, {}.", names[0]));
    table.enter();
    table.next();
    let answering = format!("{} is thinking of an answer\u{2026}", names[0]);
    while table
        .table()
        .looks_for_words()
        .as_ref()
        .map(|(_, line)| line.as_str())
        != Some(&answering)
    {
        table.until_due();
    }
    beside_panel(&mut table, &answering);

    // Shorter club names stay at full size 20 beside TABLE TALK.
    for short in [
        ["Lucian", "Hedvig", "Casimir"],
        ["Caldra", "Hedvig", "Casimir"],
    ] {
        let place = a_folder();
        let mut table = seated_with(place.path(), at_once, short);
        let mut checked = 0usize;
        while checked < 3 {
            if let Some((seat, line)) = table.table().looks_for_words() {
                let idx = match seat {
                    Seat::B => 0,
                    Seat::C => 1,
                    Seat::D => 2,
                    Seat::A => unreachable!(),
                };
                if idx == checked {
                    beside_panel(&mut table, &line);
                    assert_eq!(table.sizes_of(&line), [20.0, 32.0], "{line}");
                    checked += 1;
                }
            }
            table.until_due();
        }
    }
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
    assert_eq!(hall.colours_of("600 of 600 characters").0, hall::QUIET);
    let long = format!("{words}{words}");
    hall.writes("your introduction", &long);
    hall.says_each(&["1200 of 600 characters", "your introduction is too long"]);
    assert_eq!(hall.colours_of("1200 of 600 characters").0, CORAL_WORDS);
    assert_eq!(hall.typed_in("your introduction"), long);
    hall.chooses("sit down");
    assert!(hall.is_in_the_hall());
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    hall.writes("your introduction", "");
    hall.writes("your name", &format!("{name}!"));
    hall.says_each(&["25 of 24 characters", "your name is too long"]);
    hall.chooses("sit down");
    assert!(hall.is_in_the_hall());
    // The introduction may stay empty, and the spaces around a name are no part of it.
    hall.writes("your name", &format!("  {name} "));
    assert!(hall.says("24 of 24 characters"));
    hall.chooses("sit down");
    assert!(!hall.is_in_the_hall());
}

/// The button says it, and the page says it in full.
#[test]
fn what_stands_in_the_way_of_sitting_down_is_told_in_both_places() {
    let place = a_folder();
    let mut hall = hall(place.path(), at_once);
    for (name, words, button, page) in [
        ("", "Tall.", "you need a name first", "You need a name"),
        (
            "Robin",
            "Tall \u{1f600}",
            "a sign you wrote can’t be drawn",
            "“\u{1f600}” can’t be drawn",
        ),
        (
            "robin@example.org",
            "",
            "your name can’t be an email address",
            "An email address can’t",
        ),
    ] {
        hall.writes("your name", name);
        hall.writes("your introduction", words);
        hall.says_each(&[button, page]);
        assert_eq!(hall.unreadable(), NOTHING_WRONG);
        hall.chooses("sit down");
        assert!(hall.is_in_the_hall(), "{button}");
    }
}

/// Pasted text brings signs along that show nothing. Nobody could find them to take them out.
#[test]
fn a_pasted_text_loses_what_nobody_can_see_and_keeps_the_caret_in_its_place() {
    use bevy::text::TextEdit;
    let place = a_folder();
    let mut hall = hall(place.path(), at_once);
    hall.writes("your name", "\u{feff}Ro\u{ad}bin\u{200b}");
    assert_eq!(hall.typed_in("your name"), "Robin");
    assert!(hall.says("5 of 24 characters") && hall.says("everybody is here"));
    hall.writes("your introduction", "Tall. Grey.");
    let to_the_middle = (0.."Grey.".len()).map(|_| TextEdit::Left(false));
    hall.edits("your introduction", to_the_middle);
    hall.next();
    let pasted = TextEdit::Insert("Ink\r\non\tboth\u{200b} cuffs. ".into());
    hall.edits("your introduction", [pasted]);
    hall.next();
    hall.keys("Very ");
    hall.next();
    let whole = "Tall. Ink\non both cuffs. Very Grey.";
    assert_eq!(hall.typed_in("your introduction"), whole);
}

/// Without a name the line for it has the keyboard, whenever the owner is on their page.
#[test]
fn the_line_for_a_name_has_the_keyboard_until_there_is_one() {
    let place = a_folder();
    let mut hall = hall(place.path(), at_once);
    for (away, back) in [
        ("first page", "your page"),
        ("practice hand", "back to the hall"),
        ("second page", "sit down"),
        // The page is open already, and says what is missing.
        ("sit down", "sit down"),
    ] {
        assert_eq!(hall.has_the_keyboard(), Some("your name"), "before {away}");
        hall.chooses(away);
        hall.chooses(back);
    }
    // A press on nothing takes it away from a field that has words.
    let heading = Vec2::new(300.0, 230.0);
    hall.click_at(heading);
    hall.next();
    assert_eq!(hall.has_the_keyboard(), Some("your name"));
    // It takes the keyboard from nobody, and with a name it no longer asks for it.
    hall.writes("your introduction", "Tall.");
    assert_eq!(hall.has_the_keyboard(), Some("your introduction"));
    hall.writes("your name", "Robin");
    hall.click_at(heading);
    hall.next();
    assert_eq!(hall.has_the_keyboard(), None);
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

/// Issue #149: what the club notes of an evening is noted "when the owner sits down". "Not tonight",
/// closing the window in the hall and the practice hand leave it as it is.
#[test]
fn the_program_hears_once_that_the_owner_has_sat_down_and_of_no_other_door() {
    for (door, hears) in [
        ("sit down", 1),
        ("practice hand", 0),
        ("not tonight", 0),
        ("the title bar", 0),
    ] {
        let place = a_folder();
        let heard = Arc::new(Mutex::new(0));
        let (mut tonight, _) = tonight(place.path(), at_once, |_| None);
        let notes = Arc::clone(&heard);
        tonight.sits_down = Box::new(move |_| *notes.lock().unwrap() += 1);
        let mut hall = Played::in_the_hall(tonight);
        // Without a name nobody sits down.
        hall.chooses("sit down");
        assert_eq!(*heard.lock().unwrap(), 0);
        hall.writes("your name", "Robin");
        match door {
            "the title bar" => hall.asks_to_close(),
            _ => hall.chooses(door),
        }
        hall.later(SECOND);
        assert_eq!(*heard.lock().unwrap(), hears, "{door}");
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
        // What they write now has not been told yet, so it is told once more.
        hall.later(crate::JUST_NOW);
        hall.writes("your introduction", "Tall, in grey.");
        assert!(!hall.says("can’t be kept"), "{door}");
        goes(&mut hall);
        hall.next();
        assert!(hall.is_in_the_hall() && !hall.table().left, "{door}");
        assert!(hall.says("can’t be kept"), "{door}");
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
    assert_eq!(hall.has_the_keyboard(), Some("your name"));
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
    // Coral for whoever cannot come, and green for whoever is here. Their faces tell it too.
    assert_eq!(hall.colours_of("CAN’T COME").1, Some(CORAL));
    assert_eq!(hall.shows_in_the_hall(Seat::C), [0.55]);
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
    assert_eq!(hall.colours_of("HERE").1, Some(hall::HERE));
    assert_eq!(
        hall.shows_in_the_hall(Seat::D),
        [1.0, 1.0, 1.0],
        "in the list, in the row and on the page"
    );
}

/// Whoever is refused at once has the button back at once, where it was. The second click of two
/// makes no attempt of its own.
#[test]
fn a_double_click_calls_somebody_again_once() {
    let place = a_folder();
    let refused_twice =
        |seat: Seat, call: u32| nobody_at_first(seat, call.saturating_sub(1).max(1));
    let mut hall = hall(place.path(), refused_twice);
    hall.writes("your name", "Robin");
    hall.chooses("first page");
    let twice = |played: &mut Played, seat: Seat| {
        played.clicks(Press::CallAgain(seat), 1);
        played.next();
        played.button(ButtonState::Pressed);
        played.button(ButtonState::Released);
        played.next();
        played.next();
    };
    twice(&mut hall, Seat::B);
    assert!(hall.says("Nobody can come"), "that was the second attempt");
    hall.later(crate::JUST_NOW);
    hall.clicks(Press::CallAgain(Seat::B), 1);
    assert!(hall.says("One is here"), "and this the third");
    hall.chooses("sit down");
    twice(&mut hall, Seat::C);
    assert!(hall.says("Call Calla again"));
    // Another member can be called in the same moment. That was his second attempt too, so the next
    // one brings him.
    hall.clicks(Press::CallAgain(Seat::D), 1);
    hall.later(crate::JUST_NOW);
    hall.clicks(Press::CallAgain(Seat::C), 1);
    assert!(!hall.says("Call Calla again"));
    hall.clicks(Press::CallAgain(Seat::D), 1);
    assert!(!hall.says("Call Dorn again"));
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
    assert_eq!(hall.table().hall().unwrap().page, Page::Of(Seat::C, 0));
    assert!(hall.on_show("call again"), "Calla was not called");
    hall.later(crate::JUST_NOW);
    hall.click_at(button);
    hall.next();
    assert!(!hall.on_show("call again"), "now she was");
}

// ---- Sitting down ----

/// The first row of #85's end-to-end check, and the second as far as it needs the window. Issue
/// #94: "before the owner sits down nobody was asked anything, two members get all four
/// introductions and nothing else about the owner while the third is on the way, and the first hand
/// then has 1 and 2 posted and 800 in chips and pots together."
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
    let faces = |table: &mut Played| [Seat::B, Seat::C, Seat::D].map(|it| table.stand_ins(it));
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
    assert!(table.says("Evening, all") && !table.says("Robin"));
    assert!(table.says("Whoever comes takes their seat by themselves"));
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
    assert!(!table.says("Whoever comes"), "all three sit there");
    table.read();
    while table.table().is_arriving() {
        table.until_due();
    }
    assert!(table.says("Hand 1"));
    // The window goes on calling the owner "You".
    assert!(table.words().iter().any(|it| it == "You"));
}

/// "Each member is on the way, here, or unable to come, with the reason and what the owner can do
/// about it in plain words." So somebody who falls silent on taking their seat has both as well.
#[test]
fn whoever_dozes_off_on_taking_their_seat_is_told_with_what_the_owner_can_do() {
    let place = a_folder();
    let all_but_dorn: Sends = |question, _| match question.seat {
        Seat::D => Vec::new(),
        _ => vec![(SECOND, reply(question, calls))],
    };
    let (tonight, _) = tonight_with(place.path(), at_once, |_| None, all_but_dorn);
    let mut table = Played::in_the_hall(tonight);
    table.writes("your name", "Robin");
    table.chooses("sit down");
    while !table.says("Dozed off") {
        table.until_due();
    }
    let why = "Dorn has dozed off and hasn’t answered yet. You can wake them, or leave.";
    assert_eq!(table.lines_in("settled"), [why]);
    table.says_each(&["The first hand waits for Dorn."]);
    assert!(!table.says("Whoever comes takes their seat"));
    assert!(table.on_show("leave") && !table.says("again"));
    assert_eq!(table.unreadable(), NOTHING_WRONG);
    // Issue #97: "'Wake' stands by a member who has dozed off", and calls them once more.
    table.clicks(Press::Wake(Seat::D), 1);
    assert!(!table.on_show("wake") && !table.says("Dozed off"));
    assert!(!table.table().has_ended());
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
        assert_eq!(table.colours_of("Can’t come").1, Some(CORAL));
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
    assert_eq!(hall.table().hall().unwrap().page, Page::Of(Seat::C, 0));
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
    assert!(hall.says("The hand is over. Play again or go back to the hall, at the top right."));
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
    assert!(hall(place.path(), at_once).says("An evening is already on"));
    // What the owner wrote in the first window has been kept by then.
    assert_eq!(second.typed_in("your name"), "Robin");
    assert!(second.says("Everybody is here"));
}

/// The first evening can end while the owner is at the second window already, as when its program
/// is killed. That window looks again as soon as the mouse moves over it. It does not on its own: a
/// window that nobody looks at would take the turn.
#[test]
fn a_second_window_that_has_the_keyboard_looks_again_as_the_mouse_moves() {
    let place = a_folder();
    let first = hall(place.path(), at_once);
    let mut second = hall(place.path(), at_once);
    drop(first);
    second.later(60 * SECOND);
    assert_eq!(second.offered(), ["not tonight", "practice hand"]);
    second.move_a_little();
    second.next();
    assert!(second.on_show("sit down") && second.says("Everybody is here"));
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
