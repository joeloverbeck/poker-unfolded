//! An evening that is played and kept, as the window does both.

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use evening_record::{DateTime, Record};
use poker_files::{Folder, Trouble};
use running_evening::{RunningEvening, WaitsFor};
use tempfile::TempDir;

use super::support::*;

/// When the owner sits down, at the place where they are.
pub fn half_past_nine() -> DateTime {
    "2026-12-27T21:30:00".parse().expect("a date and a time")
}

/// Who plays the three members, for the record.
pub fn played_by() -> [(poker_unfolded::Seat, String); 3] {
    [SEATS[1], SEATS[2], SEATS[3]].map(|seat| (seat, "Played by a script.".to_owned()))
}

pub struct Playing {
    pub evening: RunningEvening,
    pub seats: Scripted,
    pub now: Duration,
    pub record: Record,
    pub place: PathBuf,
    /// What came of keeping the record the last time.
    pub kept: Result<(), Trouble>,
    _place: Option<TempDir>,
}

impl Playing {
    pub fn new(evening: RunningEvening, seats: Scripted) -> Self {
        let place = tempfile::tempdir().expect("a folder for the test");
        let path = place.path().join("poker-unfolded");
        Playing {
            _place: Some(place),
            ..Self::at(path, evening, seats)
        }
    }

    /// The same with the club's folder at this place.
    pub fn at(place: PathBuf, evening: RunningEvening, seats: Scripted) -> Self {
        let folder = Folder::at(place.clone());
        let record = Record::of_an_evening(folder, played_by().into(), half_past_nine());
        let mut playing = Playing {
            evening,
            seats,
            now: Duration::ZERO,
            record,
            place,
            kept: Ok(()),
            _place: None,
        };
        playing.keep();
        playing
    }

    /// The owner sits down with everybody already in the hall.
    pub fn from_the_hall(mut seats: Scripted) -> Self {
        let mut hall = the_hall();
        hall.pass(Duration::ZERO, &mut seats);
        Self::new(sit_down(hall), seats)
    }

    pub fn keep(&mut self) {
        let notes = self.evening.take_notes();
        let now = half_past_nine().saturating_add(self.now);
        self.kept = self.record.keep(notes, now);
    }

    pub fn pass(&mut self) {
        self.evening.pass(self.now, &mut self.seats);
        self.keep();
    }

    /// The owner does this at the table.
    pub fn does<T>(&mut self, what: impl FnOnce(&mut RunningEvening) -> T) -> T {
        let done = what(&mut self.evening);
        self.keep();
        done
    }

    pub fn later(&mut self, seconds_later: f32) {
        self.now += seconds(seconds_later);
        self.pass();
    }

    /// Passes time in tenths of a second until `done`, for less than an hour.
    pub fn until(&mut self, done: impl Fn(&RunningEvening) -> bool) {
        for _ in 0..20_000 {
            self.pass();
            if done(&self.evening) {
                return;
            }
            self.now += Duration::from_millis(100);
        }
        panic!("it never came, at {:?}", self.evening.view().moment);
    }

    pub fn until_you(&mut self) {
        self.until(|evening| {
            let waits = evening.waits_for();
            !matches!(
                waits,
                WaitsFor::Time | WaitsFor::Answer(..) | WaitsFor::Words(_) | WaitsFor::Arrivals
            )
        });
    }

    /// Everything in the folder of the evening, by name.
    pub fn files(&self) -> Vec<PathBuf> {
        let evenings = fs::read_dir(self.place.join("evenings")).expect("the evenings");
        let evenings = evenings.map(|it| it.expect("an evening").path());
        let files = evenings.flat_map(|it| fs::read_dir(it).expect("an evening"));
        let mut files: Vec<PathBuf> = files.map(|it| it.expect("a file").path()).collect();
        files.sort();
        files
    }

    /// The version to read.
    pub fn to_read(&self) -> String {
        self.file("evening.txt")
    }

    /// The full file.
    pub fn with_every_card(&self) -> String {
        self.file("evening-with-every-card.txt")
    }

    fn file(&self, name: &str) -> String {
        fs::read_to_string(self.path_of(name)).expect("it can be read")
    }

    pub fn path_of(&self, name: &str) -> PathBuf {
        let mut files = self.files().into_iter();
        let file = files.find(|it| it.file_name().is_some_and(|it| it == name));
        file.expect("the file")
    }
}

/// The lines from the first that has these words up to the next that has the others.
pub fn lines<'a>(written: &'a str, from: &str, to: &str) -> Vec<&'a str> {
    let from = written.lines().skip_while(|line| !line.contains(from));
    from.take_while(|line| !line.contains(to)).collect()
}
