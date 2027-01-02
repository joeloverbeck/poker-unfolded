//! The face that a member wears from their answer on, as their session chooses it and is told of
//! it, and what it is told of the others'.
//!
//! The quotes are from issue #276, unless they name another source.

use std::collections::BTreeMap;

use poker_unfolded::{Event, Moment, Seat};
use running_evening::{
    Asks, Expression, Face, GoesWith, Happened, Looked, Question, Refused, RunningEvening, Said,
    Seats, To, Unwearable, WaitsFor,
};
use serde_json::{Value, json};

use crate::one_list::list_lines;
use crate::stand_ins::{calls, number};
use crate::support::{MEMBERS, Table, dealt, diagnostic_deal, seconds, sit_down, table, the_hall};

const SLY: Option<Face> = Some(Face::With(Expression::Sly));

fn sits_down(table: &mut Table) -> RunningEvening {
    let mut hall = the_hall();
    table.arrive(&mut hall);
    sit_down(hall)
}

fn is_hedvig(told: &str) -> bool {
    told.contains("Casimir Roth, at your left")
}

/// "Whoever plays a member is told how the standing face works, and that at ease is for when
/// nothing moves them."
#[test]
fn the_clubs_rules_say_how_a_face_stands() {
    let mut table = table(calls);
    sits_down(&mut table);
    let seen = table.clients.seen.lock().unwrap();
    for launch in &seen.started {
        let (rules, _) = launch
            .instructions
            .split_once("# Your brief")
            .expect("a brief");
        for rule in [
            "With every answer you also say which face you wear from then on, whether you speak or not.",
            "It stands until your next answer, also into the next hand, and everybody sees it.",
            "It may be the very face that you spoke with, or another: somebody can laugh and look hurt a \
             moment later.",
            "At ease is for when nothing moves you.",
            "A face can hide what you feel or betray it, as it would with this person.",
        ] {
            assert_eq!(rules.matches(rule).count(), 1, "{rule:?}");
        }
    }
}

/// "It lists only those of this member that can stand."
#[test]
fn a_session_is_offered_the_faces_that_can_stand() {
    let mut table = table(calls);
    sits_down(&mut table);
    let seen = table.clients.seen.lock().unwrap();
    for launch in &seen.started {
        assert_eq!(launch.faces, ["at ease", "laughing", "sly", "bored"]);
        assert_eq!(launch.standing_faces, ["at ease", "sly", "bored"]);
    }
}

/// "The tool for answering asks for the standing face with every answer, also when somebody takes
/// their seat", and "each question tells the member which face they wear". If it is missing,
/// "nothing is refused".
#[test]
fn a_session_chooses_a_face_with_every_answer_and_is_told_which_it_wears() {
    fn hedvig_looks_about(told: &str) -> Option<Value> {
        let mut answer = calls(told)?;
        if is_hedvig(told) {
            let sits_down = told.contains("Take your seat.");
            let acts = told.contains("It is your turn.") && !told.contains("On the board:");
            if sits_down {
                answer["face_from_then_on"] = json!("sly");
            } else if acts {
                answer["face_from_then_on"] = json!("bored");
            }
        }
        Some(answer)
    }
    let mut table = table(hedvig_looks_about);
    let mut evening = sits_down(&mut table);
    table.until(&mut evening, |evening, _| {
        evening.face(Seat::C) == Some(Face::With(Expression::Sly))
    });
    table.until(&mut evening, |evening, _| {
        evening.face(Seat::C) == Some(Face::With(Expression::Bored))
    });
    let her_action = evening.view().history.last();
    assert!(matches!(
        her_action,
        Some(Event::Acted { seat: Seat::C, .. })
    ));
    table.until(&mut evening, |evening, _| {
        evening.view().settlement.is_some()
    });
    assert!(table.refused.is_empty());
    assert_eq!(evening.face(Seat::C), Some(Face::With(Expression::Bored)));

    let told = table.clients.told("hedvig-1");
    let wears = |told: &str| {
        let (_, face) = told
            .split_once("\nYour face now: ")
            .expect("which she wears");
        face.split('.').next().expect("a face").to_owned()
    };
    let mut worn: Vec<String> = told.iter().map(|it| wears(it)).collect();
    worn.dedup();
    assert_eq!(worn, ["at ease", "sly", "bored"]);
    for told in table.clients.told("lucian-1") {
        assert_eq!(wears(&told), "at ease");
    }
}

/// "If it can't stand or is somebody else's, the answer doesn't count, its action and its line
/// included, and the session is told why."
#[test]
fn a_face_that_cannot_stand_is_sent_back_with_the_reason() {
    fn hedvig_tries(told: &str) -> Option<Value> {
        let again = |face: &str| {
            json!({"question": told.split_once("question ").and_then(|it| it.1.split(' ').next()?.parse::<u32>().ok()),
                "action": "call", "say": "Well.", "to": "everybody", "face": "laughing", "face_from_then_on": face})
        };
        if told.contains("only goes with a line") {
            return Some(again("a flat stare"));
        }
        if told.contains("You have no such face.") {
            return Some(again("bored"));
        }
        let mut answer = calls(told)?;
        if is_hedvig(told) && told.contains("It is your turn.") && !told.contains("On the board:") {
            answer = again("laughing");
            answer["question"] = json!(number(told));
        }
        Some(answer)
    }
    let mut table = table(hedvig_tries);
    let mut evening = sits_down(&mut table);
    table.until(&mut evening, |evening, _| evening.unread().is_some());
    let why: Vec<Refused> = table.refused.iter().map(|it| it.1).collect();
    let laughing = Refused::Unwearable(Unwearable::OnlyWithALine(Expression::Laughing));
    assert_eq!(why, [laughing, Refused::Unclear]);
    assert_eq!(evening.said().len(), 1, "nothing was heard of the others");
    assert_eq!(
        evening.face(Seat::C),
        Some(Face::With(Expression::Laughing))
    );
    let line = evening.unread().expect("her line").number;
    evening.read(line);
    assert_eq!(evening.face(Seat::C), Some(Face::With(Expression::Bored)));
    let told = table.clients.told("hedvig-1");
    let sent_back = told.iter().filter(|it| it.contains("did not count"));
    assert!(
        sent_back
            .clone()
            .all(|it| it.contains("nothing of it was seen or heard"))
    );
    assert_eq!(sent_back.count(), 2);
}

/// "Whoever dozed off and comes back wears the one from before, and a fresh session is told which
/// it is."
#[test]
fn a_fresh_session_is_told_which_face_its_member_wears() {
    fn sly_since_she_sat_down(told: &str) -> Option<Value> {
        let mut answer = calls(told)?;
        if told.contains("Take your seat.") {
            answer["face_from_then_on"] = json!("sly");
        }
        Some(answer)
    }
    let mut table = table(sly_since_she_sat_down);
    let mut evening = sits_down(&mut table);
    table.until(&mut evening, |evening, _| {
        evening.view().board.len() == 3 && evening.face(Seat::C) == SLY
    });
    table.takes_a_fresh_session(&mut evening, Seat::C);
    table.until(&mut evening, |evening, table| {
        !table.clients.told("hedvig-2").is_empty() && evening.face(Seat::C) == SLY
    });
    let told = &table.clients.told("hedvig-2")[0];
    assert!(told.contains("\nYour face now: sly."), "{told}");
}

/// Hedvig raises without a word, and Casimir answers it with a laugh that does not last. Lucian has
/// nothing to say.
fn faces_change(told: &str) -> Option<Value> {
    let mut answer = calls(told)?;
    let first = told.contains("It is your turn.") && !told.contains("On the board:");
    if is_hedvig(told) && first && told.contains("\n- raise: to any total from 4 ") {
        answer = json!({"question": number(told), "action": "raise", "total": 4});
        answer["face_from_then_on"] = json!("sly");
    } else if told.contains("Ada, at your left") && first {
        answer["say"] = json!("A raise! Naturally.");
        answer["face"] = json!("laughing");
        answer["face_from_then_on"] = json!("bored");
    } else if answer["action"] == "speak" && !is_hedvig(told) {
        answer["face_from_then_on"] = json!("sly");
    }
    Some(answer)
}

/// What the account of the table in these words says of each member, without their chips.
fn on_the_table(told: &str) -> Vec<(&str, Option<&str>)> {
    let (_, table) = told.split_once("\nTHE TABLE\n").expect("the table");
    let (table, _) = table
        .split_once("\nWHAT YOU ARE ASKED\n")
        .expect("what is asked");
    let members = table.lines().filter(|it| it.contains(" chips"));
    let members = members.map(|line| {
        let (who, how) = line.split_once(':').expect("who it is");
        let face = how.split_once(". Face now: ").map(|it| it.1);
        (
            who,
            face.map(|it| it.strip_suffix('.').expect("a sentence")),
        )
    });
    members.collect()
}

/// Issue #277: "In the account of the table each of the others has the face that they wear at that
/// moment", and "a change stands with the answer that it came with: what the member did, what they
/// said and with which face, and then how they look now". That is the row of the first end-to-end
/// check of spec #275 about what Casimir is told. "Nobody reads of a face of the owner's."
#[test]
fn a_session_reads_how_the_others_look_and_where_a_face_changed() {
    let mut table = table(faces_change);
    let mut evening = dealt(&mut table, diagnostic_deal());
    table.until(&mut evening, |evening, _| {
        evening.view().board.len() == 4 && evening.waits_for() == WaitsFor::YourDecision
    });
    let decides = |window: &str| {
        let told = table.clients.told(window);
        let mut told = told.into_iter();
        told.find(|it| it.contains("It is your turn."))
            .expect("they decided")
    };
    let casimir = decides("casimir-1");
    let raise = "- Hedvig Storm raises to 4, adding 4. Face now: sly.";
    assert_eq!(list_lines(&casimir).last(), Some(&raise), "{casimir}");
    assert!(
        casimir.contains(
            "\nHedvig Storm, at your right: 196 chips, 4 in for this betting round. Face now: sly.\n"
        ),
        "{casimir}"
    );
    assert_eq!(
        on_the_table(&casimir),
        [
            ("Ada, at your left", None),
            ("Lucian Vale, across from you", Some("at ease")),
            ("Hedvig Storm, at your right", Some("sly")),
            ("You", None),
        ]
    );

    let lucian = decides("lucian-1");
    assert_eq!(
        list_lines(&lucian)[3..],
        [
            raise,
            "- Casimir Roth calls 4, and says, laughing: \u{201c}A raise! Naturally.\u{201d} Face now: bored.",
            "- Ada calls 3.",
        ],
        "{lucian}"
    );
    assert_eq!(
        on_the_table(&lucian),
        [
            ("Hedvig Storm, at your left", Some("sly")),
            ("Casimir Roth, across from you", Some("bored")),
            ("Ada, at your right", None),
            ("You", None),
        ]
    );

    // Their own stands with what they did, as it does for everybody else.
    let hedvig = table.clients.told("hedvig-1");
    let later = hedvig.iter().rfind(|it| it.contains("You raise to 4"));
    assert_eq!(
        list_lines(later.expect("she was asked again"))[1],
        "- You raise to 4, adding 4. Face now: sly."
    );
}

/// Issue #277: "A fresh session reads the same as one that was there all along." Hedvig's first
/// session hears the evening question by question until her decision in the second hand, and the
/// fresh one gets it at once.
#[test]
fn a_fresh_session_reads_the_same_faces_as_the_one_before() {
    let mut table = table(faces_change);
    let mut evening = sits_down(&mut table);
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::Deal && evening.looks_for_words().is_none()
    });
    table.is_to_be_quiet("hedvig-1");
    assert!(evening.deal(1, poker_unfolded::Seed::recorded(77)));
    table.until(&mut evening, |_, table| table.is_quiet(Seat::C));
    let before = table.clients.told("hedvig-1");
    table.takes_a_fresh_session(&mut evening, Seat::C);
    table.until(&mut evening, |_, table| {
        !table.clients.told("hedvig-2").is_empty()
    });
    let fresh = &table.clients.told("hedvig-2")[0];

    let mut read: Vec<&str> = Vec::new();
    let mut hand = "";
    for told in before.iter().filter(|it| it.contains("WHAT HAPPENED")) {
        for line in list_lines(told) {
            // Each question names the hand again.
            if line.starts_with("- ") || line != hand {
                read.push(line);
            }
            if !line.starts_with("- ") {
                hand = line;
            }
        }
    }
    assert_eq!(list_lines(fresh), read);
    let by_themselves = "- Lucian Vale\u{2019}s face now: sly.";
    for change in [
        "Face now: sly.",
        "Face now: bored.",
        by_themselves,
        "Hand 2:",
    ] {
        assert!(read.iter().any(|it| it.contains(change)), "{change}");
    }
    let last = before.last().expect("her decision");
    assert_eq!(on_the_table(fresh), on_the_table(last));
}

/// Issue #277: a change stands with its answer, before whatever the others did since. One whose
/// answer was told earlier, or that came with nothing, is an entry of its own where it came. What
/// was in a question that was taken back is left for the next one.
#[test]
fn a_change_stands_with_its_answer_or_by_itself() {
    use Expression::{AtEase, Bored, FlatStare, Laughing, Sly};
    let mut table = table(calls);
    for seat in MEMBERS {
        table.call(seat, 0, seconds(0.0));
    }
    while table.news.len() < 3 {
        table.wait();
        table.news(seconds(0.0));
    }
    let at = |position| Moment { hand: 1, position };
    let bought = |position, seat| Happened {
        at: at(position),
        event: Event::Rebought { seat, amount: 200 },
    };
    let said = |number, position, by, words: &str| Said {
        number,
        at: at(position),
        with_action: false,
        by,
        to: To::Table,
        words: words.to_owned(),
        expression: (by != Seat::A).then_some(Laughing),
    };
    let looked = |seat, expression, with, position, after_line| Looked {
        seat,
        expression,
        with,
        at: at(position),
        after_line,
    };
    let taken_back = Question {
        number: 1,
        since: vec![bought(8, Seat::D)],
        said: vec![said(2, 8, Seat::D, "Again."), said(3, 8, Seat::A, "Ha.")],
        looked: vec![
            looked(Seat::C, Sly, GoesWith::Line(1), 7, 1),
            looked(Seat::D, Bored, GoesWith::Line(2), 8, 3),
        ],
        ..table.a_question(Seat::B, Asks::Speak)
    };
    let question = Question {
        number: 2,
        since: vec![bought(9, Seat::C)],
        said: vec![said(4, 9, Seat::A, "So.")],
        looked: vec![
            looked(Seat::B, FlatStare, GoesWith::Nothing, 8, 3),
            looked(Seat::C, AtEase, GoesWith::Event(at(9)), 9, 3),
            looked(Seat::D, Sly, GoesWith::Nothing, 9, 4),
        ],
        faces: BTreeMap::from([(Seat::C, AtEase), (Seat::D, Sly)]),
        ..table.a_question(Seat::B, Asks::Speak)
    };
    table.ask(&taken_back, seconds(0.0));
    table.withdraw(1);
    table.ask(&question, seconds(0.0));
    table.waits_until(|table| !table.clients.told("lucian-1").is_empty());
    let told = &table.clients.told("lucian-1")[0];
    assert_eq!(
        list_lines(told),
        [
            "Hand 1:",
            "- Hedvig Storm\u{2019}s face now: sly.",
            "- Casimir Roth buys 200.",
            "- Casimir Roth, laughing: \u{201c}Again.\u{201d} Face now: bored.",
            "- Ada: \u{201c}Ha.\u{201d}",
            "- Your face now: a flat stare.",
            "- Hedvig Storm buys 200. Face now: at ease.",
            "- Ada: \u{201c}So.\u{201d}",
            "- Casimir Roth\u{2019}s face now: sly.",
        ],
        "{told}"
    );
}
