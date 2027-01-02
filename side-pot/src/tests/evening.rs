//! The evening after the owner has sat down, in every lineup.

use super::*;

/// Issue #205: two old friends and a newcomer. Everybody knows everybody, but only one pair
/// has a past. The portraits are borrowed for this undrawn evening.
#[test]
fn knowing_somebody_without_a_shared_past() {
    use poker_members::Pair;

    const HISTORY: &str = "# Ida and Mo\n\
        ## The rent\nThe rent is due.\n**To Ida:** She can pay.\n**To Mo:** He cannot.\n\
        ## The trip\nThe ferry is late.\n**To Ida:** She can wait.\n**To Mo:** He is in a hurry.";
    static MEMBERS: Club = Club {
        seats: [
            &[Character::new(
                "Ida",
                "Ida wears a hat.",
                "Ida sings.",
                "You are Ida.",
                "\n## Mo\nShe trusts him.\n## Bea\nShe likes her laugh.",
                CLUB.seats[0][0].portraits,
                1,
            )],
            &[Character::new(
                "Mo",
                "Mo wears blue.",
                "Mo paints.",
                "You are Mo.",
                "\n## Ida\nHe owes her.\n## Bea\nHe likes her jokes.",
                CLUB.seats[1][0].portraits,
                2,
            )],
            &[Character::new(
                "Bea",
                "Bea has a scarf.",
                "Bea writes.",
                "You are Bea.",
                "\n## Mo\nShe teases him.\n## Ida\nShe admires her.",
                CLUB.seats[2][0].portraits,
                3,
            )],
        ],
        pairs: &[
            Pair::new(["Ida", "Mo"], "for years", Some(HISTORY)),
            Pair::new(["Ida", "Bea"], "since this winter", None),
            Pair::new(["Mo", "Bea"], "for a week", None),
        ],
    };

    let club = a_club();
    let mut owner = opens_with(an_evening(&club, 1), MEMBERS);
    owner.sits_down();
    owner.plays_until(|owner| owner.says("Hand 2"));
    let note = owner.note().expect("a note");
    let mut lines = note.lines();
    assert!(matches!(
        lines.next(),
        Some("Ida and Mo: The rent" | "Ida and Mo: The trip")
    ));
    assert_eq!(lines.next(), Some("Last evening: Ida, Mo and Bea"));
    assert!(lines.next().is_none());
    for (name, other, how_long, manner) in [
        ("Ida", "Bea", "since this winter", "She likes her laugh."),
        ("Bea", "Ida", "since this winter", "She admires her."),
        ("Mo", "Bea", "for a week", "He likes her jokes."),
        ("Bea", "Mo", "for a week", "She teases him."),
    ] {
        let questions = owner.clients.told(&window_of(name));
        let first = &questions[0];
        let heading = format!("## {other}\n");
        let (_, about) = first.split_once(&heading).expect("the other member");
        let about = about.split("\n## ").next().unwrap();
        assert!(about.contains(&format!("You have known {other} {how_long}.")));
        assert!(about.contains(manner));
        assert!(about.contains("Nothing is open between you."));
        assert!(!about.contains("Long known"));
        let old_friend = name != "Bea";
        assert_eq!(first.contains("for years"), old_friend);
        assert_eq!(
            first.matches("**Open between them.**").count(),
            usize::from(old_friend)
        );
    }
}

/// The evening of an owner who has seen a hand to its end, so that everybody has been asked something.
fn after_a_hand(names: Names) -> Owner {
    let mut owner = opens_for(names);
    owner.sits_down();
    owner.plays_until(|owner| owner.says("Hand 2"));
    owner
}

/// The owner plays two hands and leaves after the third. Everybody is themselves, on the same client
/// from the first question to the last. "The record says who sat where and who played them."
#[test]
fn the_owner_plays_an_evening_with_any_lineup() {
    let mut rules = BTreeSet::new();
    for &names in LINEUPS.iter() {
        let mut owner = opens_for(names);
        owner.sits_down();
        owner.plays_until(|owner| owner.says("Hand 3"));
        let [left, across, right] = names;
        let who_plays = format!("Claude plays {left} and {right}, and GPT plays {across}");
        owner.says_each(&[&who_plays, left, across, right]);
        let started = owner.started();
        assert_eq!(started.len(), 3, "a member keeps their client all evening");
        for (name, client) in names.into_iter().zip(["claude", "codex", "claude"]) {
            let window = window_of(name);
            let launch = started.iter().find(|it| it.window == window);
            let launch = launch.expect("their own client");
            assert_eq!(launch.client().name(), client);
            // Without the words themselves, which would show the spoilers.
            for member in everybody() {
                let has = launch.instructions.contains(member.brief().trim());
                assert_eq!(
                    has,
                    member.name == name,
                    "{name}: the brief of {}",
                    member.name
                );
            }
            let (before, _) = launch.instructions.split_once("# Your brief").expect("it");
            let story = format!(
                "You are {name}, a member of The Side Pot, once a club for adventurers, now a \
                 private poker club for everybody else in the story. "
            );
            let told = before.strip_prefix(&story);
            rules.insert(told.expect("the club's story first").to_owned());
            let own: &[&str] = match name {
                "Petronella" => &["taking aim", "far away"],
                "Caldra" => &["coveting", "outbid"],
                _ => &[],
            };
            let can = |face: &&&str| launch.faces.iter().any(|it| it == **face);
            let stands = |face: &&&str| launch.standing_faces.iter().any(|it| it == **face);
            // The window sets two more, thinking and dozed off. Issue #278: "Nobody else is offered a
            // face that they have no picture of."
            let quiet = quiet_faces(name);
            assert_eq!(launch.faces.len(), 15 + quiet.len(), "{name}");
            let offered = QUIET_FACES.iter().filter(can).count();
            let can_last = QUIET_FACES.iter().filter(stands).count();
            assert_eq!([offered, can_last], [quiet.len(); 2], "{name}");
            // Both of hers can stand, for Petronella as for Caldra.
            assert_eq!(own.iter().filter(stands).count(), own.len(), "{name}");
            assert_eq!(own.iter().filter(can).count(), own.len(), "{name}");
            assert!(!owner.clients.told(&window).is_empty());
        }
        // In the middle of a hand this means after it.
        owner.window.click("leave");
        owner.plays_until(|owner| owner.says("Everyone\u{2019}s totals"));
        // That is written on the button which goes on from the end of the hand.
        owner.window.click("continue");
        let windows = started.iter().map(|it| it.window.clone());
        let windows: BTreeSet<String> = windows.collect();
        while owner.clients.seen.lock().unwrap().closed != windows {
            owner.rung.recv_timeout(NEVER).expect("the clients close");
        }
        let [to_read, full] = owner.record();
        for played in [
            format!("Seat B: {left}. Played by Claude Opus 5.6, in Claude Code.\n"),
            format!("Seat C: {across}. Played by GPT-6.2 Sol, in Codex.\n"),
            format!("Seat D: {right}. Played by Claude Opus 5.6, in Claude Code.\n"),
        ] {
            assert!(to_read.contains(&played), "{played}");
        }
        for absent in everybody().filter(|it| !names.contains(&it.name)) {
            assert!(!to_read.contains(absent.name), "{}", absent.name);
        }
        let sent = format!("You are {left}, a member of The Side Pot");
        assert!(full.contains(&sent) && !to_read.contains(&sent));
        // "The full record of an evening holds what each session was sent, the second part included. The
        // record to read holds none of it."
        for matter in owner.matters(names) {
            for of in matter.between {
                for words in [matter.happened(), matter.to(of)] {
                    assert!(full.contains(words), "{matter:?}");
                    assert!(!to_read.contains(words), "{matter:?}");
                }
            }
        }
    }
    // Issue #177: the room "is the same for everybody", in every lineup.
    let rules = Vec::from_iter(rules);
    let [rules] = &rules[..] else {
        panic!("everybody should be told the same rules");
    };
    assert!(rules.contains("The club plays upstairs in an old town house, always at night."));
    assert!(rules.contains("All of you know this room well, so nobody explains it."));
}

/// "In each of the lineups, nothing that a session is sent names a member who isn't there, both
/// of a pair are told the same matter, and nobody is told what another keeps from the table", or
/// "which client plays whom". They are told all that right after the introductions, and once.
#[test]
fn each_is_told_of_whoever_is_there_and_of_nobody_else() {
    for &names in LINEUPS.iter() {
        let owner = after_a_hand(names);
        let matters = owner.matters(names);
        for name in names {
            let sent = owner.sent_to(name);
            let hears = |words: &str| sent.iter().any(|it| it.contains(words));
            for absent in everybody().filter(|it| !names.contains(&it.name)) {
                assert!(!hears(absent.name), "{name} is told of {}", absent.name);
            }
            for client in ["Claude", "Codex", "GPT", "Anthropic", "OpenAI"] {
                assert!(!hears(client), "{name}: {client}");
            }
            for other in everybody().filter(|it| it.name != name) {
                let brief = other.brief();
                let (_, kept) = brief
                    .split_once("## What you keep to yourself")
                    .expect("it");
                let (kept, _) = kept.split_once("\n## ").expect("another part");
                let kept = kept.split("\n\n").map(str::trim);
                for kept in kept.filter(|it| !it.is_empty()) {
                    assert!(!hears(kept), "{name} hears what {} keeps", other.name);
                }
            }

            let told = owner.clients.told(&window_of(name));
            let (first, later) = told.split_first().expect("a question");
            let at = |words: &str| {
                let found = first.find(words);
                found.unwrap_or_else(|| panic!("{name} lacks it"))
            };
            let introduced = names.map(|it| at(member_called(it).introduction.trim()));
            assert!(
                introduced.into_iter().max() < Some(at("THE REST OF YOUR BRIEF")),
                "{name}"
            );
            for other in names.into_iter().filter(|it| *it != name) {
                at(member_called(other).known());
                let pair = CLUB.pair(name, other).expect("they can meet");
                at(&format!("You have known {other} {}.", pair.how_long));
            }
            for matter in &matters {
                let hears = |words: &str| first.contains(words);
                let theirs = matter.between.contains(&name);
                assert_eq!(hears(matter.happened()), theirs, "{name}: {matter:?}");
                for of in matter.between {
                    assert_eq!(hears(matter.to(of)), of == name, "{name}: {matter:?}");
                }
                let again = later.iter().any(|it| it.contains(matter.happened()));
                assert!(!again, "{name} is told once: {matter:?}");
            }
        }
    }
}

/// "The same evening with other concealed cards sends every other session the same words, with the two
/// new members too." Here everybody folds before a card is turned up, so another deck changes the
/// concealed cards and nothing else. A session may tell the decks apart by its own cards alone.
#[test]
fn other_concealed_cards_change_only_the_line_with_ones_own() {
    let names = ["Petronella", "Hedvig", "Caldra"];
    let sent = |decks: u64| {
        let club = a_club();
        let mut owner = opens(Opening {
            decks,
            late: BTreeSet::from([Seat::B, Seat::C, Seat::D]),
            ..an_evening(&club, chance_of(&club, names))
        });
        owner.clients.play(stand_ins::folds);
        owner.window.fill("your name", "Robin");
        owner.window.click("sit down");
        // One after another, so that the evenings do not differ by who was quicker to the table.
        for late in [Seat::B, Seat::C, Seat::D] {
            owner.comes(late);
            while owner.is_awaiting() {
                owner.waits();
            }
        }
        owner.plays_with(&["fold"], |owner| owner.says("Hand 4"));
        names.map(|name| {
            let mut sent = owner.sent_to(name);
            // Nobody knows how far the hand on show has come.
            let live = sent.iter().position(|it| it.contains("\nHand 4"));
            sent.truncate(live.unwrap_or(sent.len()));
            assert!(!sent.iter().any(|it| it.contains("On the board")), "{name}");
            sent
        })
    };
    for ((name, one), other) in names.into_iter().zip(sent(100)).zip(sent(200)) {
        assert!(one.len() > 4, "{name}: {}", one.len());
        assert_eq!(one.len(), other.len(), "{name}");
        let mut own = 0;
        for (one, other) in one.iter().zip(&other) {
            assert_eq!(one.lines().count(), other.lines().count(), "{name}");
            for (one, other) in one.lines().zip(other.lines()).filter(|(a, b)| a != b) {
                let both = [one, other].iter().all(|it| it.starts_with("Your cards"));
                assert!(both, "{name} can tell the decks apart otherwise");
                own += 1;
            }
        }
        assert!(own > 0, "{name} was dealt other cards");
    }
}

/// Each of the two new members "is handled like the others when she comes late". The owner has sat
/// down, and the first hand waits for both.
#[test]
fn a_new_member_who_is_late_takes_her_seat_at_the_table() {
    let club = a_club();
    let names = ["Petronella", "Hedvig", "Caldra"];
    let mut owner = opens(Opening {
        late: BTreeSet::from([Seat::B, Seat::D]),
        ..an_evening(&club, chance_of(&club, names))
    });
    owner.waits_until_it_says("One is here, two are on the way");
    owner.window.fill("your name", "Robin");
    owner.says_each(&["the first hand waits for Petronella and Caldra"]);
    owner.window.click("sit down");
    assert!(!owner.says("Hand 1"), "nothing is dealt without them");
    for late in [Seat::B, Seat::D] {
        assert!(!owner.has_told(names));
        owner.comes(late);
        while owner.is_awaiting() {
            owner.waits();
        }
    }
    owner.plays_until(|owner| owner.says("Hand 2"));
    assert!(owner.has_told(names));
    assert_eq!(owner.matters(names).len(), 3);
}

/// "The first press continues the member's own session where the client can. The next starts a fresh
/// one, which gets the right person's brief".
#[test]
fn whoever_dozes_off_is_woken_by_a_second_press_with_a_fresh_session() {
    for name in ["Petronella", "Casimir"] {
        let mut owner = opens_for(["Petronella", "Hedvig", "Casimir"]);
        owner.sits_down();
        is_woken_with_a_fresh_session(&mut owner, name);
        owner.plays_until(|owner| owner.says("Hand 2"));
    }
}

/// The client of this member ends for good in the middle of a hand, and the owner wakes them twice.
pub fn is_woken_with_a_fresh_session(owner: &mut Owner, name: &str) {
    owner.plays_until(|owner| owner.window.offered().contains(&"check"));
    // They have had a client for each time that they were asked to come.
    let times = owner.clients_of(name).len();
    let [gone, afresh] = [times, times + 1].map(|it| format!("{}-{it}", name.to_lowercase()));
    owner.clients.seen.lock().unwrap().gone.insert(gone.clone());
    owner.clients.crash(&gone);
    owner.plays_until(|owner| owner.window.offered().contains(&"wake"));
    owner.window.click("wake");
    owner.plays_until(|owner| owner.says("It would not start again."));
    owner.window.click("wake");
    owner.plays_until(|owner| !owner.clients.told(&afresh).is_empty());
    // "A fresh session gets the same company and the same matters with its first question."
    let company = |window: &str| {
        let told = owner.clients.told(window);
        let (_, company) = told[0].split_once("THE REST OF YOUR BRIEF").expect("it");
        let (company, _) = company.split_once("\nTHE TABLE").expect("the table");
        let of_the_evening = company.find("\nYou have been playing here tonight");
        company[..of_the_evening.unwrap_or(company.len())]
            .trim()
            .to_owned()
    };
    assert!(company(&gone) == company(&afresh));
    let started = owner.started();
    let fresh = started.iter().find(|it| it.window == afresh);
    let brief = member_called(name).brief();
    let fresh = fresh.expect("a fresh client");
    assert!(fresh.instructions.contains(brief.trim()));
    let first = started.iter().find(|it| it.window == gone);
    let same = first.expect("the first client").instructions == fresh.instructions;
    assert!(same, "the same rules, the same room and the same brief");
}
