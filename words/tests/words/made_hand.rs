//! The best five: which cards play, and what the latest card did.

use poker_unfolded::{Action, Help};
use poker_words as words;

use super::support::{
    BOARD, DEAL, at_88_then, checked_down, expect, plain, play, table_of, view_after_your_fold,
    view_of, view_with_a_board_of,
};

/// Help for A with these cards, while the board has as many cards as given.
fn help(own: &str, board: &str, cards: usize) -> Help {
    Help::of(&view_with_a_board_of(&checked_down(own, board), cards))
}

/// The line on the table and the account in Help.
fn said(own: &str, board: &str, cards: usize) -> (String, String) {
    let help = help(own, board, cards);
    let line = words::hand_line(&help).to_lowercase();
    (line, plain(&words::your_hand(&help)).to_lowercase())
}

/// Key, "The hand as each member can see it": on the flop A plays A♣ A♥ J♠ 9♦ 6♣.
#[test]
fn both_private_cards_play_on_the_worked_flop() {
    let (_, account) = said("A♣ 9♦", BOARD, 3);
    expect(&account, &["pair of aces", "both"]);
    expect(&account, &["your other cards are jack, nine and six"]);
}

/// The same place: "On the turn K♦ replaces 6♣".
#[test]
fn the_king_is_said_to_displace_the_six() {
    let (line, account) = said("A♣ 9♦", BOARD, 4);
    expect(&line, &["king came in", "six dropped out"]);
    expect(&account, &["pair of aces", "king, jack and nine", "both"]);
    expect(&account, &["king of diamonds", "six dropped out"]);
}

/// The same place: "On the river both shared sixes join A's pair and K♦ is the kicker. The nine
/// and jack drop out. Everyone can use the sixes". play.md, the 6♠ row: "Your hand improved, but
/// everyone can use those sixes."
#[test]
fn one_private_card_plays_on_the_worked_river() {
    let (line, account) = said("A♣ 9♦", BOARD, 5);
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
/// here 7♦ 8♦. `house-rules.md`, "High-hand order": of the straight flushes "ace-high is royal
/// flush".
#[test]
fn no_private_card_plays_when_the_board_is_the_hand() {
    let (line, account) = said("7♦ 8♦", "A♠ K♠ Q♠ J♠ T♠", 5);
    expect(&line, &["board alone", "everyone"]);
    expect(&account, &["neither of your own cards", "everyone"]);
    expect(&account, &["an ace-high straight flush"]);
}

/// Author-derived from `house-rules.md`, "High-hand order": with 7♣ 8♦, or 7♦ 8♦ for the flush, the
/// fourth card of each board makes the hand named. The fifth is not on show yet.
#[test]
fn the_hand_that_the_turn_makes_is_named_with_its_article() {
    let turned = |own, board, into| {
        let (_, account) = said(own, board, 4);
        expect(&account, &[into]);
    };
    let two_suits = |board, into| turned("7♣ 8♦", board, into);
    two_suits("A♠ K♥ 5♦ 7♠ Q♣", "your high card into a pair:");
    two_suits("7♠ K♥ 5♦ 8♠ Q♣", "your pair into two pair:");
    two_suits("7♠ K♥ 5♦ 7♥ Q♣", "your pair into three of a kind:");
    two_suits("5♠ 6♥ K♦ 9♥ Q♣", "your high card into a straight:");
    turned("7♦ 8♦", "A♦ K♦ 5♠ 9♦ Q♣", "your high card into a flush:");
    two_suits("7♠ 7♥ 5♦ 8♠ Q♣", "your three of a kind into a full house:");
    let four_sevens = "your three of a kind into four of a kind:";
    two_suits("7♠ 7♥ 5♦ 7♦ Q♣", four_sevens);
}

/// Author-derived from the same place: the ten completes the key's royal flush on the board.
#[test]
fn a_straight_flush_that_the_river_makes_is_named_with_its_article() {
    let (_, account) = said("7♦ 8♦", "A♠ K♠ Q♠ J♠ T♠", 5);
    expect(&account, &["your high card into a straight flush:"]);
}

/// Author-derived from `house-rules.md`, "High-hand order": 7♣ 8♦ make these with the first
/// four cards of two boards and with the flop of a third. "A" stands before one full house, and
/// before no number of cards and no high card.
#[test]
fn your_best_five_are_named_with_their_article_or_without_one() {
    let make = |board, cards| {
        let (_, account) = said("7♣ 8♦", board, cards);
        let (first, _) = account.split_once('.').expect("a sentence");
        first.to_owned()
    };
    let named = [
        make("7♠ 7♥ 5♦ 8♠ Q♣", 4),
        make("7♠ 7♥ 5♦ 7♦ Q♣", 4),
        make("A♠ K♥ 5♦ 7♠ Q♣", 3),
    ];
    let expected = [
        "your best five make a full house, sevens and eights",
        "your best five make four sevens",
        "your best five make ace high",
    ];
    assert_eq!(named, expected);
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

/// Key, "The hand as each member can see it": on the flop A's "pair is the highest pair of the
/// board ranks", Bram has "Pair 6 6 A J 5", and dealt otherwise "A Q J 6 5 high", which pairs
/// nothing. Author-derived from `house-rules.md`, "High-hand order": two aces make three with the
/// board's ace, and no rank is higher. On a board without one they stand above its king.
#[test]
fn on_the_flop_the_line_says_how_your_cards_stand_to_the_board() {
    let on_the_flop = |own, board| said(own, board, 3).0;
    let highest = on_the_flop("A♣ 9♦", BOARD);
    expect(&highest, &["the highest pair on this board"]);
    let lower = on_the_flop("6♥ 5♥", BOARD);
    expect(&lower, &["the board has a higher rank"]);
    expect(&on_the_flop("Q♥ 5♥", BOARD), &["no two cards match"]);
    let three = on_the_flop("A♣ A♦", BOARD);
    expect(&three, &["no rank on the board is higher"]);
    let above = on_the_flop("A♣ A♦", "K♥ J♠ 6♣ 8♦ 7♠");
    expect(&above, &["above every rank on the board"]);
}

/// Author-derived from `house-rules.md`, "High-hand order": a flush is "Five cards of one suit;
/// compare all five ranks descending", and here the king is the first.
#[test]
fn a_flush_is_named_by_its_highest_card() {
    let (line, account) = said("K♥ 9♥", "J♥ 7♥ 5♥ 8♦ 6♠", 3);
    expect(&line, &["five cards of one suit"]);
    expect(&account, &["a king-high flush", "both of your own cards"]);
}

/// Key, "If A folds instead": A "gives up all pot eligibility", and keeps the cards: on the flop
/// "Pair A A J 9 6". Issue #132: the sentence "begins by saying that the owner folded and can't win
/// the pot", and goes on as it did.
#[test]
fn after_your_fold_the_account_begins_with_what_it_cost_you() {
    let evening = at_88_then(DEAL, &[Action::Fold]);
    let account = |view| plain(&words::your_hand(&Help::of(&view)));
    let folded = account(view_after_your_fold(&evening));
    let before = account(view_with_a_board_of(&evening, 3));
    assert!(before.starts_with("Your best five make a pair of aces."));
    assert_eq!(
        folded,
        format!("You folded, so you can\u{2019}t win the pot. {before}")
    );
}

/// Author-derived from `house-rules.md`: a fold "gives up eligibility for every pot", also
/// before there is a made hand.
#[test]
fn a_fold_before_the_flop_is_said_before_your_two_cards() {
    let mut evening = table_of([200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Call, Action::Call, Action::Fold]);
    let account = words::your_hand(&Help::of(&view_of(&evening)));
    assert!(account.starts_with("You folded, so you can\u{2019}t win the pot. You hold "));
}
