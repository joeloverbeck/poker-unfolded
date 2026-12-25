//! What the members say, and how it waits for the owner.
//!
//! Issue #88 and the "Talk" section of spec #85 say who may speak, when and for how long.

use std::time::Duration;

use poker_unfolded::{Action, Event, Moment, Seat, Seed};
use running_evening::{
    Afterwards, Answer, Expression, Line, Question, Refused, Reply, RunningEvening, To, Unsayable,
    WaitsFor,
};

use crate::support::{Scripted, act, calls, evening, folds, seconds, to, to_the_end, until};

fn line(to: To, words: &str) -> Line {
    Line {
        to,
        words: words.to_owned(),
        expression: Expression::Sly,
    }
}

/// C, who acts first with the button at D, says something with every action.
fn calla_talks(question: &Question) -> Option<Line> {
    (question.seat == Seat::C).then(|| line(To::Table, "Quiet tonight."))
}

fn your_decision(evening: &RunningEvening, _: &Scripted) -> bool {
    evening.waits_for() == WaitsFor::YourDecision
}

fn waits_to_be_read(evening: &RunningEvening, _: &Scripted) -> bool {
    evening.unread().is_some()
}

/// Issue #88: "It names whom it is said to and carries an expression that the member chose. The
/// action and its line appear together. The expression stays with its line." C calls at 6 seconds.
#[test]
fn an_action_and_its_line_appear_together() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = calla_talks;
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        let last = evening.view().history.last();
        let called = matches!(last, Some(Event::Acted { seat: Seat::C, .. }));
        assert_eq!(called, evening.unread().is_some());
        called
    });
    let said = evening.unread().expect("a line").clone();
    assert_eq!(
        (
            said.number,
            said.by,
            said.to,
            &said.words[..],
            said.expression,
            said.at
        ),
        (
            1,
            Seat::C,
            To::Table,
            "Quiet tonight.",
            Some(Expression::Sly),
            evening.view().moment
        )
    );
    assert_eq!(evening.said(), [said]);
}

/// "Play stops at it. Until it is read, nobody is asked for anything and no line lies behind it.
/// It never expires." D is next.
#[test]
fn play_stops_at_a_line_until_it_is_read() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = calla_talks;
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    let (shown, asked) = (evening.view().clone(), seats.asked.len());
    for later in [0.0, 1.0, 100.0, 40_000.0] {
        evening.pass(now + seconds(later), &mut seats);
        assert_eq!(evening.waits_for(), WaitsFor::Reading);
        assert_eq!(evening.view(), &shown);
        assert_eq!(seats.asked.len(), asked);
        assert_eq!(evening.due(&seats), None);
    }
    let number = evening.unread().expect("a line").number;
    assert!(evening.read(number));
    assert_eq!(evening.unread(), None);
    assert_eq!(
        evening.view(),
        &shown,
        "reading touches no chip and no card"
    );
    evening.pass(now + seconds(40_000.0), &mut seats);
    assert_eq!(seats.last().seat, Seat::D);
}

/// Goes on from the line on show.
fn read_on(evening: &mut RunningEvening) {
    let number = evening.unread().expect("a line").number;
    assert!(evening.read(number));
}

/// An evening in which C has just called and said something, and what is said about it.
fn a_line_on_show() -> (RunningEvening, Scripted, Duration) {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = calla_talks;
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    (evening, seats, now)
}

/// Answer 9 of spec #85: "At most 200 characters, in letters that the window's typeface can draw,
/// and with no email address in it. A longer one is refused with the reason". Issue #88: "Any
/// other is refused with the reason, together with its action."
#[test]
fn a_line_that_may_not_be_said_is_refused_with_its_action() {
    let e_mail = |words: &str| (words.to_owned(), Unsayable::EmailAddress);
    let undrawable = |words: &str, letter| (words.to_owned(), Unsayable::NotInTheTypeface(letter));
    let refused = [
        ("é".repeat(201), Unsayable::TooLong { characters: 201 }),
        e_mail("Write to dorn@example.com, if you must."),
        e_mail("dorn.at-the.club+cards@post.example"),
        e_mail("d@localhost"),
        undrawable("Two pair 🂡", '🂡'),
        undrawable("一", '一'),
        undrawable("One.\nTwo.", '\n'),
        undrawable("In\u{200b}visible", '\u{200b}'),
        (String::new(), Unsayable::NoWords),
        ("  \u{a0} ".to_owned(), Unsayable::NoWords),
    ];
    for (words, why) in refused {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, |_, seats| {
            !seats.asked.is_empty()
        });
        let shown = evening.view().clone();
        let question = seats.last().clone();
        let answer = Answer {
            line: Some(line(To::Table, &words)),
            ..to(&question, Reply::Act(Action::Call))
        };
        seats.coming = vec![(now, answer.clone())];
        evening.pass(now, &mut seats);
        assert_eq!(seats.refused, [(answer, Refused::Unsayable(why))]);
        now += seconds(10.0);
        evening.pass(now, &mut seats);
        assert_eq!((evening.view(), evening.said()), (&shown, &[][..]));

        // The question stays open, and the same action counts without that line.
        seats.coming = vec![(now, to(&question, Reply::Act(Action::Call)))];
        evening.pass(now, &mut seats);
        assert_eq!(evening.view().history.len(), shown.history.len() + 1);
    }
}

#[test]
fn a_line_may_have_200_characters_in_any_letters_of_the_typeface() {
    for words in [
        &"é".repeat(200)[..],
        "“Señor Dörfler” — naïve… or Łukasz’s Жёлтый? 1/2 × 200 €!",
        "See you @ the bar, 3 @ most.",
    ] {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, |_, seats| {
            !seats.asked.is_empty()
        });
        let answer = Answer {
            line: Some(line(To::Table, words)),
            ..to(seats.last(), Reply::Act(Action::Call))
        };
        seats.coming = vec![(now, answer)];
        // The big blind has had its time by then.
        evening.pass(now + seconds(2.0), &mut seats);
        assert_eq!(evening.unread().map(|said| &said.words[..]), Some(words));
    }
}

/// A line names a listener who is there and who is somebody else. C has gone home.
#[test]
fn a_line_is_said_to_somebody_at_the_table() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, folds);
    seats.means = |view| (view.seat == Seat::C).then_some(Afterwards::Leave);
    let mut now = seconds(0.0);
    to_the_end(&mut evening, &mut seats, &mut now, folds);
    assert!(evening.deal(1, Seed::recorded(1)));
    // With three at the table the owner acts first.
    until(&mut evening, &mut seats, &mut now, your_decision);
    act(&mut evening, calls);
    evening.pass(now, &mut seats);
    let question = seats.last().clone();
    for (listener, may) in [(Seat::C, false), (question.seat, false), (Seat::A, true)] {
        let answer = Answer {
            line: Some(line(To::Member(listener), "Cold hands?")),
            ..to(&question, Reply::Act(Action::Fold))
        };
        seats.refused.clear();
        seats.coming = vec![(now, answer.clone())];
        evening.pass(now, &mut seats);
        let nobody = (answer, Refused::Unsayable(Unsayable::ToNobody));
        assert_eq!(seats.refused.contains(&nobody), !may, "to {listener:?}");
        now += seconds(1.0);
        evening.pass(now, &mut seats);
        assert_eq!(evening.unread().is_some(), may, "to {listener:?}");
    }
}

/// "The owner goes on by button or Space, replies, or makes a legal action at their turn. A
/// refused action leaves the line unread." D speaks and A decides.
#[test]
fn a_legal_action_reads_the_line_and_a_refused_one_does_not() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = |question| (question.seat == Seat::D).then(|| line(To::Table, "Well?"));
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    assert_eq!(evening.waits_for(), WaitsFor::YourDecision);
    let decision = evening.view().decision.expect("A decides").moment;
    let shown = evening.view().clone();
    for (when, action) in [
        (decision, Action::Check),
        (decision, Action::Raise { to: 3 }),
        (
            Moment {
                position: 3,
                ..decision
            },
            Action::Call,
        ),
    ] {
        assert!(evening.submit(when, action).is_err());
        assert_eq!(evening.unread().map(|it| it.number), Some(1), "{action:?}");
        assert_eq!(evening.view(), &shown);
    }
    evening
        .submit(decision, Action::Call)
        .expect("a legal call");
    assert_eq!(evening.unread(), None);
    assert_eq!(evening.said().len(), 1);
}

/// Reading a line that is not on show does nothing, such as with a press that comes twice.
#[test]
fn only_the_line_on_show_can_be_read() {
    let (mut evening, mut seats, mut now) = a_line_on_show();
    assert!(!evening.read(0));
    assert!(!evening.read(2));
    assert!(evening.unread().is_some());
    read_on(&mut evening);
    assert!(!evening.read(1));
    seats.says = |_| Some(line(To::Table, "And another."));
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    assert!(!evening.read(1));
    assert_eq!(evening.unread().map(|it| it.number), Some(2));
}

/// "An answer that arrives while Help, a pause or a line holds play is neither lost nor shown
/// early, and nobody after it is asked."
#[test]
fn a_line_that_comes_while_the_evening_is_held_waits_unseen() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = calla_talks;
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        !seats.asked.is_empty()
    });
    evening.hold(true);
    let shown = evening.view().clone();
    for _ in 0..3 {
        now += seconds(60.0);
        evening.pass(now, &mut seats);
        assert_eq!((evening.view(), evening.said()), (&shown, &[][..]));
        assert_eq!((seats.asked.len(), evening.due(&seats)), (1, None));
    }
    evening.hold(false);
    evening.pass(now, &mut seats);
    assert_eq!(evening.unread().map(|it| it.by), Some(Seat::C));
    assert_eq!(evening.view().history.len(), shown.history.len() + 1);
}
