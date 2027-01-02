//! #290. Follow the visible cards through the window and its stereo output.
use super::at_the_table::table_with;
use super::hear_the_room::starts as listen;
use super::*;
use crate::room::{Mixer, Start};
use std::time::Duration;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

pub(super) fn is_card(start: &Start) -> bool {
    matches!(
        start.sound,
        "deal" | "under" | "deck" | "turn" | "spread" | "gather"
    )
}

fn cards_only(room: &mut Mixer) -> Vec<Start> {
    listen(room).into_iter().filter(is_card).collect()
}

fn dealing(button: Seat, previous: Option<Seat>, away: &[Seat]) -> Played {
    let mut table = table_with(button, [20; 4]);
    table.previous_big_blind = previous;
    let mut deal = staged_hand::cards();
    for seat in away {
        table.members.remove(seat);
        deal.private_cards.remove(seat);
    }
    let mut hand = at_the_table(table, deal, Answers::of(never, |_| None));
    while hand.table().view().private_cards.is_none() {
        hand.stop_within(Duration::ZERO);
        hand.until_due();
    }
    hand
}

#[test]
fn two_passes_from_the_first_occupied_seat_after_the_button() {
    use Seat::*;
    // From the painted places in round 8, including the empty small blind
    // at C, the dead button at D, and both heads-up blinds.
    for (button, previous, away, order) in [
        (D, None, vec![], vec![A, B, C, D]),
        (B, Some(C), vec![C], vec![D, A, B]),
        (D, Some(A), vec![D], vec![A, B, C]),
        (A, None, vec![C, D], vec![B, A]),
        (B, None, vec![C, D], vec![A, B]),
    ] {
        let mut hand = dealing(button, previous, &away);
        let mut room = hand.speakers();
        let first = hand.cards_wait();
        assert!(first > Duration::ZERO);
        let mut takes = Vec::new();
        for (i, seat) in order.iter().chain(&order).enumerate() {
            let at = first + ms(340 * i as u64);
            hand.on_to(at - ms(1));
            assert!(cards_only(&mut room).iter().all(|s| s.sound != "deal"));
            hand.on_to(at);
            let heard = cards_only(&mut room);
            let [card] = &heard[..] else {
                panic!("{order:?} card {i}: {heard:?}")
            };
            assert_eq!((card.sound, card.gain), ("deal", 1.));
            assert!(
                match seat {
                    A => (-0.19..-0.11).contains(&card.pan),
                    B => (-0.20..-0.16).contains(&card.pan),
                    C => (0.04..0.08).contains(&card.pan),
                    D => (0.16..0.20).contains(&card.pan),
                },
                "{seat:?}: {card:?}"
            );
            takes.push(card.take);
            hand.frame();
            assert!(cards_only(&mut room).is_empty());
        }
        assert!(takes.windows(2).all(|two| two[0] != two[1]));
        if takes.len() >= 5 {
            takes[..5].sort();
            assert_eq!(takes[..5], [1, 2, 3, 4, 5]);
        }
        hand.next();
        assert!(cards_only(&mut room).iter().all(|s| s.sound != "deal"));
    }
}

fn one(room: &mut Mixer, name: &str, gain: f32, pan: f32) -> usize {
    let heard = cards_only(room);
    let [start] = &heard[..] else {
        panic!("expected {name}, heard {heard:?}")
    };
    assert_eq!((start.sound, start.gain), (name, gain));
    assert!((start.pan - pan).abs() < 0.02, "{start:?}");
    start.take
}

#[test]
fn the_worked_hand_sounds_only_cards_that_move_even_when_you_fold_too() {
    for fold in [false, true] {
        let mut hand = three_pots(Answers::of(super::hear_the_hand::worked, |_| None));
        let mut room = hand.speakers();
        let mut turns = Vec::new();
        let mut slides = Vec::new();
        let mut settles = Vec::new();
        while !hand.table().hand_is_over() {
            hand.stop_within(Duration::ZERO);
            hand.goes_on(|view| match (view.board.len(), view.target) {
                (3, 0) => Action::Bet { to: 20 },
                (3, 30) if fold => Action::Fold,
                (4, _) => Action::Bet { to: 80 },
                _ => Action::Call,
            });
            match hand.table().view().history.last().cloned() {
                Some(Event::BlindPosted {
                    blind: poker_unfolded::Blind::Big,
                    ..
                }) => {
                    let wait = hand.cards_wait();
                    for (at, x) in [(462, -0.18), (1822, -0.13)] {
                        hand.on_to(wait + ms(at - 1));
                        assert!(cards_only(&mut room).iter().all(|s| s.sound == "deal"));
                        hand.on_to(wait + ms(at));
                        turns.push(one(&mut room, "turn", 0.94, x));
                    }
                }
                Some(Event::Acted {
                    seat,
                    action: Action::Fold,
                    ..
                }) => {
                    let (left, right, landing) = match seat {
                        Seat::D => (0.18, 0.18, 1102),
                        Seat::A if fold => (-0.18, -0.13, 1208),
                        _ => panic!("unexpected fold by {seat:?}"),
                    };
                    slides.push(one(&mut room, "under", 0.87, left));
                    hand.on_to(ms(119));
                    assert!(cards_only(&mut room).is_empty());
                    hand.on_to(ms(120));
                    slides.push(one(&mut room, "under", 0.87, right));
                    // Round 9 timings from the film, within one picture.
                    hand.on_to(ms(landing - 16));
                    assert!(cards_only(&mut room).is_empty());
                    hand.on_to(ms(landing + 16));
                    settles.push(one(&mut room, "deck", 0.66, 0.29));
                }
                Some(Event::BoardDealt { .. }) => {
                    let count = hand.table().view().board.len();
                    slides.push(one(&mut room, "under", 0.87, 0.29));
                    hand.on_to(ms(799));
                    assert!(cards_only(&mut room).is_empty());
                    hand.on_to(ms(800));
                    settles.push(one(&mut room, "deck", 0.66, 0.29));
                    let (at, x) = match count {
                        3 => (1640, -0.066),
                        4 => (1790, 0.064),
                        _ => (1790, 0.108),
                    };
                    hand.on_to(ms(at - 1));
                    assert!(cards_only(&mut room).is_empty());
                    hand.on_to(ms(at));
                    turns.push(one(&mut room, "turn", 0.94, x));
                    if count == 3 {
                        hand.on_to(ms(2139));
                        assert!(cards_only(&mut room).is_empty());
                        hand.on_to(ms(2140));
                        one(&mut room, "spread", 1., 0.);
                    }
                }
                Some(Event::Showdown { private_cards }) => {
                    // The rules disclose together. Only B and C turn in the picture.
                    assert_eq!(private_cards.contains_key(&Seat::A), !fold);
                    assert!(!private_cards.contains_key(&Seat::D));
                    assert_eq!(private_cards.len(), if fold { 2 } else { 3 });
                    for (at, x) in [(48, -0.18), (348, -0.18), (648, 0.06), (948, 0.06)] {
                        hand.on_to(ms(at - 1));
                        assert!(cards_only(&mut room).is_empty());
                        hand.on_to(ms(at));
                        turns.push(one(&mut room, "turn", 0.94, x));
                    }
                }
                _ => assert!(cards_only(&mut room).is_empty()),
            }
            hand.next();
            assert!(cards_only(&mut room).iter().all(|s| s.sound == "deal"));
        }
        assert_eq!(turns.len(), 9);
        assert_eq!(slides.len(), if fold { 7 } else { 5 });
        assert_eq!(settles.len(), if fold { 5 } else { 4 });
        for (mut takes, n) in [(turns, 5), (slides, 4), (settles, 4)] {
            assert!(takes.windows(2).all(|pair| pair[0] != pair[1]));
            takes[..n].sort();
            assert_eq!(takes[..n], (1..=n).collect::<Vec<_>>());
        }
    }
}

#[test]
fn the_cards_go_together_to_the_new_dealer_and_only_the_pack_settles() {
    let mut hand = known(slowly);
    hand.play_to_the_end(calls);
    let mut room = hand.speakers();
    super::the_next_hand::deals_the_next(&mut hand, 0.);
    assert_eq!(hand.table().view().button, Seat::A);
    assert!(hand.on_show("gathered card"));
    hand.on_to(ms(199));
    assert!(cards_only(&mut room).is_empty());
    hand.on_to(ms(200));
    one(&mut room, "gather", 0.84, -0.31);
    hand.on_to(ms(1199));
    assert!(cards_only(&mut room).is_empty());
    hand.on_to(ms(1200));
    one(&mut room, "deck", 0.66, -0.31);
    hand.next();
    assert!(cards_only(&mut room).is_empty());
}

// No audio callback between the last picture and the press. The new
// movement starts immediately, even when both seats are folding.
#[test]
fn finishing_a_deal_a_fold_or_a_burn_keeps_only_the_new_fold() {
    use Seat::*;
    let mut deal = dealing(A, None, &[C, D]);
    deal.on_to(deal.cards_wait());
    let fold = super::moving::dorn_folded(ms(120));
    let burn = super::cards_coming::come(super::moving::BOARD, 3, 0.);
    for mut hand in [deal, fold, burn] {
        let mut room = hand.speakers();
        hand.stop_within(Duration::ZERO);
        hand.act(Action::Fold);
        one(&mut room, "under", 0.87, -0.18);
        hand.on_to(ms(120));
        one(&mut room, "under", 0.87, -0.13);
        hand.next();
        let heard = cards_only(&mut room);
        assert!(
            matches!(heard.as_slice(), [Start { sound: "deck", .. }]),
            "{heard:?}"
        );
    }
}

#[test]
fn a_skipped_turn_is_silent_when_the_flop_spreads() {
    let mut hand = super::cards_coming::come(super::moving::BOARD, 3, 1.639);
    let mut room = hand.speakers();
    cards_only(&mut room);
    hand.pass(ms(501));
    hand.frame();
    one(&mut room, "spread", 1., 0.);
}

#[test]
fn the_deck_settles_as_the_unmatched_chip_starts_back() {
    use Seat::*;
    let mut hand = dealing(A, None, &[C, D]);
    hand.next();
    let mut room = hand.speakers();
    hand.stop_within(ms(1130));
    hand.act(Action::Fold);
    cards_only(&mut room);
    hand.pass(ms(45));
    hand.frame();
    assert!(matches!(
        hand.table().view().history.last(),
        Some(Event::Returned(_))
    ));
    one(&mut room, "deck", 0.66, -0.31);
    hand.next();
    assert!(cards_only(&mut room).is_empty());
}

#[test]
fn two_contacts_in_one_picture_overlap_and_follow_the_horn() {
    use super::hear_the_hand::{HORN, check_levels};
    use bevy::input::mouse::MouseScrollUnit::Line;
    let play = |loud: bool| {
        let mut hand = dealing(Seat::D, None, &[]);
        let mut room = hand.speakers();
        let first = hand.cards_wait();
        hand.move_to(HORN);
        if loud {
            hand.wheel(Line, -10.);
        }
        hand.on_to(first);
        one(&mut room, "deal", 1., -0.18);
        // From just before B's deal through the start of A's first turn.
        hand.on_to(first + ms(339));
        hand.on_to(first + ms(462));
        let mut out = vec![0.; 56000];
        room.play(&mut out[..4096]);
        let starts = room.starts();
        assert_eq!(
            starts.iter().map(|s| s.sound).collect::<Vec<_>>(),
            ["deal", "turn"]
        );
        hand.wheel(Line, if loud { 10. } else { -10. });
        hand.frame();
        room.play(&mut out[4096..]);
        assert!(room.starts().is_empty());
        assert!(out.iter().all(|v| v.abs() < 1.));
        out
    };
    check_levels(play, 4096);
}

#[test]
fn no_cards_linger_or_catch_up_after_focus_pause_or_mute() {
    use super::hear_the_hand::HORN;
    for how in ["focus", "pause", "mute"] {
        let mut hand = dealing(Seat::D, None, &[]);
        let mut room = hand.speakers();
        let first = hand.cards_wait();
        hand.on_to(first);
        one(&mut room, "deal", 1., -0.18);
        let change = |hand: &mut Played, back| match how {
            "focus" => {
                hand.stop_within(first + ms(500));
                hand.focus(back);
            }
            "pause" => hand.presses(if back { Press::Resume } else { Press::Pause }),
            _ => {
                hand.click_at(HORN);
                hand.frame();
            }
        };
        change(&mut hand, false);
        let mut out = [0.; 16384];
        room.play(&mut out);
        assert!(room.starts().is_empty());
        assert_eq!(out[..14400].iter().any(|&v| v != 0.), how == "pause");
        assert!(out[14400..].iter().all(|&v| v == 0.));
        change(&mut hand, true);
        room.play(&mut out);
        assert!(room.starts().is_empty());
        assert!(out.iter().any(|&v| v != 0.), "{how}");
        if how == "focus" {
            hand.on_to(first + ms(680));
            one(&mut room, "deal", 1., 0.056);
        }
    }
}
