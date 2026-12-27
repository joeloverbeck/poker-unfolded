//! Issue #98: a private file that grows while an evening is played, and the folder that it lies in.

use std::fs;
use std::path::Path;

use poker_files::{Folder, Growing, Trouble};
use tempfile::TempDir;

/// The club's folder, where nothing is yet.
fn somewhere() -> (TempDir, Folder) {
    let place = tempfile::tempdir().expect("a folder for the test");
    let folder = Folder::at(place.path().join("share/poker-unfolded"));
    (place, folder)
}

fn read(file: &Path) -> String {
    fs::read_to_string(file).expect("it can be read")
}

#[test]
fn it_grows_and_its_end_gives_way_to_what_follows() {
    let (_place, folder) = somewhere();
    let file = folder
        .folder_for_an_evening("tonight")
        .unwrap()
        .join("evening.txt");
    let mut growing = Growing::default();
    growing.add("One.\n");
    assert_eq!(growing.write(&file, "It broke off here.\n"), Ok(()));
    assert_eq!(read(&file), "One.\nIt broke off here.\n");
    growing.add("Two.\n");
    growing.add("Three.\n");
    assert_eq!(growing.write(&file, "Here.\n"), Ok(()));
    assert_eq!(read(&file), "One.\nTwo.\nThree.\nHere.\n");
    // The end alone can change, and in the end there is none.
    assert_eq!(growing.write(&file, ""), Ok(()));
    assert_eq!(read(&file), "One.\nTwo.\nThree.\n");
}

#[test]
fn every_evening_gets_a_folder_of_its_own() {
    let (_place, folder) = somewhere();
    let evenings: Vec<_> = (0..3)
        .map(|_| folder.folder_for_an_evening("2026-12-27-2130").unwrap())
        .collect();
    let within = folder.path().join("evenings");
    let names = ["2026-12-27-2130", "2026-12-27-2130-2", "2026-12-27-2130-3"];
    assert_eq!(evenings, names.map(|name| within.join(name)));
}

#[cfg(unix)]
#[test]
fn only_the_owner_can_look_into_an_evening() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    let (_place, folder) = somewhere();
    let evening = folder.folder_for_an_evening("tonight").unwrap();
    let file = evening.join("evening.txt");
    let mut growing = Growing::default();
    growing.add("One.\n");
    growing.write(&file, "").unwrap();
    for (path, private) in [
        (folder.path(), 0o700),
        (&folder.path().join("evenings"), 0o700),
        (&evening, 0o700),
        (&file, 0o600),
    ] {
        assert_eq!(mode(path), private, "{path:?}");
    }
}

/// `/dev/full` stands for a disk that has filled up: the system refuses every byte with the same
/// error.
#[cfg(target_os = "linux")]
#[test]
fn nothing_is_missing_once_it_can_be_written_again() {
    let (_place, folder) = somewhere();
    let evening = folder.folder_for_an_evening("tonight").unwrap();
    let (file, aside) = (evening.join("evening.txt"), evening.join("aside"));
    let mut growing = Growing::default();
    growing.add("One.\n");
    growing.write(&file, "Here.\n").unwrap();

    fs::rename(&file, &aside).unwrap();
    std::os::unix::fs::symlink("/dev/full", &file).unwrap();
    growing.add("Two.\n");
    assert_eq!(growing.write(&file, "Here.\n"), Err(Trouble::NoRoom));
    growing.add("Three.\n");
    assert_eq!(growing.write(&file, "Here.\n"), Err(Trouble::NoRoom));
    assert_eq!(read(&aside), "One.\nHere.\n");

    fs::remove_file(&file).unwrap();
    fs::rename(&aside, &file).unwrap();
    assert_eq!(growing.write(&file, "Here.\n"), Ok(()));
    assert_eq!(read(&file), "One.\nTwo.\nThree.\nHere.\n");
}

#[test]
fn it_is_written_whole_again_where_it_is_gone() {
    let (_place, folder) = somewhere();
    let evening = folder.folder_for_an_evening("tonight").unwrap();
    let file = evening.join("evening.txt");
    let mut growing = Growing::default();
    growing.add("One.\n");
    growing.write(&file, "Here.\n").unwrap();
    fs::remove_dir_all(&evening).unwrap();
    growing.add("Two.\n");
    assert_eq!(growing.write(&file, "Here.\n"), Ok(()));
    assert_eq!(read(&file), "One.\nTwo.\nHere.\n");
}

#[test]
fn a_place_that_is_taken_is_reported() {
    let (_place, folder) = somewhere();
    fs::create_dir_all(folder.path()).unwrap();
    fs::write(folder.path().join("evenings"), "a file").unwrap();
    let evening = folder.folder_for_an_evening("tonight");
    assert_eq!(evening, Err(Trouble::SomethingElse));
}
