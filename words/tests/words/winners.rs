//! What stands above the board once a pot is awarded, and whose hand is named beside it.

use poker_unfolded::{
    Action, BetweenHands, Evening, Event, Seat, Seed, SubmissionBetweenHands, View,
};
use poker_words as words;

use super::support::{
    BOARD, DEAL, TO_THE_FLOP, TO_THE_RIVER_BY_80, at_88_then, plain, play, table_of, view_of, views,
};

fn lines(view: &View) -> Vec<String> {
    words::winners(view)
        .iter()
        .map(|line| plain(line))
        .collect()
}

/// The name, the line under it and the five cards.
fn hand(view: &View) -> Option<(String, String, String)> {
    let hand = words::winning_hand(view)?;
    let cards = hand.best_five.cards.map(|card| format!("{:?}", card.rank));
    Some((hand.name, hand.line, cards.join(" ")))
}

/// A raises all-in before the flop, and everybody else does the same as in `others`.
fn all_in(private_cards: [&str; 4], board: &str, others: [Action; 3]) -> Evening {
    let mut evening = table_of([200; 4], private_cards, board);
    // C and D call the big blind first.
    play(&mut evening, &[Action::Call, Action::Call]);
    play(&mut evening, &[Action::Raise { to: 200 }]);
    play(&mut evening, &others);
    evening
}

/// Key, "Settlement": "Side, 136 | A 68 + C 68 | A, C | 68 each" and "Main, 98 | A 32 + B 32 +
/// C 32 + D 2 | A, B, C | B 98". The side pot is settled first.
#[test]
fn each_pot_names_its_winners_as_it_is_awarded() {
    let evening = at_88_then(DEAL, &TO_THE_RIVER_BY_80);
    let awarded = views(&evening)
        .into_iter()
        .filter(|view| matches!(view.history.last(), Some(Event::PotAwarded(_))));
    let [side, main] = &awarded.collect::<Vec<_>>()[..] else {
        panic!("two pots");
    };
    assert_eq!(lines(side), ["You and Calla split 136 with two pair"]);
    let shared = hand(side).expect("a hand won it");
    assert_eq!(shared.0, "Two pair, shared");
    assert_eq!(shared.1, "you and Calla: two pair, aces and sixes");
    assert_eq!(shared.2, "Ace Ace Six Six King");
    let winners = words::winning_hand(side).expect("a hand won it").winners;
    let holds = |seat: Seat, card: &str| {
        let card = card.parse().expect("a card");
        winners[&seat].cards.contains(&card)
    };
    assert!(holds(Seat::A, "A♣") && !holds(Seat::A, "A♦"), "{winners:?}");
    assert!(holds(Seat::C, "A♦") && !holds(Seat::C, "A♣"), "{winners:?}");

    let both = [
        "You and Calla split 136 with two pair",
        "Bram wins 98 with three of a kind",
    ];
    assert_eq!(lines(main), both);
    let won = words::won(main);
    assert_eq!(won, [(Seat::A, 68), (Seat::B, 98), (Seat::C, 68)].into());
    let brams = hand(main).expect("a hand won it");
    assert_eq!(brams.0, "Bram\u{2019}s three of a kind");
    assert_eq!(brams.1, "three sixes");
}

/// Before the first pot is awarded nobody has won, also once the cards are shown.
#[test]
fn nobody_has_won_before_a_pot_is_awarded() {
    let evening = at_88_then(DEAL, &TO_THE_RIVER_BY_80);
    let mut before = views(&evening)
        .into_iter()
        .take_while(|view| !matches!(view.history.last(), Some(Event::PotAwarded(_))));
    assert!(before.all(|view| lines(&view).is_empty() && hand(&view).is_none()));
}

/// Author-derived: C raises to 10 before the flop, and everyone else folds. Spec #85, story
/// 58: "a win by folds explained without a word about better cards".
#[test]
fn a_win_by_folds_names_no_hand() {
    let mut evening = table_of([200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Raise { to: 10 }]);
    play(&mut evening, &[Action::Fold; 3]);
    let view = view_of(&evening);
    // C raised to 10, A put in 1 and B 2, and 8 went back.
    assert_eq!(lines(&view), ["Calla wins 5: everyone else folded"]);
    assert_eq!(hand(&view), None);
}

/// Author-derived: one member with the best hand takes every pot, which is one win.
#[test]
fn a_member_who_takes_every_pot_wins_once() {
    let mut evening = table_of(
        [200, 32, 100, 200],
        ["A♣ A♦", "6♥ 5♥", "K♣ 8♣", "7♣ 2♠"],
        BOARD,
    );
    play(&mut evening, &TO_THE_FLOP);
    // 2 from each of the four, 98 from A and from C, and 30 from B.
    play(
        &mut evening,
        &[
            Action::Bet { to: 98 },
            Action::Call,
            Action::Call,
            Action::Fold,
        ],
    );
    let view = view_of(&evening);
    assert_eq!(lines(&view), ["You win 234 with a full house"]);
    let yours = hand(&view).expect("a hand won it");
    assert_eq!(yours.0, "Your full house");
    assert_eq!(yours.1, "full house, aces and sixes");
}

/// Author-derived: the board alone is everyone's best five, so all four share.
#[test]
fn a_pot_that_everyone_shares_names_everyone() {
    let calls = [Action::Call; 3];
    let evening = all_in(
        ["2♥ 3♥", "2♣ 3♣", "4♥ 4♣", "5♥ 7♣"],
        "A♠ K♠ Q♠ J♠ T♠",
        calls,
    );
    let view = view_of(&evening);
    let expected = "You, Bram, Calla and Dorn split 800 with a straight flush";
    assert_eq!(lines(&view), [expected]);
}

/// Author-derived: no pair, so the highest card names the hand.
#[test]
fn a_win_with_no_pair_names_the_highest_card() {
    let calls = [Action::Call; 3];
    let evening = all_in(
        ["A♥ 3♥", "Q♣ 3♣", "J♥ 3♠", "T♥ 4♣"],
        "K♠ 9♦ 8♣ 6♦ 2♠",
        calls,
    );
    let view = view_of(&evening);
    assert_eq!(lines(&view), ["You win 800 with ace high"]);
    let yours = hand(&view).expect("a hand won it");
    assert_eq!(
        (yours.0.as_str(), yours.1.as_str()),
        ("Your high card", "ace high")
    );
}

/// Key, "Button movement": "If B leaves, C is due the big blind, B's former seat is the missing
/// small blind and A holds the button." When D and A then fold, nobody has matched a chip of C's,
/// so all of it goes back and there is no pot.
#[test]
fn a_big_blind_that_goes_back_whole_is_no_win() {
    let mut evening = table_of([200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Fold; 3]);
    let left = evening.submit_between_hands(SubmissionBetweenHands {
        after_hand: 1,
        seat: Seat::B,
        choice: BetweenHands::Leave,
    });
    left.expect("anybody can leave between hands");
    let dealt = evening.next_live_hand(Seed::recorded(1));
    dealt.expect("three are left");
    play(&mut evening, &[Action::Fold; 2]);
    let view = view_of(&evening);
    assert_eq!(
        lines(&view),
        ["Nobody called, so Calla gets the big blind back"]
    );
    assert_eq!(hand(&view), None);
}
