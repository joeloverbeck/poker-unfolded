//! Showdowns that the answer key does not reach. Every result here is author-derived from
//! "High-hand order" in the rules: its table of categories, and "compare the listed ranks in
//! order, stopping at the first difference".

use poker_unfolded::{AwardReason, BestFive, Category, Difference, Help, Rank, Seat};

use crate::support::{best_five, call_down, cards, staged, view};

/// The winner's best five, the loser's, and what decided it, when A and B check to the
/// showdown. A must win.
fn a_beats_b(a: &str, b: &str, board: &str) -> (BestFive, BestFive, Option<Difference>) {
    let mut evening = staged(Seat::A, &[(Seat::A, 200, a), (Seat::B, 32, b)], board);
    call_down(&mut evening);
    let settlement = view(&evening, Seat::A).settlement.unwrap();
    let [award] = &settlement.pots[0].awards[..] else {
        panic!("the pot was split");
    };
    assert_eq!(award.seat, Seat::A);
    let AwardReason::StrongestBestFive { best_five, against } = &award.reason else {
        panic!("no hands were compared");
    };
    let [rival] = against[..] else {
        panic!("A had one rival");
    };
    (*best_five, rival.best_five, rival.first_difference)
}

#[test]
fn each_category_beats_the_next() {
    use Category::*;
    // A's cards, B's cards, the board, A's best five, B's best five.
    let showdowns = [
        (
            ("J♠ T♠", "7♣ 2♦", "9♠ 8♠ 7♠ 7♦ 7♥"),
            (StraightFlush, "J♠ T♠ 9♠ 8♠ 7♠"),
            (FourOfAKind, "7♣ 7♠ 7♦ 7♥ 9♠"),
        ),
        (
            ("5♠ 5♦", "K♥ Q♣", "K♠ K♦ 5♣ 5♥ 2♠"),
            (FourOfAKind, "5♠ 5♦ 5♣ 5♥ K♠"),
            (FullHouse, "K♥ K♠ K♦ 5♣ 5♥"),
        ),
        (
            ("9♦ 2♣", "A♥ 3♥", "Q♥ 9♥ 4♥ 4♠ 9♣"),
            (FullHouse, "9♦ 9♥ 9♣ 4♥ 4♠"),
            (Flush, "A♥ Q♥ 9♥ 4♥ 3♥"),
        ),
        (
            ("6♣ 2♣", "Q♦ K♠", "J♣ T♣ 4♣ 8♦ 9♠"),
            (Flush, "J♣ T♣ 6♣ 4♣ 2♣"),
            (Straight, "K♠ Q♦ J♣ T♣ 9♠"),
        ),
        (
            ("5♦ 4♠", "K♠ K♣", "8♠ 7♦ 6♣ K♥ 2♣"),
            (Straight, "8♠ 7♦ 6♣ 5♦ 4♠"),
            (ThreeOfAKind, "K♠ K♣ K♥ 8♠ 7♦"),
        ),
        (
            ("2♠ 2♥", "A♦ Q♠", "A♠ Q♣ 9♦ 5♥ 2♦"),
            (ThreeOfAKind, "2♠ 2♥ 2♦ A♠ Q♣"),
            (TwoPair, "A♦ A♠ Q♠ Q♣ 9♦"),
        ),
        (
            ("5♣ 3♦", "A♦ K♣", "A♠ 9♣ 5♦ 3♥ 2♣"),
            (TwoPair, "5♣ 5♦ 3♦ 3♥ A♠"),
            (OnePair, "A♦ A♠ K♣ 9♣ 5♦"),
        ),
        (
            ("3♣ 2♠", "A♣ Q♦", "K♣ J♦ 8♠ 5♥ 3♦"),
            (OnePair, "3♣ 3♦ K♣ J♦ 8♠"),
            (HighCard, "A♣ K♣ Q♦ J♦ 8♠"),
        ),
    ];
    for ((a, b, board), (stronger, winning), (weaker, losing)) in showdowns {
        let expected = (
            best_five(stronger, winning),
            best_five(weaker, losing),
            Some(Difference::Category { stronger, weaker }),
        );
        assert_eq!(a_beats_b(a, b, board), expected);
    }
}

#[test]
fn within_a_category_the_first_different_rank_decides() {
    // A's cards, B's cards, the board, the first card that differs, and its two ranks. The
    // first is the comparison of the key's "Settlement": "On the turn the private nine and
    // eight were the first difference after the aces, king and jack."
    let showdowns = [
        (
            ("A♣ 9♦", "A♦ 8♣", "A♥ J♠ 6♣ K♦ 2♠"),
            4,
            Rank::Nine,
            Rank::Eight,
        ),
        // Three matching ranks count before the pair.
        (
            ("K♠ 3♥", "8♣ 2♦", "8♠ 8♦ K♣ K♥ 3♠"),
            0,
            Rank::King,
            Rank::Eight,
        ),
        // The lower pair counts before the kicker.
        (
            ("Q♠ 7♠", "Q♦ A♣", "Q♣ 7♥ 6♦ 6♠ 2♥"),
            2,
            Rank::Seven,
            Rank::Six,
        ),
        // Every card of a flush counts, also the last.
        (
            ("4♥ 2♠", "3♥ A♠", "K♥ J♥ 9♥ 6♥ 2♦"),
            4,
            Rank::Four,
            Rank::Three,
        ),
    ];
    for ((a, b, board), position, stronger, weaker) in showdowns {
        let (_, _, first_difference) = a_beats_b(a, b, board);
        let expected = Difference::Rank {
            position,
            stronger,
            weaker,
        };
        assert_eq!(first_difference, Some(expected));
    }
}

/// Author-derived from the table: the last rank of each category that "compare all five ranks", "then the kicker"
/// or "then two kickers" reaches. A straight has only "the highest rank of the sequence", and all five cards of a
/// full house match another. Issue #234 calls it "the lowest side card that could have decided".
#[test]
fn some_hands_have_a_last_card_that_could_have_decided() {
    let hands = [
        ("A♣ 7♦", "K♠ J♥ 9♣ 4♦ 2♠", Some("7♦")),
        ("K♠ Q♣", "K♥ 8♥ 3♠ 5♦ 2♥", Some("5♦")),
        ("A♣ 9♦", "A♥ J♠ 6♣ K♦ 6♠", Some("K♦")),
        ("6♥ 5♥", "A♥ J♠ 6♣ K♦ 6♠", Some("K♦")),
        ("5♦ 9♥", "A♠ 2♦ 3♥ 4♣ K♦", None),
        ("A♥ 9♥", "K♥ 8♥ 3♠ 5♦ 2♥", Some("2♥")),
        ("5♠ 5♦", "K♠ K♦ 5♣ 9♥ 2♠", None),
        ("5♠ 5♦", "K♠ K♦ 5♣ 5♥ 2♠", Some("K♠")),
        ("J♠ T♠", "9♠ 8♠ 7♠ 2♦ 3♥", None),
    ];
    for (own, board, last) in hands {
        let mut evening = staged(
            Seat::A,
            &[(Seat::A, 200, own), (Seat::B, 200, "2♣ 3♣")],
            board,
        );
        call_down(&mut evening);
        let help = Help::of(&view(&evening, Seat::A));
        let five = help.made_hand.expect("five cards").best_five;
        let last = last.map(|card| cards::<1>(card)[0]);
        assert_eq!(five.last_to_decide(), last, "{own} on {board}");
    }
}
