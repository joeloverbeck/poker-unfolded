//! The face that everybody at the table sees on each member.
//!
//! "Which face shows" of spec #275 says which one it is and when, and issue #276 what a member can
//! choose. Issue #96 and "The members, their voices and faces" of spec #85 came before them.

use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Choice, Event, Seat, Seed, View};
use running_evening::{
    Afterwards, Answer, Arrival, Asks, CameWith, Draft, Expression, Expressions, Face, Line, News,
    Noted, Question, Refused, Reply, RunningEvening, Seen, State, To, Unsayable, Unwearable,
    WaitsFor,
};

use crate::support::{
    Arrives, SEATS, Scripted, Wears, act, all_in, calls, dealt, diagnostic_deal, evening, folds,
    seconds, sit_down, the_hall, to, to_the_end, until,
};

const AT_EASE: Option<Face> = Some(Face::AT_EASE);
const THINKING: Option<Face> = Some(Face::Thinking);

const fn wears(expression: Expression) -> Option<Face> {
    Some(Face::With(expression))
}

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

/// Issue #276: "Somebody who has answered looks thoughtful until what they did comes on show", and
/// "after a line, the standing face shows as soon as the owner has read it". It stands "until their
/// next answer, also through other lines". C is asked first, and D after C.
#[test]
fn a_line_keeps_its_face_and_another_stands_after_it() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.says = calla_is_sly;
    seats.wears = |question| (question.seat == Seat::C).then_some(Expression::Sad);
    let mut now = seconds(0.0);
    assert_eq!(faces(&evening), [None, AT_EASE, AT_EASE, AT_EASE]);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        !seats.asked.is_empty()
    });
    assert_eq!(faces(&evening), [None, AT_EASE, THINKING, AT_EASE]);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        // Between the answer and the line that comes with it, nothing of it can be seen.
        assert!(evening.unread().is_some() || faces(evening)[2] == THINKING);
        evening.unread().is_some()
    });
    for later in [0.0, 1.0, 40_000.0] {
        evening.pass(now + seconds(later), &mut seats);
        assert_eq!(
            faces(&evening),
            [None, AT_EASE, wears(Expression::Sly), AT_EASE]
        );
    }
    let line = evening.unread().expect("a line").number;
    assert!(evening.read(line));
    let sad = wears(Expression::Sad);
    assert_eq!(faces(&evening), [None, AT_EASE, sad, AT_EASE]);
    evening.pass(now + seconds(40_000.0), &mut seats);
    assert_eq!(faces(&evening), [None, AT_EASE, sad, THINKING]);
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
    let hers = Expressions::new(hers, &[]);
    let hall = the_hall().with_expressions([((Seat::C, 0), hers)].into());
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

/// The changes of a standing expression that are new for the record.
fn changes(evening: &mut RunningEvening) -> Vec<(Seat, Expression, CameWith)> {
    let notes = evening.take_notes().into_iter();
    let changes = notes.filter_map(|note| match note {
        Noted::Seen(Seen::Looks {
            seat,
            expression,
            with,
        }) => Some((seat, expression, with)),
        _ => None,
    });
    changes.collect()
}

/// Passes time until the last event on show is one that this member brought about.
fn until_they_act(
    evening: &mut RunningEvening,
    seats: &mut Scripted,
    now: &mut Duration,
    seat: Seat,
) {
    until(evening, seats, now, |evening, _| {
        let last = evening.view().history.last();
        matches!(last, Some(Event::Acted { seat: who, .. }) if *who == seat)
    });
}

/// The same until this member is asked, and for what.
fn until_asked(
    evening: &mut RunningEvening,
    seats: &mut Scripted,
    now: &mut Duration,
    whom: Seat,
    for_what: fn(Asks) -> bool,
) -> Question {
    let before = seats.asked.len();
    until(evening, seats, now, |_, seats| {
        let mut new = seats.asked[before..].iter();
        new.any(|it| it.seat == whom && for_what(it.asks))
    });
    seats.last().clone()
}

fn decides(asks: Asks) -> bool {
    matches!(asks, Asks::Decide(_))
}

/// The first end-to-end check of spec #275. Hedvig sits at C and decides first, then Casimir at D, and
/// Lucian at B after the owner. All three have the six quiet faces.
#[test]
fn faces_outlast_the_line_and_change_without_a_word() {
    use Expression::{Curious, Daring, Downcast, FaintSmile, Impressed, Laughing, Touched};
    const HEDVIG: Seat = Seat::C;
    const CASIMIR: Seat = Seat::D;
    const LUCIAN: Seat = Seat::B;
    fn first(view: &View) -> bool {
        view.moment.hand == 1 && view.board.is_empty()
    }
    fn plays(view: &View) -> Reply {
        let raise = view.choices.as_ref().map(|it| &it.raise);
        match (view.seat, raise) {
            (HEDVIG, Some(Choice::Offered(sizes))) if first(view) => Reply::Act(Action::Raise {
                to: sizes.least.total,
            }),
            (CASIMIR, _) if view.moment.hand == 2 => folds(view),
            _ => calls(view),
        }
    }
    let quiet = [FaintSmile, Touched, Downcast, Daring, Impressed, Curious];
    let theirs = Expressions::new(Expression::EVERYBODYS.into_iter().chain(quiet), &[]);
    let everybody = [LUCIAN, HEDVIG, CASIMIR].map(|seat| ((seat, 0), theirs.clone()));
    let mut evening = sit_down(the_hall().with_expressions(everybody.into()));
    let mut seats = Scripted::new(4.0, plays);
    seats.says = |question| {
        (question.seat == CASIMIR && decides(question.asks) && first(&question.view)).then(|| {
            Line {
                to: To::Table,
                words: "A raise! Naturally.".to_owned(),
                expression: Laughing,
            }
        })
    };
    seats.wears = |question| match (question.seat, question.asks) {
        (HEDVIG, Asks::Decide(at)) if at.hand == 1 => Some(Daring),
        (CASIMIR, Asks::Decide(at)) if at.hand == 1 => Some(Downcast),
        (CASIMIR, Asks::Decide(at)) if at.hand == 2 => Some(Expression::AtEase),
        (LUCIAN, Asks::Speak) if !question.view.board.is_empty() => Some(FaintSmile),
        _ => None,
    };
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.is_arriving()
    });
    assert_eq!(faces(&evening), [None, AT_EASE, AT_EASE, AT_EASE]);

    until_asked(&mut evening, &mut seats, &mut now, HEDVIG, decides);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        let raised = matches!(evening.view().history.last(), Some(Event::Acted { .. }));
        assert_eq!(
            evening.face(HEDVIG),
            [THINKING, wears(Daring)][usize::from(raised)]
        );
        raised
    });
    assert_eq!(
        changes(&mut evening),
        [(HEDVIG, Daring, CameWith::WhatTheyDid)]
    );

    until_they_act(&mut evening, &mut seats, &mut now, CASIMIR);
    let laughs = [None, AT_EASE, wears(Daring), wears(Laughing)];
    assert_eq!(faces(&evening), laughs);
    now += seconds(3600.0);
    evening.pass(now, &mut seats);
    assert_eq!(faces(&evening), laughs, "while his line waits");
    assert_eq!(changes(&mut evening), []);
    let line = evening.unread().expect("his line").number;
    evening.read(line);
    let is_low = [None, AT_EASE, wears(Daring), wears(Downcast)];
    assert_eq!(faces(&evening), is_low);
    assert_eq!(
        changes(&mut evening),
        [(CASIMIR, Downcast, CameWith::TheirLine)]
    );
    now += seconds(180.0);
    evening.pass(now, &mut seats);
    assert_eq!(faces(&evening), is_low, "while the owner thinks");

    act(&mut evening, calls);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().board.len() == 3
    });
    assert_eq!(faces(&evening), is_low, "a new card changes no face");

    evening.say("Bram, and you?", None).expect("words");
    evening.pass(now, &mut seats);
    assert_eq!(evening.looks_for_words(), Some(LUCIAN));
    assert_eq!(evening.face(LUCIAN), THINKING);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.looks_for_words().is_none()
    });
    assert_eq!(evening.face(LUCIAN), wears(FaintSmile));
    assert_eq!(
        changes(&mut evening),
        [(LUCIAN, FaintSmile, CameWith::NothingToSay)]
    );

    to_the_end(&mut evening, &mut seats, &mut now, calls);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.looks_for_words().is_none()
    });
    let after_the_hand = [None, wears(FaintSmile), wears(Daring), wears(Downcast)];
    assert_eq!(faces(&evening), after_the_hand);
    assert!(evening.deal(1, Seed::recorded(77)));
    // The button is at the owner then, so Casimir decides first.
    while evening.waits_for() != WaitsFor::Answer(CASIMIR, State::Thinking) {
        assert_eq!(
            evening.face(CASIMIR),
            wears(Downcast),
            "while the cards come"
        );
        now += seconds(0.1);
        evening.pass(now, &mut seats);
    }
    assert_eq!(evening.view().moment.hand, 2);
    assert_eq!(seats.last().wears, Downcast, "he knows which face he wears");
    until_they_act(&mut evening, &mut seats, &mut now, CASIMIR);
    assert_eq!(evening.face(CASIMIR), AT_EASE, "with his fold");
}

/// Every face that this member wears until `done`, one after the other. The owner calls or checks,
/// and reads each line half a second after it has come.
fn worn_by(
    seat: Seat,
    evening: &mut RunningEvening,
    seats: &mut Scripted,
    now: &mut Duration,
    done: impl Fn(&RunningEvening, &Scripted) -> bool,
) -> Vec<Face> {
    let mut worn = Vec::new();
    for _ in 0..20_000 {
        evening.pass(*now, seats);
        worn.extend(evening.face(seat));
        if done(evening, seats) {
            worn.dedup();
            return worn;
        }
        *now += seconds(0.5);
        if let Some(line) = evening.unread().map(|it| it.number) {
            evening.read(line);
            worn.extend(evening.face(seat));
        } else if evening.waits_for() == WaitsFor::YourDecision {
            act(evening, calls);
        }
    }
    panic!("it never came, at {:?}", evening.view().moment);
}

/// "The face is left out: after an annoyed line, after a laughing line, and without a line. The
/// member is annoyed, at ease, and as before." C speaks before the flop and on the turn.
#[test]
fn a_face_that_is_left_out_follows_from_the_line() {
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
            to: To::Table,
            words: "Quiet tonight.".to_owned(),
            expression,
        })
    };
    let mut now = seconds(0.0);
    let over = |evening: &RunningEvening, _: &Scripted| evening.view().settlement.is_some();
    let worn = worn_by(Seat::C, &mut evening, &mut seats, &mut now, over);
    let thinks = Face::Thinking;
    assert_eq!(
        worn,
        [
            Face::With(AtEase),
            thinks, // before the flop
            Face::With(Annoyed),
            thinks, // on the flop
            Face::With(Annoyed),
            thinks, // on the turn
            Face::With(Laughing),
            Face::With(AtEase),
            thinks, // on the river
            Face::With(AtEase),
        ]
    );
}

/// "Laughing is named as the standing one, or another member's own face. The answer doesn't count,
/// nothing of it shows, its action included, and the session is told why." C has Casimir's two, of
/// which "a little bow" ends with its line.
#[test]
fn a_face_that_cannot_stand_counts_as_little_as_its_action() {
    use Expression::{
        AtEase, Examining, Laughing, LittleBow, MortallyWounded, SalesmansRegret, Sincere,
        Surprised,
    };
    let his = Expression::EVERYBODYS.into_iter();
    let his = Expressions::new(his.chain([SalesmansRegret, LittleBow]), &[LittleBow]);
    let hall = the_hall().with_expressions([((Seat::C, 0), his)].into());
    let mut evening = sit_down(hall);
    let mut seats = Scripted::new(1.0, calls);
    let mut now = seconds(0.0);
    let only_with_a_line = [Laughing, Surprised, Sincere, LittleBow];
    let only_with_a_line = only_with_a_line.map(|it| (it, Unwearable::OnlyWithALine(it)));
    let not_his = [Examining, MortallyWounded].map(|it| (it, Unwearable::NotTheirFace(it)));

    let refuses = |evening: &mut RunningEvening, seats: &mut Scripted, now, answer: Answer| {
        seats.coming.retain(|(_, it)| it.seat != Seat::C);
        for (face, why) in only_with_a_line.into_iter().chain(not_his) {
            let shown = (evening.view().clone(), evening.said().len());
            let answer = Answer {
                wears: Some(face),
                ..answer.clone()
            };
            seats.refused.clear();
            seats.coming.push((now, answer.clone()));
            evening.pass(now, seats);
            assert_eq!(seats.refused, [(answer, Refused::Unwearable(why))]);
            assert_eq!((evening.view(), evening.said().len()), (&shown.0, shown.1));
        }
        let now_his = Answer {
            wears: Some(SalesmansRegret),
            ..answer
        };
        seats.coming.push((now, now_his));
    };

    // Taking a seat is an answer like any other. Asked for something to say, he is at ease again.
    seats.wears = |question| (question.asks == Asks::Speak).then_some(AtEase);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        seats.asked_of(Seat::C).len() == 1
    });
    let to_sit = to(seats.asked_of(Seat::C)[0], Reply::TakeSeat);
    refuses(&mut evening, &mut seats, now, to_sit);
    assert_eq!(evening.face(Seat::C), None, "he has not sat down by it");
    evening.pass(now, &mut seats);
    let as_he_sits_down = (Seat::C, SalesmansRegret, CameWith::TakingTheirSeat);
    assert_eq!(changes(&mut evening), [as_he_sits_down]);

    let question = until_asked(&mut evening, &mut seats, &mut now, Seat::C, decides);
    let with_words = Answer {
        line: Some(Line {
            to: To::Table,
            words: "Quiet tonight.".to_owned(),
            expression: LittleBow,
        }),
        ..to(&question, Reply::Act(Action::Call))
    };
    refuses(&mut evening, &mut seats, now, with_words);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    assert_eq!(
        evening.face(Seat::C),
        wears(LittleBow),
        "it can be spoken with"
    );
    let line = evening.unread().expect("his line").number;
    evening.read(line);
    assert_eq!(evening.face(Seat::C), wears(SalesmansRegret));
}

/// "The game refuses the action, or the answer comes too late. The face stays as it was."
#[test]
fn an_answer_that_does_not_count_changes_no_face() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(1.0, calls);
    seats.wait = None;
    let mut now = seconds(0.0);
    let question = until_asked(&mut evening, &mut seats, &mut now, Seat::C, decides);
    let furious = |question: &Question, reply| Answer {
        wears: Some(Expression::Furious),
        ..to(question, reply)
    };
    let no_check = furious(&question, Reply::Act(Action::Check));
    let call = to(&question, Reply::Act(Action::Call));
    let too_late = furious(&question, Reply::Act(Action::Call));
    seats.coming = vec![(now, no_check), (now, call), (now, too_late)];
    evening.pass(now, &mut seats);
    let why: Vec<Refused> = seats.refused.iter().map(|it| it.1).collect();
    assert!(
        matches!(why[..], [Refused::ByTheGame(_), Refused::NotOpen]),
        "{why:?}"
    );
    until_they_act(&mut evening, &mut seats, &mut now, Seat::C);
    assert_eq!(evening.face(Seat::C), AT_EASE);
    assert_eq!(changes(&mut evening), []);
}

/// "I act while somebody looks for words. They look again as they did before they were asked." C is
/// annoyed since their call.
#[test]
fn whoever_is_no_longer_asked_looks_as_before() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    seats.wears = |question| match question.asks {
        Asks::Speak => Some(Expression::Furious),
        _ => Some(Expression::Annoyed),
    };
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    evening.say("Calla, are you awake?", None).expect("words");
    evening.pass(now, &mut seats);
    assert_eq!(evening.face(Seat::C), THINKING);
    act(&mut evening, calls);
    assert_eq!(evening.face(Seat::C), wears(Expression::Annoyed));
}

/// "Somebody dozes off with a face on, and is woken in the same session, or in a fresh one. They
/// wear it again, and the fresh session is told which it is." And "the tool for answering asks for
/// the standing face with every answer, also when somebody takes their seat or comes back to it".
#[test]
fn whoever_comes_back_wears_the_face_from_before() {
    use Expression::{Bored, Worried};
    for fresh in [false, true] {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(1.0, calls);
        seats.wears = |question| (question.view.board.is_empty()).then_some(Worried);
        let mut now = seconds(0.0);
        // D dozes off over the flop, and has been worried since before it.
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.waits_for() == WaitsFor::YourDecision
        });
        while evening.view().board.is_empty() {
            act(&mut evening, calls);
            until(&mut evening, &mut seats, &mut now, |evening, _| {
                evening.waits_for() == WaitsFor::YourDecision
            });
        }
        act(&mut evening, calls);
        until_asked(&mut evening, &mut seats, &mut now, Seat::D, decides);
        seats.ends(Seat::D, 1, now);
        evening.pass(now, &mut seats);
        assert_eq!(evening.face(Seat::D), Some(Face::DozedOff));

        let fails = News::TurnedAway(running_evening::TurnedAway {
            why: "Nobody opens.".to_owned(),
            remedy: "Try again.".to_owned(),
        });
        let wakings = [
            fresh.then_some(Some((0.0, fails))),
            Some(Some((1.0, News::Here))),
        ];
        seats.wakings = wakings.into_iter().flatten().collect();
        for _ in 0..=usize::from(fresh) {
            assert!(evening.wake(Seat::D));
            evening.pass(now, &mut seats);
        }
        until(&mut evening, &mut seats, &mut now, |_, seats| {
            seats.last().asks == Asks::ComeBack
        });
        assert_eq!(evening.face(Seat::D), THINKING);
        let asked = seats.last().clone();
        assert_eq!((asked.wears, asked.recalls.is_some()), (Worried, fresh));
        changes(&mut evening);
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            !evening.comes_back(Seat::D)
        });
        // The decision is still open, so they think about it again.
        assert_eq!(evening.face(Seat::D), THINKING);
        assert_eq!(seats.last().wears, Worried);
        until_they_act(&mut evening, &mut seats, &mut now, Seat::D);
        assert_eq!(evening.face(Seat::D), wears(Worried));
        assert_eq!(changes(&mut evening), []);
    }

    // They can also come back with another.
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(1.0, calls);
    seats.wears = |question| (question.asks == Asks::ComeBack).then_some(Bored);
    let mut now = seconds(0.0);
    until_asked(&mut evening, &mut seats, &mut now, Seat::C, decides);
    seats.ends(Seat::C, 1, now);
    evening.pass(now, &mut seats);
    assert!(evening.wake(Seat::C));
    until(&mut evening, &mut seats, &mut now, |evening, seats| {
        seats.asked.len() == 3 && !evening.comes_back(Seat::C)
    });
    assert_eq!(seats.last().wears, Bored);
    assert_eq!(
        changes(&mut evening),
        [(Seat::C, Bored, CameWith::ComingBack)]
    );
}

/// "Help or a pause comes between an answer and its event. Nothing is lost, and nothing shows too
/// early."
#[test]
fn a_face_waits_for_its_event_through_a_pause() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(1.0, calls);
    seats.wears = |_| Some(Expression::Smug);
    let mut now = seconds(0.0);
    until_asked(&mut evening, &mut seats, &mut now, Seat::C, decides);
    evening.hold(true);
    for later in [1.0, 2.0, 3600.0] {
        evening.pass(now + seconds(later), &mut seats);
        assert!(seats.coming.is_empty(), "their answer has come");
        assert_eq!(evening.face(Seat::C), THINKING, "after {later} s");
    }
    now += seconds(3600.0);
    evening.hold(false);
    until_they_act(&mut evening, &mut seats, &mut now, Seat::C);
    assert_eq!(evening.face(Seat::C), wears(Expression::Smug));
}

/// "Somebody who has answered looks thoughtful until what they did comes on show", also if the
/// owner speaks to them before that and they have nothing to say. Their last choice shows then, and
/// once. If they make none with their silence, the one from before stands, with what that came
/// with.
#[test]
fn words_between_an_answer_and_its_event_give_no_face_away() {
    use Expression::{Amused, Smug};
    let silent_and_amused: Wears = |question| match question.asks {
        Asks::Speak => Some(Amused),
        _ => Some(Smug),
    };
    let silent: Wears = |question| (question.asks != Asks::Speak).then_some(Smug);
    for (chooses, expression, with) in [
        (silent_and_amused, Amused, CameWith::NothingToSay),
        (silent, Smug, CameWith::WhatTheyDid),
    ] {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(1.0, calls);
        seats.wears = chooses;
        let mut now = seconds(0.0);
        until_asked(&mut evening, &mut seats, &mut now, Seat::C, decides);
        evening.hold(true);
        now += seconds(1.0);
        evening.pass(now, &mut seats);
        evening.hold(false);
        evening.say("Calla, still with us?", None).expect("words");
        evening.pass(now, &mut seats);
        assert_eq!(evening.looks_for_words(), Some(Seat::C));
        assert_eq!(seats.last().wears, Smug, "what they chose last");
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            let acted = |event: &Event| matches!(event, Event::Acted { seat: Seat::C, .. });
            let acted = evening.view().history.iter().any(acted);
            assert_eq!(evening.face(Seat::C) == THINKING, !acted);
            acted
        });
        assert_eq!(evening.face(Seat::C), wears(expression));
        assert_eq!(changes(&mut evening), [(Seat::C, expression, with)]);
    }
}

/// "The private record says of every change when it happened and what it came with." C is sad,
/// laughs with a line and is sad again once it is read. Meanwhile their session ends and they come
/// back, with a word about their face or without one.
#[test]
fn a_face_after_a_line_is_recorded_although_its_speaker_dozed_off_meanwhile() {
    use Expression::{Laughing, Sad};
    fn laughs_after_the_flop(question: &Question) -> Option<Line> {
        let speaks = question.seat == Seat::C && !question.view.board.is_empty();
        (speaks && decides(question.asks)).then(|| Line {
            to: To::Table,
            words: "Of course.".to_owned(),
            expression: Laughing,
        })
    }
    let always: Wears = |_| Some(Sad);
    let not_when_back: Wears = |question| (question.asks != Asks::ComeBack).then_some(Sad);
    for (chooses, with) in [
        (always, CameWith::ComingBack),
        (not_when_back, CameWith::TheirLine),
    ] {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(1.0, calls);
        seats.says = laughs_after_the_flop;
        seats.wears = chooses;
        let mut now = seconds(0.0);
        while evening.unread().is_none() {
            if evening.waits_for() == WaitsFor::YourDecision {
                act(&mut evening, calls);
            }
            until(&mut evening, &mut seats, &mut now, |evening, _| {
                evening.unread().is_some() || evening.waits_for() == WaitsFor::YourDecision
            });
        }
        changes(&mut evening);
        seats.ends(Seat::C, 1, now);
        evening.pass(now, &mut seats);
        assert!(evening.wake(Seat::C));
        let asked = seats.asked.len();
        for _ in 0..3 {
            now += seconds(1.0);
            evening.pass(now, &mut seats);
        }
        assert_eq!(seats.asked[asked].asks, Asks::ComeBack);
        assert_eq!(evening.face(Seat::C), wears(Laughing));
        assert_eq!(changes(&mut evening), []);
        let line = evening.unread().expect("it still waits").number;
        evening.read(line);
        assert_eq!(evening.face(Seat::C), wears(Sad));
        assert_eq!(changes(&mut evening), [(Seat::C, Sad, with)]);
    }
}

/// "After a line, the standing face shows as soon as the owner has read it, also when they act or
/// reply." C speaks as they answer the owner's check or call, and the owner has all three ways of
/// going on.
#[test]
fn a_face_stands_however_the_owner_goes_on_from_the_line() {
    let ways: [fn(&mut RunningEvening, u32); 3] = [
        |evening, line| assert!(evening.read(line)),
        |evening, line| evening.say("Is it?", Some(line)).expect("words"),
        |evening, line| {
            let decision = evening.view().decision.expect("the owner's").moment;
            let draft = Draft {
                words: "Is it?",
                began_at: Some(line),
            };
            let Reply::Act(action) = calls(evening.view()) else {
                panic!("no action");
            };
            let done = evening.submit_with_words(decision, action, draft);
            done.expect("a legal action");
        },
    ];
    for goes_on in ways {
        let mut evening = evening(Seat::D, 1);
        let mut seats = Scripted::new(1.0, calls);
        // The owner's decision follows that of D.
        seats.says = |question| {
            (question.seat == Seat::D && decides(question.asks)).then(|| Line {
                to: To::Table,
                words: "Quiet tonight.".to_owned(),
                expression: Expression::Sly,
            })
        };
        seats.wears = |question| (question.seat == Seat::D).then_some(Expression::Bored);
        let mut now = seconds(0.0);
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.unread().is_some() && evening.view().decision.is_some()
        });
        assert_eq!(evening.face(Seat::D), wears(Expression::Sly));
        let line = evening.unread().expect("their line").number;
        goes_on(&mut evening, line);
        assert_eq!(evening.face(Seat::D), wears(Expression::Bored));
        let their_line = (Seat::D, Expression::Bored, CameWith::TheirLine);
        assert_eq!(changes(&mut evening), [their_line]);
    }
}

/// "I want it to be able to change as somebody buys in again or says with an action that they go
/// home." Everybody goes all-in, and B wins. C buys in again, and D goes home.
#[test]
fn a_face_changes_with_a_buy_in_and_with_going_home() {
    let mut evening = dealt(diagnostic_deal());
    fn plays(view: &View) -> Reply {
        match (view.choices.is_some(), view.seat) {
            (true, _) => all_in(view),
            (false, Seat::D) => Reply::BetweenHands(BetweenHands::Leave),
            (false, _) => Reply::BetweenHands(BetweenHands::Rebuy),
        }
    }
    let mut seats = Scripted::new(4.0, plays);
    seats.wears = |question| match (question.asks, question.seat) {
        (Asks::BuyInOrLeave { .. }, Seat::C) => Some(Expression::Furious),
        (Asks::BuyInOrLeave { .. }, _) => Some(Expression::Sad),
        _ => None,
    };
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    act(&mut evening, all_in);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().settlement.is_some()
    });
    for (seat, expression, with) in [
        (Seat::C, Expression::Furious, CameWith::WhatTheyDid),
        (Seat::D, Expression::Sad, CameWith::GoingHome),
    ] {
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            let doing = evening.standings()[&seat].doing;
            let did = match seat {
                Seat::C => matches!(doing, running_evening::Doing::BoughtInAgain(_)),
                _ => doing == running_evening::Doing::GoingHome,
            };
            assert_eq!(evening.face(seat) == wears(expression), did, "{doing:?}");
            did
        });
        assert_eq!(changes(&mut evening), [(seat, expression, with)]);
    }
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.view().members.contains_key(&Seat::D)
    });
    assert_eq!(evening.face(Seat::D), None);
    assert_eq!(evening.face(Seat::C), wears(Expression::Furious));
}

/// "After a line, the standing face shows as soon as the owner has read it", and the record says so
/// then and not before, also of a goodbye. D laughs as they go home, and looks bored after it.
#[test]
fn a_goodbye_keeps_its_face_until_it_is_read() {
    use Expression::{Bored, Laughing, Sad};
    let mut evening = dealt(diagnostic_deal());
    fn plays(view: &View) -> Reply {
        match view.choices.is_some() {
            true => all_in(view),
            false => Reply::BetweenHands(BetweenHands::Leave),
        }
    }
    let mut seats = Scripted::new(4.0, plays);
    seats.says = |question| {
        let goes = matches!(question.asks, Asks::BuyInOrLeave { .. });
        (goes && question.seat == Seat::D).then(|| Line {
            to: To::Table,
            words: "Good night, all of you.".to_owned(),
            expression: Laughing,
        })
    };
    seats.wears = |question| (question.seat == Seat::D).then_some(Sad);
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    act(&mut evening, all_in);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().settlement.is_some()
    });
    assert_eq!(evening.face(Seat::D), wears(Sad));
    changes(&mut evening);
    seats.wears = |question| (question.seat == Seat::D).then_some(Bored);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    assert_eq!(
        evening.standings()[&Seat::D].doing,
        running_evening::Doing::GoingHome
    );
    assert_eq!(evening.face(Seat::D), wears(Laughing));
    now += seconds(3600.0);
    evening.pass(now, &mut seats);
    assert_eq!(changes(&mut evening), []);
    let line = evening.unread().expect("their goodbye").number;
    evening.read(line);
    assert_eq!(evening.face(Seat::D), wears(Bored));
    assert_eq!(
        changes(&mut evening),
        [(Seat::D, Bored, CameWith::TheirLine)]
    );
}

/// "A face that came without words shows together with what its member did, never before." A hand
/// that the owner breaks off never shows what was still to come, so it shows no face of it either.
#[test]
fn a_hand_that_is_broken_off_shows_no_face_that_was_still_to_come() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(1.0, calls);
    seats.wears = |_| Some(Expression::Smug);
    let mut now = seconds(0.0);
    until_asked(&mut evening, &mut seats, &mut now, Seat::C, decides);
    evening.hold(true);
    now += seconds(1.0);
    evening.pass(now, &mut seats);
    evening.end();
    evening.pass(now, &mut seats);
    assert_eq!(evening.face(Seat::C), AT_EASE);
    assert_eq!(changes(&mut evening), []);
}
