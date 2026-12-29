//! Issue #149: "With its first question, right after the introductions, a session gets its part
//! about each other member whose introduction comes with it."

use std::collections::BTreeMap;

use poker_unfolded::Seat;
use running_evening::{Asks, Introduction, Question, Seats, WaitsFor};

use crate::stand_ins::calls;
use crate::support::{MEMBERS, Table, seconds, sit_down, table, the_hall};

/// What each is told of the two others, in the words that the tests' members bring along.
const TOLD: [(Seat, &str, &str); 3] = [
    (
        Seat::B,
        "lucian-1",
        "Lucian Vale knows of Hedvig Storm and Casimir Roth.",
    ),
    (
        Seat::C,
        "hedvig-1",
        "Hedvig Storm knows of Lucian Vale and Casimir Roth.",
    ),
    (
        Seat::D,
        "casimir-1",
        "Casimir Roth knows of Lucian Vale and Hedvig Storm.",
    ),
];

/// "Nothing of the second part is sent before the owner sits down." Afterwards each session gets its
/// own once, between the introductions and the table.
#[test]
fn each_session_is_told_of_the_others_with_its_first_question() {
    let mut table = table(calls);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    assert!(table.sent().is_empty(), "nothing goes out in the hall");
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    for (seat, window, words) in TOLD {
        let told = table.clients.told(window);
        let (first, later) = told.split_first().expect("a question");
        let [introduced, company, plays] = ["Ada mends clocks.", words, "THE TABLE"].map(|it| {
            first
                .find(it)
                .unwrap_or_else(|| panic!("no {it:?} in {first}"))
        });
        assert!(introduced < company && company < plays, "{first}");
        assert!(later.len() > 1);
        assert!(later.iter().all(|it| !it.contains(words)), "{later:#?}");
        let seen = table.clients.seen.lock().unwrap();
        let launch = seen.started.iter().find(|it| it.window == window);
        let instructions = &launch.expect("a client").instructions;
        assert!(!instructions.contains("knows of"), "{instructions}");
        drop(seen);
        let sent = table.sent.iter().filter(|it| it.seat == seat);
        let with_it = sent.filter(|it| it.words.contains(words)).count();
        assert_eq!(with_it, 1, "it is handed over for the record once");
    }
}

/// "A fresh session gets the same company and the same matters with its first question."
#[test]
fn a_fresh_session_is_told_of_the_same_company() {
    let mut table = table(calls);
    table.is_to_be_quiet("hedvig-1");
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |_, table| table.is_quiet(Seat::C));
    table.takes_a_fresh_session(&mut evening, Seat::C);
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    let told = table.clients.told("hedvig-2");
    let words = TOLD[1].2;
    assert!(told[0].contains(words), "{}", told[0]);
    assert!(told.len() > 1);
    assert!(told[1..].iter().all(|it| !it.contains(words)));
}

/// "If a first question is taken back before it arrives, the next one brings both the introductions
/// and this part." And only those are told of whose introduction comes with it.
#[test]
fn a_first_question_that_was_taken_back_leaves_it_to_the_next() {
    let mut table = table(calls);
    for seat in MEMBERS {
        table.call(seat, 0, seconds(0.0));
    }
    while table.news.len() < 3 {
        table.wait();
        table.news(seconds(0.0));
    }
    let introduced = |name: &str| Introduction::new(name, "Good evening.").expect("words");
    let first = Question {
        introductions: BTreeMap::from([
            (Seat::A, introduced("Casimir Roth")),
            (Seat::B, introduced("Lucian Vale")),
            (Seat::C, introduced("Hedvig Storm")),
        ]),
        ..asked(&table, 1)
    };
    // The session can call from here on, and nobody at the table looks before the next is open.
    table.ask(&first, seconds(0.0));
    table.withdraw(1);
    table.ask(&asked(&table, 2), seconds(0.0));
    table.waits_until(|table| !table.clients.told("lucian-1").is_empty());
    let told = &table.clients.told("lucian-1")[0];
    assert!(told.contains("QUESTION 2\n"), "{told}");
    assert!(told.contains("Good evening."), "{told}");
    // The owner may have a member's name, and is no member for that.
    assert!(
        told.contains("Lucian Vale knows of Hedvig Storm."),
        "{told}"
    );
}

fn asked(table: &Table, number: u32) -> Question {
    let mut question = table.a_question(Seat::B, Asks::TakeSeat);
    question.number = number;
    question
}
