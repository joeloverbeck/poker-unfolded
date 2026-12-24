//! The public record of a hand's end: what goes back, which pot goes to whom, and why.

use poker_unfolded::{Action, Evening, Event};
use poker_words as words;

use super::support::{expect, plain, play, table_of, view_of};

/// The last public events, as many as asked, each in the window's words.
fn last_words(evening: &Evening, events: usize) -> Vec<String> {
    let view = view_of(evening);
    let from = view.history.len() - events;
    let last = view.history[from..].iter();
    last.map(|event: &Event| plain(&words::happened(&view, event)))
        .collect()
}

const DEAL: [&str; 4] = ["A♣ 9♦", "6♥ 5♥", "A♦ 8♣", "7♣ 2♠"];
const BOARD: &str = "A♥ J♠ 6♣ K♦ 6♠";
const TO_THE_FLOP: [Action; 4] = [Action::Call, Action::Call, Action::Call, Action::Check];

/// Key, "Settlement": the side pot of 136 is split 68 and 68, and Bram takes the main pot of 98
/// with trips.
#[test]
fn both_worked_awards_name_their_pot_and_who_took_it() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    let flop = [
        Action::Bet { to: 20 },
        Action::Raise { to: 30 },
        Action::Call,
        Action::Fold,
        Action::Call,
    ];
    play(&mut evening, &flop);
    play(&mut evening, &[Action::Bet { to: 80 }, Action::Call]);
    let [side, main] = &last_words(&evening, 2)[..] else {
        panic!("two awards");
    };
    expect(side, &["side pot, 136", "68 to you", "68 to Calla"]);
    expect(main, &["main pot, 98", "Bram", "three sixes"]);
}

/// `house-rules.md`: "If all rivals folded, no board completion or showdown is needed". Key,
/// "Short cases", "Fold win": the unmatched chip "comes back" and is no award.
#[test]
fn a_pot_that_nobody_contests_is_explained_by_the_folds() {
    let mut evening = table_of([20, 20, 20, 20], DEAL, BOARD);
    play(&mut evening, &[Action::Fold; 3]);
    let [back, award] = &last_words(&evening, 2)[..] else {
        panic!("a return and an award");
    };
    expect(back, &["1 goes back to Bram"]);
    expect(
        award,
        &["The pot, 2", "Bram", "folded", "No cards are shown"],
    );
    // There is one pot, so it is not told apart from another.
    assert!(!award.contains("main"), "{award}");
}

/// `house-rules.md`: "Each pot with one eligible member is awarded to that member; otherwise
/// compare eligible best fives". Author-derived: 20 each on the turn from A and Calla, who
/// folds to the next bet.
#[test]
fn a_pot_for_one_member_alone_claims_no_stronger_hand() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    let flop = [
        Action::Bet { to: 30 },
        Action::Call,
        Action::Call,
        Action::Fold,
    ];
    play(&mut evening, &flop);
    play(&mut evening, &[Action::Bet { to: 20 }, Action::Call]);
    play(&mut evening, &[Action::Bet { to: 50 }, Action::Fold]);
    let words = last_words(&evening, 2);
    expect(&words[0], &["side pot, 40", "you", "nobody else"]);
    assert!(!words[0].contains("pair"), "{}", words[0]);
}
