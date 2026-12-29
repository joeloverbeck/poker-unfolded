//! Which open matter each two members have tonight, and the small private note that says it to the
//! next evening. The note has a line for each pair that sat at the table, with the name of their
//! matter. It holds nothing of what was said, dealt or won.
//!
//! The matters are drawn when the owner sits down and not before. Another evening may have ended in
//! another window while this one stood in the hall, and its note counts.

use std::sync::OnceLock;

use poker_files::Folder;
use poker_members::{Character, Matter, Past, past};
use unfolded_random::SeededRandom;

pub struct Matters {
    folder: Folder,
    chance: u64,
    tonight: OnceLock<Vec<Matter>>,
}

impl Matters {
    /// Matters that are still to be drawn, by this number out of the source of chance. The note lies
    /// in the club's folder.
    pub fn new(folder: Folder, chance: u64) -> Self {
        Matters {
            folder,
            chance,
            tonight: OnceLock::new(),
        }
    }

    /// The owner has sat down with these: one matter is drawn for each pair of them, and noted for
    /// the next evening.
    pub fn draw(&self, there: &[&'static Character]) {
        self.tonight.get_or_init(|| {
            // A note that is missing or damaged says nothing of any pair.
            let last = self.folder.last_evening_note().ok().flatten();
            let last = last.unwrap_or_default();
            let mut chance = SeededRandom::new(self.chance);
            let drawn = pairs(there).map(|past| {
                let of_old = last
                    .lines()
                    .find_map(|it| it.strip_prefix(&named(past.between)));
                one_of(&past.matters(), of_old, &mut chance)
            });
            let drawn: Vec<Matter> = drawn.collect();
            let note = drawn.iter().map(|it| named(it.between) + it.name + "\n");
            // Without a note the evening goes on all the same, and the next one draws among all.
            let _ = self
                .folder
                .keep_last_evening_note(&note.collect::<String>());
            drawn
        });
    }

    /// The matter that each pair has. There is none before the owner sits down, and then they stay
    /// the same all evening.
    pub fn tonight(&self) -> &[Matter] {
        self.tonight.get().map_or(&[], Vec::as_slice)
    }
}

/// Every two of these members, with their past.
fn pairs(there: &[&'static Character]) -> impl Iterator<Item = &'static Past> {
    let members = there.iter().enumerate();
    members.flat_map(|(at, one)| {
        let others = there[at + 1..].iter();
        others.filter_map(|other| past(one.name, other.name))
    })
}

/// How a pair's line in the note begins.
fn named([one, other]: [&str; 2]) -> String {
    format!("{one} and {other}: ")
}

/// One of these, each with the same chance, but never the last one unless it is the only one.
fn one_of(matters: &[Matter], last: Option<&str>, chance: &mut SeededRandom) -> Matter {
    let others = matters.iter().filter(|it| Some(it.name) != last);
    let mut left: Vec<&Matter> = others.collect();
    if left.is_empty() {
        left = matters.iter().collect();
    }
    *left[chance.index(left.len())]
}
