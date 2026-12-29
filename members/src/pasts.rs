//! What two members have been through together. A past belongs to a pair and is written once for
//! both, in `pasts/`, so that the two can never be told different things of what happened.
//!
//! A file there has a part for each open matter: its name as a heading, what happened and both know,
//! and then for each of the two, after `**To ` and their name, what it is to them. Only that one is
//! told of it.

use std::fmt;

/// The past of two members.
pub struct Past {
    pub between: [&'static str; 2],
    file: &'static str,
}

/// One open matter between two members.
#[derive(Clone, Copy)]
pub struct Matter {
    pub between: [&'static str; 2],
    pub name: &'static str,
    happened: &'static str,
    /// What it is to each, in the order of `between`.
    to: [&'static str; 2],
}

/// It shows no word of what the matter is about, so that a test that fails shows none either.
impl fmt::Debug for Matter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} between {:?}", self.name, self.between)
    }
}

macro_rules! past {
    ($one:literal, $other:literal, $file:literal) => {
        Past {
            between: [$one, $other],
            file: include_str!(concat!("../pasts/", $file, ".md")),
        }
    };
}

static PASTS: [Past; 3] = [
    past!("Lucian", "Hedvig", "lucian-and-hedvig"),
    past!("Lucian", "Casimir", "lucian-and-casimir"),
    past!("Hedvig", "Casimir", "hedvig-and-casimir"),
];

/// The past of these two, whichever of them is named first.
pub fn past(one: &str, other: &str) -> Option<&'static Past> {
    PASTS
        .iter()
        .find(|it| one != other && it.between.contains(&one) && it.between.contains(&other))
}

impl Past {
    /// The open matters of the two, in the order in which they are written.
    pub fn matters(&self) -> Vec<Matter> {
        let parts = self.file.split("\n## ").skip(1);
        parts.map(|part| self.matter(part)).collect()
    }

    fn matter(&self, part: &'static str) -> Matter {
        let (name, words) = part.split_once('\n').expect("words below the name");
        let [first, second] = self.between.map(|of| format!("**To {of}:**"));
        let (happened, to) = words.split_once(&first).expect("what it is to the first");
        let (to_first, to_second) = to.split_once(&second).expect("what it is to the second");
        Matter {
            between: self.between,
            name: name.trim(),
            happened: happened.trim(),
            to: [to_first.trim(), to_second.trim()],
        }
    }
}

impl Matter {
    pub fn is_between(&self, one: &str, other: &str) -> bool {
        one != other && self.between.contains(&one) && self.between.contains(&other)
    }

    /// What happened, which both know.
    pub fn happened(&self) -> &'static str {
        self.happened
    }

    /// What it is to this one of the two, which only they are told.
    pub fn to(&self, member: &str) -> &'static str {
        let at = self.between.iter().position(|it| *it == member);
        self.to[at.expect("one of the two")]
    }
}
