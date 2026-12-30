//! Issues #96, #152, #180 and #213: each member has 17 painted faces as WebP images, 15 that they
//! choose among and two that the window sets. Members at a side seat bring a second "sincere"
//! picture looking toward the table (18 portraits each), while Hedvig across brings one (17),
//! making 89 portraits in all. Two portraits are wider than the 1200 × 1502 frame and state which
//! side their extra width reaches to.

use std::collections::BTreeSet;

use poker_members::{CLUB, Character, Portrait, Reach};
use running_evening::Expression::{self, *};

/// "At ease, amused, laughing, smug, sly, surprised, worried, annoyed, furious, sad, flustered,
/// bored and sincere, and two of their own."
#[test]
fn everybody_has_the_faces_that_all_have_and_two_of_their_own() {
    let club = [
        ("Lucian", [MortallyWounded, StruckByInspiration]),
        ("Petronella", [TakingAim, FarAway]),
        ("Hedvig", [Examining, FlatStare]),
        ("Casimir", [SalesmansRegret, LittleBow]),
        ("Caldra", [Coveting, Outbid]),
    ];
    assert_eq!(everybody().count(), club.len());
    for (member, (name, own)) in everybody().zip(club) {
        assert_eq!(member.name, name);
        let others = member.portraits.others.iter();
        let theirs: BTreeSet<Expression> = others.map(|(face, _)| *face).collect();
        let all = Expression::EVERYBODYS.into_iter().chain(own);
        assert_eq!(theirs, all.filter(|it| *it != AtEase).collect(), "{name}");
    }
}

/// 89 portraits in all: 18 for each of the four members at the sides (17 faces plus sincere toward
/// the table) and 17 for Hedvig across. Every picture is a valid WebP, and no picture stands for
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
    let all = everybody().flat_map(|member| {
        let theirs = &member.portraits;
        let others = theirs.others.iter().map(|(_, picture)| *picture);
        others
            .chain([theirs.at_ease, theirs.thinking, theirs.dozed_off])
            .chain(theirs.sincere_toward_table)
    });
    let images: Vec<_> = all.map(webp_image_data).collect();
    assert_eq!(images.len(), 89);
    assert_eq!(images.into_iter().collect::<BTreeSet<_>>().len(), 89);
}

/// Round 5 (`art/rounds/05-overhaul/README.md`), issue #180 and issue #213: every portrait is
/// 1502 px tall, 87 of them are 1200 × 1502, Petronella's worried is 1349 × 1502 keeping its left
/// edge (reaching right), and Hedvig's examining is 1502 × 1502 reaching left.
#[test]
fn every_portrait_has_the_painted_dimensions_and_wide_reach() {
    for member in everybody() {
        let theirs = &member.portraits;
        for (label, portrait) in [
            ("at_ease", theirs.at_ease),
            ("thinking", theirs.thinking),
            ("dozed_off", theirs.dozed_off),
        ] {
            assert_eq!(
                webp_size(portrait.bytes),
                (1200, 1502),
                "{} {label}",
                member.name
            );
        }
        if let Some(portrait) = theirs.sincere_toward_table {
            assert_eq!(
                webp_size(portrait.bytes),
                (1200, 1502),
                "{} sincere_toward_table",
                member.name
            );
        }
        for (face, portrait) in theirs.others {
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
                    assert_eq!(size, (1200, 1502), "{} {face:?}", member.name);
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
