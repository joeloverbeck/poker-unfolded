//! Issue #98: the private record of an evening that is played in the window, and play that waits
//! while it cannot be written.
//!
//! The quotes are from the issue.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use super::in_the_hall::{a_folder, at_once, tonight};
use super::*;

const NOTHING_WRONG: Vec<String> = Vec::new();

const PAUSED: &str = "The record can\u{2019}t be written";
const NO_ROOM: &str = "Play is paused, because the private record of this evening can\u{2019}t be \
                       written: there is no room left on the disk. It is tried again every few \
                       seconds. Once it works, play goes on with nothing missing from the record. \
                       What you have typed stays as it is.";

/// The two files of the only evening in this folder: the one to read and the full one.
fn record(place: &Path) -> [PathBuf; 2] {
    let evenings = fs::read_dir(place.join("evenings")).expect("the evenings");
    let evenings: Vec<_> = evenings.map(|it| it.unwrap().path()).collect();
    let [evening] = &evenings[..] else {
        panic!("one evening: {evenings:?}");
    };
    ["evening.txt", "evening-with-every-card.txt"].map(|name| evening.join(name))
}

fn read(file: &Path) -> String {
    fs::read_to_string(file).expect("it can be read")
}

/// Has a full disk where this file is, until it is put back.
fn fill_up(file: &Path) -> impl FnOnce() {
    let (file, aside) = (file.to_owned(), file.with_extension("aside"));
    fs::rename(&file, &aside).unwrap();
    symlink("/dev/full", &file).unwrap();
    move || {
        fs::remove_file(&file).unwrap();
        fs::rename(&aside, &file).unwrap();
    }
}

fn sits_down(place: &Path) -> Played {
    let mut hall = Played::in_the_hall(tonight(place, at_once, |_| None).0);
    hall.writes("your name", "Robin");
    hall.chooses("sit down");
    hall
}

fn at_your_decision(place: &Path) -> Played {
    let mut hand = sits_down(place);
    while hand.table().choices().is_none() {
        hand.until_due();
    }
    hand
}

/// "In the user's data folder, [...] in one folder for each evening." "The practice hand leaves no
/// record."
#[test]
fn an_evening_leaves_a_record_and_the_practice_hand_none() {
    let place = a_folder();
    let mut hall = Played::in_the_hall(tonight(place.path(), at_once, |_| None).0);
    hall.writes("your name", "Robin");
    hall.chooses("practice hand");
    hall.click("continue");
    hall.chooses("back to the hall");
    assert!(!place.path().join("evenings").exists());

    hall.chooses("sit down");
    while hall.table().choices().is_none() {
        hall.until_due();
    }
    let [to_read, full] = record(place.path());
    for told in [
        "Seat A: Robin, the owner of this record.\n",
        "Seat B: Bram. Played by a test.\n",
        " the small blind, 1.\n",
        "THE EVENING BROKE OFF HERE",
    ] {
        assert!(read(&to_read).contains(told), "{told}");
    }
    assert!(read(&full).contains("= hand 1 from seed 2\n"));
    hall.asks_to_close();
    hall.later(crate::JUST_NOW);
    hall.presses(Press::EndIt);
    for file in [&to_read, &full] {
        let written = read(file);
        assert!(written.contains("Hand 1 was not finished.") && !written.contains("BROKE OFF"));
        assert!(written.contains("All together: bought in 800, took away 800, net 0.\n"));
    }
}

/// "If it can't be written, play pauses and says so in plain words. It goes on once the record can
/// be written again, with nothing missing from it."
#[test]
fn play_waits_while_the_record_cannot_be_written() {
    let place = a_folder();
    let mut hand = at_your_decision(place.path());
    hand.fill("reply", "Bram, are y");
    let [to_read, full] = record(place.path());
    let there_is_room = fill_up(&to_read);
    let decision = hand.table().view().decision.unwrap().moment;
    let asked = hand.table().asked(decision);
    hand.presses(Press::Act {
        decision: asked,
        action: Action::Call,
    });
    assert!(
        hand.says(PAUSED) && hand.says(NO_ROOM),
        "{:#?}",
        hand.words()
    );
    assert!(hand.on_show("end the evening"));
    hand.click("help");
    hand.next();
    assert!(
        !hand.table().help_open,
        "nothing behind the sign is in reach"
    );
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    let at = hand.table().view().moment;
    assert_eq!(at.position, decision.position + 1, "the call counts");
    for _ in 0..30 {
        hand.until_due();
    }
    assert!(hand.says(PAUSED));
    assert_eq!(hand.table().view().moment, at);

    there_is_room();
    hand.later(2 * SECOND);
    assert!(!hand.says(PAUSED));
    assert_eq!(hand.typed_in("reply"), "Bram, are y");
    while hand.table().view().moment == at {
        hand.until_due();
    }
    for file in [&to_read, &full] {
        let written = read(file);
        let mut since = written.split("  You call ").skip(1);
        let next = since.next().expect("the call");
        assert!(
            next.contains(" (after 1.0 s)."),
            "who comes next is there: {written}"
        );
        assert_eq!(since.next(), None, "the call is there once");
    }
}

/// Nobody is asked anything in an evening whose record cannot even begin.
#[test]
fn nobody_is_asked_anything_before_the_record_has_begun() {
    let place = a_folder();
    let in_its_place = place.path().join("evenings");
    fs::write(&in_its_place, "something else").unwrap();
    let (tonight, asked) = tonight(place.path(), at_once, |_| None);
    let mut hall = Played::in_the_hall(tonight);
    hall.writes("your name", "Robin");
    hall.chooses("sit down");
    hall.later(60 * SECOND);
    assert!(
        hall.says(PAUSED)
            && hall.says(&NO_ROOM.replace(
                "there is no room left on the disk",
                "something else is in its place"
            ))
    );
    assert_eq!(asked.lock().unwrap().len(), 0);
    fs::remove_file(&in_its_place).unwrap();
    hall.later(2 * SECOND);
    assert!(!hall.says(PAUSED));
    assert_eq!(asked.lock().unwrap().len(), 3);
    assert!(read(&record(place.path())[0]).contains("  You sit down.\n"));
}

/// The owner is not kept at the table by a record that cannot be written. The sheet says that it is
/// not finished, for as long as that is so.
#[test]
fn an_evening_can_end_without_its_record() {
    let place = a_folder();
    let mut hand = at_your_decision(place.path());
    let [to_read, _] = record(place.path());
    let there_is_room = fill_up(&to_read);
    let decision = hand.table().view().decision.unwrap().moment;
    let decision = hand.table().asked(decision);
    let action = Action::Fold;
    hand.presses(Press::Act { decision, action });
    hand.chooses("end the evening");
    assert!(hand.says("End the evening for everyone?"));
    hand.presses(Press::EndIt);
    let not_finished = "The private record of this evening can\u{2019}t be finished: there is no \
                        room left on the disk. It is tried again every few seconds while this \
                        window is open.";
    assert!(hand.says("THE EVENING IS OVER") && hand.says(not_finished));
    assert!(!hand.says(PAUSED) && hand.on_show("close"));
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    there_is_room();
    hand.later(2 * SECOND);
    assert!(hand.says("THE EVENING IS OVER") && !hand.says(not_finished));
    assert!(read(&to_read).contains("All together: "));
    assert_eq!(hand.table().due(), None);
}
