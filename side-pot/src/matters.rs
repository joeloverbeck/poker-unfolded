//! Which open matter each two members have tonight, and the small private note that says it to the
//! next evening. The note has a line for each pair that sat at the table, with the name of their
//! matter. It holds nothing of what was said, dealt or won.
//!
//! The matters are drawn when the owner sits down and not before. Another evening may have ended in
//! another window while this one stood in the hall, and its note counts.

use std::sync::OnceLock;

use poker_files::Folder;
use poker_members::{AT_THE_FIRST_TABLE, Matter, Past, past};
use poker_unfolded::Seed;
use unfolded_random::SeededRandom;

pub struct Matters {
    folder: Folder,
    seed: Seed,
    tonight: OnceLock<Vec<Matter>>,
}

impl Matters {
    /// Matters that this seed is to draw. The notes lie in the club's folder.
    pub fn new(folder: Folder, seed: Seed) -> Self {
        Matters {
            folder,
            seed,
            tonight: OnceLock::new(),
        }
    }

    /// The matter that each pair has. The first who asks has them drawn and noted, and they stay the
    /// same all evening.
    pub fn tonight(&self) -> &[Matter] {
        self.tonight.get_or_init(|| {
            // A note that is missing or damaged says nothing of any pair.
            let last = self.folder.last_evening().ok().flatten();
            let last = last.unwrap_or_default();
            let mut chance = SeededRandom::new(self.seed.number());
            let drawn = pairs().map(|past| {
                let of_old = last
                    .lines()
                    .find_map(|it| it.strip_prefix(&named(past.between)));
                draw(&past.matters(), of_old, &mut chance)
            });
            let drawn: Vec<Matter> = drawn.collect();
            let note = drawn.iter().map(|it| named(it.between) + it.name + "\n");
            // Without a note the evening goes on all the same, and the next one draws among all.
            let _ = self.folder.keep_last_evening(&note.collect::<String>());
            drawn
        })
    }
}

/// Every two members of tonight, with their past.
fn pairs() -> impl Iterator<Item = &'static Past> {
    let members = AT_THE_FIRST_TABLE.iter().enumerate();
    members.flat_map(|(at, one)| {
        let others = AT_THE_FIRST_TABLE[at + 1..].iter();
        others.filter_map(|other| past(one.name, other.name))
    })
}

/// How a pair's line in the note begins.
fn named([one, other]: [&str; 2]) -> String {
    format!("{one} and {other}: ")
}

/// One of these, each with the same chance, but never the last one unless it is the only one.
fn draw(matters: &[Matter], last: Option<&str>, chance: &mut SeededRandom) -> Matter {
    let others = matters.iter().filter(|it| Some(it.name) != last);
    let mut left: Vec<&Matter> = others.collect();
    if left.is_empty() {
        left = matters.iter().collect();
    }
    *left[chance.index(left.len())]
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// "One matter is drawn for each pair, by the source of chance that the deck uses. It is never
    /// the one that this pair had when they last sat together, unless they have only one."
    #[test]
    fn every_matter_but_the_last_can_come() {
        for past in pairs() {
            let matters = past.matters();
            for last in &matters {
                let mut came: BTreeMap<&str, u32> = BTreeMap::new();
                for seed in 0..600 {
                    let mut chance = SeededRandom::new(seed);
                    let drawn = draw(&matters, Some(last.name), &mut chance);
                    *came.entry(drawn.name).or_default() += 1;
                }
                assert!(!came.contains_key(last.name), "{last:?}");
                assert_eq!(came.len(), matters.len() - 1);
                let fair = 600 / came.len() as u32;
                assert!(came.values().all(|it| it.abs_diff(fair) < 75), "{came:?}");
            }
            let only = &matters[..1];
            let drawn = draw(only, Some(only[0].name), &mut SeededRandom::new(1));
            assert_eq!(drawn.name, only[0].name);
        }
    }
}
