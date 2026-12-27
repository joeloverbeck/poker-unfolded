//! A private file that grows while something goes on.

use std::fs::File;
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;

use crate::{Trouble, only_the_owners};

/// The text of a private file that grows, and how much of it the file holds.
///
/// The file has an end for now, which says how things stand if nothing follows. That is what a
/// program that is killed leaves behind. Whatever is added takes its place, and a new end follows.
#[derive(Default)]
pub struct Growing {
    text: String,
    /// How the file was left. None before it has been written, and where it cannot be told.
    there: Option<Written>,
}

#[derive(PartialEq, Eq)]
struct Written {
    /// How many bytes of the text it holds. Its end follows them.
    text: usize,
    end: String,
}

impl Growing {
    /// Adds this to the text. It is not in the file before it has been written.
    pub fn add(&mut self, text: &str) {
        self.text.push_str(text);
    }

    /// Brings the file up to the text, with this `end` after it. Where that fails nothing is lost:
    /// the next time writes all that is missing, and the whole text if the file is gone.
    pub fn write(&mut self, file: &Path, end: &str) -> Result<(), Trouble> {
        let brought = Written {
            text: self.text.len(),
            end: end.to_owned(),
        };
        if let Some(folder) = file.parent() {
            only_the_owners(folder)?;
        }
        let mut options = File::options();
        options.write(true).create(true).truncate(false);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(file)?;
        let length = file.metadata()?.len();
        let there = self.there.take();
        let there = there.filter(|it| length == (it.text + it.end.len()) as u64);
        if there.as_ref() == Some(&brought) {
            self.there = there;
            return Ok(());
        }
        let from = there.as_ref().map_or(0, |it| it.text);
        let written = put(&mut file, from, &format!("{}{end}", &self.text[from..]));
        if written.is_ok() {
            self.there = Some(brought);
        } else if let Some(there) = there
            // As it was, so that it can be read until there is room again.
            && put(&mut file, from, &there.end).is_ok()
        {
            self.there = Some(there);
        }
        Ok(written?)
    }
}

/// Writes this into the file from there on, as the last that it holds.
fn put(file: &mut File, from: usize, text: &str) -> std::io::Result<()> {
    file.seek(SeekFrom::Start(from as u64))?;
    file.write_all(text.as_bytes())?;
    file.set_len((from + text.len()) as u64)
}
