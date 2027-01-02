//! The scripted members over whole evenings, with an owner who does much the same.

use std::collections::BTreeMap;
use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Choice, Evening, Event, Seat, Seed};
use running_evening::{
    Absence, Answer, Arrival, Doing, Dozing, Expression, Hall, Introduction, News, Noted, Question,
    Refused, RunningEvening, Said, Seats, Seen, State, To, TurnedAway, WaitsFor, Wake,
};
use scripted_members::{Arrives, Dozes, ScriptedMembers, TAKES};

/// The members, and everything the evening asks and refuses.
struct Watched {
    members: ScriptedMembers,
    asked: Vec<Duration>,
    took: Vec<Duration>,
    refused: usize,
    /// Why the last answer was refused.
    why: Option<Refused>,
}

impl Seats for Watched {
    fn call(&mut self, seat: Seat, member: usize, now: Duration) {
        self.members.call(seat, member, now);
    }

    fn wake(&mut self, seat: Seat, how: Wake, now: Duration) {
        self.members.wake(seat, how, now);
    }

    fn stop_waking(&mut self, seat: Seat) {
        self.members.stop_waking(seat);
    }

    fn news(&mut self, now: Duration) -> Vec<(Seat, News)> {
        self.members.news(now)
    }

    fn ask(&mut self, question: &Question, now: Duration) {
        self.asked.push(now);
        self.members.ask(question, now);
        let comes = self.members.next_answer().expect("an answer is on its way");
        self.took.push(comes - now);
    }

    fn withdraw(&mut self, question: u32) {
        self.members.withdraw(question);
    }

    fn answers(&mut self, now: Duration) -> Vec<Answer> {
        self.members.answers(now)
    }

    fn refuse(&mut self, answer: &Answer, why: Refused, now: Duration) {
        self.refused += 1;
        self.why = Some(why);
        self.members.refuse(answer, why, now);
    }

    fn next_answer(&self) -> Option<Duration> {
        self.members.next_answer()
    }
}

fn evening(seed: u64) -> RunningEvening {
    let names = ["You", "Bram", "Calla", "Dorn"].map(str::to_owned);
    let seeds = (Seed::recorded(seed), Seed::recorded(seed + 1));
    RunningEvening::start(Evening::live(names, Seat::A, seeds.0, seeds.1), Seat::A)
}

/// The owner checks or calls, and folds now and then.
fn act(evening: &mut RunningEvening, turn: usize) {
    let decision = evening.view().decision.expect("a decision").moment;
    let choices = evening.view().choices.as_ref().expect("the owner's");
    let action = match &choices.check {
        Choice::Offered(_) => Action::Check,
        Choice::Closed(_) if turn.is_multiple_of(5) => Action::Fold,
        Choice::Closed(_) => Action::Call,
    };
    evening.submit(decision, action).expect("a legal action");
}

/// A dozen evenings of up to twenty hands: every answer is legal, comes in time, and between them
/// the members take every action, top up, buy in again, leave with chips and go home without. So
/// the owner meets all of that while they judge the rhythm. Nobody leaves an evening that has
/// hardly begun.
#[test]
fn they_answer_every_question_legally_and_in_their_time() {
    let mut did: BTreeMap<&str, usize> = BTreeMap::new();
    let mut took = Vec::new();
    for seed in 0..12 {
        play(seed, &mut did, &mut took);
    }
    let (shortest, longest) = TAKES;
    assert!(took.iter().all(|took| (shortest..=longest).contains(took)));
    let spread = took.iter().max().unwrap().as_secs() - took.iter().min().unwrap().as_secs();
    assert!(spread >= 8, "they always take as long");
    println!("{did:#?}");
    for what in [
        "checks",
        "bets",
        "calls",
        "raises",
        "folds",
        "showdowns",
        "tops up",
        "rebuys",
        "leaves",
        "goes home",
    ] {
        assert!(did.contains_key(what), "nobody ever {what}: {did:?}");
    }
    assert!(did["hands"] > 120, "the evenings are short: {did:?}");
    assert!(did["lines"] > did["hands"], "they hardly speak: {did:?}");
}

/// A line that came with an action, silence, a line between two members, a reply to the owner's own
/// words, and talk after a hand: whoever plays four hands of any evening, and says something once
/// in each, meets all of it.
#[test]
fn four_hands_hold_every_kind_of_talk() {
    for seed in 0..60 {
        let mut evening = evening(seed);
        let mut members = ScriptedMembers::new(seed);
        let mut now = Duration::ZERO;
        let (mut spoke_in, mut with_actions, mut silent, mut after_hands) = (0, 0, 0, 0);
        for turn in 0..20_000 {
            evening.pass(now, &mut members);
            let (view, hand) = (evening.view(), evening.view().moment.hand);
            let acted = match view.history.last() {
                Some(Event::Acted { seat, .. }) if *seat != Seat::A => Some(*seat),
                _ => None,
            };
            if let Some((line, by)) = evening.unread().map(|it| (it.number, it.by)) {
                with_actions += usize::from(acted == Some(by));
                evening.read(line);
                continue;
            }
            let quiet = evening.said().last().is_none_or(|it| it.at != view.moment);
            silent += usize::from(acted.is_some() && quiet);
            match evening.waits_for() {
                _ if evening.looks_for_words().is_some() => {
                    now = evening.due(&members).expect("something is on its way");
                }
                WaitsFor::YourDecision if spoke_in < hand => {
                    evening.say("You all look tired.", None).expect("words");
                    spoke_in = hand;
                }
                WaitsFor::YourDecision => act(&mut evening, turn),
                WaitsFor::YourBuyIn => {
                    evening.choose(hand, BetweenHands::Rebuy).expect("at zero");
                }
                WaitsFor::Deal => {
                    after_hands += evening.said_after_the_hand().len();
                    if hand == 4 {
                        break;
                    }
                    assert!(evening.deal(hand, Seed::recorded(turn as u64)));
                }
                WaitsFor::Nothing => break,
                _ => now = evening.due(&members).expect("something is on its way"),
            }
        }
        let said = evening.said();
        let of_members = || said.iter().filter(|it| it.by != Seat::A);
        let to_another = |it: &&Said| matches!(it.to, To::Member(seat) if seat != Seat::A);
        let replies = said.windows(2).filter(|two| {
            two[0].by == Seat::A && two[1].by != Seat::A && two[1].to == To::Member(Seat::A)
        });
        let kinds = [
            ("with an action", with_actions),
            ("silence", silent),
            (
                "between two members",
                of_members().filter(to_another).count(),
            ),
            ("replies to the owner", replies.count()),
            ("after a hand", after_hands),
        ];
        for (kind, count) in kinds {
            assert!(count > 0, "evening {seed} has none {kind}: {kinds:?}");
        }
    }
}

fn play(seed: u64, did: &mut BTreeMap<&str, usize>, took: &mut Vec<Duration>) {
    let mut evening = evening(seed);
    let mut seats = Watched {
        members: ScriptedMembers::new(seed),
        asked: Vec::new(),
        took: Vec::new(),
        refused: 0,
        why: None,
    };
    let mut now = Duration::ZERO;
    let mut last = evening.view().moment;
    for turn in 0..20_000 {
        evening.pass(now, &mut seats);
        let view = evening.view();
        if view.moment != last {
            last = view.moment;
            let what = match view.history.last() {
                Some(Event::Acted { seat, action, .. }) if *seat != Seat::A => match action {
                    Action::Check => "checks",
                    Action::Bet { .. } => "bets",
                    Action::Call => "calls",
                    Action::Raise { .. } => "raises",
                    Action::Fold => "folds",
                },
                Some(Event::Showdown { .. }) => "showdowns",
                Some(Event::Rebought { seat, .. }) if *seat != Seat::A => "rebuys",
                Some(Event::ToppedUp { .. }) => "tops up",
                Some(Event::Left { taken_away }) => {
                    assert!(
                        view.moment.hand > 3,
                        "{taken_away:?} after {:?}",
                        view.moment
                    );
                    match taken_away.values().sum() {
                        0 => "goes home",
                        _ => "leaves",
                    }
                }
                _ => "other",
            };
            *did.entry(what).or_default() += 1;
        }
        if let Some(line) = evening.unread().map(|it| it.number) {
            assert!(evening.read(line));
            continue;
        }
        match evening.waits_for() {
            // The owner lets everybody finish.
            _ if evening.looks_for_words().is_some() => {
                now = evening.due(&seats).expect("something is on its way");
            }
            WaitsFor::YourDecision => act(&mut evening, turn),
            WaitsFor::YourBuyIn => {
                let hand = evening.view().moment.hand;
                evening.choose(hand, BetweenHands::Rebuy).expect("at zero");
            }
            WaitsFor::Deal if evening.view().moment.hand == 20 => evening.end(),
            WaitsFor::Deal => {
                let hand = evening.view().moment.hand;
                assert!(evening.deal(hand, Seed::recorded(turn as u64)));
            }
            WaitsFor::Answer(seat, State::DozedOff) => panic!("{seat:?} dozed off"),
            WaitsFor::Nothing => break,
            _ => now = evening.due(&seats).expect("something is on its way"),
        }
    }
    assert!(evening.ending().is_some());
    assert_eq!(seats.refused, 0);
    *did.entry("lines").or_default() += evening.said().len();
    *did.entry("hands").or_default() += evening.view().moment.hand as usize;
    took.extend(seats.took);
}

/// Issue #94: "Scripted members arrive at once, late, only when called again, or never."
#[test]
fn they_arrive_in_every_way_that_a_script_can_say() {
    let arrives = [
        (Seat::B, Arrives::After(Duration::from_secs(20))),
        (Seat::C, Arrives::WhenCalledAgain),
        (Seat::D, Arrives::Never),
    ];
    let mut members = ScriptedMembers::new(1).arriving(arrives.into());
    let mut hall = the_hall();
    let on_time = |seconds| Duration::from_secs(seconds);
    hall.pass(on_time(0), &mut members);
    assert_eq!(hall.arrival(Seat::B), Arrival::OnTheWay);
    let Arrival::UnableToCome(Absence::TurnedAway(why)) = hall.arrival(Seat::C) else {
        panic!("the first call turns Calla away");
    };
    assert_eq!(why.why, "The script turns them away the first time.");
    assert_eq!(why.remedy, "Call again, and they come.");
    assert_eq!(hall.due(&members), Some(on_time(20)));
    hall.pass(on_time(20), &mut members);
    assert_eq!(hall.arrival(Seat::B), Arrival::Here);
    assert!(hall.call_again(Seat::C));
    hall.pass(on_time(20), &mut members);
    assert_eq!(hall.arrival(Seat::C), Arrival::Here);
    hall.pass(on_time(120), &mut members);
    let absent = Arrival::UnableToCome(Absence::NotInTime);
    assert_eq!(hall.arrival(Seat::D), absent);
    hall.call_again(Seat::D);
    hall.pass(on_time(121), &mut members);
    hall.pass(on_time(241), &mut members);
    assert_eq!(
        hall.arrival(Seat::D),
        absent,
        "however often they are called"
    );
}

/// Issue #97: "It is built in the scripted evening with members whose sessions end, come back, fail
/// to come back, or answer after they have been replaced." The owner wakes everybody whenever they
/// can, but for whoever has not come after two attempts, without whom they go on.
#[test]
fn they_doze_off_in_every_way_that_a_script_can_say() {
    let dozes = [
        (Seat::B, Dozes::UntilWoken),
        (Seat::C, Dozes::UntilAFreshSession),
        (Seat::D, Dozes::ForGood),
    ];
    let mut seats = Watched {
        members: ScriptedMembers::new(3).dozing(dozes.into()),
        asked: Vec::new(),
        took: Vec::new(),
        refused: 0,
        why: None,
    };
    let mut evening = evening(3);
    let mut now = Duration::ZERO;
    let mut slept: BTreeMap<Seat, Vec<Dozing>> = BTreeMap::new();
    for turn in 0..20_000 {
        evening.pass(now, &mut seats);
        for seat in [Seat::B, Seat::C, Seat::D] {
            let Some(dozing) = evening.dozing(seat) else {
                continue;
            };
            let slept = slept.entry(seat).or_default();
            if slept.last() != Some(&dozing) {
                slept.push(dozing);
            }
            let hand = evening.view().moment.hand;
            if slept.len() < 5 {
                evening.wake(seat);
            } else {
                evening.go_on_without(hand, seat);
            }
        }
        if let Some(line) = evening.unread().map(|it| it.number) {
            evening.read(line);
        }
        match evening.waits_for() {
            WaitsFor::YourDecision => act(&mut evening, turn),
            WaitsFor::YourBuyIn => {
                let hand = evening.view().moment.hand;
                evening.choose(hand, BetweenHands::Rebuy).expect("open");
            }
            WaitsFor::Deal if evening.view().moment.hand == 6 => evening.end(),
            // Everybody gets their chance to say something first.
            WaitsFor::Deal if evening.looks_for_words().is_none() => {
                let hand = evening.view().moment.hand;
                evening.deal(hand, Seed::recorded(turn as u64));
            }
            WaitsFor::Nothing => break,
            _ => {}
        }
        now = evening.due(&seats).unwrap_or(now).max(now);
    }
    let away = TurnedAway {
        why: "The script has them sleep through the first attempt.".to_owned(),
        remedy: "Wake them again, and they come back.".to_owned(),
    };
    let not_in_time = Dozing::NotWoken(None);
    let expected = [
        (Seat::B, vec![Dozing::SessionEnded]),
        (
            Seat::C,
            vec![Dozing::SessionEnded, Dozing::NotWoken(Some(away))],
        ),
        (
            Seat::D,
            vec![Dozing::SessionEnded, not_in_time.clone(), not_in_time],
        ),
    ];
    for (seat, expected) in expected {
        let mut slept = slept.remove(&seat).unwrap_or_default();
        slept.retain(|it| *it != Dozing::BeingWoken);
        assert_eq!(slept, expected, "{seat:?}");
    }
    let gone = &evening.standings()[&Seat::D].doing;
    assert!(matches!(gone, Doing::Left { .. }), "{gone:?}");
    // The session of Calla's that was replaced has answered all the same.
    assert_eq!((seats.refused, seats.why), (1, Some(Refused::Replaced)));
}

/// Everybody takes their seat in their own time, and most have a word for the owner by name.
#[test]
fn they_take_their_seats_and_greet_the_owner() {
    let mut greeted = 0;
    for seed in 0..20 {
        let mut members = ScriptedMembers::new(seed);
        let seeds = (Seed::recorded(seed), Seed::recorded(seed + 1));
        let yours = Introduction::new("Jo", "").expect("an introduction");
        let mut evening = the_hall().sit_down(yours, seeds.0, seeds.1);
        let mut now = Duration::ZERO;
        while evening.view().history.is_empty() {
            evening.pass(now, &mut members);
            if let Some(line) = evening.unread().map(|it| it.number) {
                evening.read(line);
            }
            now = evening.due(&members).expect("somebody arrives").max(now);
        }
        assert_eq!(evening.arrival(Seat::D), Arrival::Seated);
        let said = evening.said();
        assert!(said.len() <= 3, "one line each at most: {said:?}");
        greeted += said.len();
        assert!(said.iter().all(|it| it.to == To::Member(Seat::A)));
        assert!(said.iter().all(|it| it.words.contains("Jo")), "{said:?}");
    }
    assert!(greeted > 40, "they hardly greet anybody: {greeted} lines");
}

fn the_hall() -> Hall {
    let introduction = |name| Introduction::new(name, "").expect("an introduction");
    let members = ["Bram", "Calla", "Dorn"];
    Hall::open(Seat::A, members.map(|name| vec![introduction(name)]))
}

/// Keeps every question, and answers it as the members do.
struct Asked {
    members: ScriptedMembers,
    questions: Vec<Question>,
}

impl Seats for Asked {
    fn call(&mut self, seat: Seat, member: usize, now: Duration) {
        self.members.call(seat, member, now);
    }

    fn wake(&mut self, seat: Seat, how: Wake, now: Duration) {
        self.members.wake(seat, how, now);
    }

    fn stop_waking(&mut self, seat: Seat) {
        self.members.stop_waking(seat);
    }

    fn news(&mut self, now: Duration) -> Vec<(Seat, News)> {
        self.members.news(now)
    }

    fn ask(&mut self, question: &Question, now: Duration) {
        self.questions.push(question.clone());
        self.members.ask(question, now);
    }

    fn withdraw(&mut self, question: u32) {
        self.members.withdraw(question);
    }

    fn answers(&mut self, now: Duration) -> Vec<Answer> {
        self.members.answers(now)
    }

    fn refuse(&mut self, answer: &Answer, why: Refused, _: Duration) {
        panic!("{answer:?} does not count: {why:?}");
    }

    fn next_answer(&self) -> Option<Duration> {
        self.members.next_answer()
    }
}

/// Issue #276: "The scripted members choose standing faces too, from what was public and by chance." In four hands their
/// faces change many times, and the same question with other cards in it is answered with the same face.
#[test]
fn they_choose_their_faces_from_what_everybody_sees() {
    let mut evening = evening(7);
    let mut members = Asked {
        members: ScriptedMembers::new(7),
        questions: Vec::new(),
    };
    let mut now = Duration::ZERO;
    let mut faces: Vec<Expression> = Vec::new();
    for turn in 0..2_000 {
        evening.pass(now, &mut members);
        for note in evening.take_notes() {
            if let Noted::Seen(Seen::Looks { expression, .. }) = note {
                faces.push(expression);
            }
        }
        if let Some(line) = evening.unread().map(|it| it.number) {
            evening.read(line);
            continue;
        }
        match evening.waits_for() {
            WaitsFor::YourDecision => act(&mut evening, turn),
            WaitsFor::Deal if evening.view().moment.hand == 4 => break,
            WaitsFor::Deal => {
                let hand = evening.view().moment.hand;
                assert!(evening.deal(hand, Seed::recorded(u64::from(hand))));
            }
            WaitsFor::YourBuyIn => break,
            _ => {
                now = evening
                    .due(&members)
                    .unwrap_or(now + Duration::from_secs(1))
            }
        }
    }
    assert!(faces.len() >= 8, "{faces:?}");
    faces.sort_unstable();
    faces.dedup();
    assert!(faces.len() >= 4, "{faces:?}");

    let other = ["Q\u{2665}", "4\u{2665}"].map(|it| it.parse().expect("a card"));
    let chosen = |question: &Question| {
        let mut alone = ScriptedMembers::new(11);
        alone.ask(question, Duration::ZERO);
        let answers = alone.answers(Duration::from_secs(60));
        answers[0].wears.expect("a face with every answer")
    };
    for question in &members.questions {
        let mut otherwise = question.clone();
        otherwise.view.private_cards = Some(other);
        assert_eq!(chosen(question), chosen(&otherwise));
    }
}
