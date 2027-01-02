//! What the members say, and how it waits for the owner.
//!
//! Issue #88 and the "Talk" section of spec #85 say who may speak, when and for how long.

use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Event, Moment, Refusal, Seat, Seed};
use running_evening::{
    Afterwards, Answer, Asks, CameWith, Draft, Expression, Invitation, Line, NotPlaced, Noted,
    Question, Refused, Reply, RunningEvening, Seen, State, To, Unsayable, WaitsFor,
};

use crate::support::{
    Says, Scripted, act, all_in, calls, dealt, diagnostic_deal, evening, everybody_always_talks,
    folds, seconds, to, to_the_end, until, varies,
};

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
            &said.to,
            &said.words[..],
            said.expression,
            said.at
        ),
        (
            1,
            Seat::C,
            &To::Table,
            "Quiet tonight.",
            Some(Expression::Sly),
            evening.view().moment
        )
    );
    assert_eq!(evening.said(), [said]);
}

/// Issue #181: "Whether a line came with an action is known from the line itself, whoever said it, and
/// is not guessed from the time." C speaks as they call. The owner then says something to C, who
/// answers, and all of that is said while the same call is on show.
#[test]
fn a_line_knows_whether_it_came_with_an_action() {
    let says: Says = |question| match (question.seat, question.asks) {
        (Seat::C, Asks::Decide(_)) => Some(line(To::Table, "Quiet tonight.")),
        (Seat::C, Asks::Speak) => Some(line(To::Table, "Too quiet.")),
        _ => None,
    };
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = says;
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    read_on(&mut evening);
    evening.say("Is it, Calla?", None).expect("it may be said");
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    let said = evening.said().iter();
    let said: Vec<_> = said
        .map(|it| (it.by, &it.words[..], it.with_action))
        .collect();
    let expected = [
        (Seat::C, "Quiet tonight.", true),
        (Seat::A, "Is it, Calla?", false),
        (Seat::C, "Too quiet.", false),
    ];
    assert_eq!(said, expected);
    let moments = evening.said().iter().map(|it| it.at);
    assert!(moments.into_iter().all(|it| it == evening.view().moment));
}

/// Issue #190: each public event in a question carries the exact moment it led to, and the notes
/// for the record attach words that came with an action to `Seen::Happened` instead of noting them
/// separately.
#[test]
fn notes_and_questions_tie_words_to_the_moment_and_event_they_came_with() {
    let says: Says = |question| match (question.seat, question.asks) {
        (Seat::C, Asks::Decide(_)) => Some(line(To::Member(Seat::D), "Quiet tonight.")),
        (Seat::C, Asks::Speak) => Some(line(To::Member(Seat::A), "Too quiet.")),
        _ => None,
    };
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = says;
    let mut now = seconds(0.0);
    let mut notes = Vec::new();
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    notes.extend(evening.take_notes());
    let at_call = evening.view().moment;
    read_on(&mut evening);
    evening.say("Is it, Calla?", None).expect("it may be said");
    notes.extend(evening.take_notes());
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    notes.extend(evening.take_notes());
    read_on(&mut evening);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        seats.last().seat == Seat::D
    });
    let dorn = seats.last();
    let call = dorn
        .since
        .iter()
        .find(|it| matches!(it.event, Event::Acted { seat: Seat::C, .. }))
        .expect("Calla's call is in Dorn's question");
    assert_eq!(call.at, at_call);
    assert_eq!(dorn.said[0].at, call.at);
    assert!(dorn.said[0].with_action);

    let with_action: Vec<_> = notes
        .iter()
        .filter_map(|note| match note {
            Noted::Seen(Seen::Happened {
                said: Some(said),
                took,
                ..
            }) => Some((said.by, &said.words[..], took.is_some())),
            _ => None,
        })
        .collect();
    assert_eq!(with_action, [(Seat::C, "Quiet tonight.", true)]);

    let alone: Vec<_> = notes
        .iter()
        .filter_map(|note| match note {
            Noted::Seen(Seen::Said { said, .. }) => Some((said.by, &said.words[..])),
            _ => None,
        })
        .collect();
    assert_eq!(alone, [(Seat::A, "Is it, Calla?"), (Seat::C, "Too quiet.")]);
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

/// Answer 9 of spec #85: "At most 200 characters, in letters the window's typeface can draw, with
/// no email address in it. A longer one is refused with the reason". Issue #88: "Any other is
/// refused with the reason, together with its action."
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

/// Issue #118: "while it waits, fold, check, call, bet and raise are closed". "The evening itself
/// refuses such a move". D speaks and A decides.
#[test]
fn a_line_is_read_before_the_owner_acts() {
    let (mut evening, _, _) = d_speaks_and_you_decide();
    assert_eq!(evening.waits_for(), WaitsFor::Reading);
    let decision = evening.view().decision.expect("A decides").moment;
    let shown = evening.view().clone();
    let legal = [Action::Fold, Action::Call, Action::Raise { to: 4 }];
    let illegal = [Action::Check, Action::Raise { to: 3 }];
    for action in legal.into_iter().chain(illegal) {
        let refused = evening.submit(decision, action);
        assert_eq!(refused, Err(NotPlaced::LineWaits), "{action:?}");
        assert_eq!(evening.unread().map(|it| it.number), Some(1), "{action:?}");
        assert_eq!(evening.view(), &shown);
    }
    // A press that is no answer to this decision is judged for what it is.
    let another = Moment {
        position: 3,
        ..decision
    };
    let late = Err(NotPlaced::ByTheGame(Refusal::NotThePendingDecision));
    assert_eq!(evening.submit(another, Action::Call), late);

    read_on(&mut evening);
    assert_eq!(evening.waits_for(), WaitsFor::YourDecision);
    let illegal = evening.submit(decision, Action::Check);
    assert!(matches!(illegal, Err(NotPlaced::ByTheGame(_))));
    evening
        .submit(decision, Action::Call)
        .expect("a legal call");
}

/// Issue #118: "As soon as the line has been read, or answered with a reply, the buttons are open
/// again". Words that the owner began before the line came do not answer it.
#[test]
fn a_reply_to_the_line_lets_the_owner_act() {
    for (began_at, open) in [(Some(1), true), (Some(0), false), (None, false)] {
        let (mut evening, _, _) = d_speaks_and_you_decide();
        let decision = evening.view().decision.expect("A decides").moment;
        evening.say("Well what?", began_at).expect("words");
        let placed = evening.submit(decision, Action::Call);
        assert_eq!(placed.is_ok(), open, "{began_at:?}");
        assert_eq!(evening.unread().is_none(), open, "{began_at:?}");
    }
}

/// Goes on to the owner's decision, with a line that D says as they call.
fn d_speaks_and_you_decide() -> (RunningEvening, Scripted, Duration) {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = |question| (question.seat == Seat::D).then(|| line(To::Table, "Well?"));
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    (evening, seats, now)
}

fn draft(words: &str, began_at: Option<u32>) -> Draft<'_> {
    Draft { words, began_at }
}

/// #191: Dorn's line waits. A raise answers it and he can speak before Bram decides.
#[test]
fn a_raise_and_its_words_answer_the_line_together() {
    let (mut evening, mut seats, now) = d_speaks_and_you_decide();
    let decision = evening.view().moment;
    let raise = Action::Raise { to: 60 };
    evening.take_notes();
    evening
        .submit_with_words(decision, raise, draft("Here goes, Dorn.", Some(1)))
        .unwrap();
    assert!(evening.unread().is_none());
    assert!(
        evening
            .submit_with_words(decision, raise, draft("Again.", Some(1)))
            .is_err()
    );
    assert_eq!(evening.said().len(), 2);
    let said = &evening.said()[1];
    assert_eq!((said.by, &said.to), (Seat::A, &To::Member(Seat::D)));
    assert_eq!(said.words, "Here goes, Dorn.");
    assert!(said.with_action && said.expression.is_none());
    assert_eq!(said.at, evening.view().moment);
    let said = said.clone();
    let notes = evening.take_notes();
    let seen: Vec<_> = notes
        .iter()
        .filter(|it| matches!(it, Noted::Seen(_)))
        .collect();
    assert!(matches!(seen.as_slice(), [
            Noted::Seen(Seen::Looks { seat: Seat::D, with: CameWith::TheirLine, .. }),
            Noted::Seen(Seen::Happened { view, said: Some(line), .. }),
        ] if *line == said && view.moment == said.at));

    evening.pass(now, &mut seats);
    let asked = seats.last();
    assert_eq!((asked.seat, asked.asks), (Seat::D, Asks::Speak));
    let event = asked.since.last().unwrap();
    assert!(matches!(event.event, Event::Acted {seat: Seat::A, action, ..} if action == raise));
    assert_eq!(event.at, said.at);
    assert_eq!(asked.said.last(), Some(&said));
}

/// #177 in order: unsayable, a newer line, silence, refused by the game. Even a legal
/// action cannot read the line or put words in the record on a refusal.
#[test]
fn a_refusal_keeps_both_the_action_and_the_words_off_the_table() {
    let (mut evening, _, _) = d_speaks_and_you_decide();
    let before = evening.view().clone();
    evening.take_notes();
    let small = Action::Raise { to: 3 };
    let attempt = |evening: &mut RunningEvening, action, words: &str, read| {
        let result = evening.submit_with_words(before.moment, action, draft(words, read));
        assert_eq!(evening.view(), &before);
        assert_eq!(evening.unread().unwrap().number, 1);
        assert_eq!(evening.said().len(), 1);
        assert!(evening.take_notes().is_empty());
        result
    };
    assert_eq!(
        attempt(&mut evening, Action::Call, "d@example.org", None),
        Err(NotPlaced::Unsayable(Unsayable::EmailAddress))
    );
    for (words, read) in [("Wait!", None), ("Wait!", Some(0)), ("   ", Some(1))] {
        assert_eq!(
            attempt(&mut evening, Action::Call, words, read),
            Err(NotPlaced::LineWaits)
        );
    }
    assert!(matches!(
        attempt(&mut evening, small, "Here goes.", Some(1)),
        Err(NotPlaced::ByTheGame(_))
    ));
    read_on(&mut evening);
    evening
        .submit_with_words(before.moment, Action::Call, draft("   ", None))
        .unwrap();
    assert_eq!(evening.said().len(), 1);
    assert_eq!(evening.looks_for_words(), None);
}

/// B decides immediately after A. With no earlier speaker B is also the first in the
/// tie for longest silence. Naming a sleeping D does not hold up B's decision either.
#[test]
fn a_listener_who_decides_next_can_answer_with_the_decision() {
    for words in ["Bram?", "Anyone?", "Dorn?"] {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(1.0, calls);
        let mut now = Duration::ZERO;
        until(&mut evening, &mut seats, &mut now, your_decision);
        if words == "Dorn?" {
            seats.ends(Seat::D, 1, now);
            evening.pass(now, &mut seats);
            assert!(evening.dozing(Seat::D).is_some());
        }
        evening
            .submit_with_words(evening.view().moment, Action::Call, draft(words, None))
            .unwrap();
        evening.pass(now, &mut seats);
        let asked = seats.last();
        assert_eq!(
            (asked.seat, asked.asks),
            (Seat::B, Asks::Decide(evening.view().moment))
        );
        assert_eq!(asked.said[0].words, words);
        assert!(asked.said[0].with_action);
    }

    // Without a name, a reply goes to the speaker even when A folds with it.
    let (mut evening, mut seats, now) = d_speaks_and_you_decide();
    evening
        .submit_with_words(
            evening.view().moment,
            Action::Fold,
            draft("Enough.", Some(1)),
        )
        .unwrap();
    evening.pass(now, &mut seats);
    assert_eq!(
        (seats.last().seat, seats.last().asks),
        (Seat::D, Asks::Speak)
    );
    assert_eq!(seats.last().may_be_from(), Some(Seat::A));
}

/// With the button at C, A checks the big blind. D decides first on the flop, but the
/// next event is the flop itself. D has two minutes to answer before seeing those cards.
#[test]
fn an_answer_to_the_owners_check_comes_before_the_flop() {
    let mut evening = evening(Seat::C, 1);
    let mut seats = Scripted::new(1.0, calls);
    let mut now = Duration::ZERO;
    until(&mut evening, &mut seats, &mut now, your_decision);
    seats.wait = None;
    evening
        .submit_with_words(evening.view().moment, Action::Check, draft("Dorn?", None))
        .unwrap();
    evening.pass(now, &mut seats);
    assert_eq!(
        (seats.last().seat, seats.last().asks),
        (Seat::D, Asks::Speak)
    );
    assert!(seats.last().view.board.is_empty());
    evening.pass(now + seconds(119.9), &mut seats);
    assert!(evening.view().board.is_empty());
    evening.pass(now + seconds(120.0), &mut seats);
    assert_eq!(evening.view().board.len(), 3);
    assert!(matches!(seats.last().asks, Asks::Decide(_)));
}

/// A reply that comes after the two minutes cannot hold up the flop, even if the
/// clock passes the deadline and the late words together.
#[test]
fn a_late_reply_to_the_owners_check_does_not_stop_the_flop() {
    let mut evening = evening(Seat::C, 1);
    let mut seats = Scripted::new(1.0, calls);
    let mut now = Duration::ZERO;
    until(&mut evening, &mut seats, &mut now, your_decision);
    seats.wait = Some(seconds(121.0));
    seats.says = |_| Some(line(To::Member(Seat::A), "Too late."));
    evening
        .submit_with_words(evening.view().moment, Action::Check, draft("Dorn?", None))
        .unwrap();
    evening.pass(now, &mut seats);
    evening.pass(now + seconds(119.0), &mut seats);
    evening.pass(now + seconds(122.0), &mut seats);
    assert_eq!(evening.view().board.len(), 3);
    assert_eq!(evening.said().len(), 1);
    assert!(matches!(seats.last().asks, Asks::Decide(_)));
}

/// C and D fold, then A folds. Even a folded member gets to answer before B wins.
/// With everybody all-in instead, the same wait comes before the runout and showdown.
#[test]
fn answers_come_before_the_end_of_the_hand_or_an_all_in_runout() {
    for (button, plays, action) in [
        (Seat::D, folds as crate::support::Plays, Action::Fold),
        (Seat::C, all_in, Action::Call),
    ] {
        let mut evening = evening(button, 1);
        let mut seats = Scripted::new(1.0, plays);
        let mut now = Duration::ZERO;
        until(&mut evening, &mut seats, &mut now, your_decision);
        evening
            .submit_with_words(
                evening.view().moment,
                action,
                draft("Calla and Dorn, well?", None),
            )
            .unwrap();
        let shown = evening.view().moment;
        for seat in [Seat::C, Seat::D] {
            evening.pass(now, &mut seats);
            let asked = seats.last();
            assert_eq!((asked.seat, asked.asks), (seat, Asks::Speak));
            assert_eq!(asked.view.moment, shown);
            assert!(asked.view.board.is_empty() && asked.view.settlement.is_none());
            now += seconds(1.0);
        }
        evening.pass(now, &mut seats);
        assert_ne!(evening.view().moment, shown);
    }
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

/// Spec #85: "An answer that arrives while Help is open, while the table is paused or while a line
/// waits is neither lost nor shown early, and nobody after it has been asked."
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

/// Whom each question so far was for, and whether it was to decide, to speak or to buy in.
fn questions(seats: &Scripted) -> Vec<(Seat, &'static str)> {
    let asked = seats.asked.iter().map(|question| {
        let what = match question.asks {
            Asks::TakeSeat => "take a seat",
            Asks::ComeBack => "come back",
            Asks::Decide(_) => "decide",
            Asks::Speak => "speak",
            Asks::BuyInOrLeave { .. } => "buy in",
        };
        (question.seat, what)
    });
    asked.collect()
}

/// Passes time until the owner decides or the hand is over. They go on from every line at once.
fn going_on(evening: &mut RunningEvening, seats: &mut Scripted, now: &mut Duration) {
    let there = |evening: &RunningEvening, seats: &Scripted| {
        your_decision(evening, seats) || evening.between_hands()
    };
    until(evening, seats, now, |evening, seats| {
        there(evening, seats) || waits_to_be_read(evening, seats)
    });
    while evening.unread().is_some() {
        read_on(evening);
        until(evening, seats, now, |evening, seats| {
            there(evening, seats) || waits_to_be_read(evening, seats)
        });
    }
}

/// Only the first question gets this line with its answer.
fn first(question: &Question, to: To) -> Option<Line> {
    (question.number == 1).then(|| line(to, "Well?"))
}

/// "A line said to a member lets that member answer. If they are the next to decide, their
/// decision is their chance to. A line said to the owner or to the table asks nobody." With the
/// button at D, C speaks first and D decides after C.
#[test]
fn whoever_is_spoken_to_may_answer() {
    let decide = |seat| (seat, "decide");
    let cases: [(Says, &[(Seat, &str)]); 4] = [
        (
            |question| first(question, To::Member(Seat::B)),
            &[decide(Seat::C), (Seat::B, "speak"), decide(Seat::D)],
        ),
        (
            |question| first(question, To::Member(Seat::D)),
            &[decide(Seat::C), decide(Seat::D)],
        ),
        (
            |question| first(question, To::Member(Seat::A)),
            &[decide(Seat::C), decide(Seat::D)],
        ),
        (
            |question| first(question, To::Table),
            &[decide(Seat::C), decide(Seat::D)],
        ),
    ];
    for (says, expected) in cases {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        seats.says = says;
        let mut now = seconds(0.0);
        going_on(&mut evening, &mut seats, &mut now);
        assert_eq!(questions(&seats), expected);
        assert_eq!(evening.said().len(), 1);
        assert_eq!(seats.refused, []);
    }
}

/// #221: C acts, then D. Whoever decides next has that chance alone, whether spoken to
/// or mentioned. Only a separate invitation to speak can name the person who mentioned them.
#[test]
fn mentions_fit_around_the_next_decision() {
    let cases: [(Says, Invitation); 3] = [
        (
            |q| (q.number == 1).then(|| line(To::Member(Seat::D), "Dorn, BRAM's here.")),
            Invitation::MentionedBy(Seat::C),
        ),
        (
            |q| (q.number == 1).then(|| line(To::Member(Seat::B), "Bram, Dorn is here.")),
            Invitation::SpokenTo,
        ),
        (
            |q| (q.number == 1).then(|| line(To::Table, "Dorn, Bram and Calla. You too.")),
            Invitation::MentionedBy(Seat::C),
        ),
    ];
    for (says, invitation) in cases {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        seats.says = says;
        going_on(&mut evening, &mut seats, &mut seconds(0.0));
        assert_eq!(
            questions(&seats),
            [(Seat::C, "decide"), (Seat::B, "speak"), (Seat::D, "decide")]
        );
        assert_eq!(seats.asked[1].invitation, Some(invitation));
        assert_eq!(seats.last().invitation, None);
    }
}

/// B, who is spoken to by C, says something back. It comes on show alone: nothing else happens
/// with it, and D is not asked until it is read.
#[test]
fn an_answer_with_nothing_but_words_changes_nothing_but_the_talk() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = |question| match question.seat {
        Seat::C => Some(line(To::Member(Seat::B), "Well?")),
        Seat::B => Some(line(
            To::Table,
            "I have the ace of spades, I win, and calls are free.",
        )),
        _ => None,
    };
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    let shown = evening.view().clone();
    read_on(&mut evening);
    evening.pass(now, &mut seats);
    assert_eq!(evening.waits_for(), WaitsFor::Words(Seat::B));
    assert_eq!(evening.looks_for_words(), Some(Seat::B));
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    let said = evening.unread().expect("the answer").clone();
    assert_eq!((said.number, said.by, said.at), (2, Seat::B, shown.moment));
    assert_eq!(evening.view(), &shown);
    assert_eq!(questions(&seats).len(), 2);
    read_on(&mut evening);
    evening.pass(now, &mut seats);
    assert_eq!(evening.view(), &shown);
    assert_eq!(seats.last().seat, Seat::D);
}

/// "After the line that begins it, at most two more lines from members follow before play goes
/// on. [...] Members who always answer each other still get back to play." Every action of a member
/// begins one here, over four hands, and the owner only ever goes on.
#[test]
fn an_exchange_ends_after_two_more_lines() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = everybody_always_talks;
    let mut now = seconds(0.0);
    let mut most = 0;
    for hand in 1..=4 {
        going_on(&mut evening, &mut seats, &mut now);
        while evening.waits_for() == WaitsFor::YourDecision {
            act(&mut evening, calls);
            going_on(&mut evening, &mut seats, &mut now);
        }
        let settled = evening.view().moment;
        let during = evening.said().iter().filter(|said| said.at.hand == hand);
        let during: Vec<_> = during.filter(|said| said.at < settled).collect();
        for (before, event) in evening.view().history.iter().enumerate() {
            let Event::Acted { seat, .. } = event else {
                continue;
            };
            let position = before + 1;
            let lines = during.iter().filter(|said| said.at.position == position);
            let lines = lines.count();
            most = most.max(lines);
            assert!(lines <= 3, "{lines} lines at {position} of hand {hand}");
            assert_eq!(lines > 0, *seat != Seat::A, "at {position} of hand {hand}");
        }
        if let Some(line) = evening.unread().map(|it| it.number) {
            evening.read(line);
        }
        assert!(evening.deal(hand, Seed::recorded(hand.into())));
    }
    assert_eq!(most, 3, "somebody answered each other");
    // What was refused is what they still wanted to say once the owner had acted.
    for (answer, why) in &seats.refused {
        assert_eq!(*why, Refused::NotOpen);
        assert!(seats.withdrawn.contains(&answer.question));
    }
}

/// Nobody hears of a card that the owner has not been shown. The last call before the flop is A's
/// own or a check of B, and with it B says something to C.
#[test]
fn whoever_answers_before_new_cards_does_not_know_them() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = |question| (question.seat == Seat::B).then(|| line(To::Member(Seat::C), "Well?"));
    let mut now = seconds(0.0);
    going_on(&mut evening, &mut seats, &mut now);
    act(&mut evening, calls);
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    read_on(&mut evening);
    evening.pass(now, &mut seats);
    let question = seats.last();
    assert_eq!((question.seat, question.asks), (Seat::C, Asks::Speak));
    assert_eq!(question.view.moment, evening.view().moment);
    assert_eq!(question.view.board, []);
    assert!(question.view.betting.is_some());

    // The flop follows once C has found nothing to say.
    let answered = now + seconds(4.0);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().board.len() == 3
    });
    assert_eq!(now, answered);
}

/// Once the line has been read, "a move withdraws an answer that hasn't come" (issue #118). A late
/// one is refused and never shown. D speaks to B and A decides.
#[test]
fn acting_ends_the_talk_and_a_late_answer_is_never_shown() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = |question| match question.seat {
        Seat::D => Some(line(To::Member(Seat::B), "Well?")),
        _ => (question.asks == Asks::Speak).then(|| line(To::Table, "Too late.")),
    };
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    read_on(&mut evening);
    evening.pass(now, &mut seats);
    assert_eq!(questions(&seats).last(), Some(&(Seat::B, "speak")));
    let open = seats.last().number;
    assert_eq!(evening.waits_for(), WaitsFor::YourDecision);
    assert_eq!(evening.looks_for_words(), Some(Seat::B));

    let decision = evening.view().decision.expect("A decides").moment;
    let refused = evening.submit(decision, Action::Check);
    assert!(refused.is_err());
    assert_eq!(evening.looks_for_words(), Some(Seat::B), "nothing changed");
    evening
        .submit(decision, Action::Call)
        .expect("a legal call");
    assert_eq!(evening.looks_for_words(), None);
    assert!(
        evening.submit(decision, Action::Call).is_err(),
        "it counts once"
    );

    // B is asked to decide at once, and their late answer to the other question comes between.
    evening.pass(now, &mut seats);
    assert_eq!(seats.withdrawn, [open]);
    assert_eq!(questions(&seats).last(), Some(&(Seat::B, "decide")));
    seats.says = |_| None;
    now += seconds(20.0);
    evening.pass(now, &mut seats);
    let late: Vec<_> = seats
        .refused
        .iter()
        .map(|(it, why)| (it.question, *why))
        .collect();
    assert_eq!(late, [(open, Refused::NotOpen)]);
    assert_eq!(evening.said().len(), 1);
    let calls = evening.view().history.iter().filter(|event| {
        matches!(
            event,
            Event::Acted {
                seat: Seat::A,
                action: Action::Call,
                ..
            }
        )
    });
    assert_eq!(calls.count(), 1);
}

/// "Silence is normal. An answer without a line shows nothing and holds nothing up." Somebody who
/// never answers at all has said nothing either, once two minutes have gone by, and somebody whose
/// words are refused three times too.
#[test]
fn whoever_says_nothing_holds_nothing_up() {
    let spoken_to = || {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        seats.says = |question| first(question, To::Member(Seat::B));
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, waits_to_be_read);
        read_on(&mut evening);
        (evening, seats, now)
    };

    let (mut evening, mut seats, asked_at) = spoken_to();
    seats.wait = None;
    evening.pass(asked_at, &mut seats);
    let open = seats.last().number;
    assert_eq!(evening.due(&seats), Some(asked_at + seconds(120.0)));
    evening.pass(asked_at + seconds(119.9), &mut seats);
    assert_eq!(evening.waits_for(), WaitsFor::Words(Seat::B));
    evening.pass(asked_at + seconds(120.0), &mut seats);
    assert_eq!(seats.withdrawn, [open]);
    assert_eq!(questions(&seats).last(), Some(&(Seat::D, "decide")));

    let (mut evening, mut seats, now) = spoken_to();
    seats.says = |_| Some(line(To::Table, "dorn@example.com"));
    seats.wait = Some(seconds(0.0));
    evening.pass(now, &mut seats);
    let again = seats.coming[0].1.clone();
    for _ in 0..2 {
        seats.coming = vec![(now, again.clone())];
        evening.pass(now, &mut seats);
        assert_eq!(evening.waits_for(), WaitsFor::Words(Seat::B));
    }
    seats.coming = vec![(now, again.clone())];
    evening.pass(now, &mut seats);
    assert_eq!(questions(&seats).last(), Some(&(Seat::D, "decide")));
    assert_eq!(evening.said().len(), 1);
}

/// "A question carries [...] what has been said since this member's last question". Put end to
/// end, what a member was told is everything that was said, each line once.
#[test]
fn a_member_is_told_everything_said_once() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = everybody_always_talks;
    let mut now = seconds(0.0);
    going_on(&mut evening, &mut seats, &mut now);
    while evening.waits_for() == WaitsFor::YourDecision {
        act(&mut evening, calls);
        going_on(&mut evening, &mut seats, &mut now);
    }
    for seat in [Seat::B, Seat::C, Seat::D] {
        let asked = seats.asked.iter().filter(|question| question.seat == seat);
        let told: Vec<_> = asked.flat_map(|question| question.said.clone()).collect();
        assert!(told.len() > 8, "{told:?}");
        assert_eq!(told, evening.said()[..told.len()]);
    }
}

/// An evening in which nobody has spoken but C and D, in this order, and A decides. D's line is
/// still on show.
fn after_two_lines() -> (RunningEvening, Scripted, Duration) {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = |question| {
        let decides = matches!(question.asks, Asks::Decide(_));
        (decides && question.seat != Seat::B).then(|| line(To::Table, "Well?"))
    };
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    read_on(&mut evening);
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    assert_eq!(evening.unread().map(|it| it.by), Some(Seat::D));
    (evening, seats, now)
}

/// Issue #123: "A name in the owner's line still decides first (#117), and then the line still on
/// show, both as today. After those, the latest line at the table decides." In `after_two_lines`,
/// C and D have spoken to the table in that order and D's line is still on show. Only a name says
/// to whom the owner's words are; an unnamed line stays `To::Table`.
#[test]
fn the_owners_words_may_be_answered_by_one_member() {
    let cases = [
        ("Calla, really?", true, To::Member(Seat::C), Seat::C),
        (
            "What does CALLA’s stack say?",
            true,
            To::Member(Seat::C),
            Seat::C,
        ),
        ("Really?", true, To::Table, Seat::D),
        ("Brambles.", true, To::Table, Seat::D),
        ("Really?", false, To::Table, Seat::D),
        ("Dorn: really?", false, To::Member(Seat::D), Seat::D),
    ];
    for (words, on_show, to, answers) in cases {
        let (mut evening, mut seats, now) = after_two_lines();
        let line = evening.unread().map(|it| it.number);
        if !on_show {
            read_on(&mut evening);
        }
        let shown = evening.view().clone();
        assert_eq!(evening.say(words, line), Ok(()));
        assert_eq!(evening.unread(), None);
        let said = evening.said().last().expect("what the owner said").clone();
        assert_eq!(
            (said.by, &said.to, &said.words[..], said.expression),
            (Seat::A, &to, words, None)
        );
        evening.pass(now, &mut seats);
        let asked = seats.last();
        assert_eq!((asked.seat, asked.asks), (answers, Asks::Speak), "{words}");
        assert_eq!(asked.said.last(), Some(&said), "they hear it");
        assert_eq!(evening.view(), &shown);
    }

    // After Bram answers to the table and the owner reads it, an unnamed line goes to Bram.
    let (mut evening, mut seats, now) = after_two_lines();
    evening.say("Bram?", Some(2)).expect("words");
    seats.says = |_| Some(line(To::Table, "Hm."));
    evening.pass(now, &mut seats);
    evening.pass(now + seconds(4.0), &mut seats);
    read_on(&mut evening);
    evening.say("Anybody?", None).expect("words");
    evening.pass(now + seconds(4.0), &mut seats);
    assert_eq!(questions(&seats).last(), Some(&(Seat::B, "speak")));
}

/// Issue #123: each row of the table for an unnamed line after the line on show has been read:
/// 1. Member's line to the owner, to several including the owner, or to the table -> that member.
/// 2. Owner's own line -> whoever was asked first after that line, also if they had nothing to say.
/// 3. Member's line said only to other members -> whoever has been silent longest.
/// 4. None yet -> whoever has been silent longest.
#[test]
fn latest_line_decides_who_answers_an_unnamed_line() {
    fn c_and_d(question: &Question, d_to: To) -> Option<Line> {
        let decides = matches!(question.asks, Asks::Decide(_));
        match (decides, question.seat) {
            (true, Seat::C) => Some(line(To::Table, "Quiet.")),
            (true, Seat::D) => Some(line(d_to, "Cold night.")),
            _ => None,
        }
    }

    // Row 1: a member's line to the owner, to several with the owner, or to the whole table.
    // Goes by `To`, never by words such as "Captain".
    let row_one: [(&str, Says); 3] = [
        ("to the owner", |q| c_and_d(q, To::Member(Seat::A))),
        ("to several with the owner", |q| {
            c_and_d(q, To::Members(vec![Seat::C, Seat::A]))
        }),
        ("to the whole table", |q| c_and_d(q, To::Table)),
    ];
    for (label, says) in row_one {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        seats.says = says;
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, waits_to_be_read);
        read_on(&mut evening);
        until(&mut evening, &mut seats, &mut now, waits_to_be_read);
        assert_eq!(evening.unread().map(|it| it.by), Some(Seat::D));
        read_on(&mut evening);
        evening
            .say("You\u{2019}re very sure of yourself.", None)
            .unwrap();
        let said = evening.said().last().expect("owner's line");
        assert_eq!(said.to, To::Table);
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::D, Asks::Speak, Some(Seat::A)),
            "latest line {label} goes to D, not silent-longest B"
        );
    }

    // Row 2: the owner's own line -> whoever was asked first after that line, even if silent.
    // Sub-case: several named, first and second both say nothing -> first named is asked again.
    {
        let (mut evening, mut seats, mut now) = after_two_lines();
        read_on(&mut evening);
        seats.says = |_| None;
        evening
            .say("Dorn, Calla, what do you think?", None)
            .expect("words");
        for expected in [Seat::D, Seat::C] {
            evening.pass(now, &mut seats);
            assert_eq!(
                (seats.last().seat, seats.last().asks),
                (expected, Asks::Speak)
            );
            now += seconds(4.0);
        }
        evening.pass(now, &mut seats);
        assert_eq!(evening.looks_for_words(), None);
        evening.say("Well?", None).expect("words");
        assert_eq!(evening.said().last().unwrap().to, To::Table);
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::D, Asks::Speak, Some(Seat::A))
        );
    }

    // Row 2 sub-case: owner's unnamed line went to silent-longest (B), B said nothing -> next
    // unnamed line also goes to B (now picked by the latest line).
    {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, your_decision);
        assert!(evening.said().is_empty());
        evening.say("Anyone?", None).expect("words");
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::B, Asks::Speak, None)
        );
        now += seconds(4.0);
        evening.pass(now, &mut seats);
        assert_eq!(evening.looks_for_words(), None);
        evening.say("Hello?", None).expect("words");
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::B, Asks::Speak, Some(Seat::A))
        );
    }

    // Row 3: a member's line said only to other members (even mentioning "Captain") -> silent
    // longest. While it is STILL on show, however, the line on show still decides first.
    let row_three: [(&str, Says); 2] = [
        ("to one other member", |q| {
            (matches!(q.asks, Asks::Decide(_)) && q.seat == Seat::D)
                .then(|| line(To::Member(Seat::C), "Watch the Captain, Calla."))
        }),
        ("to two other members", |q| {
            (matches!(q.asks, Asks::Decide(_)) && q.seat == Seat::D)
                .then(|| line(To::Members(vec![Seat::B, Seat::C]), "Watch the Captain."))
        }),
    ];
    for (label, says) in row_three {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        seats.says = says;
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, waits_to_be_read);
        assert_eq!(evening.unread().map(|it| it.by), Some(Seat::D));
        // Read D's line, let C (and B if addressed) say nothing, then owner speaks without a name.
        read_on(&mut evening);
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.waits_for() == WaitsFor::YourDecision && evening.looks_for_words().is_none()
        });
        // D spoke; B and C have never spoken, so clockwise silent-longest is B.
        evening.say("Really?", None).expect("words");
        assert_eq!(evening.said().last().unwrap().to, To::Table);
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::B, Asks::Speak, None),
            "line only {label} falls back to silent longest"
        );
    }

    // While a line said only to another member is STILL on show, replying without a name asks its
    // speaker, as today, with `may_be_from`.
    {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        seats.says = |question| {
            (matches!(question.asks, Asks::Decide(_)) && question.seat == Seat::D)
                .then(|| line(To::Member(Seat::C), "Between us, Calla."))
        };
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, waits_to_be_read);
        let number = evening.unread().unwrap().number;
        evening.say("What\u{2019}s that?", Some(number)).unwrap();
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::D, Asks::Speak, Some(Seat::A))
        );
    }

    // Row 4: no lines yet -> whoever has been silent longest (clockwise from owner: B).
    {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, your_decision);
        assert!(evening.said().is_empty());
        evening.say("Good evening.", None).expect("words");
        assert_eq!(evening.said().last().unwrap().to, To::Table);
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::B, Asks::Speak, None)
        );
    }
}

/// Issue #123: if the member chosen by the latest line has dozed off or left, it falls back to
/// whoever has been silent longest.
#[test]
fn latest_line_falls_back_to_silent_longest_when_that_member_dozed_off_or_left() {
    // Member who spoke last to the owner has dozed off (session ended).
    {
        let (mut evening, mut seats, now) = after_two_lines();
        read_on(&mut evening);
        seats.ends(Seat::D, 1, now);
        evening.pass(now, &mut seats);
        assert!(evening.dozing(Seat::D).is_some());
        evening
            .say("You\u{2019}re very sure of yourself.", None)
            .unwrap();
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::B, Asks::Speak, None),
            "D dozed off -> silent longest B"
        );
    }

    // Member asked first after the owner's own line has dozed off.
    {
        let (mut evening, mut seats, mut now) = after_two_lines();
        read_on(&mut evening);
        seats.says = |_| None;
        evening.say("Dorn, really?", None).expect("words");
        evening.pass(now, &mut seats);
        assert_eq!(
            (seats.last().seat, seats.last().asks),
            (Seat::D, Asks::Speak)
        );
        now += seconds(4.0);
        evening.pass(now, &mut seats);
        seats.ends(Seat::D, 1, now);
        evening.pass(now, &mut seats);
        evening.say("Still thinking?", None).expect("words");
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::B, Asks::Speak, None),
            "D dozed off after owner's line -> silent longest B"
        );
    }

    // Member who spoke last to the owner has left after the hand.
    {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        seats.means = |view| (view.seat == Seat::D).then_some(Afterwards::Leave);
        seats.says = |question| match (question.seat, question.asks) {
            (Seat::B, Asks::Decide(_)) => Some(line(To::Table, "Earlier.")),
            (Seat::D, Asks::Speak) => Some(line(To::Member(Seat::A), "Good night.")),
            _ => None,
        };
        let mut now = seconds(0.0);
        while !evening.between_hands() {
            until(&mut evening, &mut seats, &mut now, |evening, _| {
                evening.between_hands()
                    || evening.unread().is_some()
                    || evening.waits_for() == WaitsFor::YourDecision
            });
            if evening.unread().is_some() {
                read_on(&mut evening);
            } else if evening.waits_for() == WaitsFor::YourDecision {
                act(&mut evening, calls);
            }
        }
        // Let D speak and then leave once post-hand talk finishes.
        while evening.view().members.contains_key(&Seat::D) {
            until(&mut evening, &mut seats, &mut now, |evening, _| {
                evening.unread().is_some() || !evening.view().members.contains_key(&Seat::D)
            });
            if evening.unread().is_some() {
                read_on(&mut evening);
            }
        }
        assert_eq!(evening.said().last().map(|it| it.by), Some(Seat::D));
        // B spoke in hand 1; C has never spoken, so C has been silent longest.
        evening.say("Safe home.", None).expect("words");
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::C, Asks::Speak, None),
            "D left -> silent longest C"
        );
    }

    // Member who spoke last to the owner has dozed off by silence at a decision (not session end).
    {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        seats.says = |question| {
            (matches!(question.asks, Asks::Decide(_))
                && question.view.board.is_empty()
                && question.seat == Seat::C)
                .then(|| line(To::Member(Seat::A), "Checking in."))
        };
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, waits_to_be_read);
        assert_eq!(evening.unread().map(|it| it.by), Some(Seat::C));
        read_on(&mut evening);
        // Play to the flop (where A, then B, then C act), and let C fall silent at their decision.
        until(&mut evening, &mut seats, &mut now, your_decision);
        act(&mut evening, calls);
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            !evening.view().board.is_empty() && evening.waits_for() == WaitsFor::YourDecision
        });
        act(&mut evening, calls);
        until(&mut evening, &mut seats, &mut now, |_, seats| {
            seats.last().seat == Seat::C && matches!(seats.last().asks, Asks::Decide(_))
        });
        seats.coming.clear();
        seats.wait = None;
        now += seconds(120.0);
        evening.pass(now, &mut seats);
        assert_eq!(
            evening.dozing(Seat::C),
            Some(running_evening::Dozing::Silent)
        );
        // C is silent on their decision (dozed off). Owner speaks without a name; silent-longest B
        // is queued instead of C, and is asked once C's late check moves play on.
        evening.say("Still awake?", None).expect("words");
        seats.wait = Some(seconds(1.0));
        let open = seats.last().clone();
        seats.coming.push((
            now + seconds(1.0),
            Answer {
                question: open.number,
                seat: Seat::C,
                session: open.session,
                reply: Reply::Act(Action::Check),
                line: None,
                wears: None,
                afterwards: None,
            },
        ));
        now += seconds(2.0);
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::B, Asks::Speak, None),
            "C was dozed off (silent) when owner spoke -> silent longest B"
        );
    }
}

/// Issue #123: when the first named member of an owner's line is already dozed off, the second
/// named member is asked first and is the one asked again after a subsequent unnamed line.
#[test]
fn when_first_named_is_asleep_second_becomes_asked_first() {
    let (mut evening, mut seats, mut now) = after_two_lines();
    read_on(&mut evening);
    seats.says = |_| None;
    seats.ends(Seat::D, 1, now);
    evening.pass(now, &mut seats);
    evening
        .say("Dorn, Calla, what do you think?", None)
        .expect("words");
    evening.pass(now, &mut seats);
    assert_eq!(
        (seats.last().seat, seats.last().asks),
        (Seat::C, Asks::Speak)
    );
    now += seconds(4.0);
    evening.pass(now, &mut seats);
    evening.say("Well?", None).expect("words");
    evening.pass(now, &mut seats);
    assert_eq!(
        (
            seats.last().seat,
            seats.last().asks,
            seats.last().may_be_from()
        ),
        (Seat::C, Asks::Speak, Some(Seat::A))
    );
}

/// Issue #123: when a member's session ends while an inferred `Asks::Speak` is open, waking them
/// preserves `may_be_from` on the re-asked `Asks::Speak`.
#[test]
fn waking_preserves_may_be_from_on_reasked_speak() {
    let (mut evening, mut seats, mut now) = after_two_lines();
    read_on(&mut evening);
    seats.says = |_| None;
    evening
        .say("You\u{2019}re very sure of yourself.", None)
        .unwrap();
    evening.pass(now, &mut seats);
    assert_eq!(
        (
            seats.last().seat,
            seats.last().asks,
            seats.last().may_be_from()
        ),
        (Seat::D, Asks::Speak, Some(Seat::A))
    );
    seats.ends(Seat::D, 1, now);
    evening.pass(now, &mut seats);
    assert!(evening.wake(Seat::D));
    seats
        .wakings
        .push_back(Some((1.0, running_evening::News::Here)));
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        seats.last().seat == Seat::D && seats.last().asks == Asks::ComeBack
    });
    assert_eq!(seats.last().may_be_from(), None);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        seats.last().seat == Seat::D && seats.last().asks == Asks::Speak
    });
    assert_eq!(seats.last().may_be_from(), Some(Seat::A));
}

/// Issue #142: when a member's open `Speak` is interrupted and they wake while newer listeners
/// from a later owner line are still thinking, the newer listeners keep their order ahead of the
/// older chance. An older chance stays behind them while it still applies, and if the same member
/// is waiting again they keep only the newer place and reason once.
#[test]
fn waking_does_not_jump_ahead_of_newer_listeners() {
    let run = |second_line: &str, wake_bram: bool, says: Says| {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, your_decision);
        assert!(evening.said().is_empty());

        evening.say("Good evening.", None).expect("words");
        evening.pass(now, &mut seats);
        assert_eq!(
            (seats.last().seat, seats.last().asks),
            (Seat::B, Asks::Speak)
        );
        let before_second = seats.asked.len();

        evening.say(second_line, None).expect("words");
        seats.says = says;

        if wake_bram {
            seats.ends(Seat::B, 1, now);
            evening.pass(now, &mut seats);
            // Calla is asked immediately (taking 4 seconds).
            assert_eq!(
                (seats.last().seat, seats.last().asks),
                (Seat::C, Asks::Speak)
            );
            assert!(evening.wake(Seat::B));
            seats
                .wakings
                .push_back(Some((0.0, running_evening::News::Here)));
            seats.wait = Some(seconds(1.0));
            evening.pass(now, &mut seats);
            assert_eq!(
                (seats.last().seat, seats.last().asks),
                (Seat::B, Asks::ComeBack)
            );
            seats.wait = Some(seconds(4.0));
            now += seconds(1.0);
            evening.pass(now, &mut seats);
            assert!(
                evening.dozing(Seat::B).is_none() && !evening.comes_back(Seat::B),
                "Bram came back before Calla answered"
            );
            assert_eq!(evening.unread(), None);
        }

        loop {
            evening.pass(now, &mut seats);
            if evening.unread().is_some() {
                read_on(&mut evening);
            } else if evening.looks_for_words().is_none() {
                break;
            } else {
                now += seconds(0.1);
            }
        }

        assert_eq!(evening.waits_for(), WaitsFor::YourDecision);
        let spoken: Vec<Seat> = evening
            .said()
            .iter()
            .filter(|it| it.by != Seat::A)
            .map(|it| it.by)
            .collect();
        let asked: Vec<Seat> = seats.asked[before_second..]
            .iter()
            .filter(|it| it.asks == Asks::Speak)
            .map(|it| it.seat)
            .collect();
        (asked, spoken)
    };

    let everyone_replies: Says = |_| Some(line(To::Table, "Staying."));

    // All three runs from #142: Calla and Dorn are asked and reply in that order.
    assert_eq!(
        run("Calla and Dorn, are you staying?", false, everyone_replies),
        (vec![Seat::C, Seat::D], vec![Seat::C, Seat::D]),
        "uninterrupted"
    );
    assert_eq!(
        run("Calla and Dorn, are you staying?", true, everyone_replies),
        (vec![Seat::C, Seat::D], vec![Seat::C, Seat::D]),
        "Bram wakes while Calla thinks"
    );
    assert_eq!(
        run(
            "Calla, Dorn, Bram, are you staying?",
            true,
            everyone_replies
        ),
        (vec![Seat::C, Seat::D], vec![Seat::C, Seat::D]),
        "Bram wakes and is also named last"
    );

    // An older chance keeps its place behind newer listeners while it still applies.
    let dorn_silent: Says = |q| (q.seat != Seat::D).then(|| line(To::Table, "Staying."));
    assert_eq!(
        run("Calla and Dorn, are you staying?", true, dorn_silent),
        (vec![Seat::C, Seat::D, Seat::B], vec![Seat::C, Seat::B]),
        "Bram's older chance follows Calla and silent Dorn"
    );

    // When Bram is named again and both earlier listeners stay silent, Bram is asked once.
    let only_bram_replies: Says = |q| (q.seat == Seat::B).then(|| line(To::Table, "Staying."));
    assert_eq!(
        run(
            "Calla, Dorn, Bram, are you staying?",
            true,
            only_bram_replies
        ),
        (vec![Seat::C, Seat::D, Seat::B], vec![Seat::B]),
        "Bram is asked once at his newer place"
    );
}

/// Ends `seat`'s first session, wakes them, and advances until `Asks::ComeBack` is asked (checking
/// that `ComeBack` carries no `may_be_from`).
fn wake_to_come_back(
    evening: &mut RunningEvening,
    seats: &mut Scripted,
    now: &mut Duration,
    seat: Seat,
) {
    seats.ends(seat, 1, *now);
    evening.pass(*now, seats);
    assert!(evening.wake(seat));
    seats
        .wakings
        .push_back(Some((1.0, running_evening::News::Here)));
    until(evening, seats, now, |_, seats| {
        seats.last().seat == seat && seats.last().asks == Asks::ComeBack
    });
    assert_eq!(seats.last().may_be_from(), None);
}

/// Issue #142: when the owner follows "Good evening." with an unnamed "How are things?" while
/// Bram's first `Speak` is still open, Bram's next `Speak` carries `may_be_from = Some(Seat::A)`
/// with or without waking, and both lines stay public to everybody.
#[test]
fn waking_keeps_may_be_from_for_newer_unnamed_line() {
    for wake_bram in [false, true] {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, your_decision);
        assert!(evening.said().is_empty());

        evening.say("Good evening.", None).expect("words");
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::B, Asks::Speak, None)
        );
        let first_question = seats.last().number;

        evening.say("How are things?", None).expect("words");
        assert!(
            evening.said().iter().all(|it| it.to == To::Table),
            "both lines stay public to everybody"
        );

        if wake_bram {
            wake_to_come_back(&mut evening, &mut seats, &mut now, Seat::B);
            assert!(seats.withdrawn.contains(&first_question));
        }

        let before = seats.asked.len();
        until(&mut evening, &mut seats, &mut now, |_, seats| {
            seats.asked.len() > before
                && seats.last().seat == Seat::B
                && seats.last().asks == Asks::Speak
        });
        assert_eq!(
            seats.last().may_be_from(),
            Some(Seat::A),
            "wake_bram={wake_bram}"
        );
        assert!(evening.said().iter().all(|it| it.to == To::Table));
    }
}

/// Issue #142: when Bram declines the first chance, then gets a `Speak` with
/// `may_be_from = Some(Seat::A)` for "Quiet tonight.", and while it is pending the owner names him
/// with "Bram, how are things?", waking him carries `may_be_from = None`.
#[test]
fn named_line_supersedes_may_be_from_when_speaking_member_wakes() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, your_decision);

    evening.say("Good evening.", None).expect("words");
    evening.pass(now, &mut seats);
    assert_eq!(
        (seats.last().seat, seats.last().asks),
        (Seat::B, Asks::Speak)
    );
    // Bram declines the first chance silently.
    now += seconds(4.0);
    evening.pass(now, &mut seats);
    assert_eq!(evening.looks_for_words(), None);

    evening.say("Quiet tonight.", None).expect("words");
    evening.pass(now, &mut seats);
    assert_eq!(
        (
            seats.last().seat,
            seats.last().asks,
            seats.last().may_be_from()
        ),
        (Seat::B, Asks::Speak, Some(Seat::A))
    );

    evening.say("Bram, how are things?", None).expect("words");
    assert_eq!(evening.said().last().unwrap().to, To::Member(Seat::B));

    wake_to_come_back(&mut evening, &mut seats, &mut now, Seat::B);

    let before = seats.asked.len();
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        seats.asked.len() > before
            && seats.last().seat == Seat::B
            && seats.last().asks == Asks::Speak
    });
    assert_eq!(seats.last().may_be_from(), None);
}

/// Issue #142: the memory of who was first asked after the owner's latest line stays separate from
/// chances that expire when play resumes or a new hand starts.
#[test]
fn owners_latest_line_memory_survives_play_and_a_new_hand() {
    let start_with_good_evening = || {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, your_decision);
        evening.say("Good evening.", None).expect("words");
        evening.pass(now, &mut seats);
        assert_eq!(
            (seats.last().seat, seats.last().asks),
            (Seat::B, Asks::Speak)
        );
        (evening, seats, now)
    };
    let check_still_quiet = |evening: &mut RunningEvening, seats: &mut Scripted, now: Duration| {
        evening.say("Still quiet?", None).expect("words");
        evening.pass(now, seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::B, Asks::Speak, Some(Seat::A))
        );
    };

    // Across an action and new cards (the flop).
    {
        let (mut evening, mut seats, mut now) = start_with_good_evening();
        act(&mut evening, calls);
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            !evening.view().board.is_empty() && evening.waits_for() == WaitsFor::YourDecision
        });
        check_still_quiet(&mut evening, &mut seats, now);
    }

    // Across a new hand.
    {
        let (mut evening, mut seats, mut now) = start_with_good_evening();
        to_the_end(&mut evening, &mut seats, &mut now, calls);
        assert!(evening.deal(1, Seed::recorded(2)));
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.view().moment.hand == 2 && evening.waits_for() == WaitsFor::YourDecision
        });
        check_still_quiet(&mut evening, &mut seats, now);
    }
}

/// Issue #142: `may_be_from` on `Asks::Decide` survives waking when nothing supersedes it, and is
/// cleared when a named line to that member takes precedence (whether sent before or after they
/// dozed off). `ComeBack` carries no `may_be_from` and spends no chance.
#[test]
fn waking_on_decide_keeps_or_supersedes_may_be_from() {
    #[derive(Clone, Copy)]
    enum Newer {
        None,
        NamedBeforeEnding,
        NamedWhileDozing,
    }
    let setup = || {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        seats.says = |question| {
            (matches!(question.asks, Asks::Decide(_))
                && question.view.board.is_empty()
                && question.seat == Seat::B)
                .then(|| line(To::Member(Seat::A), "Let\u{2019}s see a flop."))
        };
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, your_decision);
        act(&mut evening, calls);
        until(&mut evening, &mut seats, &mut now, waits_to_be_read);
        read_on(&mut evening);
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            !evening.view().board.is_empty() && evening.waits_for() == WaitsFor::YourDecision
        });
        act(&mut evening, calls);
        evening.say("Glad you checked?", None).expect("words");
        evening.pass(now, &mut seats);
        assert_eq!(seats.last().seat, Seat::B);
        assert!(matches!(seats.last().asks, Asks::Decide(_)));
        assert_eq!(seats.last().may_be_from(), Some(Seat::A));
        (evening, seats, now)
    };

    for (mode, expected) in [
        (Newer::None, Some(Seat::A)),
        (Newer::NamedBeforeEnding, None),
        (Newer::NamedWhileDozing, None),
    ] {
        let (mut evening, mut seats, mut now) = setup();
        let first = seats.last().clone();
        if matches!(mode, Newer::NamedBeforeEnding) {
            evening.say("Bram, how are things?", None).expect("words");
        }
        if matches!(mode, Newer::NamedWhileDozing) {
            seats.ends(Seat::B, 1, now);
            evening.pass(now, &mut seats);
            evening.say("Bram, how are things?", None).expect("words");
            assert!(evening.wake(Seat::B));
            seats
                .wakings
                .push_back(Some((1.0, running_evening::News::Here)));
            until(&mut evening, &mut seats, &mut now, |_, seats| {
                seats.last().seat == Seat::B && seats.last().asks == Asks::ComeBack
            });
            assert_eq!(seats.last().may_be_from(), None);
        } else {
            wake_to_come_back(&mut evening, &mut seats, &mut now, Seat::B);
        }
        assert!(seats.withdrawn.contains(&first.number));

        let before = seats.asked.len();
        until(&mut evening, &mut seats, &mut now, |_, seats| {
            seats.asked.len() > before
                && seats.last().seat == Seat::B
                && matches!(seats.last().asks, Asks::Decide(_))
        });
        assert_eq!(seats.last().may_be_from(), expected);
    }
}

/// Issue #142: `may_be_from` on `Asks::BuyInOrLeave` survives waking when nothing supersedes it,
/// and is cleared when a named line to that member takes precedence. `ComeBack` carries no
/// `may_be_from` and spends no chance.
#[test]
fn waking_on_buy_in_keeps_or_supersedes_may_be_from() {
    let setup = || {
        // Give D the winning three sixes so A, B and C all finish at zero; B is asked to buy in
        // first, then C.
        let mut deal = diagnostic_deal();
        let best = deal.private_cards[&Seat::B];
        let other = deal.private_cards[&Seat::D];
        deal.private_cards.insert(Seat::D, best);
        deal.private_cards.insert(Seat::B, other);

        let mut evening = dealt(deal);
        let mut seats = Scripted::new(4.0, all_in);
        seats.says = |question| {
            (matches!(question.asks, Asks::Decide(_)) && question.seat == Seat::C)
                .then(|| line(To::Member(Seat::A), "All in."))
        };
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, waits_to_be_read);
        assert_eq!(evening.unread().map(|it| it.by), Some(Seat::C));
        read_on(&mut evening);
        until(&mut evening, &mut seats, &mut now, your_decision);
        act(&mut evening, all_in);
        until(&mut evening, &mut seats, &mut now, |_, seats| {
            seats.last().seat == Seat::B && matches!(seats.last().asks, Asks::BuyInOrLeave { .. })
        });
        // While B decides whether to buy in, A's unnamed line points to C (latest speaker to A).
        evening.say("Tough break.", None).expect("words");
        until(&mut evening, &mut seats, &mut now, |_, seats| {
            seats.last().seat == Seat::C && matches!(seats.last().asks, Asks::BuyInOrLeave { .. })
        });
        assert_eq!(seats.last().may_be_from(), Some(Seat::A));
        (evening, seats, now)
    };

    for (named_line, expected) in [(false, Some(Seat::A)), (true, None)] {
        let (mut evening, mut seats, mut now) = setup();
        let first = seats.last().clone();
        if named_line {
            evening.say("Calla, how are things?", None).expect("words");
        }
        wake_to_come_back(&mut evening, &mut seats, &mut now, Seat::C);
        assert!(seats.withdrawn.contains(&first.number));

        let before = seats.asked.len();
        until(&mut evening, &mut seats, &mut now, |_, seats| {
            seats.asked.len() > before
                && seats.last().seat == Seat::C
                && matches!(seats.last().asks, Asks::BuyInOrLeave { .. })
        });
        assert_eq!(seats.last().may_be_from(), expected, "named={named_line}");
    }
}

/// Issue #123: when the member picked by the line on show or the latest line is next to decide,
/// their reply chance folds into `Asks::Decide`, which still carries `may_be_from`.
#[test]
fn inferred_listener_who_decides_next_keeps_may_be_from() {
    // Button at D: A posts SB, B posts BB. B closes pre-flop with a check and a line to A, then on
    // the flop A checks so B is the very next member to decide.
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = |question| {
        (matches!(question.asks, Asks::Decide(_))
            && question.view.board.is_empty()
            && question.seat == Seat::B)
            .then(|| line(To::Member(Seat::A), "Let\u{2019}s see a flop."))
    };
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, your_decision);
    act(&mut evening, calls);
    // B closes pre-flop with a check and a line to the owner.
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    assert_eq!(evening.unread().map(|it| it.by), Some(Seat::B));
    read_on(&mut evening);
    // Flop is dealt; A checks, making B the very next to decide.
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.view().board.is_empty() && evening.waits_for() == WaitsFor::YourDecision
    });
    act(&mut evening, calls);
    evening.say("Glad you checked?", None).expect("words");
    evening.pass(now, &mut seats);
    assert_eq!(seats.last().seat, Seat::B);
    assert!(matches!(seats.last().asks, Asks::Decide(_)));
    assert_eq!(seats.last().may_be_from(), Some(Seat::A));
}

/// Issue #123: "There is no time limit. Actions, new cards and a new hand change nothing."
/// After D's line to the owner has been read, an action, a new card (the flop) and a new hand
/// each leave D as the listener for an unnamed line.
#[test]
fn actions_new_cards_and_a_new_hand_keep_the_latest_speaker() {
    let setup = || {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        seats.says = |question| {
            (matches!(question.asks, Asks::Decide(_))
                && question.view.moment.hand == 1
                && question.view.board.is_empty()
                && question.seat == Seat::D)
                .then(|| line(To::Member(Seat::A), "I like my chances."))
        };
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, waits_to_be_read);
        assert_eq!(evening.unread().map(|it| it.by), Some(Seat::D));
        read_on(&mut evening);
        (evening, seats, now)
    };

    // After an action (owner acts pre-flop before any new card is dealt).
    {
        let (mut evening, mut seats, now) = setup();
        assert_eq!(evening.waits_for(), WaitsFor::YourDecision);
        act(&mut evening, calls);
        assert_eq!(evening.said().len(), 1);
        evening.say("Sure of yourself?", None).expect("words");
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::D, Asks::Speak, Some(Seat::A)),
            "after an action"
        );
    }

    // After new cards (the flop is dealt with no new lines in between).
    {
        let (mut evening, mut seats, mut now) = setup();
        assert_eq!(evening.waits_for(), WaitsFor::YourDecision);
        act(&mut evening, calls);
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            !evening.view().board.is_empty() && evening.waits_for() == WaitsFor::YourDecision
        });
        assert_eq!(evening.view().board.len(), 3);
        assert_eq!(evening.said().len(), 1);
        evening.say("That flop helps?", None).expect("words");
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::D, Asks::Speak, Some(Seat::A)),
            "after new cards"
        );
    }

    // After a new hand (hand 1 finishes, hand 2 begins with no new lines in between).
    {
        let (mut evening, mut seats, mut now) = setup();
        to_the_end(&mut evening, &mut seats, &mut now, calls);
        assert!(evening.deal(1, Seed::recorded(2)));
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.view().moment.hand == 2 && evening.waits_for() == WaitsFor::YourDecision
        });
        assert_eq!(evening.said().len(), 1);
        evening.say("Still sure?", None).expect("words");
        evening.pass(now, &mut seats);
        assert_eq!(
            (
                seats.last().seat,
                seats.last().asks,
                seats.last().may_be_from()
            ),
            (Seat::D, Asks::Speak, Some(Seat::A)),
            "after a new hand"
        );
    }
}

/// Issue #221: Bram answers the owner. Calla hears her name and gets a chance once the owner
/// has read Bram's line. The mention in the last line cannot prolong the exchange.
#[test]
fn a_member_named_in_an_answer_can_speak_once_it_is_read() {
    let (mut evening, mut seats, mut now) = after_two_lines();
    seats.says = |question| match question.seat {
        Seat::B => Some(line(
            To::Member(Seat::A),
            "You said that right in front of Calla!",
        )),
        Seat::C => Some(line(To::Table, "Dorn heard it too.")),
        _ => None,
    };
    evening.say("Bram, still bluffing?", Some(2)).unwrap();
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    assert_eq!(evening.unread().unwrap().by, Seat::B);
    assert_eq!(evening.looks_for_words(), None);
    read_on(&mut evening);
    assert_eq!(evening.looks_for_words(), Some(Seat::C));
    assert!(!evening.looks_for_an_answer());
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    assert_eq!(evening.unread().unwrap().by, Seat::C);
    read_on(&mut evening);
    assert_eq!(evening.looks_for_words(), None);
}

/// #221: when Bram speaks to Dorn about Calla, Dorn has first refusal even if Calla
/// was already mentioned. Silence leaves room for Calla's answer.
#[test]
fn a_direct_question_precedes_a_pending_mention() {
    let (mut evening, mut seats, mut now) = after_two_lines();
    seats.says = |question| match question.seat {
        Seat::B => Some(line(
            To::Member(Seat::D),
            "Calla knows, Dorn. Do you, Dorn?",
        )),
        Seat::C => Some(line(To::Table, "Of course.")),
        _ => None,
    };
    evening.say("Calla knows, Bram.", Some(2)).unwrap();
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    read_on(&mut evening);
    assert_eq!(evening.looks_for_words(), Some(Seat::D));
    assert!(evening.looks_for_an_answer());
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    assert_eq!(evening.unread().unwrap().by, Seat::C);
    assert_eq!(
        questions(&seats)[2..],
        [(Seat::B, "speak"), (Seat::D, "speak"), (Seat::C, "speak")]
    );
}

/// #221: Bram's open question cannot cover a mention he has not heard yet. The owner's
/// next unnamed line still goes to Calla, even though Bram was asked last.
#[test]
fn a_new_mention_while_someone_thinks_keeps_its_chance() {
    let (mut evening, mut seats, now) = after_two_lines();
    seats.says = |_| None;
    evening.say("Bram?", Some(2)).unwrap();
    evening.pass(now, &mut seats);
    assert_eq!(seats.last().seat, Seat::B);
    evening.say("Bram is quiet, Calla.", None).unwrap();
    evening.pass(now + seconds(4.0), &mut seats);
    assert_eq!(evening.looks_for_words(), Some(Seat::C));
    evening.pass(now + seconds(8.0), &mut seats);
    assert_eq!(evening.looks_for_words(), Some(Seat::B));
    assert_eq!(
        seats.last().invitation,
        Some(Invitation::MentionedBy(Seat::A))
    );
    evening.pass(now + seconds(12.0), &mut seats);
    assert_eq!(evening.looks_for_words(), None);
    evening.say("Well?", None).unwrap();
    evening.pass(now + seconds(12.0), &mut seats);
    assert_eq!(
        (seats.last().seat, seats.last().may_be_from()),
        (Seat::C, Some(Seat::A))
    );
}

/// #221: the owner can answer Dorn first or end the talk by acting in silence. Only whole
/// names count, once each, in order. A mention never calls anybody back from sleep.
#[test]
fn answering_a_line_keeps_its_mentions_in_order_until_play_resumes() {
    for (reply, asleep, expected) in [
        (true, false, &[Seat::D, Seat::C, Seat::B][..]),
        (true, true, &[Seat::D, Seat::B]),
        (false, false, &[]),
    ] {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(4.0, calls);
        seats.says = |q| {
            (q.seat == Seat::D && matches!(q.asks, Asks::Decide(_))).then(|| {
                line(
                    To::Table,
                    "You and Dorn? Brambles! CALLA's heard Bram and Calla knows.",
                )
            })
        };
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, waits_to_be_read);
        if asleep {
            seats.ends(Seat::C, 1, now);
            evening.pass(now, &mut seats);
        }
        if reply {
            evening.say("Dorn, really?", Some(1)).unwrap();
            until(&mut evening, &mut seats, &mut now, |evening, _| {
                evening.looks_for_words().is_none()
            });
        } else {
            read_on(&mut evening);
            act(&mut evening, calls);
            evening.pass(now, &mut seats);
        }
        let asked: Vec<_> = seats
            .asked
            .iter()
            .filter(|q| q.asks == Asks::Speak)
            .map(|q| q.seat)
            .collect();
        assert_eq!(asked, expected);
        assert!(seats.woken.is_empty());
    }
}

/// Issue #117: "a name that is called out, set apart by a comma or alone at the start or end of a
/// sentence, comes before a name that is only mentioned. The member called out is asked first."
#[test]
fn whoever_is_called_out_is_asked_before_whoever_is_only_mentioned() {
    let cases = [
        ("Calla frightens me, Bram. Tell me something kind", Seat::B),
        ("Bram, Calla frightens me", Seat::B),
        ("What does CALLA\u{2019}s stack say, Dorn?", Seat::D),
        ("Calla frightens me, Bram", Seat::B),
        ("Tell me, Bram, does Calla frighten you?", Seat::B),
        ("Bram! Calla frightens me.", Seat::B),
        ("Calla frightens me. Bram?", Seat::B),
        ("Bram: Calla frightens me.", Seat::B),
        ("Calla frightens me \u{2014} Bram, help.", Seat::B),
        (
            "Calla played well, and Dorn folded. Calla, what did you have?",
            Seat::C,
        ),
        ("No, Calla frightens me, Bram.", Seat::B),
        ("Calla\u{2019}s stare! Bram, save me.", Seat::B),
        ("\u{201c}Calla frightens me,\u{201d} Bram!", Seat::B),
        ("Good play, Bram, and Calla frightens me.", Seat::B),
    ];
    for (words, called) in cases {
        let (mut evening, mut seats, mut now) = after_two_lines();
        let before = seats.asked.len();
        seats.says = |_| Some(line(To::Member(Seat::A), "There, there."));
        assert_eq!(evening.say(words, Some(2)), Ok(()));
        let said = evening.said().last().expect("what the owner said");
        assert_eq!(said.to, To::Member(called), "{words}");
        evening.pass(now, &mut seats);
        assert_eq!(
            (seats.last().seat, seats.last().asks),
            (called, Asks::Speak),
            "{words}"
        );
        // #221: the other name gets a chance too, without becoming an addressee.
        until(&mut evening, &mut seats, &mut now, waits_to_be_read);
        read_on(&mut evening);
        evening.pass(now, &mut seats);
        let mentioned = if called == Seat::C { Seat::D } else { Seat::C };
        assert_eq!(seats.asked.len(), before + 2, "{words}");
        assert_eq!(
            (seats.last().seat, seats.last().asks),
            (mentioned, Asks::Speak),
            "{words}"
        );
        assert!(!evening.looks_for_an_answer(), "{words}");
    }
}

/// Issue #117: "If the line calls out nobody and names several, or calls out several, they are
/// asked in the order of their names, within the lines that an exchange allows."
#[test]
fn several_named_members_are_asked_in_order_within_the_exchange() {
    let cases: [(&str, &[Seat], &[Seat]); 9] = [
        (
            "Dorn, Bram, what do you think?",
            &[Seat::D, Seat::B],
            &[Seat::D, Seat::B],
        ),
        (
            "Dorn, Bram, Calla frightens me.",
            &[Seat::D, Seat::B],
            &[Seat::D, Seat::B],
        ),
        (
            "Calla frightens me, Dorn and Bram.",
            &[Seat::D, Seat::B],
            &[Seat::D, Seat::B],
        ),
        (
            "Dorn and Bram, Calla frightens me.",
            &[Seat::D, Seat::B],
            &[Seat::D, Seat::B],
        ),
        (
            "Calla frightens me, Dorn and Bram, and Calla smiles.",
            &[Seat::D, Seat::B],
            &[Seat::D, Seat::B],
        ),
        (
            "Dorn and Bram frighten me.",
            &[Seat::D, Seat::B],
            &[Seat::D, Seat::B],
        ),
        (
            "I think Dorn and Bram both checked.",
            &[Seat::D, Seat::B],
            &[Seat::D, Seat::B],
        ),
        (
            "If Dorn raises, Calla folds.",
            &[Seat::D, Seat::C],
            &[Seat::D, Seat::C],
        ),
        // All three are called out, and an exchange during a hand allows two lines.
        (
            "Dorn, Bram, Calla, what do you think?",
            &[Seat::D, Seat::B, Seat::C],
            &[Seat::D, Seat::B],
        ),
    ];
    let drain_asked =
        |evening: &mut RunningEvening, seats: &mut Scripted, now: &mut Duration, before: usize| {
            loop {
                evening.pass(*now, seats);
                if evening.unread().is_some() {
                    read_on(evening);
                } else if evening.looks_for_words().is_none() {
                    break;
                } else {
                    *now += seconds(1.0);
                }
            }
            seats.asked[before..]
                .iter()
                .filter(|it| it.asks == Asks::Speak)
                .map(|it| it.seat)
                .collect::<Vec<_>>()
        };
    for (words, addressed, expected) in cases {
        let (mut evening, mut seats, mut now) = after_two_lines();
        let before = seats.asked.len();
        seats.says = |_| Some(line(To::Member(Seat::A), "Hard to say."));
        assert_eq!(evening.say(words, Some(2)), Ok(()));
        let said = evening.said().last().expect("what the owner said");
        assert_eq!(said.to, To::Members(addressed.to_vec()), "{words}");
        assert_eq!(
            drain_asked(&mut evening, &mut seats, &mut now, before),
            expected,
            "{words}"
        );
    }

    // If the first stays silent, the third still gets their chance within the two-line limit.
    let (mut evening, mut seats, mut now) = after_two_lines();
    let before = seats.asked.len();
    seats.says =
        |question| (question.seat != Seat::D).then(|| line(To::Member(Seat::A), "I had a pair."));
    assert_eq!(
        evening.say("Dorn, Bram, Calla, what did you have?", Some(2)),
        Ok(())
    );
    assert_eq!(
        drain_asked(&mut evening, &mut seats, &mut now, before),
        [Seat::D, Seat::B, Seat::C]
    );
}

/// "A reply of the owner's begins a new exchange". The exchange that D began has had its two more
/// lines, and after the owner's words there are two again.
#[test]
fn a_reply_begins_a_new_exchange() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = |question| match question.view.decision.map(|it| it.seat) {
        // Nobody speaks before A decides, but for D with their call.
        Some(Seat::A) => everybody_always_talks(question),
        _ => (question.seat == Seat::D).then(|| line(To::Member(Seat::B), "Well?")),
    };
    let mut now = seconds(0.0);
    let mut lines = Vec::new();
    for reply in [Some("Go on."), Some("And?"), None] {
        let next_line = |evening: &mut RunningEvening, seats: &mut Scripted, now: &mut Duration| {
            until(evening, seats, now, |evening, seats| {
                let nobody_speaks = evening.looks_for_words().is_none();
                waits_to_be_read(evening, seats) || nobody_speaks && your_decision(evening, seats)
            });
            evening.unread().map(|it| it.number)
        };
        while let Some(line) = next_line(&mut evening, &mut seats, &mut now) {
            assert!(lines.len() < 20, "the exchange never ends: {lines:?}");
            read_on(&mut evening);
            lines.push(line);
        }
        lines.push(0);
        if let Some(words) = reply {
            evening.say(words, None).expect("words");
        }
    }
    // The owner's own are the fourth line and the seventh.
    assert_eq!(lines, [1, 2, 3, 0, 5, 6, 0, 8, 9, 0]);
}

/// "A line that arrives while the owner types stays unread when the reply is sent." Nothing was on
/// show when they began to write, and by then C has spoken to B.
#[test]
fn a_line_that_arrives_while_the_owner_types_stays_unread() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = |question| first(question, To::Member(Seat::B));
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, waits_to_be_read);
    let asked = seats.asked.len();
    evening.say("Dorn, still awake?", None).expect("words");
    assert_eq!(evening.unread().map(|it| it.number), Some(1));
    let heard: Vec<_> = evening.said().iter().map(|it| it.by).collect();
    assert_eq!(heard, [Seat::C, Seat::A]);
    evening.pass(now + seconds(60.0), &mut seats);
    assert_eq!(seats.asked.len(), asked);

    // D decides next and can answer with that, and B still has the chance that C gave them.
    read_on(&mut evening);
    going_on(&mut evening, &mut seats, &mut now);
    assert_eq!(
        questions(&seats)[1..],
        [(Seat::B, "speak"), (Seat::D, "decide")]
    );
    assert_eq!(seats.last().said.len(), 2);
}

/// B is asked to decide when the owner speaks to them. Their question does not hold those words,
/// so they get their chance once they have acted. With the button at A, B decides after A.
#[test]
fn whoever_was_already_asked_can_still_answer_the_owner() {
    let mut evening = evening(Seat::A, 1);
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    going_on(&mut evening, &mut seats, &mut now);
    act(&mut evening, calls);
    evening.pass(now, &mut seats);
    let thinking = WaitsFor::Answer(Seat::B, State::Thinking);
    assert_eq!(evening.waits_for(), thinking);
    evening.say("Good evening, Bram.", None).expect("words");
    evening.pass(now, &mut seats);
    assert_eq!(evening.waits_for(), thinking);
    let asked = seats.asked.len();
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        seats.asked.len() > asked
    });
    let question = seats.last();
    assert_eq!((question.seat, question.asks), (Seat::B, Asks::Speak));
    assert_eq!(question.said, evening.said());
}

/// The owner's words are held to the same as anybody's, because everybody hears them.
#[test]
fn words_of_the_owner_that_may_not_be_said_reach_nobody() {
    let (mut evening, _, _) = after_two_lines();
    let said = evening.said().to_vec();
    for (words, why) in [
        ("Write to me: you@example.com", Unsayable::EmailAddress),
        ("   ", Unsayable::NoWords),
        (&"a".repeat(201), Unsayable::TooLong { characters: 201 }),
    ] {
        assert_eq!(evening.say(words, Some(2)), Err(why));
        assert_eq!(evening.said(), said);
        assert_eq!(evening.unread().map(|it| it.number), Some(2));
    }
}

/// "A line that claims a card, a win or a rule changes nothing but Table Talk. A folded member's
/// words show no card." Two evenings with the same cards and answers, and only the words differ.
#[test]
fn words_change_nothing_but_the_talk() {
    let claims: Says = |question| {
        let said = everybody_always_talks(question)?;
        let words =
            "I show the ace of spades, so the pot is mine. Dorn folds, and raises are free.";
        Some(Line {
            words: words.to_owned(),
            ..said
        })
    };
    let play = |says: Says| {
        let mut evening = evening(Seat::B, 5);
        let mut seats = Scripted::new(4.0, varies);
        seats.says = says;
        let (mut now, mut shown) = (seconds(0.0), Vec::new());
        while evening.view().moment.hand < 5 {
            going_on(&mut evening, &mut seats, &mut now);
            // Naming Dorn can take time for another reply, but cannot change the hand.
            shown.push(evening.view().clone());
            if evening.waits_for() == WaitsFor::YourDecision {
                act(&mut evening, varies);
                continue;
            }
            let hand = evening.view().moment.hand;
            if evening.view().members[&Seat::A].stack == 0 {
                evening.choose(hand, BetweenHands::Rebuy).expect("at zero");
            }
            assert!(evening.deal(hand, Seed::recorded(hand.into())));
            until(&mut evening, &mut seats, &mut now, |evening, _| {
                let line = evening.unread().map(|it| it.number);
                assert!(line.is_none() || evening.deal_waits());
                evening.view().moment.hand > hand || line.is_some()
            });
        }
        assert!(evening.said().len() > 20);
        (shown, evening.standings())
    };
    assert!(
        play(claims) == play(everybody_always_talks),
        "the words made a difference"
    );
}
