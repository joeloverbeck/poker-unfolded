//! Live evenings, and the deck of a live hand as a test works it out for itself.
//!
//! Where each card of the deck goes is worked out by hand from "The button and deal" in the
//! rules. Which card lies there has only one possible source, the shared generator, so
//! [`ShuffledDeck`] uses the pinned package directly. It never asks the game.

use poker_unfolded::{Action, Card, Evening, Seat, Seed};
use unfolded_random::SeededRandom;

use crate::support::{SEATS, act, cards, deciding, view};

/// One of many seeds, each far above every number of chips, so that the detector can tell a
/// seed from a stack.
pub fn seed(place: u64) -> u64 {
    7_000_000_000_000_000_000 + place
}

/// The four members, clockwise from seat A.
pub fn names() -> [String; 4] {
    SEATS.map(|seat| format!("Member {seat:?}"))
}

/// An evening with its first hand dealt from `hand_seed`.
pub fn live_evening(human: Seat, evening_seed: u64, hand_seed: u64) -> Evening {
    let [evening_seed, hand_seed] = [evening_seed, hand_seed].map(Seed::recorded);
    Evening::live(names(), human, evening_seed, hand_seed)
}

/// Starts the next hand, dealt from `hand_seed`, for everyone still at the table.
pub fn next_live_hand(evening: &mut Evening, hand_seed: u64) {
    evening
        .next_live_hand(Seed::recorded(hand_seed))
        .expect("nothing keeps the next hand from starting");
}

/// The seat that this seed gives the first button: a fair pick from the four, clockwise from
/// seat A.
pub fn button_from(evening_seed: u64) -> Seat {
    SEATS[SeededRandom::new(evening_seed).index(4)]
}

/// A seed that gives the first button to `button`.
pub fn evening_seed_for(button: Seat) -> u64 {
    let mut seeds = (0..).map(seed);
    let found = seeds.find(|seed| button_from(*seed) == button);
    found.expect("every seat is picked by some seed")
}

/// Everyone checks or calls to the showdown.
pub fn call_down(evening: &mut Evening) {
    while let Some(seat) = deciding(evening) {
        let view = view(evening, seat);
        let owes = view.members[&seat].commitment < view.target;
        let action = if owes { Action::Call } else { Action::Check };
        act(evening, seat, action);
    }
}

/// The whole deck of one live hand, from the top.
pub struct ShuffledDeck {
    pub cards: Vec<Card>,
}

impl ShuffledDeck {
    /// [`Seed`] says in which order the cards lie before the shuffle: from the aces down to
    /// the twos, and of each rank clubs, diamonds, hearts and spades.
    pub fn of(hand_seed: u64) -> Self {
        let ranks = "AKQJT98765432".chars();
        let suits = |rank| "♣♦♥♠".chars().map(move |suit| format!("{rank}{suit}"));
        let mut deck: Vec<Card> = ranks
            .flat_map(suits)
            .map(|name| cards::<1>(&name)[0])
            .collect();
        SeededRandom::new(hand_seed).shuffle(&mut deck);
        ShuffledDeck { cards: deck }
    }

    /// The cards at these places, counted from 1 at the top.
    pub fn at<const N: usize>(&self, places: [usize; N]) -> [Card; N] {
        places.map(|place| self.cards[place - 1])
    }
}
