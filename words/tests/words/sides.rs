//! What stands on the two sides of Help at each moment of a hand. `could_beat` has the plates of what
//! beats A's cards now, and `next_card` those of what a card to come could do.

use poker_unfolded::{Action, BetweenHands, Evening, Help, Seat, Seed, SubmissionBetweenHands};
use poker_words as words;
use words::Side;

use super::support::{
    BOARD, DEAL, TO_THE_FLOP, TO_THE_RIVER_BY_80, at_88_then, play, table_of, view_of, views,
};

/// What stands on the sheet once a showdown has shown the cards, and once everyone else has folded.
const SHOWN: [Side; 2] = [Side::HandsShown, Side::Pots];
const WON_BY_FOLDS: [Side; 2] = [Side::Pots, Side::Empty];

fn now(evening: &Evening) -> [Side; 2] {
    words::sides(&Help::of(&view_of(evening)))
}

/// The headings of the two sides at every moment of the hand, each pair once.
fn headings(evening: &Evening) -> Vec<[&'static str; 2]> {
    let sides = views(evening)
        .into_iter()
        .map(|view| words::sides(&Help::of(&view)));
    let headings = sides.map(|sides| sides.map(|side| side.heading().unwrap_or("")));
    let mut headings: Vec<_> = headings.collect();
    headings.dedup();
    headings
}

const NOTHING: [&str; 2] = ["", ""];
const BEFORE_THE_FLOP: [&str; 2] = ["WHAT THE BOARD COULD GIVE YOU"; 2];
const BEFORE_THE_RIVER: [&str; 2] = ["WHAT COULD BEAT YOU NOW", "WHAT THE NEXT CARD COULD DO"];
const ON_THE_RIVER: [&str; 2] = ["WHAT COULD BEAT YOU NOW"; 2];
const AFTER_A_FOLD: [&str; 2] = ["WHAT COULD BEAT YOUR CARDS NOW"; 2];
const HANDS_SHOWN: [&str; 2] = ["THE HANDS SHOWN", ""];
const HANDS_AND_POTS: [&str; 2] = ["THE HANDS SHOWN", "THE POTS"];

/// Issues #132, #133 and #134, the table of moments, on the key's line to the showdown and on the one
/// where A folds at 88. Nothing went back in the second, so its pots come with the first award, after
/// the cards.
#[test]
fn each_side_has_what_belongs_to_the_moment() {
    assert_eq!(
        headings(&at_88_then(DEAL, &TO_THE_RIVER_BY_80)),
        [
            NOTHING,
            BEFORE_THE_FLOP,
            BEFORE_THE_RIVER,
            ON_THE_RIVER,
            HANDS_AND_POTS,
        ]
    );
    assert_eq!(
        headings(&at_88_then(DEAL, &[Action::Fold])),
        [
            NOTHING,
            BEFORE_THE_FLOP,
            BEFORE_THE_RIVER,
            AFTER_A_FOLD,
            HANDS_SHOWN,
            HANDS_AND_POTS,
        ]
    );
}

/// The same table: "THE POTS if nobody showed cards". A fold before the flop leaves A's two cards
/// what they are, and the first row that speaks of a fold starts "from the flop on".
#[test]
fn a_hand_won_by_folds_ends_with_the_pot_alone() {
    let mut evening = table_of([200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Fold; 3]);
    assert_eq!(
        headings(&evening),
        [NOTHING, BEFORE_THE_FLOP, ["THE POTS", ""]]
    );
}

/// Key, "Button movement": "If B leaves, C is due the big blind, B's former seat is the missing small
/// blind and A holds the button." When D and A then fold, C's 2 go back and there is no pot. The hand
/// is over all the same, and the chips that went back are what there is to tell of it.
#[test]
fn a_hand_that_ends_without_a_pot_tells_what_went_back() {
    let mut evening = table_of([200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Fold; 3]);
    let left = evening.submit_between_hands(SubmissionBetweenHands {
        after_hand: 1,
        seat: Seat::B,
        choice: BetweenHands::Leave,
    });
    left.expect("anybody can leave between hands");
    let dealt = evening.next_live_hand(Seed::recorded(1));
    dealt.expect("three are left");
    play(&mut evening, &[Action::Fold; 2]);
    let settlement = view_of(&evening).settlement.expect("the hand is over");
    assert_eq!((settlement.pots.len(), settlement.returns.len()), (0, 1));
    assert_eq!(now(&evening), WON_BY_FOLDS);
}

/// Key, "If A folds instead": "After disclosure A's current help can explain B's win", so what
/// a rival could hold is no longer open.
#[test]
fn once_the_cards_are_shown_no_holding_is_named() {
    assert_eq!(now(&at_88_then(DEAL, &TO_THE_RIVER_BY_80)), SHOWN);
    assert_eq!(now(&at_88_then(DEAL, &[Action::Fold])), SHOWN);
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
    assert_eq!(now(&evening), WON_BY_FOLDS);
}

/// Folds can end a hand on the flop too, with no card to come. Author-derived from `house-rules.md`,
/// "Ending the hand": A has folded and Calla wins, and "an uncontested winner's cards stay private", so
/// a rival's cards are still concealed.
#[test]
fn a_hand_that_ends_on_the_flop_leaves_the_pot_to_tell() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Check, Action::Check]);
    play(&mut evening, &[Action::Bet { to: 20 }]);
    play(&mut evening, &[Action::Fold; 3]);
    let view = view_of(&evening);
    assert_eq!((view.board.len(), view.decision), (3, None));
    assert_eq!(now(&evening), WON_BY_FOLDS);
}
