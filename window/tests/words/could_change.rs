//! What the board could still do for A's cards, one example at a time: the next cards, and every
//! holding that already beats A's cards.

use poker_unfolded::{Action, Evening, Help, Seat};
use poker_window::words;

use super::support::{plain, play, seated, table_of, view_of, view_with_a_board_of};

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
    let examples = words::could_change(&help).expect("Help has examples to offer");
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

/// Fails unless the examples have the key's two: "A six in a rival's hand gives at least three
/// sixes", and the straight of "Q and T in a rival's hand", which the turn's king made and the
/// river leaves there. Both beat A's two pair by the order of hands.
fn a_six_and_the_straight_beat(river: &[String], yours: &str) {
    let river: Vec<String> = river.iter().map(|it| it.to_lowercase()).collect();
    let now = format!("would beat {yours} now");
    one_says(&river, &["three sixes", "holding a six", &now]);
    one_says(&river, &["straight", "a queen and a ten", &now]);
}

/// Key, "The hand as each member can see it": "A six in a rival's hand gives at least three
/// sixes. The river is final." `house-rules.md`, "Cards and explanations": "compare on this
/// board with possible rival holdings". A checks the turn, so the river is A's to decide.
#[test]
fn at_your_river_decision_help_names_the_holdings_that_beat_your_hand() {
    let mut evening = at_88_then(Action::Call);
    play(&mut evening, &[Action::Check, Action::Check]);
    let decision = view_of(&evening).decision.expect("a decision is pending");
    assert_eq!(decision.seat, Seat::A);
    a_six_and_the_straight_beat(&examples(&evening, 5), "you");
}

/// The same six and straight, where no decision is left to A before the cards are shown: after
/// the turn's bet of 80, which Calla calls all-in, and after the fold at 88. Key, "River before
/// disclosure": "the board is complete and the award is still unknown. A remains folded."
#[test]
fn on_the_river_help_names_them_until_the_cards_are_shown() {
    let mut bet_80 = at_88_then(Action::Call);
    play(&mut bet_80, &[Action::Bet { to: 80 }, Action::Call]);
    a_six_and_the_straight_beat(&examples(&bet_80, 5), "you");
    let folded = at_88_then(Action::Fold);
    a_six_and_the_straight_beat(&examples(&folded, 5), "your cards");
}

/// The river's examples at the three moments: A's decision, after the bet of 80, and after the
/// fold at 88.
fn on_the_river(own: [&str; 4]) -> [Vec<String>; 3] {
    let after = |actions: &[Action]| {
        let mut evening = table_of([200, 32, 100, 200], own, BOARD);
        play(&mut evening, &TO_THE_FLOP);
        play(&mut evening, &TO_88);
        play(&mut evening, actions);
        examples(&evening, 5)
    };
    [
        after(&[Action::Call, Action::Check, Action::Check]),
        after(&[Action::Call, Action::Bet { to: 80 }, Action::Call]),
        after(&[Action::Fold]),
    ]
}

/// `house-rules.md`, "Cards and explanations": "Once the river arrives, stop proposing future
/// draws." Each example is of what a rival could hold now, and of nothing else.
#[test]
fn no_river_example_speaks_of_a_card_to_come() {
    for examples in on_the_river(DEAL) {
        for example in examples {
            assert!(example.contains("a rival holding"), "{example}");
            assert!(example.contains("now"), "{example}");
            for of_a_draw in ["give", "make your", "to come", "next", "turn"] {
                assert!(!example.contains(of_a_draw), "{of_a_draw:?}: {example}");
            }
        }
    }
}

/// `house-rules.md`, "House information boundary": "Concealed cards of other members" cannot
/// affect Help. The two other deals are the key's: "With B's alternate Q♥ 5♥" and "With D's
/// alternate Q♣ T♣", who then holds one of the hands that Help names.
#[test]
fn the_rivers_examples_do_not_tell_what_a_rival_holds() {
    let [a, b, c, d] = DEAL;
    let worked = on_the_river(DEAL);
    assert_eq!(on_the_river([a, "Q♥ 5♥", c, d]), worked);
    assert_eq!(on_the_river([a, b, c, "Q♣ T♣"]), worked);
}

/// Fails if Help offers any example now.
#[track_caller]
fn silent(evening: &Evening) {
    let help = Help::of(&view_of(evening));
    assert_eq!(words::could_change(&help), None);
}

/// Key, "If A folds instead": "After disclosure A's current help can explain B's win", so what
/// a rival could hold is no longer open.
#[test]
fn once_the_cards_are_shown_no_holding_is_named() {
    let mut bet_80 = at_88_then(Action::Call);
    play(&mut bet_80, &[Action::Bet { to: 80 }, Action::Call]);
    silent(&bet_80);
    silent(&at_88_then(Action::Fold));
}

/// #47: the part is gone "when everyone else has folded". No rival is left in the hand to hold
/// anything against A.
#[test]
fn once_everyone_else_has_folded_on_the_river_no_holding_is_named() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Check; 8]);
    assert_eq!(view_of(&evening).board.len(), 5);
    play(&mut evening, &[Action::Bet { to: 20 }]);
    play(&mut evening, &[Action::Fold; 3]);
    silent(&evening);
}

/// Folds that end the hand on the flop leave no card to come either, but #47 gives the holdings
/// alone on the river only. Here A has folded too, so Calla wins without showing, and the cards
/// that could beat A's stay concealed.
#[test]
fn a_hand_that_ends_on_the_flop_leaves_nothing_to_say() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Check, Action::Check]);
    play(&mut evening, &[Action::Bet { to: 20 }]);
    play(&mut evening, &[Action::Fold; 3]);
    let view = view_of(&evening);
    assert_eq!((view.board.len(), view.decision), (3, None));
    silent(&evening);
}

/// Author-derived from "High-hand order": "ace-high is royal flush", the strongest hand there
/// is, and here it is the board's, so nobody can hold better. The deal is the key's, "Board
/// alone and odd split". Help stays silent, as #47 asks: "When nothing beats your hand, Help
/// stays silent".
#[test]
fn no_holding_is_said_to_beat_a_royal_flush_on_the_board() {
    let members = [
        (Seat::A, 20, "2♥ 3♦"),
        (Seat::B, 20, "4♥ 5♣"),
        (Seat::C, 20, "6♦ 7♥"),
    ];
    let mut evening = seated(Seat::C, &members, "A♠ K♠ Q♠ J♠ T♠");
    play(
        &mut evening,
        &[Action::Raise { to: 5 }, Action::Call, Action::Call],
    );
    play(&mut evening, &[Action::Check, Action::Check, Action::Fold]);
    play(&mut evening, &[Action::Check, Action::Check]);
    let view = view_of(&evening);
    assert_eq!(view.board.len(), 5);
    assert!(view.decision.is_some(), "the cards are not shown yet");
    silent(&evening);
}

/// Key, "If A folds instead", "Turn before disclosure": "A rival with Q and T could make a
/// straight, but no holding has been established. A remains folded."
#[test]
fn after_a_fold_help_still_names_the_holdings_that_beat_your_cards() {
    let turn = examples(&at_88_then(Action::Fold), 4);
    assert!(turn[0].contains("You have folded"), "{turn:#?}");
    one_says(&turn, &["straight", "a queen and a ten"]);
}
