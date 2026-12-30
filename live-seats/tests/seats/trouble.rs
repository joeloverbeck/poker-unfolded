//! What becomes of a member whose client does not do what it should. Issue #99: "Each
//! leaves the decision open, says so in plain words and takes no paid route."

use live_seats::GAME;
use poker_unfolded::{Moment, Seat};
use running_evening::{
    Absence, Arrival, Dozing, Refused, Reply, RunningEvening, TurnedAway, WaitsFor,
};
use serde_json::json;

use crate::stand_ins::{answer, calls, folds, number};
use crate::support::{Table, seconds, sit_down, table, the_hall, the_next_evening};

/// An evening at this table until Hedvig, with Codex, has been told to decide and has ended her
/// turn there.
fn hedvig_is_quiet(table: &mut Table) -> RunningEvening {
    table.is_to_be_quiet("hedvig-1");
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |_, table| table.is_quiet(Seat::C));
    evening
}

fn not_signed_in() -> TurnedAway {
    TurnedAway {
        why: "Codex is not signed in for the club.".to_owned(),
        remedy: "Sign in.".to_owned(),
    }
}

/// "Why somebody cannot come is said in plain words, with what the owner can do", and "'Call
/// again' makes one more attempt".
#[test]
fn whoever_cannot_come_can_be_called_again() {
    let mut table = table(calls);
    let refused = |table: &Table, why| {
        let mut seen = table.clients.seen.lock().unwrap();
        match why {
            Some(why) => seen.refused.insert("codex", why),
            None => seen.refused.remove("codex"),
        }
    };
    refused(&table, Some(not_signed_in()));
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let unable = Arrival::UnableToCome(Absence::TurnedAway(not_signed_in()));
    assert_eq!(hall.arrival(Seat::B), Arrival::Here);
    assert_eq!(hall.arrival(Seat::C), unable);

    assert!(hall.call_again(Seat::C));
    table.arrive(&mut hall);
    assert_eq!(hall.arrival(Seat::C), unable);
    assert_eq!(table.news.len(), 4, "one attempt for each call");

    refused(&table, None);
    assert!(hall.call_again(Seat::C));
    table.arrive(&mut hall);
    assert_eq!(hall.arrival(Seat::C), Arrival::Here);
}

/// The client ends over a decision. The first press starts it again with the member's own session,
/// which is told what it was asked and has not answered.
#[test]
fn a_session_goes_on_in_a_client_that_is_started_again() {
    let mut table = table(calls);
    let mut evening = hedvig_is_quiet(&mut table);
    let decision = evening.view().decision;
    table.loses(&mut evening, "hedvig-1", Seat::C);
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::SessionEnded));
    assert_eq!(evening.view().decision, decision, "it stays open");

    table.clients.seen.lock().unwrap().quiet.clear();
    assert!(evening.wake(Seat::C));
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    let started = table.clients.started();
    assert_eq!(started.iter().filter(|it| *it == "hedvig-1").count(), 2);
    assert!(!started.contains(&"hedvig-2".to_owned()));
    let told = table.clients.told("hedvig-1");
    assert!(told.iter().any(|it| it.contains("Come back to your seat")));
}

/// The session ended its turn and its client is still there. Two minutes pass, and the first press
/// tells it to go on.
#[test]
fn a_session_that_ended_its_turn_is_told_to_go_on() {
    let mut table = table(calls);
    let mut evening = hedvig_is_quiet(&mut table);
    table.until(&mut evening, |evening, _| evening.dozing(Seat::C).is_some());
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::Silent));

    table.clients.seen.lock().unwrap().quiet.clear();
    assert!(evening.wake(Seat::C));
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    let seen = table.clients.seen.lock().unwrap();
    assert_eq!(seen.told_to_go_on, ["hedvig-1"]);
    assert_eq!(seen.started.len(), 3, "no other client was started");
}

/// Nothing comes of the first press, as when the plan's allowance is used up. The owner reads that,
/// and the second press brings a fresh session with the right person's brief, cards and memories.
/// "An answer from the replaced session is refused."
#[test]
fn a_fresh_session_takes_over_from_one_that_stays_silent() {
    let mut table = table(calls);
    let mut evening = hedvig_is_quiet(&mut table);
    let own_cards = {
        let asked = table.asked(Seat::C).expect("she decides");
        asked.view.private_cards.expect("her cards")
    };
    table.until(&mut evening, |evening, _| evening.dozing(Seat::C).is_some());
    table.clients.stay_silent("hedvig-1");
    assert!(evening.wake(Seat::C));
    table.until(&mut evening, |evening, _| {
        matches!(evening.dozing(Seat::C), Some(Dozing::NotWoken(_)))
    });
    let Some(Dozing::NotWoken(Some(why))) = evening.dozing(Seat::C) else {
        panic!("the owner reads why: {:?}", evening.dozing(Seat::C));
    };
    assert!(why.why.contains("allowance"), "{why:?}");
    assert!(why.remedy.contains("never goes on at a price"), "{why:?}");

    assert!(evening.wake(Seat::C));
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    let seen = table.clients.seen.lock().unwrap();
    let fresh = seen.started.iter().find(|it| it.window == "hedvig-2");
    let fresh = fresh.expect("a fresh session");
    let first = seen.started.iter().find(|it| it.window == "hedvig-1");
    assert_eq!(
        fresh.instructions,
        first.expect("the first").instructions,
        "the same brief"
    );
    assert!(fresh.instructions.contains("Hedvig Storm plays patiently."));
    drop(seen);
    let told = &table.clients.told("hedvig-2")[0];
    assert!(told.contains("Ada mends clocks."), "{told}");
    let cards = own_cards.map(poker_words::mark).join(" ");
    assert!(told.contains(&format!("Hand 1: {cards}")), "{told}");
    assert!(told.contains("You had dozed off"), "{told}");

    // The first is closed. Whatever it still says finds no place at the table.
    table.waits_until(|table| {
        let seen = table.clients.seen.lock().unwrap();
        seen.closed.contains("hedvig-1")
    });
    table.clients.calls_once_more("hedvig-1");
    table.waits_until(|table| {
        let told = table.clients.told("hedvig-1");
        let last = told.last().expect("it was told something");
        last.contains("Another session has your place")
    });
}

fn raises_too_much(told: &str) -> Option<serde_json::Value> {
    // A refusal has no question in it, so the last number stands in its words.
    if told.contains("The question is still open.") {
        let (_, number) = told.split_once("question ")?;
        let number = number.split(' ').next()?.parse::<u32>().ok()?;
        return Some(json!({"question": number, "action": "raise", "total": 5000}));
    }
    match told.contains("\n- raise:") {
        true => Some(json!({"question": number(told), "action": "raise", "total": 5000})),
        false => Some(answer(told, &["check", "call"])),
    }
}

/// An answer that does not count is sent back with the reason and changes nothing, whatever is
/// wrong with it. Why a third one does not count waits for the next question, so a session that
/// keeps making the same mistake costs no more turns.
#[test]
fn an_answer_that_does_not_count_is_sent_back_twice() {
    let mut table = table(raises_too_much);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, table| {
        table.refused.len() == 3 && evening.dozing(table.refused[0].0.seat).is_some()
    });
    let (first, why) = &table.refused[0];
    assert!(matches!(why, Refused::ByTheGame(_)));
    let seat = first.seat;
    assert_eq!(evening.dozing(seat), Some(Dozing::KeptBeingRefused));
    let window = table.window(seat);
    let told = table.clients.told(&window);
    let sent_back = told.iter().filter(|it| it.contains("did not count"));
    assert_eq!(sent_back.clone().count(), 2, "{told:?}");
    for words in sent_back {
        assert!(words.contains("All your chips make 200."), "{words}");
    }
    let calls = table.clients.seen.lock().unwrap().calls[&window];
    assert_eq!(calls as usize, told.len() + 1, "its last call is held");

    // Awake again, it hears why at the same time as the question.
    table.clients.play(folds);
    assert!(evening.wake(seat));
    let come_back = |table: &Table| {
        let told = table.clients.told(&window);
        told.into_iter()
            .find(|it| it.contains("Come back to your seat"))
    };
    table.until(&mut evening, |_, table| come_back(table).is_some());
    let told = come_back(&table).expect("the question");
    assert!(told.contains("did not count"), "{told}");
}

/// Issue #99: "Clients are closed when the evening ends, when the window closes and when the
/// program ends by a fault". Whatever ends the program takes the table's socket with it.
#[test]
fn every_client_is_closed_with_the_evening_or_the_table() {
    let everybody = ["casimir-1", "hedvig-1", "lucian-1"];
    let at_the_table = || {
        let mut table = table(calls);
        let mut hall = the_hall();
        table.arrive(&mut hall);
        let mut evening = sit_down(hall);
        table.until(&mut evening, |evening, _| !evening.is_arriving());
        (table, evening)
    };
    let closed = |table: &Table| {
        let seen = table.clients.seen.lock().unwrap();
        everybody.iter().all(|it| seen.closed.contains(*it))
    };
    let (mut table, mut evening) = at_the_table();
    evening.end();
    evening.pass(table.now, &mut table);
    table.waits_until(closed);

    let (table, _evening) = at_the_table();
    let (clients, rung) = table.close();
    while !everybody
        .iter()
        .all(|it| clients.seen.lock().unwrap().closed.contains(*it))
    {
        rung.recv_timeout(seconds(5.0)).expect("they are closed");
    }
}

/// The record's full file "holds what was sent to each session": the brief, the line that has it
/// begin, and everything that it read.
#[test]
fn everything_that_went_to_a_session_is_handed_over_for_the_record() {
    let mut table = table(calls);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, _| {
        evening.view().moment
            > Moment {
                hand: 1,
                position: 3,
            }
    });
    let sent = table.sent.iter().filter(|it| it.seat == Seat::C);
    let sent: Vec<_> = sent.map(|it| it.words.clone()).collect();
    let seen = table.clients.seen.lock().unwrap();
    let launch = seen.started.iter().find(|it| it.window == "hedvig-1");
    assert!(sent.contains(&launch.expect("a client").instructions));
    assert!(sent.iter().any(|it| it.contains("call wait_for_question")));
    let told = seen.told.iter().filter(|(of, _)| of == "hedvig-1");
    for (_, words) in told {
        assert!(sent.contains(words), "{words}");
    }
}

/// An evening at this table until Hedvig has thought about a decision for so long that she counts
/// as dozed off.
fn hedvig_thinks_too_long(table: &mut Table) -> RunningEvening {
    table.clients.thinks_long("hedvig-1");
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, _| evening.dozing(Seat::C).is_some());
    evening
}

/// The sixth answer of #85: "If the answer still comes and the question is still open, it counts
/// and they're awake again." So everything that she is asked afterwards reaches her.
#[test]
fn whoever_answers_while_they_are_woken_goes_on_playing() {
    let mut table = table(calls);
    let mut evening = hedvig_thinks_too_long(&mut table);
    assert!(evening.wake(Seat::C));
    evening.pass(table.now, &mut table);
    let told = table.clients.told("hedvig-1").len();
    table.clients.lets_decide("hedvig-1");
    table.until(&mut evening, |evening, _| evening.dozing(Seat::C).is_none());
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::Deal || evening.dozing(Seat::C).is_some()
    });
    assert_eq!(evening.dozing(Seat::C), None);
    assert!(table.clients.told("hedvig-1").len() > told);
}

/// A session that is at work is not told to go on. The owner reads that it is, and nothing of an
/// allowance.
#[test]
fn the_owner_reads_that_a_session_is_still_at_work() {
    let mut table = table(calls);
    let mut evening = hedvig_thinks_too_long(&mut table);
    assert!(evening.wake(Seat::C));
    table.until(&mut evening, |evening, _| {
        matches!(evening.dozing(Seat::C), Some(Dozing::NotWoken(_)))
    });
    let Some(Dozing::NotWoken(Some(why))) = evening.dozing(Seat::C) else {
        panic!("the owner reads why: {:?}", evening.dozing(Seat::C));
    };
    assert!(why.why.contains("still thinking"), "{why:?}");
    assert!(!why.why.contains("allowance"), "{why:?}");
}

/// Whoever answers a question that they were not asked hears at once which one is open.
#[test]
fn a_wrong_number_is_sent_back_with_the_right_one() {
    fn miscounts(told: &str) -> Option<serde_json::Value> {
        let is_open = "heard anything of your answer. Question ";
        let question = match told.split_once(is_open) {
            Some((_, open)) => open.split(' ').next()?.parse().ok()?,
            None if told.contains("\u{201c}take your seat\u{201d}") => number(told) + 100,
            None => return calls(told),
        };
        Some(json!({"question": question, "action": "take your seat"}))
    }
    let mut table = table(miscounts);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, _| !evening.is_arriving());
    assert!(
        table.now < seconds(10.0),
        "nobody dozed off: {:?}",
        table.now
    );
    let told = table.clients.told("hedvig-1");
    assert!(told[1].contains("is not open") && told[1].contains("still open"));
}

/// The eighth answer of #85: "After three refusals in a row the member counts as dozed off." An
/// answer that cannot be read is one of them, and stands in the record as it came.
#[test]
fn an_answer_that_cannot_be_read_is_refused_like_any_other() {
    fn raises_without_a_total(told: &str) -> Option<serde_json::Value> {
        if told.contains("The question is still open.") {
            return Some(json!({"action": "raise"}));
        }
        match told.contains("\n- raise:") {
            true => Some(json!({"question": number(told), "action": "raise"})),
            false => Some(answer(told, &["check", "call"])),
        }
    }
    let mut table = table(raises_without_a_total);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, table| {
        let refused = table.refused.first();
        refused.is_some_and(|it| evening.dozing(it.0.seat).is_some())
    });
    let (first, why) = &table.refused[0];
    assert_eq!(evening.dozing(first.seat), Some(Dozing::KeptBeingRefused));
    assert_eq!((table.refused.len(), *why), (3, Refused::Unclear));
    assert!(matches!(&first.reply, Reply::Unclear(it) if it.contains("raise")));
    let told = table.clients.told(&table.window(first.seat));
    for wrong in ["needs its total", "Give the number of the question"] {
        assert!(told.iter().any(|it| it.contains(wrong)), "{told:?}");
    }
}

/// The window of an evening that is over can stay open, with everybody's totals. That keeps nobody
/// from the next one.
#[test]
fn an_evening_that_is_over_keeps_nobody_from_the_next() {
    let mut first = table(calls);
    let mut hall = the_hall();
    first.arrive(&mut hall);
    let mut evening = sit_down(hall);
    first.until(&mut evening, |evening, _| !evening.is_arriving());
    evening.end();
    evening.pass(first.now, &mut first);

    let mut next = the_next_evening(&first);
    let mut hall = the_hall();
    next.arrive(&mut hall);
    for seat in [Seat::B, Seat::C, Seat::D] {
        assert_eq!(hall.arrival(seat), Arrival::Here);
    }
}

/// When a running client ends while `go_on` is waiting, its stale handle is cleared so a
/// same-session restart opens a new client instead of calling `begin` on the dead one.
#[test]
fn ending_a_client_during_wake_clears_its_handle_for_same_session_restart() {
    let mut table = table(calls);
    let mut evening = hedvig_thinks_too_long(&mut table);
    let started_before = table.clients.started().len();

    // Start a same-session Wake while Hedvig's client is running, then crash it while `go_on`
    // is in flight (or immediately after) and check `News::TurnedAway(ended)` plus no returning
    // line logged.
    table
        .clients
        .seen
        .lock()
        .unwrap()
        .go_on_waits
        .insert("hedvig-1".to_owned());
    assert!(evening.wake(Seat::C));
    evening.pass(table.now, &mut table);
    table.waits_until(|table| {
        table
            .clients
            .seen
            .lock()
            .unwrap()
            .go_on_entered
            .contains("hedvig-1")
    });
    table.clients.crash("hedvig-1");
    table.until(&mut evening, |evening, _| {
        matches!(evening.dozing(Seat::C), Some(Dozing::NotWoken(_)))
    });
    let Some(Dozing::NotWoken(Some(why))) = evening.dozing(Seat::C) else {
        panic!("expected NotWoken(Some), got {:?}", evening.dozing(Seat::C));
    };
    assert!(why.why.contains("has ended since"), "{why:?}");
    assert!(!why.why.contains("still thinking"), "{why:?}");
    assert!(
        !table
            .sent
            .iter()
            .any(|it| it.seat == Seat::C && it.words == GAME.returning),
        "cancelled Wake must record no returning line: {:?}",
        table.sent
    );

    // Asking LiveSeats directly to wake the same session must now restart its client instead of
    // reusing the ended `Running` handle.
    table.clients.lets_decide("hedvig-1");
    table.seats_wake_same_session(Seat::C);
    table.waits_until(|table| table.clients.started().len() > started_before);
}

/// Losing the client window during `go_on` (`NotWoken::Gone`) leaves the decision open, records no
/// returning line, reports that the client ended rather than "still thinking", and lets a further
/// Wake replace the session while rejecting stale traffic.
#[test]
fn losing_a_window_during_wake_leaves_decision_open_and_records_no_reminder() {
    let mut table = table(calls);
    let mut evening = hedvig_is_quiet(&mut table);
    let decision = evening.view().decision;
    table.until(&mut evening, |evening, _| evening.dozing(Seat::C).is_some());
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::Silent));

    table
        .clients
        .seen
        .lock()
        .unwrap()
        .window_lost
        .insert("hedvig-1".to_owned());
    assert!(evening.wake(Seat::C));
    table.until(&mut evening, |evening, _| {
        matches!(evening.dozing(Seat::C), Some(Dozing::NotWoken(_)))
    });
    let Some(Dozing::NotWoken(Some(why))) = evening.dozing(Seat::C) else {
        panic!("expected NotWoken(Some), got {:?}", evening.dozing(Seat::C));
    };
    assert!(why.why.contains("has ended since"), "{why:?}");
    assert!(!why.why.contains("still thinking"), "{why:?}");
    assert_eq!(evening.view().decision, decision, "decision stays open");
    assert!(
        !table
            .sent
            .iter()
            .any(|it| it.seat == Seat::C && it.words == GAME.returning),
        "lost window must not record a returning line"
    );

    // Further Wake starts a fresh session and rejects the replaced one.
    table.clients.seen.lock().unwrap().quiet.clear();
    assert!(evening.wake(Seat::C));
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    assert!(table.clients.started().contains(&"hedvig-2".to_owned()));
    table.clients.calls_once_more("hedvig-1");
    table.waits_until(|table| {
        table
            .clients
            .told("hedvig-1")
            .last()
            .is_some_and(|it| it.contains("Another session has your place"))
    });
}

/// An already waiting session (with a call open on the desk) wakes at once with no reminder typed
/// and no returning line recorded.
#[test]
fn an_already_waiting_session_needs_no_reminder() {
    let mut table = table(raises_too_much);
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |evening, table| {
        table.refused.len() == 3 && evening.dozing(table.refused[0].0.seat).is_some()
    });
    let seat = table.refused[0].0.seat;
    assert_eq!(evening.dozing(seat), Some(Dozing::KeptBeingRefused));

    table.clients.play(folds);
    assert!(evening.wake(seat));
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    let seen = table.clients.seen.lock().unwrap();
    assert!(
        seen.told_to_go_on.is_empty(),
        "already waiting session must receive no reminder: {:?}",
        seen.told_to_go_on
    );
    drop(seen);
    assert!(
        !table
            .sent
            .iter()
            .any(|it| it.seat == seat && it.words == GAME.returning),
        "already waiting session must record no returning line"
    );
}

/// Only an attempted returning line enters the record: a busy client records none, while a client
/// that receives one records it once and still waits for a call through the host.
#[test]
fn only_an_attempted_returning_line_enters_the_record() {
    // Busy: no returning line recorded.
    let mut busy_table = table(calls);
    let mut busy_evening = hedvig_thinks_too_long(&mut busy_table);
    assert!(busy_evening.wake(Seat::C));
    busy_table.until(&mut busy_evening, |evening, _| {
        matches!(evening.dozing(Seat::C), Some(Dozing::NotWoken(_)))
    });
    assert!(
        !busy_table
            .sent
            .iter()
            .any(|it| it.seat == Seat::C && it.words == GAME.returning),
        "busy Wake must record no returning line"
    );

    // Attempted but silent: recorded once, never establishes recovery without a new call.
    let mut silent_table = table(calls);
    let mut silent_evening = hedvig_is_quiet(&mut silent_table);
    silent_table.until(&mut silent_evening, |evening, _| {
        evening.dozing(Seat::C).is_some()
    });
    silent_table.clients.stay_silent("hedvig-1");
    assert!(silent_evening.wake(Seat::C));
    silent_table.until(&mut silent_evening, |evening, _| {
        matches!(evening.dozing(Seat::C), Some(Dozing::NotWoken(_)))
    });
    let returning_lines = silent_table
        .sent
        .iter()
        .filter(|it| it.seat == Seat::C && it.words == GAME.returning)
        .count();
    assert_eq!(
        returning_lines, 1,
        "attempted returning line must be recorded once"
    );
}

/// If a `Start::Continued` restart (`Task::Begin`) is cancelled by `Became::Ended` before its
/// returning line is typed (`Running::begin` returns `Ok(false)`), neither a returning line nor a
/// second seat brief enters the record.
#[test]
fn ending_a_restarting_client_before_typing_logs_no_returning_line() {
    let mut table = table(calls);
    let mut evening = hedvig_is_quiet(&mut table);
    table.loses(&mut evening, "hedvig-1", Seat::C);
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::SessionEnded));

    let briefs_before = table
        .sent
        .iter()
        .filter(|it| it.seat == Seat::C && it.words.contains("Hedvig Storm plays patiently."))
        .count();
    assert_eq!(briefs_before, 1);

    {
        let mut seen = table.clients.seen.lock().unwrap();
        seen.begin_entered.remove("hedvig-1");
        seen.begin_waits.insert("hedvig-1".to_owned());
    }
    assert!(evening.wake(Seat::C));
    evening.pass(table.now, &mut table);
    table.waits_until(|table| {
        table
            .clients
            .seen
            .lock()
            .unwrap()
            .begin_entered
            .contains("hedvig-1")
    });

    // Crash the restarting client before `begin` types `GAME.returning`.
    table.clients.crash("hedvig-1");
    table.until(&mut evening, |evening, _| {
        matches!(evening.dozing(Seat::C), Some(Dozing::NotWoken(_)))
    });
    let Some(Dozing::NotWoken(Some(why))) = evening.dozing(Seat::C) else {
        panic!("expected NotWoken(Some), got {:?}", evening.dozing(Seat::C));
    };
    assert!(why.why.contains("has ended since"), "{why:?}");
    assert!(
        !table
            .sent
            .iter()
            .any(|it| it.seat == Seat::C && it.words == GAME.returning),
        "cancelled restart before typing must log no returning line: {:?}",
        table.sent
    );
    let briefs_after = table
        .sent
        .iter()
        .filter(|it| it.seat == Seat::C && it.words.contains("Hedvig Storm plays patiently."))
        .count();
    assert_eq!(
        briefs_after, briefs_before,
        "cancelled restart before typing must not log another seat brief"
    );
}

/// If a woken client calls the desk and settles its decision BEFORE `Task::GoOn` delivers
/// `Came::WentOn(WentOn::Told)` (clearing `played.attempt` first), the attempted returning line
/// still enters the record exactly once.
#[test]
fn prompt_call_beating_go_on_completion_still_logs_returning_line_once() {
    let mut table = table(calls);
    let mut evening = hedvig_is_quiet(&mut table);
    table.until(&mut evening, |evening, _| evening.dozing(Seat::C).is_some());
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::Silent));

    {
        let mut seen = table.clients.seen.lock().unwrap();
        seen.quiet.clear();
        seen.go_on_holds_after_play.insert("hedvig-1".to_owned());
    }
    assert!(evening.wake(Seat::C));
    // The woken client calls Desk and finishes the hand while `go_on` has not yet returned.
    table.until(&mut evening, |evening, _| {
        evening.dozing(Seat::C).is_none() && evening.waits_for() == WaitsFor::Deal
    });
    assert!(
        !table
            .sent
            .iter()
            .any(|it| it.seat == Seat::C && it.words == GAME.returning),
        "returning line should not have arrived before go_on returned"
    );

    // Now let `go_on` deliver `WentOn::Told` after `played.attempt` is already `None`.
    table.clients.release_go_on("hedvig-1");
    while !table
        .sent
        .iter()
        .any(|it| it.seat == Seat::C && it.words == GAME.returning)
    {
        table.wait();
        evening.pass(table.now, &mut table);
    }
    evening.pass(table.now, &mut table);
    let returning_lines = table
        .sent
        .iter()
        .filter(|it| it.seat == Seat::C && it.words == GAME.returning)
        .count();
    assert_eq!(
        returning_lines, 1,
        "attempted returning line must enter the record exactly once even after attempt cleared"
    );
}

/// If a fresh client calls the table before `Clients::start` finishes returning its `Running`
/// handle (as fresh Codex can), `LiveSeats` still attaches that handle to the sitting session and
/// logs its brief/opening line, so a later Wake calls `go_on` instead of trying to open a second
/// window.
#[test]
fn calling_before_start_returns_still_keeps_the_running_handle_for_wake() {
    let mut table = table(calls);
    {
        let mut seen = table.clients.seen.lock().unwrap();
        seen.calls_during_start.insert("hedvig-1".to_owned());
        seen.quiet.insert("hedvig-1".to_owned());
    }
    let mut hall = the_hall();
    table.arrive(&mut hall);
    let mut evening = sit_down(hall);
    table.until(&mut evening, |_, table| table.is_quiet(Seat::C));
    table.until(&mut evening, |evening, _| evening.dozing(Seat::C).is_some());
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::Silent));

    // Brief and opening line must still have entered the record.
    let sent_c: Vec<&str> = table
        .sent
        .iter()
        .filter(|it| it.seat == Seat::C)
        .map(|it| it.words.as_str())
        .collect();
    assert!(
        sent_c
            .iter()
            .any(|w| w.contains("Hedvig Storm plays patiently.")),
        "seat brief missing from record: {sent_c:?}"
    );
    assert!(
        sent_c.iter().any(|w| w.contains("The club is open:")),
        "opening line missing from record: {sent_c:?}"
    );

    // Waking the still-running session must use `go_on`, NOT `start` a second window.
    let starts_before = table.clients.started().len();
    table.clients.seen.lock().unwrap().quiet.clear();
    assert!(evening.wake(Seat::C));
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    assert_eq!(
        table.clients.started().len(),
        starts_before,
        "Wake on a running session must not call start() again"
    );
    assert_eq!(
        table.clients.seen.lock().unwrap().told_to_go_on,
        ["hedvig-1"]
    );
}
