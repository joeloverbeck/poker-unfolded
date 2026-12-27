//! What help says one more board card could do: improve the best five, or be a danger that
//! turns a lead into a tie or a loss, or a tie into a loss, against the same possible holding.
//!
//! Every expected value is derived by hand from "High-hand order" in the rules and the
//! definitions of improvement and danger in `GLOSSARY.md`, with the order of examples from spec
//! #36, "The two answers in #29": "Prefer a card that does both, especially one that can produce
//! both a loss and a tie against different holdings previously behind. Prefer the lower rank
//! among equivalent examples."

use poker_unfolded::{
    Against, BettingRound, Card, Category, FirstDifference, Footing, Help, Holding, NextCard,
    NextCards, Rank, Seat, Unseen,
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

/// Whether `holding` names the two cards of `pair`.
fn names(holding: Holding, pair: &str) -> bool {
    let [one, other] = cards::<2>(pair);
    match holding {
        Holding::One(card) => covers(card, one) || covers(card, other),
        Holding::Two(first, second) => {
            (covers(first, one) && covers(second, other))
                || (covers(first, other) && covers(second, one))
        }
    }
}

fn next_cards(help: &Help) -> &NextCards {
    made(help)
        .next_cards
        .as_ref()
        .expect("a card is still to come")
}

/// The example for the next card `card`.
fn example<'a>(help: &'a Help, card: &str) -> &'a NextCard {
    let [card] = cards::<1>(card);
    let next = next_cards(help);
    let examples = next.lead.iter().chain(&next.others);
    let mut found = examples.filter(|example| covers(example.card, card));
    let first = found
        .next()
        .unwrap_or_else(|| panic!("no example covers {card:?}"));
    assert!(found.next().is_none(), "one example for each card");
    first
}

/// The group of `example` that moves the holding `pair` from `from` to `to`.
fn against<'a>(example: &'a NextCard, pair: &str, from: Footing, to: Footing) -> &'a Against {
    let mut groups = example.dangers.iter();
    let found = groups.find(|it| it.holdings.iter().any(|holding| names(*holding, pair)));
    let found = found.unwrap_or_else(|| panic!("no danger names {pair}: {example:?}"));
    assert_eq!((found.from, found.to), (from, to), "{pair}");
    found
}

/// The staged turn. A♣ 9♦ on A♥ J♠ 6♣ K♦ make A A K J 9 (key, "The hand as each member can see
/// it").
///
/// A six makes A A 6 6 K, two pair with both sixes on the board, so everyone could use it; the
/// jack and the nine drop out. Six-five makes 6 6 A K J now, behind A's aces, and three sixes
/// with it: a lead lost. Ace-seven makes A A K J 7 now, behind A's nine, and A A 6 6 K with it:
/// a lead turned into a tie. A queen, a ten, a jack and a king also improve A and lose a lead
/// and tie another, but the six is the lowest of them, so it leads. Ranks two to five, seven
/// and eight improve nothing and the nine loses no tie, so they come after.
#[test]
fn on_the_turn_a_six_gives_two_pair_yet_loses_to_six_five_and_ties_ace_seven() {
    let help = help_on(&a_calls(key_deal()), Seat::A, BettingRound::Turn);
    let help = &help;
    let next = next_cards(help);
    let [six] = &next.lead[..] else {
        panic!("one card leads: {:?}", next.lead)
    };
    assert_eq!(six.card, Unseen::Rank(Six));
    assert!(six.improves && six.everyone_can_use);
    assert_eq!(six.best_five.name(), name(TwoPair, &[Ace, Six]));
    assert_eq!(six.dropped_out, cards::<1>("9♦"));

    let lost = against(six, "6♥ 5♥", Footing::Lead, Footing::Loss);
    assert_eq!(lost.reason.makes, name(ThreeOfAKind, &[Six]));
    let tied = against(six, "A♠ 7♦", Footing::Lead, Footing::Tie);
    assert_eq!(tied.reason.makes, name(TwoPair, &[Ace, Six]));
    // Among names alike, the lower ranks come first.
    let leads_lost = six
        .dangers
        .iter()
        .find(|it| it.to == Footing::Loss)
        .unwrap();
    assert_eq!(
        leads_lost.holdings[0],
        Holding::Two(Unseen::Rank(Six), Unseen::Rank(Two))
    );
    // A six with a king already beats A: no danger names it.
    let six_king = six.dangers.iter().flat_map(|it| &it.holdings);
    assert!(!six_king.into_iter().any(|holding| names(*holding, "6♦ K♠")));

    // A queen makes A A K Q J, a higher kicker, and gives ten-two the straight A K Q J T.
    let queen = example(help, "Q♠");
    assert_eq!(queen.card, Unseen::Rank(Queen));
    assert!(queen.improves);
    assert_eq!(queen.best_five.name(), name(OnePair, &[Ace]));
    let straight = against(queen, "T♥ 2♣", Footing::Lead, Footing::Loss);
    assert_eq!(straight.reason.makes, name(Straight, &[Ace]));

    // Queen-ten is a straight now: a present threat, and no danger of any next card.
    let beaten_by = made(help).beaten_by.as_ref().unwrap();
    let queen_ten = beaten_by
        .iter()
        .find(|hand| hand.reason.makes == name(Straight, &[Ace]));
    let queen_ten = queen_ten.expect("a straight beats A now");
    assert!(queen_ten.holdings.iter().any(|h| names(*h, "Q♣ T♦")));
    for example in next.lead.iter().chain(&next.others) {
        let named = example.dangers.iter().flat_map(|it| &it.holdings);
        assert!(!named.into_iter().any(|holding| names(*holding, "Q♣ T♦")));
    }

    // A two improves nothing and loses the lead to king-two, now two pair against A's pair.
    let two = example(help, "2♦");
    assert!(!two.improves);
    against(two, "K♣ 2♥", Footing::Lead, Footing::Loss);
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
    let four = example(&help, "4♠");
    assert_eq!(four.card, Unseen::Rank(Four));
    assert!(!four.improves);
    assert_eq!(four.best_five, made(&help).best_five);
    let straight = against(four, "5♣ 6♥", Footing::Lead, Footing::Loss);
    assert_eq!(straight.reason.makes, name(Straight, &[Eight]));
}

/// Spec #36, "Dangers", second row: A♣ Q♦ against A♠ Q♠ on A♥ K♠ 7♠ 2♦. Both make A A K Q 7 now,
/// a tie; the 3♠ gives A♠ Q♠ the flush and leaves A as it is. Only the three of spades does
/// this, so the example names the card.
#[test]
fn a_danger_can_turn_a_tie_into_a_loss() {
    let help = help_on(
        &a_holding("A♣ Q♦", "A♥ K♠ 7♠ 2♦ 9♣"),
        Seat::A,
        BettingRound::Turn,
    );
    let three = example(&help, "3♠");
    assert_eq!(three.card, Unseen::Card(cards::<1>("3♠")[0]));
    assert!(!three.improves);
    let flush = against(three, "A♠ Q♠", Footing::Tie, Footing::Loss);
    assert_eq!(flush.reason.makes.category, Flush);
    // Another three makes no flush, so it is an example of its own, named by one of its cards.
    let other_three = example(&help, "3♣");
    assert_ne!(other_three, three);
}

/// Spec #36, "Dangers", third row: T♣ 2♥ against 4♣ 3♥ on 9♣ 8♥ 7♦ 6♠. A has the straight T 9 8 7
/// 6 now and 4♣ 3♥ has 9 8 7 6 4. A ten puts that straight on the board for both: a tie.
#[test]
fn a_danger_can_put_the_same_straight_on_the_board() {
    let help = help_on(
        &a_holding("T♣ 2♥", "9♣ 8♥ 7♦ 6♠ K♦"),
        Seat::A,
        BettingRound::Turn,
    );
    let ten = example(&help, "T♦");
    assert!(!ten.improves);
    let tied = against(ten, "4♣ 3♥", Footing::Lead, Footing::Tie);
    assert_eq!(tied.reason.makes, name(Straight, &[Ten]));
}

/// Author-derived from "High-hand order": T♣ 6♦ on 9♦ 2♠ 9♥ 5♥ make 9 9 T 6 5, ahead of 3♣ T♠
/// with 9 9 T 5 3. The 2♥ gives both 9 9 2 2 T, a tie, while T♥ 3♥ would make a heart flush. No
/// rank or suit then names the tens and threes alike, so each pair is named by its cards, the
/// one that the second reading found unnamed included.
#[test]
fn a_danger_named_by_cards_names_every_pair_it_stands_for() {
    let help = help_on(
        &a_holding("T♣ 6♦", "9♦ 2♠ 9♥ 5♥ 2♥"),
        Seat::A,
        BettingRound::Turn,
    );
    let two = example(&help, "2♥");
    for pair in ["3♣ T♠", "3♦ T♦", "3♠ T♦", "T♠ 3♦"] {
        let tied = against(two, pair, Footing::Lead, Footing::Tie);
        assert_eq!(tied.reason.makes, name(TwoPair, &[Nine, Two]));
    }
    let flush = against(two, "T♥ 3♥", Footing::Lead, Footing::Loss);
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
/// the last two make four twos, where it had twos full of sevens behind A. The lowest danger is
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
    let quads = against(two, "2♣ K♥", Footing::Lead, Footing::Loss);
    assert_eq!(quads.reason.makes, name(FourOfAKind, &[Two]));
}

/// "Higher pair, lower pair, then the kicker": with J♣ 4♠ on 9♥ 9♠ 4♦ 5♣ a five gives A
/// 9 9 5 5 J, and a queen with a two 9 9 5 5 Q. That is A's own two pair, and the queen decides over the jack.
/// A jack with a two plays the same five. With a two next, two twos make twos full of nines,
/// which is no two pair, so no side card decides.
#[test]
fn a_danger_with_the_same_made_hand_says_which_cards_decide() {
    let help = help_on(
        &a_holding("J♣ 4♠", "9♥ 9♠ 4♦ 5♣ K♦"),
        Seat::A,
        BettingRound::Turn,
    );
    let five = example(&help, "5♦");
    let queen = against(five, "Q♦ 2♣", Footing::Lead, Footing::Loss);
    assert_eq!(queen.reason.makes, name(TwoPair, &[Nine, Five]));
    let decides = FirstDifference {
        own: Jack,
        theirs: vec![Queen],
    };
    assert_eq!(queen.reason.first_difference, Some(decides));
    let level = against(five, "J♦ 2♣", Footing::Lead, Footing::Tie);
    assert_eq!(level.reason.first_difference, None);

    let two = example(&help, "2♦");
    let twos = against(two, "2♥ 2♠", Footing::Lead, Footing::Loss);
    assert_eq!(twos.reason.makes, name(FullHouse, &[Two, Nine]));
    assert_eq!(twos.reason.first_difference, None);
}

/// "Five cards of one suit": J♣ J♥ on Q♥ T♦ Q♦ lose the lead to any two diamonds when the king of
/// diamonds comes. The least they make is a king-high flush. With the ace of diamonds it is
/// ace-high, and jack-nine of diamonds are a straight flush. A king with a four makes kings and
/// queens over A's queens and jacks, whatever the suits.
#[test]
fn a_danger_says_whether_some_of_its_holdings_make_more() {
    let help = help_on(
        &a_holding("J♣ J♥", "Q♥ T♦ Q♦ 7♠ 8♠"),
        Seat::A,
        BettingRound::Flop,
    );
    let king = example(&help, "K♦");
    let flush = against(king, "5♦ 4♦", Footing::Lead, Footing::Loss);
    assert_eq!(flush.reason.makes, name(Flush, &[King]));
    assert!(flush.reason.some_make_more);
    let two_pair = against(king, "K♣ 4♠", Footing::Lead, Footing::Loss);
    assert_eq!(two_pair.reason.makes, name(TwoPair, &[King, Queen]));
    assert!(!two_pair.reason.some_make_more);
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
    let three = example(&help, "3♣");
    assert_eq!(three.card, Unseen::Rank(Three));
    let straight = against(three, "5♥ 4♣", Footing::Tie, Footing::Loss);
    assert_eq!(straight.reason.makes, name(Straight, &[Seven]));
    assert!(straight.reason.some_make_more);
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
