/// One card of a standard 52-card deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Card {
    pub rank: Rank,
    pub suit: Suit,
}

/// A card's rank, ordered from two up to ace.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rank {
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

/// A card's suit. Suits never break a tie, so their order here means nothing in the rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Suit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

/// Text that names no card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotACard(pub String);

/// A card as the rules write it: its rank, with T for ten, and the sign of its suit, such as
/// "A♣" or "T♦".
impl std::str::FromStr for Card {
    type Err = NotACard;

    fn from_str(text: &str) -> Result<Card, NotACard> {
        use Rank::*;
        let not_a_card = || NotACard(text.to_owned());
        let mut marks = text.chars();
        let rank = match marks.next().ok_or_else(not_a_card)? {
            '2' => Two,
            '3' => Three,
            '4' => Four,
            '5' => Five,
            '6' => Six,
            '7' => Seven,
            '8' => Eight,
            '9' => Nine,
            'T' => Ten,
            'J' => Jack,
            'Q' => Queen,
            'K' => King,
            'A' => Ace,
            _ => return Err(not_a_card()),
        };
        let suit = match marks.next().ok_or_else(not_a_card)? {
            '♣' => Suit::Clubs,
            '♦' => Suit::Diamonds,
            '♥' => Suit::Hearts,
            '♠' => Suit::Spades,
            _ => return Err(not_a_card()),
        };
        match marks.next() {
            None => Ok(Card { rank, suit }),
            Some(_) => Err(not_a_card()),
        }
    }
}

/// The 52 cards of a standard deck, from the aces down to the twos.
pub(crate) fn deck() -> impl Iterator<Item = Card> {
    use Rank::*;
    let ranks = [
        Ace, King, Queen, Jack, Ten, Nine, Eight, Seven, Six, Five, Four, Three, Two,
    ];
    let suits = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];
    ranks
        .into_iter()
        .flat_map(move |rank| suits.map(|suit| Card { rank, suit }))
}
