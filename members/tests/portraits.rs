//! Issue #96: each member has 17 faces, 15 that they choose among and two that the window sets.

use std::collections::BTreeSet;

use poker_members::{CASIMIR, HEDVIG, LUCIAN, Portraits};
use running_evening::Expression::{self, *};

/// "At ease, amused, laughing, smug, sly, surprised, worried, annoyed, furious, sad, flustered,
/// bored and sincere, and two of their own."
#[test]
fn everybody_has_the_faces_that_all_have_and_two_of_their_own() {
    let has = |member: &Portraits, own: [Expression; 2]| {
        let theirs: BTreeSet<_> = member.others.iter().map(|(face, _)| *face).collect();
        let others = Expression::EVERYBODYS.into_iter().chain(own);
        assert_eq!(theirs, others.filter(|face| *face != AtEase).collect());
    };
    has(&LUCIAN, [MortallyWounded, StruckByInspiration]);
    has(&HEDVIG, [Examining, FlatStare]);
    has(&CASIMIR, [SalesmansRegret, LittleBow]);
}

/// "17 remain": no picture stands for two faces, or for two members.
#[test]
fn every_face_has_a_picture_of_its_own() {
    let all = [LUCIAN, HEDVIG, CASIMIR].into_iter().flat_map(|member| {
        let others = member.others.into_iter().map(|(_, picture)| picture);
        others.chain([member.at_ease, member.thinking, member.dozed_off])
    });
    assert_eq!(all.collect::<BTreeSet<_>>().len(), 3 * 17);
}
