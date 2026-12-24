//! The best five: which cards play, and what the latest card did.

use poker_unfolded::{Action, Help};
use poker_words as words;

use super::support::{expect, plain, table_of, view_with_a_board_of};

const CHECK: Action = Action::Check;

/// Help for A with these cards, while the board has as many cards as given.
fn help(own: &str, board: &str, cards: usize) -> Help {
    // The rivals hold the lowest cards that no test here gives to A or to the board.
    let mut evening = table_of([200; 4], [own, "2♥ 3♥", "2♣ 3♣", "4♥ 4♣"], board);
    let calls = [Action::Call, Action::Call, Action::Call, CHECK];
    super::support::play(&mut evening, &calls);
    super::support::play(&mut evening, &[CHECK; 4 * 3]);
    Help::of(&view_with_a_board_of(&evening, cards))
}

/// The line on the table and the account in Help.
fn said(own: &str, board: &str, cards: usize) -> (String, String) {
    let help = help(own, board, cards);
    let line = words::hand_line(&help).to_lowercase();
    (line, plain(&words::your_hand(&help)).to_lowercase())
}

const WORKED: &str = "A♥ J♠ 6♣ K♦ 6♠";

/// Key, "The hand as each member can see it": on the flop A plays A♣ A♥ J♠ 9♦ 6♣.
#[test]
fn both_private_cards_play_on_the_worked_flop() {
    let (_, account) = said("A♣ 9♦", WORKED, 3);
    expect(&account, &["pair of aces", "jack, nine and six", "both"]);
}

/// The same place: "On the turn K♦ replaces 6♣".
#[test]
fn the_king_is_said_to_displace_the_six() {
    let (line, account) = said("A♣ 9♦", WORKED, 4);
    expect(&line, &["king came in", "six dropped out"]);
    expect(&account, &["pair of aces", "king, jack and nine", "both"]);
    expect(&account, &["king of diamonds", "six dropped out"]);
}

/// The same place: "On the river both shared sixes join A's pair and K♦ is the kicker. The nine
/// and jack drop out. Everyone can use the sixes". play.md, the 6♠ row: "Your hand improved, but
/// everyone can use those sixes."
#[test]
fn one_private_card_plays_on_the_worked_river() {
    let (line, account) = said("A♣ 9♦", WORKED, 5);
    expect(&account, &["everyone can use those sixes"]);
    let displaced = ["sixes came in", "jack", "nine", "dropped out"];
    expect(&line, &displaced);
    expect(&account, &displaced);
    let parts = ["the ace plays", "the nine sits out", "king is the fifth"];
    expect(&account, &parts);
    expect(
        &account,
        &["two pair, aces and sixes", "pair into two pair"],
    );
}

/// Key, "Short cases", "Board alone and odd split": the board is a royal flush and A has 2♥ 3♦,
/// here 7♦ 8♦.
#[test]
fn no_private_card_plays_when_the_board_is_the_hand() {
    let (line, account) = said("7♦ 8♦", "A♠ K♠ Q♠ J♠ T♠", 5);
    expect(&line, &["board alone", "everyone"]);
    expect(&account, &["neither of your own cards", "everyone"]);
}

/// Author-derived: a two on the turn is lower than all of A A K J 9.
#[test]
fn a_card_that_adds_nothing_is_said_to_change_nothing() {
    let (line, account) = said("A♣ 9♦", "A♥ J♠ K♦ 2♠ 7♠", 4);
    assert!(!account.contains("everyone can use"), "{account}");
    expect(&line, &["two changed nothing"]);
    expect(&account, &["two of spades changed nothing"]);
    assert!(!account.contains("dropped out"), "{account}");
}

/// `house-rules.md`, "Cards and explanations": include "interchangeable cards when several equal
/// best fives exist". Author-derived: T 9 8 7 6 can use either nine.
#[test]
fn a_private_card_with_a_twin_on_the_board_is_said_to_be_interchangeable() {
    let (_, account) = said("T♣ 9♦", "9♠ 8♥ 7♦ 6♠ K♠", 4);
    expect(&account, &["ten-high straight", "the ten plays"]);
    expect(&account, &["another nine", "suits never break a tie"]);
}
