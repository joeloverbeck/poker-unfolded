//! A pot on its way to whoever won it, and what comes with that. How the table is once all of it has come to rest
//! is in `how_a_hand_ends`, and how chips fly in `chips_falling`.
//!
//! The quotes are from issue #238 unless otherwise marked.

use bevy::prelude::{Rect, Vec2};

use super::at_the_table::{assert_place, numbers, table_with};
use super::chips_falling::LEAVES;
use super::how_a_hand_ends::{AT_THE_WINNER, a_split_pot, chips, sixes_for, two_winners};
use super::how_a_hand_ends::{folds_on_the_turn, watch_for_the_showdown};
use super::moving::seconds;
use super::*;

/// Plays on until this many pots have been awarded, and stays at the first moment of what follows from the last.
pub fn until_it_goes(hand: &mut Played, pots: usize, plays: impl Fn(&View) -> Action) {
    let won = |event: &&Event| matches!(event, Event::PotAwarded(_));
    while hand.table().view().history.iter().filter(won).count() < pots {
        hand.next();
        hand.stop_within(Duration::ZERO);
        hand.goes_on(&plays);
    }
}

/// Where a pot stands: its left edge, its foot and its width.
fn place(pot: Rect) -> (f32, f32, f32) {
    (pot.min.x, pot.max.y, pot.width())
}

/// "The pot slides to its winner in 0.95 seconds with its chips in it and stays there. The stack then counts up to
/// the game's number."
#[test]
fn the_pot_slides_to_its_winner_and_then_their_stack_counts_up() {
    for (winner, ends) in AT_THE_WINNER.into_iter().enumerate() {
        let mut hand = dealt(sixes_for(winner), slowly);
        watch_for_the_showdown(&mut hand, calls);
        let (stood, before) = (hand.pot().expect("the pot"), hand.reads(winner));
        until_it_goes(&mut hand, 1, calls);
        let to = Vec2::new(ends.0 + 0.5 * ends.2, ends.1);
        let foot = |pot: Rect| Vec2::new(pot.center().x, pot.max.y);
        let mut away = foot(stood.area).distance(to);
        for time in [0.0, 0.1, 0.3, 0.5, 0.7, 0.9] {
            hand.on_to(seconds(time));
            let pot = hand.pot().expect("it is on its way");
            let now = foot(pot.area).distance(to);
            assert!(now <= away + 0.5, "it turns back after {time} s");
            away = now;
            assert_eq!(chips(&pot), chips(&stood), "its chips go with it");
            assert_eq!(hand.reads(winner).stack, before.stack, "after {time} s");
        }
        hand.on_to(seconds(0.95));
        assert_place(&hand.pot().expect("it has arrived"), ends);

        let (mut time, mut last) = (0.95, before.stack);
        while hand.moves() {
            time += 0.05;
            hand.on_to(seconds(time));
            let now = hand.reads(winner).stack;
            assert!((last..=200 + 6).contains(&now), "{now} after {time} s");
            last = now;
            let there = hand.pot().or_else(|| hand.won().pop());
            assert_place(&there.expect("it stays there"), ends);
        }
        assert_eq!(last, 206);
        // Round 8: "the stack counts up for about a second".
        assert!((1.7..2.4).contains(&time), "{time} s");
    }
}

/// "Several pots go one after the other, the highest side pot first, and each stack counts up as its pot arrives."
#[test]
fn several_pots_go_one_after_the_other() {
    let mut hand = two_winners();
    watch_for_the_showdown(&mut hand, folds_on_the_turn);
    let (pot, pan) = (hand.pot().expect("the pot"), hand.pans().remove(0));
    until_it_goes(&mut hand, 1, folds_on_the_turn);
    hand.on_to(seconds(0.5));
    let on_its_way = hand.pans().remove(0).area;
    assert!(on_its_way.min.distance(pan.area.min) > 50.0);
    assert_eq!(hand.pot().expect("it waits").area, pot.area);
    assert_eq!(numbers(&mut hand)[0], "240");
    hand.next();
    let (calla, dorn) = (hand.reads(2).stack, hand.reads(3).stack);
    assert_eq!((calla, dorn), (310, 0), "190 came to 120");
    let stands = hand.won().remove(0);

    until_it_goes(&mut hand, 2, folds_on_the_turn);
    hand.on_to(seconds(0.5));
    assert!(hand.pot().expect("on its way").area.min.x > pot.area.min.x + 100.0);
    assert_eq!(place(hand.pans().remove(0).area), place(stands.area));
    assert_eq!(hand.reads(3).stack, 0);
    hand.next();
    assert_eq!((hand.reads(2).stack, hand.reads(3).stack), (310, 240));
}

/// A pan that stands where the main pot belongs makes room when that comes too.
#[test]
fn what_one_member_has_won_already_makes_room() {
    for (winner, ends) in AT_THE_WINNER.into_iter().enumerate() {
        let mut dealt = ["A♣ A♦", "6♥ 5♥", "K♣ 8♣", "7♣ 2♠"];
        dealt.swap(0, winner);
        let mut stacks = [200, 200, 200, 100];
        stacks.swap(3, if winner == 3 { 1 } else { 3 });
        let deal = cards(dealt, "A♥ J♠ 6♣ K♦ 6♠");
        let table = table_with(Seat::D, stacks);
        let mut hand = at_the_table(table, deal, Answers::of(all_in, |_| None));
        until_it_goes(&mut hand, 1, most);
        hand.next();
        let stood = hand.won().remove(0).area;
        until_it_goes(&mut hand, 2, most);
        assert_place(&hand.pans()[0], place(stood));
        hand.on_to(seconds(0.95));
        assert_place(&hand.pot().expect("the main pot"), ends);
        let pan = hand.pans().remove(0).area;
        hand.next();
        assert!(
            hand.won()
                .iter()
                .any(|it| it.area.min.distance(pan.min) < 1.0)
        );
        assert!(pan.min.distance(stood.min) > 100.0);
    }
}

/// "The chips of a split pot fly from the middle to each winner by their share, an odd chip included. Then the empty
/// pot goes away."
#[test]
fn the_chips_of_a_split_pot_fly_to_each_winner() {
    let mut hand = a_split_pot();
    watch_for_the_showdown(&mut hand, calls);
    let (stood, lay) = (
        hand.pot().expect("the pot").area,
        chips(&hand.pot().unwrap()),
    );
    let before = [0, 1].map(|who| hand.reads(who).stack);
    until_it_goes(&mut hand, 1, calls);
    let (mut flew, mut time) = ([0, 0], 0.0);
    let mut last = [0, 1].map(|who| hand.reads(who));
    let mut seen = std::collections::BTreeSet::new();
    while hand.moves() {
        for chip in hand.in_the_air() {
            let away = [0, 1].map(|who| chip.middle.distance(LEAVES[who]));
            if seen.insert(chip.number) {
                let from = stood.inflate(90.0);
                assert!(from.contains(chip.middle), "it leaves at {:?}", chip.middle);
            }
            for who in [0, 1] {
                flew[who] += usize::from(away[who] < 60.0);
            }
        }
        let now = [0, 1].map(|who| hand.reads(who));
        for who in [0, 1] {
            assert!(now[who].stack >= last[who].stack, "after {time} s");
        }
        let there: u32 = now[0].pots.iter().sum();
        let gone = 241 - there;
        let come = now[0].stack + now[1].stack - before[0] - before[1];
        assert!(come <= gone, "{come} of {gone} have come after {time} s");
        last = now;
        if let Some(pot) = hand.pot() {
            assert_place(&pot, place(stood));
        }
        time += 0.02;
        hand.on_to(seconds(time));
    }
    assert_eq!(seen.len(), lay.len(), "every chip flies");
    assert!(flew[0] > 0 && flew[1] > 0, "{flew:?}");
    let ends = [0, 1].map(|who| hand.reads(who).stack);
    assert_eq!([ends[0] - before[0], ends[1] - before[1]], [121, 120]);
    assert_eq!((hand.pot(), hand.won()), (None, Vec::new()));
    assert!((1.5..3.5).contains(&time), "{time} s");
}

/// A side pot that is split while the main pot is not: that one stays where it is, and goes afterwards.
#[test]
fn a_side_pot_can_be_split_while_the_main_pot_waits() {
    let mut hand = three_pots(Answers::of(all_in, |_| None));
    until_it_goes(&mut hand, 1, most);
    hand.next();
    let (pot, before) = (
        hand.pot().expect("the pot").area,
        [0, 2].map(|who| hand.reads(who).stack),
    );
    until_it_goes(&mut hand, 2, most);
    hand.on_to(seconds(0.5));
    assert!(!hand.in_the_air().is_empty());
    assert_eq!(hand.pot().expect("the pot").area, pot);
    hand.next();
    assert_eq!(hand.pans(), Vec::new());
    assert_eq!(hand.pot().expect("the pot").area, pot);
    let after = [0, 2].map(|who| hand.reads(who).stack);
    assert_eq!([after[0] - before[0], after[1] - before[1]], [102, 102]);
}

/// A pan with fewer chips than there are winners: whoever gets none of them has to wait for those that fly.
#[test]
fn nobody_gets_their_share_before_a_chip_has_flown() {
    // You and Petronella put in one more than the others, and tie for those 2 and for the rest.
    let deal = cards(["A♣ 9♦", "A♦ 8♣", "7♣ 2♠", "6♥ 5♥"], "A♥ J♠ 6♣ K♦ 6♠");
    let table = table_with(Seat::D, [101, 101, 100, 100]);
    let mut hand = at_the_table(table, deal, Answers::of(all_in, |_| None));
    until_it_goes(&mut hand, 1, most);
    let (mut time, mut flew) = (0.0, false);
    while [0, 1].iter().all(|who| hand.reads(*who).stack == 0) {
        flew |= !hand.in_the_air().is_empty();
        time += 0.02;
        hand.on_to(seconds(time));
    }
    assert!(flew && time > 0.3, "{time} s");
    hand.next();
    assert_eq!([0, 1].map(|who| hand.reads(who).stack), [1, 1]);
}

/// Nobody has won the big blind that flies back where nobody posted the small one. The pot is empty then, and goes
/// away as one does that was split.
#[test]
fn a_pot_that_nobody_wins_goes_away_softly() {
    // Calla posted the last big blind and has left since.
    let mut table = table_with(Seat::B, [200; 4]);
    table.members.remove(&Seat::C);
    table.previous_big_blind = Some(Seat::C);
    let folds = |question: &Question, _: u32| vec![(SECOND, reply(question, |_| Action::Fold))];
    let mut deal = sixes_for(0);
    deal.private_cards.remove(&Seat::C);
    let mut hand = at_the_table(table, deal, Answers::of(folds, |_| None));
    while hand.table().live_view().settlement.is_none() {
        hand.next();
        hand.stop_within(Duration::ZERO);
        hand.goes_on(|_| Action::Fold);
    }
    let mut seen = Vec::new();
    let mut time = 0.0;
    while hand.moves() {
        seen.extend(hand.controls_on_their_way("pot").first().map(|it| it.there));
        time += 0.02;
        hand.on_to(seconds(time));
    }
    assert_eq!(hand.pot(), None);
    assert_eq!(seen[0], 1.0);
    assert!(seen.iter().any(|it| (0.2..0.8).contains(it)), "{seen:?}");
    assert!(seen.is_sorted_by(|one, other| one >= other), "{seen:?}");
}

/// "The headline rises and grows into its place once the middle is empty, and 'Continue' follows half a second
/// later."
#[test]
fn the_headline_comes_once_the_middle_is_empty_and_then_continue() {
    let alone = || {
        (
            dealt(sixes_for(1), slowly),
            "Bram wins 8 with three of a kind",
        )
    };
    let shared = || (a_split_pot(), "You and Petronella split 241");
    for begin in [&alone as &dyn Fn() -> _, &shared] {
        let (mut rest, headline) = begin();
        rest.play_to_the_end(calls);
        let rests = [headline, "Continue"].map(|it| rest.line_on_its_way(it).expect(it).middle);
        let (mut hand, _) = begin();
        until_it_goes(&mut hand, 1, calls);
        let (mut came, mut time) = ([None, None], 0.0);
        let mut last = [(0.0, 0.0, f32::MAX); 2];
        while hand.moves() {
            for (index, line) in [headline, "Continue"].into_iter().enumerate() {
                let Some(now) = hand.line_on_its_way(line) else {
                    assert_eq!(came[index], None, "{line} is gone again after {time} s");
                    continue;
                };
                if came[index].is_none() {
                    came[index] = Some(time);
                    assert!(
                        now.there < 0.5 && now.middle.y > rests[index].y + 10.0,
                        "{now:?}"
                    );
                    // No pot covers the place.
                    let middle = Vec2::new(1536.0, 1380.0);
                    assert!(hand.pot().is_none_or(|it| !it.area.contains(middle)));
                }
                let (there, large, y) = last[index];
                assert!(now.there >= there && now.large >= large && now.middle.y <= y);
                last[index] = (now.there, now.large, now.middle.y);
            }
            time += 0.05;
            hand.on_to(seconds(time));
        }
        let [Some(headline_came), Some(way_on_came)] = came else {
            panic!("{came:?}");
        };
        let later = way_on_came - headline_came;
        assert!((0.44..0.56).contains(&later), "{later} s");
        for (line, rests) in [headline, "Continue"].into_iter().zip(rests) {
            let now = hand.line_on_its_way(line).expect(line);
            assert!(now.there == 1.0 && now.large == 1.0 && now.middle.distance(rests) < 0.5);
        }
    }
}

/// "'Continue' can be pressed before that, as every button can." The first moments are left to a press that was meant
/// for what stood there before.
#[test]
fn continue_can_be_pressed_before_it_is_there() {
    let at = |time: f32| {
        let mut hand = dealt(sixes_for(1), slowly);
        until_it_goes(&mut hand, 1, calls);
        hand.on_to(seconds(time));
        assert!(
            !hand.says("Continue"),
            "nothing is seen of it after {time} s"
        );
        hand.clicks(Press::ToTheSheet { after: 1 }, 1);
        hand
    };
    let hand = at(0.5);
    assert!(hand.table().at_the_sheet());
    let mut hand = at(0.3);
    assert!(!hand.table().at_the_sheet() && !hand.moves());
    assert!(hand.says("Continue") && hand.says("Bram wins 8"));
    hand.later(crate::JUST_NOW);
    hand.presses(Press::ToTheSheet { after: 1 });
    assert!(hand.table().at_the_sheet());
    // Whoever goes on has seen the end, so the next hand needs no more time.
    hand.presses(Press::Deal { after: 1 });
    assert_eq!(hand.table().live_view().moment.hand, 2);
}

/// Spec #229: "The name of my hand, the five small cards, gold edges and the headline come when the card or pot they
/// tell of has arrived."
#[test]
fn what_tells_of_a_pot_waits_until_it_has_arrived() {
    let mut hand = dealt(sixes_for(0), slowly);
    watch_for_the_showdown(&mut hand, calls);
    let before = hand.gold();
    until_it_goes(&mut hand, 1, calls);
    for time in [0.0, 0.5, 0.9] {
        hand.on_to(seconds(time));
        assert_eq!(hand.gold(), before, "after {time} s");
    }
    hand.next();
    assert_eq!(
        hand.gold(),
        ["board 1", "board 3", "board 4", "board 5", "yours 1"]
    );
}
