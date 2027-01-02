//! What a question tells its member of the others' faces.
//!
//! The quotes are from issue #277, unless they name another source.

use std::collections::BTreeMap;
use std::time::Duration;

use poker_unfolded::{Action, Choice, Event, Help, Seat, View};
use running_evening::{
    Asks, Draft, Expression, Face, GoesWith, Line, Looked, News, Question, Reply, RunningEvening,
    To, WaitsFor,
};

use crate::support::{
    Arrives, Scripted, YOU, act, calls, evening, seconds, sit_down, the_hall, until, varies,
};

/// Passes time until this member is asked this, and gives the question. The owner reads each line
/// as it comes, and calls or checks.
fn until_asked(
    evening: &mut RunningEvening,
    seats: &mut Scripted,
    now: &mut Duration,
    whom: Seat,
    what: fn(Asks) -> bool,
) -> Question {
    let before = seats.asked.len();
    for _ in 0..20_000 {
        evening.pass(*now, seats);
        let mut new = seats.asked[before..].iter();
        if let Some(asked) = new.find(|it| it.seat == whom && what(it.asks)) {
            return asked.clone();
        }
        if let Some(line) = evening.unread().map(|it| it.number) {
            evening.read(line);
        } else if evening.waits_for() == WaitsFor::YourDecision {
            act(evening, calls);
        } else {
            *now += seconds(0.1);
        }
    }
    panic!("{whom:?} was never asked");
}

fn decides(asks: Asks) -> bool {
    matches!(asks, Asks::Decide(_))
}

fn comes_back(asks: Asks) -> bool {
    asks == Asks::ComeBack
}

/// C raises the least, and everybody else checks or calls.
fn raises_least(view: &View) -> Reply {
    match view.choices.as_ref().map(|it| &it.raise) {
        Some(Choice::Offered(sizes)) if view.seat == Seat::C => Reply::Act(Action::Raise {
            to: sizes.least.total,
        }),
        _ => calls(view),
    }
}

fn changes(question: &Question) -> Vec<(Seat, Expression, GoesWith)> {
    let looked = question.looked.iter();
    looked.map(|it| (it.seat, it.expression, it.with)).collect()
}

/// "In the account of the table each of the others has the face that they wear at that moment", and
/// "a change stands with the answer that it came with". It is the row of the first end-to-end check
/// of spec #275 about what Casimir is told, with sly and sad in place of daring and downcast. C
/// decides first, then D, the owner and B.
#[test]
fn a_question_says_how_the_others_look_and_what_a_change_came_with() {
    use Expression::{AtEase, Laughing, Sad, Sly};
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, raises_least);
    seats.says = |question| {
        (question.seat == Seat::D).then(|| Line {
            to: To::Table,
            words: "A raise! Naturally.".to_owned(),
            expression: Laughing,
        })
    };
    seats.wears = |question| match question.seat {
        Seat::C => Some(Sly),
        Seat::D => Some(Sad),
        _ => None,
    };
    let mut now = seconds(0.0);
    let calla = until_asked(&mut evening, &mut seats, &mut now, Seat::C, decides);
    assert_eq!(
        calla.faces,
        BTreeMap::from([(Seat::B, AtEase), (Seat::D, AtEase)])
    );
    assert_eq!(calla.looked, []);

    let dorn = until_asked(&mut evening, &mut seats, &mut now, Seat::D, decides);
    let raise = dorn.since.last().expect("her raise");
    assert!(matches!(raise.event, Event::Acted { seat: Seat::C, .. }));
    assert_eq!(
        dorn.faces,
        BTreeMap::from([(Seat::B, AtEase), (Seat::C, Sly)])
    );
    let hers = Looked {
        seat: Seat::C,
        expression: Sly,
        with: GoesWith::Event(raise.at),
        at: raise.at,
        after_line: 0,
    };
    assert_eq!(dorn.looked, [hers]);

    let bram = until_asked(&mut evening, &mut seats, &mut now, Seat::B, decides);
    assert_eq!(bram.faces, BTreeMap::from([(Seat::C, Sly), (Seat::D, Sad)]));
    let his = bram.said.last().expect("his line");
    assert_eq!(
        (his.by, his.expression, his.number),
        (Seat::D, Some(Laughing), 1)
    );
    assert_eq!(
        changes(&bram),
        [
            (Seat::C, Sly, GoesWith::Event(raise.at)),
            (Seat::D, Sad, GoesWith::Line(1)),
        ]
    );
}

/// "A face that stays the same isn't mentioned." C says something as she acts before the flop and
/// on the turn, and nothing on the flop and on the river. B is asked last in every round.
#[test]
fn a_face_that_stays_the_same_is_not_mentioned() {
    use Expression::{Annoyed, AtEase, Laughing};
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(1.0, calls);
    seats.says = |question| {
        let expression = match question.view.board.len() {
            0 => Annoyed,
            4 => Laughing,
            _ => return None,
        };
        (question.seat == Seat::C && decides(question.asks)).then(|| Line {
            to: To::Member(Seat::D),
            words: "Quiet tonight.".to_owned(),
            expression,
        })
    };
    // After the laugh she names none and is at ease.
    seats.wears = |question| (question.view.board.len() == 3).then_some(Annoyed);
    let mut now = seconds(0.0);
    let mut told = Vec::new();
    while evening.view().board.len() < 5 {
        let asked = until_asked(&mut evening, &mut seats, &mut now, Seat::D, decides);
        let hers = asked.looked.into_iter().filter(|it| it.seat == Seat::C);
        told.push((
            asked.view.board.len(),
            asked.faces[&Seat::C],
            hers.map(|it| it.expression).collect::<Vec<_>>(),
        ));
    }
    assert_eq!(
        told,
        [
            (0, Annoyed, vec![]), // as she spoke
            (3, Annoyed, vec![]), // as before
            (4, AtEase, vec![AtEase]),
            (5, AtEase, vec![]),
        ]
    );
}

/// Story 11 of spec #275: a face can change "when somebody was asked for something to say and stays
/// silent". Nothing that anybody did or said goes with it then.
#[test]
fn a_change_without_a_word_or_an_action_stands_by_itself() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(1.0, calls);
    seats.wears = |question| (question.asks == Asks::Speak).then_some(Expression::Amused);
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    evening.say("Bram, and you?", None).expect("words");
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.face(Seat::B) == Some(Face::With(Expression::Amused))
    });
    let moment = evening.view().moment;
    let calla = until_asked(&mut evening, &mut seats, &mut now, Seat::C, decides);
    assert_eq!(
        calla.looked,
        [Looked {
            seat: Seat::B,
            expression: Expression::Amused,
            with: GoesWith::Nothing,
            at: moment,
            after_line: 1,
        }]
    );
}

/// "What is still to come on show is told to nobody, also while Help is open or the evening is
/// paused." And "nobody reads [...] that somebody is thinking". D comes back to their seat while
/// the raise of C, who chose another face with it, has still to come on show.
#[test]
fn nobody_is_told_of_a_face_that_is_still_to_come() {
    use Expression::{AtEase, Sly};
    for paused in [false, true] {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(0.5, raises_least);
        seats.wears = |question| (question.seat == Seat::C).then_some(Sly);
        seats.wakings = [Some((0.8, News::Here))].into();
        let mut now = seconds(0.0);
        until_asked(&mut evening, &mut seats, &mut now, Seat::C, decides);
        seats.ends(Seat::D, 1, now);
        evening.pass(now, &mut seats);
        assert!(evening.wake(Seat::D));
        if paused {
            evening.hold(true);
            let asked = seats.asked.len();
            for later in [0.0, 1.0, 3600.0] {
                now += seconds(later);
                evening.pass(now, &mut seats);
            }
            assert!(seats.coming.is_empty(), "her answer has come");
            assert!(evening.comes_back(Seat::D), "and so has D");
            assert_eq!(seats.asked.len(), asked);
            evening.hold(false);
        }
        let back = until_asked(&mut evening, &mut seats, &mut now, Seat::D, comes_back);
        assert!(seats.coming.iter().all(|it| it.1.seat != Seat::C));
        assert!(!matches!(
            back.view.history.last(),
            Some(Event::Acted { .. })
        ));
        assert_eq!(back.faces[&Seat::C], AtEase, "paused: {paused}");
        assert_eq!(back.looked, []);

        let decides = until_asked(&mut evening, &mut seats, &mut now, Seat::D, decides);
        assert_eq!(decides.faces[&Seat::C], Sly);
        let raise = decides.since.last().expect("her raise").at;
        assert_eq!(
            changes(&decides),
            [(Seat::C, Sly, GoesWith::Event(raise))],
            "paused: {paused}"
        );
    }
}

/// While a line of theirs waits, they wear the face of that line, and whoever is asked then is told
/// so. What they wear afterwards comes once the owner has read it, and the question after that says
/// which line it goes with, although that line was told before.
#[test]
fn a_change_can_come_after_the_line_that_it_goes_with_was_told() {
    use Expression::{Laughing, Sad};
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(0.5, calls);
    seats.says = |question| {
        (question.seat == Seat::C && question.view.board.is_empty()).then(|| Line {
            to: To::Table,
            words: "Ha!".to_owned(),
            expression: Laughing,
        })
    };
    seats.wears = |question| (question.seat == Seat::C).then_some(Sad);
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    seats.ends(Seat::D, 1, now);
    evening.pass(now, &mut seats);
    assert!(evening.wake(Seat::D));
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        seats.last().asks == Asks::ComeBack
    });
    let back = seats.last();
    assert_eq!(back.faces[&Seat::C], Laughing);
    assert_eq!((back.said.len(), back.looked.len()), (1, 0));
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.comes_back(Seat::D)
    });
    let dorn = until_asked(&mut evening, &mut seats, &mut now, Seat::D, decides);
    assert_eq!(dorn.faces[&Seat::C], Sad);
    assert_eq!(dorn.said, []);
    assert_eq!(changes(&dorn), [(Seat::C, Sad, GoesWith::Line(1))]);
}

/// "Nobody reads of a face of the owner's, or that somebody is thinking or has dozed off." Nor is a
/// member in the account of the others.
#[test]
fn whoever_has_dozed_off_is_told_of_with_the_face_from_before() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(1.0, calls);
    seats.wears = |question| (question.seat == Seat::C).then_some(Expression::Worried);
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.face(Seat::C) == Some(Face::With(Expression::Worried))
    });
    seats.ends(Seat::C, 1, now);
    evening.pass(now, &mut seats);
    assert_eq!(evening.face(Seat::C), Some(Face::DozedOff));
    let bram = until_asked(&mut evening, &mut seats, &mut now, Seat::B, decides);
    assert_eq!(evening.face(Seat::C), Some(Face::DozedOff));
    assert_eq!(bram.faces[&Seat::C], Expression::Worried);
    assert!(seats.asked.iter().all(|it| !it.faces.contains_key(&YOU)));
    assert!(
        seats
            .asked
            .iter()
            .all(|it| !it.faces.contains_key(&it.seat))
    );
}

/// Whoever comes late sees how everybody looks who sits there, and is told of no change from before
/// they came, as they are told of no line. Whoever has not taken their seat has no face.
#[test]
fn whoever_comes_late_is_told_how_everybody_looks_and_no_change_from_before() {
    use Expression::{AtEase, Bored, Sly};
    let mut hall = the_hall();
    let mut seats = Scripted::new(1.0, calls);
    seats.arrives.insert(Seat::C, Arrives::After(seconds(20.0)));
    seats.wears = |question| match (question.seat, question.asks) {
        (Seat::B, Asks::TakeSeat) => Some(Sly),
        (Seat::D, Asks::Decide(_)) => Some(Bored),
        _ => None,
    };
    let mut now = seconds(0.0);
    hall.pass(now, &mut seats);
    let mut evening = sit_down(hall);
    let takes_seat = |asks| asks == Asks::TakeSeat;
    let first = until_asked(&mut evening, &mut seats, &mut now, Seat::B, takes_seat);
    assert_eq!(first.faces, BTreeMap::new());
    let late = until_asked(&mut evening, &mut seats, &mut now, Seat::C, takes_seat);
    assert_eq!(
        late.faces,
        BTreeMap::from([(Seat::B, Sly), (Seat::D, AtEase)])
    );
    assert_eq!(late.looked, []);

    // Much later a fresh session of hers is told of every change since she came.
    let first = until_asked(&mut evening, &mut seats, &mut now, Seat::C, decides);
    assert_eq!(first.looked, []);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.face(Seat::D) == Some(Face::With(Bored))
    });
    let not_awake = running_evening::TurnedAway {
        why: "Nobody opens.".to_owned(),
        remedy: "Try again.".to_owned(),
    };
    let first_fails = [News::TurnedAway(not_awake), News::Here];
    seats.wakings = first_fails.map(|news| Some((0.0, news))).into();
    seats.ends(Seat::C, 1, now);
    evening.pass(now, &mut seats);
    for _ in 0..2 {
        assert!(evening.wake(Seat::C));
        evening.pass(now, &mut seats);
    }
    let fresh = seats.last();
    assert_eq!((fresh.seat, fresh.asks), (Seat::C, Asks::ComeBack));
    assert!(fresh.recalls.is_some());
    let told: Vec<_> = fresh.looked.iter().map(|it| it.seat).collect();
    assert_eq!(told, [Seat::D]);
    assert_eq!(
        fresh.faces,
        BTreeMap::from([(Seat::B, Sly), (Seat::D, Bored)])
    );
}

/// "Help says nothing about faces and is the same whatever anybody wears."
#[test]
fn help_is_the_same_whatever_anybody_wears() {
    let helped = |wears| {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(1.0, varies);
        seats.wears = wears;
        let (mut now, mut help, mut faces) = (seconds(0.0), Vec::new(), Vec::new());
        loop {
            until(&mut evening, &mut seats, &mut now, |evening, _| {
                matches!(evening.waits_for(), WaitsFor::YourDecision | WaitsFor::Deal)
            });
            help.push(Help::of(evening.view()));
            faces.push([Seat::B, Seat::C, Seat::D].map(|seat| evening.face(seat)));
            if evening.waits_for() == WaitsFor::Deal {
                return (help, faces);
            }
            act(&mut evening, calls);
        }
    };
    let (at_ease, calm) = helped(|_| None);
    let (moved, faces) = helped(|question| {
        use Expression::{Furious, Smug, Worried};
        Some([Furious, Smug, Worried][question.view.moment.position % 3])
    });
    assert!(at_ease.len() > 2);
    assert_ne!(calm, faces);
    assert_eq!(at_ease, moved);
}

/// The owner acts with words while a line waits, and so reads it. The change goes with that line,
/// which stands before what the owner did.
#[test]
fn a_change_goes_with_its_line_although_the_owner_acted_since() {
    use Expression::{Laughing, Sad};
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(1.0, calls);
    seats.says = |question| {
        (question.seat == Seat::D && decides(question.asks)).then(|| Line {
            to: To::Member(YOU),
            words: "Well?".to_owned(),
            expression: Laughing,
        })
    };
    seats.wears = |question| (question.seat == Seat::D).then_some(Sad);
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some() && evening.view().decision.is_some_and(|it| it.seat == YOU)
    });
    let line = evening.unread().expect("the line").number;
    let decision = evening.view().decision.expect("yours").moment;
    let draft = Draft {
        words: "Gladly.",
        began_at: Some(line),
    };
    evening
        .submit_with_words(decision, Action::Call, draft)
        .expect("a legal action");
    let bram = until_asked(&mut evening, &mut seats, &mut now, Seat::B, |_| true);
    assert_eq!(changes(&bram), [(Seat::D, Sad, GoesWith::Line(line))]);
}

/// B raises the least, and everybody else checks or calls.
fn bram_raises(view: &View) -> Reply {
    match view.choices.as_ref().map(|it| &it.raise) {
        Some(Choice::Offered(sizes)) if view.seat == Seat::B && view.board.is_empty() => {
            Reply::Act(Action::Raise {
                to: sizes.least.total,
            })
        }
        _ => calls(view),
    }
}

/// B decides last, and the owner speaks to them meanwhile. So they are asked for words between
/// their answer and the raise that comes of it, and nothing has come on show yet.
fn bram_is_spoken_to_as_he_decides(
    evening: &mut RunningEvening,
    seats: &mut Scripted,
    now: &mut Duration,
) {
    until_asked(evening, seats, now, Seat::B, decides);
    evening.say("Bram, well?", None).expect("words");
    until(evening, seats, now, |_, seats| {
        (seats.last().seat, seats.last().asks) == (Seat::B, Asks::Speak)
    });
    assert_eq!(evening.face(Seat::B), Some(Face::Thinking));
}

/// Somebody can say something while what they did has still to come on show. Once that is read, they
/// look thoughtful again, which nobody is told. The others know them by the face that they saw last,
/// and not by the one from before the line. A change is told of once, when it comes on show.
#[test]
fn a_member_is_known_by_the_face_that_was_seen_last() {
    use Expression::{Annoyed, AtEase, Sad};
    for (stands, change) in [
        (Annoyed, vec![]),
        (Sad, vec![(Seat::B, Sad, GoesWith::Line(2))]),
    ] {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(1.0, bram_raises);
        seats.says = |question| {
            (question.seat == Seat::B && question.asks == Asks::Speak).then(|| Line {
                to: To::Member(Seat::D),
                words: "Again?".to_owned(),
                expression: Annoyed,
            })
        };
        seats.wears = match stands {
            Sad => {
                |question| (question.seat == Seat::B && question.asks == Asks::Speak).then_some(Sad)
            }
            _ => |_| None,
        };
        let mut now = seconds(0.0);
        bram_is_spoken_to_as_he_decides(&mut evening, &mut seats, &mut now);
        let speaks = |asks| asks == Asks::Speak;
        let dorn = until_asked(&mut evening, &mut seats, &mut now, Seat::D, speaks);
        assert_eq!(evening.face(Seat::B), Some(Face::Thinking));
        assert_eq!(dorn.said.last().and_then(|it| it.expression), Some(Annoyed));
        assert_eq!(dorn.faces[&Seat::B], Annoyed);
        assert_eq!(changes(&dorn), []);

        let calla = until_asked(&mut evening, &mut seats, &mut now, Seat::C, decides);
        assert!(matches!(
            calla.since.last().map(|it| &it.event),
            Some(Event::Acted { seat: Seat::B, .. })
        ));
        let faces = BTreeMap::from([(Seat::B, stands), (Seat::D, AtEase)]);
        assert_eq!((calla.faces.clone(), changes(&calla)), (faces, change));
    }
}

/// A face that they name again with nothing to say still goes with what they did, where they chose
/// it.
#[test]
fn a_face_that_is_named_again_still_goes_with_the_action() {
    use Expression::Sly;
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(1.0, bram_raises);
    seats.wears = |question| (question.seat == Seat::B).then_some(Sly);
    let mut now = seconds(0.0);
    bram_is_spoken_to_as_he_decides(&mut evening, &mut seats, &mut now);
    let calla = until_asked(&mut evening, &mut seats, &mut now, Seat::C, decides);
    let raise = calla.since.last().expect("his raise").at;
    assert_eq!(changes(&calla), [(Seat::B, Sly, GoesWith::Event(raise))]);
}
