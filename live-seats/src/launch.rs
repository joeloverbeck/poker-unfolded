//! What one session of a member's is started with. It stands in a file that only the owner can read,
//! beside the folder that the session runs in. The program that launches the client reads it, and so
//! does the session's tool server. The session itself has no tool that reads a file.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use poker_words as say;
use running_evening::Expressions;
use serde::{Deserialize, Serialize};
use unfolded_client_launch::{Client, Seat, Start};

use crate::tools;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Launch {
    /// The name of the session's window, such as `lucian-1`.
    pub window: String,
    /// The name of its client's program.
    client: String,
    /// The member's own key for this evening, which names their Codex home.
    member: String,
    /// The folder that the session runs in, and no other.
    pub folder: PathBuf,
    /// Where the evening listens.
    pub socket: PathBuf,
    /// The table whose terminals hold the window.
    pub terminals: PathBuf,
    /// What lets this session take the member's seat, and no session before or after it.
    pub key: String,
    /// The seat brief: what the session is told before anything else.
    pub instructions: String,
    /// The faces that the member can put on.
    pub faces: Vec<String>,
    /// Those among them that they can go on wearing.
    pub standing_faces: Vec<String>,
}

/// The folder of an evening's sessions, and where the evening listens.
#[derive(Clone, Debug)]
pub struct Rooms {
    /// Everything of the club's on this computer.
    pub data: PathBuf,
    /// A name that no other evening has.
    pub evening: String,
}

impl Rooms {
    /// Each evening has its own, because the window of one that is over can stay open.
    pub fn socket(&self) -> PathBuf {
        self.sessions().join("table.sock")
    }

    pub fn terminals(&self) -> PathBuf {
        self.data.join("poker-unfolded")
    }

    /// Makes the folder that everything is in, for the owner alone.
    pub fn make(&self) -> io::Result<()> {
        private_folders(&self.sessions())
    }

    fn sessions(&self) -> PathBuf {
        self.data.join("sessions").join(&self.evening)
    }
}

impl Launch {
    pub fn new(
        rooms: &Rooms,
        (name, number): (&str, u32),
        client: Client,
        instructions: String,
        faces: &Expressions,
    ) -> io::Result<Self> {
        let words = |it| say::face(it).to_owned();
        let window = format!("{name}-{number}");
        Ok(Launch {
            client: client.name().to_owned(),
            member: format!("{}.{name}", rooms.evening),
            folder: rooms.sessions().join(&window),
            socket: rooms.socket(),
            terminals: rooms.terminals(),
            key: key()?,
            instructions,
            faces: faces.all().map(words).collect(),
            standing_faces: faces.standing().map(words).collect(),
            window,
        })
    }

    /// The same for the seat that stands for every other, with nothing in it that depends on the
    /// machine or the evening.
    pub(crate) fn example(data: &Path) -> Self {
        let rooms = Rooms {
            data: data.to_owned(),
            evening: "example".to_owned(),
        };
        Launch {
            window: "member-1".to_owned(),
            client: Client::Codex.name().to_owned(),
            member: "example.member".to_owned(),
            folder: rooms.sessions().join("member-1"),
            socket: rooms.socket(),
            terminals: rooms.terminals(),
            key: String::new(),
            instructions: "You play a member of the club.".to_owned(),
            faces: Vec::new(),
            standing_faces: Vec::new(),
        }
    }

    pub fn client(&self) -> Client {
        Client::named(&self.client).expect("an official client")
    }

    /// The file that it stands in.
    pub fn file(&self) -> PathBuf {
        self.folder.with_extension("seat")
    }

    /// Writes it into its file, which only the owner can read.
    pub fn write(&self) -> io::Result<()> {
        let file = self.file();
        let mut open = fs::File::options();
        let mut file = open.write(true).create_new(true).mode(0o600).open(file)?;
        file.write_all(serde_json::to_string(self)?.as_bytes())
    }

    pub fn read(file: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(file)
            .map_err(|error| format!("cannot read {}: {error}", file.display()))?;
        let launch: Self = serde_json::from_str(&text)
            .map_err(|_| format!("{} is no seat of the club", file.display()))?;
        match Client::named(&launch.client) {
            Some(_) => Ok(launch),
            None => Err(format!("{} names no official client", file.display())),
        }
    }

    /// The seat as the family's launcher takes it. `program` serves the session's tools.
    pub fn seat(&self, program: &Path) -> Seat {
        let file = self.file().to_string_lossy().into_owned();
        Seat {
            name: self.window.clone(),
            key: self.member.clone(),
            folder: self.folder.clone(),
            instructions: self.instructions.clone(),
            command: program.to_owned(),
            args: vec!["seat".to_owned(), file],
            tools: tools::NAMES.map(str::to_owned).into(),
        }
    }

    /// The command that launches this session's client in a terminal.
    pub fn command(&self, program: &Path, start: Start) -> [OsString; 4] {
        let how = match start {
            Start::Fresh => "fresh",
            Start::Continued => "continued",
        };
        [
            program.as_os_str().to_owned(),
            OsString::from("launch"),
            OsString::from(how),
            self.file().into_os_string(),
        ]
    }

    /// The start named by the word that [`Launch::command`] passes on the command line.
    pub fn start_named(word: &str) -> Option<Start> {
        match word {
            "fresh" => Some(Start::Fresh),
            "continued" => Some(Start::Continued),
            _ => None,
        }
    }
}

/// Makes these folders where they are not there. Only the owner can look into a new one.
fn private_folders(path: &Path) -> io::Result<()> {
    let mut folders = fs::DirBuilder::new();
    folders.recursive(true).mode(0o700).create(path)
}

/// A key that nobody can guess.
fn key() -> io::Result<String> {
    let mut random = [0; 16];
    io::Read::read_exact(&mut fs::File::open("/dev/urandom")?, &mut random)?;
    Ok(random.iter().map(|byte| format!("{byte:02x}")).collect())
}
