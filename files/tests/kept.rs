//! The introduction that is kept for next time, and one evening at a time.

use std::fs;
use std::io::{self, BufRead, BufReader, ErrorKind};
use std::process::{Command, Stdio};

use poker_files::{Draft, Folder, NotNow, Trouble};
use tempfile::TempDir;

fn draft(name: &str, words: &str) -> Draft {
    Draft {
        name: name.to_owned(),
        words: words.to_owned(),
    }
}

/// A place for the folder, where nothing is yet.
fn somewhere() -> (TempDir, Folder) {
    let place = tempfile::tempdir().expect("a folder for the test");
    let folder = Folder::at(place.path().join("share/poker-unfolded"));
    (place, folder)
}

/// Issue #149: "one small private file beside their introduction is replaced as a whole."
#[test]
fn the_note_on_the_last_evening_is_replaced_as_a_whole_beside_the_introduction() {
    let (_place, folder) = somewhere();
    assert_eq!(folder.last_evening_note(), Ok(None));
    folder.keep(&draft("Robin", "Tall.")).unwrap();
    for note in ["One and another: a long matter\n", "Short.\n", "Short.\n"] {
        assert_eq!(folder.keep_last_evening_note(note), Ok(()));
        assert_eq!(folder.last_evening_note(), Ok(Some(note.to_owned())));
    }
    let file = folder.last_evening_note_file();
    assert_eq!(file.parent(), folder.introduction_file().parent());
    assert_eq!(fs::read_to_string(&file).unwrap(), "Short.\n");
    assert_eq!(folder.introduction(), Ok(Some(draft("Robin", "Tall."))));
    // Something that is no text is no note, and the next one takes its place.
    fs::write(&file, [0xff, 0xfe, 0x00]).unwrap();
    assert_eq!(folder.last_evening_note(), Err(Trouble::SomethingElse));
    assert_eq!(folder.keep_last_evening_note("Again.\n"), Ok(()));
    assert_eq!(folder.last_evening_note(), Ok(Some("Again.\n".to_owned())));
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    assert!(folder.last_evening_note().is_err());
    assert!(folder.keep_last_evening_note("Once more.\n").is_err());
}

#[test]
fn nothing_is_there_before_the_owner_keeps_something() {
    let (place, folder) = somewhere();
    assert_eq!(folder.introduction(), Ok(None));
    // Looking leaves nothing behind.
    assert_eq!(fs::read_dir(place.path()).unwrap().count(), 0);
}

#[test]
fn what_is_kept_comes_back_exactly() {
    let (_place, folder) = somewhere();
    for kept in [
        draft("Robin", "Tall, grey jumper.\n\nInk on one cuff.\n"),
        draft("Robin", ""),
        draft("", "No name yet\u{2026}"),
        draft(" Robin ", "  Two spaces first."),
        draft("", ""),
        draft("", "\nThe first line is empty."),
    ] {
        assert_eq!(folder.keep(&kept), Ok(()));
        assert_eq!(folder.introduction(), Ok(Some(kept)));
    }
}

#[test]
fn the_file_is_plain_text_with_the_name_on_its_first_line() {
    let (_place, folder) = somewhere();
    folder.keep(&draft("Robin", "Tall.\nInk.")).unwrap();
    let kept = fs::read_to_string(folder.introduction_file()).unwrap();
    assert_eq!(kept, "Robin\nTall.\nInk.");
}

#[test]
fn it_is_replaced_as_a_whole_and_the_one_before_stays_beside_it() {
    let (_place, folder) = somewhere();
    folder.keep(&draft("Robin", "A long first try.")).unwrap();
    folder.keep(&draft("Robin", "Short.")).unwrap();
    let beside = |ending: &str| {
        let mut path = folder.introduction_file().into_os_string();
        path.push(ending);
        fs::read_to_string(path).unwrap()
    };
    assert_eq!(beside(""), "Robin\nShort.");
    assert_eq!(beside(".previous"), "Robin\nA long first try.");
    // Keeping the same once more does not push the one before out.
    folder.keep(&draft("Robin", "Short.")).unwrap();
    assert_eq!(beside(".previous"), "Robin\nA long first try.");
}

#[cfg(unix)]
#[test]
fn only_the_owner_can_read_it() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |path: &std::path::Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    let (_place, folder) = somewhere();
    // Also where the folder was there before, and open to others.
    fs::create_dir_all(folder.path()).unwrap();
    fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o755)).unwrap();
    folder.keep(&draft("Robin", "One.")).unwrap();
    folder.keep(&draft("Robin", "Two.")).unwrap();
    let _on = folder.begin_evening().unwrap();
    assert_eq!(mode(folder.path()), 0o700);
    let mut files = 0;
    for file in fs::read_dir(folder.path()).unwrap() {
        let file = file.unwrap();
        files += 1;
        let private = mode(&file.path()) == 0o600;
        let empty = file.metadata().unwrap().len() == 0;
        assert!(private || empty, "others can read {:?}", file.path());
    }
    assert_eq!(files, 4, "the introduction, the one before, and two locks");
}

#[test]
fn a_file_that_holds_something_else_is_reported_and_left_alone() {
    let (_place, folder) = somewhere();
    fs::create_dir_all(folder.path()).unwrap();
    let file = folder.introduction_file();
    for something in [vec![0xff, 0xfe, 0x00], vec![b'a'; 70_000]] {
        fs::write(&file, &something).unwrap();
        assert_eq!(folder.introduction(), Err(Trouble::SomethingElse));
        assert_eq!(fs::read(&file).unwrap(), something);
    }
    // One that is too long to be an introduction is never written over.
    let kept = folder.keep(&draft("Robin", "Tall."));
    assert_eq!(kept, Err(Trouble::SomethingElse));
    assert_eq!(fs::metadata(&file).unwrap().len(), 70_000);
}

#[test]
fn a_folder_in_its_place_is_reported() {
    let (_place, folder) = somewhere();
    fs::create_dir_all(folder.introduction_file()).unwrap();
    assert_eq!(folder.introduction(), Err(Trouble::SomethingElse));
    let kept = folder.keep(&draft("Robin", "Tall."));
    assert_eq!(kept, Err(Trouble::SomethingElse));
}

#[test]
fn a_place_that_is_no_folder_is_reported() {
    let (place, _) = somewhere();
    fs::write(place.path().join("share"), "a file").unwrap();
    let folder = Folder::at(place.path().join("share/poker-unfolded"));
    assert_eq!(folder.introduction(), Err(Trouble::SomethingElse));
    let kept = folder.keep(&draft("Robin", "Tall."));
    assert_eq!(kept, Err(Trouble::SomethingElse));
    let evening = folder.begin_evening().unwrap_err();
    assert_eq!(evening, NotNow::Trouble(Trouble::SomethingElse));
}

#[cfg(unix)]
#[test]
fn a_file_that_may_not_be_read_is_reported() {
    use std::os::unix::fs::PermissionsExt;
    let (_place, folder) = somewhere();
    folder.keep(&draft("Robin", "Tall.")).unwrap();
    let file = folder.introduction_file();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&file).is_ok() {
        return; // An administrator may read every file.
    }
    assert_eq!(folder.introduction(), Err(Trouble::NotAllowed));
    let kept = folder.keep(&draft("Robin", "Short."));
    assert_eq!(kept, Err(Trouble::NotAllowed));
}

#[test]
fn an_introduction_too_long_for_its_file_is_not_kept() {
    let (_place, folder) = somewhere();
    let kept = folder.keep(&draft("Robin", &"a".repeat(70_000)));
    assert_eq!(kept, Err(Trouble::SomethingElse));
    assert_eq!(folder.introduction(), Ok(None));
}

/// No test here can fill a disk, so this takes what the system would say of one.
#[test]
fn a_full_disk_is_named() {
    for full in [ErrorKind::StorageFull, ErrorKind::QuotaExceeded] {
        assert_eq!(Trouble::from(io::Error::from(full)), Trouble::NoRoom);
    }
    let told = Trouble::NoRoom.to_string();
    assert_eq!(told, "there is no room left on the disk");
}

#[test]
fn every_trouble_is_told_in_plain_words() {
    for (trouble, told) in [
        (Trouble::NotAllowed, "this computer does not allow it"),
        (Trouble::NoRoom, "there is no room left on the disk"),
        (
            Trouble::InUse,
            "another window is keeping one at this moment",
        ),
        (Trouble::SomethingElse, "something else is in its place"),
        // As the system says it, without its number.
        (io::Error::from_raw_os_error(5).into(), "input/output error"),
    ] {
        assert_eq!(trouble.to_string(), told);
    }
}

// ---- One evening at a time ----

#[test]
fn a_second_evening_waits_until_the_first_is_over() {
    let (_place, folder) = somewhere();
    let first = folder.begin_evening().expect("the first");
    assert_eq!(folder.begin_evening().unwrap_err(), NotNow::AlreadyOn);
    // Another folder is another club.
    assert!(somewhere().1.begin_evening().is_ok());
    // The introduction can be kept meanwhile.
    assert_eq!(folder.keep(&draft("Robin", "Tall.")), Ok(()));
    drop(first);
    assert!(folder.begin_evening().is_ok());
}

/// Names the folder in which this test, started once more as a program of its own, has an evening
/// on until it is killed.
const EVENING_IN: &str = "POKER_FILES_EVENING_IN";

#[test]
fn an_evening_whose_program_was_killed_is_over() {
    if let Some(folder) = std::env::var_os(EVENING_IN) {
        let _on = Folder::at(folder).begin_evening().unwrap();
        println!("the evening is on");
        loop {
            std::thread::park();
        }
    }
    let (_place, folder) = somewhere();
    let mut other = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--nocapture"])
        .arg("an_evening_whose_program_was_killed_is_over")
        .env(EVENING_IN, folder.path())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let said = BufReader::new(other.stdout.take().unwrap()).lines();
    let mut said = said.map_while(Result::ok);
    let on = said.any(|line| line.contains("the evening is on"));
    let meanwhile = folder.begin_evening().map(drop);
    other.kill().unwrap();
    other.wait().unwrap();
    assert!(on, "the other program never had its evening on");
    assert_eq!(meanwhile, Err(NotNow::AlreadyOn));
    assert!(folder.begin_evening().is_ok());
}

// ---- Where it lies ----

#[test]
fn the_folder_is_in_the_owners_data_folder() {
    let of = |data: Option<&str>, home: Option<&str>| {
        let folder = Folder::of(data.map(Into::into), home.map(Into::into));
        folder.map(|it| it.path().to_str().unwrap().to_owned())
    };
    let home = Some("/people/robin");
    let usual = Some("/people/robin/.local/share/poker-unfolded".to_owned());
    let chosen = Some("/data/poker-unfolded".to_owned());
    assert_eq!(of(None, home), usual);
    assert_eq!(of(Some("/data"), home), chosen);
    assert_eq!(of(Some("/data"), None), chosen);
    // One that is no whole path would lie wherever the program starts, as in a checkout.
    assert_eq!(of(Some("data"), home), usual);
    assert_eq!(of(Some(""), home), usual);
    assert_eq!(of(None, Some("robin")), None);
    assert_eq!(of(None, None), None);
}
