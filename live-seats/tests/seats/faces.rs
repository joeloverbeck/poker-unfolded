//! The face that a member wears from their answer on, as their session chooses it and is told of
//! it.
//!
//! The quotes are from issue #276, unless they name another source.

use poker_unfolded::{Event, Seat};
use running_evening::{Expression, Face, Refused, RunningEvening, Unwearable};
use serde_json::{Value, json};

use crate::stand_ins::{calls, number};
use crate::support::{Table, sit_down, table, the_hall};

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
