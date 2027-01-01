//! The face that everybody at the table sees on each member.
//!
//! Issue #96 and "The members, their voices and faces" of spec #85 say which one it is and when.

use poker_unfolded::{Action, Seat};
use running_evening::{
    Afterwards, Answer, Arrival, Asks, Expression, Face, Line, Question, Refused, Reply,
    RunningEvening, State, To, Unsayable, WaitsFor,
};

use crate::support::{
    Arrives, SEATS, Scripted, act, calls, evening, seconds, sit_down, the_hall, to, to_the_end,
    until,
};

const AT_EASE: Option<Face> = Some(Face::AT_EASE);

fn faces(evening: &RunningEvening) -> [Option<Face>; 4] {
    SEATS.map(|seat| evening.face(seat))
}

/// C, who acts first with the button at D, needles D with every action.
fn calla_is_sly(question: &Question) -> Option<Line> {
    (question.seat == Seat::C).then(|| Line {
        to: To::Member(Seat::D),
        words: "Quiet tonight.".to_owned(),
        expression: Expression::Sly,
    })
}

/// "The speaker wears it from the moment the line comes on show until the line is read", and
/// "thinking while a question to them is open". C is asked first, and D after C.
#[test]
fn a_face_stays_with_its_line_until_that_is_read() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = calla_is_sly;
    let mut now = seconds(0.0);
    assert_eq!(faces(&evening), [None, AT_EASE, AT_EASE, AT_EASE]);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        !seats.asked.is_empty()
    });
    let thinking = Some(Face::Thinking);
    assert_eq!(faces(&evening), [None, AT_EASE, thinking, AT_EASE]);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        // Between the answer and the line that comes with it, nothing of it can be seen.
        let seen = faces(evening)[2];
        assert!(evening.unread().is_some() || seen == thinking || seen == AT_EASE);
        evening.unread().is_some()
    });
    let sly = Some(Face::With(Expression::Sly));
    for later in [0.0, 1.0, 40_000.0] {
        evening.pass(now + seconds(later), &mut seats);
        assert_eq!(faces(&evening), [None, AT_EASE, sly, AT_EASE]);
    }
    let line = evening.unread().expect("a line").number;
    assert!(evening.read(line));
    evening.pass(now + seconds(40_000.0), &mut seats);
    assert_eq!(faces(&evening), [None, AT_EASE, AT_EASE, thinking]);
}

/// "Dozed off when they have stopped answering", which is after two minutes, by answer 6 of spec
/// #85: "If the answer still comes and the question is still open, it counts and they're awake
/// again."
#[test]
fn whoever_has_stopped_answering_looks_asleep_until_they_answer() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(130.0, calls);
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::Answer(Seat::C, State::DozedOff)
    });
    let asleep = Some(Face::DozedOff);
    assert_eq!(faces(&evening), [None, AT_EASE, asleep, AT_EASE]);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        seats.asked.len() == 2
    });
    assert_eq!(
        faces(&evening),
        [None, AT_EASE, AT_EASE, Some(Face::Thinking)]
    );
}

/// "Thinking while a question to them is open" holds for something to say as well. The owner
/// speaks to D at their own decision. Once they go on, nobody waits for D's words any more, and B
/// decides next.
#[test]
fn whoever_looks_for_words_looks_thoughtful() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    evening.say("Dorn, are you awake?", None).expect("words");
    evening.pass(now, &mut seats);
    assert_eq!(evening.looks_for_words(), Some(Seat::D));
    let thinking = Some(Face::Thinking);
    assert_eq!(faces(&evening), [None, AT_EASE, AT_EASE, thinking]);
    act(&mut evening, calls);
    evening.pass(now, &mut seats);
    assert_eq!(faces(&evening), [None, thinking, AT_EASE, AT_EASE]);
}

/// "An empty place has no face, and nothing looks one up for a member who has left." Nor has
/// anybody who is still on their way.
#[test]
fn an_empty_place_has_no_face() {
    let mut seats = Scripted::new(1.0, calls);
    seats.arrives = [(Seat::D, Arrives::After(seconds(30.0)))].into();
    let mut hall = the_hall();
    let mut now = seconds(0.0);
    hall.pass(now, &mut seats);
    let mut evening = sit_down(hall);
    assert_eq!(faces(&evening), [None, None, None, None]);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.arrival(Seat::B) == Arrival::Seated && evening.arrival(Seat::C) == Arrival::Seated
    });
    assert_eq!(evening.face(Seat::D), None);
    assert!(evening.face(Seat::B).is_some() && evening.face(Seat::C).is_some());

    seats.means = |view| (view.seat == Seat::C).then_some(Afterwards::Leave);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.is_arriving()
    });
    assert_eq!(faces(&evening)[1..], [AT_EASE; 3]);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    to_the_end(&mut evening, &mut seats, &mut now, calls);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.view().members.contains_key(&Seat::C)
    });
    assert_eq!(evening.face(Seat::C), None);
    assert!(evening.face(Seat::B).is_some() && evening.face(Seat::D).is_some());
}

/// The last of the others ends the evening by going home, and no event shows that to the owner.
#[test]
fn nobody_who_went_home_has_a_face_at_the_end() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(1.0, calls);
    seats.means = |_| Some(Afterwards::Leave);
    let mut now = seconds(0.0);
    to_the_end(&mut evening, &mut seats, &mut now, calls);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.ending().is_some()
    });
    assert_eq!(faces(&evening), [None; 4]);
}

/// "A member may choose among their own 15. An answer with any other face is refused with the
/// reason, like a line that can't be said", and so its action doesn't count either. C has the 13
/// that everybody has and the two that the spec gives Hedvig. D has none of their own.
#[test]
fn a_member_has_only_their_own_faces() {
    use Expression::{
        BothEarsUp, Coveting, DelightedOutrage, Examining, EyesOnTheExits, FarAway, FlatStare,
        GentleNo, LickingThePencil, LittleBow, MortallyWounded, Outbid, OverTheRimOfHerMug,
        SalesmansRegret, StruckByInspiration, TakingAim,
    };
    let hers = Expression::EVERYBODYS
        .into_iter()
        .chain([Examining, FlatStare]);
    let hall = the_hall().with_expressions([((Seat::C, 0), hers.collect())].into());
    let mut evening = sit_down(hall);
    let mut seats = Scripted::new(1.0, calls);
    let mut now = seconds(0.0);
    let to_decide = |seat| {
        move |_: &RunningEvening, seats: &Scripted| {
            let last = seats.asked.last();
            last.is_some_and(|it| it.seat == seat && matches!(it.asks, Asks::Decide(_)))
        }
    };
    let with = |question: &Question, expression| Answer {
        line: Some(Line {
            to: To::Table,
            words: "Quiet tonight.".to_owned(),
            expression,
        }),
        ..to(question, Reply::Act(Action::Call))
    };

    until(&mut evening, &mut seats, &mut now, to_decide(Seat::C));
    let shown = evening.view().clone();
    let question = seats.last().clone();
    for not_hers in [
        SalesmansRegret,
        LittleBow,
        MortallyWounded,
        StruckByInspiration,
        TakingAim,
        FarAway,
        Coveting,
        Outbid,
        EyesOnTheExits,
        BothEarsUp,
        LickingThePencil,
        DelightedOutrage,
        OverTheRimOfHerMug,
        GentleNo,
    ] {
        let answer = with(&question, not_hers);
        seats.refused.clear();
        seats.coming = vec![(now, answer.clone())];
        evening.pass(now, &mut seats);
        let why = Refused::Unsayable(Unsayable::NotTheirFace(not_hers));
        assert_eq!(seats.refused, [(answer, why)]);
        assert_eq!((evening.view(), evening.said()), (&shown, &[][..]));
    }
    seats.coming = vec![(now, with(&question, Examining))];
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    assert_eq!(evening.face(Seat::C), Some(Face::With(Examining)));

    let line = evening.unread().expect("a line").number;
    assert!(evening.read(line));
    until(&mut evening, &mut seats, &mut now, to_decide(Seat::D));
    let answer = with(seats.last(), Examining);
    seats.refused.clear();
    seats.coming = vec![(now, answer.clone())];
    evening.pass(now, &mut seats);
    let why = Refused::Unsayable(Unsayable::NotTheirFace(Examining));
    assert_eq!(seats.refused, [(answer, why)]);
}
