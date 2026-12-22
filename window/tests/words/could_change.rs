//! What the board could still do for A's cards, one example at a time: the next cards, and every
//! holding that already beats A's cards.

use poker_unfolded::{Action, Evening, Help};
use poker_window::words;

use super::support::{plain, play, table_of, view_with_a_board_of};

const DEAL: [&str; 4] = ["A♣ 9♦", "6♥ 5♥", "A♦ 8♣", "7♣ 2♠"];
const BOARD: &str = "A♥ J♠ 6♣ K♦ 6♠";
const TO_THE_FLOP: [Action; 4] = [Action::Call, Action::Call, Action::Call, Action::Check];
const TO_88: [Action; 4] = [
    Action::Bet { to: 20 },
    Action::Raise { to: 30 },
    Action::Call,
    Action::Fold,
];

/// The key's line up to A's decision at 88, and then A's action there.
fn at_88_then(action: Action) -> Evening {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &TO_88);
    play(&mut evening, &[action]);
    evening
}

/// Every example that Help offers while the board has this many cards.
fn examples(evening: &Evening, cards: usize) -> Vec<String> {
    let help = Help::of(&view_with_a_board_of(evening, cards));
    let examples = words::could_change(&help).expect("a card is still to come");
    examples.iter().map(|it| plain(it)).collect()
}

/// Fails unless one of the examples has every one of `facts`.
fn one_says(examples: &[String], facts: &[&str]) {
    let found = examples
        .iter()
        .any(|example| facts.iter().all(|fact| example.contains(fact)));
    assert!(found, "no example says {facts:?}: {examples:#?}");
}

/// Key, "The hand as each member can see it": on the flop "An unseen ace with queen could beat
/// it", and "On the turn K♦ replaces 6♣; Q and T in a rival's hand could now make a straight".
/// play.md, the K♦ row: "Someone holding queen and ten could already have a straight." Spec #36:
/// "Keep other examples and current threats available in Help at reading speed."
#[test]
fn every_holding_that_beats_your_cards_now_is_an_example() {
    let evening = at_88_then(Action::Call);
    let flop = examples(&evening, 3);
    one_says(
        &flop,
        &["a rival holding", "an ace and a queen", "beat you now"],
    );
    let turn = examples(&evening, 4);
    one_says(&turn, &["straight", "a queen and a ten", "beat you now"]);
    // The pair of aces with the queen beside it beats A's on the turn too.
    one_says(&turn, &["an ace and a queen", "beat you now"]);
}

/// Key, "If A folds instead", "Turn before disclosure": "A rival with Q and T could make a
/// straight, but no holding has been established. A remains folded."
#[test]
fn after_a_fold_help_still_names_the_holdings_that_beat_your_cards() {
    let turn = examples(&at_88_then(Action::Fold), 4);
    assert!(turn[0].contains("You have folded"), "{turn:#?}");
    one_says(&turn, &["straight", "a queen and a ten"]);
}
