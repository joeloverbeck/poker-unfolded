//! How long two members have known each other and what they have been through together, if anything.
//! Both are written once for the pair, so that the two can never be told different things.
//!
//! A file in `pasts/` can begin with what is settled between the two, which both are always told. Then
//! it has a part for each open matter: its name as a heading, what happened and both know,
//! and then for each of the two, after `**To ` and their name, what it is to them. Only that one is
//! told of it.

use std::fmt;

use crate::Club;

/// Two members who can meet. Their acquaintance need not have a story behind it.
pub struct Pair {
    between: [&'static str; 2],
    pub how_long: &'static str,
    pub past: Option<Past>,
}

impl Pair {
    pub const fn new(
        between: [&'static str; 2],
        how_long: &'static str,
        file: Option<&'static str>,
    ) -> Self {
        let past = match file {
            Some(file) => Some(Past { between, file }),
            None => None,
        };
        Self {
            between,
            how_long,
            past,
        }
    }
}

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

macro_rules! pair {
    ($one:literal, $other:literal, $how_long:literal, $file:literal) => {
        Pair::new(
            [$one, $other],
            $how_long,
            Some(include_str!(concat!("../pasts/", $file, ".md"))),
        )
    };
}

pub(crate) static PAIRS: &[Pair] = &[
    pair!("Lucian", "Hedvig", "for years", "lucian-and-hedvig"),
    pair!("Lucian", "Casimir", "for years", "lucian-and-casimir"),
    pair!("Lucian", "Caldra", "for years", "lucian-and-caldra"),
    pair!("Petronella", "Hedvig", "for years", "petronella-and-hedvig"),
    pair!(
        "Petronella",
        "Casimir",
        "for years",
        "petronella-and-casimir"
    ),
    pair!("Petronella", "Caldra", "for years", "petronella-and-caldra"),
    pair!("Hedvig", "Casimir", "for years", "hedvig-and-casimir"),
    pair!("Hedvig", "Caldra", "for years", "hedvig-and-caldra"),
    pair!(
        "Lucian",
        "Leopold",
        "on and off for years",
        "lucian-and-leopold"
    ),
    Pair::new(["Petronella", "Leopold"], "on and off for years", None),
    pair!(
        "Hedvig",
        "Leopold",
        "on and off for years",
        "hedvig-and-leopold"
    ),
    pair!("Gottlieb", "Hedvig", "for years", "gottlieb-and-hedvig"),
    Pair::new(["Gottlieb", "Casimir"], "for years", None),
    pair!("Gottlieb", "Caldra", "for years", "gottlieb-and-caldra"),
    Pair::new(["Gottlieb", "Leopold"], "on and off for years", None),
    Pair::new(["Gundula", "Hedvig"], "on and off for years", None),
    Pair::new(["Gundula", "Casimir"], "on and off for years", None),
    pair!(
        "Gundula",
        "Caldra",
        "on and off for years",
        "gundula-and-caldra"
    ),
    pair!(
        "Gundula",
        "Leopold",
        "on and off for years",
        "gundula-and-leopold"
    ),
];

impl Club {
    /// Whichever of the two is named first.
    pub fn pair(&self, one: &str, other: &str) -> Option<&'static Pair> {
        self.pairs
            .iter()
            .find(|it| are_these(it.between, one, other))
    }

    pub fn past(&self, one: &str, other: &str) -> Option<&'static Past> {
        self.pair(one, other)?.past.as_ref()
    }
}

/// Whether the pair are these two, whichever of them is named first.
fn are_these(pair: [&str; 2], one: &str, other: &str) -> bool {
    one != other && pair.contains(&one) && pair.contains(&other)
}

impl Past {
    /// What is long settled between the two, if there is such a thing. Both know it.
    pub fn settled(&self) -> Option<&'static str> {
        let (before, _) = self.file.split_once("\n## ").expect("a matter");
        let (_, settled) = before.split_once('\n')?;
        Some(settled.trim()).filter(|it| !it.is_empty())
    }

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
        are_these(self.between, one, other)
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
