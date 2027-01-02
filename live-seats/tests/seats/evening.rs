//! An evening in which nothing goes wrong.

use poker_unfolded::{Action, Card, Seat, StagedDeal};
use running_evening::{Arrival, Doing, Expression, To, WaitsFor};
use serde_json::{Value, json};

use crate::stand_ins::{calls, number};
use crate::support::{MEMBERS, dealt, sit_down, table, the_hall};

/// Issue #99: "Nothing goes to a model before 'Sit down'. 'Here' means that the client passed its
/// checks, runs and is connected. Where a client can't wait without a first message, 'here' means that
/// its checks passed, and it starts when the owner sits down."
#[test]
fn nobody_is_told_anything_before_the_owner_sits_down() {
    let mut table = table(calls);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    for seat in MEMBERS {
        assert_eq!(hall.arrival(seat), Arrival::Here);
    }
    let mut started = table.clients.started();
    started.sort();
    assert_eq!(started, ["casimir-1", "lucian-1"]);
    assert!(table.clients.seen.lock().unwrap().calls.is_empty());

    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, _| !evening.is_arriving());
    assert_eq!(table.clients.started().len(), 3);
    let told = table.clients.told("hedvig-1");
    assert!(told[0].starts_with("QUESTION "), "{}", told[0]);
    assert!(told[0].contains("Ada mends clocks."), "{}", told[0]);
    assert_eq!(evening.dozing(Seat::C), None);
}

/// Issue #99: "One model turn for a question, none for waiting." A session asks for its first
/// question, and each of its answers brings the next. It never has to ask again.
#[test]
fn a_question_costs_a_session_one_call() {
    let mut table = table(calls);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, _| {
        evening.view().settlement.is_some() && evening.waits_for() == WaitsFor::Deal
    });
    let seen = table.clients.seen.lock().unwrap();
    for window in ["lucian-1", "hedvig-1", "casimir-1"] {
        let told = seen.told.iter().filter(|(of, _)| of == window).count();
        assert!(told > 1);
        // The call after its last answer is still open.
        assert_eq!(seen.calls[window] as usize, told + 1, "{window}");
    }
}

/// The seat brief opens every session: the member's own whole brief, and that somebody "who has
/// folded tells nobody their cards and advises nobody while the hand is live".
#[test]
fn the_seat_brief_opens_a_session() {
    let mut table = table(calls);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let seen = table.clients.seen.lock().unwrap();
    for (window, name) in [("lucian-1", "Lucian Vale"), ("casimir-1", "Casimir Roth")] {
        let launch = seen.started.iter().find(|it| it.window == window);
        let brief = &launch.expect("their client runs").instructions;
        assert!(brief.contains(&format!("You are {name}")), "{brief}");
        assert!(brief.contains(&format!("{name} plays patiently.")));
        for other in ["Lucian Vale", "Hedvig Storm", "Casimir Roth"] {
            assert_eq!(brief.contains(other), other == name, "{other}");
        }
        assert!(brief.contains("If you have folded, you are still company."));
        assert!(brief.contains("you tell nobody which cards you had, and you advise nobody"));
    }
}

/// Issue #177, "What a member reads": the first sentence, and the room, "the same for everybody",
/// which "comes with the club's rules, before the member's own brief".
#[test]
fn every_session_reads_the_clubs_story_and_the_same_room() {
    const ROOM: &str = "The club plays upstairs in an old town house, always at night. The card \
        room was grand once and is cosy now: plum wallpaper, dark panelling, oil lamps, a small \
        tiled stove with a copper kettle on it, a window on snowy roofs. The table is a wide oval \
        with blue felt. No two chairs match, and each has been mended for whoever sits in it. Pale \
        shields on the wallpaper show where hunting trophies hung. They were taken down out of \
        courtesy. Some things that the adventurers left are still here: snowshoes, a spyglass, a \
        satchel. The kitchen is next door, and the coats hang on the landing. All of you know this \
        room well, so nobody explains it.";
    let mut table = table(calls);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, _| !evening.is_arriving());
    let seen = table.clients.seen.lock().unwrap();
    for (window, name) in [
        ("lucian-1", "Lucian Vale"),
        ("hedvig-1", "Hedvig Storm"),
        ("casimir-1", "Casimir Roth"),
    ] {
        let launch = seen.started.iter().find(|it| it.window == window);
        let reads = &launch.expect("their client runs").instructions;
        let first = format!(
            "You are {name}, a member of The Side Pot, once a club for adventurers, now a private \
             poker club for everybody else in the story. "
        );
        assert!(reads.starts_with(&first), "{reads}");
        let (rules, brief) = reads.split_once("# Your brief").expect("their brief");
        assert_eq!(rules.matches(ROOM).count(), 1, "{rules}");
        assert!(!brief.contains(ROOM), "{brief}");
    }
}

/// Issues #149 and #205: one set of rules, with the owner's exact words on looks and guesses. Spec
/// #275 has the words on faces: what a member sees of the others', and that their own may slip,
/// hide or fake what they think of their cards, where words, silence, length and jokes may not.
#[test]
fn the_clubs_rules_say_once_how_a_member_can_talk_and_play() {
    let mut table = table(calls);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let seen = table.clients.seen.lock().unwrap();
    let (rules, _) = seen.started[0]
        .instructions
        .split_once("# Your brief")
        .expect("the rules stand before the brief");
    for rule in [
        "You know how others look from their introduction, and may mention it, but add nothing to it. \
         You see the face that everybody wears, with a line and without one. You may guess how somebody feels from \
         what they say and do, and you can be wrong. You may guess or invent something about \
         somebody's life elsewhere, as your own claim, which they can deny. Never make up a look, \
         gesture, expression or action that nobody gave you.",
        "speak or act for",
        "decide for anybody else what they do",
        "You give nobody advice while a hand is on.",
        "Once it is over, you may say what you think of how somebody played it.",
        "You don't give lessons.",
        "no arrangement with anybody, for or against somebody",
        "no shared chips, no hint about cards, no agreement on who should win",
        "Nobody is meant to win",
        "You play for yourself, and the cards decide",
        "No word, silence, length or joke of yours belongs to strong cards or to weak ones. You can say \
         any of it with either.",
        "Your face is freer. What you think of your cards may slip out in it, or you hide it, or you put \
         on a face to fool them, as well or as badly as this person would.",
        "But no face of yours always means the same.",
        "Once you have folded, it hints neither at what you folded nor at what anybody should do.",
        "You talk the way your brief says.",
        "Still no spelled-out accent, no imitated dialect and nothing borrowed.",
    ] {
        assert_eq!(rules.matches(rule).count(), 1, "{rule:?}");
    }
}

/// What a member says is heard at the table as they mean it, and is told to the others.
#[test]
fn a_member_is_heard_and_hears_the_others() {
    fn hedvig_talks(told: &str) -> Option<Value> {
        let mut answer = calls(told)?;
        let hers = told.contains("Hedvig Storm (you)") || told.contains("\nYour cards: ");
        let she = told.contains("Casimir Roth, at your left");
        if hers && she && told.contains("It is your turn.") {
            answer["say"] = json!("I smell a storm.");
            answer["to"] = json!("lucian vale");
            answer["face"] = json!("sly");
            answer["after_the_hand"] = json!("go home");
        }
        Some(answer)
    }
    let mut table = table(hedvig_talks);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    let line = evening.said_after_the_hand().iter().chain(evening.said());
    let line = line.into_iter().find(|it| it.by == Seat::C);
    let line = line.expect("she said it");
    assert_eq!(line.words, "I smell a storm.");
    assert_eq!(line.to, To::Member(Seat::B));
    assert_eq!(line.expression, Some(Expression::Sly));
    let heard = |window: &str, words: &str| {
        let told = table.clients.told(window);
        assert!(told.iter().any(|it| it.contains(words)), "{told:#?}");
    };
    heard(
        "lucian-1",
        "Hedvig Storm checks, and says, sly, to you: \u{201c}I smell a storm.\u{201d}",
    );
    heard(
        "casimir-1",
        "Hedvig Storm checks, and says, sly, to Lucian Vale: \u{201c}I smell a storm.\u{201d}",
    );
    assert_eq!(evening.standings()[&Seat::C].doing, Doing::GoingHome);
    // While Hedvig still sits there for goodbyes, the others are told she is going home.
    table.until(&mut evening, |evening, _| {
        !evening.view().members.contains_key(&Seat::C)
    });
    let lucian = table.clients.told("lucian-1");
    assert!(
        lucian.iter().any(|it| {
            it.lines().any(|line| {
                line.starts_with("Hedvig Storm, at your left: 198 chips")
                    && line.contains(", going home.")
            })
        }),
        "{lucian:#?}"
    );
    assert_eq!(
        evening.standings()[&Seat::C].doing,
        Doing::Left { after_hand: 1 }
    );
}

/// Issue #117: "So far", the record and what the members are told all say the same about whom a
/// line was said to, including when a line calls out one member while mentioning another or calls
/// out several.
#[test]
fn members_are_told_whom_a_line_with_two_names_was_said_to() {
    fn answers_briefly(told: &str) -> Option<Value> {
        let mut answer = calls(told)?;
        if told.contains("Answer question ") && told.contains("\u{201c}speak\u{201d}") {
            answer["say"] = json!("I hear you, Ada.");
            answer["to"] = json!("Ada");
            answer["face"] = json!("at ease");
        }
        Some(answer)
    }
    let mut table = table(answers_briefly);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    // Let the opening blinds stay their full time so a spoken answer appears at once without
    // advancing Ada's decision.
    table.now += crate::support::seconds(3.0);
    evening.pass(table.now, &mut table);
    // Call out Lucian while mentioning Hedvig.
    evening
        .say(
            "Hedvig Storm frightens me, Lucian Vale. Tell me something kind",
            None,
        )
        .expect("words");
    table.until(&mut evening, |evening, _| evening.unread().is_some());
    let first = evening.unread().expect("Lucian answers").clone();
    assert_eq!(first.by, Seat::B);
    assert!(evening.read(first.number));
    table.until(&mut evening, |evening, _| evening.unread().is_some());
    let second = evening.unread().expect("Hedvig can answer too").clone();
    assert_eq!(second.by, Seat::C);
    assert!(evening.read(second.number));
    assert_eq!(evening.waits_for(), WaitsFor::YourDecision);

    let lucian = table.clients.told("lucian-1");
    assert!(
        lucian.iter().any(|it| {
            it.contains(
                "Ada, to you: \u{201c}Hedvig Storm frightens me, Lucian Vale. Tell me something kind\u{201d}",
            ) && it.contains("You have been spoken to, and can answer if you like.")
        }),
        "{lucian:#?}"
    );
    let hedvig = table.clients.told("hedvig-1");
    assert!(
        hedvig.iter().any(|it| {
            it.contains("Ada, to Lucian Vale: \u{201c}Hedvig Storm frightens me, Lucian Vale.")
                && it.contains(
                    "Ada mentioned you, and you can answer if you like. To say nothing is as good.",
                )
        }),
        "{hedvig:#?}"
    );
    assert!(
        !hedvig
            .iter()
            .any(|it| it.contains("You have been spoken to, and can answer if you like.")),
        "{hedvig:#?}"
    );

    // Now call out both Casimir and Lucian in order.
    evening
        .say("Casimir Roth, Lucian Vale, what do you think?", None)
        .expect("words");
    table.until(&mut evening, |evening, _| evening.unread().is_some());
    let casimir_reply = evening.unread().expect("Casimir answers first").clone();
    assert_eq!(casimir_reply.by, Seat::D);
    assert!(evening.read(casimir_reply.number));
    table.until(&mut evening, |evening, _| evening.unread().is_some());
    let lucian_reply = evening.unread().expect("Lucian answers second").clone();
    assert_eq!(lucian_reply.by, Seat::B);
    assert!(evening.read(lucian_reply.number));
    assert_eq!(evening.waits_for(), WaitsFor::YourDecision);

    let casimir = table.clients.told("casimir-1");
    assert!(
        casimir.iter().any(|it| {
            it.contains("Ada, to Lucian Vale: \u{201c}Hedvig Storm frightens me, Lucian Vale.")
                && it.contains(
                    "Ada, to you and Lucian Vale: \u{201c}Casimir Roth, Lucian Vale, what do you think?\u{201d}",
                )
                && it.contains("You have been spoken to, and can answer if you like.")
        }),
        "{casimir:#?}"
    );
    let lucian = table.clients.told("lucian-1");
    assert!(
        lucian.iter().any(|it| {
            it.contains(
                "Ada, to Casimir Roth and you: \u{201c}Casimir Roth, Lucian Vale, what do you think?\u{201d}",
            ) && it.contains("You have been spoken to, and can answer if you like.")
        }),
        "{lucian:#?}"
    );
}

/// #221: Hedvig addressed Casimir on the last line of an exchange. He hears that
/// line and Lucian's later mention together. Only the mention offers him a turn.
#[test]
fn an_earlier_address_cannot_hide_why_a_member_is_asked_now() {
    let (mut table, mut evening) = at_your_first_decision(|told| {
        let mut answer = calls(told)?;
        let (words, to) = if told.contains("to you: \u{201c}Who heard?") {
            ("Casimir Roth did.", "Ada")
        } else if told.contains("to you: \u{201c}Your turn.") {
            ("Ready?", "Casimir Roth")
        } else if told.contains("to you: \u{201c}Lucian Vale, begin.") {
            ("Your turn.", "Hedvig Storm")
        } else {
            return Some(answer);
        };
        answer["say"] = json!(words);
        answer["to"] = json!(to);
        answer["face"] = json!("at ease");
        Some(answer)
    });
    evening.say("Lucian Vale, begin.", None).unwrap();
    table.until(&mut evening, |e, _| {
        e.unread().is_some_and(|it| it.by == Seat::C)
    });
    let last = evening.unread().unwrap().number;
    evening.say("Who heard? Lucian Vale!", Some(last)).unwrap();
    table.until(&mut evening, |e, _| e.unread().is_some());
    assert!(evening.read(evening.unread().unwrap().number));
    drain_words_for_seat(&mut table, &mut evening, Seat::D);
    let told = table.clients.told("casimir-1");
    let question = told.last().unwrap();
    assert!(question.contains("to you: \u{201c}Ready?"));
    assert!(
        question.contains("Lucian Vale mentioned you, and you can answer if you like."),
        "{question}"
    );
    assert!(!question.contains("You have been spoken to"));
}

/// Issue #117: after a live member says they go home, another member's goodbye to them counts and
/// they can answer it before leaving.
#[test]
fn live_members_can_say_goodbye_to_somebody_going_home() {
    fn goodbyes(told: &str) -> Option<Value> {
        let mut answer = calls(told)?;
        let speak = told.contains("\u{201c}speak\u{201d}");
        if !speak {
            return Some(answer);
        }
        // Hedvig is the one across from Ada, so Casimir sits at her left.
        let is_hedvig = told.contains("Casimir Roth, at your left");
        let is_lucian = told.contains("Hedvig Storm, at your left");
        if is_hedvig && !told.contains("Safe home, Hedvig") {
            answer["say"] = json!("I\u{2019}ll be off.");
            answer["to"] = json!("everybody");
            answer["face"] = json!("at ease");
            answer["after_the_hand"] = json!("go home");
        } else if is_hedvig && told.contains("Safe home, Hedvig") {
            answer["say"] = json!("Good night, Lucian.");
            answer["to"] = json!("Lucian Vale");
            answer["face"] = json!("at ease");
        } else if is_lucian
            && told.contains("Hedvig Storm, at your left: ")
            && told.contains("going home")
        {
            answer["say"] = json!("Safe home, Hedvig.");
            answer["to"] = json!("Hedvig Storm");
            answer["face"] = json!("at ease");
        }
        Some(answer)
    }
    let mut table = table(goodbyes);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, _| {
        evening.between_hands() && !evening.view().members.contains_key(&Seat::C)
    });
    assert_eq!(
        table.refused,
        [],
        "Lucian's goodbye to Hedvig was not refused"
    );
    assert!(
        evening.said().iter().any(|it| it.by == Seat::B
            && it.to == To::Member(Seat::C)
            && it.words == "Safe home, Hedvig."),
        "{:?}",
        evening.said()
    );
    assert!(
        evening.said().iter().any(|it| it.by == Seat::C
            && it.to == To::Member(Seat::B)
            && it.words == "Good night, Lucian."),
        "{:?}",
        evening.said()
    );
}

/// Issue #123: a member picked because of the line on show or the latest line reads that the
/// owner's words may be meant for them (including when they are next to decide), while whoever is
/// picked as silent longest reads only "You can say something if you like." In every case the
/// owner's unnamed line stays to everybody in the list.
#[test]
fn member_picked_by_line_on_show_or_latest_line_is_told_it_may_be_for_them() {
    fn talks(told: &str) -> Option<Value> {
        let mut answer = calls(told)?;
        if !told.contains("\u{201c}speak\u{201d}") {
            return Some(answer);
        }
        let is_lucian = told.contains("Hedvig Storm, at your left");
        let is_hedvig = told.contains("Casimir Roth, at your left");
        let is_casimir = told.contains("Ada, at your left");
        if is_hedvig && told.contains("Hedvig Storm, what do you think?") {
            answer["say"] = json!("I\u{2019}m watching the pot.");
            answer["to"] = json!("Ada");
            answer["face"] = json!("at ease");
        } else if is_casimir && told.contains("Casimir Roth, your turn to talk?") {
            answer["say"] = json!("Nice call, Lucian.");
            answer["to"] = json!("Lucian Vale");
            answer["face"] = json!("sly");
        } else if is_casimir && told.contains("Casimir Roth, one more?") {
            answer["say"] = json!("Just between us, Hedvig.");
            answer["to"] = json!("Hedvig Storm");
            answer["face"] = json!("sly");
        } else if is_lucian && told.contains("Lucian Vale, ready for the flop?") {
            answer["say"] = json!("Always ready.");
            answer["to"] = json!("Ada");
            answer["face"] = json!("at ease");
        }
        Some(answer)
    }
    let mut table = table(talks);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    table.now += crate::support::seconds(3.0);
    evening.pass(table.now, &mut table);

    let drain_words = |table: &mut crate::support::Table,
                       evening: &mut running_evening::RunningEvening| {
        table.until(evening, |evening, _| {
            evening.unread().is_some()
                || (evening.waits_for() == WaitsFor::YourDecision
                    && evening.looks_for_words().is_none())
        });
    };
    let check_last = |table: &crate::support::Table, window: &str, line: &str, may_be: bool| {
        let questions = table.clients.told(window);
        let told = questions.last().expect("member asked");
        assert!(
            told.contains(&format!("Ada: \u{201c}{line}\u{201d}")),
            "{told}"
        );
        assert!(
            !told.contains("Ada, to you:"),
            "unnamed line stays to everybody: {told}"
        );
        if may_be {
            assert!(
                told.contains(
                    "What Ada said may be meant for you, and you can answer if you like. To say nothing is as good."
                ),
                "{told}"
            );
        } else {
            assert!(
                told.contains("You can say something if you like. To say nothing is as good."),
                "{told}"
            );
            assert!(!told.contains("may be meant for you"), "{told}");
        }
    };

    // 1. None yet -> Lucian picked as silent longest: no "may be meant for you".
    assert!(evening.said().is_empty());
    evening.say("Good evening.", None).expect("words");
    drain_words(&mut table, &mut evening);
    check_last(&table, "lucian-1", "Good evening.", false);

    // 2. Latest line is owner's own ("Good evening.") -> Lucian was asked first (and stayed
    // silent) -> asked again with "may be meant for you".
    evening.say("Quiet bunch tonight.", None).expect("words");
    drain_words(&mut table, &mut evening);
    check_last(&table, "lucian-1", "Quiet bunch tonight.", true);

    // 3. Hedvig speaks to Ada, Ada reads it, then sends an unnamed line -> Hedvig gets
    // "may be meant for you".
    evening
        .say("Hedvig Storm, what do you think?", None)
        .expect("words");
    drain_words(&mut table, &mut evening);
    let hedvig_line = evening.unread().expect("Hedvig spoke").clone();
    assert_eq!(hedvig_line.by, Seat::C);
    assert!(evening.read(hedvig_line.number));
    evening
        .say("You\u{2019}re very sure of yourself.", None)
        .expect("words");
    drain_words(&mut table, &mut evening);
    check_last(
        &table,
        "hedvig-1",
        "You\u{2019}re very sure of yourself.",
        true,
    );

    // 4. Casimir speaks only to Lucian; while Casimir's line is STILL ON SHOW, Ada replies without
    // a name -> Casimir gets "may be meant for you".
    evening
        .say("Casimir Roth, your turn to talk?", None)
        .expect("words");
    drain_words(&mut table, &mut evening);
    let casimir_line = evening.unread().expect("Casimir spoke").clone();
    assert_eq!(casimir_line.by, Seat::D);
    evening
        .say("Steady on.", Some(casimir_line.number))
        .expect("words");
    drain_words(&mut table, &mut evening);
    check_last(&table, "casimir-1", "Steady on.", true);

    // 5. Casimir speaks only to Hedvig; Ada READS it first, Hedvig says nothing, then Ada sends an
    // unnamed line -> silent longest (Lucian, who has never spoken) gets "You can say something if
    // you like." without "may be meant for you".
    evening.say("Casimir Roth, one more?", None).expect("words");
    drain_words(&mut table, &mut evening);
    let casimir_line = evening.unread().expect("Casimir spoke again").clone();
    assert_eq!(casimir_line.by, Seat::D);
    assert!(evening.read(casimir_line.number));
    drain_words(&mut table, &mut evening);
    let lucian_before = table.clients.told("lucian-1").len();
    evening.say("Anyone else?", None).expect("words");
    drain_words(&mut table, &mut evening);
    assert_eq!(
        table.clients.told("lucian-1").len(),
        lucian_before + 1,
        "Lucian picked as silent longest"
    );
    check_last(&table, "lucian-1", "Anyone else?", false);

    // 6. Lucian speaks to Ada, Ada reads it and calls (so Lucian is next to decide), then Ada
    // sends an unnamed line -> Lucian's `Asks::Decide` still tells him it may be meant for him.
    evening
        .say("Lucian Vale, ready for the flop?", None)
        .expect("words");
    drain_words(&mut table, &mut evening);
    let lucian_line = evening.unread().expect("Lucian spoke").clone();
    assert_eq!(lucian_line.by, Seat::B);
    assert!(evening.read(lucian_line.number));
    let decision = evening.view().decision.expect("Ada decides").moment;
    evening
        .submit(decision, poker_unfolded::Action::Call)
        .expect("call");
    evening.say("Glad to hear it.", None).expect("words");
    let lucian_before = table.clients.told("lucian-1").len();
    table.until(&mut evening, |_, table| {
        table.clients.told("lucian-1").len() > lucian_before
    });
    let lucian_questions = table.clients.told("lucian-1");
    let told = lucian_questions.last().expect("Lucian asked to decide");
    assert!(told.contains("It is your turn."), "{told}");
    check_last(&table, "lucian-1", "Glad to hear it.", true);
}

fn at_your_first_decision(
    plays: crate::stand_ins::Plays,
) -> (crate::support::Table, running_evening::RunningEvening) {
    let mut table = table(plays);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    table.now += crate::support::seconds(3.0);
    evening.pass(table.now, &mut table);
    (table, evening)
}

fn hold_on_phrase(told: &str) -> Option<Value> {
    if told.contains("\u{201c}Good evening.\u{201d}")
        || told.contains("\u{201c}Quiet tonight.\u{201d}")
    {
        return None;
    }
    calls(told)
}

fn wait_until_told(
    table: &mut crate::support::Table,
    evening: &mut running_evening::RunningEvening,
    window: &str,
    at_least: usize,
) {
    while table.clients.told(window).len() < at_least {
        evening.pass(table.now, table);
        if table.clients.told(window).len() >= at_least {
            break;
        }
        table.wait();
    }
}

fn drain_words_for_seat(
    table: &mut crate::support::Table,
    evening: &mut running_evening::RunningEvening,
    seat: Seat,
) {
    table.until(evening, |evening, _| {
        evening.unread().is_some()
            || (evening.waits_for() == WaitsFor::YourDecision
                && evening.looks_for_words().is_none()
                && evening.dozing(seat).is_none()
                && !evening.comes_back(seat))
    });
}

/// Issue #142: when "How are things?" follows "Good evening." while Lucian's first `Speak` is
/// open, waking him keeps "What Ada said may be meant for you" on the next `Speak`, keeps both
/// lines public to everybody, and carries no such wording on `ComeBack`.
#[test]
fn waking_speak_keeps_may_be_meant_for_you_wording() {
    let (mut table, mut evening) = at_your_first_decision(calls);
    assert!(evening.said().is_empty());

    table.clients.play(hold_on_phrase);
    let before = table.clients.told("lucian-1").len();
    evening.say("Good evening.", None).expect("words");
    wait_until_told(&mut table, &mut evening, "lucian-1", before + 1);
    assert_eq!(evening.looks_for_words(), Some(Seat::B));

    evening.say("How are things?", None).expect("words");
    table.loses(&mut evening, "lucian-1", Seat::B);
    table.clients.play(calls);
    let before_wake = table.clients.told("lucian-1").len();
    assert!(evening.wake(Seat::B));
    drain_words_for_seat(&mut table, &mut evening, Seat::B);

    let after_wake = &table.clients.told("lucian-1")[before_wake..];
    assert_eq!(after_wake.len(), 2, "{after_wake:#?}");
    let (come_back, speak) = (&after_wake[0], &after_wake[1]);
    assert!(come_back.contains("Come back to your seat"), "{come_back}");
    assert!(!come_back.contains("may be meant for you"), "{come_back}");
    assert!(
        come_back.contains("Ada: \u{201c}Good evening.\u{201d}")
            && come_back.contains("Ada: \u{201c}How are things?\u{201d}"),
        "{come_back}"
    );
    assert!(!come_back.contains("Ada, to you:"), "{come_back}");
    assert!(
        speak.contains(
            "What Ada said may be meant for you, and you can answer if you like. To say nothing is as good."
        ),
        "{speak}"
    );
}

/// #221: Lucian is both mentioned and spoken to. He hears the lines on waking, and
/// the invitation that follows still says he was spoken to.
#[test]
fn waking_keeps_a_direct_invitation_ahead_of_a_mention() {
    let (mut table, mut evening) = at_your_first_decision(|told| {
        let mut answer = calls(told)?;
        if told.contains("to you: \u{201c}Lucian Vale is quiet, Hedvig Storm.") {
            answer["say"] = json!("Lucian Vale, all well?");
            answer["to"] = json!("Lucian Vale");
            answer["face"] = json!("at ease");
        }
        Some(answer)
    });
    evening
        .say("Lucian Vale is quiet, Hedvig Storm.", None)
        .unwrap();
    table.until(&mut evening, |e, _| e.unread().is_some());
    table.clients.play(|_| None);
    let before = table.clients.told("lucian-1").len();
    assert!(evening.read(evening.unread().unwrap().number));
    wait_until_told(&mut table, &mut evening, "lucian-1", before + 1);
    table.loses(&mut evening, "lucian-1", Seat::B);
    table.clients.play(calls);
    assert!(evening.wake(Seat::B));
    drain_words_for_seat(&mut table, &mut evening, Seat::B);
    let told = table.clients.told("lucian-1");
    let speak = told.last().unwrap();
    assert!(
        speak.contains("You have been spoken to, and can answer if you like."),
        "{speak}"
    );
    assert!(!speak.contains("mentioned you"));
}

/// Issue #142: when Lucian declines "Good evening.", gets "What Ada said may be meant for you" on
/// `Speak` for "Quiet tonight.", and "Lucian Vale, how are things?" arrives while it is pending,
/// waking him drops the stale wording on both `ComeBack` and the re-asked `Speak`.
#[test]
fn waking_speak_after_named_line_carries_no_stale_may_be_meant_for_you() {
    let (mut table, mut evening) = at_your_first_decision(calls);

    evening.say("Good evening.", None).expect("words");
    drain_words_for_seat(&mut table, &mut evening, Seat::B);

    table.clients.play(hold_on_phrase);
    let before = table.clients.told("lucian-1").len();
    evening.say("Quiet tonight.", None).expect("words");
    wait_until_told(&mut table, &mut evening, "lucian-1", before + 1);
    assert!(
        table
            .clients
            .told("lucian-1")
            .last()
            .unwrap()
            .contains("What Ada said may be meant for you")
    );

    evening
        .say("Lucian Vale, how are things?", None)
        .expect("words");
    table.loses(&mut evening, "lucian-1", Seat::B);
    table.clients.play(calls);
    let before_wake = table.clients.told("lucian-1").len();
    assert!(evening.wake(Seat::B));
    drain_words_for_seat(&mut table, &mut evening, Seat::B);

    let after_wake = &table.clients.told("lucian-1")[before_wake..];
    assert_eq!(after_wake.len(), 2, "{after_wake:#?}");
    let (come_back, speak) = (&after_wake[0], &after_wake[1]);
    assert!(come_back.contains("Come back to your seat"), "{come_back}");
    assert!(
        come_back.contains("Ada, to you: \u{201c}Lucian Vale, how are things?\u{201d}"),
        "{come_back}"
    );
    assert!(!come_back.contains("may be meant for you"), "{come_back}");
    assert!(
        speak.contains("\u{201c}speak\u{201d}"),
        "re-asked Speak: {speak}"
    );
    assert!(
        !speak.contains("may be meant for you"),
        "no stale wording on Speak after named line: {speak}"
    );
}

/// Issue #142: when Lucian's `Decide` carries "What Ada said may be meant for you" and a named
/// line arrives while it is pending, waking him carries no stale wording on `ComeBack` or the
/// re-asked `Decide`.
#[test]
fn waking_decide_after_named_line_carries_no_stale_may_be_meant_for_you() {
    fn lucian_answers_once(told: &str) -> Option<Value> {
        let mut answer = calls(told)?;
        if told.contains("\u{201c}speak\u{201d}")
            && told.contains("Hedvig Storm, at your left")
            && told.contains("Lucian Vale, ready for the flop?")
        {
            answer["say"] = json!("Always ready.");
            answer["to"] = json!("Ada");
            answer["face"] = json!("at ease");
        }
        Some(answer)
    }
    let (mut table, mut evening) = at_your_first_decision(lucian_answers_once);

    evening
        .say("Lucian Vale, ready for the flop?", None)
        .expect("words");
    drain_words_for_seat(&mut table, &mut evening, Seat::B);
    let lucian_line = evening.unread().expect("Lucian spoke").clone();
    assert_eq!(lucian_line.by, Seat::B);
    assert!(evening.read(lucian_line.number));

    let decision = evening.view().decision.expect("Ada decides").moment;
    evening.submit(decision, Action::Call).expect("call");

    table.is_to_be_quiet("lucian-1");
    evening.say("Quiet tonight.", None).expect("words");
    table.until(&mut evening, |_, table| table.is_quiet(Seat::B));
    let first_decide = table.clients.told("lucian-1").last().unwrap().clone();
    assert!(
        first_decide.contains("It is your turn.")
            && first_decide.contains("What Ada said may be meant for you"),
        "{first_decide}"
    );

    evening
        .say("Lucian Vale, how are things?", None)
        .expect("words");
    table.loses(&mut evening, "lucian-1", Seat::B);
    table.clients.seen.lock().unwrap().quiet.clear();
    table.clients.play(calls);
    let before_wake = table.clients.told("lucian-1").len();
    assert!(evening.wake(Seat::B));
    table.until(&mut evening, |_, table| {
        table.clients.told("lucian-1").len() >= before_wake + 2
    });

    let after_wake = &table.clients.told("lucian-1")[before_wake..];
    let (come_back, decide) = (&after_wake[0], &after_wake[1]);
    assert!(come_back.contains("Come back to your seat"), "{come_back}");
    assert!(!come_back.contains("may be meant for you"), "{come_back}");
    assert!(decide.contains("It is your turn."), "{decide}");
    assert!(
        !decide.contains("may be meant for you"),
        "no stale wording on Decide after named line: {decide}"
    );
}

/// Issue #142: on `BuyInOrLeave`, an unnamed line gives the re-asked question "What Ada said may
/// be meant for you" across waking, and a subsequent named line drops that wording across a fresh
/// session wake while `ComeBack` carries none.
#[test]
fn waking_buy_in_keeps_and_supersedes_may_be_meant_for_you_wording() {
    fn all_in_and_pause_at_zero(told: &str) -> Option<Value> {
        if told.contains("You have no chips left.") && told.contains("Hedvig Storm, at your left") {
            return None;
        }
        if told.contains("It is your turn.") {
            let mut answer = if told.contains("\n- raise:") {
                json!({"question": number(told), "action": "raise", "total": 200})
            } else {
                calls(told)?
            };
            if told.contains("Hedvig Storm, at your left") {
                answer["say"] = json!("All in.");
                answer["to"] = json!("Ada");
                answer["face"] = json!("at ease");
            }
            return Some(answer);
        }
        calls(told)
    }
    let cards = |written: [&str; 2]| written.map(|c| c.parse::<Card>().expect("a card"));
    let deal = StagedDeal {
        private_cards: [
            (Seat::A, cards(["A♣", "9♦"])),
            (Seat::B, cards(["7♣", "2♠"])),
            (Seat::C, cards(["A♦", "8♣"])),
            (Seat::D, cards(["6♥", "5♥"])),
        ]
        .into(),
        board: ["A♥", "J♠", "6♣", "K♦", "6♠"].map(|c| c.parse().expect("a card")),
    };
    let mut table = table(all_in_and_pause_at_zero);
    let mut evening = dealt(&mut table, deal);
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    let decision = evening.view().decision.expect("Ada decides").moment;
    evening.submit(decision, Action::Call).expect("call all-in");

    table.until(&mut evening, |_, table| {
        table
            .clients
            .told("lucian-1")
            .last()
            .is_some_and(|it| it.contains("You have no chips left."))
    });

    // First wake: unnamed "Tough break." gives the re-asked BuyInOrLeave the wording.
    evening.say("Tough break.", None).expect("words");
    table.loses(&mut evening, "lucian-1", Seat::B);
    let before_first_wake = table.clients.told("lucian-1").len();
    assert!(evening.wake(Seat::B));
    wait_until_told(&mut table, &mut evening, "lucian-1", before_first_wake + 2);
    let first_wake = &table.clients.told("lucian-1")[before_first_wake..];
    assert!(
        first_wake[0].contains("Come back to your seat")
            && !first_wake[0].contains("may be meant for you"),
        "{}",
        first_wake[0]
    );
    assert!(
        first_wake[1].contains("You have no chips left.")
            && first_wake[1].contains("What Ada said may be meant for you"),
        "{}",
        first_wake[1]
    );

    // Second wake: named line takes precedence; the fresh session's BuyInOrLeave carries no stale
    // wording.
    evening
        .say("Lucian Vale, how are things?", None)
        .expect("words");
    table.loses(&mut evening, "lucian-1", Seat::B);
    table.clients.play(calls);
    assert!(evening.wake(Seat::B));
    wait_until_told(&mut table, &mut evening, "lucian-2", 2);
    let second_wake = table.clients.told("lucian-2");
    assert!(
        second_wake[0].contains("Come back to your seat")
            && !second_wake[0].contains("may be meant for you"),
        "{}",
        second_wake[0]
    );
    assert!(
        second_wake[1].contains("You have no chips left."),
        "{}",
        second_wake[1]
    );
    assert!(
        !second_wake[1].contains("may be meant for you"),
        "no stale wording on BuyInOrLeave after named line: {}",
        second_wake[1]
    );
}
