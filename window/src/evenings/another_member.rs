//! Issue #153: a seat's page in the hall shows everybody who takes the seat, and the owner can ask
//! another of them to come tonight until they sit down. The people are made up for these tests.

use std::path::Path;
use std::sync::{Arc, Mutex};

use bevy::prelude::{Rect, Vec2};
use running_evening::{Asks, Expression, LONGEST_INTRODUCTION, LONGEST_NAME, Line, To, TurnedAway};

use super::faces::pictures_of_two;
use super::in_the_hall::{a_folder, at_once, expected, tonight_of};
use super::*;
use crate::answers::{Called, Comes, Says};
use crate::art::GOLD;
use crate::tonight::{Notice, Page, Tonight};

const NOTHING_WRONG: Vec<String> = Vec::new();

const EDDA: &str = "Edda. I keep the score in ink.";
const FITCH: &str = "Fitch. I was here before the table was.";

/// Bram shares the left seat with Edda and Fitch, and comes unless the owner asks one of them.
/// Calla and Dorn have theirs to themselves.
fn three_at_the_left(place: &Path, comes: Comes, says: Says) -> (Tonight, Called) {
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
    /// What stands under the faces, from the left to the right.
    fn under_the_faces(&mut self) -> Vec<String> {
        let mut lines = self.lines_on(Rect::new(776.0, 526.0, 1890.0, 606.0));
        let place = |of: &Rect| (of.min.x.round() as i32, of.min.y.round() as i32);
        lines.sort_by_key(|(area, _)| place(area));
        lines.into_iter().map(|(_, words)| words).collect()
    }

    /// The list at the left, from its top down, without the owner.
    fn list(&mut self) -> Vec<String> {
        let list = Rect::new(152.0, 500.0, 740.0, 1100.0);
        let mut names = self.lines_on(list);
        names.sort_by(|one, other| one.0.min.y.total_cmp(&other.0.min.y));
        names.into_iter().map(|(_, name)| name).collect()
    }

    fn page(&self) -> Page {
        self.table().hall().expect("the hall").page
    }
}

/// "The seat's place, the row of faces with names, a white frame for the page that is open,
/// 'tonight' in gold for whoever comes, and the member's page below." "Pressing a face changes only
/// which page is open."
#[test]
fn a_seats_page_shows_everybody_who_takes_it() {
    let place = a_folder();
    let (mut hall, called) = hall_of(place.path(), at_once);
    let calls = called.lock().unwrap().clone();
    hall.chooses("first page");
    hall.says_each(&[
        "AT YOUR LEFT",
        "Sits at your left tonight.\nPlayed by a test.",
    ]);
    assert_eq!(hall.under_the_faces(), ["Bram", "tonight", "Edda", "Fitch"]);
    assert_eq!(hall.colours_of("tonight").0, GOLD);
    assert_eq!(hall.framed(), ["first face"]);
    assert!(!hall.on_show("ask tonight") && !hall.on_show("faces scrollbar"));
    let area = hall.area_of("second face");
    assert_eq!(
        (area.min.x, area.min.y, area.width()),
        (968.0, 380.0, 144.0)
    );
    assert_eq!(hall.unreadable(), NOTHING_WRONG);

    hall.chooses("second face");
    hall.says_each(&[EDDA, "Would sit at your left.\nPlayed by a test."]);
    hall.says_each(&["Ask Edda tonight", "Bram comes another evening"]);
    assert!(!hall.says("I carry letters."));
    assert_eq!(hall.framed(), ["second face"]);
    assert_eq!(hall.under_the_faces(), ["Bram", "tonight", "Edda", "Fitch"]);
    assert_eq!(hall.list(), ["Bram", "Calla", "Dorn"]);
    hall.says_each(&["Everybody is here", "Who comes is known by [0, 0, 0]."]);
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    assert_eq!(*called.lock().unwrap(), calls, "nobody is called for that");

    // "Opened from the list, it shows the member who comes tonight."
    hall.chooses("first page");
    assert_eq!(hall.page(), Page::Of(Seat::B, 0));
    // "A seat with one member shows that one face", and nobody else can be asked.
    hall.chooses("second page");
    hall.says_each(&["ACROSS FROM YOU", "Sits across from you tonight."]);
    assert_eq!(hall.under_the_faces(), ["Calla", "tonight"]);
    assert!(!hall.on_show("ask tonight"));
}

/// Issue #154: "When the owner opens it, the club has drawn who comes tonight." Whoever that is has the
/// list, the notice and the first call, and the faces keep their order.
#[test]
fn the_hall_opens_with_whoever_the_club_has_drawn() {
    let place = a_folder();
    let (mut tonight, called) = three_at_the_left(place.path(), at_once, |_| None);
    tonight.draws = Box::new(|| [2, 0, 0]);
    let mut hall = Played::in_the_hall(tonight);
    let drawn = [(Seat::B, 2), (Seat::C, 0), (Seat::D, 0)];
    assert_eq!(*called.lock().unwrap(), drawn, "nobody else is called");
    assert_eq!(hall.list(), ["Fitch", "Calla", "Dorn"]);
    hall.says_each(&["Everybody is here", "Who comes is known by [2, 0, 0]."]);
    hall.chooses("first page");
    assert_eq!(hall.page(), Page::Of(Seat::B, 2));
    assert_eq!(hall.framed(), ["third face"]);
    assert_eq!(hall.under_the_faces(), ["Bram", "Edda", "Fitch", "tonight"]);
    hall.says_each(&[FITCH, "Sits at your left tonight."]);
    // "The owner can arrange" another, and whoever was drawn can be asked back.
    hall.chooses("first face");
    hall.says_each(&["Ask Bram tonight", "Fitch comes another evening"]);
    hall.chooses("ask tonight");
    assert_eq!(hall.list(), ["Bram", "Calla", "Dorn"]);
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
        [1, 0, 0]
    });
    let mut second = Played::in_the_hall(second);
    second.gets_the_keyboard_back();
    assert_eq!(
        (*drawn.lock().unwrap(), called.lock().unwrap().len()),
        (0, 0)
    );
    drop(first);
    second.gets_the_keyboard_back();
    assert_eq!(second.list(), ["Edda", "Calla", "Dorn"]);
    // A click straight after such a change would not count.
    second.later(crate::JUST_NOW);
    second.chooses("practice hand");
    second.chooses("back to the hall");
    assert_eq!(second.list(), ["Edda", "Calla", "Dorn"]);
    assert_eq!(*drawn.lock().unwrap(), 1, "once for the evening");
}

/// "The press moves 'tonight', puts the new member on the list as on the way, leaves their page open
/// and takes the button away. The one who was replaced can be asked back in the same way." "The other
/// two stay as they are."
#[test]
fn whoever_is_asked_comes_tonight_and_the_other_can_be_asked_back() {
    let place = a_folder();
    let (mut hall, called) = hall_of(place.path(), the_second_is_slow);
    hall.writes("your name", "Robin");
    hall.chooses("first page");
    hall.chooses("second face");
    hall.chooses("ask tonight");
    assert_eq!(hall.page(), Page::Of(Seat::B, 1));
    assert_eq!(hall.under_the_faces(), ["Bram", "Edda", "tonight", "Fitch"]);
    assert_eq!(hall.framed(), ["second face"]);
    assert!(!hall.on_show("ask tonight"));
    assert_eq!(hall.list(), ["Edda", "Calla", "Dorn"]);
    hall.says_each(&[
        "Two are here, one is on the way",
        "ON THE WAY",
        "Sits at your left tonight.",
        "the first hand waits for Edda",
        "Who comes is known by [1, 0, 0].",
    ]);
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    let first = [(Seat::B, 0), (Seat::C, 0), (Seat::D, 0)];
    assert_eq!(called.lock().unwrap()[..3], first);
    assert_eq!(called.lock().unwrap()[3..], [(Seat::B, 1)]);
    // Her page is the one that the list opens now.
    hall.chooses("your page");
    hall.chooses("first page");
    assert_eq!(hall.page(), Page::Of(Seat::B, 1));

    hall.chooses("third face");
    hall.says_each(&["Ask Fitch tonight", "Edda comes another evening"]);
    hall.chooses("first face");
    hall.says_each(&["Ask Bram tonight", "Edda comes another evening"]);
    hall.chooses("ask tonight");
    assert_eq!(called.lock().unwrap()[4..], [(Seat::B, 0)]);
    assert_eq!(hall.list(), ["Bram", "Calla", "Dorn"]);
    hall.says_each(&["Everybody is here", "Who comes is known by [0, 0, 0]."]);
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
    hall.chooses("first page");
    hall.later(120 * SECOND);
    assert!(hall.on_show("call again") && !hall.on_show("ask tonight"));
    assert!(hall.says("Two minutes have passed"));
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    hall.chooses("second face");
    assert!(!hall.on_show("call again") && hall.on_show("ask tonight"));
    assert!(!hall.says("Two minutes have passed"));
    hall.chooses("ask tonight");
    assert_eq!(called.lock().unwrap().last(), Some(&(Seat::B, 1)));
    // Nobody waits for Bram any more, and he has nothing to explain.
    hall.says_each(&["Everybody is here", "everybody is here"]);
    hall.chooses("first face");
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
    hall.chooses("first page");
    hall.chooses("second face");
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
    hall.chooses("first page");
    hall.chooses("second face");
    let button = hall.area_of("ask tonight").center();
    hall.click("third face");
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

fn seven_at_the_left(place: &Path, comes: Comes) -> (Tonight, Called) {
    let (mut tonight, called) = three_at_the_left(place, comes, |_| None);
    assert!(LONG.iter().all(|it| it.chars().count() == LONGEST_NAME));
    let longest = "Tall, and never late. ".repeat(40);
    let longest: String = longest.chars().take(LONGEST_INTRODUCTION).collect();
    let more = [LONG[0], LONG[1], "Gerlinde", "Hob"];
    let more = more.map(|name| expected(name, longest.trim()));
    tonight.members[0].extend(more);
    (tonight, called)
}

/// "Six faces fit. A longer row scrolls with a scroll bar in sight, and its last face can be pressed.
/// A long introduction scrolls too, above the button. Both keep their place while somebody arrives."
#[test]
fn a_seventh_face_is_reached_by_scrolling() {
    fn dorn_is_late(seat: Seat, _: u32) -> Option<(Duration, Result<(), TurnedAway>)> {
        let takes = if seat == Seat::D { 60 } else { 0 };
        Some((takes * SECOND, Ok(())))
    }
    let place = a_folder();
    let (mut six, _) = seven_at_the_left(place.path(), at_once);
    six.members[0].pop();
    let mut hall = Played::in_the_hall(six);
    hall.chooses("first page");
    assert!(!hall.on_show("faces scrollbar"), "six fit");
    let last = hall.area_of("sixth face");
    assert!(last.max.x <= 1852.0, "{last:?}");
    let under = [
        "Bram",
        "tonight",
        "Edda",
        "Fitch",
        "Margaret\nMountwarrington",
        "Wolframmwint-\nersteinbrook",
        "Gerlinde",
    ];
    assert_eq!(hall.under_the_faces(), under);
    // However long it is, nobody has to look for a name with a glass.
    for name in under {
        assert!(hall.size_of(name) >= 20.0, "{name}");
    }
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    hall.chooses("not tonight");

    let place = a_folder();
    let (tonight, called) = seven_at_the_left(place.path(), dorn_is_late);
    let mut hall = Played::in_the_hall(tonight);
    hall.chooses("first page");
    assert!(hall.on_show("faces scrollbar"));
    assert_eq!(hall.scrolled("faces"), 0.0);
    hall.turn_the_wheel("faces", 1.0);
    let end = hall.scrolled("faces");
    assert!(end > 0.0);
    let last = hall.area_of("seventh face");
    assert!(last.min.x >= 784.0 && last.max.x <= 1852.0, "{last:?}");
    hall.chooses("seventh face");
    assert_eq!(hall.page(), Page::Of(Seat::B, 6));
    assert_eq!(hall.framed(), ["seventh face"]);
    assert_eq!(hall.scrolled("faces"), end, "the row stays where it is");
    hall.says_each(&["Ask Hob tonight", "Bram comes another evening"]);
    assert_eq!(hall.unreadable(), NOTHING_WRONG);

    assert!(hall.on_show("introduction scrollbar"));
    let (words, button) = (hall.area_of("introduction"), hall.area_of("ask tonight"));
    assert!(words.max.y < button.min.y, "{words:?} above {button:?}");
    hall.turn_the_wheel("introduction", 2.0);
    let read = hall.scrolled("introduction");
    assert!(read > 0.0);
    hall.later(60 * SECOND);
    assert!(hall.says("Everybody is here"), "Dorn has come");
    let places = [hall.scrolled("faces"), hall.scrolled("introduction")];
    assert_eq!(places, [end, read]);

    // The list opens the page of whoever comes, and their face is in sight then, though the row was
    // scrolled away from it.
    hall.chooses("first page");
    assert_eq!(hall.page(), Page::Of(Seat::B, 0));
    let first = hall.area_of("first face");
    assert!(first.min.x >= 784.0 && first.max.x <= 1852.0, "{first:?}");
    hall.turn_the_wheel("faces", 1.0);
    hall.chooses("seventh face");

    // The last can come like any other, and is in sight when their page is opened from the list.
    hall.chooses("ask tonight");
    assert_eq!(called.lock().unwrap().last(), Some(&(Seat::B, 6)));
    hall.chooses("second page");
    hall.chooses("first page");
    assert_eq!(hall.page(), Page::Of(Seat::B, 6));
    let last = hall.area_of("seventh face");
    assert!(last.min.x >= 784.0 && last.max.x <= 1852.0, "{last:?}");
    assert_eq!(hall.scrolled("introduction"), 0.0);
    hall.chooses("practice hand");
    hall.chooses("back to the hall");
    let last = hall.area_of("seventh face");
    assert!(last.min.x >= 784.0 && last.max.x <= 1852.0, "{last:?}");
}

/// The row also moves by its scrollbar, and a wheel that turns the other way brings it back.
#[test]
fn the_row_of_faces_scrolls_by_its_bar() {
    let place = a_folder();
    let (tonight, _) = seven_at_the_left(place.path(), at_once);
    let mut hall = Played::in_the_hall(tonight);
    hall.chooses("first page");
    let bar = hall.area_of("faces scrollbar");
    hall.click_at(Vec2::new(bar.max.x - 4.0, bar.center().y));
    hall.next();
    let end = hall.scrolled("faces");
    assert!(end > 0.0, "{end}");
    hall.turn_the_wheel("faces", -1.0);
    assert_eq!(hall.scrolled("faces"), 0.0);
}

/// The longest names at their largest, on the page and on the button.
#[test]
fn the_longest_names_fit_on_the_page_and_the_button() {
    let place = a_folder();
    let (mut tonight, _) = seven_at_the_left(place.path(), at_once);
    tonight.members[0].swap(0, 4);
    let mut hall = Played::in_the_hall(tonight);
    hall.chooses("first page");
    hall.chooses("fourth face");
    hall.says_each(&[
        "Ask Margaret Mountwarrington tonight",
        "Wolframmwintersteinbrook comes another evening",
    ]);
    let sizes = ["Mountwarrington tonight", " comes another evening"].map(|it| hall.size_of(it));
    assert!(sizes.iter().all(|it| *it >= 20.0), "{sizes:?}");
    assert_eq!(hall.unreadable(), NOTHING_WRONG);
    let widest = hall.widths_of(LONG[0]);
    assert!(widest.iter().all(|it| *it < 694.0), "{widest:?}");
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
    assert_eq!(table.wears(Seat::B), [sizes[0].at_ease], "in the list");
    table.chooses("first page");
    table.chooses("second face");
    // Bram in the list, both in the row, and Edda on her page.
    let mut worn = table.wears(Seat::B);
    worn.sort_by_key(|it| it.x);
    let mut all = [
        sizes[0].at_ease,
        sizes[0].at_ease,
        sizes[1].at_ease,
        sizes[1].at_ease,
    ];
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
    let worn = table.wears(Seat::B);
    let hers = [sizes[1].at_ease, sizes[1].sly];
    assert_eq!(worn.len(), 2, "{worn:?}");
    assert!(worn.iter().all(|it| hers.contains(it)), "{worn:?}");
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
