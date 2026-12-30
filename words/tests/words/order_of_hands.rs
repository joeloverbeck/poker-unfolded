//! The order of hands that Help lists: each category's name and what makes it, and what its row says of a
//! rival's cards.

use poker_unfolded::{Action, Category, Evening, Help, View};
use poker_words as words;
use words::{RowMark, RowMarks};

use super::support::{
    DEAL, at_88_then, checked_down, expect, view_after_your_fold, view_of, view_with_a_board_of,
    views,
};

/// Author-derived from `house-rules.md`, "High-hand order", "from strongest to weakest": each
/// category, and what its row says of the five cards. High card is the last, so it is none of the
/// others. The window's own title for "One pair" is "Pair".
const HIGH_HAND_ORDER: [(Category, &str, &[&str]); 9] = [
    (
        Category::StraightFlush,
        "Straight flush",
        &["five ranks in a row, all one suit"],
    ),
    (
        Category::FourOfAKind,
        "Four of a kind",
        &["four cards of one rank"],
    ),
    (
        Category::FullHouse,
        "Full house",
        &["three of one rank and two of another"],
    ),
    (Category::Flush, "Flush", &["five cards of one suit"]),
    (Category::Straight, "Straight", &["five ranks in a row"]),
    (
        Category::ThreeOfAKind,
        "Three of a kind",
        &["three cards of one rank"],
    ),
    (
        Category::TwoPair,
        "Two pair",
        &["two cards of one rank, twice"],
    ),
    (Category::OnePair, "Pair", &["two cards of one rank"]),
    (Category::HighCard, "High card", &["none of these"]),
];

#[test]
fn each_category_has_its_name_and_what_makes_it() {
    for (category, name, facts) in HIGH_HAND_ORDER {
        let (called, makes) = words::category(category);
        assert_eq!(called, name);
        expect(makes, facts);
    }
    // What a row leaves out tells it from the stronger one that has the same words.
    let makes = |category| words::category(category).1;
    assert!(!makes(Category::Straight).contains("suit"));
    assert!(!makes(Category::Flush).contains("row"));
    assert!(!makes(Category::OnePair).contains("twice"));
}

/// `house-rules.md`, "High-hand order": high card compares "All five ranks descending", so where
/// two hands share their highest card a lower one can decide.
#[test]
fn the_highest_cards_decide_between_two_high_cards() {
    let (_, makes) = words::category(Category::HighCard);
    assert_eq!(makes, "none of these: the highest cards decide");
}

fn marks(view: &View) -> Option<RowMarks> {
    let help = Help::of(view);
    words::row_marks(&help, &words::sides(&help))
}

/// The rows with each mark, from the strongest down: those that could beat A, those that could not, those
/// that say nothing and those that are impossible.
fn marked(evening: &Evening, cards: usize) -> [Vec<Category>; 4] {
    let marks = marks(&view_with_a_board_of(evening, cards)).expect("rows that are marked");
    let key = (marks.could_beat, marks.could_not_beat);
    assert_eq!(key, ("could beat you", "you\u{2019}d win"));
    assert_eq!(marks.rows.len(), 9);
    let all = [
        RowMark::CouldBeat,
        RowMark::CouldNotBeat,
        RowMark::Plain,
        RowMark::Impossible,
    ];
    all.map(|mark| {
        let such = marks.rows.iter().rev().filter(|(_, it)| **it == mark);
        such.map(|(category, _)| *category).collect()
    })
}

/// Issue #216, "Hands to check". A's own row is with those that could beat A where the ticket has it with
/// the "!", and says nothing otherwise. So does a row that only the next card could bring: the straight
/// that a jack would give A, the flush of two hearts, and the straight of the "but" line.
#[test]
fn every_row_says_what_it_would_be_for_a_rival_now() {
    use Category::*;
    let river = marked(&checked_down("T♦ 4♦", "4♣ J♦ 7♠ J♣ Q♥"), 5);
    let expected = [
        vec![FourOfAKind, FullHouse, ThreeOfAKind, TwoPair],
        vec![OnePair],
        vec![],
        vec![StraightFlush, Flush, Straight, HighCard],
    ];
    assert_eq!(river, expected);

    let river = marked(&checked_down("8♦ 4♠", "8♣ Q♥ A♦ 9♣ 2♥"), 5);
    let expected = [
        vec![Straight, ThreeOfAKind, TwoPair, OnePair],
        vec![HighCard],
        vec![],
        vec![StraightFlush, FourOfAKind, FullHouse, Flush],
    ];
    assert_eq!(river, expected);

    let ace_high = checked_down("K♥ Q♦", "A♣ T♣ 6♣ 5♦ 3♠");
    let impossible = vec![StraightFlush, FourOfAKind, FullHouse];
    let expected = [
        vec![Flush, Straight, ThreeOfAKind, TwoPair, OnePair],
        vec![],
        vec![HighCard],
        impossible.clone(),
    ];
    assert_eq!(marked(&ace_high, 5), expected);
    let expected = [
        vec![Flush, ThreeOfAKind, TwoPair, OnePair],
        vec![],
        vec![Straight, HighCard],
        impossible.clone(),
    ];
    assert_eq!(marked(&ace_high, 4), expected);

    let flop = marked(&checked_down("K♠ 6♠", "8♥ J♥ A♠ 2♦ 2♣"), 3);
    let expected = [
        vec![ThreeOfAKind, TwoPair, OnePair, HighCard],
        vec![],
        vec![Flush, Straight],
        impossible,
    ];
    assert_eq!(flop, expected);
}

/// "After a fold the key speaks of the owner's cards, as the headings do, and doesn't say that the owner
/// would win." A folds aces and a nine on A♥ J♠ 6♣, where only a pair or less is weaker.
#[test]
fn after_a_fold_the_key_speaks_of_your_cards() {
    let evening = at_88_then(DEAL, &[Action::Fold]);
    let marks = marks(&view_after_your_fold(&evening)).expect("rows that are marked");
    let key = (marks.could_beat, marks.could_not_beat);
    assert_eq!(key, ("could beat your cards", "couldn\u{2019}t"));
    let could_beat = marks.rows.iter().filter(|it| *it.1 == RowMark::CouldBeat);
    let could_beat: Vec<Category> = could_beat.map(|it| *it.0).collect();
    let kinds = [Category::OnePair, Category::TwoPair, Category::ThreeOfAKind];
    assert_eq!(could_beat, kinds);
    assert_eq!(marks.rows[&Category::HighCard], RowMark::CouldNotBeat);
}

/// "Before the flop, and where no rival holds concealed cards, no row is marked or faint."
#[test]
fn no_row_is_marked_before_the_flop_or_once_the_cards_are_shown() {
    let evening = at_88_then(DEAL, &[Action::Fold]);
    let mut before_the_flop = views(&evening).into_iter();
    assert!(before_the_flop.all(|view| !view.board.is_empty() || marks(&view).is_none()));
    assert_eq!(marks(&view_of(&evening)), None);
}
