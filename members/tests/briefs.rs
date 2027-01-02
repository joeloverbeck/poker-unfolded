//! Issue #99: a member's session gets "this member's own character brief with its voice direction,
//! speech samples and the parts marked as spoilers". These tests show no part of a brief when they
//! fail, because the owner has chosen not to read the spoilers. What follows from issue #149 is that
//! the brief comes in two parts, and that each session is told only of tonight's company. Issue #151
//! asks for that "in every lineup, whichever matters are drawn", so the tests go through them all.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use poker_members::{CLUB, Character, Matter};
use running_evening::{Expression, Introduction};

/// The most that a session may be given to read about its character.
const MOST_WORDS: usize = 2_500;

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

/// Everybody with everybody they can meet. Nobody shares a seat.
fn lineups() -> impl Iterator<Item = [&'static Character; 3]> {
    let [left, across, right] = CLUB.seats;
    assert!(CLUB.seats.iter().all(|seat| !seat.is_empty()));
    left.iter().flat_map(move |a| {
        across
            .iter()
            .flat_map(move |b| right.iter().map(move |c| [a, b, c]))
    })
}

/// Every two members who can meet, each once.
fn pairs() -> BTreeSet<[&'static str; 2]> {
    let of_two = lineups().flat_map(|[left, across, right]| {
        [
            [left.name, across.name],
            [across.name, right.name],
            [left.name, right.name],
        ]
    });
    of_two.collect()
}

/// Everybody who belongs to the club.
fn the_whole_club() -> impl Iterator<Item = &'static Character> {
    CLUB.seats.into_iter().flatten()
}

/// One of this member's files, as it was written.
fn file_of(member: &Character, name: &str) -> String {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(member.name.to_lowercase());
    fs::read_to_string(folder.join(name)).expect("one of their files")
}

/// Every way in which the matters of this lineup's three pairs can fall.
fn every_draw([left, across, right]: [&Character; 3]) -> Vec<Vec<Matter>> {
    let of = |one: &Character, other: &Character| match CLUB.past(one.name, other.name) {
        Some(past) => past.matters().into_iter().map(Some).collect(),
        None => vec![None],
    };
    let mut draws = Vec::new();
    let across_right = of(across, right);
    let right_left = of(right, left);
    for first in of(left, across) {
        for &second in &across_right {
            for &third in &right_left {
                draws.push([first, second, third].into_iter().flatten().collect());
            }
        }
    }
    draws
}

/// What one member's session is told on one evening.
struct Session {
    member: &'static Character,
    others: [&'static Character; 2],
    draw: Vec<Matter>,
}

impl Session {
    /// The part about tonight's company.
    fn company(&self) -> String {
        CLUB.company(self.member, &self.others, &self.draw)
    }

    /// Both parts of the brief.
    fn told(&self) -> String {
        format!("{}\n\n{}", self.member.brief().trim(), self.company())
    }

    /// Whose it is and beside whom, for a test that fails.
    fn who(&self) -> String {
        let [one, other] = self.others.map(|it| it.name);
        format!("{} beside {one} and {other}", self.member.name)
    }
}

/// The three sessions of every lineup with every draw.
fn every_session() -> impl Iterator<Item = Session> {
    lineups().flat_map(|lineup| {
        let [left, across, right] = lineup;
        let each = [
            (left, [across, right]),
            (across, [left, right]),
            (right, [left, across]),
        ];
        every_draw(lineup).into_iter().flat_map(move |draw| {
            each.map(|(member, others)| Session {
                member,
                others,
                draw: draw.clone(),
            })
        })
    })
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
        assert!(
            member
                .introduction
                .to_lowercase()
                .contains(&name.to_lowercase()),
            "{name}"
        );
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
            "belongs to strong cards",
            "Nobody is meant to win",
        ] {
            assert!(
                !brief.contains(rule),
                "{name}\u{2019}s own part has a rule of the club"
            );
        }
    }
}

/// Spec #275: whoever has the six quiet faces has a part about faces as well. It "stands in the
/// member's own part, which is the same whoever else comes", and "nothing in it touches the spoiler".
/// That the own part names nobody else is tested above. The spec's "about 90 words" is no upper limit:
/// no word worth keeping goes for it (the owner, in #284). What a session is told in all has one,
/// below. Far fewer words can't say all that the part is for.
#[test]
fn whoever_has_the_quiet_faces_is_told_what_their_faces_are_for() {
    for member in the_whole_club() {
        let (name, brief) = (member.name, member.brief());
        let quiet = member
            .portraits
            .others()
            .any(|(it, _)| it == Expression::Curious);
        let about: Vec<&str> = paragraphs(&brief)
            .filter(|it| it.starts_with("**Faces.** "))
            .collect();
        assert_eq!(about.len(), usize::from(quiet), "{name}");
        for part in about {
            let words = part.split_whitespace().count();
            assert!(words >= 75, "{name}: {words} words");
            assert!(!secret(member).contains(part), "{name}: in the spoiler");
        }
    }
}

/// Issue #150: "What sets each apart from the member who shares her seat stands in her brief for
/// whoever writes it, and goes to no session."
#[test]
fn what_sets_two_of_one_seat_apart_goes_to_no_session() {
    for (member, neighbours) in CLUB.seats.into_iter().flat_map(|seat| {
        seat.iter()
            .enumerate()
            .skip(1)
            .map(|(at, member)| (member, &seat[..at]))
    }) {
        let name = member.name;
        let file = file_of(member, "brief.md");
        let (_, apart) = file.split_once(FOR_WHOEVER_WRITES).expect("the part");
        assert!(
            neighbours.iter().any(|it| apart.contains(it.name)),
            "{name}"
        );
        for session in every_session().filter(|it| it.member.name == name) {
            let told = session.told();
            for line in apart.lines().skip(1).filter(|it| !it.is_empty()) {
                assert!(!told.contains(line), "{name} is told it");
            }
            assert!(!told.contains("whoever writes"), "{name}");
        }
    }
}

/// Issue #151: "In every lineup, whichever matters are drawn, each member has a sample for all 14
/// situations, and none that speaks to or about somebody absent." A test can only see names.
#[test]
fn every_situation_has_a_sample_in_every_lineup() {
    for session in every_session() {
        let (who, told) = (session.who(), session.told());
        let samples = samples(&told);
        let written = told.matches("\n> ").count();
        assert_eq!(samples.len(), written, "{who}: a line without its moment");
        for situation in SITUATIONS {
            let has = samples.iter().any(|it| it.situation.starts_with(situation));
            assert!(has, "{who} lacks: {situation}");
        }
        let [one, other] = session.others.map(|it| it.name);
        let anybody = ["the fourth member", "the table", "nobody in particular"];
        for it in &samples {
            let there = anybody.contains(&it.listener) || [one, other].contains(&it.listener);
            assert!(there, "{who}: a sample for somebody absent");
        }
        let there = [session.member.name, one, other];
        for absent in the_whole_club().filter(|it| !there.contains(&it.name)) {
            assert!(
                !told.contains(absent.name),
                "{who}, told of {}",
                absent.name
            );
        }
    }
}

/// Issue #151: "No two samples of a member to the same listener share a construction." A test can only
/// see how they begin. The rest was read.
#[test]
fn no_two_samples_to_one_listener_begin_alike() {
    for session in every_session() {
        let (who, told) = (session.who(), session.told());
        let mut begun = BTreeSet::new();
        for it in samples(&told) {
            let words: Vec<&str> = it.line.split_whitespace().take(2).collect();
            assert!(
                begun.insert((it.listener, words)),
                "{who}: two samples begin alike"
            );
        }
    }
}

/// Issue #150: "Only Petronella has exclamation marks."
#[test]
fn only_petronella_exclaims() {
    for session in every_session() {
        let (name, told) = (session.member.name, session.told());
        let exclaims = samples(&told).iter().any(|it| it.line.contains('!'));
        assert_eq!(exclaims, name == "Petronella", "{name}");
    }
}

/// Issue #150: "An introduction for each, at most 600 characters, in letters that the window's typeface has,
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
    for session in every_session() {
        let (name, draw, told) = (session.member.name, &session.draw, session.company());
        for other in session.others {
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
            let Some(past) = CLUB.past(name, of) else {
                assert!(between.next().is_none());
                assert!(
                    told.contains("Nothing is open between you."),
                    "{name}, of {of}"
                );
                continue;
            };
            let (matter, none) = (between.next().expect("one"), between.next());
            assert!(none.is_none());
            let [happened, theirs, others_own] =
                [matter.happened(), matter.to(name), matter.to(of)];
            assert_eq!(told.matches(happened).count(), 1, "{name}, of {of}");
            assert_eq!(told.matches(theirs).count(), 1, "{name}, of {of}");
            assert!(!told.contains(others_own), "{name}, of {of}");
            let settled = past.settled();
            let once = settled.is_none_or(|it| told.matches(it).count() == 1);
            assert!(once, "{name}: what is settled with {of}");
        }
        for matter in draw.iter().filter(|it| !it.between.contains(&name)) {
            assert!(
                !told.contains(matter.happened()),
                "{name}: another pair's matter"
            );
        }
        for client in ["Claude", "Codex", "GPT", "Anthropic", "OpenAI"] {
            assert!(!told.contains(client), "{name}: {client}");
        }
    }
}

/// Issue #205: acquaintance belongs to each pair. The club's one sentence is never news.
#[test]
fn each_is_told_how_long_they_have_known_each_other() {
    for member in the_whole_club() {
        let (name, known) = (member.name, member.known());
        assert!(known.contains(name) && known.ends_with('.'), "{name}");
        assert!(
            !known.contains(['\n', '!', '?']) && !known.contains(". "),
            "{name}"
        );
    }
    for session in every_session() {
        let (name, told) = (session.member.name, session.company());
        assert!(told.contains("Nobody tells it as news."), "{name}");
        assert!(
            told.contains("What is open between two of you can come up in a line or not at all."),
            "{name}"
        );
        assert!(!told.contains("known these members for years"), "{name}");
        for other in session.others {
            let of = other.name;
            let pair = CLUB.pair(name, of).expect("a pair who can meet");
            assert!(!pair.how_long.trim().is_empty(), "{name}, of {of}");
            let expected = format!("You have known {of} {}.", pair.how_long);
            assert_eq!(told.matches(&expected).count(), 1, "{name}, of {of}");
        }
    }
}

/// "A sample that retells a matter comes only with that matter." And whoever is told of one other
/// member hears nothing of a third.
#[test]
fn a_sample_comes_only_with_its_matter_and_its_company() {
    for session in every_session() {
        let (name, draw, told) = (session.member.name, &session.draw, session.company());
        for other in session.others {
            // What stands below the name of a matter comes when that one is drawn, and only then.
            let part = part_about(name, other.name);
            for waiting in part.split("\n### ").skip(1) {
                let (matter, below) = waiting.split_once('\n').expect("samples below it");
                let mut between = draw.iter().filter(|it| it.is_between(name, other.name));
                let drawn = between.any(|it| it.name == matter);
                assert_eq!(
                    told.contains(below.trim()),
                    drawn,
                    "{name}: sample for a matter"
                );
            }
        }
        // Whatever leans on the bill has one of these, wherever it stands.
        let leans = ["eleven pages", "twelve chips"];
        let leans = leans.iter().any(|it| told.contains(it));
        let theirs = |it: &Matter| it.name == "The bill" && it.between.contains(&name);
        assert_eq!(leans, draw.iter().any(theirs), "{name}");
        // As if only one of the two had come.
        let [one, other] = session.others;
        for (there, absent) in [(one, other), (other, one)] {
            let told = CLUB.company(session.member, &[there], draw);
            assert!(told.contains(there.name));
            let named = told.contains(absent.name);
            assert!(!named, "{name} without {}", absent.name);
        }
    }
}

/// Issue #278: "In no lineup does a session get more than 2,500 words about its character." The club's
/// rules and the introductions don't count.
#[test]
fn no_session_is_given_too_much_to_read() {
    let mut over = BTreeMap::new();
    for session in every_session() {
        let words = session.told().split_whitespace().count();
        if words > MOST_WORDS {
            let most = over.entry(session.who()).or_insert(words);
            *most = words.max(*most);
        }
    }
    assert!(over.is_empty(), "{over:?}");
}

/// Issues #151 and #205: only a shared past has matters. Every sample that waits for one waits
/// for a matter that can be drawn.
#[test]
fn each_shared_past_has_two_or_three_matters() {
    for [one, other] in pairs() {
        let pair = format!("{one} and {other}");
        let Some(past) = CLUB.past(one, other) else {
            for (member, about) in [(one, other), (other, one)] {
                assert!(!part_about(member, about).contains("\n### "), "{pair}");
            }
            continue;
        };
        let matters = past.matters();
        assert!((2..=3).contains(&matters.len()), "{pair}");
        let called: BTreeSet<_> = matters.iter().map(|it| it.name).collect();
        assert_eq!(
            called.len(),
            matters.len(),
            "{pair}: each has a name of its own"
        );
        let bill = called.contains("The bill");
        assert_eq!(bill, pair == "Lucian and Casimir", "{pair}");
        for third in the_whole_club().filter(|it| ![one, other].contains(&it.name)) {
            for matter in &matters {
                let words = [matter.happened(), matter.to(one), matter.to(other)];
                let named = words.iter().any(|it| it.contains(third.name));
                assert!(!named, "{pair}: a matter names {}", third.name);
            }
            let named = past.settled().is_some_and(|it| it.contains(third.name));
            assert!(!named, "{pair}: what is settled names {}", third.name);
        }
        for (member, about) in [(one, other), (other, one)] {
            let waits_for = part_about(member, about);
            for matter in waits_for.lines().filter_map(|it| it.strip_prefix("### ")) {
                assert!(
                    called.contains(matter),
                    "{pair}: sample for an unknown matter"
                );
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
    let whose = the_whole_club().find(|it| it.name == member);
    let file = file_of(whose.expect("a member"), "company.md");
    let mut parts = file.split("\n## ");
    let part = parts.find(|it| it.starts_with(&format!("{other}\n")));
    let part = part.unwrap_or_else(|| panic!("{member} has no part about {other}"));
    part.to_owned()
}
