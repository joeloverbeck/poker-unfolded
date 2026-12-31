//! The hall before the owner sits down, in the owner's own program.

use super::*;

const CLAUDE: &str = "Played by Claude Opus 5.6, in Claude Code.";
const GPT: &str = "Played by GPT-6.2 Sol, in Codex.";

#[test]
fn draw_again_keeps_the_wall_and_only_calls_whoever_changes() {
    let last = ["Lucian", "Hedvig", "Casimir"];
    let club = a_club_after(last);
    let drawn = ["Petronella", "Hedvig", "Casimir"];
    let mut owner = opens(an_evening(&club, chance_of(&club, drawn)));
    owner.waits_until_it_says("Everybody is here");
    let before = owner.window.under_frame("left 1");
    owner.asks("Lucian");
    assert_eq!(owner.who_comes(), last, "the owner may arrange it");
    assert!(owner.window.on_show("draw again"));
    // Click again without waiting for any of the arrivals.
    let mut current = last;
    let mut calls = [
        vec!["Petronella", "Lucian"],
        vec!["Hedvig"],
        vec!["Casimir"],
    ];
    for _ in 0..8 {
        owner.window.click("draw again");
        let next = owner.who_comes();
        assert_ne!(next, last);
        assert_ne!(next, current);
        assert_eq!(owner.window.under_frame("left 1"), before);
        let [left, across, right] = next;
        owner.says_each(&[&format!(
            "Claude plays {left} and {right}, and GPT plays {across}."
        )]);
        for i in 0..3 {
            if next[i] != current[i] {
                calls[i].push(next[i]);
            }
        }
        current = next;
    }
    owner.waits_until_it_says("Everybody is here");
    assert!(owner.clients.seen.lock().unwrap().told.is_empty());
    owner.sits_down();
    owner.plays_until(|it| it.says("Hand 1"));
    let seen = owner.clients.seen.lock().unwrap();
    let expected: BTreeSet<_> = calls
        .iter()
        .map(|names| {
            let last = names.last().unwrap();
            let times = names.iter().filter(|name| *name == last).count();
            format!("{}-{times}", last.to_lowercase())
        })
        .collect();
    let open = seen
        .started
        .iter()
        .map(|it| &it.window)
        .filter(|it| !seen.closed.contains(*it));
    assert_eq!(open.cloned().collect::<BTreeSet<_>>(), expected);
    let heard = seen.told.iter().map(|(who, _)| who.clone());
    assert_eq!(heard.collect::<BTreeSet<_>>(), expected);
}

/// "Petronella sits at the owner's left and Caldra at the right. Claude Code plays both". Their page
/// says it, with their introduction, as it does of the others.
#[test]
fn each_page_says_who_sits_where_and_who_plays_them() {
    for &names in LINEUPS.iter() {
        let mut owner = opens_for(names);
        owner.waits_until_it_says("Everybody is here");
        assert_eq!(owner.who_comes(), names);
        let [left, across, right] = names;
        for (name, place, played_by) in [
            (left, "Sits at your left tonight.", CLAUDE),
            (across, "Sits across from you tonight.", GPT),
            (right, "Sits at your right tonight.", CLAUDE),
        ] {
            owner.reads_about(name);
            owner.says_each(&[
                name,
                &format!("{place}\n{played_by}"),
                member_called(name).introduction.trim(),
                "email address of your Anthropic account",
            ]);
            assert!(owner.window.on_show("portrait"), "{name}");
            assert!(!owner.window.on_show("ask tonight"), "{name}");
        }
        let who_plays = format!("Claude plays {left} and {right}, and GPT plays {across}.");
        owner.says_each(&[&who_plays]);
        // Claude Code waits in its window. Codex cannot, so it starts when the owner sits down.
        let started = owner.started().into_iter().map(|it| it.client().name());
        assert_eq!(started.collect::<Vec<_>>(), ["claude", "claude"]);
        assert!(owner.clients.seen.lock().unwrap().told.is_empty());
    }
}

/// "Nothing of the second part is sent before the owner sits down." And "the own part names no other
/// member".
#[test]
fn whoever_waits_in_the_hall_has_heard_of_nobody_else() {
    for &names in LINEUPS.iter() {
        let mut owner = opens_for(names);
        owner.waits_until_it_says("Everybody is here");
        let started = owner.started();
        assert_eq!(started.len(), 2);
        for launch in &started {
            for member in everybody() {
                let theirs = launch.window == window_of(member.name);
                let named = launch.instructions.contains(member.name);
                assert_eq!(named, theirs, "{} of {}", launch.window, member.name);
            }
        }
        assert!(owner.clients.seen.lock().unwrap().told.is_empty());
    }
}

/// "Why somebody can't come is said in plain words with what to do about it [...]. 'Call again'
/// makes one more attempt."
#[test]
fn whoever_cannot_come_is_called_again_from_their_page() {
    let why = TurnedAway {
        why: "Codex is not signed in for the club.".to_owned(),
        remedy: "Sign it in, and call again.".to_owned(),
    };
    let club = a_club();
    let mut owner = opens(Opening {
        refused: BTreeMap::from([("codex", why.clone())]),
        ..an_evening(&club, 1)
    });
    owner.waits_until_it_says("CAN\u{2019}T COME");
    owner.reads_about("Hedvig");
    owner.says_each(&[&why.why, &why.remedy]);
    owner.window.click("call again");
    while owner.is_awaiting() {
        owner.waits();
    }
    owner.says_each(&[&why.why]);
    owner.clients.seen.lock().unwrap().refused.clear();
    owner.window.click("call again");
    owner.waits_until_it_says("Everybody is here");
}

/// Spec #147: "Somebody can't come. I ask the other member for that seat, who arrives. 'Sit down'
/// waits for nobody."
#[test]
fn somebody_else_comes_in_place_of_a_new_member_who_cannot() {
    let club = a_club();
    let names = ["Petronella", "Hedvig", "Caldra"];
    let why = TurnedAway {
        why: "Claude Code is at its limit.".to_owned(),
        remedy: "Try later.".to_owned(),
    };
    let mut owner = opens(Opening {
        refused: BTreeMap::from([("claude", why.clone())]),
        ..an_evening(&club, chance_of(&club, names))
    });
    owner.window.fill("your name", "Robin");
    owner.waits_until_it_says("the first hand waits for Petronella and Caldra");
    while owner.is_awaiting() {
        owner.waits();
    }
    owner.clients.seen.lock().unwrap().refused.clear();
    for (away, asked) in [("Petronella", "Lucian"), ("Caldra", "Casimir")] {
        owner.reads_about(away);
        owner.says_each(&[&why.why, &why.remedy]);
        owner.reads_about(asked);
        assert!(!owner.says(&why.why), "{asked} has nothing to explain");
        owner.window.click("ask tonight");
    }
    owner.waits_until_it_says("everybody is here");
    assert_eq!(owner.who_comes(), LINEUPS[0]);
    owner.window.click("sit down");
    owner.plays_until(|it| it.window.on_show("continue"));
    let counts = fs::read_to_string(club.path().join("together.txt")).unwrap();
    let counted: Vec<_> = counts
        .lines()
        .map(|line| line.split_once('\t').unwrap().0)
        .collect();
    assert_eq!(counted, ["Casimir", "Hedvig", "Lucian"]);
}

/// "Asking back and forth faster than a client starts leaves one client for the seat, that of the
/// member who was asked last." "The other two stay as they are. Their clients aren't started again."
/// "Nothing goes to a model before the owner sits down, however often the lineup changes."
#[test]
fn asking_back_and_forth_leaves_the_client_of_whoever_was_asked_last() {
    let mut owner = opens_for(["Lucian", "Hedvig", "Casimir"]);
    // Without waiting for any of them.
    for name in ["Petronella", "Lucian", "Petronella"] {
        owner.asks(name);
    }
    owner.waits_until_it_says("Everybody is here");
    // Whoever was replaced may only now hear that their client is not wanted.
    let open = |owner: &Owner| {
        let seen = owner.clients.seen.lock().unwrap();
        let started = seen.started.iter().map(|it| it.window.clone());
        let open = started.filter(|it| !seen.closed.contains(it));
        open.collect::<Vec<_>>()
    };
    while open(&owner).len() > 2 {
        owner.rung.recv_timeout(NEVER).expect("the clients close");
        owner.window.later(Duration::ZERO);
    }
    // Codex starts when the owner sits down.
    assert_eq!(open(&owner), ["casimir-1", "petronella-2"]);
    let started = owner.started();
    let casimirs = started.iter().filter(|it| it.window.starts_with("casimir"));
    assert_eq!(casimirs.count(), 1);
    owner.says_each(&["Everybody is here", "Sits at your left tonight."]);
    assert!(owner.clients.seen.lock().unwrap().told.is_empty());

    owner.sits_down();
    owner.plays_until(|owner| owner.says("Hand 2"));
    let seen = owner.clients.seen.lock().unwrap();
    let told: BTreeSet<&str> = seen.told.iter().map(|(of, _)| of.as_str()).collect();
    assert_eq!(
        told,
        BTreeSet::from(["casimir-1", "hedvig-1", "petronella-2"])
    );
}
