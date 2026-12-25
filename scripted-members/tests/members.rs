//! The scripted members over whole evenings, with an owner who does much the same.

use std::collections::BTreeMap;
use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Choice, Evening, Event, Seat, Seed};
use running_evening::{Answer, Question, Refused, RunningEvening, Seats, State, WaitsFor};
use scripted_members::{ScriptedMembers, TAKES};

/// The members, and everything the evening asks and refuses.
struct Watched {
    members: ScriptedMembers,
    asked: Vec<Duration>,
    took: Vec<Duration>,
    refused: usize,
}

impl Seats for Watched {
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

/// The owner checks or calls, and folds every fifth time that costs something.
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

/// Forty hands: every answer is legal, comes in time, and between them the members do all that a
/// member can do. So the owner meets bets, raises and shown cards while they judge the rhythm.
#[test]
fn they_answer_every_question_legally_and_in_their_time() {
    let mut evening = evening(7);
    let mut seats = Watched {
        members: ScriptedMembers::new(7),
        asked: Vec::new(),
        took: Vec::new(),
        refused: 0,
    };
    let mut now = Duration::ZERO;
    let mut did: BTreeMap<&str, usize> = BTreeMap::new();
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
                Some(Event::Rebought { .. }) => "rebuys",
                _ => "other",
            };
            *did.entry(what).or_default() += 1;
        }
        match evening.waits_for() {
            WaitsFor::YourDecision => act(&mut evening, turn),
            WaitsFor::YourBuyIn => {
                let hand = evening.view().moment.hand;
                evening.choose(hand, BetweenHands::Rebuy).expect("at zero");
            }
            WaitsFor::Deal if evening.view().moment.hand == 40 => break,
            WaitsFor::Deal => assert!(evening.deal(Seed::recorded(turn as u64))),
            WaitsFor::Answer(seat, State::DozedOff) => panic!("{seat:?} dozed off"),
            WaitsFor::Nothing => panic!("somebody left"),
            _ => now = evening.due(&seats).expect("something is on its way"),
        }
    }
    assert_eq!(evening.view().moment.hand, 40);
    assert_eq!(seats.refused, 0);
    let (shortest, longest) = TAKES;
    assert!(
        seats
            .took
            .iter()
            .all(|took| (shortest..=longest).contains(took))
    );
    let spread =
        seats.took.iter().max().unwrap().as_secs() - seats.took.iter().min().unwrap().as_secs();
    assert!(spread >= 8, "they always take as long");
    println!("{did:#?}");
    for what in [
        "checks",
        "bets",
        "calls",
        "raises",
        "folds",
        "showdowns",
        "rebuys",
    ] {
        assert!(did.contains_key(what), "nobody ever {what}: {did:?}");
    }
}
