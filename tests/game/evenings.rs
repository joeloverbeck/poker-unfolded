//! What carries over from one hand to the next: the button and the blinds, departures, buy-ins
//! and each member's account for the evening.
//!
//! The answer key gives the rulings "Button movement" and "Top-up, rebuy and departure". Each
//! is reached here by legal play and legal departures. What the key does not state is labelled
//! author-derived, with the sentence of the rules it follows from.

use std::collections::BTreeMap;

use poker_unfolded::{Action, Blind, Evening, Event, Seat, StagedDeal, StagedMember, StagedTable};

use crate::support::{act, cards, deciding, views};

/// Four members with these opening stacks and D on the button, so that A posts the first small
/// blind and B the first big blind, as in the key's "Button movement".
fn four_members([a, b, c, d]: [u32; 4]) -> Evening {
    let member = |seat: Seat, stack| {
        let name = format!("Member {seat:?}");
        (seat, StagedMember { name, stack })
    };
    let table = StagedTable {
        members: BTreeMap::from([
            member(Seat::A, a),
            member(Seat::B, b),
            member(Seat::C, c),
            member(Seat::D, d),
        ]),
        button: Seat::D,
    };
    let deal = deal_to([Seat::A, Seat::B, Seat::C, Seat::D]);
    Evening::staged(table, deal).expect("a legal staged evening")
}

/// Cards for a hand between the members at these seats, for tests in which no card matters.
fn deal_to(seats: impl IntoIterator<Item = Seat>) -> StagedDeal {
    let private_cards = |seat| match seat {
        Seat::A => cards("A♣ Q♦"),
        Seat::B => cards("K♥ K♦"),
        Seat::C => cards("J♥ T♦"),
        Seat::D => cards("9♣ 9♠"),
    };
    StagedDeal {
        private_cards: seats
            .into_iter()
            .map(|seat| (seat, private_cards(seat)))
            .collect(),
        board: cards("K♠ 9♥ 7♦ 4♣ 2♠"),
    }
}

/// The seats where somebody sits now.
fn occupied(evening: &Evening) -> Vec<Seat> {
    views(evening)[0].members.keys().copied().collect()
}

/// Starts the next hand for everyone still at the table.
fn next_hand(evening: &mut Evening) {
    let deal = deal_to(occupied(evening));
    evening
        .next_staged_hand(deal)
        .expect("nothing keeps the next hand from starting");
}

/// Everyone folds in turn until one member is left.
fn everyone_folds(evening: &mut Evening) {
    while let Some(seat) = deciding(evening) {
        act(evening, seat, Action::Fold);
    }
}

/// Who has the button, who posted the small blind if anyone did, and who posted the big blind.
type Posts = (Seat, Option<Seat>, Seat);

/// The button and the blinds of the hand now being played, on which every view agrees with the
/// public history.
fn posts(evening: &Evening) -> Posts {
    let views = views(evening);
    let view = &views[0];
    let posted = |wanted: Blind| {
        view.history.iter().find_map(|event| match event {
            Event::BlindPosted { seat, blind, .. } if *blind == wanted => Some(*seat),
            _ => None,
        })
    };
    for view in &views {
        assert_eq!(view.small_blind, posted(Blind::Small));
        assert_eq!(view.big_blind, posted(Blind::Big));
        assert_eq!(view.button, views[0].button);
    }
    let big_blind = posted(Blind::Big).expect("somebody always posts the big blind");
    (view.button, posted(Blind::Small), big_blind)
}

/// Finishes the hand being played, starts the next one and says who posts there.
fn posts_of_the_next_hand(evening: &mut Evening) -> Posts {
    everyone_folds(evening);
    next_hand(evening);
    posts(evening)
}

/// Author-derived from "The button and deal" in the rules: "assign the big blind to the next
/// remaining member clockwise from the previous big blind", "the small blind takes the previous
/// hand's big-blind position, and the button takes its small-blind position". The first line is
/// the key's: "D button, A small blind, B big blind".
#[test]
fn with_four_members_the_button_and_both_blinds_move_one_seat_clockwise() {
    let mut evening = four_members([200; 4]);
    assert_eq!(posts(&evening), (Seat::D, Some(Seat::A), Seat::B));
    let next: Vec<Posts> = (0..4)
        .map(|_| posts_of_the_next_hand(&mut evening))
        .collect();
    let expected = [
        (Seat::A, Some(Seat::B), Seat::C),
        (Seat::B, Some(Seat::C), Seat::D),
        (Seat::C, Some(Seat::D), Seat::A),
        (Seat::D, Some(Seat::A), Seat::B),
    ];
    assert_eq!(next, expected);
}
