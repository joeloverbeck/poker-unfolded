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
