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

/// A member as somebody has to know them to seat them at the table.
pub struct Character {
    pub name: &'static str,
    /// What everybody at the table reads of them.
    pub introduction: &'static str,
    known: &'static str,
    brief: &'static str,
    company: &'static str,
    pub portraits: Portraits,
}

macro_rules! character {
    (
        $name:literal, $member:literal,
        $first:ident $first_file:literal, $second:ident $second_file:literal
    ) => {
        Character {
            name: $name,
            introduction: include_str!(concat!("../", $member, "/introduction.txt")),
            known: include_str!(concat!("../", $member, "/known.txt")),
            brief: include_str!(concat!("../", $member, "/brief.md")),
            company: include_str!(concat!("../", $member, "/company.md")),
            portraits: portraits!($member, $first $first_file, $second $second_file),
        }
    };
}

/// Everybody of the club by the seat that they keep for good, clockwise from the owner's left. Those
/// who share a seat never meet, and stand here in the order of their faces in the hall.
pub type Club = [&'static [Character]; 3];

/// Who sits where. Whoever joins the club has an entry here, a folder of their own and a past with
/// each member they can meet. The hall, the draw and the seats need nothing else.
pub static CLUB: Club = [
    &[
        character!(
            "Lucian",
            "lucian",
            MortallyWounded "mortally-wounded",
            StruckByInspiration "struck-by-inspiration"
        ),
        character!("Petronella", "petronella", TakingAim "taking-aim", FarAway "far-away"),
    ],
    &[character!("Hedvig", "hedvig", Examining "examining", FlatStare "flat-stare")],
    &[
        character!(
            "Casimir",
            "casimir",
            SalesmansRegret "salesmans-regret",
            LittleBow "little-bow"
        ),
        character!("Caldra", "caldra", Coveting "coveting", Outbid "outbid"),
    ],
];
