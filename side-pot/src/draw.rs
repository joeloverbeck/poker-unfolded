//! What the club draws for an evening: who comes, and one open matter per shared past. A small
//! private note on the owner's last evening says what it does not draw again.
//!
//! The note has a line for each pair that has drawn a matter, with the name of the matter they had
//! last. After those it says with whom the owner sat down last. It holds nothing of what was said,
//! dealt or won. The owner's window has the turn for an evening from the draw of the lineup on, so
//! nobody else writes a note in between.
//!
//! The matters are drawn when the owner sits down and not before, because until then they can ask
//! somebody else.

use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use poker_files::Folder;
use poker_members::{Character, Club, Matter, Past};
use poker_window::{Lineup, Wall};
use unfolded_random::SeededRandom;

/// The first of each seat. Every evening was theirs before the note said who came.
const AT_FIRST: Lineup = [0; 3];

pub struct Draw {
    folder: Folder,
    club: Club,
    /// Both draws come out of this one, so that neither says anything of the other.
    chance: Mutex<SeededRandom>,
    tonight: OnceLock<Vec<Matter>>,
}

/// What the note says of the evenings before.
#[derive(Default)]
struct Note {
    /// The matter that a pair had last.
    matters: Vec<Matter>,
    /// With whom the owner sat down last, if that can be told.
    lineup: Option<Lineup>,
}

impl Draw {
    /// The draw for an evening of this club, by this number out of the source of chance. The note
    /// lies in the club's folder.
    pub fn new(folder: Folder, club: Club, chance: u64) -> Arc<Self> {
        Arc::new(Draw {
            folder,
            club,
            chance: Mutex::new(SeededRandom::new(chance)),
            tonight: OnceLock::new(),
        })
    }

    /// Who comes tonight: any lineup but the one that the owner last sat down with.
    pub fn draws_lineup(self: &Arc<Self>) -> (Lineup, Wall) {
        let rows = crate::together::rows(&self.folder, self.club);
        let last = self.note().lineup;
        let places = lineups(rows.each_ref().map(Vec::len));
        let shown = places.map(|row| [0, 1, 2].map(|seat| rows[seat][row[seat]].member));
        let choices: Vec<_> = shown.filter(|it| Some(*it) != last).collect();
        let drawn = self
            .pick(&choices)
            .or(last)
            .expect("a member for each seat");
        let draw = Arc::clone(self);
        let again = Box::new(move |current| {
            let others: Vec<_> = choices
                .iter()
                .copied()
                .filter(|it| *it != current)
                .collect();
            draw.pick(&others)
        });
        (drawn, Wall { rows, again })
    }

    /// Once the owner sits down, draw one matter per shared past, skip the one each pair had
    /// last and note the draw for the next evening.
    pub fn sits_down(&self, lineup: Lineup) {
        self.tonight.get_or_init(|| {
            let last = self.note().matters;
            let pasts = shared_pasts(self.club, &who_comes(self.club, lineup)).into_iter();
            let drawn = pasts.map(|past| {
                let had = of(&last, past).map(|it| it.name);
                let matters = past.matters();
                let others: Vec<_> = matters
                    .iter()
                    .copied()
                    .filter(|it| Some(it.name) != had)
                    .collect();
                self.pick(&others)
                    .or_else(|| self.pick(&matters))
                    .expect("an open matter")
            });
            let drawn: Vec<Matter> = drawn.collect();
            // Whoever stays away tonight keeps what they had last.
            let everybodys = shared_pasts(self.club, &everybody(self.club)).into_iter();
            let lines = everybodys.filter_map(|past| {
                let it = of(&drawn, past).or(of(&last, past))?;
                Some(named(past) + it.name + "\n")
            });
            let note = lines.collect::<String>() + &last_line(self.club, lineup) + "\n";
            // Without a note the evening goes on all the same.
            let _ = self.folder.keep_last_evening_note(&note);
            drawn
        });
    }

    /// The matters drawn for tonight. There are none before the owner sits down, and then they stay
    /// the same all evening.
    pub fn matters(&self) -> &[Matter] {
        self.tonight.get().map_or(&[], Vec::as_slice)
    }

    /// One of these, each with the same chance.
    fn pick<T: Copy>(&self, choices: &[T]) -> Option<T> {
        if choices.is_empty() {
            return None;
        }
        let mut chance = self.chance.lock().unwrap_or_else(PoisonError::into_inner);
        Some(choices[chance.index(choices.len())])
    }

    /// Reads the note. One that is damaged, or names somebody whom the club doesn't know, says
    /// nothing of the last lineup, and only as much of the matters as can be read.
    fn note(&self) -> Note {
        let text = match self.folder.last_evening_note() {
            Ok(Some(text)) => text,
            Ok(None) => {
                return Note {
                    lineup: Some(AT_FIRST),
                    ..Note::default()
                };
            }
            Err(_) => return Note::default(),
        };
        let pasts = shared_pasts(self.club, &everybody(self.club));
        let (mut noted, mut others) = (Vec::new(), Vec::new());
        for line in text.lines() {
            let of_a_pair = |past: &&'static Past| Some((*past, line.strip_prefix(&named(past))?));
            match pasts.iter().find_map(of_a_pair) {
                Some(it) => noted.push(it),
                None => others.push(line),
            }
        }
        let lineup = match others[..] {
            // It ends in the middle of a line.
            _ if !text.ends_with('\n') => None,
            [line] => lineups(self.club.seats.map(<[Character]>::len))
                .find(|it| last_line(self.club, *it) == line),
            // The notes that did not say who came had these three pairs. Any other has lost its end.
            [] => {
                let theirs = shared_pasts(self.club, &who_comes(self.club, AT_FIRST)).into_iter();
                let theirs = theirs.map(|past| past.between);
                let there = noted.iter().map(|(past, _)| past.between);
                there.eq(theirs).then_some(AT_FIRST)
            }
            _ => None,
        };
        let matters = noted.into_iter().filter_map(|(past, name)| {
            let mut matters = past.matters().into_iter();
            matters.find(|it| it.name == name)
        });
        Note {
            matters: matters.collect(),
            lineup,
        }
    }
}

/// Whoever comes in this lineup, clockwise from the owner's left.
pub fn who_comes(club: Club, lineup: Lineup) -> [&'static Character; 3] {
    [0, 1, 2].map(|at| &club.seats[at][lineup[at]])
}

fn everybody(club: Club) -> Vec<&'static Character> {
    club.seats.into_iter().flatten().collect()
}

/// Every way to take one place from each of three rows of these lengths.
fn lineups([left, across, right]: [usize; 3]) -> impl Iterator<Item = Lineup> {
    (0..left).flat_map(move |left| {
        (0..across).flat_map(move |across| (0..right).map(move |right| [left, across, right]))
    })
}

/// Only pairs with a shared past take part in the draw and have a line in the note.
fn shared_pasts(club: Club, there: &[&'static Character]) -> Vec<&'static Past> {
    let members = there.iter().enumerate();
    let pairs = members.flat_map(|(at, one)| {
        let others = there[at + 1..].iter();
        others.filter_map(|other| club.past(one.name, other.name))
    });
    pairs.collect()
}

/// The one of these matters that this pair has.
fn of<'a>(matters: &'a [Matter], past: &Past) -> Option<&'a Matter> {
    matters.iter().find(|it| it.between == past.between)
}

/// How a pair's line in the note begins.
fn named(past: &Past) -> String {
    let [one, other] = past.between;
    format!("{one} and {other}: ")
}

/// The last line of the note: with whom the owner sat down last.
fn last_line(club: Club, lineup: Lineup) -> String {
    let [left, across, right] = who_comes(club, lineup).map(|it| it.name);
    format!("Last evening: {left}, {across} and {right}")
}
