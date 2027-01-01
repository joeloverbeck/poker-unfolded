//! The table once a hand is won: the pot at its winner, the headline, the cards that are shown, and what
//! stands there of somebody who folded, who lost everything or whose chips nobody matched.
//!
//! The quotes are from issue #233 unless otherwise marked, and the places are those of the README of
//! `art/rounds/08-pot-and-movement`. It gives the upper edge of each line of the headline, which is a quarter
//! higher than its letters are large.

use bevy::math::{Rect, Vec2};

use super::at_the_table::{as_on_the_board, assert_place, numbers, plates, table_with};
use super::*;
use crate::chip::Chip;
use crate::played::LaidPot;

const BOARD: &str = "A♥ J♠ 6♣ K♦ 6♠";

/// Where the pot stands at its winner, from you on around the table: its left edge, its foot and its width.
pub const AT_THE_WINNER: [(f32, f32, f32); 4] = [
    (868.0, 1360.0, 262.0),
    (230.0, 1356.0, 280.0),
    (1396.0, 1286.0, 270.0),
    (2560.0, 1356.0, 280.0),
];

/// Deals the pair that makes three sixes on this board to whoever sits here, counted from you.
pub fn sixes_for(winner: usize) -> StagedDeal {
    let mut dealt = ["6♥ 5♥", "A♣ 9♦", "A♦ 8♣", "7♣ 2♠"];
    dealt.swap(0, winner);
    cards(dealt, BOARD)
}

pub fn chips(pot: &LaidPot) -> Vec<Chip> {
    pot.chips.iter().map(|it| it.1).collect()
}

/// "Each pot goes to its winner in turn [...] and stands where the boards have it."
#[test]
fn the_pot_stands_at_whoever_won_it() {
    for (winner, place) in AT_THE_WINNER.into_iter().enumerate() {
        let mut hand = dealt(sixes_for(winner), slowly);
        let mut lay = Vec::new();
        while hand.table().view().settlement.is_none() {
            assert_eq!(hand.won(), [], "nobody has won yet");
            match hand.pot() {
                Some(pot) => lay = chips(&pot),
                None => assert_eq!(hand.table().view().moment.position, 0),
            }
            hand.goes_on(calls);
        }
        assert_eq!(hand.pot(), None, "the middle is empty");
        let [won] = &hand.won()[..] else {
            panic!("one pot at {winner}");
        };
        assert_place(won, place);
        // The chips lie in it as they lay, and it has no number on the boards.
        assert_eq!((chips(won), &*won.number), (lay, ""));
        hand.is_clear("a pot at its winner");
    }
}

/// The hand of `moment-two-winners.jpg`, in which you fold on the turn.
pub fn two_winners() -> Played {
    let dealt = ["8♠ 7♠", "K♦ J♣", "K♠ Q♣", "A♥ 9♥"];
    let deal = cards(dealt, "K♥ 8♥ 3♠ 5♦ 2♥");
    let table = table_with(Seat::D, [235, 310, 260, 60]);
    at_the_table(table, deal, Answers::of(as_on_the_board, |_| None))
}

pub fn folds_on_the_turn(view: &View) -> Action {
    match (view.board.len(), view.target) {
        (4, 50) => Action::Fold,
        _ => calls(view),
    }
}

pub fn watch_for_the_showdown(hand: &mut Played, plays: impl Fn(&View) -> Action) {
    let shown = |event: &Event| matches!(event, Event::Showdown { .. });
    while !hand.table().view().history.last().is_some_and(shown) {
        hand.goes_on(&plays);
    }
}

/// Plays on until this many pots have been won.
fn until_won(hand: &mut Played, pots: usize, plays: impl Fn(&View) -> Action) {
    let won = |event: &&Event| matches!(event, Event::PotAwarded(_));
    while hand.table().view().history.iter().filter(won).count() < pots {
        hand.goes_on(&plays);
    }
}

/// "Each pot goes to its winner in turn, the highest side pot first [...]. The headline comes once the middle is
/// empty."
#[test]
fn two_pots_go_to_their_winners_one_after_the_other() {
    let mut hand = two_winners();
    watch_for_the_showdown(&mut hand, folds_on_the_turn);
    let lay = chips(&hand.pans()[0]);
    until_won(&mut hand, 1, folds_on_the_turn);
    let [pan] = &hand.won()[..] else {
        panic!("the side pot");
    };
    // Where it stands on that board, over two lines.
    assert_place(pan, (1396.0, 1270.0, 230.0));
    assert_eq!(chips(pan), lay);
    // The other one waits where it stood.
    assert_place(&hand.pot().expect("the main pot"), (1124.0, 1416.0, 385.0));
    assert_eq!(numbers(&mut hand), ["240"]);
    assert!(!hand.says("wins"), "{:?}", hand.words());
    hand.is_clear("one of two pots is won");

    until_won(&mut hand, 2, folds_on_the_turn);
    assert_eq!((hand.pot(), hand.pans()), (None, Vec::new()));
    let [pan, pot] = &hand.won()[..] else {
        panic!("both pots");
    };
    assert_place(pan, (1396.0, 1270.0, 230.0));
    assert_place(pot, AT_THE_WINNER[3]);
    // Round 8: "two of 56 at 1280 and 1354".
    let lines = [
        ("Dorn wins 240 with a flush", 1315.0),
        ("Calla wins 190: queen beats jack", 1389.0),
    ];
    for (line, middle) in lines {
        assert_eq!(hand.size_of(line), 56.0);
        let there = hand.place_of(line).expect("the line").center();
        assert!((there.x - 1636.0).abs() < 6.0 && (there.y - middle).abs() < 2.0);
    }
    assert_eq!(
        hand.gold(),
        ["board 1", "board 2", "board 5", "Dorn 1", "Dorn 2"]
    );
    hand.is_clear("two winners");
}

/// "Whoever wins several pots alone has one line with the whole sum." The pots stand beside each other.
#[test]
fn one_member_can_win_every_pot() {
    for (winner, place) in AT_THE_WINNER.into_iter().enumerate() {
        let mut dealt = ["A♣ A♦", "6♥ 5♥", "K♣ 8♣", "7♣ 2♠"];
        dealt.swap(0, winner);
        // Two have 200, so three pots are made whoever wins.
        let mut stacks = [200, 200, 32, 100];
        stacks.swap(1, winner);
        let table = table_with(Seat::D, stacks);
        let deal = cards(dealt, BOARD);
        let mut hand = at_the_table(table, deal, Answers::of(all_in, |_| None));
        hand.play_to_the_end(most);
        let won = hand.won();
        assert_eq!(won.len(), 3, "{won:?}");
        let pot = won.iter().find(|it| {
            let width = it.area.width();
            (width - place.2).abs() < 1.0
        });
        assert_place(pot.expect("the main pot"), place);
        let who = ["You win", "Bram wins", "Calla wins", "Dorn wins"][winner];
        assert!(hand.says(&format!("{who} 532")), "{:?}", hand.words());

        let mut taken = plates(false).to_vec();
        for name in ["Bram 1", "Bram 2", "Calla 1", "Calla 2", "Dorn 1", "Dorn 2"] {
            taken.push(hand.card(name));
        }
        taken.extend(hand.strip());
        taken.extend(won.iter().map(|it| it.area));
        for (index, pot) in won.iter().enumerate() {
            let own = taken.len() - won.len() + index;
            let others = taken.iter().enumerate().filter(|(it, _)| *it != own);
            for (_, other) in others {
                assert!(
                    pot.area.intersect(*other).is_empty(),
                    "{:?} {other:?}",
                    pot.area
                );
            }
        }
        hand.is_clear("three pots at one member");
    }
}

/// "Chips that nobody matched go back to whoever bet them before a pot is won, and nothing calls them winnings."
/// The unmatched 39 come back. Of the 454 left in the middle Bram takes 4 × 32, the owner and Calla split 3 × 68,
/// and the owner also takes the 2 × 61 above Calla's all-in.
#[test]
fn chips_that_nobody_matched_go_back_before_a_pot_is_won() {
    for (shorter, back_to) in [(Seat::D, "you"), (Seat::A, "Dorn")] {
        let mut table = staged_hand::table();
        table.members.get_mut(&shorter).unwrap().stack = 161;
        let mut hand = at_the_table(table, staged_hand::cards(), Answers::of(all_in, |_| None));
        hand.watch();
        hand.goes_on(most);
        let mut pans = Vec::new();
        while !matches!(hand.table().view().history.last(), Some(Event::Returned(_))) {
            pans = hand.pans();
            hand.until_due();
        }
        // They lay in the last side pot. They are taken from the top, and the others stay as they lay.
        let before = pans.pop().expect("two side pots");
        let after = hand.pans().pop().expect("two side pots");
        assert_eq!((&*before.number, &*after.number), ("161", "122"));
        let (lay, lies) = (chips(&before), chips(&after));
        assert_eq!((lay.len(), lies.len()), (25, 21));
        let gone = lay.iter().filter(|it| !lies.contains(it));
        let lowest = gone.map(|it| it.at.y).fold(f32::MAX, f32::min);
        assert!(lies.iter().all(|it| lay.contains(it) && it.at.y <= lowest));
        assert_eq!(numbers(&mut hand), ["128", "204", "122"]);
        assert_eq!(hand.won(), []);
        // They are in their stack again, and the line above the field says so.
        let name = if shorter == Seat::D { "You" } else { "Dorn" };
        let stack = hand.stack_beside(name);
        assert_eq!(hand.lines_on(stack.inflate(1.0))[0].1, "39");
        assert!(hand.says(&format!("39 go back to {back_to}.")));
        for winnings in ["win", "+"] {
            assert!(!hand.says(winnings), "{:?}", hand.words());
        }
        hand.is_clear("the return");

        // The pots that are left keep their places until the last has gone.
        let stood = hand.pot().expect("the pot").area;
        until_won(&mut hand, 1, calls);
        assert_eq!(numbers(&mut hand), ["128", "204"]);
        assert_eq!(hand.pot().expect("the pot").area, stood);
        assert_place(&hand.won()[0], (868.0, 1360.0, 222.7));
        hand.is_clear("the first award");
        until_won(&mut hand, 2, calls);
        assert_eq!(
            (numbers(&mut hand), hand.won().len()),
            (vec!["128".to_owned()], 1)
        );
        hand.is_clear("the pot that is split");

        hand.play_to_the_end(calls);
        assert_place(&hand.won()[0], AT_THE_WINNER[1]);
        assert_place(&hand.won()[1], (868.0, 1360.0, 222.7));
        hand.says_all(&[
            "Bram wins 128 with three of a kind",
            "You and Calla split 204",
            "You win 122",
        ]);
        hand.is_clear("the three awards");
    }
}

/// Issue #186. Four equal stacks at the staged table's limit make one pot.
/// The sixes win it all, whether the owner or the member on the left holds them.
#[test]
fn the_whole_table_can_go_to_one_member() {
    for (winner, name) in ["You", "Bram"].into_iter().enumerate() {
        let table = table_with(Seat::D, [250_000_000; 4]);
        let members = Answers::of(all_in, |_| None);
        let mut hand = at_the_table(table, sixes_for(winner), members);
        watch_for_the_showdown(&mut hand, most);
        assert_eq!(hand.pot().expect("the pot").number, "1000000000");
        hand.is_clear("all four stacks in the pot");
        hand.play_to_the_end(calls);
        assert_eq!(hand.won().len(), 1);
        assert!(hand.found(name).max.x < hand.stack_beside(name).min.x);
        hand.is_clear("one winner");
    }
}

/// The hand in which you and Petronella tie for 241, and 121 of them go to you.
pub fn a_split_pot() -> Played {
    let names = ["You", "Petronella", "Hedvig", "Casimir"].map(str::to_owned);
    let table = StagedTable::for_a_new_evening(names, Seat::A, Seat::C);
    let deal = cards(["A♣ 9♦", "A♦ 8♣", "7♣ 2♠", "6♥ 5♥"], BOARD);
    let sends = |question: &Question, _: u32| {
        let plays = |view: &View| match (view.seat, view.board.len(), view.target) {
            (Seat::B, 0, 2) => Action::Raise { to: 120 },
            (Seat::B, ..) => calls(view),
            _ => Action::Fold,
        };
        vec![(SECOND, reply(question, plays))]
    };
    at_the_table(table, deal, Answers::of(sends, |_| None))
}

/// "'You and Petronella split 241' stands there with A♣ 9♦ against A♦ 8♣ on A♥ J♠ 6♣ K♦ 6♠. The pot is gone from
/// the middle, and no pot stands at either of them." And: "in a tie the cards that count for each winner" are
/// edged in gold.
#[test]
fn a_pot_that_is_split_is_gone() {
    let mut hand = a_split_pot();
    hand.play_to_the_end(calls);
    assert_eq!((hand.pot(), hand.won()), (None, Vec::new()));
    let headline = hand.place_of("You and Petronella split 241");
    let headline = headline.expect("the headline");
    assert!((headline.center().x - 1636.0).abs() < 6.0, "{headline:?}");
    assert!(headline.width() <= 1012.0, "{headline:?}");
    // The table's names for these seats are Bram, Calla and Dorn.
    let gold = [
        "board 1", "board 3", "board 4", "board 5", "yours 1", "Bram 1",
    ];
    assert_eq!(hand.gold(), gold);
    hand.is_clear("a split pot");
}

/// Round 8: "One line of 112 at 1290, smaller where it would be wider than 1010".
#[test]
fn the_headline_is_as_large_as_it_fits() {
    let mut hand = dealt(sixes_for(0), slowly);
    hand.play_to_the_end(calls);
    let short = hand.place_of("You win 8").expect("the headline");
    assert_eq!(hand.size_of("You win 8"), 112.0);
    let off = short.center() - Vec2::new(1636.0, 1360.0);
    assert!(off.length() < 6.0, "{off:?}");

    let mut hand = dealt(sixes_for(1), slowly);
    hand.play_to_the_end(calls);
    let line = "Bram wins 8 with three of a kind";
    let long = hand.place_of(line).expect("the headline");
    assert!((1000.0..1012.0).contains(&long.width()), "{long:?}");
    let size = hand.size_of(line);
    assert!((60.0..112.0).contains(&size), "{size}");
}

/// "The longest names fit in the headline, on two lines if they must."
#[test]
fn the_longest_names_fit_in_the_headline() {
    // Where the member across wins, the pot stands over the two lines as on the board of two winners.
    let over_two_lines = (1396.0, 1270.0, 230.0);
    for (name, winner, place) in [
        (WIDE_NAMES[0], 1, AT_THE_WINNER[1]),
        (WIDE_NAMES[1], 1, AT_THE_WINNER[1]),
        (WIDE_NAMES[2], 1, AT_THE_WINNER[1]),
        (WIDE_NAMES[0], 2, over_two_lines),
    ] {
        let mut names = ["Bram", "Calla", "Dorn"];
        names[winner - 1] = name;
        let answers = Answers::of(slowly, |_| None);
        let mut hand = first_dealt_with(names, sixes_for(winner), answers);
        hand.play_to_the_end(calls);
        assert_place(&hand.won()[0], place);
        let lines = hand.lines_on(Rect::new(1124.0, 1270.0, 2149.0, 1440.0));
        let [first, second] = &lines[..] else {
            panic!("two lines: {lines:?}");
        };
        let whole = format!("{} {}", first.1, second.1);
        assert_eq!(whole, format!("{name} wins 8 with three of a kind"));
        for (place, line) in &lines {
            assert!(place.min.x >= 1124.0 && place.max.x <= 2149.0, "{place:?}");
            // The name stands on their plate too, much smaller.
            let size = hand.sizes_of(line).pop().expect("the line");
            assert!(size > 40.0, "{line} {size}");
        }
        hand.is_clear("a long name wins");
    }
}

/// "The cards of everybody still in lie face up beside their names, the losing ones too. When everybody else
/// folded, no card is shown."
#[test]
fn the_cards_of_everybody_still_in_lie_beside_their_names() {
    let mut hand = two_winners();
    hand.play_to_the_end(folds_on_the_turn);
    let plates = plates(false);
    let shown = [
        ("Bram", ["K", "J"], plates[1]),
        ("Calla", ["K", "Q"], plates[2]),
        ("Dorn", ["A", "9"], plates[3]),
    ];
    for (name, ranks, plate) in shown {
        for (index, rank) in ranks.into_iter().enumerate() {
            let card = hand.card(&format!("{name} {}", index + 1));
            let on_it = hand.lines_on(card);
            assert!(on_it.iter().any(|it| it.1 == rank), "{name}: {on_it:?}");
            let far = (card.min.x - plate.max.x).max(plate.min.x - card.max.x);
            assert!((0.0..165.0).contains(&far), "{name}: {far}");
        }
    }

    let folds = |question: &Question, _: u32| {
        let plays = |view: &View| match view.seat {
            Seat::B if view.target == 2 => Action::Raise { to: 20 },
            _ => Action::Fold,
        };
        vec![(SECOND, reply(question, plays))]
    };
    let mut hand = known(folds);
    hand.play_to_the_end(|_| Action::Fold);
    assert_eq!(
        hand.areas_of("covered card"),
        [],
        "the winner has none either"
    );
    for name in ["Bram 1", "Bram 2", "Calla 1", "Calla 2", "Dorn 1", "Dorn 2"] {
        let card = hand.card(name);
        assert_eq!(hand.lines_on(card), [], "{name}");
    }
}

/// "An owner who folded sees 'Folded' where the name of their hand stood, two cards face down below it, and
/// their own cards dimmed. No other hand stands in that place."
#[test]
fn an_owner_who_folded_sees_that_in_place_of_a_hand() {
    let mut hand = two_winners();
    let left_of_your_cards = Rect::new(0.0, 1440.0, 540.0, 1728.0);
    while hand.table().choices().is_none() || hand.table().view().target != 50 {
        hand.goes_on(calls);
    }
    let lines = hand.lines_on(left_of_your_cards);
    assert!(lines.iter().any(|it| it.1 == "Pair of eights"), "{lines:?}");
    let bright = hand.in_the_strip();
    while !hand.table().hand_is_over() {
        hand.goes_on(folds_on_the_turn);
        let lines = hand.lines_on(left_of_your_cards);
        let words: Vec<&str> = lines.iter().map(|it| &*it.1).collect();
        assert_eq!(words, ["Folded"]);
        let cards = hand.areas_of("folded card");
        assert_eq!(cards.len(), 2);
        assert!(
            cards
                .iter()
                .all(|it| left_of_your_cards.contains(it.center()))
        );
        // Nothing says so a second time above the plate.
        assert_eq!(hand.times("FOLDED"), 0);
        // Your two cards stand last, and there is a veil on each.
        let dimmed = hand.in_the_strip();
        for (card, was) in dimmed[5..].iter().zip(&bright[5..]) {
            assert_eq!(card.len(), was.len() + 1, "{card:?}");
        }
        let gold = hand.gold();
        assert!(gold.iter().all(|it| !it.starts_with("yours")), "{gold:?}");
        hand.is_clear("you have folded");
    }
}

/// "A member who lost everything shows 0 until they buy in. Then the new stack stands there, with 'BOUGHT IN 200'
/// until the owner continues."
#[test]
fn whoever_lost_everything_shows_that_they_bought_in() {
    let mut hand = dealt(sixes_for(1), all_in);
    let bought = "BOUGHT IN 200";
    let stack = |hand: &mut Played| {
        let stack = hand.stack_beside("Calla");
        hand.lines_on(stack.inflate(1.0))[0].1.clone()
    };
    until_won(&mut hand, 1, most);
    assert_eq!((&*stack(&mut hand), hand.says(bought)), ("0", false));
    while hand.table().waits_for().is_none() {
        hand.until_due();
    }
    // Calla keeps the mark that says why she is asked. The sheet has what she does now.
    assert!(hand.says("ALL-IN") && !hand.says("Thinking"));
    hand.watch_for(|event| matches!(event, Event::Rebought { seat: Seat::C, .. }));
    assert_eq!(&*stack(&mut hand), "200");
    let so_far = hand.so_far();
    assert_eq!(so_far.last().map(|it| &**it), Some("Calla buys 200."));
    let plate = plates(false)[2];
    let label = hand.found(bought);
    assert!((label.center().x - plate.center().x).abs() < 1.0);
    assert!((label.center().y - (plate.min.y - 8.0)).abs() < 3.0);
    hand.is_clear("somebody has bought in");
    hand.presses(Press::ToTheSheet { after: 1 });
    assert!(!hand.says(bought));
    hand.presses(Press::ToTheTable { after: 1 });
    assert!(hand.on_show("back") && !hand.says(bought));
}

/// "Nothing but 'Continue' stands beside 'Say', also while several pots are won one after another." It stands
/// where the boards have it.
#[test]
fn only_continue_stands_beside_say() {
    let beside_say = Rect::new(2385.0, 1500.0, 3060.0, 1728.0);
    // Everybody folds to your bet, and it goes back before the pot is won.
    let mut hand = known(folds_to_your_bet);
    let went_back = |event: &Event| matches!(event, Event::Returned(_));
    while !hand.table().view().history.iter().any(went_back) {
        hand.goes_on(bets_on_the_flop);
    }
    while !hand.table().hand_is_over() {
        assert_eq!(hand.lines_on(beside_say), []);
        hand.until_due();
    }

    let mut hand = three_pots(Answers::of(all_in, |_| None));
    watch_for_the_showdown(&mut hand, most);
    while !hand.table().hand_is_over() {
        assert_eq!(hand.lines_on(beside_say), []);
        assert!(!hand.on_show("fold") && !hand.on_show("continue"));
        hand.until_due();
    }
    let place = hand.area_of("continue");
    assert_eq!(place, Rect::new(2390.0, 1506.0, 3040.0, 1714.0));
    let on_it = hand.lines_on(place).into_iter().map(|it| it.1);
    let on_it: Vec<String> = on_it.collect();
    assert_eq!(
        on_it,
        ["Continue", "Everyone\u{2019}s chips and the next hand"]
    );
    // The headline says how it ended, so nothing above the field does.
    assert!(!hand.says("The hand is over."));
}

/// "'Looking back' says which moment it is and what was done last, and no longer who put in what or who could
/// win."
#[test]
fn looking_back_says_only_what_was_done_last() {
    let mut hand = three_pots(Answers::of(all_in, |_| None));
    hand.play_to_the_end(most);
    hand.watch_for(|event| matches!(event, Event::Rebought { .. }));
    for (moment, done) in [
        (13, "The main pot, 128, goes to Bram. The hand is over."),
        (
            12,
            "Side pot 1, 204, is split. The next pot is awarded next.",
        ),
    ] {
        hand.presses(Press::Earlier);
        let panel = hand.area_of("looking back");
        let mut words = hand.lines_on(panel);
        words.retain(|it| it.1 != "So far");
        words.sort_by_key(|it| (it.0.center().y / 20.0).round() as i32);
        let words: Vec<&str> = words.iter().map(|it| &*it.1).collect();
        let which = format!("moment {moment} of 14");
        let waits = "What is said waits until you are back at the live moment.";
        // The empty one is the line that has its numbers in gold.
        assert_eq!(words, ["Looking back", &*which, "", waits]);
        assert!(hand.says(done), "{:#?}", hand.words());
        for before in ["each from", "could win it"] {
            assert!(!hand.says(before), "{:?}", hand.words());
        }
        hand.is_clear("looking back at a pot that was won");
    }
}

/// Issue #86: "The winning cards are edged in gold". Gold are the five that won, here Bram's
/// third six with both sixes, the ace and the king of the board.
#[test]
fn the_five_cards_that_won_are_gold() {
    let mut hand = known(slowly);
    hand.play_to_the_end(calls);
    let five = ["board 1", "board 3", "board 4", "board 5", "Bram 1"];
    assert_eq!(hand.gold(), five);
    // Your own five lost.
    assert_eq!(hand.gold_in(YOUR_FIVE), 0);

    let mut hand = dealt(sixes_for(0), slowly);
    hand.play_to_the_end(calls);
    assert_eq!(hand.gold_in(YOUR_FIVE), 3);
    // What the last card changed is no longer said, as on the boards.
    let name = hand.place_of("Three sixes").expect("your hand");
    let below = Rect::new(0.0, name.max.y, 540.0, YOUR_FIVE.min.y);
    assert_eq!(hand.lines_on(below), []);
}

/// Where the five cards of your hand begin, below its name.
const YOUR_FIVE: Rect = Rect {
    min: Vec2::new(40.0, 1565.0),
    max: Vec2::new(500.0, 1580.0),
};

/// Author-derived: two straights to the ten share the pot. The owner has a nine of their own,
/// and Calla needs the one on the board. House rules: no suit outranks another, so the pot is
/// split.
#[test]
fn the_cards_of_everyone_who_shares_a_pot_are_gold() {
    let deal = cards(["T♣ 9♦", "A♥ 3♥", "T♦ 2♣", "Q♣ 4♦"], "6♠ 7♥ 8♣ 9♠ K♦");
    let mut hand = dealt(deal, slowly);
    hand.play_to_the_end(calls);
    assert!(hand.says("You and Calla split 8"));
    let gold = [
        "board 1", "board 2", "board 3", "board 4", "yours 1", "yours 2", "Calla 1",
    ];
    assert_eq!(hand.gold(), gold);
    // Issue #231: "'This hand', 'this round' and 'earlier rounds' are gone."
    assert!(!hand.says("this hand"), "{:?}", hand.words());
}

/// Everybody folds to the owner's bet on the flop. No card has won anything, on the board or
/// off it.
#[test]
fn a_win_by_folds_leaves_no_card_gold() {
    let mut hand = known(folds_to_your_bet);
    hand.play_to_the_end(bets_on_the_flop);
    assert!(hand.says("You win 8"));
    assert_eq!(hand.gold(), Vec::<&str>::new());
    assert_eq!(hand.gold_in(YOUR_FIVE), 0);
}

/// Everybody calls before the flop, and folds once you have bet on it.
fn folds_to_your_bet(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match (view.board.len(), view.target) {
        (0, _) => calls(view),
        (_, 0) => Action::Check,
        _ => Action::Fold,
    };
    vec![(SECOND, reply(question, plays))]
}

fn bets_on_the_flop(view: &View) -> Action {
    match view.board.is_empty() {
        true => calls(view),
        false => Action::Bet { to: 20 },
    }
}
