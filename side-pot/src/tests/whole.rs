//! The first end-to-end checks of #147, #177, #204 and #275 through the owner's whole program.

use running_evening::Expression;
use serde_json::Value;

use super::evening::is_woken_with_a_fresh_session;
use super::portraits::play_to_sheet;
use super::stand_ins::{Plays, answer, number};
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
    assert_eq!(owner.who_comes(), names);
    owner.reads_about("Petronella");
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
    assert!(!owner.says("One more, Robin?"), "it is read");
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

/// The first end-to-end check of #275, with amused in place of a faint smile, which Lucian has no
/// picture of yet. Hedvig raises without a word, Casimir laughs and is downcast after it, and
/// Lucian has nothing to say.
fn with_faces_that_stand(told: &str) -> Option<Value> {
    let mut reply = answer(told, &["check", "call", "buy in"]);
    let first = told.contains("Hand 1. ") && !told.contains("On the board:");
    let decides = told.contains("It is your turn.");
    if told.contains("Robin, across from you") {
        if let Some((_, least)) = told
            .split_once("- raise: to any total from ")
            .filter(|_| first)
        {
            let least = least.split(' ').next()?.parse::<u32>().ok()?;
            reply =
                serde_json::json!({"question": number(told), "action": "raise", "total": least});
            reply["face_from_then_on"] = "daring".into();
        }
    } else if told.contains("Robin, at your left") {
        if decides && first {
            reply["say"] = "A raise! Naturally.".into();
            reply["face"] = "laughing".into();
            reply["face_from_then_on"] = "downcast".into();
        } else if decides && told.contains("Hand 2. ") {
            reply = answer(told, &["fold", "check"]);
            reply["face_from_then_on"] = "at ease".into();
        }
    } else if reply["action"] == "speak" {
        reply["face_from_then_on"] = "amused".into();
    }
    Some(reply)
}

/// How often this member's painted picture of this face is on show.
fn shows(owner: &mut Owner, seat: Seat, name: &str, face: Expression) -> usize {
    let mut club = CLUB.seats.iter().copied().flatten();
    let theirs = &club.find(|it| it.name == name).expect("a member").portraits;
    let picture = match face {
        Expression::AtEase => theirs.at_ease,
        _ => {
            let mut others = theirs.others();
            others.find(|(it, _)| *it == face).expect("their face").1
        }
    };
    owner.window.wears_picture(seat, picture.bytes)
}

#[test]
fn faces_outlast_the_line_and_change_without_a_word() {
    use Expression::{Amused, AtEase, Daring, Downcast, Laughing};
    let names = ["Lucian", "Hedvig", "Casimir"];
    let lucian = |owner: &mut Owner, face| shows(owner, Seat::B, "Lucian", face);
    let hedvig = |owner: &mut Owner, face| shows(owner, Seat::C, "Hedvig", face);
    let casimir = |owner: &mut Owner, face| shows(owner, Seat::D, "Casimir", face);
    let mut owner = opens_for(names);
    owner.clients.play(with_faces_that_stand);
    owner.sits_down();

    owner.plays_until(|it| hedvig(it, Daring) > 0);
    assert!(owner.says("Hedvig raises"), "{:#?}", owner.window.words());
    assert!(!owner.window.on_show("next"), "I press nothing");
    assert_eq!(
        casimir(&mut owner, Laughing) + casimir(&mut owner, Downcast),
        0
    );

    while !owner.window.on_show("balloon") {
        owner.waits();
    }
    assert!(owner.says("A raise! Naturally."));
    assert_eq!(casimir(&mut owner, Laughing), 1);
    // "His question says that Hedvig raised and how she looks now."
    let asked = owner.clients.told(&window_of("Casimir"));
    let asked = asked.iter().find(|it| it.contains("It is your turn."));
    let asked = asked.expect("his decision");
    assert!(
        asked.contains("\n- Hedvig raises to 4, adding 3. Face now: daring.\n"),
        "{asked}"
    );
    let at_the_table = |who: &str| asked.lines().find(|it| it.starts_with(who));
    let hedvig_there = at_the_table("Hedvig, at your right: ").expect("she sits there");
    assert!(hedvig_there.ends_with(". Face now: daring."), "{asked}");
    let robin_there = at_the_table("Robin, at your left: ").expect("the owner does too");
    assert!(!robin_there.contains("Face now"), "{asked}");
    owner.window.click("next");
    assert_eq!(casimir(&mut owner, Downcast), 1);
    owner.window.later(Duration::from_secs(180));
    assert_eq!(
        (casimir(&mut owner, Downcast), hedvig(&mut owner, Daring)),
        (1, 1)
    );

    play_to_sheet(&mut owner);
    while lucian(&mut owner, Amused) == 0 {
        owner.waits();
    }
    // Each stands on a tile and in the small picture of the table.
    let on_the_sheet = [
        lucian(&mut owner, Amused),
        hedvig(&mut owner, Daring),
        casimir(&mut owner, Downcast),
    ];
    assert_eq!(on_the_sheet, [2; 3]);

    owner.window.click("deal");
    while owner.window.on_show("sheet") {
        owner.waits();
    }
    assert_eq!(casimir(&mut owner, Downcast), 1, "while the cards come");
    owner.plays_until(|it| casimir(it, AtEase) > 0);

    owner.window.click("open so far");
    let list = owner.window.lines_in("so far").join("\n");
    for silent in ["daring", "downcast", "amused"] {
        assert!(!list.contains(silent), "{silent}: {list}");
    }
    assert!(list.contains("laughing"), "{list}");
    for file in owner.record() {
        for change in [
            "Hedvig\u{2019}s face now: daring, with what they did.",
            "Casimir\u{2019}s face now: downcast, after their line.",
            "Lucian\u{2019}s face now: amused, with nothing to say.",
            "Casimir\u{2019}s face now: at ease, with what they did.",
        ] {
            assert_eq!(file.matches(change).count(), 1, "{change}");
        }
    }
}

/// Checks or calls like the others. But whoever has this person at their left goes home after the
/// hand.
fn goes_home_beside(neighbour: &str, told: &str) -> Option<Value> {
    let mut answer = answer(told, &["check", "call", "buy in"]);
    if told.contains(&format!("{neighbour}, at your left")) {
        answer["after_the_hand"] = "go home".into();
    }
    Some(answer)
}

/// Whoever has Hedvig at their left sits at the owner's left.
const THE_LEFT_GOES_HOME: Plays = |told| goes_home_beside("Hedvig", told);

/// Whoever has the owner at their left sits at the owner's right.
const THE_RIGHT_GOES_HOME: Plays = |told| goes_home_beside("Robin", told);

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
    assert_eq!(owner.who_comes(), drawn);
    owner.says_each(&["Everybody is on the way"]);
    owner.window.fill("your name", "Robin");

    // "Two are here." I press the face of whoever comes to the left seat, and then the other face.
    owner.comes(Seat::B);
    owner.comes(Seat::C);
    owner.waits_until_it_says("Two are here, one is on the way");
    // Each client starts by itself, and nothing is heard of Caldra's yet.
    while owner.started().len() < 2 {
        owner.rung.recv_timeout(NEVER).expect("both clients start");
    }
    let started = owner.started();
    owner.reads_about("Petronella");
    owner.says_each(&["Sits at your left tonight."]);
    owner.reads_about("Lucian");
    owner.says_each(&["Would sit at your left.", "Ask Lucian tonight"]);
    owner.says_each(&[
        "Two are here, one is on the way",
        "Petronella comes another evening",
    ]);
    // Without the clients themselves, which would show the briefs.
    assert!(owner.started() == started, "the clients stay as they are");
    assert_eq!(owner.who_comes(), drawn);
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
    assert_eq!(named, ["Petronella"], "only below her portrait");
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
    owner.plays_until(|owner| owner.says("Everyone\u{2019}s totals"));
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
    assert_eq!(owner.who_comes(), came);
    owner.window.click("not tonight");
    drop(owner);
    assert_eq!(how_many_come(&club, next), 0);
    assert!(how_many_come(&club, came) > 0);
}

#[test]
fn whoever_joined_the_left_last_comes_for_the_first_time() {
    comes_for_the_first_time(0, "left", Seat::B, THE_LEFT_GOES_HOME);
}

#[test]
fn whoever_joined_the_right_last_comes_for_the_first_time() {
    comes_for_the_first_time(2, "right", Seat::D, THE_RIGHT_GOES_HOME);
}

/// #204, row by row, for a seat beside the owner. They have met everybody but whoever joined this
/// seat last. That one comes in the place of whoever joined it before them, and not in Hedvig's as
/// the spec had it for Leopold before his seat was settled.
fn comes_for_the_first_time(at: usize, side: &str, seat: Seat, goes_home: Plays) {
    let row: Vec<_> = CLUB.seats[at].iter().rev().map(|it| it.name).collect();
    let [newest, away, ..] = row[..] else {
        panic!("somebody has joined at the {side}");
    };
    let mut with_them_away = LINEUPS.iter().copied().filter(|it| it[at] == away);
    let [last, drawn] = [(); 2].map(|()| with_them_away.next().expect("two lineups"));
    let club = a_club_after(last);
    let count = club.path().join("together.txt");
    let mut met = String::new();
    for there in CLUB.seats {
        // Whoever joined last has been away longest, so the row isn't in the order of joining.
        let met_before = there.iter().rev().filter(|it| it.name != newest);
        for (day, member) in (1..).zip(met_before) {
            met += &format!("{}\t2\t2026-12-{day:02}T21:00:00Z\n", member.name);
        }
    }
    fs::write(&count, &met).unwrap();

    // "I open the club."
    let mut owner = opens(Opening {
        late: BTreeSet::from([seat]),
        ..an_evening(&club, chance_of(&club, drawn))
    });
    for (place, &name) in (1..).zip(&row) {
        let under = owner.window.under_frame(&format!("{side} {place}"));
        assert_eq!(under[0], name, "{side} {place}");
        assert_eq!(under[1] == "not met yet", name == newest, "{under:?}");
    }
    assert_eq!(how_many_come(&club, last), 0);
    assert_eq!(owner.who_comes(), drawn);
    assert_eq!(owner.window.page_open(), ["your page"]);
    owner.window.fill("your name", "Robin");

    // "I press Leopold's face while" the other one "is on the way."
    owner.waits_until_it_says("Two are here, one is on the way");
    while owner.started().len() < 2 {
        owner.rung.recv_timeout(NEVER).expect("both clients start");
    }
    let started = owner.started();
    owner.reads_about(newest);
    assert_eq!(owner.window.page_open(), [format!("{side} 1")]);
    owner.says_each(&[
        member_called(newest).introduction.trim(),
        &format!("Would sit at your {side}."),
        &format!("{away} comes another evening"),
        "Two are here, one is on the way",
    ]);
    assert_eq!(owner.who_comes(), drawn);
    assert!(owner.started() == started, "no client was started");
    assert!(owner.clients.seen.lock().unwrap().closed.is_empty());

    // The other one "arrives, and I press 'Ask Leopold tonight'."
    owner.comes(seat);
    owner.waits_until_it_says("Everybody is here");
    owner.awaited.lock().unwrap().late.insert(seat);
    owner.window.click("ask tonight");
    let mut with_them = drawn;
    with_them[at] = newest;
    assert_eq!(owner.who_comes(), with_them);
    owner.says_each(&[
        "Two are here, one is on the way",
        &format!("Sits at your {side} tonight."),
    ]);
    while !is_closed(&owner, &window_of(away)) || owner.started().len() < 3 {
        owner.rung.recv_timeout(NEVER).expect("one goes, one comes");
        owner.window.later(Duration::ZERO);
    }
    assert_eq!(
        windows(&owner.started()[started.len()..]),
        BTreeSet::from([window_of(newest).as_str()])
    );
    assert!(owner.clients.seen.lock().unwrap().told.is_empty());

    // "I press 'Draw again'", here until somebody else has their place.
    owner.comes(seat);
    owner.waits_until_it_says("Everybody is here");
    let mut current = with_them;
    while current[at] == newest {
        let before = owner.started().len();
        owner.window.click("draw again");
        let again = owner.who_comes();
        assert!(again != last && again != current, "{again:?}");
        owner.waits_until_it_says("Everybody is here");
        let started = owner.started();
        for (is, was) in again.into_iter().zip(current) {
            let theirs = owner.clients_of(is).pop();
            let called = theirs
                .as_ref()
                .is_some_and(|it| started[before..].contains(it));
            // Codex starts when the owner sits down.
            assert_eq!(called, is != was && is != "Hedvig", "{is} after {was}");
            assert!(theirs.is_none_or(|it| !is_closed(&owner, &it.window)));
        }
        current = again;
    }

    // "I ask Leopold once more and look at what leaves this computer and at 'Sit down'."
    owner.awaited.lock().unwrap().late.insert(seat);
    owner.asks(newest);
    let came = owner.who_comes();
    let [left, across, right] = came;
    assert_eq!(came[at], newest);
    owner.says_each(&[
        &format!("Claude plays {left} and {right}, and GPT plays {across}."),
        &format!("the first hand waits for {newest}"),
    ]);

    // "I sit down." The newest member is late, and the first hand waits for them.
    owner.window.click("sit down");
    assert!(!owner.says("Hand 1"));
    owner.comes(seat);
    owner.plays_until(|it| it.window.on_show("continue"));
    let matters = owner.matters(came);
    for name in came {
        let sent = owner.sent_to(name);
        let hears = |words: &str| sent.iter().any(|it| it.contains(words));
        assert!(hears("You may guess how somebody feels"), "{name}");
        assert!(hears(member_called(name).brief().trim()), "{name}");
        assert!(hears("Robin:"), "{name}");
        for introduced in came {
            assert!(hears(member_called(introduced).introduction.trim()));
        }
        for other in came.into_iter().filter(|it| *it != name) {
            let pair = CLUB.pair(name, other).expect("they can meet");
            let how_long = format!("You have known {other} {}.", pair.how_long);
            assert!(hears(&how_long), "{name}, of {other}");
            let open = matters.iter().find(|it| it.is_between(name, other));
            assert_eq!(open.is_some(), pair.past.is_some(), "{name} and {other}");
            assert!(open.is_none_or(|it| hears(it.happened())), "{name}");
        }
        for absent in everybody().filter(|it| !came.contains(&it.name)) {
            assert!(!hears(absent.name), "{name} is told of {}", absent.name);
        }
    }

    // "The first hand ends, I play a second and leave." In the second, the newest member's session
    // ends and a fresh one takes their seat, and then they go home.
    let counted = |name: &str| {
        let kept = fs::read_to_string(&count).unwrap();
        let mut lines = kept.lines().map(|it| it.split('\t').collect::<Vec<_>>());
        lines.find(|it| it[0] == name).map(|it| it[1].to_owned())
    };
    let after_one = fs::read_to_string(&count).unwrap();
    for member in everybody() {
        let evenings = match (member.name, came.contains(&member.name)) {
            (name, _) if name == newest => "1",
            (_, true) => "3",
            (_, false) => "2",
        };
        assert_eq!(counted(member.name).as_deref(), Some(evenings));
    }
    owner.window.click("continue");
    is_woken_with_a_fresh_session(&mut owner, newest);
    owner.clients.play(goes_home);
    owner.plays_until(|it| it.says("Hand 4"));
    assert!(!owner.window.words().iter().any(|it| it == newest));
    owner.window.click("leave");
    owner.plays_until(|it| it.says("Everyone\u{2019}s totals"));
    assert_eq!(fs::read_to_string(&count).unwrap(), after_one);
    drop(owner);

    // "I open the club again."
    assert_eq!(how_many_come(&club, came), 0);
    let mut again = LINEUPS.iter().copied().filter(|it| it[at] == newest);
    let next = again.find(|it| *it != came).expect("other company");
    let mut owner = opens(an_evening(&club, chance_of(&club, next)));
    let last_in_row = format!("{side} {}", row.len());
    assert_eq!(
        owner.window.under_frame(&last_in_row)[0],
        newest,
        "they were here most recently"
    );
    owner.says_each(&["1 evening together"]);

    // "I sit down and leave before the first hand is over."
    owner.sits_down();
    owner.plays_until(|it| it.window.on_show("fold") || it.window.on_show("check"));
    drop(owner);
    assert_eq!(fs::read_to_string(&count).unwrap(), after_one);
    assert_eq!(how_many_come(&club, next), 0);
}

/// How often these come to this club, over a hundred numbers.
fn how_many_come(club: &TempDir, names: Names) -> u32 {
    how_often(club, 100)[&names]
}

fn windows(started: &[Launch]) -> BTreeSet<&str> {
    started.iter().map(|it| it.window.as_str()).collect()
}

fn is_closed(owner: &Owner, window: &str) -> bool {
    owner.clients.seen.lock().unwrap().closed.contains(window)
}
