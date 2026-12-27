//! A program that is killed, and a record that cannot be written.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::{env, fs};

use poker_files::Trouble;
use poker_unfolded::Seat;

use super::playing::*;
use super::support::*;

const BROKE_OFF: &str =
    "\nTHE EVENING BROKE OFF HERE, unless it is still being played at this moment.\n";

/// Names the folder in which this test, started once more as a program of its own, plays until it is
/// killed.
const EVENING_IN: &str = "EVENING_RECORD_IN";

/// "If the program is killed in the middle of a hand, everything up to then is there and can be
/// read. Such a record says that the evening broke off."
#[test]
fn a_program_that_is_killed_leaves_everything_up_to_then() {
    let played = |place| {
        let mut it = Playing::at(place, evening(Seat::D, 0), Scripted::new(2.0, all_in));
        it.until_you();
        it
    };
    if let Some(place) = env::var_os(EVENING_IN) {
        let _on = played(place.into());
        println!("it is the owner's decision");
        loop {
            std::thread::park();
        }
    }
    let place = tempfile::tempdir().unwrap();
    let there = place.path().join("poker-unfolded");
    let mut other = Command::new(env::current_exe().unwrap())
        .args(["--exact", "--nocapture"])
        .arg("trouble::a_program_that_is_killed_leaves_everything_up_to_then")
        .env(EVENING_IN, &there)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let said = BufReader::new(other.stdout.take().unwrap()).lines();
    let mut said = said.map_while(Result::ok);
    let played_on = said.any(|line| line.contains("it is the owner's decision"));
    other.kill().unwrap();
    other.wait().unwrap();
    assert!(played_on, "the other program never came to the decision");

    // Another evening of the same time gets a folder of its own.
    let evenings = fs::read_dir(there.join("evenings")).unwrap();
    let evenings: Vec<_> = evenings.map(|it| it.unwrap().path()).collect();
    let [evening] = &evenings[..] else {
        panic!("one evening: {evenings:?}");
    };
    let read = |name: &str| fs::read_to_string(evening.join(name)).unwrap();
    let last = "21:30:06  Dorn calls 200, all-in (after 2.0 s).\n";
    assert!(read("evening.txt").ends_with(&format!("{last}{BROKE_OFF}")));
    let full = read("evening-with-every-card.txt");
    assert!(full.contains(last) && full.ends_with(BROKE_OFF));
    assert!(full.contains("= hand 1, moment 3, seat D: call\n"));
}

/// The two files of an evening in which nothing goes wrong, up to the owner's first decision and
/// then to its end.
fn undisturbed() -> (String, String) {
    let mut it = Playing::new(evening(Seat::D, 0), Scripted::new(2.0, all_in));
    it.until_you();
    it.does(|evening| evening.end());
    (it.to_read(), it.with_every_card())
}

/// A folder that cannot be written to. "It goes on once the record can be written again, with
/// nothing missing from it."
#[cfg(unix)]
#[test]
fn nothing_is_missing_after_a_folder_that_could_not_be_written_to() {
    use std::os::unix::fs::PermissionsExt;
    let place = tempfile::tempdir().unwrap();
    let there = place.path().join("poker-unfolded");
    fs::create_dir(&there).unwrap();
    let allow = |mode| fs::set_permissions(&there, fs::Permissions::from_mode(mode)).unwrap();
    allow(0o500);
    if fs::write(there.join("probe"), "").is_ok() {
        // Whoever may write everywhere has no such trouble.
        return;
    }
    let seats = Scripted::new(2.0, all_in);
    let mut it = Playing::at(there.clone(), evening(Seat::D, 0), seats);
    assert_eq!(it.kept, Err(Trouble::NotAllowed));
    it.until_you();
    assert_eq!(it.kept, Err(Trouble::NotAllowed));
    assert!(!there.join("evenings").exists());
    allow(0o700);
    it.does(|evening| evening.end());
    assert_eq!(it.kept, Ok(()));
    assert_eq!((it.to_read(), it.with_every_card()), undisturbed());
}

/// A disk that fills up in the middle of a hand, for each of the files. `/dev/full` stands for it:
/// the system refuses every byte with the same error.
#[cfg(target_os = "linux")]
#[test]
fn nothing_is_missing_after_a_disk_that_was_full() {
    for name in ["evening.txt", "evening-with-every-card.txt"] {
        let mut it = Playing::new(evening(Seat::D, 0), Scripted::new(2.0, all_in));
        // Calla has raised, and Dorn is thinking.
        it.until(|evening| evening.view().moment.position == 3);
        assert_eq!(it.kept, Ok(()));
        let file = it.path_of(name);
        let aside = file.with_extension("aside");
        fs::rename(&file, &aside).unwrap();
        std::os::unix::fs::symlink("/dev/full", &file).unwrap();
        it.until_you();
        assert_eq!(it.kept, Err(Trouble::NoRoom), "{name}");
        assert!(fs::read_to_string(&aside).unwrap().ends_with(BROKE_OFF));

        fs::remove_file(&file).unwrap();
        fs::rename(&aside, &file).unwrap();
        it.keep();
        assert_eq!(it.kept, Ok(()), "with nothing new");
        it.does(|evening| evening.end());
        assert_eq!((it.to_read(), it.with_every_card()), undisturbed());
    }
}
