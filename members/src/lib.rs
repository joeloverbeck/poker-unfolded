//! The members of The Side Pot, as a program brings them to the club.
//!
//! The owner chose every portrait. `art/portraits/` holds them and says how they were made.
//!
//! `told` puts together what a member's session is told, and `pasts` has what stands between two.

mod pasts;
mod told;

use running_evening::Expression::{self, *};
use running_evening::{Expressions, Face};

pub use pasts::{Matter, Pair, Past};

/// Which side a portrait that is wider than its member's face at ease reaches out to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reach {
    /// Keeps its left edge and reaches further right.
    #[default]
    Right,
    /// Keeps its right edge and begins further left.
    Left,
}

/// One picture of a member's face (WebP) and which side any extra width reaches out to.
#[derive(Clone, Copy)]
pub struct Portrait {
    pub bytes: &'static [u8],
    pub reach: Reach,
}

impl Portrait {
    const fn new(bytes: &'static [u8]) -> Self {
        Self {
            bytes,
            reach: Reach::Right,
        }
    }
}

/// One member's portraits: a WebP picture for each of their 23 faces, plus a second "sincere"
/// picture looking toward the table for a member at a side seat (24 portraits in all), and how much
/// room these need beside them at the table. Whoever's six quiet faces are not painted yet has six
/// fewer.
#[derive(Clone, Copy)]
pub struct Portraits {
    pub at_ease: Portrait,
    pub thinking: Portrait,
    pub dozed_off: Portrait,
    /// The ones that everybody has but at ease, and their own two.
    usual: [(Expression, Portrait); 14],
    /// The six that somebody can wear for minutes, as soon as they are painted.
    quiet: Option<[(Expression, Portrait); 6]>,
    /// Those of their own two that make sense only with a line, and so cannot stand after it.
    pub only_with_a_line: &'static [Expression],
    /// A second picture for [`Expression::Sincere`], looking toward the table when the line is not
    /// for the owner. Side seats bring this; the seat across needs none.
    pub sincere_toward_table: Option<Portrait>,
    /// How much further from them than usual their balloon stands, for a head that is wider than
    /// other people's. It counts in the pixels of the table's picture, which is 3072 wide.
    pub balloon_further: f32,
}

impl Portraits {
    /// Every expression but at ease that they have, with its picture.
    pub fn others(&self) -> impl Iterator<Item = (Expression, Portrait)> {
        let quiet = self.quiet.into_iter().flatten();
        self.usual.into_iter().chain(quiet)
    }

    /// The expressions that they choose among, and which of them can stand.
    pub fn expressions(&self) -> Expressions {
        let others = self.others().map(|(face, _)| face);
        Expressions::new(others, self.only_with_a_line)
    }

    const fn with_quiet_faces(mut self, painted: [(Expression, Portrait); 6]) -> Self {
        self.quiet = Some(painted);
        self
    }

    const fn that_need_a_line(mut self, these: &'static [Expression]) -> Self {
        self.only_with_a_line = these;
        self
    }

    const fn with_balloon_further(mut self, by: f32) -> Self {
        self.balloon_further = by;
        self
    }

    const fn with_reach(mut self, face: Face, reach: Reach) -> Self {
        match face {
            Face::With(AtEase) => {
                self.at_ease.reach = reach;
                self
            }
            Face::Thinking => {
                self.thinking.reach = reach;
                self
            }
            Face::DozedOff => {
                self.dozed_off.reach = reach;
                self
            }
            Face::With(expression) => {
                let mut theirs = set_reach(&mut self.usual, expression, reach);
                if let Some(quiet) = &mut self.quiet {
                    theirs |= set_reach(quiet, expression, reach);
                }
                assert!(theirs, "no such expression on this member");
                self
            }
        }
    }
}

/// Lets the picture of this expression reach out to this side, and says whether it is among these.
const fn set_reach(
    these: &mut [(Expression, Portrait)],
    expression: Expression,
    reach: Reach,
) -> bool {
    let mut index = 0;
    while index < these.len() {
        if these[index].0 as u8 == expression as u8 {
            these[index].1.reach = reach;
            return true;
        }
        index += 1;
    }
    false
}

macro_rules! portraits {
    ($member:literal, $first:ident $first_file:literal, $second:ident $second_file:literal, $sincere_table:expr) => {
        Portraits {
            at_ease: portraits!(@ $member "at-ease"),
            thinking: portraits!(@ $member "thinking"),
            dozed_off: portraits!(@ $member "dozed-off"),
            usual: [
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
            quiet: None,
            only_with_a_line: &[],
            sincere_toward_table: $sincere_table,
            balloon_further: 0.0,
        }
    };
    (quiet faces $member:literal) => {
        [
            (FaintSmile, portraits!(@ $member "faint-smile")),
            (Touched, portraits!(@ $member "touched")),
            (Downcast, portraits!(@ $member "downcast")),
            (Daring, portraits!(@ $member "daring")),
            (Impressed, portraits!(@ $member "impressed")),
            (Curious, portraits!(@ $member "curious")),
        ]
    };
    (@ $member:literal $face:literal) => {
        Portrait::new(include_bytes!(concat!(
            "../../art/portraits/", $member, "/", $member, "-", $face, ".webp"
        )))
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
    /// The frame that is theirs on the wall of the club, from 1 to 8 as
    /// `art/rounds/06-wall/elements/frames` counts them.
    pub frame: usize,
}

impl Character {
    /// The files as written. Only the parts meant for this evening go to a session.
    pub const fn new(
        name: &'static str,
        introduction: &'static str,
        known: &'static str,
        brief: &'static str,
        company: &'static str,
        portraits: Portraits,
        frame: usize,
    ) -> Self {
        assert!(1 <= frame && frame <= 8, "there are eight frames");
        Self {
            name,
            introduction,
            known,
            brief,
            company,
            portraits,
            frame,
        }
    }
}

macro_rules! character {
    (
        side, $name:literal, $member:literal, frame $frame:literal,
        $first:ident $first_file:literal, $second:ident $second_file:literal
        $(, quiet $faces:tt)?
        $(, only with a line: [$($spoken:ident),* $(,)?])?
        $(, reaches: [$($wide:expr => $side:ident),* $(,)?])?
        $(, balloon further $further:literal)?
    ) => {
        character!(
            @build $name, $member, frame $frame, $first $first_file, $second $second_file,
            Some(portraits!(@ $member "sincere-table"))
            $(, quiet $faces)?
            $(, only with a line: [$($spoken),*])?
            $(, reaches: [$($wide => $side),*])?
            $(, balloon further $further)?
        )
    };
    (
        across, $name:literal, $member:literal, frame $frame:literal,
        $first:ident $first_file:literal, $second:ident $second_file:literal
        $(, quiet $faces:tt)?
        $(, only with a line: [$($spoken:ident),* $(,)?])?
        $(, reaches: [$($wide:expr => $side:ident),* $(,)?])?
        $(, balloon further $further:literal)?
    ) => {
        character!(
            @build $name, $member, frame $frame, $first $first_file, $second $second_file,
            None
            $(, quiet $faces)?
            $(, only with a line: [$($spoken),*])?
            $(, reaches: [$($wide => $side),*])?
            $(, balloon further $further)?
        )
    };
    (
        @build $name:literal, $member:literal, frame $frame:literal,
        $first:ident $first_file:literal, $second:ident $second_file:literal,
        $sincere_table:expr
        $(, quiet $faces:tt)?
        $(, only with a line: [$($spoken:ident),* $(,)?])?
        $(, reaches: [$($wide:expr => $side:ident),* $(,)?])?
        $(, balloon further $further:literal)?
    ) => {
        Character::new(
            $name,
            include_str!(concat!("../", $member, "/introduction.txt")),
            include_str!(concat!("../", $member, "/known.txt")),
            include_str!(concat!("../", $member, "/brief.md")),
            include_str!(concat!("../", $member, "/company.md")),
            portraits!($member, $first $first_file, $second $second_file, $sincere_table)
                $(.with_quiet_faces(portraits!(quiet $faces $member)))?
                $(.that_need_a_line(&[$($spoken),*]))?
                $($(.with_reach($wide, Reach::$side))*)?
                $(.with_balloon_further($further))?,
            $frame,
        )
    };
}

/// Everybody by seat, clockwise from the owner's left, and the pairs who can meet.
/// Each seat lists its members in the order they joined, oldest first.
#[derive(Clone, Copy)]
pub struct Club {
    pub seats: [&'static [Character]; 3],
    pub pairs: &'static [Pair],
}

/// The hall, the draw and the seats use this same club. Each member has a place in `SEATS`
/// and a pair in `pasts.rs` with each member they can meet. See `members/README.md`.
pub static CLUB: Club = Club {
    pairs: pasts::PAIRS,
    seats: SEATS,
};

const SEATS: [&[Character]; 3] = [
    &[
        character!(
            side,
            "Lucian",
            "lucian",
            frame 4,
            MortallyWounded "mortally-wounded",
            StruckByInspiration "struck-by-inspiration",
            quiet faces,
            only with a line: [MortallyWounded, StruckByInspiration]
        ),
        character!(
            side,
            "Petronella",
            "petronella",
            frame 6,
            TakingAim "taking-aim",
            FarAway "far-away",
            quiet faces,
            reaches: [Face::With(Worried) => Right]
        ),
        character!(
            side,
            "Gottlieb",
            "gottlieb",
            frame 2,
            LickingThePencil "licking-the-pencil",
            DelightedOutrage "delighted-outrage",
            quiet faces,
            only with a line: [DelightedOutrage]
        ),
        character!(
            side,
            "Gundula",
            "gundula",
            frame 8,
            OverTheRimOfHerMug "over-the-rim-of-her-mug",
            GentleNo "gentle-no",
            only with a line: [GentleNo],
            balloon further 46.0
        ),
    ],
    &[character!(
        across,
        "Hedvig",
        "hedvig",
        frame 5,
        Examining "examining",
        FlatStare "flat-stare",
        quiet faces,
        reaches: [Face::With(Examining) => Left]
    )],
    &[
        character!(
            side,
            "Casimir",
            "casimir",
            frame 1,
            SalesmansRegret "salesmans-regret",
            LittleBow "little-bow",
            quiet faces,
            only with a line: [LittleBow]
        ),
        character!(
            side,
            "Caldra",
            "caldra",
            frame 3,
            Coveting "coveting",
            Outbid "outbid",
            quiet faces
        ),
        character!(
            side,
            "Leopold",
            "leopold",
            frame 7,
            EyesOnTheExits "eyes-on-the-exits",
            BothEarsUp "both-ears-up",
            quiet faces
        ),
    ],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_reach_covers_every_face() {
        let base = portraits!("hedvig", Examining "examining", FlatStare "flat-stare", None)
            .with_quiet_faces(portraits!(quiet faces "hedvig"));
        let reached = base
            .with_reach(Face::With(AtEase), Reach::Left)
            .with_reach(Face::Thinking, Reach::Left)
            .with_reach(Face::DozedOff, Reach::Left)
            .with_reach(Face::With(Examining), Reach::Left)
            .with_reach(Face::With(Curious), Reach::Left);
        assert_eq!(reached.at_ease.reach, Reach::Left);
        assert_eq!(reached.thinking.reach, Reach::Left);
        assert_eq!(reached.dozed_off.reach, Reach::Left);
        let left = reached.others().filter(|(_, it)| it.reach == Reach::Left);
        let left: Vec<Expression> = left.map(|(face, _)| face).collect();
        assert_eq!(left, [Examining, Curious]);
    }
}
