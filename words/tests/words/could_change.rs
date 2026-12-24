//! What the board could still do for A's cards, one example at a time: the next cards, and every
//! holding that already beats A's cards.

use poker_unfolded::{Action, Evening, Help, Seat};
use poker_words as words;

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

/// From A's decision at 88 to the river, where A decides again: A calls and checks the turn, and
/// so does Calla.
const TO_THE_RIVER_DECISION: [Action; 3] = [Action::Call, Action::Check, Action::Check];
/// The same, but A bets 80 on the turn and Calla calls all-in. Nobody can bet any more.
const TO_THE_RIVER_BY_80: [Action; 3] = [Action::Call, Action::Bet { to: 80 }, Action::Call];

/// The key's line up to A's decision at 88 with these private cards, and then these actions.
fn at_88_then(own: [&str; 4], actions: &[Action]) -> Evening {
    let mut evening = table_of([200, 32, 100, 200], own, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &TO_88);
    play(&mut evening, actions);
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
    let evening = at_88_then(DEAL, &[Action::Call]);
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

/// Each made hand that beats A's two pair, aces and sixes with a king, on the river's board, and
/// the holding that makes it, the strongest first. Two are the key's: "A six in a rival's hand
/// gives at least three sixes", and "Q and T in a rival's hand could now make a straight", which
/// the river leaves there. The rest is author-derived from "High-hand order".
const BEATS_ACES_AND_SIXES: [(&str, &str); 11] = [
    ("four sixes", "two sixes"),
    ("full house, aces and sixes", "two aces"),
    ("full house, kings and sixes", "two kings"),
    ("full house, jacks and sixes", "two jacks"),
    ("full house, sixes and aces", "an ace and a six"),
    ("full house, sixes and kings", "a king and a six"),
    ("full house, sixes and jacks", "a jack and a six"),
    ("ace-high straight", "a queen and a ten"),
    ("three sixes", "a six"),
    ("two pair, aces and kings", "an ace and a king"),
    ("two pair, aces and jacks", "an ace and a jack"),
];

/// Fails unless the examples are those holdings in that order, each said to beat `yours` now.
#[track_caller]
fn all_eleven_beat(river: &[String], yours: &str) {
    assert_eq!(river.len(), BEATS_ACES_AND_SIXES.len(), "{river:#?}");
    for (example, (made, holding)) in river.iter().zip(BEATS_ACES_AND_SIXES) {
        let holding = format!("holding {holding} would beat {yours} now");
        let example = example.to_lowercase();
        assert!(example.contains(made), "{made:?} is missing: {example}");
        assert!(
            example.contains(&holding),
            "{holding:?} is missing: {example}"
        );
    }
}

/// Key, "The hand as each member can see it": "The river is final." `house-rules.md`, "Cards and
/// explanations": "compare on this board with possible rival holdings".
#[test]
fn at_your_river_decision_help_names_the_holdings_that_beat_your_hand() {
    let evening = at_88_then(DEAL, &TO_THE_RIVER_DECISION);
    let decision = view_of(&evening).decision.expect("a decision is pending");
    assert_eq!(decision.seat, Seat::A);
    all_eleven_beat(&examples(&evening, 5), "you");
}

/// The same holdings, where no decision is left to A before the cards are shown. Key, "River
/// before disclosure": "the board is complete and the award is still unknown. A remains folded."
#[test]
fn on_the_river_help_names_them_until_the_cards_are_shown() {
    let bet_80 = at_88_then(DEAL, &TO_THE_RIVER_BY_80);
    all_eleven_beat(&examples(&bet_80, 5), "you");
    let folded = at_88_then(DEAL, &[Action::Fold]);
    all_eleven_beat(&examples(&folded, 5), "your cards");
}

/// Author-derived from `house-rules.md`, "Cards and explanations": "Once the river arrives, stop
/// proposing future draws", so the heading speaks of change on the flop and the turn alone.
#[test]
fn the_heading_speaks_of_change_only_while_a_card_is_to_come() {
    let lines: [&[Action]; 3] = [&TO_THE_RIVER_DECISION, &TO_THE_RIVER_BY_80, &[Action::Fold]];
    for line in lines {
        let evening = at_88_then(DEAL, line);
        let heading = |cards| {
            let help = Help::of(&view_with_a_board_of(&evening, cards));
            words::could_change_heading(&help).to_lowercase()
        };
        for cards in [3, 4] {
            assert!(heading(cards).contains("change"), "{line:?}, {cards} cards");
        }
        assert!(heading(5).contains("beat your hand"), "{line:?}");
        assert!(!heading(5).contains("change"), "{line:?}");
    }
}

/// The river's examples at the three moments: A's decision, after the bet of 80, and after the
/// fold at 88.
fn on_the_river(own: [&str; 4]) -> [Vec<String>; 3] {
    let lines: [&[Action]; 3] = [&TO_THE_RIVER_DECISION, &TO_THE_RIVER_BY_80, &[Action::Fold]];
    lines.map(|line| examples(&at_88_then(own, line), 5))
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
/// alternate Q♣ T♣", whose cards are then one of the holdings that Help names.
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
    silent(&at_88_then(DEAL, &TO_THE_RIVER_BY_80));
    silent(&at_88_then(DEAL, &[Action::Fold]));
}

/// Author-derived from `house-rules.md`: "If only one contestant remains, stop immediately and
/// settle by folds", so no holding can beat A's hand any more.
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

/// Folds can end a hand on the flop too, with no card to come. #47: "Help on the flop and the
/// turn reads as it did", which is silent there. Author-derived from `house-rules.md`, "Ending
/// the hand": A has folded and Calla wins, and "an uncontested winner's cards stay private", so a
/// rival's cards are still concealed.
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
    let turn = examples(&at_88_then(DEAL, &[Action::Fold]), 4);
    assert!(turn[0].contains("You have folded"), "{turn:#?}");
    one_says(&turn, &["straight", "a queen and a ten"]);
}
