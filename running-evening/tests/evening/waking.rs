//! Members who doze off, and how the owner wakes them or goes on without them.
//!
//! The quotes are from issue #97, unless they name another source.

use std::collections::BTreeMap;
use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Seat, Seed};
use running_evening::{
    Absence, Afterwards, Answer, Arrival, Asks, Doing, Dozing, Expression, Face, Line, News,
    Question, Recalls, Refused, Reply, RunningEvening, State, To, TurnedAway, WaitsFor, Wake,
};

use crate::support::{
    Plays, SEATS, Scripted, act, all_in, buy_in, calls, dealt, diagnostic_deal, evening, folds,
    introduction, let_them_talk, seconds, sit_down, the_hall, to, to_the_end, until, until_you,
};

/// Why an attempt came to nothing.
fn not_awake() -> TurnedAway {
    TurnedAway {
        why: "The lamp in the corridor is out.".to_owned(),
        remedy: "Light it, and try again.".to_owned(),
    }
}

/// D has the button, so C decides first. Everybody answers after four seconds, and C's session has
/// ended a second after they were asked.
fn calla_has_ended() -> (RunningEvening, Scripted, Duration) {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        !seats.asked.is_empty()
    });
    now += seconds(1.0);
    seats.ends(Seat::C, 1, now);
    (evening, seats, now)
}

/// "A member dozes off at once when whoever plays them says that their session has ended [...].
/// Play is held at their decision. Nobody acts, folds or buys in for them, in any case."
#[test]
fn whoever_loses_their_session_dozes_off_at_once() {
    let (mut evening, mut seats, now) = calla_has_ended();
    let thinking = WaitsFor::Answer(Seat::C, State::Thinking);
    assert_eq!(
        (evening.waits_for(), evening.dozing(Seat::C)),
        (thinking, None)
    );
    let shown = evening.view().clone();
    for later in [0.0, 1.0, 4000.0] {
        evening.pass(now + seconds(later), &mut seats);
        assert_eq!(evening.dozing(Seat::C), Some(Dozing::SessionEnded));
        assert_eq!(evening.face(Seat::C), Some(Face::DozedOff));
        let asleep = WaitsFor::Answer(Seat::C, State::DozedOff);
        assert_eq!(evening.waits_for(), asleep);
        assert_eq!(evening.view(), &shown, "nothing happened after {later} s");
    }
    assert_eq!((seats.asked.len(), &seats.woken[..]), (1, &[][..]));
    assert_eq!(evening.due(&seats), None);
}

/// "One press is one attempt, and it shows while it runs. Nothing retries by itself." And "the
/// first press continues the member's session. If that fails, the next press starts a fresh one."
#[test]
fn one_press_is_one_attempt() {
    let (mut evening, mut seats, now) = calla_has_ended();
    seats.wakings = [Some((3.0, News::TurnedAway(not_awake()))), None].into();
    assert!(!evening.wake(Seat::C), "nobody knows yet that they sleep");
    evening.pass(now, &mut seats);
    assert!(evening.wake(Seat::C));
    assert!(!evening.wake(Seat::C), "one attempt at a time");
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::BeingWoken));
    assert_eq!(evening.due(&seats), Some(now), "it begins as time passes");
    evening.pass(now, &mut seats);
    assert_eq!(seats.woken, [(Seat::C, Wake::SameSession)]);
    evening.pass(now + seconds(2.9), &mut seats);
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::BeingWoken));

    let why = Dozing::NotWoken(Some(not_awake()));
    for later in [3.0, 4000.0] {
        evening.pass(now + seconds(later), &mut seats);
        assert_eq!(evening.dozing(Seat::C), Some(why.clone()));
        assert_eq!(seats.woken.len(), 1, "nothing is tried again by itself");
    }

    // Nothing is heard of the second attempt, so it comes to nothing after two minutes.
    let now = now + seconds(5000.0);
    assert!(evening.wake(Seat::C));
    evening.pass(now, &mut seats);
    assert_eq!(evening.due(&seats), Some(now + seconds(120.0)));
    evening.pass(now + seconds(119.9), &mut seats);
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::BeingWoken));
    evening.pass(now + seconds(120.0), &mut seats);
    let too_late = Dozing::NotWoken(None);
    assert_eq!(evening.dozing(Seat::C), Some(too_late));
    assert!(evening.wake(Seat::C));
    evening.pass(now + seconds(200.0), &mut seats);
    let tried = [
        Wake::SameSession,
        Wake::FreshSession(2),
        Wake::FreshSession(3),
    ];
    assert_eq!(seats.woken, tried.map(|how| (Seat::C, how)));
}

/// Two minutes without a sign don't call an attempt off. What still comes of it is heard, and it is
/// called off once it no longer matters.
#[test]
fn an_attempt_that_takes_too_long_still_runs() {
    let too_late = |what_comes| {
        let (mut evening, mut seats, now) = calla_has_ended();
        seats.wakings = [Some((130.0, what_comes))].into();
        evening.pass(now, &mut seats);
        evening.wake(Seat::C);
        evening.pass(now, &mut seats);
        evening.pass(now + seconds(120.0), &mut seats);
        let not_in_time = Dozing::NotWoken(None);
        assert_eq!(evening.dozing(Seat::C), Some(not_in_time));
        (evening, seats, now + seconds(130.0))
    };
    let (mut evening, mut seats, now) = too_late(News::TurnedAway(not_awake()));
    evening.pass(now, &mut seats);
    let why = Dozing::NotWoken(Some(not_awake()));
    assert_eq!(evening.dozing(Seat::C), Some(why));

    let (mut evening, mut seats, now) = too_late(News::Here);
    evening.pass(now, &mut seats);
    assert_eq!(evening.dozing(Seat::C), None);
    assert_eq!(seats.last().asks, Asks::ComeBack);

    let (mut evening, mut seats, now) = too_late(News::Here);
    let call = to(&seats.asked[0], Reply::Act(Action::Call));
    seats.coming.push((now - seconds(5.0), call));
    evening.pass(now - seconds(5.0), &mut seats);
    assert_eq!(evening.dozing(Seat::C), None);
    assert_eq!(seats.no_longer_woken, [Seat::C]);
}

/// "A woken member is asked to come back to their seat, and then the question that was open, if it
/// still matters."
#[test]
fn a_woken_member_comes_back_and_is_asked_again() {
    let (mut evening, mut seats, mut now) = calla_has_ended();
    evening.pass(now, &mut seats);
    evening.wake(Seat::C);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    let asked = seats.asked_of(Seat::C);
    let decision = asked[0].asks;
    assert!(matches!(decision, Asks::Decide(_)));
    let asks: Vec<Asks> = asked.iter().map(|question| question.asks).collect();
    assert_eq!(asks, [decision, Asks::ComeBack, decision]);
    assert_eq!(asked[2].view, asked[0].view, "the same decision");
    // The session has gone on. The question that it lost may never have reached it, so what that
    // one told is told again, and nothing else is.
    assert!(asked.iter().all(|question| question.session == 1));
    assert!(!asked[0].since.is_empty());
    assert_eq!(
        (&asked[1].since, asked[2].since.len()),
        (&asked[0].since, 0)
    );
    assert_eq!(
        (&asked[1].recalls, asked[1].introductions.len()),
        (&None, 0)
    );
    assert_eq!(seats.refused, []);
    assert_eq!(evening.dozing(Seat::C), None);
}

/// Whoever is woken and decides nothing all the same gets a fresh session the next time, and not
/// the one that did not help. Once they have decided, it begins again with theirs.
#[test]
fn a_member_can_be_woken_twice_in_a_row() {
    let (mut evening, mut seats, mut now) = calla_has_ended();
    evening.pass(now, &mut seats);
    evening.wake(Seat::C);
    evening.pass(now, &mut seats);
    // The session is here again, and says nothing when it is asked to come back.
    seats.coming.clear();
    assert_eq!(
        (evening.dozing(Seat::C), seats.last().asks),
        (None, Asks::ComeBack)
    );
    assert_eq!(evening.face(Seat::C), Some(Face::Thinking));
    assert_eq!(evening.due(&seats), Some(now + seconds(120.0)));
    now += seconds(120.0);
    evening.pass(now, &mut seats);
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::Silent));
    let comes_back = seats.last().number;
    assert!(evening.wake(Seat::C));
    evening.pass(now, &mut seats);
    let fresh = Wake::FreshSession(2);
    assert_eq!(
        seats.woken,
        [Wake::SameSession, fresh].map(|how| (Seat::C, how))
    );
    assert!(seats.withdrawn.contains(&comes_back));

    // The fresh one comes back to the seat, and then has nothing to say to the decision.
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        matches!(seats.last().asks, Asks::Decide(_))
    });
    seats.coming.clear();
    now += seconds(120.0);
    evening.pass(now, &mut seats);
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::Silent));
    evening.wake(Seat::C);
    until_you(&mut evening, &mut seats, &mut now);
    assert_eq!(seats.woken[2], (Seat::C, Wake::FreshSession(3)));
    assert_eq!(seats.refused, []);

    // This one has decided, so it is the one that goes on the next time.
    seats.ends(Seat::C, 3, now);
    evening.pass(now, &mut seats);
    evening.wake(Seat::C);
    evening.pass(now, &mut seats);
    assert_eq!(seats.woken[3], (Seat::C, Wake::SameSession));
}

/// The same after three refusals in a row, which #85 counts as dozing off (answer 8).
#[test]
fn whoever_keeps_being_refused_is_woken_and_asked_afresh() {
    let mut evening = evening(Seat::D, 1);
    // C owes 2 and cannot check.
    let checks: Plays = |view| match view.seat {
        Seat::C => Reply::Act(Action::Check),
        _ => calls(view),
    };
    let mut seats = Scripted::new(1.0, checks);
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        !seats.asked.is_empty()
    });
    let checks = to(&seats.asked[0], Reply::Act(Action::Check));
    let twice_more = [checks.clone(), checks].map(|it| (now, it));
    seats.coming.extend(twice_more);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        seats.refused.len() == 3
    });
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::KeptBeingRefused));
    seats.plays = calls;
    evening.wake(Seat::C);
    until_you(&mut evening, &mut seats, &mut now);
    assert_eq!(evening.waits_for(), WaitsFor::YourDecision);
}

/// "If the old session answers before it is replaced and the question is still open, the answer
/// counts and the member is awake again."
#[test]
fn an_answer_that_comes_before_the_fresh_session_counts() {
    let (mut evening, mut seats, mut now) = calla_has_ended();
    seats.wakings = [
        Some((1.0, News::TurnedAway(not_awake()))),
        Some((10.0, News::Here)),
    ]
    .into();
    evening.pass(now, &mut seats);
    evening.wake(Seat::C);
    now += seconds(2.0);
    evening.pass(now, &mut seats);
    now += seconds(2.0);
    evening.pass(now, &mut seats);
    assert!(matches!(evening.dozing(Seat::C), Some(Dozing::NotWoken(_))));
    evening.wake(Seat::C);
    evening.pass(now, &mut seats);

    // It comes together with the fresh session, and was there before it.
    let call = to(&seats.asked[0], Reply::Act(Action::Call));
    now += seconds(10.0);
    seats.coming.push((now, call));
    evening.pass(now, &mut seats);
    assert_eq!(
        (evening.dozing(Seat::C), &seats.refused[..]),
        (None, &[][..])
    );
    assert_eq!(seats.no_longer_woken, [Seat::C]);
    until_you(&mut evening, &mut seats, &mut now);
    let theirs: Vec<Asks> = seats.asked_of(Seat::C).iter().map(|it| it.asks).collect();
    assert_eq!(theirs.len(), 1, "they are not asked back: {theirs:?}");
    // The first session still plays them.
    act(&mut evening, calls);
    until_you(&mut evening, &mut seats, &mut now);
    act(&mut evening, calls);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        seats.asked_of(Seat::C).len() == 2
    });
    assert_eq!(seats.last().session, 1);
}

/// What everybody says in the evening below, with each decision before the flop.
fn a_word(question: &Question) -> Option<Line> {
    let before_the_flop = question.view.board.is_empty();
    (before_the_flop && matches!(question.asks, Asks::Decide(_))).then(|| Line {
        to: To::Table,
        words: format!(
            "I am {:?} in hand {}.",
            question.seat, question.view.moment.hand
        ),
        expression: Expression::Smug,
    })
}

/// The row of #85's end-to-end check: C's client ends while they decide, "nobody folds him, the
/// first 'Wake' fails and says why, the second starts a fresh session with his cards, public play
/// and the talk, and the old session's answer is refused."
#[test]
fn a_fresh_session_knows_what_its_member_knew_and_the_old_one_is_refused() {
    let mut evening = sit_down(the_hall());
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    seats.says = a_word;
    seats.means = |view| (view.seat == Seat::C).then_some(Afterwards::TopUp);
    let read_on = |evening: &mut RunningEvening| {
        if let Some(line) = evening.unread().map(|it| it.number) {
            evening.read(line);
        }
    };
    // To the second hand and C's decision on its turn card.
    let asked_of_calla = |seats: &Scripted| {
        let last = seats
            .asked_of(Seat::C)
            .last()
            .map(|it| (it.asks, it.view.clone()));
        last.is_some_and(|(asks, view)| {
            matches!(asks, Asks::Decide(_)) && view.moment.hand == 2 && view.board.len() == 4
        })
    };
    for _ in 0..20_000 {
        evening.pass(now, &mut seats);
        read_on(&mut evening);
        match evening.waits_for() {
            _ if asked_of_calla(&seats) => break,
            WaitsFor::YourDecision => act(&mut evening, calls),
            WaitsFor::Deal => drop(evening.deal(1, Seed::recorded(5))),
            _ => now += seconds(0.1),
        }
    }
    let decision = (*seats.asked_of(Seat::C).last().expect("C decides")).clone();
    seats.ends(Seat::C, 1, now);
    seats.wakings = [
        Some((2.0, News::TurnedAway(not_awake()))),
        Some((2.0, News::Here)),
    ]
    .into();
    evening.pass(now, &mut seats);
    let shown = evening.view().clone();
    evening.wake(Seat::C);
    for _ in 0..2 {
        evening.pass(now, &mut seats);
        now += seconds(2.0);
    }
    evening.pass(now, &mut seats);
    let why = Dozing::NotWoken(Some(not_awake()));
    assert_eq!(evening.dozing(Seat::C), Some(why));
    assert_eq!(evening.view(), &shown);

    evening.wake(Seat::C);
    evening.pass(now, &mut seats);
    now += seconds(2.0);
    evening.pass(now, &mut seats);
    let fresh = seats.last().clone();
    assert_eq!(
        (fresh.seat, fresh.session, fresh.asks),
        (Seat::C, 2, Asks::ComeBack)
    );
    let everybody = SEATS.map(|seat| (seat, introduction(seat)));
    assert_eq!(fresh.introductions, BTreeMap::from(everybody));
    assert_eq!((fresh.view.seat, &fresh.view), (Seat::C, &decision.view));
    // Everything that happened in public and everything that C heard, from the first hand on.
    let earlier = seats.asked_of(Seat::C);
    let earlier = &earlier[..earlier.len() - 1];
    let since: Vec<_> = earlier.iter().flat_map(|it| it.since.clone()).collect();
    let said: Vec<_> = earlier.iter().flat_map(|it| it.said.clone()).collect();
    assert_eq!((&fresh.since, &fresh.said), (&since, &said));
    assert!(since.iter().any(|it| it.at.hand == 1) && since.iter().any(|it| it.at.hand == 2));
    assert_eq!(said.len(), 6, "three members spoke in each hand: {said:?}");
    let in_hand = |hand| {
        let mut views = earlier.iter().map(|it| &it.view);
        let view = views.find(|view| view.moment.hand == hand && view.private_cards.is_some());
        view.and_then(|view| view.private_cards)
            .expect("C was dealt in")
    };
    let recalls = Recalls {
        cards: [(1, in_hand(1)), (2, in_hand(2))].into(),
        afterwards: Some(Afterwards::TopUp),
    };
    assert_eq!(fresh.recalls, Some(recalls));

    // What the old session answers now, to its own question or to the new ones, counts nowhere.
    let old = |question: &Question, reply| Answer {
        session: 1,
        ..to(question, reply)
    };
    let to_its_own = old(&decision, Reply::Act(Action::Fold));
    let to_the_new = old(&fresh, Reply::TakeSeat);
    seats.coming.insert(0, (now, to_its_own.clone()));
    seats.coming.insert(1, (now, to_the_new.clone()));
    evening.pass(now, &mut seats);
    let refused = [to_its_own, to_the_new].map(|it| (it, Refused::Replaced));
    assert!(seats.refused.ends_with(&refused));
    assert_eq!(evening.view(), &shown);

    // The fresh one comes back, and gets the decision without anything told twice.
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        matches!(seats.last().asks, Asks::Decide(_)) && seats.last().session == 2
    });
    let again = seats.last();
    assert_eq!((again.asks, &again.view), (decision.asks, &decision.view));
    assert_eq!(
        (again.since.len(), again.said.len(), &again.recalls),
        (0, 0, &None)
    );
    assert!(again.introductions.is_empty());
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view() != &shown
    });
}

/// Everybody only calls and checks in the diagnostic deal, so B wins 8 with three sixes: B has 206
/// and the others 198. Nobody talks afterwards.
fn after_a_quiet_hand() -> (RunningEvening, Scripted, Duration) {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    to_the_end(&mut evening, &mut seats, &mut now, calls);
    let_them_talk(&mut evening, &mut seats, &mut now);
    (evening, seats, now)
}

/// "'Deal' waits for a member who has to be woken, names them, can be taken back until the hand
/// starts."
#[test]
fn a_deal_waits_until_a_member_is_awake() {
    let (mut evening, mut seats, mut now) = after_a_quiet_hand();
    seats.ends(Seat::D, 1, now);
    evening.pass(now, &mut seats);
    assert_eq!(
        evening.waits_for(),
        WaitsFor::Answer(Seat::D, State::DozedOff)
    );
    assert_eq!(evening.face(Seat::D), Some(Face::DozedOff));
    assert_eq!(evening.standings()[&Seat::D].doing, Doing::Staying);
    assert!(evening.between_hands());
    assert!(evening.deal(1, Seed::recorded(1)));
    for _ in 0..2 {
        now += seconds(500.0);
        evening.pass(now, &mut seats);
        assert!(evening.deal_waits());
    }
    evening.take_back_deal(1);
    assert!(!evening.deal_waits());
    assert!(evening.deal(1, Seed::recorded(1)));

    evening.wake(Seat::D);
    evening.pass(now, &mut seats);
    assert_eq!(
        (seats.last().seat, seats.last().asks),
        (Seat::D, Asks::ComeBack)
    );
    assert_eq!(
        evening.waits_for(),
        WaitsFor::Answer(Seat::D, State::Thinking)
    );
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().moment.hand == 2
    });
    assert_eq!(evening.dozing(Seat::D), None);
}

/// "Between hands the owner can go on without them: the member leaves with their whole stack as
/// anyone who leaves does, their place stays empty, the totals count them."
#[test]
fn the_owner_goes_on_without_a_member() {
    let (mut evening, mut seats, mut now) = after_a_quiet_hand();
    assert!(!evening.go_on_without(1, Seat::D), "they are awake");
    seats.ends(Seat::D, 1, now);
    seats.wakings = [None].into();
    evening.pass(now, &mut seats);
    evening.deal(1, Seed::recorded(1));
    evening.wake(Seat::D);
    evening.pass(now, &mut seats);
    assert!(
        !evening.go_on_without(2, Seat::D),
        "that hand has not been played"
    );
    assert!(evening.go_on_without(1, Seat::D));
    assert!(!evening.go_on_without(1, Seat::D));
    assert!(!evening.view().members.contains_key(&Seat::D));
    let dorn = &evening.standings()[&Seat::D];
    assert_eq!(
        (dorn.chips, &dorn.doing),
        (198, &Doing::Left { after_hand: 1 })
    );
    assert_eq!(
        (dorn.account.taken_away, evening.face(Seat::D)),
        (Some(198), None)
    );
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().moment.hand == 2
    });
    assert_eq!(seats.no_longer_woken, [Seat::D]);
    assert_eq!(evening.view().members.len(), 3);
}

/// "Waking [...] at a buy-in", and "nobody acts, folds or buys in for them, in any case."
#[test]
fn a_member_at_zero_is_woken_or_left_behind() {
    // Everybody goes all-in and B wins the 800, so C is asked first and D after them.
    let ended = || {
        let mut evening = dealt(diagnostic_deal());
        let mut seats = Scripted::new(4.0, all_in);
        let mut now = seconds(0.0);
        until_you(&mut evening, &mut seats, &mut now);
        act(&mut evening, all_in);
        until(&mut evening, &mut seats, &mut now, |_, seats| {
            matches!(seats.last().asks, Asks::BuyInOrLeave { .. })
        });
        assert_eq!(seats.last().seat, Seat::C);
        seats.ends(Seat::C, 1, now);
        now += seconds(500.0);
        evening.pass(now, &mut seats);
        let sleeps = Doing::AtZero(Some(State::DozedOff));
        assert_eq!(evening.standings()[&Seat::C].doing, sleeps);
        (evening, seats, now)
    };
    let (mut evening, mut seats, mut now) = ended();
    evening.wake(Seat::C);
    until_you(&mut evening, &mut seats, &mut now);
    let asks: Vec<Asks> = seats.asked_of(Seat::C).iter().map(|it| it.asks).collect();
    let buys_in = Asks::BuyInOrLeave { after_hand: 1 };
    assert!(
        asks.ends_with(&[buys_in, Asks::ComeBack, buys_in]),
        "{asks:?}"
    );
    assert_eq!(
        evening.standings()[&Seat::C].doing,
        Doing::BoughtInAgain(200)
    );

    let (mut evening, mut seats, mut now) = ended();
    let open = seats.last().number;
    assert!(evening.go_on_without(1, Seat::C));
    until_you(&mut evening, &mut seats, &mut now);
    assert!(seats.withdrawn.contains(&open));
    let standings = evening.standings();
    assert_eq!(standings[&Seat::C].doing, Doing::Left { after_hand: 1 });
    assert_eq!(standings[&Seat::C].account.taken_away, Some(0));
    assert_eq!(standings[&Seat::D].doing, Doing::BoughtInAgain(200));
}

/// Whoever has just gone home need not be woken, even if their session ends before that has come on
/// show.
#[test]
fn a_session_that_ends_as_its_member_goes_home_holds_nothing_up() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, all_in);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    act(&mut evening, all_in);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        matches!(seats.last().asks, Asks::BuyInOrLeave { .. })
    });
    let leaves = to(seats.last(), Reply::BetweenHands(BetweenHands::Leave));
    assert_eq!(leaves.seat, Seat::C);
    seats.ends(Seat::C, 1, now);
    seats.coming.push((now, leaves));
    evening.hold(true);
    evening.pass(now, &mut seats);
    assert_eq!(seats.refused, []);
    let sits = evening.view().members.contains_key(&Seat::C);
    assert!(sits, "it has not come on show yet");
    assert_eq!(evening.dozing(Seat::C), None);
    evening.hold(false);
    until_you(&mut evening, &mut seats, &mut now);
    buy_in(&mut evening, &mut seats, &mut now);
    assert_eq!(evening.waits_for(), WaitsFor::Deal);
    assert!(!evening.view().members.contains_key(&Seat::C));
    assert!(!evening.wake(Seat::C) && !evening.go_on_without(1, Seat::C));
}

/// Both others leave after the first hand, and D has dozed off by then. Going on without D leaves
/// the owner alone, which ends the evening as when anybody goes home last.
#[test]
fn the_last_member_can_leave_asleep() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, calls);
    seats.means = |view| (view.seat != Seat::D).then_some(Afterwards::Leave);
    let mut now = seconds(0.0);
    to_the_end(&mut evening, &mut seats, &mut now, calls);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().members.len() == 2 && evening.looks_for_words().is_none()
    });
    seats.ends(Seat::D, 1, now);
    evening.pass(now, &mut seats);
    assert!(evening.go_on_without(1, Seat::D));
    assert_eq!(evening.waits_for(), WaitsFor::Nothing);
    let ending = evening.ending().expect("nobody else is there");
    let left = [Seat::B, Seat::C, Seat::D].map(|seat| (seat, 1));
    assert_eq!(ending.left, BTreeMap::from(left));
    let taken_away = ending.accounts.values().map(|it| it.taken_away);
    assert_eq!(
        taken_away.collect::<Vec<_>>(),
        [198, 206, 198, 198].map(Some)
    );
}

/// "What was settled during the hand" needs nobody to be awake: whoever said that they leave does.
#[test]
fn a_member_who_said_so_leaves_asleep() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, folds);
    seats.means = |view| (view.seat == Seat::C).then_some(Afterwards::Leave);
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    assert_eq!(seats.asked_of(Seat::C).len(), 1);
    seats.ends(Seat::C, 1, now);
    evening.pass(now, &mut seats);
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::SessionEnded));
    assert_eq!(evening.waits_for(), WaitsFor::YourDecision, "play goes on");
    evening.wake(Seat::C);
    seats.wakings = [None].into();
    to_the_end(&mut evening, &mut seats, &mut now, folds);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    assert!(!evening.view().members.contains_key(&Seat::C));
    evening.pass(now, &mut seats);
    assert_eq!(seats.no_longer_woken, [Seat::C]);
}

/// "A member who is only looking for something to say still holds nothing up, unless their session
/// has ended." Then they keep their chance until they are awake.
#[test]
fn a_member_who_looked_for_words_keeps_their_chance() {
    let after_the_hand = || {
        let mut evening = dealt(diagnostic_deal());
        let mut seats = Scripted::new(4.0, calls);
        let mut now = seconds(0.0);
        to_the_end(&mut evening, &mut seats, &mut now, calls);
        let looks = evening.looks_for_words().expect("everybody has a chance");
        evening.pass(now, &mut seats);
        assert_eq!((seats.last().seat, seats.last().asks), (looks, Asks::Speak));
        seats.ends(looks, 1, now);
        evening.pass(now, &mut seats);
        assert_eq!(evening.dozing(looks), Some(Dozing::SessionEnded));
        (evening, seats, now, looks)
    };
    let (mut evening, mut seats, mut now, asleep) = after_the_hand();
    let sleeps = WaitsFor::Answer(asleep, State::DozedOff);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.looks_for_words().is_none()
    });
    assert_eq!(
        evening.waits_for(),
        sleeps,
        "the others have had their chance"
    );
    evening.wake(asleep);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });
    let_them_talk(&mut evening, &mut seats, &mut now);
    let asks: Vec<Asks> = seats.asked_of(asleep).iter().map(|it| it.asks).collect();
    assert!(
        asks.ends_with(&[Asks::Speak, Asks::ComeBack, Asks::Speak]),
        "{asks:?}"
    );

    // Whoever deals does not wait for words, but does for whoever has to be woken.
    let (mut evening, mut seats, mut now, asleep) = after_the_hand();
    evening.deal(1, Seed::recorded(1));
    now += seconds(500.0);
    evening.pass(now, &mut seats);
    assert_eq!((evening.waits_for(), evening.deal_waits()), (sleeps, true));
    evening.wake(asleep);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().moment.hand == 2
    });
    assert_eq!(
        seats.asked_of(asleep).last().map(|it| it.asks),
        Some(Asks::ComeBack)
    );
}

/// During a hand nobody waits for the words of a member who sleeps, only for their decision. What
/// the owner said to them is still theirs to answer once they are awake.
#[test]
fn play_goes_on_without_the_words_of_whoever_sleeps() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    seats.ends(Seat::C, 1, now);
    evening.pass(now, &mut seats);
    evening.say("Calla, are you there?", None).expect("words");
    assert_eq!(evening.looks_for_words(), None);
    act(&mut evening, calls);
    until_you(&mut evening, &mut seats, &mut now);
    act(&mut evening, calls);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::Answer(Seat::C, State::DozedOff)
    });
    assert_eq!(
        seats.asked_of(Seat::C).len(),
        1,
        "nobody asks whoever sleeps"
    );
    evening.wake(Seat::C);
    until_you(&mut evening, &mut seats, &mut now);
    assert!(matches!(seats.asked_of(Seat::C)[2].asks, Asks::Decide(_)));
}

/// Before the first hand nobody can be left behind, and it is dealt once everybody is awake.
#[test]
fn the_first_hand_waits_for_whoever_sleeps() {
    let mut evening = sit_down(the_hall());
    let mut seats = Scripted::new(1.0, calls);
    let mut now = seconds(0.0);
    let silent = |seats: &mut Scripted, seat: Seat| {
        seats.coming.retain(|(_, answer)| answer.seat != seat);
    };
    evening.pass(now, &mut seats);
    silent(&mut seats, Seat::B);
    now += seconds(1.0);
    evening.pass(now, &mut seats);
    assert_eq!(evening.arrival(Seat::C), Arrival::Seated);
    seats.ends(Seat::C, 1, now);
    now += seconds(300.0);
    evening.pass(now, &mut seats);
    let dozing = [Seat::B, Seat::C, Seat::D].map(|seat| evening.dozing(seat));
    assert_eq!(
        dozing,
        [Some(Dozing::Silent), Some(Dozing::SessionEnded), None]
    );

    // Whoever has not taken their seat is called again, and asked afresh.
    assert!(evening.wake(Seat::B) && !evening.wake(Seat::B));
    assert_eq!(evening.arrival(Seat::B), Arrival::OnTheWay);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.arrival(Seat::B) == Arrival::Seated && evening.looks_for_words().is_none()
    });
    let called = seats.called.iter().filter(|(seat, _)| *seat == Seat::B);
    assert_eq!(called.count(), 2);
    now += seconds(300.0);
    evening.pass(now, &mut seats);
    assert_eq!(
        (evening.waits_for(), evening.view().history.len()),
        (WaitsFor::Arrivals, 0)
    );
    evening.wake(Seat::C);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.is_arriving()
    });
}

/// A session that ends before its member has taken their seat leaves them unable to come, and they
/// are called again as whoever is turned away.
#[test]
fn whose_session_ends_on_the_way_in_is_called_again() {
    let mut evening = sit_down(the_hall());
    let mut seats = Scripted::new(1.0, calls);
    let mut now = seconds(0.0);
    evening.pass(now, &mut seats);
    let question = seats.asked_of(Seat::D)[0].number;
    seats.ends(Seat::D, 1, now);
    evening.pass(now, &mut seats);
    let ended = Arrival::UnableToCome(Absence::SessionEnded);
    assert_eq!(
        (evening.arrival(Seat::D), &seats.withdrawn[..]),
        (ended, &[question][..])
    );
    seats.ended.clear();
    assert!(evening.call_again(Seat::D));
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.is_arriving()
    });
}

/// While the evening is held nobody is asked anything new, so whoever wakes is asked to come back
/// when it goes on. The attempt itself runs.
#[test]
fn a_member_wakes_while_the_evening_is_held() {
    let (mut evening, mut seats, mut now) = calla_has_ended();
    evening.pass(now, &mut seats);
    evening.hold(true);
    evening.wake(Seat::C);
    for _ in 0..3 {
        evening.pass(now, &mut seats);
        now += seconds(1.0);
    }
    assert_eq!((evening.dozing(Seat::C), seats.asked.len()), (None, 1));
    assert_eq!(evening.due(&seats), None);
    evening.hold(false);
    evening.pass(now, &mut seats);
    assert_eq!(seats.last().asks, Asks::ComeBack);
}

/// Once the evening is over nobody has to be woken, and whoever tries is told.
#[test]
fn the_end_of_the_evening_ends_the_attempt() {
    let (mut evening, mut seats, now) = calla_has_ended();
    seats.wakings = [None].into();
    evening.pass(now, &mut seats);
    evening.wake(Seat::C);
    evening.pass(now, &mut seats);
    evening.end();
    assert_eq!(
        (evening.dozing(Seat::C), evening.wake(Seat::C)),
        (None, false)
    );
    assert_eq!(evening.due(&seats), Some(now));
    evening.pass(now, &mut seats);
    assert_eq!(
        (&seats.withdrawn[..], &seats.no_longer_woken[..]),
        (&[1][..], &[Seat::C][..])
    );
    assert_eq!(evening.due(&seats), None);
}

/// Issue #117: "A member who dozed off and is let go leaves at once, as today", even while the
/// talk after the hand is still running.
#[test]
fn going_on_without_a_dozed_off_member_leaves_at_once_during_talk() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    to_the_end(&mut evening, &mut seats, &mut now, calls);
    // B won 6 and is currently looking for something to say after the hand.
    assert_eq!(evening.looks_for_words(), Some(Seat::B));
    seats.ends(Seat::D, 1, now);
    evening.pass(now, &mut seats);
    assert_eq!(evening.dozing(Seat::D), Some(Dozing::SessionEnded));
    assert!(evening.go_on_without(1, Seat::D));
    assert!(!evening.view().members.contains_key(&Seat::D));
    assert_eq!(
        evening.standings()[&Seat::D].doing,
        Doing::Left { after_hand: 1 }
    );
    assert_eq!(evening.standings()[&Seat::D].account.taken_away, Some(198));
}

/// A member who is going home and loses their session while sitting there for goodbyes neither
/// dozes off nor holds up Deal, and leaves cleanly.
#[test]
fn a_going_home_member_whose_session_ends_does_not_hold_up_deal() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, calls);
    seats.means = |view| (view.seat == Seat::D).then_some(Afterwards::Leave);
    let mut now = seconds(0.0);
    to_the_end(&mut evening, &mut seats, &mut now, calls);
    assert_eq!(evening.standings()[&Seat::D].doing, Doing::GoingHome);
    seats.ends(Seat::D, 1, now);
    evening.pass(now, &mut seats);
    assert_eq!(evening.dozing(Seat::D), None);
    assert!(!evening.view().members.contains_key(&Seat::D));
    assert_eq!(
        evening.standings()[&Seat::D].doing,
        Doing::Left { after_hand: 1 }
    );
    evening.pass(now + seconds(1.0), &mut seats);
    assert_eq!(evening.waits_for(), WaitsFor::Deal);
}

/// A member who was woken in a fresh session keeps that session number while sitting there for
/// goodbyes after the hand, so they still receive and answer goodbyes.
#[test]
fn a_fresh_session_member_still_answers_goodbyes_before_leaving() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, calls);
    let not_awake = not_awake();
    seats.wakings = [
        Some((1.0, News::TurnedAway(not_awake))),
        Some((1.0, News::Here)),
    ]
    .into();
    seats.means = |view| (view.seat == Seat::C).then_some(Afterwards::Leave);
    seats.says = |question| {
        (question.seat == Seat::C && question.asks == Asks::Speak).then(|| Line {
            to: To::Member(Seat::A),
            words: "Good night from the fresh session.".to_owned(),
            expression: Expression::Sincere,
        })
    };
    let mut now = seconds(0.0);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        !seats.asked.is_empty()
    });
    assert_eq!(seats.last().seat, Seat::C);
    seats.ends(Seat::C, 1, now);
    evening.pass(now, &mut seats);
    // First wake fails, second starts session 2.
    assert!(evening.wake(Seat::C));
    evening.pass(now, &mut seats);
    now += seconds(2.0);
    evening.pass(now, &mut seats);
    assert!(evening.wake(Seat::C));
    to_the_end(&mut evening, &mut seats, &mut now, calls);
    assert_eq!(evening.standings()[&Seat::C].doing, Doing::GoingHome);
    evening.say("Good night, Calla.", None).expect("words");
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    let reply = evening.unread().expect("Calla's goodbye").clone();
    assert_eq!(
        (reply.by, &reply.words[..]),
        (Seat::C, "Good night from the fresh session.")
    );
    assert_eq!(seats.last().session, 2);
    assert_eq!(seats.refused, []);
}

/// A going-home member whose session ends while another line is unread (or before settlement has
/// finished standing) does not report `comes_back`, stays at ease rather than `Thinking`, and is
/// not picked as the silent fallback of `say`.
#[test]
fn a_going_home_member_whose_session_ends_never_looks_like_coming_back() {
    // Trigger 1: going-home member's session ends while another member's line is unread.
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, calls);
    seats.means = |view| (view.seat == Seat::D).then_some(Afterwards::Leave);
    seats.says = |question| {
        (question.seat == Seat::B && question.asks == Asks::Speak).then(|| Line {
            to: To::Table,
            words: "Good hand.".to_owned(),
            expression: Expression::AtEase,
        })
    };
    let mut now = seconds(0.0);
    to_the_end(&mut evening, &mut seats, &mut now, calls);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    assert_eq!(evening.standings()[&Seat::D].doing, Doing::GoingHome);
    seats.ends(Seat::D, 1, now);
    evening.pass(now, &mut seats);
    assert_eq!(evening.dozing(Seat::D), None);
    assert!(!evening.comes_back(Seat::D));
    assert_eq!(evening.face(Seat::D), Some(Face::AT_EASE));
    assert_eq!(evening.standings()[&Seat::D].doing, Doing::GoingHome);
    // Saying a line without a name while unread is cleared must not select the ended seat.
    let unread = evening.unread().unwrap().number;
    assert!(evening.read(unread));
    evening.say("Well played.", None).expect("words");
    evening.pass(now, &mut seats);
    assert!(!evening.view().members.contains_key(&Seat::D));

    // Trigger 2: member meant Leave during the hand, session ends before showdown, and hand
    // settles (during the 2-second settlement window before `stood`).
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, folds);
    seats.means = |view| (view.seat == Seat::C).then_some(Afterwards::Leave);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    // Calla has already folded with Afterwards::Leave; end her session before the owner folds.
    seats.ends(Seat::C, 1, now);
    evening.pass(now, &mut seats);
    assert_eq!(evening.dozing(Seat::C), Some(Dozing::SessionEnded));
    act(&mut evening, folds);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().settlement.is_some()
    });
    assert!(!evening.between_hands());
    assert_eq!(evening.dozing(Seat::C), None);
    assert!(!evening.comes_back(Seat::C));
    assert_eq!(evening.face(Seat::C), Some(Face::AT_EASE));
}
