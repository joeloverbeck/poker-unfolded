//! Issues #96 and #152: each member has 17 faces, 15 that they choose among and two that the
//! window sets.

use std::collections::BTreeSet;

use poker_members::{AT_THE_FIRST_TABLE, Character, TO_COME};
use running_evening::Expression::{self, *};

/// "At ease, amused, laughing, smug, sly, surprised, worried, annoyed, furious, sad, flustered,
/// bored and sincere, and two of their own."
#[test]
fn everybody_has_the_faces_that_all_have_and_two_of_their_own() {
    let club = [
        ("Lucian", [MortallyWounded, StruckByInspiration]),
        ("Hedvig", [Examining, FlatStare]),
        ("Casimir", [SalesmansRegret, LittleBow]),
        ("Petronella", [TakingAim, FarAway]),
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

/// "17 remain": no picture stands for two faces, or for two members.
#[test]
fn every_face_has_a_picture_of_its_own() {
    let all = everybody().flat_map(|member| {
        let theirs = &member.portraits;
        let others = theirs.others.iter().map(|(_, picture)| *picture);
        others.chain([theirs.at_ease, theirs.thinking, theirs.dozed_off])
    });
    assert_eq!(all.map(drawing).collect::<BTreeSet<_>>().len(), 5 * 17);
}

/// What a PNG shows, without the name and the date that it carries.
fn drawing(png: &[u8]) -> Vec<u8> {
    let mut rest = &png[8..];
    let mut shown = Vec::new();
    while let Some((length, after)) = rest.split_first_chunk() {
        let (kind, after) = after.split_at(4);
        let (data, after) = after.split_at(u32::from_be_bytes(*length) as usize);
        if kind == b"IDAT" {
            shown.extend_from_slice(data);
        }
        rest = &after[4..];
    }
    assert!(!shown.is_empty());
    shown
}

fn everybody() -> impl Iterator<Item = &'static Character> {
    AT_THE_FIRST_TABLE.iter().chain(&TO_COME)
}
