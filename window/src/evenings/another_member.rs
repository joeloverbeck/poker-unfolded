//! Issues #153 and #206: everybody who takes a seat hangs in its row on the wall, and the owner can
//! ask another of them to come tonight until they sit down. The people are made up for these tests.

use std::path::Path;
use std::sync::{Arc, Mutex};

use bevy::prelude::Rect;
use running_evening::{Asks, Expression, LONGEST_INTRODUCTION, LONGEST_NAME, Line, To, TurnedAway};

use super::faces::pictures_of_two;
use super::in_the_hall::{a_folder, at_once, expected, tonight_of};
use super::*;
use crate::answers::{Called, Comes, Says};
use crate::tonight::{Notice, Page, Tonight};

const NOTHING_WRONG: Vec<String> = Vec::new();

const EDDA: &str = "Edda. I keep the score in ink.";
const FITCH: &str = "Fitch. I was here before the table was.";

/// Bram shares the left seat with Edda and Fitch, and comes unless the owner asks one of them.
/// Calla and Dorn have theirs to themselves.
pub fn three_at_the_left(place: &Path, comes: Comes, says: Says) -> (Tonight, Called) {
    let after_a_second = |question: &Question, _: u32| vec![(SECOND, reply(question, calls))];
    let members = Answers::of(after_a_second, |_| None).who_say(says);
    let members = members.who_come(comes);
    let called = members.called();
    let (mut tonight, _) = tonight_of(place, members);
    tonight.members[0].extend([expected("Edda", EDDA), expected("Fitch", FITCH)]);
    tonight.notice = Box::new(|lineup| Notice {
        leaves: format!("Who comes is known by {lineup:?}."),
        label: Label {
            pill: "Test evening",
            line: format!("the lineup is {lineup:?}").into(),
        },
    });
    (tonight, called)
}

fn hall_of(place: &Path, comes: Comes) -> (Played, Called) {
    let (tonight, called) = three_at_the_left(place, comes, |_| None);
    (Played::in_the_hall(tonight), called)
}

/// Bram is here at once, and whoever is asked in his place needs half a minute.
fn the_second_is_slow(seat: Seat, call: u32) -> Option<(Duration, Result<(), TurnedAway>)> {
    let takes = if (seat, call) == (Seat::B, 2) { 30 } else { 0 };
    Some((takes * SECOND, Ok(())))
}

impl Played {
    /// Where every name and every label under the frames of the row at the left stands, from the first
    /// portrait to the last.
    pub fn lines_at_the_left(&mut self) -> Vec<(Rect, String)> {
        let (left, width) = (54.0, 232.0);
        let row = Rect::new(left, 454.0, left + 8.0 * width, 552.0);
        let mut lines = self.lines_on(row);
        for label in ["ON THE WAY", "HERE", "CAN\u{2019}T COME"] {
            let there = self.all_places_of(label).into_iter();
            let there = there.filter(|it| row.contains(it.center()));
            lines.extend(there.map(|it| (it, label.to_owned())));
        }
        let portrait = |of: &Rect| ((of.center().x - left) / width) as i32;
        lines.sort_by_key(|(area, _)| (portrait(area), area.min.y.round() as i32));
        lines
    }

    fn at_the_left(&mut self) -> Vec<String> {
        let lines = self.lines_at_the_left().into_iter();
        lines.map(|(_, words)| words).collect()
    }

    fn page(&self) -> Page {
        self.table().hall().expect("the hall").page
    }
}

/// "Pressing a face opens that member's page on the board, with a pale line around the face. No client
/// starts or closes, and nobody is replaced."
#[test]
fn a_press_on_a_face_opens_that_members_page_and_changes_nothing_else() {
    let place = a_folder();
    let (mut hall, called) = hall_of(place.path(), at_once);
    let calls = called.lock().unwrap().clone();
    let comes = ["left 1", "across 1", "right 1"];
    assert_eq!(hall.lined("tonight"), comes);
    assert_eq!(hall.at_the_left(), ["Bram", "HERE", "Edda", "Fitch"]);
    hall.chooses("left 1");
    hall.says_each(&["Sits at your left tonight.\nPlayed by a test."]);
    assert_eq!(hall.lined("open"), ["left 1"]);
    assert!(!hall.on_show("ask tonight"));

    hall.chooses("left 2");
    hall.says_each(&[EDDA, "Would sit at your left.\nPlayed by a test."]);
    hall.says_each(&["Ask Edda tonight", "Bram comes another evening"]);
    assert!(!hall.says("I carry letters."));
    assert_eq!(hall.lined("open"), ["left 2"]);
    assert_eq!(hall.lined("tonight"), comes);
    assert_eq!(hall.at_the_left(), ["Bram", "HERE", "Edda", "Fitch"]);
    hall.says_each(&["Everybody is here", "Who comes is known by [0, 0, 0]."]);
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    assert_eq!(*called.lock().unwrap(), calls, "nobody is called for that");

    // Where one member takes a seat, nobody else can be asked.
    hall.chooses("across 1");
    hall.says_each(&["Sits across from you tonight.\nPlayed by a test."]);
    assert!(!hall.on_show("across 2") && !hall.on_show("ask tonight"));
}

/// Issue #154: "When the owner opens it, the club has drawn who comes tonight." Whoever that is has the
/// gold line, the notice and the first call, and everybody hangs where they always do.
#[test]
fn the_hall_opens_with_whoever_the_club_has_drawn() {
    let place = a_folder();
    let (mut tonight, called) = three_at_the_left(place.path(), at_once, |_| None);
    tonight.draws = Box::new(|| ([2, 0, 0], None));
    let mut hall = Played::in_the_hall(tonight);
    let drawn = [(Seat::B, 2), (Seat::C, 0), (Seat::D, 0)];
    assert_eq!(*called.lock().unwrap(), drawn, "nobody else is called");
    assert_eq!(hall.lined("tonight"), ["left 3", "across 1", "right 1"]);
    assert_eq!(hall.at_the_left(), ["Bram", "Edda", "Fitch", "HERE"]);
    hall.says_each(&["Everybody is here", "Who comes is known by [2, 0, 0]."]);
    hall.chooses("left 3");
    assert_eq!(hall.page(), Page::Of(Seat::B, 2));
    hall.says_each(&[FITCH, "Sits at your left tonight."]);
    // "The owner can arrange" another, and whoever was drawn can be asked back.
    hall.chooses("left 1");
    hall.says_each(&["Ask Bram tonight", "Fitch comes another evening"]);
    hall.chooses("ask tonight");
    assert_eq!(hall.lined("tonight"), ["left 1", "across 1", "right 1"]);
    assert_eq!(called.lock().unwrap()[3..], [(Seat::B, 0)]);
}

/// The evening that is on in another window becomes the last one. So this window has the club draw
/// once it has the turn, and not before.
#[test]
fn a_second_window_has_the_club_draw_when_its_turn_comes() {
    let place = a_folder();
    let (first, _) = three_at_the_left(place.path(), at_once, |_| None);
    let first = Played::in_the_hall(first);
    let (mut second, called) = three_at_the_left(place.path(), at_once, |_| None);
    let drawn = Arc::new(Mutex::new(0));
    let draws = Arc::clone(&drawn);
    second.draws = Box::new(move || {
        *draws.lock().unwrap() += 1;
        ([1, 0, 0], None)
    });
    let mut second = Played::in_the_hall(second);
    second.gets_the_keyboard_back();
    assert_eq!(
        (*drawn.lock().unwrap(), called.lock().unwrap().len()),
        (0, 0)
    );
    drop(first);
    for _ in 0..2 {
        second.gets_the_keyboard_back();
        assert_eq!(second.lined("tonight"), ["left 2", "across 1", "right 1"]);
    }
    assert_eq!(*drawn.lock().unwrap(), 1, "once for the evening");
}

/// "'Ask … tonight' puts that member in the place of whoever would have come to that seat [...]. The
/// first one can be asked back until the owner sits down." The gold line and the label move along, and
/// "whoever stays isn't started again".
#[test]
fn whoever_is_asked_comes_tonight_and_the_other_can_be_asked_back() {
    let place = a_folder();
    let (mut hall, called) = hall_of(place.path(), the_second_is_slow);
    hall.writes("your name", "Robin");
    hall.chooses("left 2");
    hall.chooses("ask tonight");
    assert_eq!(hall.page(), Page::Of(Seat::B, 1));
    assert_eq!(hall.at_the_left(), ["Bram", "Edda", "ON THE WAY", "Fitch"]);
    assert_eq!(hall.lined("tonight"), ["left 2", "across 1", "right 1"]);
    assert_eq!(hall.lined("open"), ["left 2"]);
    assert!(!hall.on_show("ask tonight"));
    hall.says_each(&[
        "Two are here, one is on the way",
        "Sits at your left tonight.",
        "the first hand waits for Edda",
        "Who comes is known by [1, 0, 0].",
    ]);
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    let first = [(Seat::B, 0), (Seat::C, 0), (Seat::D, 0)];
    assert_eq!(called.lock().unwrap()[..3], first);
    assert_eq!(called.lock().unwrap()[3..], [(Seat::B, 1)]);

    hall.chooses("left 3");
    hall.says_each(&["Ask Fitch tonight", "Edda comes another evening"]);
    hall.chooses("left 1");
    hall.says_each(&["Ask Bram tonight", "Edda comes another evening"]);
    hall.chooses("ask tonight");
    assert_eq!(called.lock().unwrap()[4..], [(Seat::B, 0)]);
    assert_eq!(hall.lined("tonight"), ["left 1", "across 1", "right 1"]);
    assert_eq!(hall.at_the_left(), ["Bram", "HERE", "Edda", "Fitch"]);
    hall.says_each(&["Everybody is here", "Who comes is known by [0, 0, 0]."]);
}

/// What leaves this computer names "whoever comes at that moment", in its first line. The owner may have
/// read on to its end before they ask somebody.
#[test]
fn what_leaves_shows_the_new_names_once_somebody_is_asked() {
    let place = a_folder();
    let (mut evening, _) = three_at_the_left(place.path(), at_once, |_| None);
    evening.notice = Box::new(|lineup| Notice {
        leaves: format!(
            "Who comes is known by {lineup:?}.{}",
            " And so on.".repeat(60)
        ),
        label: Label {
            pill: "Test evening",
            line: "a test".into(),
        },
    });
    let mut hall = Played::in_the_hall(evening);
    hall.chooses("left 2");
    hall.turn_the_wheel("what leaves", 9.0);
    assert!(hall.scrolled("what leaves") > 0.0);
    hall.chooses("ask tonight");
    assert_eq!(hall.scrolled("what leaves"), 0.0);
}

/// "Somebody can be asked in place of a member who can't come. That member keeps the reason and
/// 'Call again' on their own page while they are the one for tonight."
#[test]
fn somebody_can_be_asked_in_place_of_a_member_who_cannot_come() {
    fn bram_never(seat: Seat, call: u32) -> Option<(Duration, Result<(), TurnedAway>)> {
        ((seat, call) != (Seat::B, 1)).then_some((Duration::ZERO, Ok(())))
    }
    let place = a_folder();
    let (mut hall, called) = hall_of(place.path(), bram_never);
    hall.writes("your name", "Robin");
    hall.chooses("left 1");
    hall.later(120 * SECOND);
    assert!(hall.on_show("call again") && !hall.on_show("ask tonight"));
    assert!(hall.says("Two minutes have passed"));
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    hall.chooses("left 2");
    assert!(!hall.on_show("call again") && hall.on_show("ask tonight"));
    assert!(!hall.says("Two minutes have passed"));
    hall.chooses("ask tonight");
    assert_eq!(called.lock().unwrap().last(), Some(&(Seat::B, 1)));
    // Nobody waits for Bram any more, and he has nothing to explain.
    hall.says_each(&["Everybody is here", "everybody is here"]);
    hall.chooses("left 1");
    assert!(!hall.on_show("call again") && hall.on_show("ask tonight"));
}

/// The new member "has the usual two minutes from then", and is called again from their own page.
#[test]
fn whoever_was_asked_instead_has_two_minutes_and_is_the_one_who_is_called_again() {
    fn edda_never(seat: Seat, call: u32) -> Option<(Duration, Result<(), TurnedAway>)> {
        ((seat, call) != (Seat::B, 2)).then_some((Duration::ZERO, Ok(())))
    }
    let place = a_folder();
    let (mut hall, called) = hall_of(place.path(), edda_never);
    hall.later(60 * SECOND);
    hall.chooses("left 2");
    hall.click("ask tonight");
    hall.next();
    hall.later(119 * SECOND);
    assert!(hall.says("ON THE WAY"));
    hall.later(SECOND);
    assert!(hall.says("CAN’T COME") && hall.says("Edda can’t come."));
    hall.chooses("call again");
    assert_eq!(called.lock().unwrap()[3..], [(Seat::B, 1), (Seat::B, 1)]);
    assert!(hall.says("Everybody is here"));
}

/// The second click of two on a face, or a click that was meant for the page before, asks nobody.
#[test]
fn a_press_made_for_another_face_asks_nobody() {
    let place = a_folder();
    let (mut hall, called) = hall_of(place.path(), at_once);
    hall.chooses("left 2");
    let button = hall.area_of("ask tonight").center();
    hall.click("left 3");
    hall.click_at(button);
    hall.next();
    assert_eq!(called.lock().unwrap().len(), 3, "Fitch was not asked");
    hall.later(crate::JUST_NOW);
    hall.click_at(button);
    hall.click_at(button);
    hall.next();
    assert_eq!(called.lock().unwrap()[3..], [(Seat::B, 2)], "now he was");
}

// ---- A crowded seat ----

/// As long as a name may be, in two words and in one.
const LONG: [&str; 2] = ["Margaret Mountwarrington", "Wolframmwintersteinbrook"];

/// As many as a row of the wall has room for, and five of them have as many words as they may.
pub fn eight_at_the_left(place: &Path, comes: Comes) -> (Tonight, Called) {
    let (mut tonight, called) = three_at_the_left(place, comes, |_| None);
    assert!(LONG.iter().all(|it| it.chars().count() == LONGEST_NAME));
    let longest = "Tall, and never late. ".repeat(40);
    let longest: String = longest.chars().take(LONGEST_INTRODUCTION).collect();
    let more = [LONG[0], LONG[1], "Gerlinde", "Vespertine", "Hob"];
    let more = more.map(|name| expected(name, longest.trim()));
    tonight.members[0].extend(more);
    (tonight, called)
}

/// "A row shows everybody at that seat, up to eight." Each of them can be read about and asked. "The
/// whole introduction can be read. Where it doesn't fit, it scrolls with its bar in sight and isn't made
/// smaller." It keeps its place above the button while somebody arrives.
#[test]
fn eight_people_hang_in_one_row_and_the_last_can_be_asked() {
    fn dorn_is_late(seat: Seat, _: u32) -> Option<(Duration, Result<(), TurnedAway>)> {
        let takes = if seat == Seat::D { 60 } else { 0 };
        Some((takes * SECOND, Ok(())))
    }
    let place = a_folder();
    let (tonight, called) = eight_at_the_left(place.path(), dorn_is_late);
    let mut hall = Played::in_the_hall(tonight);
    let under = [
        "Bram",
        "HERE",
        "Edda",
        "Fitch",
        "Margaret\nMountwarrington",
        "Wolframmwint-\nersteinbrook",
        "Gerlinde",
        "Vespertine",
        "Hob",
    ];
    assert_eq!(hall.at_the_left(), under);
    // However long it is, nobody has to look for a name with a glass. Whoever brings no portrait has it
    // in their frame too. The label is there twice, because two of the three are here.
    for name in under {
        let sizes = hall.sizes_of(name);
        let readable = sizes[0] >= 18.0 && sizes[1] >= 22.0;
        assert!(readable && sizes.len() == 2, "{name}: {sizes:?}");
    }
    let last = hall.areas_of("frame")[7];
    assert!(last.max.x < hall.area_of("board").min.x, "{last:?}");
    assert_eq!(hall.unreadable(), NOTHING_WRONG);

    hall.chooses("left 8");
    assert_eq!(hall.page(), Page::Of(Seat::B, 7));
    assert_eq!(hall.lined("open"), ["left 8"]);
    hall.says_each(&["Ask Hob tonight", "Bram comes another evening"]);
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    assert!(hall.on_show("introduction scrollbar"));
    let words = hall.lines_in("introduction").remove(0);
    assert_eq!(hall.size_of(&words), 37.0, "it isn't made smaller");
    let (words, button) = (hall.area_of("introduction"), hall.area_of("ask tonight"));
    assert!(words.max.y < button.min.y, "{words:?} above {button:?}");
    hall.turn_the_wheel("introduction", 2.0);
    let read = hall.scrolled("introduction");
    assert!(read > 0.0);
    hall.later(60 * SECOND);
    assert!(hall.says("Everybody is here"), "Dorn has come");
    assert_eq!(hall.scrolled("introduction"), read);

    hall.chooses("ask tonight");
    assert_eq!(called.lock().unwrap().last(), Some(&(Seat::B, 7)));
    assert_eq!(hall.lined("tonight"), ["left 8", "across 1", "right 1"]);
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    // Another page begins at its beginning.
    hall.chooses("left 7");
    assert_eq!(hall.scrolled("introduction"), 0.0);
}

/// The longest names at their largest, on the page and on the button.
#[test]
fn the_longest_names_fit_on_the_page_and_the_button() {
    let place = a_folder();
    let (mut tonight, _) = eight_at_the_left(place.path(), at_once);
    tonight.members[0].swap(0, 4);
    let mut hall = Played::in_the_hall(tonight);
    hall.chooses("left 4");
    hall.says_each(&[
        "Ask Margaret Mountwarrington tonight",
        "Wolframmwintersteinbrook comes another evening",
    ]);
    let sizes = ["Mountwarrington tonight", "comes another evening"].map(|it| hall.size_of(it));
    assert!(sizes.iter().all(|it| *it >= 20.0), "{sizes:?}");
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    hall.chooses("ask tonight");
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
}

// ---- At the table ----

/// "Whoever sits there is told of the company that really came. Their portrait, faces, name and
/// client are right at the table, on the sheet [...] and in the record."
#[test]
fn whoever_was_asked_sits_at_the_table_with_their_own_name_and_face() {
    fn edda_greets(question: &Question) -> Option<Line> {
        let says = question.seat == Seat::B && question.asks == Asks::Speak;
        says.then(|| Line {
            to: To::Table,
            words: "I brought my own ink.".to_owned(),
            expression: Expression::Sly,
        })
    }
    let place = a_folder();
    let (mut tonight, _) = three_at_the_left(place.path(), at_once, edda_greets);
    let [brams, eddas] = pictures_of_two();
    let sizes = [brams.sizes, eddas.sizes];
    tonight.members[0][0].portraits = Some(brams.portraits);
    tonight.members[0][1].portraits = Some(eddas.portraits);
    tonight.members[0][1].played_by = "Played by another test.".to_owned();
    let heard = Arc::new(Mutex::new(Vec::new()));
    let notes = Arc::clone(&heard);
    tonight.sits_down = Box::new(move |lineup| notes.lock().unwrap().push(lineup));
    let mut table = Played::in_the_hall(tonight);
    table.writes("your name", "Robin");
    table.chooses("left 2");
    // Both on the wall, and Edda on her page.
    let mut worn = table.wears(Seat::B);
    worn.sort_by_key(|it| it.x);
    let mut all = [sizes[0].at_ease, sizes[1].at_ease, sizes[1].at_ease];
    all.sort_by_key(|it| it.x);
    assert_eq!(worn, all);
    table.chooses("ask tonight");
    assert!(heard.lock().unwrap().is_empty());
    table.chooses("sit down");
    assert_eq!(*heard.lock().unwrap(), [[1, 0, 0]]);
    assert!(table.says("the lineup is [1, 0, 0]"));
    while !table.on_show("balloon") {
        table.until_due();
    }
    assert!(table.says("I brought my own ink."));
    assert_eq!(table.wears(Seat::B), [sizes[1].sly]);
    table.says_each(&["Edda", "Calla", "Dorn"]);
    assert!(!table.says("Bram"));
    // Play stops until each of her lines has been read.
    while !table.table().hand_is_over() {
        match table.on_show("balloon") {
            true => table.read(),
            false => table.goes_on(calls),
        }
    }
    // On the sheet her row and the picture of the table each have one.
    table.plays_up_to_the_sheet(calls);
    while table.table().unread().is_none() {
        table.until_due();
    }
    assert_eq!(table.wears(Seat::B), [sizes[1].sly; 2]);
    table.read();
    assert_eq!(table.wears(Seat::B), [sizes[1].at_ease; 2]);
    assert!(table.says("Edda") && !table.says("Bram"));
    let evenings = std::fs::read_dir(place.path().join("evenings")).expect("a record");
    let evening = evenings.flatten().next().expect("an evening").path();
    let record = std::fs::read_to_string(evening.join("evening.txt")).expect("to read");
    assert!(
        record.contains("Seat B: Edda. Played by another test."),
        "{record}"
    );
    assert!(!record.contains("Bram"), "{record}");
}
