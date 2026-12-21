//! Random legal play over whole live evenings, with top-ups, rebuys and departures.
//!
//! It checks only what the rules keep true whatever happens: every chip is accounted for, one
//! decision is pending or the hand is over, no decision comes twice, and a refusal changes
//! nothing. It never says what a result should be. That is for the tests that take their
//! results from the answer key or work them out by hand.

use std::collections::{BTreeMap, BTreeSet};

use poker_unfolded::{
    Account, Action, AwardReason, BetweenHands, Blind, Card, Choice, Choices, ClosedBy, Evening,
    Event, Moment, NoNextHand, Refusal, Seat, Seed, StagedDeal, StagedTable, Status, Submission,
    SubmissionBetweenHands, View,
};
use unfolded_random::SeededRandom;

use crate::evenings::{Step, choose, take_step};
use crate::live_evenings::{Dealt, ShuffledDeck, live_evening, names, seed};
use crate::support::{SEATS, answer, everything_readable, views};

/// The human leaves after this many hands, if nothing has ended the evening before.
const MOST_HANDS: u32 = 12;

/// How often each case came up.
type Tally = BTreeMap<&'static str, u32>;

/// One evening of random legal play, kept so that a test can play it again.
pub struct RandomEvening {
    evening_seed: u64,
    hand_seeds: Vec<u64>,
    steps: Vec<Step>,
    pub evening: Evening,
    /// Picks what the members do. It has nothing to do with the cards.
    whim: SeededRandom,
    last_decision: Option<Moment>,
    bought_in: u32,
    taken_away: u32,
    tally: Tally,
}

impl RandomEvening {
    /// Plays the evening with this number to its end and checks it at every step.
    pub fn play(number: u64) -> Self {
        let evening_seed = seed(1000 * number);
        let hand_seed = evening_seed + 1;
        let mut played = RandomEvening {
            evening_seed,
            hand_seeds: vec![hand_seed],
            steps: Vec::new(),
            evening: live_evening(Seat::A, evening_seed, hand_seed),
            whim: SeededRandom::new(number),
            last_decision: None,
            bought_in: 800,
            taken_away: 0,
            tally: Tally::new(),
        };
        loop {
            played.play_the_hand();
            played.settle_up();
            if played.evening.is_over() {
                break;
            }
            played.take(Step::NextHand(played.hand_seeds.len() as u32 + 1));
        }
        played.check_the_results();
        played
    }

    fn play_the_hand(&mut self) {
        while let Some(choices) = self.check_the_table() {
            self.check_that_refusals_change_nothing();
            let seat = self.last_decision_seat();
            let action = self.pick_an_action(&choices);
            let submission = answer(&self.evening, seat, action);
            self.take(Step::Acted(submission));
            // The same submission again, as when a message arrives twice.
            let again = self.evening.check(submission);
            let late = [Refusal::NotThePendingDecision, Refusal::BetweenHands];
            assert!(late.map(Err).contains(&again), "{again:?}");
        }
        self.check_the_settlement();
        self.check_that_refusals_change_nothing();
    }

    fn last_decision_seat(&self) -> Seat {
        let decision = views(&self.evening)[0].decision;
        decision.expect("a decision is pending").seat
    }

    fn count(&mut self, case: &'static str, times: usize) {
        if times > 0 {
            *self.tally.entry(case).or_insert(0) += times as u32;
        }
    }

    fn take(&mut self, step: Step) {
        let RandomEvening {
            evening,
            hand_seeds,
            ..
        } = self;
        take_step(evening, step, |evening, _| {
            let hand_seed = hand_seeds.last().unwrap() + 1;
            hand_seeds.push(hand_seed);
            evening.next_live_hand(Seed::recorded(hand_seed))
        });
        self.steps.push(step);
    }

    /// True once in `times`.
    fn once_in(&mut self, times: usize) -> bool {
        self.whim.index(times) == 0
    }

    /// Mostly calls and checks, so that hands reach the later rounds. Raises go to the least,
    /// to the whole stack, to all of it but one chip, or anywhere between. The one chip left
    /// is what makes a later blind short.
    fn pick_an_action(&mut self, choices: &Choices) -> Action {
        let wager = match (&choices.bet, &choices.raise) {
            (Choice::Offered(sizes), _) => Some((true, *sizes)),
            (_, Choice::Offered(sizes)) => Some((false, *sizes)),
            _ => None,
        };
        if let Some((is_bet, sizes)) = wager
            && self.once_in(3)
        {
            let (least, most) = (sizes.least.total, sizes.most.total);
            let to = match self.whim.index(5) {
                0 => least,
                1 => most,
                2 => (most - 1).max(least),
                _ => least + self.whim.index((most - least + 1) as usize) as u32,
            };
            return match is_bet {
                true => Action::Bet { to },
                false => Action::Raise { to },
            };
        }
        if self.once_in(6) {
            Action::Fold
        } else if matches!(choices.check, Choice::Offered(_)) {
            Action::Check
        } else {
            Action::Call
        }
    }

    /// What everyone does between two hands, in a random order.
    fn settle_up(&mut self) {
        let mut seats = SEATS;
        self.whim.shuffle(&mut seats);
        let last_hand = self.hand_seeds.len() as u32 == MOST_HANDS;
        for seat in seats {
            let Some(view) = self.evening.view(seat) else {
                continue;
            };
            let stack = view.members[&seat].stack;
            let choice = match stack {
                _ if last_hand && seat == Seat::A => BetweenHands::Leave,
                0 if self.once_in(3) => BetweenHands::Leave,
                0 => BetweenHands::Rebuy,
                _ if self.once_in(25) => BetweenHands::Leave,
                1..200 if self.once_in(4) => BetweenHands::TopUp,
                _ => continue,
            };
            let submission = choose(&self.evening, seat, choice);
            let members = view.members.len();
            let chips = self.evening.check_between_hands(submission);
            let chips = chips.expect("the choice is legal");
            self.take(Step::BetweenHands(submission));
            match choice {
                BetweenHands::TopUp => self.count("top-ups", 1),
                BetweenHands::Rebuy => self.count("rebuys", 1),
                BetweenHands::Leave => self.count("departures", 1),
            }
            if choice != BetweenHands::Leave {
                self.bought_in += chips;
            } else if !self.evening.is_over() {
                self.taken_away += chips;
            } else if seat == Seat::A {
                self.count("evenings that the human ended", 1);
            } else {
                assert_eq!(members, 2);
                self.count("evenings that ended with one member left", 1);
            }
            if !self.evening.is_over() {
                self.check_the_table();
            }
        }
    }

    /// Checks what everyone can see now. Returns the choices of whoever must decide.
    fn check_the_table(&mut self) -> Option<Choices> {
        let views = views(&self.evening);
        let table = public(&views[0]);
        assert!(views.iter().all(|view| public(view) == table));

        let in_stacks: u32 = table.members.values().map(|member| member.stack).sum();
        let in_the_middle = table.pot.total();
        assert_eq!(
            in_stacks + in_the_middle + self.taken_away,
            self.bought_in,
            "a chip appeared or vanished"
        );
        let in_pots: u32 = table.pots.iter().map(|pot| pot.amount).sum();
        let unmatched = table.unmatched.map_or(0, |excess| excess.amount);
        assert_eq!(in_pots + unmatched, in_the_middle);

        let private_cards = views.iter().flat_map(|view| view.private_cards.unwrap());
        let dealt: Vec<Card> = private_cards.chain(table.board.clone()).collect();
        let distinct: BTreeSet<Card> = dealt.iter().copied().collect();
        assert_eq!(distinct.len(), dealt.len(), "a card was dealt twice");

        let deciding: Vec<&View> = views.iter().filter(|v| v.choices.is_some()).collect();
        let Some(decision) = table.decision else {
            // The hand is over.
            assert!(table.settlement.is_some() && deciding.is_empty());
            assert_eq!(in_the_middle, 0);
            assert!(views.iter().all(|v| v.choices_between_hands.is_some()));
            return None;
        };
        assert!(table.settlement.is_none());
        assert!(views.iter().all(|v| v.choices_between_hands.is_none()));
        let [view] = deciding[..] else {
            panic!("{} members have choices", deciding.len());
        };
        assert_eq!((view.seat, view.moment), (decision.seat, decision.moment));
        let member = &view.members[&view.seat];
        assert!(member.status == Status::In && member.stack > 0);
        assert!(
            Some(decision.moment) > self.last_decision,
            "a decision came twice"
        );
        self.last_decision = Some(decision.moment);
        let choices = view.choices.clone().unwrap();
        let not_reopened = matches!(choices.raise, Choice::Closed(ClosedBy::NotReopened { .. }));
        self.count("decisions", 1);
        self.count("raises closed after acting", not_reopened.into());
        Some(choices)
    }

    /// Submits everything that the rules refuse at this moment.
    fn check_that_refusals_change_nothing(&mut self) {
        let before = readable_now(&self.evening);
        let table = &before.0[0];
        let largest_number = self.bought_in.max(table.moment.position as u32);
        let refused = |refusal: &dyn std::fmt::Debug| {
            let text = format!("{refusal:?}");
            let numbers = text.split(|c: char| !c.is_ascii_digit());
            let numbers = numbers.filter(|digits| !digits.is_empty());
            let small = |digits: &str| digits.parse().is_ok_and(|n: u32| n <= largest_number);
            assert!(numbers.into_iter().all(small), "{text}");
        };

        let actions = illegal_submissions(table, &before.0);
        for submission in &actions {
            let refusal = self.evening.submit(*submission).unwrap_err();
            assert_eq!(self.evening.check(*submission), Err(refusal));
            refused(&refusal);
        }
        let choices = illegal_choices_between_hands(table);
        for submission in &choices {
            let refusal = self.evening.submit_between_hands(*submission).unwrap_err();
            let checked = self.evening.check_between_hands(*submission);
            assert_eq!(checked, Err(refusal));
            refused(&refusal);
        }
        let mut hands = 0;
        let broke = table.members.values().any(|member| member.stack == 0);
        if table.decision.is_some() || broke {
            let hand_seed = Seed::recorded(self.hand_seeds[0]);
            let refusal: NoNextHand = self.evening.next_live_hand(hand_seed).unwrap_err();
            refused(&refusal);
            hands = 1;
        }
        assert_eq!(readable_now(&self.evening), before);
        self.count("refusals", actions.len() + choices.len() + hands);
    }

    /// The hand that has just ended, by "Finish by reconciling all awards and returns with the
    /// total chips committed and the opening/closing stacks".
    fn check_the_settlement(&mut self) {
        let table = views(&self.evening).swap_remove(0);
        let view_at = |position| {
            let moment = Moment {
                position,
                ..table.moment
            };
            self.evening.view_at(table.seat, moment).unwrap()
        };
        let opening = view_at(0);
        // One submission passes several moments, and no chip may be missing at any of them.
        for position in 0..=table.moment.position {
            let view = view_at(position);
            let in_stacks: u32 = view.members.values().map(|member| member.stack).sum();
            let everything = in_stacks + view.pot.total() + self.taken_away;
            assert_eq!(everything, self.bought_in, "at position {position}");
        }
        let settlement = table.settlement.unwrap();

        let mut stacks: BTreeMap<Seat, i64> = opening
            .members
            .iter()
            .map(|(seat, member)| (*seat, member.stack.into()))
            .collect();
        let mut change = |seat: &Seat, chips: i64| *stacks.get_mut(seat).unwrap() += chips;
        for event in &table.history {
            match event {
                Event::BlindPosted { seat, amount, .. } => change(seat, -i64::from(*amount)),
                Event::Acted { seat, cost, .. } => change(seat, -i64::from(cost.to_add)),
                Event::Returned(returned) => change(&returned.seat, returned.amount.into()),
                Event::PotAwarded(awarded) => {
                    let pot = &awarded.pot;
                    let paid_in: u32 = pot.contributions.values().sum();
                    let paid_out: u32 = awarded.awards.iter().map(|award| award.amount).sum();
                    assert_eq!((paid_in, paid_out), (pot.amount, pot.amount));
                    // Only those who paid the whole of this layer can win it.
                    let whole = pot.contributions.values().max();
                    let paid = |seat| pot.contributions.get(seat);
                    assert!(pot.eligible.iter().all(|seat| paid(seat) == whole));
                    for award in &awarded.awards {
                        assert!(award.amount > 0 && pot.eligible.contains(&award.seat));
                        change(&award.seat, award.amount.into());
                    }
                }
                _ => {}
            }
        }
        let closing_stacks = settlement.closing_stacks.iter();
        let closing: BTreeMap<Seat, i64> = closing_stacks.map(|(s, c)| (*s, (*c).into())).collect();
        assert_eq!(closing, stacks);
        self.count_the_cases(&opening, &table.history);
    }

    /// Notes which of the rarer cases this hand was.
    fn count_the_cases(&mut self, opening: &View, history: &[Event]) {
        let members = &opening.members;
        let posted = |wanted: Blind| {
            history.iter().find_map(|event| match event {
                Event::BlindPosted {
                    seat,
                    blind,
                    amount,
                } if *blind == wanted => Some((*seat, *amount)),
                _ => None,
            })
        };
        let awarded: Vec<_> = history
            .iter()
            .filter_map(|event| match event {
                Event::PotAwarded(awarded) => Some(awarded),
                _ => None,
            })
            .collect();
        let has = |case: fn(&Event) -> bool| history.iter().any(case);
        let showdown = has(|event| matches!(event, Event::Showdown { .. }));
        let by_folds = awarded
            .iter()
            .any(|pot| pot.awards[0].reason == AwardReason::EveryoneElseFolded);
        let whole_stack = |(seat, amount): (Seat, u32)| members[&seat].stack == amount;
        let odd_chip = |amount: u32, winners: usize| !amount.is_multiple_of(winners as u32);
        let bet_of_1 = |event: &Event| {
            let bet = Action::Bet { to: 1 };
            matches!(event, Event::Acted { action, .. } if *action == bet)
        };
        // Four members make at most three pots: a fourth level of chips would be one member's
        // alone.
        assert!(awarded.len() <= 3);
        let cases = [
            ("hands", true),
            ("hands with four members", members.len() == 4),
            ("hands with three members", members.len() == 3),
            ("hands with two members", members.len() == 2),
            ("dead buttons", !members.contains_key(&opening.button)),
            ("missing small blinds", posted(Blind::Small).is_none()),
            (
                "small blinds that took the whole stack",
                posted(Blind::Small).is_some_and(whole_stack),
            ),
            (
                "short big blinds",
                posted(Blind::Big).is_some_and(|(_, amount)| amount < 2),
            ),
            ("opening bets of 1", has(bet_of_1)),
            ("showdowns", showdown),
            ("wins by folds", by_folds),
            ("big blinds that went back whole", awarded.is_empty()),
            ("returns", has(|event| matches!(event, Event::Returned(_)))),
            ("hands with two pots", awarded.len() == 2),
            ("hands with three pots", awarded.len() == 3),
            ("split pots", awarded.iter().any(|pot| pot.awards.len() > 1)),
            (
                "pots split three ways or more",
                awarded.iter().any(|pot| pot.awards.len() > 2),
            ),
            (
                "odd chips",
                awarded
                    .iter()
                    .any(|pot| odd_chip(pot.pot.amount, pot.awards.len())),
            ),
        ];
        for (case, happened) in cases {
            self.count(case, happened.into());
        }
    }

    /// The evening is over and nothing more can be done. Chips only pass from member to member,
    /// so the net results total zero once everyone has left with their stack.
    fn check_the_results(&mut self) {
        let hand_seed = Seed::recorded(self.hand_seeds[0]);
        let refused = self.evening.next_live_hand(hand_seed);
        assert_eq!(refused, Err(NoNextHand::EveningOver));
        assert_eq!(views(&self.evening), []);
        let accounts = accounts(&self.evening).map(|account| account.unwrap());
        let total: u32 = accounts.iter().map(Account::total_buy_ins).sum();
        assert_eq!(total, self.bought_in);
        let net: i64 = accounts.iter().map(|account| account.net().unwrap()).sum();
        assert_eq!(net, 0);
        self.count("evenings", 1);
    }

    /// Any member's view of the hand with this number before its blinds.
    fn first_view(&self, hand: u32) -> View {
        let start = Moment { hand, position: 0 };
        let mut views = SEATS
            .iter()
            .filter_map(|seat| self.evening.view_at(*seat, start));
        views.next().expect("the hand was played")
    }

    /// Every chip that anyone has bought.
    pub fn bought_in(&self) -> u32 {
        self.bought_in
    }

    /// The cards of every hand as the test works them out from the seeds.
    pub fn dealt(&self) -> Vec<Dealt> {
        let hands = (1..).zip(&self.hand_seeds);
        let dealt = hands.map(|(hand, hand_seed)| {
            let start = self.first_view(hand);
            let seats: Vec<Seat> = start.members.keys().copied().collect();
            ShuffledDeck::of(*hand_seed).dealt(start.button, &seats)
        });
        dealt.collect()
    }

    /// The same evening from the same seeds. Only the steps that were accepted are repeated.
    fn replayed(&self) -> Evening {
        let mut evening = live_evening(Seat::A, self.evening_seed, self.hand_seeds[0]);
        for step in &self.steps {
            take_step(&mut evening, *step, |evening, hand| {
                evening.next_live_hand(Seed::recorded(self.hand_seeds[hand as usize - 1]))
            });
        }
        evening
    }

    /// The same steps over staged cards: `deals` has those of every hand.
    pub fn staged_with(&self, deals: &[StagedDeal]) -> Evening {
        let button = self.first_view(1).button;
        let table = StagedTable::for_a_new_evening(names(), Seat::A, button);
        let mut evening = Evening::staged(table, deals[0].clone()).expect("a legal table");
        for step in &self.steps {
            take_step(&mut evening, *step, |evening, hand| {
                evening.next_staged_hand(deals[hand as usize - 1].clone())
            });
        }
        evening
    }
}

/// What everyone can see: a view without what only its member knows.
fn public(view: &View) -> View {
    View {
        seat: Seat::A,
        private_cards: None,
        choices: None,
        choices_between_hands: None,
        ..view.clone()
    }
}

fn accounts(evening: &Evening) -> [Option<Account>; 4] {
    SEATS.map(|seat| evening.account(seat))
}

/// Every member's view, which holds the whole history of the hand, and every account.
fn readable_now(evening: &Evening) -> (Vec<View>, [Option<Account>; 4]) {
    (views(evening), accounts(evening))
}

/// Actions that the rules refuse now, whoever sends them.
fn illegal_submissions(table: &View, views: &[View]) -> Vec<Submission> {
    let now = table.moment;
    let submission = |decision, seat, action| Submission {
        decision,
        seat,
        action,
    };
    let Some(decision) = table.decision else {
        return SEATS.map(|seat| submission(now, seat, Action::Fold)).into();
    };
    let seat = decision.seat;
    let others = SEATS.into_iter().filter(|other| *other != seat);
    let mut illegal: Vec<Submission> = others
        .map(|other| submission(now, other, Action::Fold))
        .collect();
    for position in [now.position - 1, now.position + 1] {
        let another = Moment { position, ..now };
        illegal.push(submission(another, seat, Action::Fold));
    }

    let choices = views.iter().find_map(|view| view.choices.as_ref()).unwrap();
    let mut actions = Vec::new();
    if let Choice::Closed(_) = choices.check {
        actions.push(Action::Check);
    }
    if let Choice::Closed(_) = choices.call {
        actions.push(Action::Call);
    }
    // Below the least, above the stack, or any size at all of a closed wager.
    match &choices.bet {
        Choice::Offered(sizes) => actions.extend([
            Action::Bet {
                to: sizes.least.total - 1,
            },
            Action::Bet {
                to: sizes.most.total + 1,
            },
        ]),
        Choice::Closed(_) => actions.push(Action::Bet { to: 2 }),
    }
    match &choices.raise {
        Choice::Offered(sizes) => actions.extend([
            Action::Raise {
                to: sizes.least.total - 1,
            },
            Action::Raise {
                to: sizes.most.total + 1,
            },
        ]),
        Choice::Closed(_) => actions.push(Action::Raise {
            to: table.target + 2,
        }),
    }
    illegal.extend(
        actions
            .into_iter()
            .map(|action| submission(now, seat, action)),
    );
    illegal
}

/// Choices between hands that the rules refuse now.
fn illegal_choices_between_hands(table: &View) -> Vec<SubmissionBetweenHands> {
    use BetweenHands::{Leave, Rebuy, TopUp};
    let hand = table.moment.hand;
    let submission = |after_hand, seat, choice| SubmissionBetweenHands {
        after_hand,
        seat,
        choice,
    };
    let mut illegal = Vec::new();
    for seat in SEATS {
        illegal.extend([hand - 1, hand + 1].map(|another| submission(another, seat, Leave)));
        let closed = match table.members.get(&seat) {
            _ if table.decision.is_some() => vec![TopUp, Rebuy, Leave],
            None => vec![TopUp, Rebuy, Leave],
            Some(member) => match member.stack {
                0 => vec![TopUp],
                1..200 => vec![Rebuy],
                _ => vec![TopUp, Rebuy],
            },
        };
        illegal.extend(
            closed
                .into_iter()
                .map(|choice| submission(hand, seat, choice)),
        );
    }
    illegal
}

/// Plays these evenings and says how often each case came up.
///
/// Each one is then played again from its seeds and its accepted steps. Everything that anyone
/// can read is the same, so none of the refused submissions left a trace anywhere.
fn play_evenings(numbers: std::ops::Range<u64>) -> Tally {
    let mut tally = Tally::new();
    for number in numbers {
        let played = RandomEvening::play(number);
        let replayed = played.replayed();
        assert_eq!(accounts(&replayed), accounts(&played.evening));
        let expected = everything_readable(&played.evening);
        assert_eq!(everything_readable(&replayed), expected);
        for (case, times) in played.tally {
            *tally.entry(case).or_insert(0) += times;
        }
    }
    println!("{tally:#?}");
    tally
}

/// The invariants come from the rules: "Finish by reconciling all awards and returns with the
/// total chips committed and the opening/closing stacks", "Only a legal commitment at the
/// current decision changes chips, turn and the action record", and "Reject illegal, duplicate,
/// stale and out-of-turn submissions without affecting the current decision".
#[test]
fn whole_evenings_of_random_legal_play_lose_no_chip_and_double_no_decision() {
    let tally = play_evenings(0..80);
    let rare = [
        "dead buttons",
        "evenings that ended with one member left",
        "evenings that the human ended",
        "hands with three pots",
        "hands with two members",
        "missing small blinds",
        "odd chips",
        "opening bets of 1",
        "raises closed after acting",
        "short big blinds",
        "small blinds that took the whole stack",
    ];
    let missed: Vec<_> = rare.iter().filter(|c| !tally.contains_key(*c)).collect();
    assert!(missed.is_empty(), "never came up: {missed:?}");
}

/// Run it by hand after a change to betting, pots or the deal, with
/// `cargo test --release --test game larger_sweep -- --ignored --nocapture`.
#[test]
#[ignore = "takes about six minutes in a release build"]
fn a_larger_sweep_of_random_evenings() {
    play_evenings(1_000..101_000);
}
