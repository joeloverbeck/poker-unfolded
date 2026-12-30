//! The kinds of hand that help shows as beating the member now. A kind is one category of the order
//! of hands, and the member's own made hand with a better side card is one apart from any other in
//! its category. Issue #133: on the flop and the turn "the strongest kind of hand that beats the
//! owner's, and the one just above it". Issue #216: on the river and after a fold "the strongest kind
//! and the three kinds just above the owner's hand, the strongest first". What a rival makes is
//! author-derived from "High-hand order" in the rules.

use poker_unfolded::{
    BettingRound, Category, FirstDifference, Help, Holding, HoldingsThatBeat, Rank, Seat, Standing,
    Suit, ThreatKind, Unseen,
};

use crate::key_hands::{a_calls, a_folds, a_holding, everyone_folds_to_b, help_on, made, name};
use crate::support::{cards, key_deal, view};

use BettingRound::{Flop, River, Turn};
use Category::*;
use Rank::*;

fn both(one: Rank, other: Rank) -> Holding {
    Holding::Two(Unseen::Rank(one), Unseen::Rank(other))
}

fn two(rank: Rank) -> Holding {
    both(rank, rank)
}

fn one(rank: Rank) -> Holding {
    Holding::One(Unseen::Rank(rank))
}

/// A kind other than the member's own made hand. It has no ranks where its holdings make several
/// made hands of the category.
fn kind(category: Category, ranks: &[Rank], holdings: &[Holding]) -> ThreatKind {
    ThreatKind {
        makes: name(category, ranks),
        some_make_more: false,
        holdings: vec![HoldingsThatBeat {
            first_difference: None,
            holdings: holdings.to_vec(),
        }],
    }
}

/// The same, where some of the holdings make more than that.
fn at_least(mut threat: ThreatKind) -> ThreatKind {
    threat.some_make_more = true;
    threat
}

/// The member's own made hand, and for each card of theirs the higher ranks that beat it and the
/// holdings that have one.
fn like_yours(
    category: Category,
    ranks: &[Rank],
    beaten: &[(Rank, &[Rank], &[Holding])],
) -> ThreatKind {
    let beaten = beaten.iter().map(|(own, theirs, holdings)| {
        let first_difference = FirstDifference {
            own: *own,
            theirs: theirs.to_vec(),
        };
        HoldingsThatBeat {
            first_difference: Some(first_difference),
            holdings: holdings.to_vec(),
        }
    });
    ThreatKind {
        makes: name(category, ranks),
        some_make_more: false,
        holdings: beaten.collect(),
    }
}

fn threats(help: &Help) -> &[ThreatKind] {
    let threats = made(help).threat_kinds.as_deref();
    threats.expect("a rival could still hold anything")
}

/// What help shows while A holds `own` on the board as `round` leaves it.
fn threats_to(own: &str, board: &str, round: BettingRound) -> Vec<ThreatKind> {
    threats(&help_on(&a_holding(own, board), Seat::A, round)).to_vec()
}

/// The ticket's worked cases on the flop and the turn. A♣ 9♦ on A♥ J♠ 6♣ K♦ is A A K J 9: A K Q J 10
/// is five in a row, a queen beside the ace is above the jack, and a ten above the nine. 10♠ 3♠ on
/// 10♦ 8♠ 2♠ is 10 10 8 3 2, where three board cards of three suits and ranks far apart leave no
/// flush or straight. 8♦ 9♦ on 8♠ A♥ 3♣ A♦ is A A 8 8 9.
#[test]
fn on_the_flop_and_the_turn_the_strongest_kind_and_the_one_just_above_yours_are_shown() {
    assert_eq!(
        threats_to("A♣ 9♦", "A♥ J♠ 6♣ K♦ 4♠", Turn),
        [
            kind(Straight, &[Ace], &[both(Queen, Ten)]),
            like_yours(
                OnePair,
                &[Ace],
                &[
                    (Jack, &[Queen], &[both(Ace, Queen)]),
                    (Nine, &[Ten], &[both(Ace, Ten)]),
                ]
            ),
        ]
    );
    let with_a_ten = |rank| match rank {
        Nine | Seven | Six | Five | Four => both(Ten, rank),
        higher => both(higher, Ten),
    };
    let over_the_eight = [Ace, King, Queen, Jack, Nine];
    let over_the_three = [Seven, Six, Five, Four];
    assert_eq!(
        threats_to("T♠ 3♠", "T♦ 8♠ 2♠ K♥ 5♦", Flop),
        [
            kind(ThreeOfAKind, &[], &[two(Ten), two(Eight), two(Two)]),
            like_yours(
                OnePair,
                &[Ten],
                &[
                    (Eight, &over_the_eight, &over_the_eight.map(with_a_ten)),
                    (Three, &over_the_three, &over_the_three.map(with_a_ten)),
                ]
            ),
        ]
    );
    let over_the_nine = [King, Queen, Jack, Ten];
    let with_an_eight = over_the_nine.map(|rank| both(rank, Eight));
    assert_eq!(
        threats_to("8♦ 9♦", "8♠ A♥ 3♣ A♦ 2♠", Turn),
        [
            kind(FourOfAKind, &[Ace], &[two(Ace)]),
            like_yours(
                TwoPair,
                &[Ace, Eight],
                &[(Nine, &over_the_nine, &with_an_eight)]
            ),
        ]
    );
}

/// The ticket's worked cases: "ace-high is royal flush", which nothing beats, and the river of the
/// first hand, which "has four". Any two of the board's five ranks make two pair there.
#[test]
fn on_the_river_all_kinds_are_shown_where_there_are_four_or_fewer() {
    assert_eq!(threats_to("A♠ K♠", "Q♠ J♠ T♠ 2♦ 3♦", Flop), []);
    let on_the_board = [Ace, King, Jack, Six, Four];
    let mut any_two = Vec::new();
    for (place, high) in on_the_board.iter().enumerate() {
        any_two.extend(
            on_the_board[place + 1..]
                .iter()
                .map(|low| both(*high, *low)),
        );
    }
    assert_eq!(
        threats_to("A♣ 9♦", "A♥ J♠ 6♣ K♦ 4♠", River),
        [
            kind(Straight, &[Ace], &[both(Queen, Ten)]),
            kind(ThreeOfAKind, &[], &on_the_board.map(two)),
            kind(TwoPair, &[], &any_two),
            like_yours(
                OnePair,
                &[Ace],
                &[
                    (Jack, &[Queen], &[both(Ace, Queen)]),
                    (Nine, &[Ten], &[both(Ace, Ten)]),
                ]
            ),
        ]
    );
}

/// Key, "The hand as each member can see it": "A six in a rival's hand gives at least three sixes."
/// A holds aces and sixes on A♥ J♠ 6♣ K♦ 6♠, and five kinds beat them. The strongest stays, and so do
/// the three just above A's hand. The full house between them gives way. An ace with a king or a jack
/// makes a higher two pair, since both stand above the sixes.
#[test]
fn of_five_kinds_the_strongest_and_the_three_just_above_yours_are_shown() {
    let on_the_river = help_on(&a_calls(key_deal()), Seat::A, River);
    let higher = [both(Ace, King), both(Ace, Jack)];
    assert_eq!(
        threats(&on_the_river),
        [
            kind(FourOfAKind, &[Six], &[two(Six)]),
            kind(Straight, &[Ace], &[both(Queen, Ten)]),
            at_least(kind(ThreeOfAKind, &[Six], &[one(Six)])),
            kind(TwoPair, &[], &higher),
        ]
    );
}

/// The same category can hold two kinds. A's flush is king-high, and the queen in it is their own. The
/// ace of hearts is in a higher flush whatever heart comes beside it. Nothing else on this board
/// makes a flush above A's, because no unseen heart lies between the king and the queen.
#[test]
fn a_higher_hand_of_your_category_is_a_kind_of_its_own() {
    let [ace] = cards("A♥");
    let ace_and_a_heart = Holding::Two(Unseen::Card(ace), Unseen::Suit(Suit::Hearts));
    assert_eq!(
        threats_to("Q♥ 5♥", "K♥ 8♥ 3♥ 2♣ 9♣", Flop),
        [kind(Flush, &[Ace], &[ace_and_a_heart])]
    );
    // With a jack in place of the queen, a rival's queen is the first card that differs. Beside the ace
    // of hearts it makes the ace-high flush.
    let [queen] = cards("Q♥");
    let queen_and_a_heart = Holding::Two(Unseen::Card(queen), Unseen::Suit(Suit::Hearts));
    assert_eq!(
        threats_to("J♥ 5♥", "K♥ 8♥ 3♥ 2♣ 9♣", Flop),
        [
            kind(Flush, &[Ace], &[ace_and_a_heart]),
            at_least(like_yours(
                Flush,
                &[King],
                &[(Jack, &[Queen], &[queen_and_a_heart])]
            )),
        ]
    );
}

/// On K♠ K♥ 5♦ 5♣ 2♠ A's seven is the fifth card. An eight would beat it with the same two pair, and
/// two eights make a higher one, kings and eights, with a five beside it. So do two sixes, which
/// stand above the board's fives. A card on the way to one kind is never missing from the other.
#[test]
fn a_card_that_beats_your_side_card_can_make_a_higher_hand_with_another() {
    let above_the_seven = [Ace, Queen, Jack, Ten, Nine, Eight];
    let higher_pairs = [Ace, Queen, Jack, Ten, Nine, Eight, Seven, Six];
    let shown = threats_to("7♦ 3♣", "K♠ K♥ 5♦ 5♣ 2♠", River);
    assert_eq!(shown.len(), 4);
    assert_eq!(
        shown[2..],
        [
            kind(TwoPair, &[], &higher_pairs.map(two)),
            at_least(like_yours(
                TwoPair,
                &[King, Five],
                &[(Seven, &above_the_seven, &above_the_seven.map(one))]
            )),
        ]
    );
}

/// 10♣ 6♦ on A♥ 8♠ 3♣ is A 10 8 6 3. A king, a queen or a jack is above the ten, beside whatever
/// other card. A ten with a nine is A 10 9 8 3, and one with a seven A 10 8 7 3.
#[test]
fn each_card_of_yours_that_is_beaten_has_its_own_holdings() {
    let above_the_ten = [King, Queen, Jack];
    let own = like_yours(
        HighCard,
        &[Ace],
        &[
            (Ten, &above_the_ten, &above_the_ten.map(one)),
            (Eight, &[Nine], &[both(Ten, Nine)]),
            (Six, &[Seven], &[both(Ten, Seven)]),
        ],
    );
    let shown = threats_to("T♣ 6♦", "A♥ 8♠ 3♣ K♦ 2♠", Flop);
    // Two kings, or a king with an ace, make more than ace high.
    assert_eq!(shown.last(), Some(&at_least(own)));
}

/// "From the flop on after a fold, up to four kinds." On A♥ J♠ 6♣ three beat A♣ 9♦: three of a kind,
/// two pair, and a pair of aces with a king or a queen above the jack or a ten above the nine.
#[test]
fn after_a_fold_the_kinds_are_chosen_as_on_the_river() {
    let folded = a_folds(key_deal());
    let mut boards = Vec::new();
    for moment in folded.moments() {
        let view = folded.evening.view_at(Seat::A, moment).unwrap();
        let help = Help::of(&view);
        let folded = matches!(help.standing, Standing::Folded);
        let Some(shown) = help.made_hand.and_then(|made| made.threat_kinds) else {
            continue;
        };
        let categories: Vec<_> = shown.iter().map(|it| it.makes.category).collect();
        boards.push((view.board.len(), folded, categories));
    }
    boards.dedup();
    assert_eq!(
        boards,
        [
            (3, false, vec![ThreeOfAKind, OnePair]),
            (3, true, vec![ThreeOfAKind, TwoPair, OnePair]),
            (4, true, vec![Straight, ThreeOfAKind, TwoPair, OnePair]),
            (5, true, vec![FourOfAKind, Straight, ThreeOfAKind, TwoPair]),
        ]
    );
}

/// "An unshown hand stays unshown", and once nobody conceals a card nothing is left to guess at.
#[test]
fn there_are_no_threats_once_no_rival_holds_concealed_cards() {
    let hand = a_calls(key_deal());
    let shown = Help::of(&view(&hand.evening, Seat::A));
    assert_eq!(made(&shown).threat_kinds, None);
    let before_the_flop = Help::of(&view(&everyone_folds_to_b().evening, Seat::A));
    assert_eq!(before_the_flop.made_hand, None);
}
