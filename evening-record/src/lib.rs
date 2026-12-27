//! The private record of one evening, on the owner's own computer.
//!
//! It has a folder of its own under the club's private one, with two files that grow as things
//! happen. [`TO_READ`] is for the owner to read and holds what the table saw. [`WITH_EVERY_CARD`]
//! is the same account with all the rest: every private card, the seeds, each question as it was
//! put to a member, and every answer, also the refused ones. From its lines that begin with `=` the
//! same evening can be played again. It spoils the evening, and its name says so.
//!
//! [`Record::keep`] is given what [`RunningEvening::take_notes`](running_evening::RunningEvening)
//! gives out, and the time where the owner is. The version to read is written from [`Seen`] alone,
//! which has no card that the table did not see. If something cannot be written, nothing is lost:
//! the next call writes all that is missing.
//!
//! Nothing here reads a record, and nothing of one goes into a question. For as long as an evening
//! is on, both files end by saying that it broke off there. That is what a program that is killed
//! leaves behind.

mod words;

use std::collections::BTreeMap;
use std::path::PathBuf;

use poker_files::{Folder, Growing, Trouble};
use poker_unfolded::Seat;
use running_evening::{Noted, Seen};

pub use jiff::civil::DateTime;

use words::Words;

/// The version to read.
pub const TO_READ: &str = "evening.txt";

/// The full file.
pub const WITH_EVERY_CARD: &str = "evening-with-every-card.txt";

/// The date and the time now, where the owner is.
pub fn now() -> DateTime {
    jiff::ZonedDateTime::now().datetime()
}

pub struct Record {
    place: Folder,
    /// The name of the evening's folder, unless another has it already.
    name: String,
    /// That folder, once it has been made.
    evening: Option<PathBuf>,
    to_read: Growing,
    with_every_card: Growing,
    words: Words,
    over: bool,
}

impl Record {
    /// The record of an evening that begins now, in the club's folder. `played_by` says who plays
    /// each member, in a sentence of its own. No file is there before the first call of
    /// [`Self::keep`].
    pub fn of_an_evening(place: Folder, played_by: BTreeMap<Seat, String>, now: DateTime) -> Self {
        let mut to_read = Growing::default();
        to_read.add(&words::head(now, words::WHAT_THE_TABLE_SAW));
        let mut with_every_card = Growing::default();
        with_every_card.add(&words::head(now, words::EVERYTHING));
        Record {
            place,
            name: now.strftime("%Y-%m-%d-%H%M").to_string(),
            evening: None,
            to_read,
            with_every_card,
            words: Words::new(played_by),
            over: false,
        }
    }

    /// Adds what has happened by `now` to both files. After trouble it can be called again with
    /// nothing new, and writes what is missing if that is possible by then.
    pub fn keep(&mut self, noted: Vec<Noted>, now: DateTime) -> Result<(), Trouble> {
        for noted in noted {
            match noted {
                Noted::Seen(seen) => {
                    self.over |= matches!(seen, Seen::Ended(_));
                    let said = self.words.seen(&seen, now);
                    self.to_read.add(&said);
                    self.with_every_card.add(&said);
                }
                Noted::Concealed(concealed) => {
                    self.with_every_card
                        .add(&self.words.concealed(&concealed, now));
                }
            }
        }
        self.write()
    }

    fn write(&mut self) -> Result<(), Trouble> {
        let folder = match &self.evening {
            Some(folder) => folder,
            None => &*self
                .evening
                .insert(self.place.folder_for_an_evening(&self.name)?),
        };
        let end = if self.over { "" } else { words::BROKE_OFF };
        self.to_read.write(&folder.join(TO_READ), end)?;
        self.with_every_card
            .write(&folder.join(WITH_EVERY_CARD), end)
    }
}
