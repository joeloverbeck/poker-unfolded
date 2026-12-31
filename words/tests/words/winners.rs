//! The headline at the end of a hand, and the cards that are edged in gold.

use poker_unfolded::{
    Action, BetweenHands, Evening, Event, Seat, Seed, SubmissionBetweenHands, View,
};
use poker_words as words;

use super::support::{
    BOARD, DEAL, TO_THE_FLOP, TO_THE_RIVER_BY_80, at_88_then, play, table_of, view_of, views,
    with_the_button_at,
};

/// The cards that won, of each winner in the order of their seats.
fn won_with(view: &View) -> Option<Vec<(Seat, String)>> {
    let fives = words::winning_fives(view)?.into_iter();
    let cards = fives.map(|(seat, five)| (seat, five.cards.map(words::mark).join(" ")));
    Some(cards.collect())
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
/// C 32 + D 2 | A, B, C | B 98". The side pot is settled first. Spec #229: "The headline comes once the
/// middle is empty."
#[test]
fn the_headline_comes_once_every_pot_is_won() {
    let views = views(&at_88_then(DEAL, &TO_THE_RIVER_BY_80));
    let [before @ .., shown, side, main] = &views[..] else {
        panic!("a whole hand");
    };
    for view in before.iter().chain([shown]) {
        assert!(words::headline(view).is_empty() && won_with(view).is_none());
    }
    assert!(matches!(side.history.last(), Some(Event::PotAwarded(_))));
    assert!(words::headline(side).is_empty());
    let both = [
        "Bram wins 98 with three of a kind",
        "You and Calla split 136",
    ];
    assert_eq!(words::headline(main), both);

    // Each of those who share a pot has aces of their own.
    let shared = [
        (Seat::A, "A♣ A♥ 6♣ 6♠ K♦".to_owned()),
        (Seat::C, "A♦ A♥ 6♣ 6♠ K♦".to_owned()),
    ];
    assert_eq!(won_with(side), Some(shared.into()));
    let sixes = [(Seat::B, "6♥ 6♣ 6♠ A♥ K♦".to_owned())];
    assert_eq!(won_with(main), Some(sixes.into()));
}

/// Issue #233: "Two winners have a line each." The hand of `moment-two-winners.jpg` in round 8, whose board has
/// "Casimir wins 240 with a flush" above "Hedvig wins 190: queen beats jack". The flush can't win the side pot.
#[test]
fn two_winners_have_a_line_each() {
    let dealt = ["8♠ 7♠", "K♦ J♣", "K♠ Q♣", "A♥ 9♥"];
    let mut evening = table_of([235, 310, 260, 60], dealt, "K♥ 8♥ 3♠ 5♦ 2♥");
    let before_the_flop = [
        Action::Call,
        Action::Raise { to: 60 },
        Action::Call,
        Action::Call,
        Action::Call,
    ];
    let on_the_flop = [
        Action::Check,
        Action::Bet { to: 30 },
        Action::Call,
        Action::Call,
    ];
    let on_the_turn = [
        Action::Check,
        Action::Bet { to: 50 },
        Action::Call,
        Action::Fold,
    ];
    play(&mut evening, &before_the_flop);
    play(&mut evening, &on_the_flop);
    play(&mut evening, &on_the_turn);
    play(&mut evening, &[Action::Check, Action::Check]);
    let both = [
        "Dorn wins 240 with a flush",
        "Calla wins 190: queen beats jack",
    ];
    assert_eq!(words::headline(&view_of(&evening)), both);
}

/// Issue #233: "Whoever wins several pots alone has one line with the whole sum."
#[test]
fn a_member_who_takes_every_pot_has_one_line() {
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
    assert_eq!(words::headline(&view_of(&evening)), ["You win 234"]);
}

/// Spec #229: "The best rival who could win this pot had the same kind", and "What decided is the first
/// difference that the game reports. Pairs and larger groups are plural ('kings beat eights'), and side cards
/// are single." You and Bram put in 200 each, and the other two 2 each.
#[test]
fn the_headline_says_what_decided_between_two_hands_of_one_kind() {
    for (yours, brams, board, decided) in [
        // A pair, by its rank and by a side card
        ("K♣ 9♦", "8♠ T♣", "K♥ 8♥ 3♠ 5♦ 2♥", "kings beat eights"),
        ("K♣ Q♦", "K♠ J♣", "K♥ 8♥ 3♠ 5♦ 2♠", "queen beats jack"),
        // Two pair, by the lower one
        ("K♣ 6♦", "K♠ 4♣", "K♥ 6♥ 4♠ 9♦ 2♠", "sixes beat fours"),
        // Three of a kind, a straight and a flush
        ("8♣ Q♦", "8♠ T♣", "8♥ 8♦ 3♠ 5♦ 2♠", "queen beats ten"),
        ("J♣ T♦", "T♣ 6♦", "9♥ 8♦ 7♠ 2♦ 2♠", "jack beats ten"),
        ("A♥ 7♥", "A♠ 4♥", "K♥ 9♥ 2♥ 3♥ 8♠", "ace beats king"),
        // A full house by its pair, and no pair at all
        ("K♣ K♦", "Q♣ Q♦", "6♥ 6♦ 6♠ 2♦ 3♠", "kings beat queens"),
        ("A♣ 7♦", "Q♣ 7♠", "K♥ T♦ 8♠ 2♦ 3♠", "ace beats king"),
    ] {
        for (dealt, winner) in [
            ([yours, brams, "4♦ J♦", "J♠ 5♣"], "You win"),
            ([brams, yours, "4♦ J♦", "J♠ 5♣"], "Bram wins"),
        ] {
            let evening = all_in(dealt, board, [Action::Call, Action::Fold, Action::Fold]);
            let headline = words::headline(&view_of(&evening));
            assert_eq!(headline, [format!("{winner} 404: {decided}")]);
        }
    }
}

/// The same with two rivals: the better of them had kings too. What the other had decides nothing.
#[test]
fn the_best_rival_is_the_one_who_was_beaten() {
    let dealt = ["K♣ Q♦", "8♠ T♣", "K♠ J♣", "9♠ 9♣"];
    let calls = [Action::Call, Action::Call, Action::Fold];
    let evening = all_in(dealt, "K♥ 8♥ 3♠ 5♦ 2♠", calls);
    let headline = words::headline(&view_of(&evening));
    assert_eq!(headline, ["You win 602: queen beats jack"]);
}

/// Author-derived: C raises to 10 before the flop, and everyone else folds. Spec #229: "Everybody else folded |
/// Hedvig wins 30". No card has won.
#[test]
fn a_win_by_folds_names_no_hand() {
    let mut evening = table_of([200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Raise { to: 10 }]);
    play(&mut evening, &[Action::Fold; 3]);
    let view = view_of(&evening);
    // C raised to 10, A put in 1 and B 2, and 8 went back.
    assert_eq!(words::headline(&view), ["Calla wins 5"]);
    assert_eq!(won_with(&view), Some(Vec::new()));
}

/// Issue #233: "'You and Petronella split 241' stands there with A♣ 9♦ against A♦ 8♣ on A♥ J♠ 6♣ K♦ 6♠."
/// Calla deals, so Dorn's small blind makes it odd.
#[test]
fn a_tie_says_who_split_the_pot() {
    let dealt = ["A♣ 9♦", "A♦ 8♣", "7♣ 2♠", "6♥ 5♥"];
    let raise = Action::Raise { to: 120 };
    let calla_deals = (Seat::C, [raise, Action::Fold, Action::Fold, Action::Call]);
    // The first odd chip would be Bram's, and you still come first. Calla folds a big blind.
    let you_deal = (Seat::A, [Action::Fold, raise, Action::Call, Action::Fold]);
    for ((button, before_the_flop), amount) in [(calla_deals, 241), (you_deal, 242)] {
        let mut evening = with_the_button_at(button, [200; 4], dealt, BOARD);
        play(&mut evening, &before_the_flop);
        play(&mut evening, &[Action::Check; 6]);
        let headline = words::headline(&view_of(&evening));
        assert_eq!(headline, [format!("You and Bram split {amount}")]);
    }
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
    let headline = words::headline(&view_of(&evening));
    assert_eq!(headline, ["You, Bram, Calla and Dorn split 800"]);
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
        words::headline(&view),
        ["Nobody called, so Calla gets the big blind back"]
    );
    assert_eq!(won_with(&view), None);
}
