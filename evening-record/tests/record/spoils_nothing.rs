//! The version to read holds no card that the table did not see.

use std::collections::BTreeSet;

use poker_unfolded::{Card, Seed, StagedDeal};
use running_evening::{Asks, News, TurnedAway, WaitsFor};

use super::playing::*;
use super::support::*;

/// Two hands, the first with these cards and the second the same for every caller. Everybody always
/// talks, and each member's session ends over their first decision in each hand. The first attempt to
/// wake them fails, and the second brings a fresh one. The owner pauses before each decision. Gives
/// the two files.
fn played(deal: StagedDeal, plays: Plays) -> (String, String) {
    let mut seats = Scripted::new(4.0, plays);
    seats.says = everybody_always_talks;
    let not_awake = TurnedAway {
        why: "Nobody opens.".to_owned(),
        remedy: "Try again.".to_owned(),
    };
    let first_fails = [News::TurnedAway(not_awake), News::Here].map(|news| Some((1.0, news)));
    seats.wakings = first_fails.into_iter().cycle().take(20).collect();
    let mut it = Playing::new(dealt(deal), seats);
    let mut ended = BTreeSet::new();
    for _ in 0..20_000 {
        it.pass();
        if let Some(last) = it.seats.asked.last()
            && matches!(last.asks, Asks::Decide(_))
            && ended.insert((last.seat, last.view.moment.hand))
        {
            let (seat, session) = (last.seat, last.session);
            it.seats.ends(seat, session, it.now);
            continue;
        }
        if SEATS
            .map(|seat| it.does(|evening| evening.wake(seat)))
            .contains(&true)
        {
            continue;
        }
        let hand = it.evening.view().moment.hand;
        match it.evening.waits_for() {
            WaitsFor::Reading => {
                let line = it.evening.unread().expect("a line").number;
                it.does(|evening| evening.read(line));
            }
            WaitsFor::YourDecision => {
                it.does(|evening| evening.hold(true));
                it.later(30.0);
                it.does(|evening| evening.hold(false));
                it.does(|evening| act(evening, plays));
            }
            WaitsFor::Deal if it.evening.looks_for_words().is_none() && hand == 1 => {
                assert!(it.does(|evening| evening.deal(1, Seed::recorded(77))));
            }
            WaitsFor::Deal | WaitsFor::YourBuyIn if it.evening.looks_for_words().is_none() => {
                it.does(|evening| evening.end());
                return (it.to_read(), it.with_every_card());
            }
            _ => it.now += seconds(0.1),
        }
    }
    panic!("it never ended, at {:?}", it.evening.view().moment);
}

/// "The same evening with different concealed cards and the same public play gives the same version
/// to read, until a showdown reveals the difference."
#[test]
fn other_concealed_cards_give_the_same_version_to_read() {
    // They lie nowhere in the deal.
    let others = [["Q\u{2665}", "4\u{2665}"], ["T\u{2663}", "3\u{2666}"]];
    let until_a_showdown = |written: &str| -> Vec<String> {
        let shows = |line: &&str| line.contains(" shows ") || line.contains("You show ");
        let lines = written.lines().take_while(|line| !shows(line));
        lines.map(str::to_owned).collect()
    };
    let (mut whole, mut until_then) = (0, 0);
    for plays in [folds as Plays, varies] {
        let (to_read, full) = played(diagnostic_deal(), plays);
        let first_hand = to_read.split("\nHAND 2\n").next().expect("the first hand");
        let shown = first_hand.contains(" shows ");
        for seat in SEATS {
            for pair in others {
                let pair: [Card; 2] = pair.map(|card| card.parse().expect("a card"));
                let mut otherwise = diagnostic_deal();
                otherwise.private_cards.insert(seat, pair);
                let (to_read_then, full_then) = played(otherwise, plays);
                assert_ne!(full, full_then, "the full file has the cards of {seat:?}");
                if shown {
                    assert_eq!(until_a_showdown(&to_read), until_a_showdown(&to_read_then));
                    until_then += 1;
                } else {
                    assert_eq!(to_read, to_read_then, "cards of {seat:?}");
                    whole += 1;
                }
            }
        }
    }
    assert!(whole > 0 && until_then > 0, "{whole} and {until_then}");
}
