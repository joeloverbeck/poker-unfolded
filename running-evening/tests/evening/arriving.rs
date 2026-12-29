//! Issue #94: from the club's hall to the first hand. The members arrive, are called again, take
//! their seats as they come and may say something, and nothing is dealt before all three have.

use std::collections::BTreeMap;
use std::time::Duration;

use poker_unfolded::{Action, Event, Seat};
use running_evening::{
    Absence, Arrival, Asks, Expression, Hall, Introduction, Line, News, Question, Refused, Reply,
    RunningEvening, State, To, TurnedAway, Unsayable, WaitsFor,
};

use crate::support::{
    Arrives, Scripted, YOU, calls, deck, introduction, seconds, sit_down, the_hall, to, until,
};

const OTHERS: [Seat; 3] = [Seat::B, Seat::C, Seat::D];

/// Everybody arrives at once, but for `seat`, who does so in this way.
fn all_but(seat: Seat, arrives: Arrives) -> Scripted {
    let mut seats = Scripted::new(1.0, calls);
    seats.arrives.insert(seat, arrives);
    seats
}

/// The member who comes to this seat where nobody else has been asked.
fn first(seat: Seat) -> (Seat, usize) {
    (seat, 0)
}

fn turned_away() -> TurnedAway {
    TurnedAway {
        why: "The door was locked.".to_owned(),
        remedy: "Unlock it, and call again.".to_owned(),
    }
}

/// Lets time pass in the hall, a tenth of a second at a time, up to `end`.
fn stay(hall: &mut Hall, seats: &mut Scripted, now: &mut Duration, end: f32) {
    while *now < seconds(end) {
        *now += Duration::from_millis(100);
        hall.pass(*now, seats);
    }
}

/// The same at the table. Every line is read as soon as it is on show.
fn sit(evening: &mut RunningEvening, seats: &mut Scripted, now: &mut Duration, end: f32) {
    while *now < seconds(end) {
        *now += Duration::from_millis(100);
        evening.pass(*now, seats);
        if let Some(line) = evening.unread().map(|line| line.number) {
            evening.read(line);
        }
    }
}

/// Whom each question was for and what it asked.
fn asked(seats: &Scripted) -> Vec<(Seat, Asks)> {
    let asked = seats.asked.iter();
    asked
        .map(|question| (question.seat, question.asks))
        .collect()
}

fn takes_a_seat(question: &Question) -> bool {
    question.asks == Asks::TakeSeat
}

/// The chips in pots and in front of everybody, all together.
fn chips(evening: &RunningEvening) -> u32 {
    let view = evening.view();
    view.pot.total() + view.members.values().map(|it| it.stack).sum::<u32>()
}

// ---- In the hall ----

#[test]
fn each_member_is_on_the_way_until_they_arrive() {
    let mut seats = all_but(Seat::D, Arrives::After(seconds(30.0)));
    let (mut hall, mut now) = (the_hall(), Duration::ZERO);
    for seat in OTHERS {
        assert_eq!(
            hall.arrival(seat),
            Arrival::OnTheWay,
            "{seat:?} before time passes"
        );
    }
    hall.pass(now, &mut seats);
    let states = OTHERS.map(|seat| hall.arrival(seat));
    assert_eq!(states, [Arrival::Here, Arrival::Here, Arrival::OnTheWay]);
    assert_eq!(hall.due(&seats), Some(seconds(30.0)), "when Dorn comes");
    stay(&mut hall, &mut seats, &mut now, 29.9);
    assert_eq!(hall.arrival(Seat::D), Arrival::OnTheWay);
    stay(&mut hall, &mut seats, &mut now, 30.0);
    assert_eq!(hall.arrival(Seat::D), Arrival::Here);
    assert_eq!(hall.due(&seats), None, "nothing else is to come");
    assert_eq!(seats.called, OTHERS.map(first), "each was called once");
    assert!(seats.asked.is_empty(), "nobody was asked anything");
}

#[test]
fn whoever_has_not_arrived_after_two_minutes_is_unable_to_come() {
    let mut seats = all_but(Seat::C, Arrives::Never);
    let (mut hall, mut now) = (the_hall(), Duration::ZERO);
    hall.pass(now, &mut seats);
    assert_eq!(hall.due(&seats), Some(seconds(120.0)));
    stay(&mut hall, &mut seats, &mut now, 119.9);
    assert_eq!(hall.arrival(Seat::C), Arrival::OnTheWay);
    stay(&mut hall, &mut seats, &mut now, 120.0);
    assert_eq!(
        hall.arrival(Seat::C),
        Arrival::UnableToCome(Absence::NotInTime)
    );
    stay(&mut hall, &mut seats, &mut now, 600.0);
    assert_eq!(
        seats.called,
        OTHERS.map(first),
        "nothing calls them again by itself"
    );
    assert_eq!(hall.due(&seats), None);
}

#[test]
fn whoever_is_refused_is_unable_to_come_at_once_with_the_reason() {
    let mut seats = all_but(Seat::B, Arrives::TurnedAway(turned_away()));
    let mut hall = the_hall();
    hall.pass(Duration::ZERO, &mut seats);
    let why = Absence::TurnedAway(turned_away());
    assert_eq!(hall.arrival(Seat::B), Arrival::UnableToCome(why));
}

#[test]
fn calling_again_makes_one_more_attempt() {
    let mut seats = all_but(Seat::D, Arrives::WhenCalledAgain(turned_away()));
    let (mut hall, mut now) = (the_hall(), Duration::ZERO);
    assert!(!hall.call_again(Seat::D), "they are on the way");
    hall.pass(now, &mut seats);
    assert!(!hall.call_again(Seat::B), "they are here");
    assert!(hall.call_again(Seat::D));
    assert_eq!(hall.arrival(Seat::D), Arrival::OnTheWay);
    assert!(
        !hall.call_again(Seat::D),
        "a second press calls nobody twice"
    );
    assert_eq!(
        hall.due(&seats),
        Some(now),
        "they are called as soon as time passes"
    );
    stay(&mut hall, &mut seats, &mut now, 0.1);
    assert_eq!(hall.arrival(Seat::D), Arrival::Here);
    assert_eq!(
        seats.called,
        [Seat::B, Seat::C, Seat::D, Seat::D].map(first)
    );
}

#[test]
fn a_new_attempt_has_two_minutes_of_its_own() {
    let mut seats = all_but(Seat::D, Arrives::Never);
    let (mut hall, mut now) = (the_hall(), Duration::ZERO);
    hall.pass(now, &mut seats);
    stay(&mut hall, &mut seats, &mut now, 150.0);
    assert!(hall.call_again(Seat::D));
    stay(&mut hall, &mut seats, &mut now, 270.0);
    assert_eq!(hall.arrival(Seat::D), Arrival::OnTheWay);
    stay(&mut hall, &mut seats, &mut now, 270.1);
    assert_eq!(
        hall.arrival(Seat::D),
        Arrival::UnableToCome(Absence::NotInTime)
    );
}

/// A member who comes late is here all the same, as an answer that comes late still counts.
#[test]
fn whoever_arrives_after_all_is_here() {
    let mut seats = all_but(Seat::D, Arrives::After(seconds(130.0)));
    let (mut hall, mut now) = (the_hall(), Duration::ZERO);
    hall.pass(now, &mut seats);
    stay(&mut hall, &mut seats, &mut now, 129.9);
    assert_eq!(
        hall.arrival(Seat::D),
        Arrival::UnableToCome(Absence::NotInTime)
    );
    stay(&mut hall, &mut seats, &mut now, 130.0);
    assert_eq!(hall.arrival(Seat::D), Arrival::Here);
}

/// Bram and Edda share the left seat, and Bram comes unless Edda is asked.
fn a_seat_for_two() -> Hall {
    let edda = Introduction::new("Edda", "Edda keeps the score in ink.").expect("an introduction");
    let [bram, calla, dorn] = OTHERS.map(introduction);
    Hall::open(YOU, [vec![bram, edda], vec![calla], vec![dorn]])
}

/// Issue #153: "The new member is called at once and has the usual two minutes from then", and
/// "the other two stay as they are".
#[test]
fn whoever_is_asked_instead_is_called_with_two_minutes_of_their_own() {
    let mut seats = all_but(Seat::B, Arrives::Never);
    let (mut hall, mut now) = (a_seat_for_two(), Duration::ZERO);
    stay(&mut hall, &mut seats, &mut now, 30.0);
    assert_eq!((hall.tonight(Seat::B), hall.tonight(Seat::C)), (0, 0));
    assert!(!hall.ask_instead(Seat::B, 0), "he comes already");
    assert!(!hall.ask_instead(Seat::B, 2), "nobody else sits there");
    assert!(hall.ask_instead(Seat::B, 1));
    assert_eq!(hall.tonight(Seat::B), 1);
    assert_eq!(hall.arrival(Seat::B), Arrival::OnTheWay);
    assert_eq!(hall.due(&seats), Some(now), "called as soon as time passes");
    hall.pass(now, &mut seats);
    let called = [(Seat::B, 0), (Seat::C, 0), (Seat::D, 0), (Seat::B, 1)];
    assert_eq!(seats.called, called);
    assert_eq!(hall.arrival(Seat::C), Arrival::Here);

    stay(&mut hall, &mut seats, &mut now, 149.9);
    assert_eq!(hall.arrival(Seat::B), Arrival::OnTheWay);
    stay(&mut hall, &mut seats, &mut now, 150.0);
    let late = Arrival::UnableToCome(Absence::NotInTime);
    assert_eq!(hall.arrival(Seat::B), late);
    assert!(hall.call_again(Seat::B));
    hall.pass(now, &mut seats);
    assert_eq!(seats.called.last(), Some(&(Seat::B, 1)), "Edda, not Bram");
    assert!(hall.ask_instead(Seat::B, 0));
    hall.pass(now, &mut seats);
    assert_eq!(seats.called.last(), Some(&(Seat::B, 0)), "and Bram again");
}

// ---- Taking a seat ----

/// Issue #153: "Whoever sits there is told of the company that really came."
#[test]
fn whoever_was_asked_instead_sits_at_the_table() {
    let mut seats = Scripted::new(1.0, calls);
    let (mut hall, mut now) = (a_seat_for_two(), Duration::ZERO);
    hall.pass(now, &mut seats);
    assert!(hall.ask_instead(Seat::B, 1));
    let mut evening = sit_down(hall);
    evening.pass(now, &mut seats);
    assert_eq!(evening.view().members[&Seat::B].name, "Edda");
    let questions = asked(&seats);
    assert_eq!(questions.len(), 3, "{questions:?}");
    for question in &seats.asked {
        assert_eq!(question.introductions[&Seat::B].name(), "Edda");
    }
    // She dozes off over it, and is called to her seat once more.
    seats.coming.clear();
    sit(&mut evening, &mut seats, &mut now, 130.0);
    assert!(evening.wake(Seat::B));
    evening.pass(now, &mut seats);
    let called = seats.called.iter().filter(|(seat, _)| *seat == Seat::B);
    assert_eq!(called.map(|(_, who)| *who).collect::<Vec<_>>(), [0, 1, 1]);
}

/// Issue #85: "I sit down. Casimir isn't here yet." Then "Lucian and Hedvig get all four
/// introductions and nothing else about me. Nothing is dealt. No seat had been asked anything
/// before I sat down."
#[test]
fn whoever_is_here_is_asked_all_at_once_with_the_four_introductions() {
    let mut seats = all_but(Seat::D, Arrives::After(seconds(60.0)));
    let (mut hall, mut now) = (the_hall(), Duration::ZERO);
    hall.pass(now, &mut seats);
    stay(&mut hall, &mut seats, &mut now, 20.0);
    assert!(seats.asked.is_empty(), "before the owner sat down");

    let mut evening = sit_down(hall);
    evening.pass(now, &mut seats);
    let both = [(Seat::B, Asks::TakeSeat), (Seat::C, Asks::TakeSeat)];
    assert_eq!(asked(&seats), both, "both in one moment");
    let four: BTreeMap<Seat, _> = [YOU, Seat::B, Seat::C, Seat::D]
        .map(|seat| (seat, introduction(seat)))
        .into();
    for question in &seats.asked {
        assert_eq!(question.introductions, four);
        assert!(question.since.is_empty() && question.said.is_empty());
        let view = &question.view;
        assert_eq!((view.moment.hand, view.moment.position), (1, 0));
        assert!(view.history.is_empty() && view.private_cards.is_none());
        let away = OTHERS.into_iter().filter(|seat| *seat != question.seat);
        assert_eq!(
            question.awaited,
            away.collect(),
            "the others are not seated yet"
        );
    }

    // Everybody takes their seat and has nothing to say, and still nothing is dealt.
    sit(&mut evening, &mut seats, &mut now, 59.0);
    assert_eq!(evening.waits_for(), WaitsFor::Arrivals);
    assert_eq!(evening.arrival(Seat::B), Arrival::Seated);
    assert_eq!(evening.arrival(Seat::D), Arrival::OnTheWay);
    assert_eq!(evening.view().moment.position, 0);
    let dealt = evening
        .view()
        .members
        .values()
        .any(|it| it.holds_concealed_cards);
    assert!(!dealt && evening.view().private_cards.is_none());
}

/// Issue #85: "Casimir arrives." Then "Hand 1 is dealt with 1 and 2 posted and 800 in chips and
/// pots together."
#[test]
fn the_first_hand_is_dealt_once_the_last_has_taken_their_seat() {
    let mut seats = all_but(Seat::D, Arrives::After(seconds(60.0)));
    let (mut evening, mut now) = (sit_down(the_hall()), Duration::ZERO);
    evening.pass(now, &mut seats);
    sit(&mut evening, &mut seats, &mut now, 59.9);
    seats.asked.clear();
    sit(&mut evening, &mut seats, &mut now, 60.0);
    assert_eq!(asked(&seats), [(Seat::D, Asks::TakeSeat)], "as they come");
    assert_eq!(seats.last().introductions.len(), 4);
    assert!(seats.last().awaited.is_empty(), "the other two sit there");
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().decision.is_some()
    });
    let posted = evening
        .view()
        .history
        .iter()
        .filter_map(|event| match event {
            Event::BlindPosted { amount, .. } => Some(*amount),
            _ => None,
        });
    assert_eq!(posted.collect::<Vec<_>>(), [1, 2]);
    assert_eq!(evening.view().moment.hand, 1);
    assert_eq!(chips(&evening), 800);
    let asks: Vec<_> = asked(&seats).into_iter().take(2).collect();
    assert_eq!(asks, [(Seat::D, Asks::TakeSeat), (Seat::D, Asks::Speak)]);
    assert_eq!(evening.arrival(Seat::D), Arrival::Seated);
}

#[test]
fn taking_a_seat_brings_no_line() {
    let mut seats = Scripted::new(1.0, calls);
    seats.wait = None;
    let mut evening = sit_down(the_hall());
    evening.pass(Duration::ZERO, &mut seats);
    let question = seats.asked[0].clone();
    let line = Line {
        to: To::Table,
        words: "Good evening.".to_owned(),
        expression: Expression::AtEase,
    };
    let mut answer = to(&question, Reply::TakeSeat);
    answer.line = Some(line);
    seats.coming.push((seconds(1.0), answer));
    seats
        .coming
        .push((seconds(2.0), to(&question, Reply::Speak)));
    seats
        .coming
        .push((seconds(3.0), to(&question, Reply::TakeSeat)));
    let mut now = Duration::ZERO;
    sit(&mut evening, &mut seats, &mut now, 2.0);
    let why: Vec<Refused> = seats.refused.iter().map(|(_, why)| *why).collect();
    assert_eq!(why, [Refused::NotWhatWasAsked; 2]);
    assert!(evening.said().is_empty());
    assert_eq!(
        evening.arrival(Seat::B),
        Arrival::TakingTheirSeat(State::Thinking)
    );
    sit(&mut evening, &mut seats, &mut now, 3.0);
    assert_eq!(
        evening.arrival(Seat::B),
        Arrival::Seated,
        "the question was still open"
    );
}

#[test]
fn a_seat_can_only_be_taken_by_whom_it_was_asked_of() {
    let mut seats = Scripted::new(1.0, calls);
    seats.wait = None;
    let mut evening = sit_down(the_hall());
    evening.pass(Duration::ZERO, &mut seats);
    let mut answer = to(&seats.asked[0], Reply::TakeSeat);
    answer.seat = Seat::C;
    seats.coming.push((seconds(1.0), answer));
    let mut now = Duration::ZERO;
    sit(&mut evening, &mut seats, &mut now, 1.0);
    assert_eq!(seats.refused[0].1, Refused::NotAskedOfYou);
    for seat in [Seat::B, Seat::C] {
        let thinking = Arrival::TakingTheirSeat(State::Thinking);
        assert_eq!(evening.arrival(seat), thinking, "{seat:?}");
    }
}

/// Nobody's seat is taken for them, however long they are silent.
#[test]
fn whoever_is_silent_at_their_seat_is_seen_to_doze_off_and_can_still_answer() {
    let mut seats = Scripted::new(1.0, calls);
    seats.wait = None;
    let (mut evening, mut now) = (sit_down(the_hall()), Duration::ZERO);
    evening.pass(now, &mut seats);
    assert_eq!(evening.due(&seats), Some(seconds(120.0)));
    sit(&mut evening, &mut seats, &mut now, 500.0);
    assert_eq!(
        evening.arrival(Seat::C),
        Arrival::TakingTheirSeat(State::DozedOff)
    );
    assert_eq!(evening.view().moment.position, 0);
    let answers = seats
        .asked
        .iter()
        .map(|it| (seconds(501.0), to(it, Reply::TakeSeat)));
    seats.coming = answers.collect();
    seats.wait = Some(seconds(1.0));
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().decision.is_some()
    });
}

#[test]
fn whoever_cannot_come_can_be_called_again_from_the_table() {
    let mut seats = all_but(Seat::D, Arrives::WhenCalledAgain(turned_away()));
    let (mut evening, mut now) = (sit_down(the_hall()), Duration::ZERO);
    evening.pass(now, &mut seats);
    sit(&mut evening, &mut seats, &mut now, 30.0);
    let why = Absence::TurnedAway(turned_away());
    assert_eq!(evening.arrival(Seat::D), Arrival::UnableToCome(why));
    assert_eq!(evening.waits_for(), WaitsFor::Arrivals);
    assert!(evening.call_again(Seat::D));
    assert!(!evening.call_again(Seat::B), "they sit at the table");
    assert_eq!(evening.due(&seats), Some(now));
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().decision.is_some()
    });
    assert!(!evening.call_again(Seat::D));
}

/// Whoever is turned away while they are asked to sit down is no longer here.
#[test]
fn whoever_is_turned_away_at_their_seat_is_asked_afresh_when_they_come_back() {
    let mut seats = Scripted::new(1.0, calls);
    seats.wait = None;
    let (mut evening, mut now) = (sit_down(the_hall()), Duration::ZERO);
    evening.pass(now, &mut seats);
    let first = seats.asked[2].clone();
    let away = News::TurnedAway(turned_away());
    seats.news.push((seconds(5.0), Seat::D, away));
    sit(&mut evening, &mut seats, &mut now, 5.1);
    assert_eq!(seats.withdrawn, [first.number]);
    seats
        .coming
        .push((seconds(6.0), to(&first, Reply::TakeSeat)));
    sit(&mut evening, &mut seats, &mut now, 6.0);
    assert_eq!(seats.refused[0].1, Refused::NotOpen);
    evening.call_again(Seat::D);
    sit(&mut evening, &mut seats, &mut now, 7.0);
    let last = seats.last();
    assert_eq!((last.seat, last.asks), (Seat::D, Asks::TakeSeat));
    assert_ne!(last.number, first.number);
}

// ---- Saying something on the way to the first hand ----

fn greets(question: &Question) -> Option<Line> {
    (question.asks == Asks::Speak).then(|| Line {
        to: To::Table,
        words: "Good evening, everybody.".to_owned(),
        expression: Expression::Sincere,
    })
}

#[test]
fn each_in_turn_may_say_something_before_the_first_hand() {
    let mut seats = Scripted::new(1.0, calls);
    seats.says = greets;
    let (mut evening, mut now) = (sit_down(the_hall()), Duration::ZERO);
    evening.pass(now, &mut seats);
    for (count, seat) in OTHERS.into_iter().enumerate() {
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.unread().is_some()
        });
        let line = evening.unread().expect("a line").clone();
        assert_eq!((line.by, line.at.position), (seat, 0));
        assert_eq!(evening.waits_for(), WaitsFor::Reading);
        let asked = asked(&seats)
            .into_iter()
            .filter(|(_, asks)| *asks == Asks::Speak);
        assert_eq!(asked.count(), count + 1, "one after another");
        now += seconds(600.0);
        evening.pass(now, &mut seats);
        assert_eq!(
            evening.view().moment.position,
            0,
            "nothing is dealt over a line"
        );
        evening.read(line.number);
    }
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().decision.is_some()
    });
    assert_eq!(evening.said().len(), 3, "each had one chance");
}

/// Whoever is next to decide in the hand that waits has their chance like the others.
#[test]
fn the_first_to_decide_has_their_chance_too() {
    for number in 0..8 {
        let mut seats = Scripted::new(1.0, calls);
        seats.says = greets;
        let (mut evening, mut now) = (
            the_hall().sit_down(introduction(YOU), deck(number), deck(9)),
            Duration::ZERO,
        );
        while evening.view().decision.is_none() {
            evening.pass(now, &mut seats);
            now += seconds(0.1);
            if let Some(line) = evening.unread().map(|line| line.number) {
                evening.read(line);
            }
        }
        assert_eq!(evening.said().len(), 3, "with the button of seed {number}");
    }
}

/// Issue #85: after a line that begins an exchange, members say at most two more.
#[test]
fn an_exchange_on_arriving_ends_and_leaves_the_others_their_chance() {
    let mut seats = all_but(Seat::D, Arrives::After(seconds(60.0)));
    // Bram and Calla would go on for ever.
    seats.says = |question| {
        let to = match question.seat {
            Seat::B => Seat::C,
            Seat::C => Seat::B,
            _ => Seat::B,
        };
        (question.asks == Asks::Speak).then(|| Line {
            to: To::Member(to),
            words: "And you?".to_owned(),
            expression: Expression::Smug,
        })
    };
    let (mut evening, mut now) = (sit_down(the_hall()), Duration::ZERO);
    evening.pass(now, &mut seats);
    let by = |evening: &RunningEvening| -> Vec<Seat> {
        evening.said().iter().map(|line| line.by).collect()
    };
    sit(&mut evening, &mut seats, &mut now, 59.0);
    assert_eq!(
        by(&evening),
        [Seat::B, Seat::C, Seat::B],
        "one line and two more"
    );
    sit(&mut evening, &mut seats, &mut now, 90.0);
    let then = [Seat::D, Seat::B, Seat::C];
    assert_eq!(by(&evening)[3..6], then, "Dorn begins one of his own");
    assert_eq!(evening.view().moment.hand, 1);
    assert!(
        evening.view().moment.position > 0,
        "and then the hand is dealt"
    );
}

#[test]
fn nobody_can_speak_to_somebody_who_is_not_there_yet() {
    let mut seats = all_but(Seat::D, Arrives::Never);
    seats.says = |question| {
        (question.asks == Asks::Speak && question.seat == Seat::B).then(|| Line {
            to: To::Member(Seat::D),
            words: "Sit down, Dorn.".to_owned(),
            expression: Expression::AtEase,
        })
    };
    let (mut evening, mut now) = (sit_down(the_hall()), Duration::ZERO);
    evening.pass(now, &mut seats);
    sit(&mut evening, &mut seats, &mut now, 10.0);
    assert_eq!(seats.refused[0].1, Refused::Unsayable(Unsayable::ToNobody));
    let speaks = seats.asked.iter().find(|it| it.asks == Asks::Speak);
    assert_eq!(
        speaks.expect("Bram is asked").awaited,
        [Seat::D].into(),
        "they were told"
    );
}

#[test]
fn the_owner_can_talk_with_whoever_is_there() {
    let mut seats = all_but(Seat::D, Arrives::After(seconds(60.0)));
    let (mut evening, mut now) = (sit_down(the_hall()), Duration::ZERO);
    evening.say("Is anybody here?", None).expect("words");
    evening.pass(now, &mut seats);
    sit(&mut evening, &mut seats, &mut now, 20.0);
    seats.asked.clear();
    seats.says = greets;
    evening.say("Is Dorn coming, Calla?", None).expect("words");
    sit(&mut evening, &mut seats, &mut now, 25.0);
    assert_eq!(
        asked(&seats),
        [(Seat::C, Asks::Speak)],
        "whoever was named, and nobody else"
    );
    let heard: Vec<&str> = seats.last().said.iter().map(|it| &it.words[..]).collect();
    assert_eq!(
        heard,
        ["Is Dorn coming, Calla?"],
        "Calla was not there for the first"
    );
    // Dorn is named, and is not there to answer.
    seats.asked.clear();
    evening.say("Dorn, where are you?", None).expect("words");
    sit(&mut evening, &mut seats, &mut now, 30.0);
    assert_ne!(seats.asked[0].seat, Seat::D);
    // He is told nothing of what was said before he came.
    sit(&mut evening, &mut seats, &mut now, 60.0);
    let last = seats
        .asked
        .iter()
        .find(|it| it.seat == Seat::D)
        .expect("Dorn is asked");
    assert!(takes_a_seat(last) && last.said.is_empty());
}

/// The owner's words cost nobody the chance that they still have.
#[test]
fn the_owners_words_leave_everybody_their_chance() {
    let mut seats = Scripted::new(1.0, calls);
    seats.says = greets;
    let (mut evening, mut now) = (sit_down(the_hall()), Duration::ZERO);
    evening.pass(now, &mut seats);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    evening
        .say("Good evening, Dorn.", evening.unread().map(|it| it.number))
        .expect("words");
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.said().len() == 4
            || evening.view().decision.is_some()
            || evening.unread().is_some_and(|it| it.by == Seat::D)
    });
    assert_eq!(evening.unread().map(|it| it.by), Some(Seat::D));
    evening.read(3);
    sit(&mut evening, &mut seats, &mut now, 60.0);
    let by: Vec<Seat> = evening.said().iter().map(|line| line.by).collect();
    assert_eq!(by, [Seat::B, YOU, Seat::D, Seat::C]);
}

// ---- Holding and leaving ----

#[test]
fn while_the_table_is_held_people_arrive_and_nobody_is_asked() {
    let mut seats = all_but(Seat::D, Arrives::After(seconds(10.0)));
    let (mut evening, mut now) = (sit_down(the_hall()), Duration::ZERO);
    evening.hold(true);
    evening.pass(now, &mut seats);
    sit(&mut evening, &mut seats, &mut now, 20.0);
    assert!(seats.asked.is_empty());
    assert_eq!(evening.arrival(Seat::D), Arrival::Here);
    assert_eq!(evening.due(&seats), None);
    evening.hold(false);
    assert_eq!(evening.due(&seats), Some(now));
    evening.pass(now, &mut seats);
    assert_eq!(asked(&seats), OTHERS.map(|seat| (seat, Asks::TakeSeat)));
}

#[test]
fn leaving_before_the_first_hand_counts_whoever_sat_down_and_no_hand() {
    let mut seats = all_but(Seat::D, Arrives::Never);
    let (mut evening, mut now) = (sit_down(the_hall()), Duration::ZERO);
    evening.pass(now, &mut seats);
    evening.pass(seconds(0.5), &mut seats);
    now += seconds(0.5);
    let open: Vec<u32> = seats.asked.iter().map(|it| it.number).collect();
    evening.end();
    assert_eq!(evening.waits_for(), WaitsFor::Nothing);
    evening.pass(now, &mut seats);
    assert_eq!(seats.withdrawn, open, "nobody is waited for any more");
    let ending = evening.ending().expect("it is over");
    assert_eq!(ending.unfinished, None, "there was no hand to finish");
    assert_eq!(ending.accounts.keys().copied().collect::<Vec<_>>(), [YOU]);
    assert_eq!(ending.accounts[&YOU].net(), Some(0));
    assert!(ending.left.is_empty());
    assert_eq!(evening.due(&seats), None);

    let (mut evening, mut now) = (sit_down(the_hall()), Duration::ZERO);
    let mut seats = all_but(Seat::D, Arrives::Never);
    evening.pass(now, &mut seats);
    sit(&mut evening, &mut seats, &mut now, 10.0);
    evening.end();
    let ending = evening.ending().expect("it is over");
    let sat_down = [YOU, Seat::B, Seat::C];
    assert_eq!(
        ending.accounts.keys().copied().collect::<Vec<_>>(),
        sat_down
    );
    assert_eq!(
        evening.standings().keys().copied().collect::<Vec<_>>(),
        sat_down
    );
}

#[test]
fn an_evening_from_the_hall_goes_on_as_any_other() {
    let mut seats = Scripted::new(1.0, calls);
    let (mut evening, mut now) = (sit_down(the_hall()), Duration::ZERO);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    let decision = evening.view().decision.expect("the owner's").moment;
    evening
        .submit(decision, Action::Fold)
        .expect("a legal action");
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().settlement.is_some() && evening.waits_for() == WaitsFor::Deal
    });
    assert!(evening.deal(1, deck(3)));
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().moment.hand == 2
    });
    assert!(seats.refused.is_empty() || crate::support::only_words_came_late(&seats));
}
