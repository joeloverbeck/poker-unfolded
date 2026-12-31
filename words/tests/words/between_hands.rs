//! What stands on the sheet between hands, and what is said of somebody who has left.

use poker_unfolded::{
    Action, BetweenHands, Blind, Evening, Event, Seat, Seed, SubmissionBetweenHands, View,
};
use poker_words as words;

use super::support::{
    BOARD, DEAL, TO_THE_RIVER_BY_80, at_88_then, expect, plain, play, table_of, view_of,
};

fn result(view: &View) -> Vec<String> {
    words::result(view).iter().map(|line| plain(line)).collect()
}

fn leaves(evening: &mut Evening, after_hand: u32, seat: Seat) {
    let left = evening.submit_between_hands(SubmissionBetweenHands {
        after_hand,
        seat,
        choice: BetweenHands::Leave,
    });
    left.expect("anybody can leave between hands");
}

/// Key, "Settlement": "Side, 136 | A 68 + C 68 | A, C | 68 each" and "Main, 98 | A 32 + B 32 +
/// C 32 + D 2 | A, B, C | B 98". In the past tense, as on direction M.
#[test]
fn the_result_says_who_won_what() {
    let view = view_of(&at_88_then(DEAL, &TO_THE_RIVER_BY_80));
    let expected = [
        "You and Calla split 136 with two pair",
        "Bram won 98 with three of a kind",
    ];
    assert_eq!(result(&view), expected);

    let mut evening = table_of([200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Raise { to: 10 }]);
    play(&mut evening, &[Action::Fold; 3]);
    let expected = ["Calla won 5: everyone else folded"];
    assert_eq!(result(&view_of(&evening)), expected);
}

/// Key, "Button movement": with B gone, C's big blind is alone. D and A fold to it.
#[test]
fn the_result_of_a_hand_without_a_pot() {
    let mut evening = table_of([200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Fold; 3]);
    leaves(&mut evening, 1, Seat::B);
    let dealt = evening.next_live_hand(Seed::recorded(1));
    dealt.expect("three are left");
    play(&mut evening, &[Action::Fold; 2]);
    let expected = ["Nobody called, so Calla got the big blind back"];
    assert_eq!(result(&view_of(&evening)), expected);
}

/// #253, author-derived from "The button and deal" in the house rules and the key's
/// "Button movement". Heads-up the big blind gets the first card. A departure after
/// a deal cannot change who got that card.
#[test]
fn the_deal_names_who_got_the_first_card_of_that_hand() {
    fn deal(evening: &Evening) -> String {
        let view = view_of(evening);
        let big = view.history.iter().find(|event| {
            matches!(
                event,
                Event::BlindPosted {
                    blind: Blind::Big,
                    ..
                }
            )
        });
        plain(&words::happened(
            &view,
            big.expect("the big blind was posted"),
        ))
    }

    let mut evening = table_of([200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Fold; 3]);
    leaves(&mut evening, 1, Seat::B);
    // Bram's place has the missing small blind, then the dead button.
    evening.next_live_hand(Seed::recorded(2)).unwrap();
    assert_eq!(deal(&evening), "Calla posts the big blind, 2.");
    play(&mut evening, &[Action::Fold; 2]);
    evening.next_live_hand(Seed::recorded(3)).unwrap();
    expect(&deal(&evening), &["clockwise from Calla."]);
    play(&mut evening, &[Action::Fold; 2]);
    leaves(&mut evening, 3, Seat::D);
    expect(&deal(&evening), &["clockwise from Calla."]);

    // Calla and you take turns on the button.
    evening.next_live_hand(Seed::recorded(4)).unwrap();
    expect(&deal(&evening), &["clockwise from you."]);
    play(&mut evening, &[Action::Fold]);
    evening.next_live_hand(Seed::recorded(5)).unwrap();
    expect(&deal(&evening), &["clockwise from Calla."]);
}

/// The columns "this hand" and "tonight" of direction M have a sign before every change.
#[test]
fn a_change_of_chips_has_its_sign() {
    let expected = ["+118", "\u{2212}54", "0"];
    assert_eq!([118, -54, 0].map(words::change), expected);
}

/// Issue #87: "Pressed while somebody at zero still has to decide, it holds the next hand, names
/// them, and can be taken back until the hand starts."
#[test]
fn a_deal_names_whom_it_waits_for() {
    let names = ["Bram", "Dorn"].map(str::to_owned);
    assert_eq!(
        words::starts_once(&names),
        "starts once Bram and Dorn have decided"
    );
    assert_eq!(
        words::starts_once(&names[..1]),
        "starts once Bram has decided"
    );
    assert_eq!(
        words::deal_waits(&names[..1], None),
        "waits for Bram. Press to take it back."
    );
    assert_eq!(
        words::deal_waits(&names, None),
        "waits for Bram and Dorn. Press to take it back."
    );
    assert_eq!(
        words::deal_waits(&[], None),
        "starts in a moment. Press to take it back."
    );
    // Nobody is asked before the owner has read that.
    assert_eq!(
        words::deal_waits(&names[1..], Some("Bram")),
        "waits until you have read what Bram said. Press to take it back."
    );
}

/// Spec #85, answer 13: "During a hand the question also says that the hand will count for
/// nobody." Answer 14: then "the totals use the stacks from before it". Between hands it says
/// neither.
#[test]
fn the_question_before_the_end() {
    let between = plain(&words::before_the_end(None, 146));
    let leaves = "You leave with 146, and everybody else takes their chips home.";
    assert_eq!(between, leaves);
    let within = plain(&words::before_the_end(Some(12), 146));
    let counts_for_nobody = "Hand 12 is not over. If the evening ends now, it will count for \
                             nobody, and everybody takes home what they had before it.";
    assert_eq!(within, counts_for_nobody);
}

/// "The last sheet says that it was not finished."
#[test]
fn how_the_evening_came_out() {
    let account = |taken: u32, net| plain(&words::how_you_leave(taken, net));
    // Key, "Top-up, rebuy and departure": "later leaves at 240. Net −323".
    assert_eq!(account(240, -323), "You leave with 240, which is 323 down.");
    assert_eq!(account(260, 60), "You leave with 260, which is 60 up.");
    assert_eq!(
        account(200, 0),
        "You leave with 200, as much as you bought in for."
    );
    assert_eq!(
        account(0, -200),
        "You leave with nothing, which is 200 down."
    );
    // Spec #85, answer 14.
    let unfinished = "Hand 5 was not finished. It counts for nobody, so everybody takes home what \
                      they had before it.";
    assert_eq!(words::unfinished(5), unfinished);
}
