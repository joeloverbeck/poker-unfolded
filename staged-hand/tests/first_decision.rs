//! The staged hand up to the flop, played as the owner plays it from seat A. Every expected
//! number cites a section of the answer key, `docs/rules/worked-answers.md`, or is labelled
//! "author-derived" with the rule of `docs/rules/house-rules.md` it follows from.

use poker_unfolded::{
    Action, BettingRound, Blind, Card, Choice, ClosedBy, Cost, Event, Rank, Refusal, Return, Seat,
    Status, Suit, View,
};
use staged_hand::{Next, StagedHand, Stopped, Why};

/// Continues to A's decision, and gives every event passed on the way.
fn to_your_decision(hand: &mut StagedHand) -> Vec<Event> {
    let mut passed = Vec::new();
    while hand.next() == Next::Continue {
        hand.go_on();
        passed.push(hand.view().history.last().expect("an event").clone());
    }
    assert_eq!(hand.next(), Next::YourDecision);
    passed
}

fn at_your_decision() -> StagedHand {
    let mut hand = StagedHand::start();
    to_your_decision(&mut hand);
    hand
}

/// Submits `action` for the decision on show.
fn submit(hand: &mut StagedHand, action: Action) -> Result<Cost, Refusal> {
    let decision = hand.view().decision.expect("a decision is on show").moment;
    hand.submit(decision, action)
}

fn cost(already_in: u32, to_add: u32, total: u32, left: u32) -> Cost {
    Cost {
        already_in,
        to_add,
        total,
        left,
    }
}

fn stacks(view: &View) -> [u32; 4] {
    [Seat::A, Seat::B, Seat::C, Seat::D].map(|seat| view.members[&seat].stack)
}

fn acted(view: &View) -> Vec<(Seat, Action)> {
    let events = view.history.iter();
    events
        .filter_map(|event| match event {
            Event::Acted { seat, action, .. } => Some((*seat, *action)),
            _ => None,
        })
        .collect()
}

const FLOP: [Card; 3] = [
    Card {
        rank: Rank::Ace,
        suit: Suit::Hearts,
    },
    Card {
        rank: Rank::Jack,
        suit: Suit::Spades,
    },
    Card {
        rank: Rank::Six,
        suit: Suit::Clubs,
    },
];

/// Key, "Complete diagnostic deal": "Opening stacks 200, 32, 100, 200. D has the button".
/// `house-rules.md`: "Post blinds before exposing private cards."
#[test]
fn starts_before_the_blinds_and_deals_after_both() {
    let mut hand = StagedHand::start();
    assert_eq!(stacks(hand.view()), [200, 32, 100, 200]);
    assert_eq!(hand.view().button, Seat::D);
    assert_eq!(hand.view().pot.total(), 0);
    assert_eq!(hand.view().private_cards, None);

    hand.go_on();
    let small = Event::BlindPosted {
        seat: Seat::A,
        blind: Blind::Small,
        amount: 1,
    };
    assert_eq!(hand.view().history, [small]);
    assert_eq!(hand.view().private_cards, None);

    hand.go_on();
    assert_eq!(stacks(hand.view()), [199, 30, 100, 200]);
    let own = hand.view().private_cards.expect("the cards are dealt");
    assert_eq!(own.map(|card| card.rank), [Rank::Ace, Rank::Nine]);
    assert_eq!(own.map(|card| card.suit), [Suit::Clubs, Suit::Diamonds]);
    assert_eq!(hand.view().decision.map(|it| it.seat), Some(Seat::C));
}

/// Key, "Turn order and amounts": C and D call 2 each, and then A has 1 in and "can fold, call
/// for 1 more (total 2, 198 left) or raise to 4–200 (add 3–199)".
#[test]
fn calla_and_dorn_call_and_the_decision_is_yours() {
    let mut hand = StagedHand::start();
    let passed = to_your_decision(&mut hand);
    assert_eq!(passed.len(), 4, "two blinds and two calls, one at a time");

    let view = hand.view();
    let called = [(Seat::C, Action::Call), (Seat::D, Action::Call)];
    assert_eq!(acted(view), called);
    assert_eq!(stacks(view), [199, 30, 98, 198]);
    assert_eq!(view.pot.total(), 7);
    let choices = view.choices.as_ref().expect("the choices are A's");
    assert_eq!(choices.fold, cost(1, 0, 1, 199));
    let Choice::Offered(call) = &choices.call else {
        panic!("a call is offered: {:?}", choices.call);
    };
    assert_eq!(call.cost, cost(1, 1, 2, 198));
    let Choice::Offered(raise) = &choices.raise else {
        panic!("a raise is offered: {:?}", choices.raise);
    };
    assert_eq!(raise.least, cost(1, 3, 4, 196));
    assert_eq!(raise.most, cost(1, 199, 200, 0));
    let to_match = ClosedBy::TargetToMatch {
        target: 2,
        already_in: 1,
    };
    assert_eq!(choices.check, Choice::Closed(to_match));
}

#[test]
fn continuing_never_answers_for_you() {
    let mut hand = at_your_decision();
    let waiting = hand.view().clone();
    for _ in 0..3 {
        hand.go_on();
    }
    assert_eq!(*hand.view(), waiting);
    assert_eq!(hand.next(), Next::YourDecision);
}

/// Key, "Turn order and amounts": A's call adds 1, B checks, and the pot is 8 with 198, 30, 98
/// and 198 left. The flop's three cards come together.
#[test]
fn your_call_lets_bram_check_and_brings_the_flop() {
    let mut hand = at_your_decision();
    assert_eq!(submit(&mut hand, Action::Call), Ok(cost(1, 1, 2, 198)));
    assert_eq!(acted(hand.view()).last(), Some(&(Seat::A, Action::Call)));
    assert_eq!(hand.view().decision.map(|it| it.seat), Some(Seat::B));

    hand.go_on();
    assert_eq!(acted(hand.view()).last(), Some(&(Seat::B, Action::Check)));
    assert!(hand.view().board.is_empty(), "Bram's check has its moment");

    hand.go_on();
    assert_eq!(hand.view().board, FLOP);
    assert_eq!(hand.view().round, BettingRound::Flop);
    assert_eq!(hand.view().pot.total(), 8);
    assert_eq!(stacks(hand.view()), [198, 30, 98, 198]);
    assert_eq!(hand.next(), Next::YourDecision);
}

/// Author-derived. Raising to 10 adds 9 to the 1 already in. Bram and Calla call 8 more, and
/// Dorn folds, so 32 chips are in: 10 from each of three and Dorn's 2.
#[test]
fn your_raise_changes_what_the_others_do() {
    let mut hand = at_your_decision();
    let raise = Action::Raise { to: 10 };
    assert_eq!(submit(&mut hand, raise), Ok(cost(1, 9, 10, 190)));
    to_your_decision(&mut hand);

    let view = hand.view();
    let after = [
        (Seat::A, raise),
        (Seat::B, Action::Call),
        (Seat::C, Action::Call),
        (Seat::D, Action::Fold),
    ];
    assert_eq!(acted(view)[2..], after);
    assert_eq!(view.pot.total(), 32);
    assert_eq!(stacks(view), [190, 22, 90, 198]);
    assert_eq!(view.board, FLOP);
}

/// `house-rules.md`: a fold "gives up eligibility for every pot and all later decisions on that
/// hand", and "Each member sees their own private cards, even when recalling a folded hand."
#[test]
fn your_fold_leaves_the_hand_to_the_others() {
    let mut hand = at_your_decision();
    let own = hand.view().private_cards;
    assert_eq!(submit(&mut hand, Action::Fold), Ok(cost(1, 0, 1, 199)));
    hand.go_on();
    hand.go_on();

    let view = hand.view();
    assert_eq!(view.members[&Seat::A].status, Status::Folded);
    assert_eq!(view.private_cards, own);
    assert_eq!(acted(view).last(), Some(&(Seat::B, Action::Check)));
    assert_eq!(view.board, FLOP);
    // Author-derived: 1 from A and 2 from each of the others.
    assert_eq!(view.pot.total(), 7);
}

/// Every raise that the rules offer at the first decision has a legal answer from each member
/// who must give one: the hand reaches the flop, or its end. All 532 chips stay in the hand.
#[test]
fn every_raise_before_the_flop_is_answered() {
    for to in 4..=200 {
        let mut hand = at_your_decision();
        submit(&mut hand, Action::Raise { to }).expect("the key offers 4 to 200");
        while hand.view().board.is_empty() && hand.next() == Next::Continue {
            hand.go_on();
        }
        assert!(
            !matches!(hand.next(), Next::Stopped(_)),
            "raising to {to}: {:?}",
            hand.next()
        );
        assert_eq!(hand.view().board, FLOP, "raising to {to}");
        let view = hand.view();
        let chips: u32 = stacks(view).iter().sum::<u32>() + view.pot.total();
        assert_eq!(chips, 532, "raising to {to}");
    }
}

/// Author-derived from `house-rules.md`, "adding all remaining chips": Bram has 32 in all, so
/// calling a raise to 200 puts him all-in. The 168 that nobody can match go back to A.
#[test]
fn a_raise_for_every_chip_runs_the_hand_to_its_end() {
    let mut hand = at_your_decision();
    submit(&mut hand, Action::Raise { to: 200 }).expect("the key offers 200");
    let mut passed = Vec::new();
    while hand.next() == Next::Continue {
        hand.go_on();
        passed.push(hand.view().history.last().expect("an event").clone());
    }
    assert_eq!(hand.next(), Next::HandOver);
    let returned = Return {
        seat: Seat::A,
        amount: 168,
    };
    assert!(passed.contains(&Event::Returned(returned)), "{passed:?}");
    assert!(hand.view().settlement.is_some());
    assert_eq!(stacks(hand.view()).iter().sum::<u32>(), 532);
}

/// `house-rules.md`, "House action boundary": illegal, duplicate and stale submissions are
/// rejected "without affecting the current decision".
#[test]
fn a_refused_action_changes_nothing() {
    let mut hand = at_your_decision();
    let waiting = hand.view().clone();
    let decision = waiting.decision.expect("A's decision").moment;
    let refusals = [
        (Action::Raise { to: 3 }, Refusal::BelowTheLeast { least: 4 }),
        (
            Action::Raise { to: 201 },
            Refusal::AboveTheStack { most: 200 },
        ),
    ];
    for (action, refusal) in refusals {
        assert_eq!(hand.check(decision, action), Err(refusal));
        assert_eq!(hand.submit(decision, action), Err(refusal));
    }
    assert_eq!(*hand.view(), waiting);

    hand.submit(decision, Action::Call).expect("a legal call");
    let called = hand.view().clone();
    assert_eq!(
        hand.submit(decision, Action::Call),
        Err(Refusal::NotThePendingDecision)
    );
    assert_eq!(*hand.view(), called);
}

/// Previewing goes through the game's check and commits nothing.
#[test]
fn a_preview_costs_what_the_raise_costs_and_moves_no_chip() {
    let mut hand = at_your_decision();
    let waiting = hand.view().clone();
    let decision = waiting.decision.expect("A's decision").moment;
    let raise = Action::Raise { to: 50 };
    // Author-derived from the rule: total 50 less the 1 already in is 49 to add, 150 left.
    assert_eq!(hand.check(decision, raise), Ok(cost(1, 49, 50, 150)));
    assert_eq!(*hand.view(), waiting);
    assert_eq!(hand.submit(decision, raise), Ok(cost(1, 49, 50, 150)));
}

/// Nothing is prepared for the stand-ins after the flop yet. Play stops at the decision, and
/// nobody is folded or checked for the lack of an answer.
#[test]
fn a_missing_response_stops_play_at_the_pending_decision() {
    let mut hand = at_your_decision();
    submit(&mut hand, Action::Fold).expect("a fold is always legal");
    while hand.next() == Next::Continue {
        hand.go_on();
    }
    let stopped = Stopped {
        seat: Seat::B,
        why: Why::NoResponse,
    };
    assert_eq!(hand.next(), Next::Stopped(stopped));
    let waiting = hand.view().clone();
    assert_eq!(waiting.decision.map(|it| it.seat), Some(Seat::B));
    hand.go_on();
    assert_eq!(*hand.view(), waiting);
}

/// The game judges a prepared response just as it judges the owner's own action.
#[test]
fn an_illegal_response_stops_play_at_the_pending_decision() {
    let mut hand = StagedHand::with_responses(|_| Some(Action::Check));
    while hand.next() == Next::Continue {
        hand.go_on();
    }
    // Key, "Turn order and amounts": "Before C calls preflop, C has 0 committed, owes 2".
    let refusal = Refusal::ClosedAction(ClosedBy::TargetToMatch {
        target: 2,
        already_in: 0,
    });
    let stopped = Stopped {
        seat: Seat::C,
        why: Why::Refused(Action::Check, refusal),
    };
    assert_eq!(hand.next(), Next::Stopped(stopped));
    assert_eq!(acted(hand.view()), []);
    assert_eq!(stacks(hand.view()), [199, 30, 100, 200]);
}

/// The names belong to the seats that the chosen table gives them: Bram on the owner's left,
/// Calla across and Dorn on the right, clockwise.
#[test]
fn bram_calla_and_dorn_sit_clockwise_from_you() {
    let hand = StagedHand::start();
    let names = hand.view().members.values().map(|it| it.name.as_str());
    assert_eq!(names.collect::<Vec<_>>()[1..], ["Bram", "Calla", "Dorn"]);
}
