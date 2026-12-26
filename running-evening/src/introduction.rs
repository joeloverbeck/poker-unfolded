//! What a member lets the table know about themselves.

use crate::talk::{has_an_address, is_drawn};

/// The most characters that a name may have.
pub const LONGEST_NAME: usize = 24;

/// The most characters that the words of an introduction may have.
pub const LONGEST_INTRODUCTION: usize = 600;

/// The name that somebody is called by at the table, and their own words about how they look and
/// what the others would know of them. Everybody who sits down gets exactly these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Introduction {
    name: String,
    words: String,
}

/// Why something cannot be an introduction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotAnIntroduction {
    NoName,
    /// The name has more characters than [`LONGEST_NAME`].
    NameTooLong {
        characters: usize,
    },
    /// The words have more characters than [`LONGEST_INTRODUCTION`].
    TooLong {
        characters: usize,
    },
    /// The window's typeface has no such letter, so nobody could read what is shared. A line break
    /// is one too in a name, and none in the words.
    NotInTheTypeface(char),
    /// The name reads as an email address. No line may hold one, so nobody could say this name.
    EmailAddress,
}

impl Introduction {
    /// The words can stay empty, and are kept as they are. The name loses the spaces around it.
    pub fn new(name: &str, words: &str) -> Result<Self, NotAnIntroduction> {
        let name = name.trim();
        if name.is_empty() {
            return Err(NotAnIntroduction::NoName);
        }
        let characters = name.chars().count();
        if characters > LONGEST_NAME {
            return Err(NotAnIntroduction::NameTooLong { characters });
        }
        let characters = words.chars().count();
        if characters > LONGEST_INTRODUCTION {
            return Err(NotAnIntroduction::TooLong { characters });
        }
        let undrawn = |letter: &char| !is_drawn(*letter);
        let in_the_words = words.chars().filter(|letter| *letter != '\n').find(undrawn);
        if let Some(letter) = name.chars().find(undrawn).or(in_the_words) {
            return Err(NotAnIntroduction::NotInTheTypeface(letter));
        }
        if has_an_address(name) {
            return Err(NotAnIntroduction::EmailAddress);
        }
        Ok(Introduction {
            name: name.to_owned(),
            words: words.to_owned(),
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn words(&self) -> &str {
        &self.words
    }
}
