//! What the owner's evenings keep on this computer, in one private folder outside every checkout:
//! how the owner introduces themselves, a note on their last evening, their count of evenings
//! together, the room volume, a folder for each evening, and a lock that says that an evening is on.
//!
//! The introduction is a plain text file, with the club name on its first line and the words after
//! it. The other notes are plain text too, and whoever keeps them knows what stands in them. Each is
//! replaced as a whole, through the family's shared replacement, which keeps the one before and a
//! lock file beside it. Nothing else is ever read.
//!
//! What lies in the folder of an evening only grows: see [`Growing`].
//!
//! One evening is on at a time, because the program that has it on holds a lock on a file here. The
//! system lets go of that lock when the program ends, also when it is killed. So no evening stays
//! on for ever.

mod growing;

use std::ffi::OsString;
use std::fmt;
use std::fs::{self, File, TryLockError};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use unfolded_record_replacement::{self as record, Replacement};

pub use growing::Growing;

/// Far more than the longest introduction or note, in bytes. No file above this size is one.
const LIMIT: u64 = 64 * 1024;

/// What the owner has written of how they introduce themselves, finished or not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    /// The club name, on one line.
    pub name: String,
    pub words: String,
}

/// The folder in which the club keeps what is the owner's.
#[derive(Clone, Debug)]
pub struct Folder(PathBuf);

/// Why something could not be read or kept. Its words follow a colon, so they have no capital and
/// no full stop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    NotAllowed,
    NoRoom,
    /// Another program is writing it at this moment.
    InUse,
    /// What is there, or what should go there, is nothing that the club keeps.
    SomethingElse,
    /// In the words of the operating system.
    Other(String),
}

impl fmt::Display for Trouble {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Trouble::NotAllowed => "this computer does not allow it",
            Trouble::NoRoom => "there is no room left on the disk",
            Trouble::InUse => "another window is keeping one at this moment",
            Trouble::SomethingElse => "something else is in its place",
            Trouble::Other(words) => words,
        })
    }
}

impl std::error::Error for Trouble {}

impl From<io::Error> for Trouble {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => Trouble::NotAllowed,
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Trouble::NoRoom,
            ErrorKind::IsADirectory | ErrorKind::NotADirectory | ErrorKind::AlreadyExists => {
                Trouble::SomethingElse
            }
            // The system's words, without its number.
            _ => Trouble::Other(match error.to_string().split_once(" (os error") {
                Some((words, _)) => words.to_lowercase(),
                None => error.to_string(),
            }),
        }
    }
}

impl From<record::Error> for Trouble {
    fn from(error: record::Error) -> Self {
        match error {
            record::Error::Busy(cause) if cause.kind() == ErrorKind::WouldBlock => Trouble::InUse,
            record::Error::Busy(cause) | record::Error::Io(cause) => cause.into(),
            // It is too long, or no file.
            _ => Trouble::SomethingElse,
        }
    }
}

/// Why no evening can begin now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotNow {
    AlreadyOn,
    /// It cannot be told whether one is on.
    Trouble(Trouble),
}

/// An evening that is on. It is over once this is dropped, or the program ends.
#[derive(Debug)]
pub struct EveningOn(File);

impl Drop for EveningOn {
    fn drop(&mut self) {
        // Closing the file alone would leave the lock with a program that this one is just
        // starting, for a moment. If the system refuses to unlock it, closing is what is left.
        let _ = self.0.unlock();
    }
}

impl Folder {
    /// The folder of whoever runs this program: `poker-unfolded` in their data folder. Nothing
    /// where the system names neither that nor their home folder.
    pub fn of_the_owner() -> Option<Self> {
        Self::of(std::env::var_os("XDG_DATA_HOME"), std::env::var_os("HOME"))
    }

    /// The same for the data folder and the home folder that the system names. One that is no whole
    /// path is as good as none.
    pub fn of(data: Option<OsString>, home: Option<OsString>) -> Option<Self> {
        let whole = |path: Option<OsString>| path.map(PathBuf::from).filter(|it| it.is_absolute());
        let data = whole(data).or_else(|| Some(whole(home)?.join(".local/share")));
        Some(Self::at(data?.join("poker-unfolded")))
    }

    pub fn at(path: impl Into<PathBuf>) -> Self {
        Folder(path.into())
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn introduction_file(&self) -> PathBuf {
        self.0.join("introduction.txt")
    }

    /// What the owner wrote here before, or nothing if they have not.
    pub fn introduction(&self) -> Result<Option<Draft>, Trouble> {
        let Some(text) = read(&self.introduction_file())? else {
            return Ok(None);
        };
        let (name, words) = text.split_once('\n').unwrap_or((&text, ""));
        Ok(Some(Draft {
            name: name.to_owned(),
            words: words.to_owned(),
        }))
    }

    /// Keeps this in place of what was kept before. Where that fails, what was kept before still
    /// is.
    pub fn keep(&self, draft: &Draft) -> Result<(), Trouble> {
        debug_assert!(!draft.name.contains('\n'), "a name is one line");
        let text = format!("{}\n{}", draft.name, draft.words);
        self.replace(&self.introduction_file(), &text)
    }

    pub fn last_evening_note_file(&self) -> PathBuf {
        self.0.join("last-evening.txt")
    }

    /// The note on the owner's last evening, or nothing if there is none.
    pub fn last_evening_note(&self) -> Result<Option<String>, Trouble> {
        read(&self.last_evening_note_file())
    }

    /// Keeps this note in place of the one before.
    pub fn keep_last_evening_note(&self, note: &str) -> Result<(), Trouble> {
        self.replace(&self.last_evening_note_file(), note)
    }

    fn evenings_together_file(&self) -> PathBuf {
        self.0.join("together.txt")
    }

    /// How many evenings the owner has had with each member, and when they last played together.
    pub fn evenings_together(&self) -> Result<Option<String>, Trouble> {
        read_note(&self.evenings_together_file())
    }

    pub fn keep_evenings_together(&self, counts: &str) -> Result<(), Trouble> {
        self.replace(&self.evenings_together_file(), counts)
    }

    pub fn volume(&self) -> Result<Option<String>, Trouble> {
        read_note(&self.0.join("volume.txt"))
    }

    pub fn keep_volume(&self, note: &str) -> Result<(), Trouble> {
        self.replace(&self.0.join("volume.txt"), note)
    }

    fn replace(&self, file: &Path, text: &str) -> Result<(), Trouble> {
        self.make()?;
        let admit = |before: Option<&[u8]>| {
            Ok(match before == Some(text.as_bytes()) {
                true => Replacement::Unchanged,
                false => Replacement::Replace,
            })
        };
        // The one before the last goes, whatever is in it.
        record::replace::<Trouble>(file, text.as_bytes(), LIMIT, admit, |_| Ok(()))?;
        Ok(())
    }

    /// Has an evening on, unless one is on already.
    pub fn begin_evening(&self) -> Result<EveningOn, NotNow> {
        let open = || -> Result<File, Trouble> {
            self.make()?;
            let mut file = File::options();
            file.write(true).create(true).truncate(false);
            Ok(file.open(self.0.join("evening.lock"))?)
        };
        let file = open().map_err(NotNow::Trouble)?;
        match file.try_lock() {
            Ok(()) => Ok(EveningOn(file)),
            Err(TryLockError::WouldBlock) => Err(NotNow::AlreadyOn),
            Err(TryLockError::Error(error)) => Err(NotNow::Trouble(error.into())),
        }
    }

    /// Makes a new folder for one evening, with this name, or with a number after it where one has
    /// the name already.
    pub fn folder_for_an_evening(&self, name: &str) -> Result<PathBuf, Trouble> {
        self.make()?;
        let evenings = self.0.join("evenings");
        only_the_owners(&evenings)?;
        let mut names = (2..).map(|number| format!("{name}-{number}"));
        let mut evening = evenings.join(name);
        while let Err(error) = private().create(&evening) {
            if error.kind() != ErrorKind::AlreadyExists {
                return Err(error.into());
            }
            evening = evenings.join(names.next().expect("another number"));
        }
        Ok(evening)
    }

    /// Makes the folder if it is not there.
    fn make(&self) -> Result<(), Trouble> {
        only_the_owners(&self.0)
    }
}

/// A damaged note must not send us looking elsewhere or leave us waiting on a pipe.
fn read_note(file: &Path) -> Result<Option<String>, Trouble> {
    if let Ok(metadata) = file.symlink_metadata()
        && !metadata.is_file()
    {
        return Err(Trouble::SomethingElse);
    }
    read(file)
}

/// The text of this file, or nothing if there is none.
fn read(file: &Path) -> Result<Option<String>, Trouble> {
    let bytes = match record::read(file, LIMIT) {
        Err(record::Error::Io(error)) if error.kind() == ErrorKind::NotFound => return Ok(None),
        read => read?,
    };
    let text = String::from_utf8(bytes).map_err(|_| Trouble::SomethingElse)?;
    Ok(Some(text))
}

#[cfg(unix)]
const THE_OWNERS: u32 = 0o700;

/// Makes folders that only the owner can look into.
fn private() -> fs::DirBuilder {
    let mut folders = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut folders, THE_OWNERS);
    folders
}

/// Makes this folder if it is not there. Only the owner can look into it, also where it was open to
/// others before.
fn only_the_owners(folder: &Path) -> Result<(), Trouble> {
    private().recursive(true).create(folder)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(folder)?.permissions().mode() & 0o777;
        if mode & !THE_OWNERS != 0 {
            fs::set_permissions(folder, fs::Permissions::from_mode(mode & THE_OWNERS))?;
        }
    }
    Ok(())
}
