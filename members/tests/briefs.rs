//! Issue #99: a member's session gets "this member's own character brief with its voice direction,
//! speech samples and the parts marked as spoilers". These tests show no part of a brief when they
//! fail, because the owner has chosen not to read the spoilers. What follows from issue #149 is that
//! the brief comes in two parts, and that each session is told only of tonight's company.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use poker_members::{AT_THE_FIRST_TABLE, Character, Matter, TO_COME, past};
use running_evening::Introduction;

/// The most that a session may be given to read about its character: as many words as the longest
/// brief had before there were two parts.
const MOST_WORDS: usize = 2_061;

/// "Samples cover" these, in `docs/foundation/people.md`.
const SITUATIONS: [&str; 14] = [
    "Winning a pot that mattered",
    "Losing a pot that mattered",
    "Talking while hiding something",
    "Needling somebody",
    "Being needled",
    "Answering the fourth member's own words",
    "A story from life away from the table",
    "A callback to an earlier evening",
    "Money trouble",
    "Arriving",
    "Meeting a stranger",
    "Leaving",
    "The dull stretch of folding and waiting",
    "The shortest line that is still",
];

/// The heading of the part that is only for whoever writes a member.
const FOR_WHOEVER_WRITES: &str = "\n## For whoever writes ";

/// Everybody at the first table, each with the two others.
fn everybody() -> [(&'static Character, [&'static Character; 2]); 3] {
    let [lucian, hedvig, casimir] = &AT_THE_FIRST_TABLE;
    [
        (lucian, [hedvig, casimir]),
        (hedvig, [lucian, casimir]),
        (casimir, [lucian, hedvig]),
    ]
}

/// Everybody who belongs to the club, whether they come yet or not.
fn the_whole_club() -> impl Iterator<Item = &'static Character> {
    AT_THE_FIRST_TABLE.iter().chain(&TO_COME)
}

/// One of this member's files, as it was written.
fn file_of(member: &Character, name: &str) -> String {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(member.name.to_lowercase());
    fs::read_to_string(folder.join(name)).expect("one of their files")
}

/// What a member who is still to come can be told in every lineup: her own part, and the part about
/// Hedvig, who is always there.
fn told_in_every_lineup(member: &Character) -> String {
    let [_, hedvig, _] = &AT_THE_FIRST_TABLE;
    member.brief() + &member.company(&[hedvig], &[])
}

/// Every way in which the matters of the three pairs can fall.
fn every_draw() -> Vec<[Matter; 3]> {
    let of = |one, other| past(one, other).expect("the two have a past").matters();
    let mut draws = Vec::new();
    for first in of("Lucian", "Hedvig") {
        for second in of("Hedvig", "Casimir") {
            for third in of("Casimir", "Lucian") {
                draws.push([first, second, third]);
            }
        }
    }
    draws
}

/// What stands folded in this member's file.
fn secret(of: &Character) -> String {
    let brief = of.brief();
    let (_, secret) = brief
        .split_once("## What you keep to yourself")
        .expect("one");
    let (secret, _) = secret.split_once("\n## ").expect("more after it");
    secret.to_owned()
}

/// The paragraphs of these words that say something, each on its own.
fn paragraphs(words: &str) -> impl Iterator<Item = &str> {
    let paragraphs = words.split("\n\n").map(str::trim);
    paragraphs.filter(|it| !it.is_empty() && !it.starts_with('#'))
}

/// The fold of the file is gone, with the words in it for the member's company, and so is the part for
/// whoever writes the member. Nothing else is.
#[test]
fn whoever_plays_a_member_gets_their_own_part_open() {
    for member in the_whole_club() {
        let (name, brief) = (member.name, member.brief());
        let file = file_of(member, "brief.md");
        let (file, _) = file.split_once(FOR_WHOEVER_WRITES).unwrap_or((&file, ""));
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

/// "The own part names no other member, not even in the words that introduce a sample." And the
/// club's rules stand elsewhere, once.
#[test]
fn the_own_part_fits_whoever_else_comes() {
    for member in the_whole_club() {
        let (name, brief) = (member.name, member.brief());
        for other in the_whole_club().filter(|it| it.name != name) {
            let named = brief.contains(other.name);
            assert!(!named, "{name}\u{2019}s own part names {}", other.name);
        }
        for rule in [
            "never does at this table",
            "gives a hand away",
            "Nobody is meant to win",
        ] {
            assert!(
                !brief.contains(rule),
                "{name}\u{2019}s own part has a rule of the club"
            );
        }
    }
}

/// Issue #150: "What sets each apart from the member who shares her seat stands in her brief for
/// whoever writes it, and goes to no session."
#[test]
fn what_sets_two_of_one_seat_apart_goes_to_no_session() {
    let seats = [("Petronella", "Lucian"), ("Caldra", "Casimir")];
    for (member, (name, shares_with)) in TO_COME.iter().zip(seats) {
        assert_eq!(member.name, name);
        let file = file_of(member, "brief.md");
        let (_, apart) = file.split_once(FOR_WHOEVER_WRITES).expect("the part");
        assert!(apart.contains(shares_with), "{name}");
        let told = told_in_every_lineup(member);
        for line in apart.lines().skip(1).filter(|it| !it.is_empty()) {
            assert!(!told.contains(line), "{name} is told it");
        }
        assert!(!told.contains("whoever writes"), "{name}");
    }
}

/// Issue #150: "Samples for all 14 situations, each with its listener. They are said to the owner,
/// to the table, to nobody in particular or to Hedvig, so that they hold in every lineup." What they
/// are told stays within the most that a session may be given.
#[test]
fn the_two_to_come_have_every_situation_in_every_lineup() {
    let listeners = [
        "to the fourth member.",
        "to the table.",
        "to nobody in particular.",
        "to Hedvig.",
    ];
    for member in &TO_COME {
        let (name, told) = (member.name, told_in_every_lineup(member));
        for situation in SITUATIONS {
            let mut samples = told.split("\n**").filter(|it| it.starts_with(situation));
            let sample = samples.next();
            let sample = sample.unwrap_or_else(|| panic!("{name} lacks: {situation}"));
            assert!(samples.next().is_none(), "{name} has two: {situation}");
            let (_, said) = sample.split_once(",** ").expect("a listener");
            let known = listeners.iter().any(|it| said.starts_with(it));
            assert!(known, "{name}, to somebody else: {situation}");
            assert_eq!(sample.matches("\n> ").count(), 1, "{name}: {situation}");
        }
        let words = told.split_whitespace().count();
        assert!(words <= MOST_WORDS, "{name}: {words}");
    }
}

/// Issue #150: "Only Petronella has exclamation marks."
#[test]
fn only_petronella_exclaims() {
    let draws = every_draw();
    for member in the_whole_club() {
        let others: Vec<&Character> = AT_THE_FIRST_TABLE.iter().collect();
        let mut told = member.brief();
        for draw in &draws {
            told += &member.company(&others, draw);
        }
        let mut lines = told.lines().filter(|it| it.starts_with("> "));
        let exclaims = lines.any(|it| it.contains('!'));
        assert_eq!(exclaims, member.name == "Petronella", "{}", member.name);
    }
}

/// Issue #150: "An introduction for each, at most 600 characters, in letters that the window's
/// typeface has, naming no other member."
#[test]
fn the_introductions_of_the_two_to_come_can_be_shared() {
    for member in &TO_COME {
        let (name, words) = (member.name, member.introduction.trim());
        assert!(Introduction::new(name, words).is_ok(), "{name}");
        for other in the_whole_club().filter(|it| it.name != name) {
            assert!(!words.contains(other.name), "{name} names {}", other.name);
        }
    }
}

/// "What the whole club knows of them, tonight's matter from this member's side, how this member
/// talks with them, what sets the two voices apart, and the samples said to them." And "Nobody is
/// told what a matter is to the other one, what another member keeps from the table, which client
/// plays whom".
#[test]
fn each_is_told_of_the_two_others_from_their_own_side() {
    for draw in every_draw() {
        for (member, others) in everybody() {
            let name = member.name;
            let told = member.company(&others, &draw);
            for other in others {
                let of = other.name;
                assert!(told.contains(&format!("\n## {of}\n")), "{name}, of {of}");
                assert!(
                    told.contains(other.known()),
                    "{name}: what the club knows of {of}"
                );
                assert!(!told.contains(other.introduction.trim()), "{name}, of {of}");
                for kept in paragraphs(&secret(other)) {
                    assert!(!told.contains(kept), "{name} is told what {of} keeps");
                }
                let mut between = draw.iter().filter(|it| it.is_between(name, of));
                let (matter, none) = (between.next().expect("one"), between.next());
                assert!(none.is_none());
                let [happened, theirs, others_own] =
                    [matter.happened(), matter.to(name), matter.to(of)];
                assert_eq!(told.matches(happened).count(), 1, "{name}, {}", matter.name);
                assert_eq!(told.matches(theirs).count(), 1, "{name}, {}", matter.name);
                assert!(!told.contains(others_own), "{name}, {}", matter.name);
                let settled = past(name, of).expect("a past").settled();
                let once = settled.is_none_or(|it| told.matches(it).count() == 1);
                assert!(once, "{name}: what is settled with {of}");
            }
            for matter in draw.iter().filter(|it| !it.between.contains(&name)) {
                assert!(!told.contains(matter.happened()), "{name}, {}", matter.name);
            }
            for client in ["Claude", "Codex", "GPT", "Anthropic", "OpenAI"] {
                assert!(!told.contains(client), "{name}: {client}");
            }
        }
    }
}

/// "What the club knows of somebody is one sentence with their trouble, and it is told as something
/// old that everybody has heard."
#[test]
fn what_the_club_knows_is_one_old_sentence() {
    for member in the_whole_club() {
        let (name, known) = (member.name, member.known());
        assert!(known.contains(name) && known.ends_with('.'), "{name}");
        assert!(
            !known.contains(['\n', '!', '?']) && !known.contains(". "),
            "{name}"
        );
    }
    let draw = every_draw().remove(0);
    for (member, others) in everybody() {
        let name = member.name;
        let told = member.company(&others, &draw);
        assert!(told.contains("nobody tells one as news"), "{name}");
        let old = told.matches("Long known to the whole club.").count();
        assert_eq!(old, 2, "{name}");
    }
}

/// "A sample that retells a matter comes only with that matter. A sample that speaks to or about two
/// members comes only when both are there."
#[test]
fn a_sample_comes_only_with_its_matter_and_its_company() {
    for draw in every_draw() {
        for (member, others) in everybody() {
            let name = member.name;
            let told = member.company(&others, &draw);
            // Each of the samples that lean on the bill has one of these.
            let bill = ["eleven pages", "twelve chips", "your other pages"];
            let leans = bill.iter().any(|it| told.contains(it));
            let drawn = draw.iter().any(|it| it.name == "The bill");
            assert_eq!(leans, drawn && name != "Hedvig", "{name}");
            // As if only one of the two had come.
            for (there, absent) in [(others[0], others[1]), (others[1], others[0])] {
                let told = member.company(&[there], &draw);
                assert!(told.contains(there.name));
                assert!(
                    !told.contains(absent.name),
                    "{name} without {}",
                    absent.name
                );
            }
        }
    }
}

/// The samples for the situations cover all 14 but for the "known gap until the ticket for the pasts:
/// on an evening when the bill rests, Lucian or Casimir can lack a sample for one of the 14
/// situations." For Casimir it is three, because three of his samples retell the bill.
#[test]
fn every_situation_has_a_sample_unless_the_bill_rests() {
    for draw in every_draw() {
        let rests = !draw.iter().any(|it| it.name == "The bill");
        for (member, others) in everybody() {
            let all = member.brief() + &member.company(&others, &draw);
            let lacks = SITUATIONS
                .iter()
                .filter(|it| !all.contains(&format!("**{it}")));
            let lacks: Vec<&str> = lacks.copied().collect();
            let known: &[&str] = match (member.name, rests) {
                ("Lucian", true) => &["A callback to an earlier evening"],
                ("Casimir", true) => &[
                    "Needling somebody",
                    "Being needled",
                    "A callback to an earlier evening",
                ],
                _ => &[],
            };
            assert_eq!(lacks, known, "{}", member.name);
        }
    }
}

/// "Whatever is drawn, no session is given more than 2,061 words about its character. The club's
/// rules and the introductions don't count."
#[test]
fn no_session_is_given_more_to_read_than_the_longest_brief_had() {
    for draw in every_draw() {
        for (member, others) in everybody() {
            let words = |of: String| of.split_whitespace().count();
            let all = words(member.brief()) + words(member.company(&others, &draw));
            assert!(all <= MOST_WORDS, "{}: {all}", member.name);
        }
    }
}

/// "Each of the three pairs has two or three. The bill is one of those between Lucian and Casimir."
/// And every sample that waits for a matter waits for one that can be drawn.
#[test]
fn each_pair_has_two_or_three_matters() {
    for (member, others) in everybody() {
        for other in others {
            let pair = format!("{} and {}", member.name, other.name);
            let matters = past(member.name, other.name).expect("a past").matters();
            assert!((2..=3).contains(&matters.len()), "{pair}");
            let names: BTreeSet<_> = matters.iter().map(|it| it.name).collect();
            assert_eq!(
                names.len(),
                matters.len(),
                "{pair}: each has a name of its own"
            );
            let bill = names.contains("The bill");
            assert_eq!(
                bill,
                member.name != "Hedvig" && other.name != "Hedvig",
                "{pair}"
            );
            for matter in &matters {
                for third in &AT_THE_FIRST_TABLE {
                    let of = [matter.happened(), matter.to(member.name)];
                    let names_them = of.iter().any(|it| it.contains(third.name));
                    let is_theirs = matter.between.contains(&third.name);
                    assert!(is_theirs || !names_them, "{pair}: {}", matter.name);
                }
            }
            let file = file_of(member, "company.md");
            let part = file
                .split("\n## ")
                .find(|it| it.starts_with(&format!("{}\n", other.name)));
            let waits_for = part.expect("a part about them").lines();
            for matter in waits_for.filter_map(|it| it.strip_prefix("### ")) {
                assert!(names.contains(matter), "{pair}: {matter}");
            }
        }
    }
}
