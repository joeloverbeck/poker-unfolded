use poker_unfolded::{Action, Card, Cost, Event, Rank, Refusal, Seat, Suit, View};
use staged_hand::{Next, StagedHand};

/// Continues to A's next decision, and gives every event passed on the way.
pub fn to_your_decision(hand: &mut StagedHand) -> Vec<Event> {
    let passed = go_on(hand);
    assert_eq!(hand.next(), Next::YourDecision);
    passed
}

/// Continues for as long as there is something to continue to, and gives every event passed.
pub fn go_on(hand: &mut StagedHand) -> Vec<Event> {
    let mut passed = Vec::new();
    while hand.next() == Next::Continue {
        let events = hand.view().history.len();
        hand.go_on();
        if hand.view().history.len() > events {
            assert_eq!(hand.view().history.len(), events + 1, "one event at a time");
            passed.push(last(hand).clone());
        }
    }
    passed
}

/// The latest event on show.
pub fn last(hand: &StagedHand) -> &Event {
    hand.view().history.last().expect("an event")
}

pub fn at_your_decision() -> StagedHand {
    let mut hand = StagedHand::start();
    to_your_decision(&mut hand);
    hand
}

/// Submits `action` for the decision on show.
pub fn submit(hand: &mut StagedHand, action: Action) -> Result<Cost, Refusal> {
    let decision = hand.view().decision.expect("a decision is on show").moment;
    hand.submit(decision, action)
}

/// The hand at A's next decision after each of these actions of A.
pub fn after(actions: &[Action]) -> StagedHand {
    let mut hand = at_your_decision();
    for action in actions {
        let placed = submit(&mut hand, *action);
        placed.unwrap_or_else(|refusal| panic!("{action:?} of {actions:?}: {refusal:?}"));
        go_on(&mut hand);
    }
    hand
}

pub fn cost(already_in: u32, to_add: u32, total: u32, left: u32) -> Cost {
    Cost {
        already_in,
        to_add,
        total,
        left,
    }
}

pub fn stacks(view: &View) -> [u32; 4] {
    [Seat::A, Seat::B, Seat::C, Seat::D].map(|seat| view.members[&seat].stack)
}

pub fn acted(view: &View) -> Vec<(Seat, Action)> {
    let events = view.history.iter();
    events
        .filter_map(|event| match event {
            Event::Acted { seat, action, .. } => Some((*seat, *action)),
            _ => None,
        })
        .collect()
}

pub const fn card(rank: Rank, suit: Suit) -> Card {
    Card { rank, suit }
}

/// Key, "Complete diagnostic deal": "The board in order is A♥ J♠ 6♣ | K♦ | 6♠."
pub const BOARD: [Card; 5] = [
    card(Rank::Ace, Suit::Hearts),
    card(Rank::Jack, Suit::Spades),
    card(Rank::Six, Suit::Clubs),
    card(Rank::King, Suit::Diamonds),
    card(Rank::Six, Suit::Spades),
];

pub const FLOP: [Card; 3] = [BOARD[0], BOARD[1], BOARD[2]];
