//! The gold edge around the plate of whoever decides.
//!
//! The quotes are from issue #241.

use bevy::prelude::{Rect, Vec2};

use super::at_the_table::plates;
use super::moving::seconds;
use super::*;

/// How long the edge takes to come, and to go.
const COMES: f32 = 0.5;
const GOES: f32 = 0.3;

impl Played {
    /// The gold edges that are seen now, each with the plate that it goes around and how much is seen of it.
    fn gold_edges(&mut self) -> Vec<(Seat, f32)> {
        let edges = self.seen_by_name("decides");
        let of = |area: Rect| {
            let seats = [Seat::A, Seat::B, Seat::C, Seat::D].into_iter();
            let (seat, _) = seats
                .zip(plates(false))
                .find(|(_, plate)| plate.center().distance(area.center()) < 1.0)
                .expect("the plate of whoever decides");
            seat
        };
        edges
            .into_iter()
            .map(|(area, there)| (of(area), there))
            .collect()
    }
}

fn dorn_decides() -> Played {
    let mut hand = known(slowly);
    while hand
        .table()
        .view()
        .decision
        .is_none_or(|it| it.seat != Seat::D)
    {
        hand.until_due();
    }
    hand
}

/// "A gold edge eases in around whoever decides and goes with the decision."
#[test]
fn a_gold_edge_eases_in_around_whoever_decides_and_goes_with_the_decision() {
    let mut hand = dorn_decides();
    assert_eq!(hand.gold_edges(), [(Seat::D, 1.0)]);
    // Dorn calls, and the owner decides.
    hand.stop_within(Duration::ZERO);
    hand.until_due();
    assert!(hand.table().choices().is_some());
    assert_eq!(hand.gold_edges(), [(Seat::D, 1.0)], "at first");
    hand.on_to(seconds(0.5 * GOES));
    let [(Seat::A, yours), (Seat::D, dorns)] = hand.gold_edges()[..] else {
        panic!("{:?}", hand.gold_edges());
    };
    assert!((dorns - 0.5).abs() < 0.01 && (yours - 0.216).abs() < 0.01);
    hand.on_to(seconds(COMES));
    assert_eq!(hand.gold_edges(), [(Seat::A, 1.0)]);
    hand.next();

    hand.stop_within(seconds(GOES));
    hand.act(Action::Call);
    let edges = hand.gold_edges();
    assert!(edges.iter().all(|(seat, _)| *seat == Seat::B), "{edges:?}");
}

/// Any press has it come to rest.
#[test]
fn a_press_finishes_an_edge_that_comes() {
    let mut hand = dorn_decides();
    hand.stop_within(Duration::ZERO);
    hand.until_due();
    assert_eq!(hand.gold_edges(), [(Seat::D, 1.0)], "at first");
    hand.stop_within(Duration::ZERO);
    hand.click_at(Vec2::new(1500.0, 1150.0));
    hand.next();
    assert_eq!(hand.gold_edges(), [(Seat::A, 1.0)]);
}

/// Nothing moves at an earlier moment, where the edge is around whoever decided then, nor as the owner comes back.
#[test]
fn an_earlier_moment_has_its_own_edge_at_once() {
    let mut hand = known(slowly);
    hand.watch();
    hand.next();
    hand.stop_within(Duration::ZERO);
    hand.click("look back");
    hand.next();
    assert_eq!(hand.gold_edges(), [(Seat::D, 1.0)], "Dorn decided then");
    hand.click("to now");
    hand.next();
    assert_eq!(hand.gold_edges(), [(Seat::A, 1.0)]);
    assert!(!hand.frame(), "nothing moves");
}
