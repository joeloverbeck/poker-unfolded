//! What help says one more board card could do: improve the best five, or be a danger that
//! turns a lead into a tie or a loss, or a tie into a loss, against the same possible holding.
//!
//! Every expected value is derived by hand from "High-hand order" in the rules and the
//! definitions of improvement and danger in `GLOSSARY.md`. Whom an example names and the order of
//! the examples are issue #124's: one kind of rival each, a suit or a second card only where it
//! changes the result, and first a card that both improves the best five and is a danger, the
//! lowest of them.

use poker_unfolded::{
    Against, BettingRound, Card, Category, FirstDifference, Footing, Help, Holding, NextCard,
    NextCards, Only, Rank, Seat, Suit, Unseen,
};

use crate::key_hands::{a_calls, a_folds, a_holding, help_on, key_deals, made, name};
use crate::support::{cards, key_deal};

use Category::*;
use Rank::*;

fn covers(unseen: Unseen, card: Card) -> bool {
    match unseen {
        Unseen::Rank(rank) => card.rank == rank,
        Unseen::Suit(suit) => card.suit == suit,
        Unseen::Card(named) => card == named,
    }
}

/// Whether the rival of a danger can hold the two cards of `pair`.
fn names(against: &Against, pair: &str) -> bool {
    let [one, other] = cards::<2>(pair);
    let is_held = match against.holding {
        Holding::One(card) => covers(card, one) || covers(card, other),
        Holding::Two(first, second) => {
            (covers(first, one) && covers(second, other))
                || (covers(first, other) && covers(second, one))
        }
    };
    let higher = |than: Card, card: Card| card.suit == than.suit && card.rank > than.rank;
    is_held
        && match against.only {
            None => true,
            Some(Only::OfDifferentSuits) => one.suit != other.suit,
            Some(Only::NotOf(suit)) => one.suit != suit && other.suit != suit,
            Some(Only::HigherThan(than)) => higher(than, one) || higher(than, other),
        }
}

fn next_cards(help: &Help) -> &NextCards {
    made(help)
        .next_cards
        .as_ref()
        .expect("a card is still to come")
}

/// The examples that speak of the next card `card`, in order.
fn examples<'a>(help: &'a Help, card: &str) -> Vec<&'a NextCard> {
    let [card] = cards::<1>(card);
    let next = next_cards(help);
    let examples = next.lead.iter().chain(&next.others);
    let examples: Vec<&NextCard> = examples
        .filter(|example| covers(example.card, card) && !example.but.contains(&card))
        .collect();
    assert!(!examples.is_empty(), "no example covers {card:?}");
    examples
}

/// The dangers of the next card `card` that move the holding `pair` from `from` to `to`.
fn dangers<'a>(
    help: &'a Help,
    card: &str,
    pair: &str,
    (from, to): (Footing, Footing),
) -> Vec<&'a Against> {
    let examples = examples(help, card);
    let dangers = examples.iter().flat_map(|example| &example.dangers);
    dangers
        .filter(|it| (it.from, it.to) == (from, to) && names(it, pair))
        .collect()
}

/// The first of those dangers.
fn against<'a>(help: &'a Help, card: &str, pair: &str, way: (Footing, Footing)) -> &'a Against {
    let found = dangers(help, card, pair, way);
    let found = found.first().copied();
    found.unwrap_or_else(|| {
        panic!(
            "no danger of {card} names {pair}: {:?}",
            examples(help, card)
        )
    })
}

/// The staged turn. A♣ 9♦ on A♥ J♠ 6♣ K♦ make A A K J 9 (key, "The hand as each member can see
/// it").
///
/// A six makes A A 6 6 K, two pair with both sixes on the board, so everyone could use it; the
/// jack and the nine drop out. Whoever holds a six then has three of them at least: with a five
/// they are behind A's aces now, a lead lost, and with a king ahead already. An ace with a two
/// makes A A K J 6 now, behind A's nine, and A A 6 6 K with it: a lead turned into a tie. A ten, a
/// jack, a queen and a king also improve A and are dangers, but the six is the lowest of them, so
/// it leads. Ranks two to five, seven and eight improve nothing and the nine is higher.
#[test]
fn on_the_turn_a_six_gives_two_pair_yet_loses_to_a_six_and_ties_an_ace_and_a_two() {
    let help = help_on(&a_calls(key_deal()), Seat::A, BettingRound::Turn);
    let help = &help;
    let next = next_cards(help);
    let [six] = &next.lead[..] else {
        panic!("one card leads: {:?}", next.lead)
    };
    assert_eq!((six.card, &six.but[..]), (Unseen::Rank(Six), &[][..]));
    assert!(six.improves && six.everyone_can_use);
    assert_eq!(six.best_five.name(), name(TwoPair, &[Ace, Six]));
    assert_eq!(six.dropped_out, cards::<1>("9♦"));

    let lost = against(help, "6♠", "6♥ 5♥", (Footing::Lead, Footing::Loss));
    assert_eq!(lost.holding, Holding::One(Unseen::Rank(Six)));
    assert_eq!(lost.reason.makes, name(ThreeOfAKind, &[Six]));
    assert!(lost.reason.some_make_more);
    let tied = against(help, "6♠", "A♠ 2♦", (Footing::Lead, Footing::Tie));
    let ace_two = Holding::Two(Unseen::Rank(Ace), Unseen::Rank(Two));
    assert_eq!((tied.holding, tied.only), (ace_two, None));
    assert_eq!(tied.reason.makes, name(TwoPair, &[Ace, Six]));

    // A queen makes A A K Q J, a higher kicker, and gives a ten the straight A K Q J T.
    let queen = examples(help, "Q♠")[0];
    assert_eq!(queen.card, Unseen::Rank(Queen));
    assert!(queen.improves);
    assert_eq!(queen.best_five.name(), name(OnePair, &[Ace]));
    let straight = against(help, "Q♠", "T♥ 2♣", (Footing::Lead, Footing::Loss));
    assert_eq!(straight.holding, Holding::One(Unseen::Rank(Ten)));
    assert_eq!(straight.reason.makes, name(Straight, &[Ace]));

    // Queen-ten is a straight now: a present threat, and no next card is a danger for it alone.
    let beaten_by = made(help).beaten_by.as_ref().unwrap();
    let queen_ten = beaten_by
        .iter()
        .find(|hand| hand.reason.makes == name(Straight, &[Ace]));
    let queen_ten = queen_ten.expect("a straight beats A now");
    let alone = Holding::Two(Unseen::Rank(Queen), Unseen::Rank(Ten));
    assert_eq!(queen_ten.holdings, [alone]);
    for example in next.lead.iter().chain(&next.others) {
        assert!(example.dangers.iter().all(|it| it.holding != alone));
    }

    // A two improves nothing and loses the lead to two twos, now a pair below A's.
    assert!(examples(help, "2♦").iter().all(|two| !two.improves));
    let twos = against(help, "2♦", "2♥ 2♣", (Footing::Lead, Footing::Loss));
    assert_eq!(twos.reason.makes, name(ThreeOfAKind, &[Two]));
}

/// Spec #36, "Dangers", first row: A♣ K♦ on A♥ 8♠ 7♦ Q♣. A four leaves A A K Q 8 as it is, and
/// six-five, high card now, makes the eight-high straight 8 7 6 5 4.
#[test]
fn a_danger_can_leave_the_best_five_unchanged() {
    let help = help_on(
        &a_holding("A♣ K♦", "A♥ 8♠ 7♦ Q♣ 2♥"),
        Seat::A,
        BettingRound::Turn,
    );
    let four = examples(&help, "4♠")[0];
    assert_eq!(four.card, Unseen::Rank(Four));
    assert!(!four.improves);
    assert_eq!(four.best_five, made(&help).best_five);
    let straight = against(&help, "4♠", "5♣ 6♥", (Footing::Lead, Footing::Loss));
    assert_eq!(straight.reason.makes, name(Straight, &[Eight]));
}

/// Spec #36, "Dangers", second row: A♣ Q♦ against A♠ Q♠ on A♥ K♠ 7♠ 2♦. Both make A A K Q 7 now,
/// a tie; the 3♠ gives A♠ Q♠ the flush and leaves A as it is. Every other spade gives them the flush
/// too, and no other three does, so the example is of the spades.
#[test]
fn a_danger_can_turn_a_tie_into_a_loss() {
    let help = help_on(
        &a_holding("A♣ Q♦", "A♥ K♠ 7♠ 2♦ 9♣"),
        Seat::A,
        BettingRound::Turn,
    );
    assert!(examples(&help, "3♠").iter().all(|three| !three.improves));
    let lost = (Footing::Tie, Footing::Loss);
    let flush = against(&help, "3♠", "A♠ Q♠", lost);
    assert_eq!(flush.reason.makes.category, Flush);
    let of_spades = examples(&help, "3♠")
        .into_iter()
        .find(|example| example.dangers.contains(flush));
    assert_eq!(of_spades.unwrap().card, Unseen::Suit(Suit::Spades));
    assert_eq!(dangers(&help, "9♠", "A♠ Q♠", lost), [flush]);
    assert!(dangers(&help, "3♣", "A♠ Q♠", lost).is_empty());
}

/// Spec #36, "Dangers", third row: T♣ 2♥ on 9♣ 8♥ 7♦ 6♠ has the straight T 9 8 7 6 now, and two
/// twos are a pair, 2 2 9 8 7. A ten puts that straight on the board for both: a tie.
#[test]
fn a_danger_can_put_the_same_straight_on_the_board() {
    let help = help_on(
        &a_holding("T♣ 2♥", "9♣ 8♥ 7♦ 6♠ K♦"),
        Seat::A,
        BettingRound::Turn,
    );
    assert!(examples(&help, "T♦").iter().all(|ten| !ten.improves));
    let tied = against(&help, "T♦", "2♣ 2♦", (Footing::Lead, Footing::Tie));
    assert_eq!(tied.reason.makes, name(Straight, &[Ten]));
}

/// Issue #124, "What is wrong": T♣ 6♦ on 9♦ 2♠ 9♥ 5♥ make 9 9 T 6 5, ahead of a ten and a three
/// with 9 9 T 5 3. A two gives both 9 9 2 2 T, a tie. With the two of hearts, though, the ten and
/// the three of hearts are a flush with the nine, the five and the two: T 9 5 3 2.
#[test]
fn a_tie_that_one_suit_would_break_is_of_cards_of_different_suits() {
    let help = help_on(
        &a_holding("T♣ 6♦", "9♦ 2♠ 9♥ 5♥ 2♥"),
        Seat::A,
        BettingRound::Turn,
    );
    let tie = (Footing::Lead, Footing::Tie);
    for pair in ["3♣ T♠", "3♠ T♦", "T♠ 3♦"] {
        let tied = against(&help, "2♥", pair, tie);
        assert_eq!(tied.only, Some(Only::OfDifferentSuits));
        assert_eq!(tied.reason.makes, name(TwoPair, &[Nine, Two]));
    }
    assert!(dangers(&help, "2♥", "T♥ 3♥", tie).is_empty());
    let flush = against(&help, "2♥", "T♥ 3♥", (Footing::Lead, Footing::Loss));
    assert_eq!(flush.reason.makes.category, Flush);
}

/// Spec #36, "Dangers", last row: A♠ K♠ on Q♠ J♠ T♠ is a royal flush. Nothing beats or ties it
/// and nothing improves it, so no next card is an example.
#[test]
fn no_card_is_a_danger_to_a_royal_flush() {
    let help = help_on(
        &a_holding("A♠ K♠", "Q♠ J♠ T♠ 3♦ 2♣"),
        Seat::A,
        BettingRound::Flop,
    );
    let next = next_cards(&help);
    assert_eq!(next.lead, []);
    assert_eq!(next.others, []);
}

/// 7♣ 7♦ on 7♥ 2♠ 2♦ is a full house, sevens full of twos. Only the last seven improves it, to
/// four sevens, and no holding can then catch up. A two improves nothing and lets a rival with
/// the last two make four twos, where it had three twos behind A. The lowest danger is
/// that two, so the examples lead with the seven and then the two.
#[test]
fn separate_cards_lead_when_none_does_both() {
    let help = help_on(
        &a_holding("7♣ 7♦", "7♥ 2♠ 2♦ 9♣ 4♥"),
        Seat::A,
        BettingRound::Flop,
    );
    let next = next_cards(&help);
    let [seven, two] = &next.lead[..] else {
        panic!("two cards lead: {:?}", next.lead)
    };
    assert_eq!(seven.card, Unseen::Rank(Seven));
    assert!(seven.improves && seven.dangers.is_empty());
    assert_eq!(seven.best_five.name(), name(FourOfAKind, &[Seven]));
    assert_eq!(two.card, Unseen::Rank(Two));
    assert!(!two.improves);
    let quads = against(&help, "2♥", "2♣ K♥", (Footing::Lead, Footing::Loss));
    assert_eq!(quads.reason.makes, name(FourOfAKind, &[Two]));
}

/// "Higher pair, lower pair, then the kicker": with J♣ 4♠ on 9♥ 9♠ 4♦ 5♣ a five gives A
/// 9 9 5 5 J, and a queen with a two 9 9 5 5 Q. That is A's own two pair, and the queen decides over
/// the jack, or a king or an ace beside her. A jack with a two plays the same five as A. With a two
/// next, two twos make twos full of nines, which is no two pair, so no side card decides.
#[test]
fn a_danger_with_the_same_made_hand_says_which_cards_decide() {
    let help = help_on(
        &a_holding("J♣ 4♠", "9♥ 9♠ 4♦ 5♣ K♦"),
        Seat::A,
        BettingRound::Turn,
    );
    let queen = against(&help, "5♦", "Q♦ 2♣", (Footing::Lead, Footing::Loss));
    assert_eq!(queen.holding, Holding::One(Unseen::Rank(Queen)));
    assert_eq!(queen.reason.makes, name(TwoPair, &[Nine, Five]));
    let decides = FirstDifference {
        own: Jack,
        theirs: vec![Ace, King, Queen],
    };
    assert_eq!(queen.reason.first_difference, Some(decides));
    let level = against(&help, "5♦", "J♦ 2♣", (Footing::Lead, Footing::Tie));
    assert_eq!(level.reason.first_difference, None);

    let twos = against(&help, "2♦", "2♥ 2♠", (Footing::Lead, Footing::Loss));
    assert_eq!(twos.reason.makes, name(FullHouse, &[Two, Nine]));
    assert_eq!(twos.reason.first_difference, None);
}

/// "Five cards of one suit": J♣ J♥ on Q♥ T♦ Q♦ lose the lead to any two diamonds when a diamond
/// comes. Which flush that is goes with the diamond, so its ranks are left open. The king of
/// diamonds also gives A a higher side card, so it is told by itself: the flush is king-high at
/// least, and jack-nine of diamonds are a straight flush. With any king an ace and a jack are the
/// straight A K Q J T, and with that of diamonds the ace and the jack of diamonds a straight flush.
/// Two fours with another four make fours full of queens and never more.
#[test]
fn a_danger_says_whether_some_of_its_holdings_make_more() {
    let help = help_on(
        &a_holding("J♣ J♥", "Q♥ T♦ Q♦ 7♠ 8♠"),
        Seat::A,
        BettingRound::Flop,
    );
    for (card, ranks) in [("6♦", &[][..]), ("K♦", &[King])] {
        let flush = against(&help, card, "5♦ 4♦", (Footing::Lead, Footing::Loss));
        assert_eq!(flush.reason.makes, name(Flush, ranks), "{card}");
        assert!(flush.reason.some_make_more);
    }
    let straight = against(&help, "K♦", "A♣ J♠", (Footing::Lead, Footing::Loss));
    assert_eq!(straight.reason.makes, name(Straight, &[Ace]));
    assert!(straight.reason.some_make_more);
    let fours = against(&help, "4♣", "4♥ 4♠", (Footing::Lead, Footing::Loss));
    assert_eq!(fours.reason.makes, name(FullHouse, &[Four, Queen]));
    assert!(!fours.reason.some_make_more);
}

/// "Five cards of one suit": 5♦ 2♠ on 6♣ 7♠ A♠ A♦ tie five-four now, both with A A 7 6 5, and
/// lose to it with any three, a straight from seven to three. With the three of spades, the five
/// and four of spades make five spades with the ace and the seven: a flush. Every other three does
/// the same but for that, so the threes are one example, and it says that some of those holdings
/// would make more.
#[test]
fn cards_of_one_rank_stay_one_example_when_one_suit_lets_a_holding_make_more() {
    let help = help_on(
        &a_holding("5♦ 2♠", "6♣ 7♠ A♠ A♦ K♥"),
        Seat::A,
        BettingRound::Turn,
    );
    let straight = against(&help, "3♣", "5♥ 4♣", (Footing::Tie, Footing::Loss));
    assert_eq!(straight.reason.makes, name(Straight, &[Seven]));
    assert!(straight.reason.some_make_more);
    for three in ["3♣", "3♠"] {
        let mut examples = examples(&help, three).into_iter();
        let of_threes = examples.find(|example| example.dangers.contains(straight));
        assert_eq!(of_threes.unwrap().card, Unseen::Rank(Three));
    }
}

/// The rules: "Once the river arrives, stop proposing future draws", and after A folds there is
/// no lead or tie left to lose (the key, "If A folds instead": "A has folded, has no wagering
/// choices or eligibility").
#[test]
fn no_next_card_on_the_river_or_after_a_fold() {
    let called = a_calls(key_deal());
    let river = help_on(&called, Seat::A, BettingRound::River);
    assert_eq!(made(&river).next_cards, None);
    let folded = help_on(&a_folds(key_deal()), Seat::A, BettingRound::Turn);
    assert_eq!(made(&folded).next_cards, None);
}

/// The rules, "House information boundary": the key's three deals differ only in cards A cannot
/// see, and so does a deal with other rivals' cards and another river. A's whole help on the
/// flop and the turn is the same in all of them, and a turn card A can see changes it.
#[test]
fn the_next_cards_are_the_same_whatever_a_cannot_see() {
    let other_river = a_holding("A♣ 9♦", "A♥ J♠ 6♣ K♦ 2♣");
    for round in [BettingRound::Flop, BettingRound::Turn] {
        let helps = key_deals().map(|deal| help_on(&a_calls(deal), Seat::A, round));
        assert!(helps.iter().all(|help| *help == helps[0]));
        assert_eq!(help_on(&other_river, Seat::A, round), helps[0]);
        assert!(made(&helps[0]).next_cards.is_some());
    }
    let other_turn = a_holding("A♣ 9♦", "A♥ J♠ 6♣ Q♦ 6♠");
    let turn = help_on(&a_calls(key_deal()), Seat::A, BettingRound::Turn);
    let changed = help_on(&other_turn, Seat::A, BettingRound::Turn);
    assert_ne!(made(&changed).next_cards, made(&turn).next_cards);
}
