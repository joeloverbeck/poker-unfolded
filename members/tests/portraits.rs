//! Issues #96, #152, #180, #213 and #278: each member has 23 painted faces as WebP images, 21 that
//! they choose among and two that the window sets. Members at a side seat bring a second "sincere"
//! picture looking toward the table (24 portraits each), while those across bring one (23). Whoever's
//! six quiet faces are not painted yet goes without them, and has six fewer of everything.
//! Two portraits are wider than their member's other faces and state which side their extra width
//! reaches to.

use std::collections::{BTreeMap, BTreeSet};

use poker_members::{CLUB, Character, Portrait, Reach};
use running_evening::Expression::{self, *};

/// "A faint smile, touched, downcast, daring, impressed, curious" of spec #275.
const QUIET: [Expression; 6] = [FaintSmile, Touched, Downcast, Daring, Impressed, Curious];

/// Whose six quiet faces are painted. The others follow one by one, in issues #284 and #285.
const HAVE_QUIET_FACES: [&str; 6] = [
    "Hedvig",
    "Casimir",
    "Lucian",
    "Petronella",
    "Caldra",
    "Leopold",
];

/// The quiet faces that this member has: all six or none.
fn quiet_faces(name: &str) -> &'static [Expression] {
    match HAVE_QUIET_FACES.contains(&name) {
        true => &QUIET,
        false => &[],
    }
}

/// "At ease, amused, laughing, smug, sly, surprised, worried, annoyed, furious, sad, flustered,
/// bored and sincere, and two of their own", and the six quiet ones once they are painted. "Nobody
/// else is offered a face that they have no picture of."
#[test]
fn everybody_has_the_faces_that_all_have_and_two_of_their_own() {
    let mut taken = BTreeMap::new();
    for member in everybody() {
        let name = member.name;
        let mut common = BTreeSet::from(Expression::EVERYBODYS);
        common.extend(quiet_faces(name));
        let mut faces = BTreeSet::from([AtEase]);
        faces.extend(member.portraits.others().map(|(face, _)| face));
        assert!(common.is_subset(&faces), "{name}");
        assert_eq!(faces.len(), common.len() + 2, "{name}");
        for &face in faces.difference(&common) {
            assert!(taken.insert(face, name).is_none(), "{name} shares {face:?}");
        }
    }

    // Keep the original assignments even if the club changes the order of its members.
    for (name, own) in [
        ("Lucian", [MortallyWounded, StruckByInspiration]),
        ("Petronella", [TakingAim, FarAway]),
        ("Hedvig", [Examining, FlatStare]),
        ("Casimir", [SalesmansRegret, LittleBow]),
        ("Caldra", [Coveting, Outbid]),
    ] {
        for face in own {
            assert_eq!(taken[&face], name, "{face:?}");
        }
    }
}

/// "Which faces can stand" of spec #275: ten of those that everybody has, the six quiet ones, and of
/// the sixteen that are somebody's own all but these five.
#[test]
fn a_face_that_needs_words_cannot_stand() {
    let common = [
        AtEase, Amused, Smug, Sly, Worried, Annoyed, Furious, Sad, Flustered, Bored,
    ];
    for (name, own) in [
        ("Lucian", &[][..]),
        ("Petronella", &[TakingAim, FarAway]),
        ("Gottlieb", &[LickingThePencil]),
        ("Gundula", &[OverTheRimOfHerMug]),
        ("Hedvig", &[Examining, FlatStare]),
        ("Casimir", &[SalesmansRegret]),
        ("Caldra", &[Coveting, Outbid]),
        ("Leopold", &[EyesOnTheExits, BothEarsUp]),
    ] {
        let mut members = everybody();
        let member = members.find(|it| it.name == name).expect("a member");
        let theirs = member.portraits.expressions();
        let stand: BTreeSet<Expression> = theirs.standing().collect();
        let quiet = quiet_faces(name);
        let expected = common.iter().chain(own).chain(quiet).copied().collect();
        assert_eq!(stand, expected, "{name}");
        assert_eq!(theirs.all().count(), 15 + quiet.len(), "{name}");
    }
}

/// Issue #206: "Each member keeps the same one of the eight frames from evening to evening." These are
/// the ones that they have on `art/rounds/06-wall/selected-wall.jpg`.
#[test]
fn everybody_keeps_their_own_frame() {
    let theirs: BTreeMap<_, _> = everybody().map(|it| (it.name, it.frame)).collect();
    for (name, frame) in [
        ("Lucian", 4),
        ("Petronella", 6),
        ("Hedvig", 5),
        ("Casimir", 1),
        ("Caldra", 3),
    ] {
        assert_eq!(theirs[name], frame, "{name}");
    }
}

/// 24 for each member at the sides (23 faces plus sincere toward the table) and 23 across, or six
/// fewer while the quiet ones are missing. Every picture is a valid WebP, and no picture stands for
/// two faces or two members.
#[test]
fn every_face_has_a_picture_of_its_own() {
    for member in CLUB.seats[0].iter().chain(CLUB.seats[2]) {
        assert!(
            member.portraits.sincere_toward_table.is_some(),
            "{} sits at a side seat and needs a sincere picture toward the table",
            member.name
        );
    }
    for member in CLUB.seats[1] {
        assert!(
            member.portraits.sincere_toward_table.is_none(),
            "{} sits across and needs only one sincere picture",
            member.name
        );
    }
    let mut images = BTreeSet::new();
    for member in everybody() {
        let (name, theirs) = (member.name, &member.portraits);
        let others = theirs.others().map(|(_, picture)| picture);
        let all: Vec<Portrait> = others
            .chain([theirs.at_ease, theirs.thinking, theirs.dozed_off])
            .chain(theirs.sincere_toward_table)
            .collect();
        let across = CLUB.seats[1].iter().any(|it| it.name == name);
        let usual = if across { 17 } else { 18 };
        assert_eq!(all.len(), usual + quiet_faces(name).len(), "{name}");
        for picture in all {
            let new = images.insert(webp_image_data(picture));
            assert!(new, "{name}: a repeated picture");
        }
    }
}

/// Round 5 (`art/rounds/05-overhaul/README.md`), issue #180 and issue #213: every portrait is
/// 1502 px tall, and as wide as its member's face at ease. That is 1200 px, and more for shoulders as
/// broad as Gottlieb's (issue #226). Petronella's worried is 1349 × 1502 keeping its left edge
/// (reaching right), and Hedvig's examining is 1502 × 1502 reaching left.
#[test]
fn every_portrait_has_the_painted_dimensions_and_wide_reach() {
    for member in everybody() {
        let theirs = &member.portraits;
        let name = member.name;
        let usual = webp_size(theirs.at_ease.bytes);
        assert!(usual.0 >= 1200 && usual.1 == 1502, "{name}: {usual:?}");
        for (label, portrait) in [
            ("thinking", theirs.thinking),
            ("dozed_off", theirs.dozed_off),
        ] {
            assert_eq!(webp_size(portrait.bytes), usual, "{} {label}", member.name);
        }
        if let Some(portrait) = theirs.sincere_toward_table {
            assert_eq!(
                webp_size(portrait.bytes),
                usual,
                "{} sincere_toward_table",
                member.name
            );
        }
        for (face, portrait) in theirs.others() {
            let size = webp_size(portrait.bytes);
            match (member.name, face) {
                ("Petronella", Worried) => {
                    assert_eq!(size, (1349, 1502), "Petronella worried");
                    assert_eq!(
                        portrait.reach,
                        Reach::Right,
                        "Petronella worried keeps left"
                    );
                }
                ("Hedvig", Examining) => {
                    assert_eq!(size, (1502, 1502), "Hedvig examining");
                    assert_eq!(portrait.reach, Reach::Left, "Hedvig examining reaches left");
                }
                _ => {
                    assert_eq!(size, usual, "{name} {face:?}");
                }
            }
        }
    }
}

/// The image chunks of a WebP RIFF container (`VP8 `, `VP8L`, `ALPH`), proving it is a valid WebP
/// without metadata noise.
fn webp_image_data(portrait: Portrait) -> Vec<u8> {
    let webp = portrait.bytes;
    assert!(
        webp.len() >= 12 && &webp[..4] == b"RIFF" && &webp[8..12] == b"WEBP",
        "not a WebP picture"
    );
    let mut rest = &webp[12..];
    let mut shown = Vec::new();
    while rest.len() >= 8 {
        let kind = &rest[..4];
        let length = u32::from_le_bytes(rest[4..8].try_into().unwrap()) as usize;
        let payload = &rest[8..8 + length];
        if matches!(kind, b"VP8 " | b"VP8L" | b"ALPH") {
            shown.extend_from_slice(kind);
            shown.extend_from_slice(payload);
        }
        let padded = length + (length & 1);
        rest = &rest[8 + padded..];
    }
    assert!(!shown.is_empty(), "WebP has no image chunks");
    shown
}

/// Canvas width and height parsed from the WebP RIFF header (`VP8X`, `VP8L`, or `VP8 `).
fn webp_size(webp: &[u8]) -> (u32, u32) {
    assert!(webp.len() >= 30 && &webp[..4] == b"RIFF" && &webp[8..12] == b"WEBP");
    match &webp[12..16] {
        b"VP8X" => {
            let w = 1 + u32::from_le_bytes([webp[24], webp[25], webp[26], 0]);
            let h = 1 + u32::from_le_bytes([webp[27], webp[28], webp[29], 0]);
            (w, h)
        }
        b"VP8L" => {
            let bits = u32::from_le_bytes(webp[21..25].try_into().unwrap());
            let w = (bits & 0x3fff) + 1;
            let h = ((bits >> 14) & 0x3fff) + 1;
            (w, h)
        }
        b"VP8 " => {
            let w = u16::from_le_bytes(webp[26..28].try_into().unwrap()) & 0x3fff;
            let h = u16::from_le_bytes(webp[28..30].try_into().unwrap()) & 0x3fff;
            (u32::from(w), u32::from(h))
        }
        other => panic!("unexpected WebP chunk {other:?}"),
    }
}

fn everybody() -> impl Iterator<Item = &'static Character> {
    CLUB.seats.into_iter().flatten()
}
