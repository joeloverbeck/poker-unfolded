//! The order of hands that Help lists: each category's name and what makes it.

use poker_unfolded::Category;
use poker_words as words;

use super::support::expect;

/// `house-rules.md`, "High-hand order", "from strongest to weakest": each category, and what its
/// row says of the five cards. A high card is the last, so it is none of the others.
const HIGH_HAND_ORDER: [(Category, &str, &[&str]); 9] = [
    (
        Category::StraightFlush,
        "Straight flush",
        &["five ranks in a row", "one suit"],
    ),
    (
        Category::FourOfAKind,
        "Four of a kind",
        &["four cards of one rank"],
    ),
    (
        Category::FullHouse,
        "Full house",
        &["three of one rank", "two of another"],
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
    (
        Category::HighCard,
        "High card",
        &["none of these", "highest card decides"],
    ),
];

#[test]
fn each_category_has_its_name_and_what_makes_it() {
    for (category, name, facts) in HIGH_HAND_ORDER {
        let (called, makes) = words::category(category);
        assert_eq!(called, name);
        expect(makes, facts);
    }
    // What a straight and a flush leave out tells them from the straight flush.
    let makes = |category| words::category(category).1;
    assert!(!makes(Category::Straight).contains("suit"));
    assert!(!makes(Category::Flush).contains("row"));
}
