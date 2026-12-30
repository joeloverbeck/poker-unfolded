//! The first end-to-end checks of #147 and #177 through the owner's whole program.

use super::evening::is_woken_with_a_fresh_session;
use super::stand_ins::{Plays, answer};
use super::*;

/// #177. The other two fold before the flop. Petronella bets into the owner and
/// answers the fold only if she heard it and its words together.
#[test]
fn acting_and_speaking_from_the_landing_to_the_record() {
    let names = ["Petronella", "Hedvig", "Caldra"];
    let mut owner = opens_for(names);
    owner.clients.play(|told| {
        let petronella = told.contains("Hedvig, at your left");
        if !petronella {
            return Some(answer(told, &["fold", "buy in"]));
        }
        let mut reply = answer(told, &["bet", "check", "call", "buy in"]);
        if reply["action"] == "bet" {
            reply["total"] = 20.into();
            reply["say"] = "One more, Robin?".into();
            reply["face"] = "sly".into();
            reply["to"] = "Robin".into();
        } else if reply["action"] == "speak"
            && told.contains("Robin folds, and says to you: “Not this time, Petronella.”")
        {
            reply["say"] = "Next time, then.".into();
            reply["face"] = "amused".into();
            reply["to"] = "Robin".into();
        }
        Some(reply)
    });
    owner.says_each(&["The Side Pot", "Sit down", "Not tonight"]);
    assert_eq!(owner.on_the_list(), names);
    owner.window.click("first page");
    owner.says_each(&["Petronella", "Sits at your left tonight."]);
    owner.window.click("your page");
    owner.sits_down();
    owner.plays_until(|it| it.window.on_show("balloon") || it.window.on_show("continue"));
    owner.says_each(&[
        "One more, Robin?",
        "Answer Petronella",
        "Petronella’s line waits",
    ]);
    for name in names {
        let brief = &owner.sent_to(name)[0];
        assert!(brief.starts_with(&format!(
            "You are {name}, a member of The Side Pot, once a club for adventurers"
        )));
        assert!(brief.contains("tiled stove with a copper kettle on it"));
    }
    assert!(owner.window.buttons_are_closed());
    owner.window.fill("reply", "Not this time, Petronella.");
    assert!(!owner.window.buttons_are_closed());
    owner.window.click("fold");
    assert!(!owner.window.on_show("balloon"));
    assert!(owner.window.on_show("say, closed"));
    owner.plays_until(|it| it.window.on_show("balloon") || it.window.on_show("continue"));
    owner.says_each(&["Next time, then."]);
    let sent = owner.sent_to("Petronella");
    let question = sent.last().unwrap();
    assert!(question.contains("You have been spoken to"));
    assert_eq!(question.matches("Not this time, Petronella.").count(), 1);
    owner.window.click("open so far");
    let list = owner.window.lines_in("so far");
    assert!(
        list.ends_with(&[
            "Petronella bets 20.  sly, to you".into(),
            "“One more, Robin?”".into(),
            "You fold.  to Petronella".into(),
            "“Not this time, Petronella.”".into(),
        ]),
        "{list:?}"
    );
    owner.window.click("close so far");
    owner.window.fill("reply", "Quiet tonight.");
    owner.window.enter();
    owner.plays_until(|it| it.window.on_show("continue"));
    owner.window.click("continue");
    let sheet = owner.window.lines_in("so far");
    assert!(sheet.starts_with(&list));
    assert!(
        sheet
            .windows(2)
            .any(|pair| pair == ["You", "“Quiet tonight.”"]),
        "{sheet:?}"
    );
    owner.window.click("leave");
    owner.window.click("end it");
    for file in owner.record() {
        let entry = "You fold, and say to Petronella: “Not this time, Petronella.”";
        assert_eq!(file.matches(entry).count(), 1);
    }
}

/// Checks or calls like the others. But whoever has Hedvig at their left sits at the owner's left,
/// and goes home after the hand.
const THE_LEFT_GOES_HOME: Plays = |told| {
    let mut answer = answer(told, &["check", "call", "buy in"]);
    if told.contains("Hedvig, at your left") {
        answer["after_the_hand"] = "go home".into();
    }
    Some(answer)
};

#[test]
fn the_first_end_to_end_check() {
    let club = a_club();
    let drawn = ["Petronella", "Hedvig", "Caldra"];
    let the_three = ["Lucian", "Hedvig", "Casimir"];

    // "I open the club, and there is no note."
    assert_eq!(how_many_come(&club, the_three), 0);
    let mut owner = opens(Opening {
        late: BTreeSet::from([Seat::B, Seat::C, Seat::D]),
        ..an_evening(&club, chance_of(&club, drawn))
    });
    assert_eq!(owner.on_the_list(), drawn);
    owner.says_each(&["Everybody is on the way"]);
    owner.window.fill("your name", "Robin");

    // "Two are here. I open the left seat's page and press the other face."
    owner.comes(Seat::B);
    owner.comes(Seat::C);
    owner.waits_until_it_says("Two are here, one is on the way");
    // Each client starts by itself, and nothing is heard of Caldra's yet.
    while owner.started().len() < 2 {
        owner.rung.recv_timeout(NEVER).expect("both clients start");
    }
    let started = owner.started();
    owner.window.click("first page");
    owner.says_each(&["Sits at your left tonight."]);
    owner.window.click("first face");
    owner.says_each(&["Would sit at your left.", "Ask Lucian tonight"]);
    owner.says_each(&[
        "Two are here, one is on the way",
        "Petronella comes another evening",
    ]);
    // Without the clients themselves, which would show the briefs.
    assert!(owner.started() == started, "the clients stay as they are");
    owner.window.click("your page");
    assert_eq!(owner.on_the_list(), drawn);
    owner.window.click("first page");
    owner.window.click("first face");
    owner.comes(Seat::D);
    owner.waits_until_it_says("Everybody is here");

    // "I press 'Ask Lucian tonight' while Petronella is already here."
    let before = owner.started();
    assert_eq!(
        windows(&before),
        BTreeSet::from(["petronella-1", "caldra-1"])
    );
    owner.awaited.lock().unwrap().late.insert(Seat::B);
    owner.window.click("ask tonight");
    owner.says_each(&[
        "Two are here, one is on the way",
        "Sits at your left tonight.",
    ]);
    assert!(!owner.window.on_show("ask tonight"));
    while !is_closed(&owner, "petronella-1") {
        owner.rung.recv_timeout(NEVER).expect("her client closes");
        owner.window.later(Duration::ZERO);
    }

    // "I look at what leaves this computer and at 'Sit down'."
    owner.says_each(&[
        "Claude plays Lucian and Caldra, and GPT plays Hedvig. When you sit down",
        "the first hand waits for Lucian",
    ]);
    let named = owner.window.words().into_iter();
    let named: Vec<String> = named.filter(|it| it.contains("Petronella")).collect();
    assert_eq!(named, ["Petronella"], "only below her face");
    while !owner.started().iter().any(|it| it.window == "lucian-1") {
        owner.rung.recv_timeout(NEVER).expect("his client starts");
        owner.window.later(Duration::ZERO);
    }
    let since = &owner.started()[before.len()..];
    assert_eq!(windows(since), BTreeSet::from(["lucian-1"]), "only his");
    assert!(!is_closed(&owner, "caldra-1"));
    assert!(owner.clients.seen.lock().unwrap().told.is_empty());

    // "I sit down."
    let came = ["Lucian", "Hedvig", "Caldra"];
    owner.comes(Seat::B);
    owner.waits_until_it_says("everybody is here");
    owner.window.click("sit down");
    owner.plays_until(|owner| owner.says("Hand 2"));
    let matters = owner.matters(came);
    for name in came {
        let sent = owner.sent_to(name);
        assert!(
            sent[0].contains(member_called(name).brief().trim()),
            "{name}"
        );
        for introduced in came {
            let words = member_called(introduced).introduction.trim();
            assert!(sent[1].contains(words), "{name}: {introduced}");
        }
        assert!(sent[1].contains("Robin:"), "{name}");
        for matter in matters.iter().filter(|it| it.between.contains(&name)) {
            assert!(sent[1].contains(matter.happened()), "{name}: {matter:?}");
        }
        assert!(!sent.iter().any(|it| it.contains("Petronella")), "{name}");
    }

    // "Caldra's session ends in the second hand, and I wake her twice."
    is_woken_with_a_fresh_session(&mut owner, "Caldra");
    assert!(owner.says("Hand 2"));

    // "Lucian goes home. His seat stays empty to the end of the evening."
    owner.clients.play(THE_LEFT_GOES_HOME);
    let sits = |owner: &mut Owner, name: &str| owner.window.words().iter().any(|it| it == name);
    let clients = owner.started().len();
    owner.plays_until(|owner| owner.says("Hand 5"));
    for hand in ["Hand 5", "Hand 6"] {
        owner.plays_until(|owner| owner.says(hand));
        assert!(!sits(&mut owner, "Lucian") && !sits(&mut owner, "Petronella"));
        assert!(sits(&mut owner, "Hedvig") && sits(&mut owner, "Caldra"));
    }
    assert_eq!(owner.started().len(), clients, "nobody comes for him");
    owner.window.click("leave");
    owner.plays_until(|owner| owner.says("everyone\u{2019}s totals"));
    let [to_read, _] = owner.record();
    assert!(to_read.contains("Seat B: Lucian. Played by Claude Opus 5.6, in Claude Code.\n"));
    assert!(!to_read.contains("Petronella"));
    drop(owner);

    // "I leave and open the club again. It draws another lineup. Two people who meet again have
    // another matter than last time."
    assert_eq!(how_many_come(&club, came), 0);
    let next = ["Petronella", "Hedvig", "Caldra"];
    let mut owner = opens(an_evening(&club, chance_of(&club, next)));
    owner.sits_down();
    owner.plays_until(|owner| owner.has_told(next));
    let meet_again = |of: Vec<Matter>| {
        let mut theirs = of.into_iter();
        let theirs = theirs.find(|it| it.is_between("Hedvig", "Caldra"));
        theirs.expect("they meet").name
    };
    assert_ne!(meet_again(matters), meet_again(owner.matters(next)));
    drop(owner);

    // "I press 'Not tonight' and open it once more. It still avoids the lineup of the evening that I
    // sat down for."
    let mut owner = opens(an_evening(&club, chance_of(&club, came)));
    assert_eq!(owner.on_the_list(), came);
    owner.window.click("not tonight");
    drop(owner);
    assert_eq!(how_many_come(&club, next), 0);
    assert!(how_many_come(&club, came) > 0);
}

/// How often these come to this club, over a hundred numbers.
fn how_many_come(club: &TempDir, names: Names) -> u32 {
    let which = LINEUPS.iter().position(|it| *it == names);
    how_often(club, 100)[which.expect("one of the four")]
}

fn windows(started: &[Launch]) -> BTreeSet<&str> {
    started.iter().map(|it| it.window.as_str()).collect()
}

fn is_closed(owner: &Owner, window: &str) -> bool {
    owner.clients.seen.lock().unwrap().closed.contains(window)
}
