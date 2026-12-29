//! The members of The Side Pot, as a program brings them to the club.
//!
//! The owner chose every portrait. `art/portraits/` holds them with their editable sources, and
//! says how they were made.
//!
//! `told` puts together what a member's session is told, and `pasts` has what stands between two.

mod pasts;
mod told;

use running_evening::Expression::{self, *};

pub use pasts::{Matter, Past, past};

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
    known: &'static str,
    brief: &'static str,
    company: &'static str,
    /// `None` until all 17 are drawn.
    pub portraits: Option<Portraits>,
}

macro_rules! character {
    ($name:literal, $member:literal, $portraits:expr) => {
        Character {
            name: $name,
            introduction: include_str!(concat!("../", $member, "/introduction.txt")),
            known: include_str!(concat!("../", $member, "/known.txt")),
            brief: include_str!(concat!("../", $member, "/brief.md")),
            company: include_str!(concat!("../", $member, "/company.md")),
            portraits: $portraits,
        }
    };
}

/// Clockwise from the owner's left, as they sit on the owner's first evening in live company.
pub static AT_THE_FIRST_TABLE: [Character; 3] = [
    character!("Lucian", "lucian", Some(LUCIAN)),
    character!("Hedvig", "hedvig", Some(HEDVIG)),
    character!("Casimir", "casimir", Some(CASIMIR)),
];

/// They belong to the club, and come with a later evening.
pub static TO_COME: [Character; 2] = [
    character!("Petronella", "petronella", None),
    character!("Caldra", "caldra", None),
];
