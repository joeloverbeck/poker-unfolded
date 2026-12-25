//! Each pot explained: who paid into it, who could win it, what was compared and who received
//! what, the chips that went back, the best fives side by side, and every chip from the start of
//! the hand to its end.

use poker_unfolded::{Action, Evening, Event, Help, Seat};
use poker_words as words;

use super::support::{
    BOARD, DEAL, TO_THE_FLOP, TO_THE_RIVER_BY_80, at_88_then, expect, opening, plain, play, seated,
    table_of, view_of,
};

/// Key, "Complete diagnostic deal": "In one variant replace B's cards with Q♥ 5♥, in the other
/// replace D's with Q♣ T♣."
const BRAM_OTHERWISE: [&str; 4] = ["A♣ 9♦", "Q♥ 5♥", "A♦ 8♣", "7♣ 2♠"];
const DORN_OTHERWISE: [&str; 4] = ["A♣ 9♦", "6♥ 5♥", "A♦ 8♣", "Q♣ T♣"];

/// The key's line with this deal: A calls at 88, bets 80 on the turn and Calla calls all-in.
fn called(deal: [&str; 4]) -> Evening {
    at_88_then(deal, &TO_THE_RIVER_BY_80)
}

/// Key, "If A folds instead".
fn folded(deal: [&str; 4]) -> Evening {
    at_88_then(deal, &[Action::Fold])
}

/// Every pot as the window explains it, in the order it was awarded.
fn pots(evening: &Evening) -> Vec<String> {
    let view = view_of(evening);
    let help = Help::of(&view);
    let pots = help.awarded.iter();
    pots.map(|pot| plain(&words::awarded(&view, pot))).collect()
}

fn every_chip(evening: &Evening) -> String {
    let said = words::every_chip(&view_of(evening), &opening(evening));
    plain(&said.expect("the hand is settled"))
}

fn compared(evening: &Evening) -> Vec<String> {
    let view = view_of(evening);
    let said = words::compared(&view, &Help::of(&view));
    said.iter().map(|it| plain(it)).collect()
}

/// Key, "Settlement": "Side, 136 | A 68 + C 68 | A, C | 68 each" and "Main, 98 | A 32 + B 32 +
/// C 32 + D 2 | A, B, C | B 98". "The side-pot tie is exact [...] Both have aces, sixes and the
/// king. [...] trips rank above two pair."
#[test]
fn each_worked_pot_says_who_paid_who_could_win_and_why_it_went_where_it_did() {
    let [side, main] = &pots(&called(DEAL))[..] else {
        panic!("two pots");
    };
    expect(side, &["side pot, 136", "68 each from you and Calla"]);
    expect(
        side,
        &["You and Calla could win it", "exact tie", "68 each"],
    );
    expect(side, &["two pair, aces and sixes", "king"]);
    // play.md: "Explain that the king is the kicker, the side card that could break a tie, and
    // here it is shared."
    expect(
        side,
        &["the king as the kicker", "could break a tie", "shared"],
    );
    expect(main, &["main pot, 98", "32 each from you, Bram and Calla"]);
    expect(main, &["2 from Dorn, who folded"]);
    expect(main, &["You, Bram and Calla could win it", "98 to Bram"]);
    expect(main, &["three of a kind", "two pair"]);
}

/// Key, "Turn order and amounts": "A's unmatched 12 returned", and "A's return produces stack
/// 100, not an award".
#[test]
fn the_12_that_came_back_is_no_award() {
    let evening = called(DEAL);
    let view = view_of(&evening);
    let back = view.history.iter().find_map(|event| match event {
        Event::Returned(back) => Some(*back),
        _ => None,
    });
    let said = plain(&words::came_back(&view, &back.expect("a return")));
    expect(
        &said,
        &["12", "back to you", "nobody matched", "not an award"],
    );
}

/// Key, "Settlement": the stacks go from 200, 32, 100, 200 to 168, 98, 68, 198, with 100, 32,
/// 100 and 2 committed after the return and awards of 68, 98, 68 and 0. "Total | 532".
#[test]
fn every_chip_of_the_worked_hand_is_accounted_for() {
    let said = every_chip(&called(DEAL));
    expect(
        &said,
        &["You began with 200", "put in 112, of which 12 came back"],
    );
    expect(&said, &["won 68", "end with 168"]);
    expect(&said, &["Bram began with 32", "won 98", "ends with 98"]);
    expect(&said, &["Calla began with 100", "ends with 68"]);
    expect(&said, &["Dorn began with 200", "put in 2", "ends with 198"]);
    expect(&said, &["532 before the hand and 532 after it"]);
}

/// Key, "Settlement": "On the turn the private nine and eight were the first difference after
/// the aces, king and jack. The river removes that difference." Bram's "6♥ 6♣ 6♠ A♥ K♦ wins".
#[test]
fn the_best_fives_shown_are_compared_board_by_board() {
    let said = compared(&called(DEAL));
    let calla = said.iter().find(|it| it.contains("Calla")).expect("Calla");
    expect(
        calla,
        &["On the turn", "A A K J", "your nine beats Calla’s eight"],
    );
    expect(calla, &["On the river", "exact tie", "A A 6 6 K"]);
    expect(calla, &["the king as the kicker", "shared"]);
    let bram = said.iter().find(|it| it.contains("Bram")).expect("Bram");
    expect(
        bram,
        &[
            "On the river",
            "Bram has three sixes (6 6 6 A K) against your two pair",
        ],
    );
    expect(bram, &["three of a kind ranks above two pair"]);
}

/// Key, "If A folds instead": one pot of 88 for B and C alone, "B wins with three sixes
/// against C's two pair", and A ends at 178.
#[test]
fn after_your_fold_bram_wins_the_88() {
    let evening = folded(DEAL);
    let [pot] = &pots(&evening)[..] else {
        panic!("one pot");
    };
    expect(
        pot,
        &[
            "pot, 88",
            "22 from you, who folded",
            "2 from Dorn, who folded",
        ],
    );
    expect(
        pot,
        &[
            "Bram and Calla could win it",
            "88 to Bram",
            "three of a kind",
        ],
    );
    let said = every_chip(&evening);
    expect(&said, &["end with 178", "Bram", "ends with 88", "532"]);
}

/// Key, "If A folds instead": "With B's alternate Q♥ 5♥, C wins all 88 with two pair against
/// one pair."
#[test]
fn after_your_fold_calla_wins_the_88_from_bram_dealt_otherwise() {
    let [pot] = &pots(&folded(BRAM_OTHERWISE))[..] else {
        panic!("one pot");
    };
    expect(pot, &["88 to Calla", "two pair", "pair of sixes"]);
}

/// Key, "Settlement": "In the alternate B deal, B's single pair loses to both A and C, so they
/// split 98 for 49 each in addition to the side-pot awards", ending 217, 0, 117 and 198.
#[test]
fn with_bram_dealt_otherwise_you_and_calla_split_both_pots() {
    let evening = called(BRAM_OTHERWISE);
    let [side, main] = &pots(&evening)[..] else {
        panic!("two pots");
    };
    expect(side, &["68 each"]);
    expect(main, &["49 each", "You and Calla"]);
    let said = every_chip(&evening);
    expect(
        &said,
        &[
            "end with 217",
            "Bram",
            "ends with 0",
            "ends with 117",
            "532",
        ],
    );
}

/// Key: "Replacing D's cards with Q♣ T♣ leaves the pot, awards and closing stacks unchanged",
/// and "The alternate D cards never become public".
#[test]
fn dorns_folded_cards_change_no_word_of_the_settlement() {
    for line in [called, folded] {
        let (worked, other) = (line(DEAL), line(DORN_OTHERWISE));
        assert_eq!(pots(&worked), pots(&other));
        assert_eq!(every_chip(&worked), every_chip(&other));
        assert_eq!(compared(&worked), compared(&other));
    }
}

/// Key, "Short cases", "Ace-low versus six-high": "A makes 5 4 3 2 A, B makes 6 5 4 3 2. B
/// wins despite A's ace. [...] A ends at 18, B 22."
#[test]
fn a_six_high_straight_beats_the_wheel() {
    let members = [(Seat::A, 20, "5♦ 9♥"), (Seat::B, 20, "5♣ 6♥")];
    let mut evening = seated(Seat::A, &members, "A♠ 2♦ 3♥ 4♣ K♦");
    play(&mut evening, &[Action::Call]);
    play(&mut evening, &[Action::Check; 7]);
    let [pot] = &pots(&evening)[..] else {
        panic!("one pot");
    };
    expect(
        pot,
        &["4 to Bram", "six-high straight", "five-high straight"],
    );
    expect(pot, &["six beats your five"]);
    let said = compared(&evening);
    expect(&said.join(" "), &["6 5 4 3 2", "5 4 3 2 A"]);
    expect(
        &every_chip(&evening),
        &["end with 18", "ends with 22", "40"],
    );
}

/// Key, "Short cases", "Board alone and odd split": "Each receives 7 from the pot of 15, with
/// the remaining 1 going to A clockwise after C. Final stacks 23, 22, 15, total 60."
#[test]
fn the_board_plays_and_the_odd_chip_goes_clockwise_after_the_button() {
    let members = [
        (Seat::A, 20, "2♥ 3♦"),
        (Seat::B, 20, "4♥ 5♣"),
        (Seat::C, 20, "6♦ 7♥"),
    ];
    let mut evening = seated(Seat::C, &members, "A♠ K♠ Q♠ J♠ T♠");
    play(
        &mut evening,
        &[Action::Raise { to: 5 }, Action::Call, Action::Call],
    );
    play(&mut evening, &[Action::Check, Action::Check, Action::Fold]);
    play(&mut evening, &[Action::Check; 4]);
    let [pot] = &pots(&evening)[..] else {
        panic!("one pot");
    };
    expect(
        pot,
        &[
            "pot, 15",
            "5 from Calla, who folded",
            "You and Bram could win it",
        ],
    );
    expect(pot, &["exact tie", "8 to you", "7 to Bram"]);
    expect(pot, &["odd chip", "clockwise after the button"]);
    expect(
        &every_chip(&evening),
        &["end with 23", "ends with 22", "ends with 15", "60"],
    );
}

/// Key, "Short cases", "Fold win": "B's unmatched chip comes back; matched contributions make 2
/// awarded to B. B does not show and no card comparison occurs. Closing stacks 19 and 21".
#[test]
fn a_win_by_folds_compares_nothing() {
    let members = [(Seat::A, 20, "A♣ Q♦"), (Seat::B, 20, "K♥ K♦")];
    let mut evening = seated(Seat::A, &members, "K♠ 9♥ 7♦ 4♣ 2♠");
    play(&mut evening, &[Action::Fold]);
    let [pot] = &pots(&evening)[..] else {
        panic!("one pot");
    };
    expect(pot, &["2 to Bram", "everyone else folded"]);
    expect(pot, &["Only Bram could win it"]);
    assert!(!pot.contains("beat"), "no comparison: {pot}");
    assert!(compared(&evening).is_empty(), "no cards shown");
    expect(
        &every_chip(&evening),
        &["1 came back", "end with 19", "ends with 21"],
    );
}

/// The side pot that A and Calla make before the flop with 60 each, after these actions on the
/// flop.
fn side_pot_after(flop: &[Action]) -> String {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    let raised = Action::Raise { to: 60 };
    play(
        &mut evening,
        &[raised, Action::Fold, Action::Call, Action::Call],
    );
    play(&mut evening, flop);
    let side = pots(&evening).remove(0);
    expect(&side, &["side pot, 56"]);
    expect(
        &side,
        &["Nobody else could win it, so no hands are compared"],
    );
    side
}

/// `house-rules.md`, "Ending the hand": "Each pot with one eligible member is awarded to that
/// member". Author-derived: A and Calla put in 60 each before the flop and Bram his 32, so 28 of
/// each make a side pot. On the flop one of the two bets and the other folds.
#[test]
fn a_pot_that_only_one_member_could_win_compares_no_hands() {
    let bet = Action::Bet { to: 20 };
    let calla_folds = side_pot_after(&[bet, Action::Fold]);
    expect(&calla_folds, &["28 from you", "28 from Calla, who folded"]);
    expect(&calla_folds, &["Only you could win it", "56 to you"]);

    let you_fold = side_pot_after(&[Action::Check, bet, Action::Fold]);
    expect(&you_fold, &["28 from Calla", "28 from you, who folded"]);
    expect(&you_fold, &["Only Calla could win it", "56 to Calla"]);
}

/// `house-rules.md`, "Ending the hand": "Split a tied pot equally in whole chips, with any
/// leftovers awarded one apiece to tied winners clockwise after the button". Author-derived: the
/// board is the key's royal flush, and Dorn, with the button, folds once all four have 2 in. The 8
/// give three members 2 each and leave 2 chips, for the first two after Dorn.
#[test]
fn two_odd_chips_go_one_each_to_the_first_two_after_the_button() {
    let unused = ["2♥ 3♦", "4♥ 5♣", "6♦ 7♥", "8♦ 9♦"];
    let mut evening = table_of([20; 4], unused, "A♠ K♠ Q♠ J♠ T♠");
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Check; 3]);
    play(&mut evening, &[Action::Fold]);
    play(&mut evening, &[Action::Check; 6]);
    let [pot] = &pots(&evening)[..] else {
        panic!("one pot");
    };
    expect(pot, &["pot, 8", "3 to you, 3 to Bram and 2 to Calla"]);
    expect(
        pot,
        &["The odd chips go one each to you and Bram, the first"],
    );
    expect(pot, &["clockwise after the button"]);
}

/// Author-derived from `house-rules.md`, "High-hand order", "from strongest to weakest": on each
/// board A's cards make the first hand named and Bram's the second. All nine categories are here.
#[test]
fn a_stronger_kind_of_hand_and_a_weaker_one_are_named_with_their_articles() {
    let showdowns = [
        (
            ["J♠ T♠", "7♣ 7♦", "9♠ 8♠ 7♠ 7♥ 2♣"],
            "a straight flush ranks above four of a kind",
        ),
        (
            ["8♣ 8♦", "A♥ 3♥", "K♥ K♠ 8♥ 5♥ 2♣"],
            "a full house ranks above a flush",
        ),
        (
            ["J♦ T♥", "9♠ 9♦", "9♣ 8♦ 7♠ 2♥ K♣"],
            "a straight ranks above three of a kind",
        ),
        (
            ["Q♦ 9♠", "A♣ Q♥", "Q♣ 9♦ 5♠ 3♥ 2♣"],
            "two pair ranks above a pair",
        ),
        (
            ["Q♦ J♠", "A♣ K♥", "Q♣ 9♦ 5♠ 3♥ 2♣"],
            "a pair ranks above high card",
        ),
    ];
    let wrong = showdowns.iter().filter_map(|([yours, brams, board], why)| {
        let members = [(Seat::A, 20, *yours), (Seat::B, 20, *brams)];
        let mut evening = seated(Seat::A, &members, board);
        play(&mut evening, &[Action::Call]);
        play(&mut evening, &[Action::Check; 7]);
        let pot = pots(&evening).remove(0);
        (!pot.contains(&format!(": {why}."))).then(|| format!("no {why}: {pot}"))
    });
    let wrong: Vec<String> = wrong.collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Key, "Settlement": A and C tie for the side pot. Author-derived from `house-rules.md`,
/// "High-hand order", "Equal comparisons through the whole best five tie": the board is the key's
/// royal flush, so everyone who stays in has it. Dorn acts last on the flop, and folds or checks.
#[test]
fn two_who_tie_both_have_the_hand_and_more_all_have_it() {
    let two = &pots(&called(DEAL))[0];
    expect(two, &["You and Calla both have two pair, aces and sixes"]);

    let on_the_royal_flush = |dorn: Action, checks_after: usize| {
        let unused = ["2♥ 3♦", "4♥ 5♣", "6♦ 7♥", "8♦ 9♦"];
        let mut evening = table_of([20; 4], unused, "A♠ K♠ Q♠ J♠ T♠");
        play(&mut evening, &TO_THE_FLOP);
        play(&mut evening, &[Action::Check; 3]);
        play(&mut evening, &[dorn]);
        play(&mut evening, &vec![Action::Check; checks_after]);
        pots(&evening).remove(0)
    };
    let three = on_the_royal_flush(Action::Fold, 2 * 3);
    let have = "all have an ace-high straight flush";
    expect(&three, &[&format!("You, Bram and Calla {have}")]);
    let four = on_the_royal_flush(Action::Check, 2 * 4);
    expect(&four, &[&format!("You, Bram, Calla and Dorn {have}")]);
}

/// `house-rules.md`, "High-hand order": one pair is "Pair, then three kickers descending", and
/// "Equal comparisons through the whole best five tie". Author-derived: Calla has an ace and a
/// nine as well, so on the flop both have A A J 9 6.
#[test]
fn a_tie_with_several_side_cards_names_each_of_them() {
    let twins = ["A♣ 9♦", "6♥ 5♥", "A♦ 9♣", "7♣ 2♠"];
    let mut evening = table_of([200; 4], twins, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Check; 12]);
    let said = compared(&evening);
    let calla = said.iter().find(|it| it.contains("Calla")).expect("Calla");
    expect(calla, &["On the flop", "A A J 9 6", "exact tie"]);
    expect(
        calla,
        &["with the jack, the nine and the six as the kickers"],
    );
    expect(calla, &["the side cards that could break a tie"]);
}
