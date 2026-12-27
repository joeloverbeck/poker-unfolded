//! Issue #99: a member's session gets "this member's own character brief with its voice direction,
//! speech samples and the parts marked as spoilers". These tests show no part of a brief when they
//! fail, because the owner has chosen not to read the spoilers.

use std::fs;
use std::path::Path;

use poker_members::AT_THE_FIRST_TABLE;

/// The fold of the file is gone, with the words in it for the member's company, and nothing else is.
#[test]
fn whoever_plays_a_member_gets_the_whole_brief_open() {
    for member in &AT_THE_FIRST_TABLE {
        let (name, brief) = (member.name, member.brief());
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(name.to_lowercase());
        let file = fs::read_to_string(file.join("brief.md")).expect("the brief");
        let mut of_the_fold = false;
        for line in file.lines() {
            of_the_fold |= line.starts_with("<summary>");
            let kept = !of_the_fold && !line.contains("details>");
            assert!(!kept || brief.contains(line), "{name} lacks a line");
            of_the_fold &= !line.contains("</summary>");
        }
        for mark in ["<details>", "<summary>", "</summary>", "</details>"] {
            assert!(!brief.contains(mark), "{name} still has a {mark}");
        }
        let headings = [
            "## What you keep to yourself",
            "## Voice direction",
            "## Speech samples",
        ];
        for heading in headings {
            assert!(brief.contains(heading), "{name} has no {heading}");
        }
        assert!(brief.contains(&format!("# {name}\n")));
        assert!(member.introduction.starts_with(name));
    }
}
