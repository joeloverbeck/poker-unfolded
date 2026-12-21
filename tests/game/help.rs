//! Help about a member's own cards: before the flop, on every board of the answer key, and in
//! the cases the key does not reach. Help is worked out from a view and compared as facts.

use std::collections::BTreeMap;

use poker_unfolded::{
    BestFive, BettingRound, Card, Category, Event, HandName, Help, MadeHand, MatchingRank, Part,
    PlaceOnBoard, Rank, Seat, StagedDeal,
};

use crate::key_hands::{PlayedHand, a_calls, deal_with_b_changed, deal_with_d_changed, key_hands};
use crate::support::{SEATS, cards, key_deal, view};

/// The help for the member at `seat` on the betting round `round`, just after its cards came.
pub fn help_on(hand: &PlayedHand, seat: Seat, round: BettingRound) -> Help {
    let opens = |event: &Event| match event {
        Event::BoardDealt { round: dealt, .. } => *dealt == round,
        _ => false,
    };
    let now = view(&hand.evening, seat);
    let position = match round {
        // The cards are dealt after the two blinds.
        BettingRound::BeforeTheFlop => 2,
        _ => 1 + now.history.iter().position(opens).expect("a dealt round"),
    };
    let moment = poker_unfolded::Moment {
        position,
        ..now.moment
    };
    Help::of(&hand.evening.view_at(seat, moment).unwrap())
}

/// The facts about the best five, which exist from the flop on.
pub fn made(help: &Help) -> &MadeHand {
    help.made_hand.as_ref().expect("a board of three or more")
}

pub fn name(category: Category, ranks: &[Rank]) -> HandName {
    HandName {
        category,
        ranks: ranks.to_vec(),
    }
}

/// Ranks written as the answer key writes them, such as "A A J 9 6".
fn ranks(text: &str) -> Vec<Rank> {
    let with_any_suit = |rank: &str| cards::<1>(&format!("{rank}♣"))[0].rank;
    text.split(' ').map(with_any_suit).collect()
}

/// Key, "The hand as each member can see it", the column "Preflop", and D's cards with "D's
/// alternate Q♣ T♣".
#[test]
fn before_the_flop_help_describes_the_private_cards_and_names_no_best_five() {
    // The cards, whether they are a pair, and whether they share a suit.
    let expected = [
        (a_calls(key_deal()), Seat::A, "A♣ 9♦", false, false),
        (a_calls(key_deal()), Seat::B, "6♥ 5♥", false, true),
        (a_calls(key_deal()), Seat::C, "A♦ 8♣", false, false),
        (a_calls(key_deal()), Seat::D, "7♣ 2♠", false, false),
        (
            a_calls(deal_with_d_changed()),
            Seat::D,
            "Q♣ T♣",
            false,
            true,
        ),
        // Author-derived from "describe the private ranks, pair if present".
        (a_calls(deal_with_a_pair()), Seat::D, "7♣ 7♠", true, false),
    ];
    for (hand, seat, own, pair, one_suit) in expected {
        let help = help_on(&hand, seat, BettingRound::BeforeTheFlop);
        let private_cards = help.private_cards.expect("the cards are dealt");
        assert_eq!(private_cards.cards, cards(own));
        assert_eq!(
            (private_cards.pair, private_cards.one_suit),
            (pair, one_suit)
        );
        assert_eq!(help.made_hand, None);
        assert_eq!(help.order_of_hands.current, None);
    }
}

fn deal_with_a_pair() -> StagedDeal {
    let mut deal = key_deal();
    deal.private_cards.insert(Seat::D, cards("7♣ 7♠"));
    deal
}

/// The rules: "Post blinds before exposing private cards."
#[test]
fn before_the_deal_help_describes_no_cards() {
    let hand = a_calls(key_deal());
    for moment in hand.moments().take(2) {
        let help = Help::of(&hand.evening.view_at(Seat::A, moment).unwrap());
        assert_eq!(help.private_cards, None);
        assert_eq!(help.made_hand, None);
    }
}

/// Key, "The hand as each member can see it": the table, and the best fives given below it for
/// B's Q♥ 5♥ and D's Q♣ T♣. Which private cards play follows from the ranks the key lists.
#[test]
fn from_the_flop_on_help_gives_the_best_five_the_key_gives_for_every_seat() {
    use BettingRound::{Flop, River, Turn};
    use Category::*;
    use Part::{Plays, SitsOut};
    let original = &a_calls(key_deal());
    let b_changed = &a_calls(deal_with_b_changed());
    let d_changed = &a_calls(deal_with_d_changed());
    let expected = [
        (
            original,
            Seat::A,
            Flop,
            OnePair,
            "A A J 9 6",
            [Plays, Plays],
        ),
        (
            original,
            Seat::A,
            Turn,
            OnePair,
            "A A K J 9",
            [Plays, Plays],
        ),
        (
            original,
            Seat::A,
            River,
            TwoPair,
            "A A 6 6 K",
            [Plays, SitsOut],
        ),
        (
            original,
            Seat::B,
            Flop,
            OnePair,
            "6 6 A J 5",
            [Plays, Plays],
        ),
        (
            original,
            Seat::B,
            Turn,
            OnePair,
            "6 6 A K J",
            [Plays, SitsOut],
        ),
        (
            original,
            Seat::B,
            River,
            ThreeOfAKind,
            "6 6 6 A K",
            [Plays, SitsOut],
        ),
        (
            original,
            Seat::C,
            Flop,
            OnePair,
            "A A J 8 6",
            [Plays, Plays],
        ),
        (
            original,
            Seat::C,
            Turn,
            OnePair,
            "A A K J 8",
            [Plays, Plays],
        ),
        (
            original,
            Seat::C,
            River,
            TwoPair,
            "A A 6 6 K",
            [Plays, SitsOut],
        ),
        (
            original,
            Seat::D,
            Flop,
            HighCard,
            "A J 7 6 2",
            [Plays, Plays],
        ),
        (
            original,
            Seat::D,
            Turn,
            HighCard,
            "A K J 7 6",
            [Plays, SitsOut],
        ),
        (
            original,
            Seat::D,
            River,
            OnePair,
            "6 6 A K J",
            [SitsOut, SitsOut],
        ),
        (
            b_changed,
            Seat::B,
            Flop,
            HighCard,
            "A Q J 6 5",
            [Plays, Plays],
        ),
        (
            b_changed,
            Seat::B,
            Turn,
            HighCard,
            "A K Q J 6",
            [Plays, SitsOut],
        ),
        (
            b_changed,
            Seat::B,
            River,
            OnePair,
            "6 6 A K Q",
            [Plays, SitsOut],
        ),
        (
            d_changed,
            Seat::D,
            Flop,
            HighCard,
            "A Q J T 6",
            [Plays, Plays],
        ),
        (
            d_changed,
            Seat::D,
            Turn,
            Straight,
            "A K Q J T",
            [Plays, Plays],
        ),
        (
            d_changed,
            Seat::D,
            River,
            Straight,
            "A K Q J T",
            [Plays, Plays],
        ),
    ];
    for (hand, seat, round, category, five, parts) in expected {
        let help = help_on(hand, seat, round);
        let made = made(&help);
        assert_eq!(made.best_five.category, category, "{seat:?} {round:?}");
        let listed = made.best_five.cards.map(|card| card.rank);
        assert_eq!(listed[..], ranks(five), "{seat:?} {round:?}");
        let own = hand.deal.private_cards[&seat];
        assert_eq!(made.private_cards.map(|own| own.card), own);
        assert_eq!(
            made.private_cards.map(|own| own.part),
            parts,
            "{seat:?} {round:?}"
        );
        assert_eq!(made.equally_good, []);
        // Only D's two cards both sit out, and then "the board alone" makes the five.
        assert_eq!(made.board_alone, parts == [SitsOut, SitsOut]);
        assert_eq!(help.order_of_hands.current, Some(category));
    }
}

/// "High-hand order" in the rules: "Read from strongest to weakest."
#[test]
fn help_gives_the_nine_categories_from_strongest_to_weakest_at_every_moment() {
    use Category::*;
    for hand in key_hands() {
        for moment in hand.moments() {
            for seat in SEATS {
                let view = hand.evening.view_at(seat, moment).unwrap();
                let help = Help::of(&view);
                let expected = [
                    StraightFlush,
                    FourOfAKind,
                    FullHouse,
                    Flush,
                    Straight,
                    ThreeOfAKind,
                    TwoPair,
                    OnePair,
                    HighCard,
                ];
                assert_eq!(help.order_of_hands.strongest_first, expected);
                let after_the_flop = view.board.len() >= 3;
                assert_eq!(help.order_of_hands.current.is_some(), after_the_flop);
            }
        }
    }
}

/// A holds `own` on `board`, at the key's table. Everyone else's cards are of no account, so
/// they are the first ones left in `deck_order`.
pub fn a_holding(own: &str, board: &str) -> PlayedHand {
    let own = cards::<2>(own);
    let board = cards::<5>(board);
    let ranks = "23456789TJQKA".chars();
    let named = ranks.flat_map(|rank| "♣♦♥♠".chars().map(move |suit| format!("{rank}{suit}")));
    let mut others = named
        .map(|name| cards::<1>(&name)[0])
        .filter(|card| !own.contains(card) && !board.contains(card));
    let mut two = || [others.next().unwrap(), others.next().unwrap()];
    a_calls(StagedDeal {
        private_cards: BTreeMap::from([
            (Seat::A, own),
            (Seat::B, two()),
            (Seat::C, two()),
            (Seat::D, two()),
        ]),
        board,
    })
}

/// Author-derived from "indicate exactly which cards count, including interchangeable cards when
/// several equal best fives exist". Either queen is the kicker beside aces and kings.
#[test]
fn help_lists_every_equally_good_choice_of_five() {
    let hand = a_holding("A♣ Q♦", "A♥ K♠ K♣ 2♦ Q♥");
    let help = help_on(&hand, Seat::A, BettingRound::River);
    let made = made(&help);
    let two_pair = |five: &str| BestFive {
        category: Category::TwoPair,
        cards: cards(five),
    };
    assert_eq!(made.best_five, two_pair("A♣ A♥ K♠ K♣ Q♦"));
    assert_eq!(made.equally_good, [two_pair("A♣ A♥ K♠ K♣ Q♥")]);
    let parts = made.private_cards.map(|own| own.part);
    assert_eq!(parts, [Part::Plays, Part::Interchangeable]);
    assert!(!made.board_alone);
}

/// Key, "Short cases", "Board alone and odd split": "All could make the same board hand". A's
/// 2♥ 3♦ on A♠ K♠ Q♠ J♠ T♠.
#[test]
fn help_says_when_the_board_alone_plays() {
    let hand = a_holding("2♥ 3♦", "A♠ K♠ Q♠ J♠ T♠");
    let help = help_on(&hand, Seat::A, BettingRound::River);
    let made = made(&help);
    assert_eq!(
        made.best_five.name(),
        name(Category::StraightFlush, &[Rank::Ace])
    );
    assert_eq!(made.best_five.cards, cards::<5>("A♠ K♠ Q♠ J♠ T♠"));
    let parts = made.private_cards.map(|own| own.part);
    assert_eq!(parts, [Part::SitsOut, Part::SitsOut]);
    assert!(made.board_alone);
    assert_eq!(made.equally_good, []);
}

/// The names of hands: the matching ranks, or the highest rank when nothing matches. The first
/// two are the key's, "The hand as each member can see it". The others are author-derived from
/// what the table under "High-hand order" compares first. The last is "the five-high" straight.
#[test]
fn a_hand_is_named_by_its_matching_ranks_or_its_highest() {
    use Category::*;
    use Rank::*;
    let expected: [(&str, &str, HandName, &[Card]); 9] = [
        (
            "A♣ 9♦",
            "A♥ J♠ 6♣ K♦ 6♠",
            name(TwoPair, &[Ace, Six]),
            &cards::<1>("K♦"),
        ),
        (
            "6♥ 5♥",
            "A♥ J♠ 6♣ K♦ 6♠",
            name(ThreeOfAKind, &[Six]),
            &cards::<2>("A♥ K♦"),
        ),
        (
            "8♦ 3♥",
            "8♣ K♠ J♥ 7♦ 2♣",
            name(OnePair, &[Eight]),
            &cards::<3>("K♠ J♥ 7♦"),
        ),
        ("Q♦ 3♥", "8♣ K♠ J♥ 7♦ 2♣", name(HighCard, &[King]), &[]),
        (
            "6♥ 6♦",
            "A♥ J♠ 6♣ K♦ 6♠",
            name(FourOfAKind, &[Six]),
            &cards::<1>("A♥"),
        ),
        ("6♥ A♦", "A♥ J♠ 6♣ K♦ 6♠", name(FullHouse, &[Six, Ace]), &[]),
        ("9♥ 2♥", "A♥ J♥ 6♥ K♦ 6♠", name(Flush, &[Ace]), &[]),
        ("9♠ 8♦", "T♥ 7♥ 6♣ K♦ 2♠", name(Straight, &[Ten]), &[]),
        ("5♦ 9♥", "A♠ 2♦ 3♥ 4♣ K♦", name(Straight, &[Five]), &[]),
    ];
    for (own, board, expected, kickers) in expected {
        let hand = a_holding(own, board);
        let help = help_on(&hand, Seat::A, BettingRound::River);
        let best_five = made(&help).best_five;
        assert_eq!(best_five.name(), expected, "{own} on {board}");
        assert_eq!(best_five.kickers(), kickers, "{own} on {board}");
    }
}

/// Key, "The hand as each member can see it": "The pair is the highest pair of the board
/// ranks", and "both shared sixes join A's pair", which "everyone can use". The other rows are
/// author-derived from the same board: a jack is above B's six, and nothing on J 9 4 is above
/// a pair of kings.
#[test]
fn help_says_how_the_matching_ranks_stand_on_the_board() {
    let key = a_calls(key_deal());
    let kings = a_holding("K♣ K♦", "J♥ 9♠ 4♣ 4♦ 2♥");
    let matching = |rank, place, shared| MatchingRank {
        rank,
        place,
        shared,
    };
    let aces = matching(Rank::Ace, PlaceOnBoard::Highest, false);
    let expected = [
        (&key, Seat::A, BettingRound::Flop, vec![aces]),
        (&key, Seat::A, BettingRound::Turn, vec![aces]),
        (
            &key,
            Seat::A,
            BettingRound::River,
            vec![aces, matching(Rank::Six, PlaceOnBoard::Lower, true)],
        ),
        (
            &key,
            Seat::B,
            BettingRound::Flop,
            vec![matching(Rank::Six, PlaceOnBoard::Lower, false)],
        ),
        (&key, Seat::D, BettingRound::Flop, vec![]),
        (
            &kings,
            Seat::A,
            BettingRound::Turn,
            vec![
                matching(Rank::King, PlaceOnBoard::Above, false),
                matching(Rank::Four, PlaceOnBoard::Lower, true),
            ],
        ),
    ];
    for (hand, seat, round, expected) in expected {
        let help = help_on(hand, seat, round);
        assert_eq!(made(&help).matching_ranks, expected, "{seat:?} {round:?}");
    }
}

/// Key, "The hand as each member can see it": "On the turn K♦ replaces 6♣", "On the river both
/// shared sixes join A's pair", "The nine and jack drop out", "B sees the five displaced by the
/// king and then the arrival of a third six, C sees the eight displaced".
#[test]
fn help_says_what_the_latest_card_changed() {
    use BettingRound::{Flop, River, Turn};
    let hand = a_calls(key_deal());
    // What came in, what dropped out, and the category before when it changed.
    let expected = [
        (Seat::A, Turn, "K♦", "6♣", None),
        (Seat::A, River, "6♣ 6♠", "J♠ 9♦", Some(Category::OnePair)),
        (Seat::B, Turn, "K♦", "5♥", None),
        (Seat::B, River, "6♠", "J♠", Some(Category::OnePair)),
        (Seat::C, Turn, "K♦", "6♣", None),
        (Seat::C, River, "6♣ 6♠", "J♠ 8♣", Some(Category::OnePair)),
    ];
    for (seat, round, came_in, dropped_out, category_before) in expected {
        let help = help_on(&hand, seat, round);
        let change = made(&help).change.clone().unwrap();
        let latest = if round == Turn { "K♦" } else { "6♠" };
        assert_eq!(change.latest, cards::<1>(latest)[0]);
        assert_eq!(change.came_in, listed(came_in), "{seat:?} {round:?}");
        assert_eq!(
            change.dropped_out,
            listed(dropped_out),
            "{seat:?} {round:?}"
        );
        assert_eq!(
            change.category_before, category_before,
            "{seat:?} {round:?}"
        );
    }
    // The flop makes the first best five, so there is none for it to change.
    for seat in SEATS {
        assert_eq!(made(&help_on(&hand, seat, Flop)).change, None);
    }
}

/// Author-derived from "Explain what changed and which card dropped out". A deuce that no best
/// five uses changes nothing, and a second queen can only stand in for A's own.
#[test]
fn a_latest_card_that_adds_nothing_drops_nothing() {
    let hand = a_holding("A♣ Q♦", "A♥ K♠ K♣ 2♦ Q♥");
    for (round, came_in) in [(BettingRound::Turn, ""), (BettingRound::River, "Q♥")] {
        let change = made(&help_on(&hand, Seat::A, round))
            .change
            .clone()
            .unwrap();
        assert_eq!(change.came_in, listed(came_in));
        assert_eq!(change.dropped_out, []);
        assert_eq!(change.category_before, None);
    }
}

/// Any number of cards, such as "J♠ 9♦".
fn listed(text: &str) -> Vec<Card> {
    text.split_whitespace().flat_map(cards::<1>).collect()
}
