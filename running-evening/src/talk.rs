//! What is said at the table.

use poker_unfolded::{Moment, Seat};

/// The most characters that a line may have.
pub const LONGEST_LINE: usize = 200;

/// What a member says with an answer. Everybody at the table hears it, and it is speech and
/// nothing else: no word of it reaches the game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub to: To,
    pub words: String,
    pub expression: Expression,
}

/// Whom a line is said to. Another member may answer it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum To {
    /// Everybody, or nobody in particular.
    Table,
    Member(Seat),
}

/// The face that goes with a line. The speaker chooses it as they choose the words, so it can
/// deceive as well as they can.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expression {
    AtEase,
    Amused,
    Laughing,
    Smug,
    Sly,
    Surprised,
    Worried,
    Annoyed,
    Furious,
    Sad,
    Flustered,
    Bored,
    Sincere,
}

/// One line as it was heard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    /// Its number in the evening, counted from 1.
    pub number: u32,
    /// What was on show when it was said. A line that came with an action belongs to the moment
    /// after it.
    pub at: Moment,
    pub by: Seat,
    pub to: To,
    pub words: String,
    /// The owner's own lines carry none.
    pub expression: Option<Expression>,
}

/// Why a line may not be said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsayable {
    /// Nothing in it can be read. Whoever says nothing gives no line.
    NoWords,
    /// It has more characters than [`LONGEST_LINE`].
    TooLong { characters: usize },
    /// The window's typeface has no such letter, or nobody would see it. A line break is one.
    NotInTheTypeface(char),
    /// Something in it reads as an email address.
    EmailAddress,
    /// It is said to somebody who is not at the table, or to the speaker.
    ToNobody,
}

/// Whether these words may be said, whoever says them. It does not judge what they mean.
pub(crate) fn may_be_said(words: &str) -> Result<(), Unsayable> {
    let characters = words.chars().count();
    if words.trim().is_empty() {
        return Err(Unsayable::NoWords);
    }
    if characters > LONGEST_LINE {
        return Err(Unsayable::TooLong { characters });
    }
    let drawn = |letter: &char| {
        let mut ranges = LETTERS.iter();
        ranges.any(|(first, last)| (first..=last).contains(&letter))
    };
    if let Some(letter) = words.chars().find(|letter| !drawn(letter)) {
        return Err(Unsayable::NotInTheTypeface(letter));
    }
    // An address has something right before its @ and right after it. Everything of that kind is
    // refused, so that none gets through by an unusual spelling.
    let mut signs = words.match_indices('@').map(|(at, _)| at);
    let joins = |at: usize| {
        let (before, after) = (&words[..at], &words[at + 1..]);
        let touches = |letter: Option<char>| letter.is_some_and(|it| !it.is_whitespace());
        touches(before.chars().next_back()) && touches(after.chars().next())
    };
    match signs.any(joins) {
        true => Err(Unsayable::EmailAddress),
        false => Ok(()),
    }
}

/// The letters that a line may hold, as ranges with both ends: everything that the window's
/// typeface can draw, `art/fonts/Nunito-wght.ttf`, but for the soft hyphen, the space without
/// width and the one letter for private use. The window's tests compare it with the typeface.
#[rustfmt::skip]
pub const LETTERS: [(char, char); 121] = [
    ('\u{20}', '\u{7e}'), ('\u{a0}', '\u{ac}'), ('\u{ae}', '\u{132}'), ('\u{134}', '\u{17e}'),
    ('\u{181}', '\u{181}'), ('\u{18a}', '\u{18a}'), ('\u{18f}', '\u{18f}'),
    ('\u{192}', '\u{192}'), ('\u{1a0}', '\u{1a1}'), ('\u{1af}', '\u{1b0}'),
    ('\u{1b3}', '\u{1b4}'), ('\u{1c4}', '\u{1ce}'), ('\u{1d4}', '\u{1d4}'),
    ('\u{1e5}', '\u{1e7}'), ('\u{1e9}', '\u{1eb}'), ('\u{1ef}', '\u{1ef}'),
    ('\u{1fa}', '\u{21b}'), ('\u{21f}', '\u{21f}'), ('\u{226}', '\u{228}'),
    ('\u{22a}', '\u{22d}'), ('\u{230}', '\u{233}'), ('\u{237}', '\u{237}'),
    ('\u{253}', '\u{253}'), ('\u{257}', '\u{257}'), ('\u{259}', '\u{259}'),
    ('\u{292}', '\u{292}'), ('\u{2b9}', '\u{2bc}'), ('\u{2be}', '\u{2bf}'),
    ('\u{2c6}', '\u{2cc}'), ('\u{2d8}', '\u{2dd}'), ('\u{300}', '\u{304}'),
    ('\u{306}', '\u{30c}'), ('\u{30f}', '\u{30f}'), ('\u{311}', '\u{312}'),
    ('\u{31b}', '\u{31b}'), ('\u{323}', '\u{324}'), ('\u{326}', '\u{328}'),
    ('\u{32e}', '\u{32e}'), ('\u{331}', '\u{331}'), ('\u{335}', '\u{335}'),
    ('\u{337}', '\u{338}'), ('\u{394}', '\u{394}'), ('\u{3a3}', '\u{3a3}'),
    ('\u{3a9}', '\u{3a9}'), ('\u{3bc}', '\u{3bc}'), ('\u{3c0}', '\u{3c0}'),
    ('\u{400}', '\u{45f}'), ('\u{462}', '\u{463}'), ('\u{46a}', '\u{46b}'),
    ('\u{472}', '\u{475}'), ('\u{48a}', '\u{4a5}'), ('\u{4a8}', '\u{4ff}'),
    ('\u{510}', '\u{513}'), ('\u{51a}', '\u{51d}'), ('\u{524}', '\u{529}'),
    ('\u{52e}', '\u{52f}'), ('\u{1e08}', '\u{1e09}'), ('\u{1e0c}', '\u{1e0f}'),
    ('\u{1e14}', '\u{1e17}'), ('\u{1e1c}', '\u{1e1d}'), ('\u{1e20}', '\u{1e21}'),
    ('\u{1e24}', '\u{1e25}'), ('\u{1e2a}', '\u{1e2b}'), ('\u{1e2e}', '\u{1e2f}'),
    ('\u{1e36}', '\u{1e37}'), ('\u{1e3a}', '\u{1e3b}'), ('\u{1e42}', '\u{1e49}'),
    ('\u{1e4c}', '\u{1e53}'), ('\u{1e5a}', '\u{1e5b}'), ('\u{1e5e}', '\u{1e69}'),
    ('\u{1e6c}', '\u{1e6f}'), ('\u{1e78}', '\u{1e7b}'), ('\u{1e80}', '\u{1e85}'),
    ('\u{1e8e}', '\u{1e8f}'), ('\u{1e92}', '\u{1e93}'), ('\u{1e97}', '\u{1e97}'),
    ('\u{1e9e}', '\u{1e9e}'), ('\u{1ea0}', '\u{1ef9}'), ('\u{2007}', '\u{200a}'),
    ('\u{2010}', '\u{2010}'), ('\u{2012}', '\u{2015}'), ('\u{2018}', '\u{201a}'),
    ('\u{201c}', '\u{201e}'), ('\u{2020}', '\u{2022}'), ('\u{2026}', '\u{2026}'),
    ('\u{2030}', '\u{2030}'), ('\u{2032}', '\u{2033}'), ('\u{2039}', '\u{203a}'),
    ('\u{2044}', '\u{2044}'), ('\u{2052}', '\u{2052}'), ('\u{2070}', '\u{2070}'),
    ('\u{2074}', '\u{2079}'), ('\u{2080}', '\u{2089}'), ('\u{20a1}', '\u{20a1}'),
    ('\u{20a3}', '\u{20a4}'), ('\u{20a6}', '\u{20a7}'), ('\u{20a9}', '\u{20a9}'),
    ('\u{20ab}', '\u{20ae}'), ('\u{20b1}', '\u{20b2}'), ('\u{20b4}', '\u{20b5}'),
    ('\u{20b8}', '\u{20ba}'), ('\u{20bc}', '\u{20bd}'), ('\u{2113}', '\u{2113}'),
    ('\u{2116}', '\u{2116}'), ('\u{2122}', '\u{2122}'), ('\u{2126}', '\u{2126}'),
    ('\u{212e}', '\u{212e}'), ('\u{2202}', '\u{2202}'), ('\u{2205}', '\u{2206}'),
    ('\u{220f}', '\u{220f}'), ('\u{2211}', '\u{2212}'), ('\u{2215}', '\u{2215}'),
    ('\u{2219}', '\u{221a}'), ('\u{221e}', '\u{221e}'), ('\u{222b}', '\u{222b}'),
    ('\u{2248}', '\u{2248}'), ('\u{2260}', '\u{2260}'), ('\u{2264}', '\u{2265}'),
    ('\u{25ca}', '\u{25ca}'), ('\u{27e8}', '\u{27e9}'), ('\u{fb01}', '\u{fb02}'),
];
