//! An evening in which nothing goes wrong.

use poker_unfolded::Seat;
use running_evening::{Arrival, Doing, Expression, To, WaitsFor};
use serde_json::{Value, json};

use crate::stand_ins::calls;
use crate::support::{MEMBERS, sit_down, table, the_hall};

/// Issue #99: "Nothing goes to a model before 'Sit down'", and a member is here once "their client
/// has passed its checks, runs and is connected. Where a client cannot wait without a first
/// message, which a fresh Codex session cannot, it is enough that it has passed its checks."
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

/// Issue #99: "One model turn per question, and none for waiting". A session asks for its first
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
        "Hedvig Storm, sly, to you: \u{201c}I smell a storm.\u{201d}",
    );
    heard(
        "casimir-1",
        "Hedvig Storm, sly, to Lucian Vale: \u{201c}I smell a storm.\u{201d}",
    );
    assert_eq!(
        evening.standings()[&Seat::C].doing,
        Doing::Left { after_hand: 1 }
    );
}
