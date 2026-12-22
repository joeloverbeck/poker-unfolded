//! Cards written as the rules and the answer key write them, such as "A♣ 9♦".

use poker_unfolded::{Card, NotACard, Rank, Suit};

/// `worked-answers.md` writes the worked deal as "A♣ 9♦", "6♥ 5♥", "A♦ 8♣" and "7♣ 2♠", and a
/// ten as T, as in "Q and T".
#[test]
fn a_card_is_its_rank_and_the_sign_of_its_suit() {
    let read = |text: &str| text.parse::<Card>();
    let card = |rank, suit| Ok(Card { rank, suit });
    assert_eq!(read("A♣"), card(Rank::Ace, Suit::Clubs));
    assert_eq!(read("9♦"), card(Rank::Nine, Suit::Diamonds));
    assert_eq!(read("6♥"), card(Rank::Six, Suit::Hearts));
    assert_eq!(read("T♠"), card(Rank::Ten, Suit::Spades));
    assert_eq!(read("2♠"), card(Rank::Two, Suit::Spades));
}

/// Author-derived: a deck has four suits and thirteen ranks, so anything else names no card.
#[test]
fn an_unknown_rank_or_suit_names_no_card() {
    for text in ["A♤", "As", "1♣", "10♣", "A", "", "A♣ "] {
        assert_eq!(
            text.parse::<Card>(),
            Err(NotACard(text.to_owned())),
            "{text:?}"
        );
    }
}
