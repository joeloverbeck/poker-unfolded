//! The members of The Side Pot, as a program brings them to the club.
//!
//! The owner chose every portrait. `art/portraits/` holds them with their editable sources, and
//! says how they were made.

use running_evening::Expression::{self, *};

/// One member's portraits, a PNG for each of their 17 faces.
pub struct Portraits {
    pub at_ease: &'static [u8],
    pub thinking: &'static [u8],
    pub dozed_off: &'static [u8],
    /// The other expressions that they choose among for their lines.
    pub others: [(Expression, &'static [u8]); 14],
}

macro_rules! portraits {
    ($member:literal, $first:ident $first_file:literal, $second:ident $second_file:literal) => {
        Portraits {
            at_ease: portraits!(@ $member "at-ease"),
            thinking: portraits!(@ $member "thinking"),
            dozed_off: portraits!(@ $member "dozed-off"),
            others: [
                (Amused, portraits!(@ $member "amused")),
                (Laughing, portraits!(@ $member "laughing")),
                (Smug, portraits!(@ $member "smug")),
                (Sly, portraits!(@ $member "sly")),
                (Surprised, portraits!(@ $member "surprised")),
                (Worried, portraits!(@ $member "worried")),
                (Annoyed, portraits!(@ $member "annoyed")),
                (Furious, portraits!(@ $member "furious")),
                (Sad, portraits!(@ $member "sad")),
                (Flustered, portraits!(@ $member "flustered")),
                (Bored, portraits!(@ $member "bored")),
                (Sincere, portraits!(@ $member "sincere")),
                ($first, portraits!(@ $member $first_file)),
                ($second, portraits!(@ $member $second_file)),
            ],
        }
    };
    (@ $member:literal $face:literal) => {
        include_bytes!(concat!(
            "../../art/portraits/", $member, "/", $member, "-", $face, ".png"
        ))
    };
}

pub const LUCIAN: Portraits = portraits!(
    "lucian",
    MortallyWounded "mortally-wounded",
    StruckByInspiration "struck-by-inspiration"
);

pub const HEDVIG: Portraits = portraits!(
    "hedvig",
    Examining "examining",
    FlatStare "flat-stare"
);

pub const CASIMIR: Portraits = portraits!(
    "casimir",
    SalesmansRegret "salesmans-regret",
    LittleBow "little-bow"
);

/// A member as somebody has to know them to seat them at the table.
pub struct Character {
    pub name: &'static str,
    /// What everybody at the table reads of them.
    pub introduction: &'static str,
    brief: &'static str,
    pub portraits: Portraits,
}

impl Character {
    /// All of the member's brief, for whoever plays them and nobody else.
    ///
    /// The file folds one part shut, with a word to whoever will sit at the table with the member.
    /// The one who plays them is not meant by that, so here it is open and has a plain heading.
    pub fn brief(&self) -> String {
        let folded = self.brief.split_once("<details>").and_then(|(before, it)| {
            let (_, part) = it.split_once("</summary>")?;
            let (part, after) = part.split_once("</details>")?;
            Some((before, part.trim(), after))
        });
        match folded {
            Some((before, part, after)) => {
                format!("{before}## What you keep to yourself\n\n{part}{after}")
            }
            None => self.brief.to_owned(),
        }
    }
}

macro_rules! character {
    ($name:literal, $member:literal, $portraits:ident) => {
        Character {
            name: $name,
            introduction: include_str!(concat!("../", $member, "/introduction.txt")),
            brief: include_str!(concat!("../", $member, "/brief.md")),
            portraits: $portraits,
        }
    };
}

/// Clockwise from the owner's left, as they sit on the owner's first evening in live company.
pub static AT_THE_FIRST_TABLE: [Character; 3] = [
    character!("Lucian", "lucian", LUCIAN),
    character!("Hedvig", "hedvig", HEDVIG),
    character!("Casimir", "casimir", CASIMIR),
];
