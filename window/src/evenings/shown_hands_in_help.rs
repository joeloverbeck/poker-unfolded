//! Help once a hand has come out: who had what, what decided, and what everybody gained or lost.
//!
//! The quotes are from issue #234 unless otherwise marked, and the places are those of its boards in
//! `art/rounds/08-pot-and-movement`. A star after a card stands for its wide gold edge, by which it names the
//! hand, and a dot for the narrow one of a card that decided or counts beside it.

use bevy::math::Rect;

use super::at_the_table::{as_on_the_board, table_with};
use super::*;
use crate::played::LaidRow;

const NOTHING_WRONG: Vec<String> = Vec::new();

/// A part of the ordinary page of Help.
const ORDINARY: &str = "your hand in help";

const BOARD: &str = "A♥ J♠ 6♣ K♦ 6♠";

impl Played {
    /// Opens Help in no time.
    fn opens_the_page(&mut self) -> Vec<LaidRow> {
        self.does(Press::OpenHelp);
        self.rows_in_help()
    }

    /// The labels from the top down, and where each lies.
    fn labels(&mut self) -> Vec<(Rect, String)> {
        let labels = self.pieces().into_iter();
        let labels = labels.filter(|it| it.name == Some("label in help"));
        let mut labels: Vec<_> = labels.map(|it| (it.area, it.words.concat())).collect();
        labels.sort_by(|one, other| one.0.min.y.total_cmp(&other.0.min.y));
        labels
    }

    fn says_between(&mut self) -> Vec<String> {
        self.labels().into_iter().map(|it| it.1).collect()
    }
}

impl LaidRow {
    /// Fails unless everything in the row is inside it, and nothing in it runs into something else.
    #[track_caller]
    pub fn holds_everything(&self, when: &str) {
        let whole = self.area.inflate(1.0);
        for (index, (what, area)) in self.parts.iter().enumerate() {
            let inside = whole.contains(area.min) && whole.contains(area.max);
            assert!(
                inside,
                "{when}: {what:?} at {area:?} leaves {:?}",
                self.area
            );
            for (other, there) in &self.parts[index + 1..] {
                let shared = area.intersect(*there).inflate(-0.5);
                assert!(
                    shared.is_empty(),
                    "{when}: {what:?} {area:?} meets {other:?} {there:?}"
                );
            }
        }
    }

    /// The amounts on its pots, and the faces beside each.
    fn pots_and_faces(&self) -> Vec<(&str, Vec<&str>)> {
        let mut pots = Vec::new();
        for pot in &self.pots {
            pots.push((&*pot.number, pot.faces.iter().map(|it| &*it.1).collect()));
        }
        pots
    }

    /// What it says that its member gained or lost.
    pub fn net(&self) -> Option<i64> {
        let number = |said: &String| said.replace('\u{2212}', "-").parse().ok();
        self.words.iter().find_map(number)
    }
}

/// Somebody raises to all that they have, and whoever sits here folds.
fn folds_to_bram(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match view.seat {
        Seat::B => most(view),
        _ => Action::Fold,
    };
    vec![(SECOND, reply(question, plays))]
}

/// The hand of `selected-help.jpg`.
fn two_hands(rest: [&str; 2]) -> Played {
    let deal = cards(["J♣ 5♠", "J♥ T♠", rest[0], rest[1]], "5♥ 2♣ 4♣ A♥ A♠");
    let table = table_with(Seat::C, [200; 4]);
    at_the_table(table, deal, Answers::of(folds_to_bram, |_| None))
}

/// "Two rows, 'Two pair beats a pair', +201 and −200; at the bottom Casimir −1 and Hedvig 0, both folded before
/// the flop" (issue #229).
#[test]
fn two_shown_hands_stand_one_over_the_other() {
    let mut hand = two_hands(["9♦ 3♦", "8♦ 3♠"]);
    hand.play_to_the_end(calls);
    let rows = hand.opens_the_page();
    let [you, bram, dorn, calla] = &rows[..] else {
        panic!("four rows: {rows:#?}");
    };
    assert_eq!(you.words, ["You", "Two pair, aces and fives", "+201"]);
    assert_eq!(you.cards, ["A♥*", "A♠*", "5♠*", "5♥*", "J♣"]);
    assert_eq!(bram.words, ["Bram", "Pair of aces", "\u{2212}200"]);
    assert_eq!(bram.cards, ["A♥*", "A♠*", "J♥", "10♠", "5♥"]);
    assert_eq!(dorn.words, ["Dorn", "folded before the flop", "\u{2212}1"]);
    assert_eq!(calla.words, ["Calla", "folded before the flop", "0"]);
    assert_eq!(hand.says_between(), ["Two pair beats a pair"]);

    let numbers = you.pots.iter().map(|it| &*it.number);
    assert_eq!(numbers.collect::<Vec<_>>(), ["401"]);
    assert!([bram, dorn, calla].iter().all(|it| it.pots.is_empty()));
    let gold = [you, bram, dorn, calla].map(|it| it.is_gold);
    assert_eq!(gold, [true, false, false, false]);

    let places = [you, bram, dorn, calla].map(|it| it.area);
    let on_the_board = [
        Rect::new(490.0, 128.0, 2582.0, 532.0),
        Rect::new(490.0, 610.0, 2582.0, 1014.0),
        Rect::new(490.0, 1038.0, 1526.0, 1310.0),
        Rect::new(1546.0, 1038.0, 2582.0, 1310.0),
    ];
    assert_eq!(places, on_the_board);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

/// The hand of `moment-help-two-pots.jpg` and `moment-help-four-hands.jpg`. Dorn is all-in with 60.
fn with_a_side_pot() -> Played {
    let dealt = ["8♠ 7♠", "K♦ J♣", "K♠ Q♣", "A♥ 9♥"];
    let deal = cards(dealt, "K♥ 8♥ 3♠ 5♦ 2♥");
    let table = table_with(Seat::D, [235, 310, 260, 60]);
    at_the_table(table, deal, Answers::of(as_on_the_board, |_| None))
}

fn folds_on_the_turn(view: &View) -> Action {
    match (view.board.len(), view.target) {
        (4, 50) => Action::Fold,
        _ => calls(view),
    }
}

/// "The game says how the shown hands rank, with the first difference between each and the next, also between two
/// rivals. [...] The card that decided is edged in gold." And "I have folded and others show: my row stands at the
/// bottom" (issue #229).
#[test]
fn three_shown_hands_have_what_decided_between_each_and_the_next() {
    let mut hand = with_a_side_pot();
    hand.play_to_the_end(folds_on_the_turn);
    let rows = hand.opens_the_page();
    let [dorn, calla, bram, you] = &rows[..] else {
        panic!("four rows: {rows:#?}");
    };
    assert_eq!(dorn.words, ["Dorn", "Ace-high flush", "+180"]);
    assert_eq!(dorn.cards, ["A♥*", "K♥*", "9♥*", "8♥*", "2♥*"]);
    assert_eq!(dorn.pots_and_faces(), [("240", vec![])]);
    assert_eq!(calla.words, ["Calla", "Pair of kings", "+50"]);
    assert_eq!(calla.cards, ["K♠*", "K♥*", "Q♣·", "8♥", "5♦"]);
    assert_eq!(calla.pots_and_faces(), [("190", vec!["B", "C"])]);
    assert_eq!(bram.words, ["Bram", "Pair of kings", "\u{2212}140"]);
    assert_eq!(bram.cards, ["K♦*", "K♥*", "J♣", "8♥", "5♦"]);
    assert_eq!(you.words, ["You", "folded on the turn", "\u{2212}90"]);
    let said = ["A flush beats a pair", "The queen beats the jack"];
    assert_eq!(hand.says_between(), said);
    let tops = [dorn, calla, bram, you].map(|it| it.area.min.y);
    assert_eq!(tops, [128.0, 470.0, 812.0, 1128.0]);
    // Where the board has the two vessels: one under the other.
    for (row, left, foot) in [(dorn, 1862.0, 352.0), (calla, 1872.0, 694.0)] {
        let place = row.pots[0].area;
        assert!(
            (place.min.x - left).abs() < 1.5 && (place.max.y - foot).abs() < 1.5,
            "{place:?}"
        );
        assert!((place.width() - 270.0).abs() < 1.0);
    }
    for row in &rows {
        row.holds_everything("three hands");
    }
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

/// Nobody folds in the same hand, so the owner's row stands among the others.
#[test]
fn four_shown_hands_fill_the_page() {
    let mut hand = with_a_side_pot();
    hand.play_to_the_end(calls);
    let rows = hand.opens_the_page();
    let nets: Vec<_> = rows.iter().map(|it| it.net().expect("a number")).collect();
    assert_eq!(nets, [180, 100, -140, -140]);
    assert_eq!(rows[3].cards, ["8♠*", "8♥*", "K♥", "7♠", "5♦"]);
    assert_eq!(rows[1].pots_and_faces(), [("240", vec!["B", "C", "you"])]);
    let said = [
        "A flush beats a pair",
        "The queen beats the jack",
        "Kings beat eights",
    ];
    assert_eq!(hand.says_between(), said);
    let tops: Vec<_> = rows.iter().map(|it| it.area.min.y).collect();
    assert_eq!(tops, [128.0, 428.0, 728.0, 1028.0]);
    for row in &rows {
        row.holds_everything("four hands");
    }
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

/// "The page takes the place of Help's ordinary one from the moment that the cards are shown [...]. During a hand,
/// and for an earlier decision while looking back, Help is as today." And "a pot, and what somebody gained or lost,
/// stands there once the moment on show has it, and never earlier".
#[test]
fn nothing_stands_there_before_the_moment_on_show_has_it() {
    let mut hand = with_a_side_pot();
    let is_shown = |hand: &Played| {
        let shown = |event: &Event| matches!(event, Event::Showdown { .. });
        hand.table().view().history.iter().any(shown)
    };
    while !is_shown(&hand) {
        assert_eq!(hand.opens_the_page(), [], "the hand goes on");
        assert!(hand.on_show(ORDINARY));
        hand.does(Press::CloseHelp);
        // Help opens as soon as something has come on show.
        hand.stop_within(Duration::ZERO);
        hand.goes_on(folds_on_the_turn);
    }
    // For Dorn, Calla, Bram and you: the pots, and what each gained or lost. You know it once you have folded.
    let page = |hand: &mut Played| {
        let rows = hand.opens_the_page();
        assert!(!hand.on_show(ORDINARY));
        assert_eq!(hand.unreadable(), NOTHING_WRONG);
        hand.does(Press::CloseHelp);
        let of = |row: &LaidRow| {
            let pots = row.pots.iter().map(|it| it.number.clone());
            (pots.collect::<Vec<_>>(), row.net())
        };
        rows.iter().map(of).collect::<Vec<_>>()
    };
    let pot = |amount: &str| vec![amount.to_owned()];
    let none = Vec::new;
    let yours = (none(), Some(-90));
    let shown = [
        (none(), None),
        (none(), None),
        (none(), None),
        yours.clone(),
    ];
    assert_eq!(page(&mut hand), shown);
    let mut seen = vec![shown.to_vec()];
    while !hand.table().hand_is_over() {
        hand.stop_within(Duration::ZERO);
        hand.goes_on(calls);
        let now = page(&mut hand);
        if seen.last() != Some(&now) {
            seen.push(now);
        }
    }
    let one = [
        (none(), None),
        (pot("190"), None),
        (none(), None),
        yours.clone(),
    ];
    let both = [
        (pot("240"), Some(180)),
        (pot("190"), Some(50)),
        (none(), Some(-140)),
        yours,
    ];
    assert_eq!(seen, [shown, one, both]);

    let last = hand.table().view().moment.position;
    hand.presses(Press::Earlier);
    assert!(hand.table().view().moment.position < last);
    let mut earlier = Vec::new();
    while is_shown(&hand) {
        earlier.push(page(&mut hand));
        hand.presses(Press::Earlier);
    }
    earlier.dedup();
    earlier.reverse();
    assert!(
        seen.ends_with(&earlier) || seen.starts_with(&earlier),
        "{earlier:#?}"
    );
    assert_eq!(hand.opens_the_page(), []);
    assert!(hand.on_show(ORDINARY));
}

/// "The headline at the table isn't drawn while it is open", and it comes back with the table. Of the ordinary page
/// nothing is left: "the hands on the flop, the turn and the river, 'Your best five make', the owner's hand a second
/// time, the order of hands and the block of text about the pots are gone from this page".
#[test]
fn the_table_says_nothing_a_second_time_under_the_page() {
    let mut hand = two_hands(["9♦ 3♦", "8♦ 3♠"]);
    hand.play_to_the_end(calls);
    let headline = "You win 401";
    assert!(hand.says(headline), "{:#?}", hand.words());
    hand.presses(Press::OpenHelp);
    for gone in [
        headline,
        "HANDS",
        "POTS",
        "best five",
        "Flop",
        "Turn",
        "River",
        "Straight flush",
        "All chips",
    ] {
        assert!(!hand.says(gone), "{gone:?} in {:#?}", hand.words());
    }
    assert_eq!((hand.plates(), hand.on_show(ORDINARY)), (Vec::new(), false));
    hand.presses(Press::CloseHelp);
    assert!(hand.says(headline));
}

/// "Each of the tied has their own share in their row" and "It says who gets an odd chip and why". The hand of
/// `moment-help-split-pot.jpg`.
#[test]
fn whoever_shares_a_pot_has_their_own_share() {
    let deal = cards(["A♣ 9♦", "A♦ 8♣", "7♣ 2♠", "6♥ 5♥"], BOARD);
    let sends = |question: &Question, _: u32| {
        let plays = |view: &View| match (view.seat, view.target) {
            (Seat::B, 2) => Action::Raise { to: 120 },
            (Seat::B, _) => calls(view),
            _ => Action::Fold,
        };
        vec![(SECOND, reply(question, plays))]
    };
    let table = table_with(Seat::C, [200; 4]);
    let mut hand = at_the_table(table, deal, Answers::of(sends, |_| None));
    hand.play_to_the_end(calls);
    let rows = hand.opens_the_page();
    let shares: Vec<_> = rows[..2].iter().map(LaidRow::pots_and_faces).collect();
    assert_eq!(shares, [[("121", vec![])], [("120", vec![])]]);
    let nets: Vec<_> = rows.iter().map(|it| it.net().expect("a number")).collect();
    assert_eq!(nets, [1, 0, -1, 0]);
    assert!(rows[0].is_gold && rows[1].is_gold);
    // The king counts in both hands, and beats nothing.
    assert_eq!(rows[0].cards, ["A♣*", "A♥*", "6♣*", "6♠*", "K♦·"]);
    assert_eq!(rows[1].cards, ["A♦*", "A♥*", "6♣*", "6♠*", "K♦·"]);
    let said =
        "All five are equal, down to the king. The odd chip goes to you, first after the dealer";
    assert_eq!(hand.says_between(), [said]);
    for (index, row) in rows[..2].iter().enumerate() {
        // Each share has chips of its own, which lie in its pot.
        let pot = &row.pots[0];
        assert!(pot.chips.len() > 20, "{index}: {}", pot.chips.len());
        let on_it = pot.area.inflate(30.0);
        assert!(pot.chips.iter().all(|it| on_it.contains(it.0.center())));
        row.holds_everything("a split pot");
    }
    assert_ne!(rows[0].pots[0].chips, rows[1].pots[0].chips);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

/// "Three tie for a pot with two odd chips. All four play the board" (issue #229), and "Two odd chips name both".
/// Dorn has the button and folds on the flop, once each has 2 in.
#[test]
fn two_odd_chips_name_both_and_a_tie_can_be_the_five_on_the_table() {
    let deal = cards(["2♣ 3♦", "4♣ 5♦", "7♣ 8♦", "2♠ 3♣"], "A♥ K♥ Q♥ J♥ T♥");
    let sends = |question: &Question, _: u32| {
        let plays = |view: &View| match (view.seat, view.board.len()) {
            (Seat::D, 3) => Action::Fold,
            _ => calls(view),
        };
        vec![(SECOND, reply(question, plays))]
    };
    let mut hand = dealt(deal, sends);
    hand.play_to_the_end(calls);
    let rows = hand.opens_the_page();
    let shares: Vec<_> = rows[..3].iter().map(LaidRow::pots_and_faces).collect();
    assert_eq!(shares, [[("3", vec![])], [("3", vec![])], [("2", vec![])]]);
    let nets: Vec<_> = rows.iter().map(|it| it.net().expect("a number")).collect();
    assert_eq!(nets, [1, 1, 0, -2]);
    let first = "You all play the five on the table. The odd chips go to you and Bram, first after the dealer";
    assert_eq!(hand.says_between(), [first, "Also equal"]);
    for row in &rows {
        row.holds_everything("three tie");
    }
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

/// "Whoever won a pot has it in their row with its amount": the owner here all three, side by side.
#[test]
fn several_pots_of_one_winner_stand_in_their_row() {
    for winner in 0..4 {
        let mut dealt = ["A♣ A♦", "6♥ 5♥", "K♣ 8♣", "7♣ 2♠"];
        dealt.swap(0, winner);
        let mut stacks = [200, 200, 32, 100];
        stacks.swap(1, winner);
        let table = table_with(Seat::D, stacks);
        let deal = cards(dealt, BOARD);
        let mut hand = at_the_table(table, deal, Answers::of(all_in, |_| None));
        hand.play_to_the_end(most);
        let rows = hand.opens_the_page();
        let numbers: Vec<_> = rows[0].pots.iter().map(|it| &*it.number).collect();
        assert_eq!(numbers, ["128", "204", "200"]);
        let faces: Vec<_> = rows[0].pots.iter().map(|it| it.faces.len()).collect();
        assert_eq!(faces, [0, 3, 2], "{winner}");
        assert!(rows[1..].iter().all(|it| it.pots.is_empty()));
        for row in &rows {
            row.holds_everything("three pots at one winner");
        }
        assert_eq!(hand.unreadable(), NOTHING_WRONG);
    }
}

/// "A side pot that is split while the main pot is not", and a member with a pot and a share of another. Calla is
/// all-in with 60 and has the best hand, and the owner and Bram tie behind her. Dorn folds.
#[test]
fn a_side_pot_can_be_split_while_the_main_pot_is_not() {
    let deal = cards(["A♣ 9♦", "A♦ 8♣", "6♥ 5♥", "7♣ 2♠"], BOARD);
    let sends = |question: &Question, _: u32| {
        let plays = |view: &View| match view.seat {
            Seat::D => Action::Fold,
            _ => most(view),
        };
        vec![(SECOND, reply(question, plays))]
    };
    let table = table_with(Seat::D, [200, 200, 60, 200]);
    let mut hand = at_the_table(table, deal, Answers::of(sends, |_| None));
    hand.play_to_the_end(most);
    let rows = hand.opens_the_page();
    assert_eq!(rows[0].pots_and_faces(), [("180", vec![])]);
    for row in &rows[1..3] {
        assert_eq!(row.pots_and_faces(), [("140", vec!["B", "you"])]);
    }
    let nets: Vec<_> = rows.iter().map(|it| it.net().expect("a number")).collect();
    assert_eq!(nets, [120, -60, -60, 0]);
    let said = [
        "Three of a kind beats two pair",
        "All five are equal, down to the king",
    ];
    assert_eq!(hand.says_between(), said);
}

/// Two hands can be shown for two pots, once a third member who could win both has folded. In rows as high as these
/// they stand one over the other. Bram is all-in with 60 before the flop, and Calla folds to 50 more on the turn.
#[test]
fn two_pots_of_one_winner_fit_beside_large_cards() {
    let deal = cards(["A♣ 9♦", "Q♦ 8♣", "7♥ 5♥", "7♣ 2♠"], BOARD);
    let sends = |question: &Question, _: u32| {
        let plays = |view: &View| match (view.seat, view.board.len(), view.target) {
            (Seat::B, 0, _) => most(view),
            (Seat::D, ..) | (Seat::C, 4, 50) => Action::Fold,
            _ => calls(view),
        };
        vec![(SECOND, reply(question, plays))]
    };
    let table = table_with(Seat::D, [200, 60, 200, 200]);
    let mut hand = at_the_table(table, deal, Answers::of(sends, |_| None));
    hand.play_to_the_end(|view| match (view.board.len(), view.target) {
        (3, 0) => Action::Bet { to: 30 },
        (4, 0) => Action::Bet { to: 50 },
        _ => calls(view),
    });
    let rows = hand.opens_the_page();
    let pots = rows[0].pots_and_faces();
    assert_eq!(
        pots,
        [("180", vec![]), ("60", vec!["you"])],
        "{:#?}",
        rows[0]
    );
    assert_eq!(rows[0].net(), Some(150));
    for row in &rows {
        row.holds_everything("two pots beside large cards");
    }
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

/// Everybody calls before the flop. On the flop Dorn folds to Calla's bet, on the turn Bram and you fold to the
/// next one.
fn folds_to_calla(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match (view.seat, view.board.len(), view.target) {
        (Seat::C, 3, 0) => Action::Bet { to: 4 },
        (Seat::C, 4, 0) => Action::Bet { to: 12 },
        (Seat::D, 3, 4) | (Seat::B, 4, 12) => Action::Fold,
        _ => calls(view),
    };
    vec![(SECOND, reply(question, plays))]
}

fn folds_to_the_second_bet(view: &View) -> Action {
    match (view.board.len(), view.target) {
        (4, 12) => Action::Fold,
        _ => calls(view),
    }
}

/// "When everybody folded, the page has the winner, the pot and who folded when, as on its board"
/// (`moment-help-everyone-folded.jpg`). Whoever folded last comes first.
#[test]
fn a_win_by_folds_has_the_winner_over_everybody_else() {
    let mut hand = known(folds_to_calla);
    hand.play_to_the_end(folds_to_the_second_bet);
    let rows = hand.opens_the_page();
    let [calla, bram, you, dorn] = &rows[..] else {
        panic!("four rows: {rows:#?}");
    };
    assert_eq!(calla.words, ["Calla", "+14"]);
    assert_eq!(
        (calla.pots_and_faces(), calla.is_gold),
        (vec![("20", vec![])], true)
    );
    assert_eq!(you.words, ["You", "folded on the turn", "\u{2212}6"]);
    assert_eq!(bram.words, ["Bram", "folded on the turn", "\u{2212}6"]);
    assert_eq!(dorn.words, ["Dorn", "folded on the flop", "\u{2212}2"]);
    assert_eq!(hand.says_between(), ["Everyone else folded"]);
    assert!(
        rows.iter().all(|it| it.cards.is_empty()),
        "no card is shown"
    );
    let places = [calla, bram, you, dorn].map(|it| it.area.min);
    let tops = places.map(|it| it.y);
    assert_eq!(tops, [128.0, 766.0, 766.0, 766.0]);
    assert_eq!(hand.size_of("+14"), 120.0);
    let pot = calla.pots[0].area;
    assert!((pot.min.x - 1620.0).abs() < 1.0 && (pot.width() - 480.0).abs() < 1.0);
    for row in &rows {
        row.holds_everything("a win by folds");
    }
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

/// "Everybody folds to me", before the flop and after I raised.
#[test]
fn everybody_can_fold_to_you() {
    let sends = |question: &Question, _: u32| vec![(SECOND, reply(question, |_| Action::Fold))];
    let mut hand = known(sends);
    hand.play_to_the_end(most);
    let rows = hand.opens_the_page();
    // Bram had the big blind, or you did: whoever put nothing in lost nothing.
    let nets: Vec<_> = rows.iter().map(|it| it.net().expect("a number")).collect();
    assert_eq!((&*rows[0].words[0], rows.len()), ("You", 4));
    assert!(nets[0] > 0 && nets[1..].contains(&0), "{nets:?}");
    assert_eq!(nets.iter().sum::<i64>(), 0);
    for row in &rows[1..] {
        assert_eq!(row.words[1], "folded before the flop");
    }
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

fn dorn_folds(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match view.seat {
        Seat::D => Action::Fold,
        _ => calls(view),
    };
    vec![(SECOND, reply(question, plays))]
}

/// The names are as long as they can be, with four hands shown, with three, with two, and with none.
#[test]
fn the_longest_names_fit_on_every_page() {
    let deal = || cards(["8♠ 7♠", "K♦ J♣", "K♠ Q♣", "A♥ 9♥"], "K♥ 8♥ 3♠ 5♦ 2♥");
    type Plays = fn(&View) -> Action;
    let kinds: [(usize, Sends, Plays); 4] = [
        (4, all_in, most),
        (3, dorn_folds, calls),
        (2, folds_to_bram, calls),
        (0, folds_to_calla, folds_to_the_second_bet),
    ];
    for (hands, sends, plays) in kinds {
        let when = &*format!("{hands} hands");
        for turn in 0..3 {
            let mut names = WIDE_NAMES;
            names.rotate_left(turn);
            let mut hand = first_dealt_with(names, deal(), Answers::of(sends, |_| None));
            hand.play_to_the_end(plays);
            let rows = hand.opens_the_page();
            let shown = rows.iter().filter(|it| !it.cards.is_empty()).count();
            assert_eq!((rows.len(), shown), (4, hands));
            for row in &rows {
                row.holds_everything(when);
            }
            assert_eq!(hand.unreadable(), NOTHING_WRONG, "{when}: {names:?}");
            let said: Vec<_> = rows.iter().flat_map(|it| it.words.clone()).collect();
            let whole = said.concat().replace(' ', "");
            for name in names {
                assert!(whole.contains(&name.replace(' ', "")), "{when}: {said:?}");
            }
        }
    }
}

/// "The same hand with other concealed cards gives the same page."
#[test]
fn concealed_cards_change_nothing_on_the_page() {
    let pages = [["9♦ 3♦", "8♦ 3♠"], ["K♣ K♦", "6♣ 3♥"]].map(|rest| {
        let mut hand = two_hands(rest);
        hand.play_to_the_end(calls);
        (hand.opens_the_page(), hand.words())
    });
    assert_eq!(pages[0], pages[1]);
}
