//! Issue #99: a member's session gets "this member's own character brief with its voice direction,
//! speech samples and the parts marked as spoilers". These tests show no part of a brief when they
//! fail, because the owner has chosen not to read the spoilers. What follows from issue #149 is that
//! the brief comes in two parts, and that each session is told only of tonight's company. Issue #151
//! asks for that "in every lineup, whichever matters are drawn", so the tests go through them all.

use std::collections::{BTreeMap, BTreeSet};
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

/// The four lineups: Lucian or Petronella, Hedvig, and Casimir or Caldra. Those who share a seat
/// never meet.
fn lineups() -> [[&'static Character; 3]; 4] {
    let [lucian, hedvig, casimir] = &AT_THE_FIRST_TABLE;
    let [petronella, caldra] = &TO_COME;
    [
        [lucian, hedvig, casimir],
        [lucian, hedvig, caldra],
        [petronella, hedvig, casimir],
        [petronella, hedvig, caldra],
    ]
}

/// The members of a lineup, each with the two others.
fn each_of(lineup: [&'static Character; 3]) -> [(&'static Character, [&'static Character; 2]); 3] {
    let [left, across, right] = lineup;
    [
        (left, [across, right]),
        (across, [left, right]),
        (right, [left, across]),
    ]
}

/// The members of a lineup by name, for a test that fails.
fn names(lineup: [&Character; 3]) -> String {
    lineup.map(|it| it.name).join(", ")
}

/// Every two members who can meet, each once.
fn pairs() -> BTreeSet<[&'static str; 2]> {
    let of_two = lineups().into_iter().flat_map(|[left, across, right]| {
        [
            [left.name, across.name],
            [across.name, right.name],
            [left.name, right.name],
        ]
    });
    of_two.collect()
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

/// Every way in which the matters of this lineup's three pairs can fall.
fn every_draw([left, across, right]: [&Character; 3]) -> Vec<[Matter; 3]> {
    let of = |one: &Character, other: &Character| {
        let past = past(one.name, other.name);
        let past = past.unwrap_or_else(|| panic!("{} and {} have no past", one.name, other.name));
        past.matters()
    };
    let mut draws = Vec::new();
    for first in of(left, across) {
        for second in of(across, right) {
            for third in of(right, left) {
                draws.push([first, second, third]);
            }
        }
    }
    draws
}

/// Every lineup with every draw.
fn every_evening() -> impl Iterator<Item = ([&'static Character; 3], [Matter; 3])> {
    let each = lineups().into_iter();
    each.flat_map(|lineup| every_draw(lineup).into_iter().map(move |it| (lineup, it)))
}

/// A speech sample, as a session is told of it.
struct Sample<'a> {
    situation: &'a str,
    listener: &'a str,
    line: &'a str,
}

/// The samples among these words, in their order.
fn samples(told: &str) -> Vec<Sample<'_>> {
    let blocks: Vec<&str> = told.split("\n\n").collect();
    let lines = blocks.windows(2).filter_map(|it| {
        let line = it[1].trim().strip_prefix("> ")?;
        let (situation, said) = it[0].trim().strip_prefix("**")?.split_once(",** to ")?;
        let (listener, _) = said.split_once('.')?;
        Some(Sample {
            situation,
            listener,
            line,
        })
    });
    lines.collect()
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
        for (lineup, draw) in every_evening() {
            for (_, others) in each_of(lineup).iter().filter(|(it, _)| it.name == name) {
                let told = member.brief() + &member.company(others, &draw);
                for line in apart.lines().skip(1).filter(|it| !it.is_empty()) {
                    assert!(!told.contains(line), "{name} is told it");
                }
                assert!(!told.contains("whoever writes"), "{name}");
            }
        }
    }
}

/// Issue #151: "In every lineup, whichever matters are drawn, each member has a sample for all 14
/// situations, and none that speaks to or about somebody absent."
#[test]
fn every_situation_has_a_sample_in_every_lineup() {
    for (lineup, draw) in every_evening() {
        let tonight = names(lineup);
        for (member, others) in each_of(lineup) {
            let name = member.name;
            let told = member.brief() + &member.company(&others, &draw);
            let samples = samples(&told);
            let written = told.matches("\n> ").count();
            assert_eq!(samples.len(), written, "{name}: a line without its moment");
            for situation in SITUATIONS {
                let has = samples.iter().any(|it| it.situation.starts_with(situation));
                assert!(has, "{name} among {tonight} lacks: {situation}");
            }
            for it in &samples {
                let known = [
                    "the fourth member",
                    "the table",
                    "nobody in particular",
                    others[0].name,
                    others[1].name,
                ];
                let (listener, situation) = (it.listener, it.situation);
                assert!(
                    known.contains(&listener),
                    "{name}: {situation}, to {listener}"
                );
            }
            for absent in the_whole_club().filter(|it| lineup.iter().all(|of| of.name != it.name)) {
                let named = told.contains(absent.name);
                assert!(!named, "{name} is told of {}", absent.name);
            }
        }
    }
}

/// Issue #151: "No two samples of a member to the same listener share a construction." A test can only
/// see how they begin. The rest was read.
#[test]
fn no_two_samples_to_one_listener_begin_alike() {
    for (lineup, draw) in every_evening() {
        for (member, others) in each_of(lineup) {
            let told = member.brief() + &member.company(&others, &draw);
            let mut begun = BTreeMap::new();
            for it in samples(&told) {
                let words = it.line.split_whitespace().take(2).collect::<Vec<_>>();
                let first = begun.insert((it.listener.to_owned(), words), it.situation.to_owned());
                assert!(
                    first.is_none(),
                    "{}, to {}: {} and {}",
                    member.name,
                    it.listener,
                    first.unwrap_or_default(),
                    it.situation
                );
            }
        }
    }
}

/// Issue #150: "Only Petronella has exclamation marks."
#[test]
fn only_petronella_exclaims() {
    for (lineup, draw) in every_evening() {
        for (member, others) in each_of(lineup) {
            let told = member.brief() + &member.company(&others, &draw);
            let exclaims = samples(&told).iter().any(|it| it.line.contains('!'));
            assert_eq!(exclaims, member.name == "Petronella", "{}", member.name);
        }
    }
}

/// "An introduction for each, at most 600 characters, in letters that the window's typeface has,
/// naming no other member." So each fits every lineup.
#[test]
fn every_introduction_can_be_shared_in_every_lineup() {
    for member in the_whole_club() {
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
    for (lineup, draw) in every_evening() {
        for (member, others) in each_of(lineup) {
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
    for (lineup, draw) in every_evening() {
        for (member, others) in each_of(lineup) {
            let name = member.name;
            let told = member.company(&others, &draw);
            assert!(told.contains("nobody tells one as news"), "{name}");
            let old = told.matches("Long known to the whole club.").count();
            assert_eq!(old, 2, "{name}");
        }
    }
}

/// "A sample that retells a matter comes only with that matter." And whoever is told of one other
/// member hears nothing of a third.
#[test]
fn a_sample_comes_only_with_its_matter_and_its_company() {
    for (lineup, draw) in every_evening() {
        for (member, others) in each_of(lineup) {
            let name = member.name;
            let told = member.company(&others, &draw);
            // Whatever leans on the bill has one of these.
            let bill = ["eleven pages", "twelve chips", "your other pages"];
            let leans = bill.iter().any(|it| told.contains(it));
            let theirs = |it: &Matter| it.name == "The bill" && it.between.contains(&name);
            assert_eq!(leans, draw.iter().any(theirs), "{name}");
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

/// Issue #151: "In no lineup is a session given more than 2,061 words about its character." The club's
/// rules and the introductions don't count.
#[test]
fn no_session_is_given_more_to_read_than_the_longest_brief_had() {
    let mut most: BTreeMap<(&str, String), usize> = BTreeMap::new();
    for (lineup, draw) in every_evening() {
        for (member, others) in each_of(lineup) {
            let words = |of: String| of.split_whitespace().count();
            let all = words(member.brief()) + words(member.company(&others, &draw));
            let so_far = most.entry((member.name, names(lineup))).or_default();
            *so_far = all.max(*so_far);
        }
    }
    let over: Vec<_> = most.iter().filter(|(_, it)| **it > MOST_WORDS).collect();
    assert!(over.is_empty(), "{over:?}");
}

/// Issue #151: "Each of the eight pairs that can meet has two or three matters", and "None names a
/// member who may be absent." Every sample that waits for a matter waits for one that can be drawn.
#[test]
fn each_pair_has_two_or_three_matters() {
    assert_eq!(pairs().len(), 8);
    for [one, other] in pairs() {
        let pair = format!("{one} and {other}");
        let past = past(one, other).unwrap_or_else(|| panic!("{pair} have no past"));
        let matters = past.matters();
        assert!((2..=3).contains(&matters.len()), "{pair}");
        let names: BTreeSet<_> = matters.iter().map(|it| it.name).collect();
        assert_eq!(
            names.len(),
            matters.len(),
            "{pair}: each has a name of its own"
        );
        let bill = names.contains("The bill");
        assert_eq!(bill, pair == "Lucian and Casimir", "{pair}");
        for third in the_whole_club().filter(|it| ![one, other].contains(&it.name)) {
            for matter in &matters {
                let words = [matter.happened(), matter.to(one), matter.to(other)];
                let named = words.iter().any(|it| it.contains(third.name));
                assert!(!named, "{pair}: {} names {}", matter.name, third.name);
            }
            let named = past.settled().is_some_and(|it| it.contains(third.name));
            assert!(!named, "{pair}: what is settled names {}", third.name);
        }
        for (member, about) in [(one, other), (other, one)] {
            let waits_for = part_about(member, about);
            for matter in waits_for.lines().filter_map(|it| it.strip_prefix("### ")) {
                assert!(names.contains(matter), "{pair}: {matter}");
            }
        }
    }
}

/// Issue #151: "Each pair also has how each talks with the other and what sets the two voices apart,
/// from both sides." And everybody has a sample for whoever comes.
#[test]
fn each_of_a_pair_knows_how_to_talk_with_the_other() {
    for [one, other] in pairs() {
        for (member, about) in [(one, other), (other, one)] {
            let part = part_about(member, about);
            for has in ["\n- **With ", "\n- **The two voices.** ", "\n> "] {
                assert!(part.contains(has), "{member}, of {about}: {}", has.trim());
            }
        }
    }
}

/// The part about one other member in the file of this one.
fn part_about(member: &str, other: &str) -> String {
    let member = the_whole_club().find(|it| it.name == member);
    let file = file_of(member.expect("a member"), "company.md");
    let mut parts = file.split("\n## ");
    let part = parts.find(|it| it.starts_with(&format!("{other}\n")));
    part.unwrap_or_default().to_owned()
}
