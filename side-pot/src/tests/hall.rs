//! The hall before the owner sits down, in the owner's own program.

use super::*;

const CLAUDE: &str = "Played by Claude Opus 5.6, in Claude Code.";
const GPT: &str = "Played by GPT-6.2 Sol, in Codex.";

/// "Petronella sits at the owner's left and Caldra at the right. Claude Code plays both". Their page
/// says it, with their introduction, as it does of the others.
#[test]
fn each_page_says_who_sits_where_and_who_plays_them() {
    for names in [LINEUPS[0], LINEUPS[3]] {
        let mut owner = opens_for(names);
        owner.waits_until_it_says("Everybody is here");
        assert_eq!(owner.on_the_list(), names);
        let [left, across, right] = names;
        for (page, name, place, played_by) in [
            ("first page", left, "Sits at your left tonight.", CLAUDE),
            ("second page", across, "Sits across from you tonight.", GPT),
            ("third page", right, "Sits at your right tonight.", CLAUDE),
        ] {
            owner.window.click(page);
            owner.says_each(&[
                name,
                &format!("{place}\n{played_by}"),
                member_called(name).introduction.trim(),
                "email address of your Anthropic account",
            ]);
            assert!(owner.window.on_show("portrait"), "{page}");
            assert!(!owner.window.on_show("ask tonight"), "{page}");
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
    for names in [LINEUPS[0], LINEUPS[3]] {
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
    owner.window.click("second page");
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
    for (page, asked) in [("first page", "Lucian"), ("third page", "Casimir")] {
        owner.window.click(page);
        owner.says_each(&[&why.why, &why.remedy]);
        owner.window.click("first face");
        assert!(!owner.says(&why.why), "{asked} has nothing to explain");
        owner.window.click("ask tonight");
    }
    owner.waits_until_it_says("everybody is here");
    owner.window.click("your page");
    assert_eq!(owner.on_the_list(), LINEUPS[0]);
}

/// "Asking back and forth faster than a client starts leaves one client for the seat, that of the
/// member who was asked last." "The other two stay as they are. Their clients aren't started again."
/// "Nothing goes to a model before the owner sits down, however often the lineup changes."
#[test]
fn asking_back_and_forth_leaves_the_client_of_whoever_was_asked_last() {
    let mut owner = opens_for(["Lucian", "Hedvig", "Casimir"]);
    owner.window.click("first page");
    // Petronella, Lucian, Petronella, without waiting for any of them.
    for face in ["second face", "first face", "second face"] {
        owner.window.click(face);
        owner.window.click("ask tonight");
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
