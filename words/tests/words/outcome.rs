//! How a hand came out: the labels between the hands that were shown, when somebody folded, and what everybody
//! gained or lost.

use poker_unfolded::{Action, Evening, Help, Outcome, Seat};
use poker_words as words;

use super::support::{
    BOARD, DEAL, TO_THE_FLOP, TO_THE_RIVER_BY_80, at_88_then, play, seated, table_of, view_of,
    views, with_the_button_at,
};

fn outcome(evening: &Evening) -> Outcome {
    let help = Help::of(&view_of(evening));
    help.outcome.expect("the hand is over")
}

/// Each label between two hands, with the card that it is about in the upper one and in the lower one.
fn labels(evening: &Evening) -> Vec<(String, [Option<String>; 2])> {
    let outcome = outcome(evening);
    let labels = words::between(&view_of(evening), &outcome);
    let hands = outcome.still_in.windows(2);
    assert_eq!(labels.len(), hands.len());
    let labels = labels.into_iter().zip(hands);
    let labels = labels.map(|(label, hands)| {
        let card = |hand: usize, place: Option<usize>| {
            let five = hands[hand].hand.expect("shown").best_five;
            Some(words::mark(five.cards[place?]))
        };
        let cards = [card(0, label.above), card(1, label.below)];
        (label.said, cards)
    });
    labels.collect()
}

fn said(evening: &Evening) -> Vec<String> {
    labels(evening).into_iter().map(|(said, _)| said).collect()
}

/// Everybody's gain or loss as the page has it, in its order.
fn nets(evening: &Evening) -> Vec<(Seat, String)> {
    let outcome = outcome(evening);
    let shown = outcome.still_in.iter();
    let shown = shown.map(|it| (it.seat, it.net.expect("every pot has gone")));
    let folded = outcome.folded.iter().map(|it| (it.seat, it.net));
    let nets = shown.chain(folded);
    nets.map(|(seat, net)| (seat, words::change(net))).collect()
}

const TAKES_IT_ALL: Action = Action::Raise { to: 200 };

/// Issue #234: "Two pair beats a pair", and in spec #229 "+201 and −200", with "Casimir −1 and Hedvig 0".
#[test]
fn two_pair_beats_a_pair() {
    let dealt = ["J♣ 5♠", "J♥ T♠", "9♦ 3♦", "8♦ 3♠"];
    let mut evening = with_the_button_at(Seat::C, [200; 4], dealt, "5♥ 2♣ 4♣ A♥ A♠");
    let actions = [TAKES_IT_ALL, Action::Fold, Action::Fold, Action::Call];
    play(&mut evening, &actions);
    let nothing_decided_by_rank = [None, None];
    let label = ("Two pair beats a pair".to_owned(), nothing_decided_by_rank);
    assert_eq!(labels(&evening), [label]);
    let expected = [
        (Seat::A, "+201"),
        (Seat::B, "\u{2212}200"),
        (Seat::D, "\u{2212}1"),
        (Seat::C, "0"),
    ];
    assert_eq!(
        nets(&evening),
        expected.map(|(seat, net)| (seat, net.to_owned()))
    );
    let when = outcome(&evening).folded;
    assert_eq!(words::folded_when(when[0].round), "folded before the flop");
}

/// The labels of `moment-help-four-hands.jpg` in round 8: "A flush beats a pair", "The queen beats the jack", "Kings
/// beat eights". Issue #234: "The card that decided is edged in gold."
#[test]
fn each_hand_has_what_puts_it_above_the_next() {
    let dealt = ["8♠ 7♠", "K♦ J♣", "K♠ Q♣", "A♥ 9♥"];
    let mut evening = table_of([200; 4], dealt, "K♥ 8♥ 3♠ 5♦ 2♥");
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Check; 12]);
    let card = |card: &str| Some(card.to_owned());
    let expected = [
        ("A flush beats a pair", None),
        ("The queen beats the jack", card("Q♣")),
        ("Kings beat eights", card("K♦")),
    ];
    let expected = expected.map(|(said, above)| (said.to_owned(), [above, None]));
    assert_eq!(labels(&evening), expected);
}

/// Spec #229: "You and Petronella split 241 (A♣ 9♦ against A♦ 8♣ on A♥ J♠ 6♣ K♦ 6♠; I get 121 when Hedvig deals)."
/// Issue #234: "All five are equal, down to the king" and "The odd chip goes to you, first after the dealer".
#[test]
fn a_tie_says_how_far_it_goes_and_who_gets_the_odd_chip() {
    let dealt = ["A♣ 9♦", "A♦ 8♣", "2♥ 3♥", "7♣ 2♠"];
    let mut evening = with_the_button_at(Seat::C, [200; 4], dealt, BOARD);
    let raise = Action::Raise { to: 120 };
    play(
        &mut evening,
        &[raise, Action::Fold, Action::Fold, Action::Call],
    );
    play(&mut evening, &[Action::Check; 6]);
    let equal = "All five are equal, down to the king";
    let odd = "The odd chip goes to you, first after the dealer";
    let king = || Some("K♦".to_owned());
    assert_eq!(
        labels(&evening),
        [(format!("{equal}. {odd}"), [king(), king()])]
    );
    assert_eq!(
        nets(&evening)[..2],
        [(Seat::A, "+1".to_owned()), (Seat::B, "0".to_owned())]
    );

    // "A pot [...] stands there once the moment on show has it, and never earlier", and so does its odd chip.
    let views = views(&evening);
    let shown = views
        .iter()
        .find_map(|view| Some((view, Help::of(view).outcome?)));
    let (view, outcome) = shown.expect("the cards are shown");
    assert_eq!(words::between(view, &outcome)[0].said, equal);
}

/// Key, "Settlement": Bram's three sixes beat both others, who have aces and sixes with the king of the board. A
/// split without an odd chip says nothing of one.
#[test]
fn a_tie_below_the_best_hand_has_a_label_of_its_own() {
    let evening = at_88_then(DEAL, &TO_THE_RIVER_BY_80);
    let expected = [
        "Three of a kind beats two pair",
        "All five are equal, down to the king",
    ];
    assert_eq!(said(&evening), expected);
    let expected = [
        (Seat::B, "+66"),
        (Seat::A, "\u{2212}32"),
        (Seat::C, "\u{2212}32"),
        (Seat::D, "\u{2212}2"),
    ];
    assert_eq!(
        nets(&evening),
        expected.map(|(seat, net)| (seat, net.to_owned()))
    );
}

/// Key: "The alternate D cards never become public."
#[test]
fn cards_that_stay_private_change_nothing() {
    let otherwise = ["A♣ 9♦", "6♥ 5♥", "A♦ 8♣", "Q♣ T♣"];
    for line in [&TO_THE_RIVER_BY_80[..], &[Action::Fold]] {
        let (worked, other) = (at_88_then(DEAL, line), at_88_then(otherwise, line));
        assert_eq!(outcome(&worked), outcome(&other));
        assert_eq!(labels(&worked), labels(&other));
    }
}

const ROYAL_FLUSH: &str = "A♠ K♠ Q♠ J♠ T♠";
const UNUSED: [&str; 4] = ["2♥ 3♦", "4♥ 5♣", "6♦ 7♥", "8♦ 9♦"];

/// Spec #229: "Where all play the board: 'You all play the five on the table'." The first label speaks for all.
#[test]
fn the_five_on_the_table_can_be_everybodys() {
    let mut evening = table_of([200; 4], UNUSED, ROYAL_FLUSH);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Check; 12]);
    let expected = [
        "You all play the five on the table",
        "Also equal",
        "Also equal",
    ];
    assert_eq!(said(&evening), expected);

    // Without the owner it speaks of others. Author-derived: A has put in 1 of the 5, which gives 3 to Bram.
    let members = [
        (Seat::A, 20, "2♥ 3♦"),
        (Seat::B, 20, "4♥ 5♣"),
        (Seat::C, 20, "6♦ 7♥"),
    ];
    let mut evening = seated(Seat::C, &members, ROYAL_FLUSH);
    play(&mut evening, &[Action::Call, Action::Fold, Action::Check]);
    play(&mut evening, &[Action::Check; 6]);
    let expected =
        "They both play the five on the table. The odd chip goes to Bram, first after the dealer";
    assert_eq!(said(&evening), [expected]);
}

/// The same where somebody holds a card as good as one of those: it makes no difference which of the two they play.
/// Their row then has the five on the table too, as the label says.
#[test]
fn a_card_as_good_as_one_on_the_table_changes_nothing_about_that() {
    let five = "A♥ A♠ K♦ K♣ Q♠";
    let members = [(Seat::A, 20, "Q♦ 2♣"), (Seat::B, 20, "5♦ 4♥")];
    let mut evening = seated(Seat::A, &members, five);
    play(&mut evening, &[Action::Call]);
    play(&mut evening, &[Action::Check; 7]);
    assert_eq!(said(&evening), ["You both play the five on the table"]);
    for shown in outcome(&evening).still_in {
        let cards = shown.hand.expect("shown").best_five.cards;
        assert_eq!(cards.map(words::mark).join(" "), five);
    }
}

/// Spec #229: "Two odd chips name both." Dorn has the button and folds once all four have 2 in, and the 8 leave 2
/// chips, for the first two after Dorn.
#[test]
fn two_odd_chips_name_both() {
    let mut evening = table_of([20; 4], UNUSED, ROYAL_FLUSH);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Check; 3]);
    play(&mut evening, &[Action::Fold]);
    play(&mut evening, &[Action::Check; 6]);
    let expected = "You all play the five on the table. The odd chips go to you and Bram, first after the dealer";
    assert_eq!(said(&evening), [expected, "Also equal"]);
}

/// Author-derived from "any leftovers awarded one apiece to tied winners clockwise after the button (counted
/// separately in each pot)". Calla is all-in with 5, Dorn folds with 8 in, and the others put in 20. The main pot
/// of 20 leaves 2 chips for three, and the side pot of 33 leaves 1 for two.
#[test]
fn two_pots_can_each_have_an_odd_chip() {
    let mut evening = table_of([200, 200, 5, 200], UNUSED, ROYAL_FLUSH);
    let actions = [
        Action::Raise { to: 5 },
        Action::Raise { to: 8 },
        Action::Raise { to: 20 },
        Action::Call,
        Action::Fold,
    ];
    play(&mut evening, &actions);
    play(&mut evening, &[Action::Check; 6]);
    let expected = "You all play the five on the table. The odd chips of the main pot go to you and Bram, and that of \
                    the side pot to you, first after the dealer";
    assert_eq!(said(&evening), [expected, "Also equal"]);
}

/// Where there are two pots, the only odd chip belongs to one of them. Author-derived: you are all-in with 6, Dorn
/// folds with 11 in, and the others put in 20. The main pot of 24 leaves nothing for three, and the side pot of 33
/// leaves 1 for Bram and Calla. You sit first after the dealer, and could not win it.
#[test]
fn an_odd_chip_names_its_pot_where_there_are_two() {
    let mut evening = table_of([6, 200, 200, 200], UNUSED, ROYAL_FLUSH);
    let actions = [
        Action::Raise { to: 6 },
        Action::Raise { to: 11 },
        Action::Call,
        Action::Raise { to: 20 },
        Action::Call,
        Action::Fold,
    ];
    play(&mut evening, &actions);
    play(&mut evening, &[Action::Check; 6]);
    let expected = "You all play the five on the table. The odd chip of the side pot goes to Bram, first after the \
                    dealer";
    assert_eq!(said(&evening), [expected, "Also equal"]);
}

/// Key, "Short cases", "Ace-low versus six-high": "B wins despite A's ace." A straight has no side card, so two that
/// tie are equal and no more.
#[test]
fn a_straight_is_as_high_as_its_highest_card() {
    let straights = |a, b| {
        let members = [(Seat::A, 20, a), (Seat::B, 20, b)];
        let mut evening = seated(Seat::A, &members, "A♠ 2♦ 3♥ 4♣ K♦");
        play(&mut evening, &[Action::Call]);
        play(&mut evening, &[Action::Check; 7]);
        labels(&evening)
    };
    let six = (
        "The six beats the five".to_owned(),
        [Some("6♥".to_owned()), None],
    );
    assert_eq!(straights("5♦ 9♥", "5♣ 6♥"), [six]);
    let equal = ("All five are equal".to_owned(), [None, None]);
    assert_eq!(straights("5♦ 9♥", "5♣ 9♦"), [equal]);
}

/// "Each row has the member's [...] hand", as `selected-help.jpg` has it: "Two pair, aces and fives". And issue #234:
/// "Everybody who folded stands at the bottom, with when they folded".
#[test]
fn a_row_names_the_hand_or_when_somebody_folded() {
    let shown = outcome(&at_88_then(DEAL, &[Action::Fold]));
    let titles = shown.still_in.iter();
    let titles = titles.map(|it| words::title(&it.hand.expect("shown").best_five));
    let expected = ["Three sixes", "Two pair, aces and sixes"];
    assert!(titles.eq(expected));
    let folded = shown.folded.iter();
    let folded: Vec<_> = folded
        .map(|it| (it.seat, words::folded_when(it.round)))
        .collect();
    let on_the_flop = "folded on the flop".to_owned();
    assert_eq!(
        folded,
        [(Seat::A, on_the_flop.clone()), (Seat::D, on_the_flop)]
    );
}
