//! A staged evening whose first hand follows another, because it names the previous big blind.
//!
//! The answer key's ruling "Button movement" gives the hands after a first hand with D on the
//! button, A the small blind and B the big blind. Each is staged here directly, and is then the
//! same hand as the one that play and departures lead to. What the key does not state is
//! labelled author-derived. It follows from "The button and deal" in the rules.

use std::collections::BTreeSet;

use poker_unfolded::{Evening, Seat, StagedMember, StagedTable, StagingError, View};

use crate::button_and_blinds::{Posts, after_a_first_hand_with, next_posts, order_of_play, posts};
use crate::evenings::{deal_to, everyone_folds, four_members, leave, next_hand, occupied, stacks};
use crate::support::{SEATS, everything_readable, view, views};

/// Stages a hand between the members at these seats, with these stacks.
fn staged(
    members: &[(Seat, u32)],
    button: Seat,
    previous_big_blind: Option<Seat>,
) -> Result<Evening, StagingError> {
    let member = |seat, stack| StagedMember {
        name: format!("Member {seat:?}"),
        stack,
    };
    let table = StagedTable {
        members: members
            .iter()
            .map(|(seat, stack)| (*seat, member(*seat, *stack)))
            .collect(),
        human: members[0].0,
        button,
        previous_big_blind,
    };
    let deal = deal_to(table.members.keys().copied());
    Evening::staged(table, deal)
}

/// Everything that can be read of the hand now being played, as if it were the first one.
fn this_hand(evening: &Evening) -> Vec<View> {
    let hand = views(evening)[0].moment.hand;
    let mut of_this_hand = everything_readable(evening);
    of_this_hand.retain(|view| view.moment.hand == hand);
    for view in &mut of_this_hand {
        view.moment.hand = 1;
        if let Some(decision) = &mut view.decision {
            decision.moment.hand = 1;
        }
    }
    of_this_hand
}

/// Key, "Button movement". "If B leaves, C is due the big blind, B's former seat is the missing
/// small blind and A holds the button. If A leaves instead, C is due the big blind, B posts the
/// small blind and A's former seat holds the dead button. If C and D leave, B had the most
/// recent big blind and takes the button and small blind, A the big blind." "If A and D
/// remained after the first hand [...] D takes the big blind as next clockwise from B, A takes
/// button/small blind."
///
/// Everyone folds to B in the first hand, who wins 1 from A. The hand after it, and the four
/// hands after that, are the same whether they are staged or played.
#[test]
fn each_hand_the_key_gives_after_a_departure_can_be_staged_and_is_the_hand_that_play_leads_to() {
    use Seat::{A, B, C, D};
    type Case = ([u32; 4], &'static [Seat], &'static [(Seat, u32)], Posts);
    let cases: [Case; 4] = [
        (
            [200; 4],
            &[B],
            &[(A, 199), (C, 200), (D, 200)],
            (A, None, C),
        ),
        (
            [200; 4],
            &[A],
            &[(B, 201), (C, 200), (D, 200)],
            (A, Some(B), C),
        ),
        (
            [21, 19, 50, 50],
            &[C, D],
            &[(A, 20), (B, 20)],
            (B, Some(B), A),
        ),
        ([200; 4], &[B, C], &[(A, 199), (D, 200)], (A, Some(A), D)),
    ];
    for (opening_stacks, leaving, members, expected) in cases {
        let mut staged = staged(members, expected.0, Some(B)).expect("the key gives this hand");
        assert_eq!(posts(&staged), expected, "{leaving:?} left");

        let mut played = after_a_first_hand_with(opening_stacks, leaving);
        assert_eq!(stacks(&played), members);
        next_hand(&mut played);
        for _ in 0..5 {
            assert_eq!(this_hand(&staged), this_hand(&played), "{leaving:?} left");
            assert_eq!(order_of_play(&mut staged), order_of_play(&mut played));
            assert_eq!(this_hand(&staged), this_hand(&played), "{leaving:?} left");
            next_hand(&mut staged);
            next_hand(&mut played);
        }
    }
}

/// Key, "Button movement": "With funded stacks of 20 each, after posting B has 19, A 18, pot 3.
/// B acts first preflop and the other way round after the flop." "The following heads-up hand
/// swaps the blinds."
#[test]
fn the_keys_hand_between_two_members_can_be_staged_with_its_stacks() {
    let members = [(Seat::A, 20), (Seat::B, 20)];
    let mut evening = staged(&members, Seat::B, Some(Seat::B)).unwrap();
    assert_eq!(stacks(&evening), [(Seat::A, 18), (Seat::B, 19)]);
    assert_eq!(view(&evening, Seat::A).pot.total(), 3);
    let order = [vec![Seat::B, Seat::A], vec![Seat::A, Seat::B]];
    assert_eq!(order_of_play(&mut evening), order);
    let exchanged = [(Seat::A, Some(Seat::A), Seat::B)];
    assert_eq!(next_posts(&mut evening, 1), exchanged);
}

/// Who sits at the table, and who posts when B posted the previous big blind. A table is
/// listed once for each button it can have, and with every other button it cannot be.
///
/// Author-derived. The big blind goes to "the next remaining member clockwise from the previous
/// big blind", and with three or four members "the small blind takes the previous hand's
/// big-blind position, and the button takes its small-blind position". The big blind is next
/// clockwise from the small blind in every hand, so no member sits between the small blind's
/// position of the hand before and B. That leaves A's seat, or D's once A's is empty.
///
/// Of two members, the one "who posted a big blind more recently" has the button. That is B,
/// or else the one whom the big blind passed longer before it came to B.
fn after_a_big_blind_of_b() -> Vec<(&'static [Seat], Posts)> {
    use Seat::{A, B, C, D};
    vec![
        (&[A, B, C, D], (A, Some(B), C)),
        (&[B, C, D], (A, Some(B), C)),
        (&[B, C, D], (D, Some(B), C)),
        (&[A, C, D], (A, None, C)),
        (&[A, B, D], (A, Some(B), D)),
        (&[A, B, C], (A, Some(B), C)),
        (&[A, B], (B, Some(B), A)),
        (&[B, C], (B, Some(B), C)),
        (&[B, D], (B, Some(B), D)),
        (&[A, C], (A, Some(A), C)),
        (&[A, D], (A, Some(A), D)),
        (&[C, D], (D, Some(D), C)),
    ]
}

/// Who sits at the table, the previous big blind, and who posts.
type FollowOn = (Vec<Seat>, Seat, Posts);

/// The list above with the whole table turned one, two and three seats clockwise. The rules
/// speak only of "clockwise", so they give the same to every seat.
fn every_follow_on() -> BTreeSet<FollowOn> {
    let turned = |seat: Seat, places: usize| SEATS[(seat as usize + places) % 4];
    let mut follow_ons = BTreeSet::new();
    for places in 0..4 {
        for (members, (button, small_blind, big_blind)) in after_a_big_blind_of_b() {
            let turn = |seat| turned(seat, places);
            let mut members: Vec<Seat> = members.iter().copied().map(turn).collect();
            members.sort();
            let posts = (turn(button), small_blind.map(turn), turn(big_blind));
            follow_ons.insert((members, turn(Seat::B), posts));
        }
    }
    assert_eq!(follow_ons.len(), 48);
    follow_ons
}

/// Every table of two to four members.
fn every_table() -> Vec<Vec<Seat>> {
    let some = |mask: u8| -> Vec<Seat> {
        let chosen = SEATS.into_iter().enumerate();
        let chosen = chosen.filter(|(at, _)| mask & (1 << at) != 0);
        chosen.map(|(_, seat)| seat).collect()
    };
    let tables: Vec<Vec<Seat>> = (0..16).map(some).filter(|seats| seats.len() > 1).collect();
    assert_eq!(tables.len(), 11);
    tables
}

/// Author-derived, from the list above. Every table with every previous big blind and every
/// button is either on it, or refused because the button contradicts the big blind. Each
/// previous big blind is possible with some button, also at an empty seat.
#[test]
fn a_button_that_cannot_follow_the_previous_big_blind_is_refused() {
    let mut can_be_staged = BTreeSet::new();
    let mut refused = 0;
    for seats in every_table() {
        let members: Vec<(Seat, u32)> = seats.iter().map(|seat| (*seat, 200)).collect();
        for previous_big_blind in SEATS {
            for button in SEATS {
                match staged(&members, button, Some(previous_big_blind)) {
                    Ok(evening) => {
                        let follow_on = (seats.clone(), previous_big_blind, posts(&evening));
                        can_be_staged.insert(follow_on);
                    }
                    Err(reason) => {
                        assert_eq!(reason, StagingError::ButtonContradictsPreviousBigBlind);
                        refused += 1;
                    }
                }
            }
        }
    }
    assert_eq!(can_be_staged, every_follow_on());
    // 11 tables, 4 previous big blinds and 4 buttons, less the 48 on the list.
    assert_eq!(refused, 128);
}

/// Author-derived, from the list above: it holds just what play and departures can lead to.
/// So nothing is refused that an evening of four members can come to.
#[test]
fn what_can_be_staged_after_a_big_blind_is_what_play_and_departures_lead_to() {
    let mut reached = BTreeSet::new();
    for button in SEATS {
        for staying in every_table() {
            let names = SEATS.map(|seat| format!("Member {seat:?}"));
            let table = StagedTable::for_a_new_evening(names, staying[0], button);
            let mut evening = Evening::staged(table, deal_to(SEATS)).unwrap();
            let mut previous_big_blind = posts(&evening).2;
            everyone_folds(&mut evening);
            for seat in SEATS {
                if !staying.contains(&seat) {
                    leave(&mut evening, seat);
                }
            }
            for _ in 0..4 {
                next_hand(&mut evening);
                let posts = posts(&evening);
                reached.insert((occupied(&evening), previous_big_blind, posts));
                previous_big_blind = posts.2;
                everyone_folds(&mut evening);
            }
        }
    }
    assert_eq!(reached, every_follow_on());
}

/// Author-derived: "Normally the first seat clockwise from the button posts 1, the next posts
/// 2." Without a previous big blind the button alone decides, as in any first hand, and it is
/// at a member. The same table and button give other blinds once B posted the last big blind.
#[test]
fn a_table_that_names_no_previous_big_blind_starts_as_a_first_hand() {
    let members = [(Seat::A, 200), (Seat::C, 200), (Seat::D, 200)];
    let first = staged(&members, Seat::A, None).unwrap();
    assert_eq!(posts(&first), (Seat::A, Some(Seat::C), Seat::D));
    let after_b = staged(&members, Seat::A, Some(Seat::B)).unwrap();
    assert_eq!(posts(&after_b), (Seat::A, None, Seat::C));

    let refused = staged(&members, Seat::B, None);
    assert_eq!(refused.err(), Some(StagingError::ButtonAtEmptySeat));

    let first = four_members(Seat::A, [200; 4]);
    let after_a = staged(&SEATS.map(|seat| (seat, 200)), Seat::D, Some(Seat::A)).unwrap();
    assert_eq!(this_hand(&after_a), this_hand(&first));
}
