//! Where the button and the blinds stand from one hand to the next, also after departures.
//!
//! The answer key's ruling "Button movement" is reached here by legal play and legal
//! departures. The hands that follow, which the key does not give, are labelled
//! author-derived. They follow from these sentences of "The button and deal" in the rules:
//!
//! - "Between hands assign the big blind to the next remaining member clockwise from the
//!   previous big blind."
//! - "With three or four members ... the small blind takes the previous hand's big-blind
//!   position, and the button takes its small-blind position. Preserve empty-seat positions
//!   for the resulting missing small blind or dead button."
//! - "Once two funded members remain, give the button and small blind to the one who posted a
//!   big blind more recently. If neither has posted one, assign the big blind to the next
//!   member clockwise from the last big blind. Then exchange heads-up blinds each hand."

use std::collections::BTreeMap;

use poker_unfolded::{Action, BettingRound, Blind, Evening, Event, Return, Seat, Settlement};

use crate::evenings::{deal_to, everyone_folds, four_members, leave, next_hand, occupied, stacks};
use crate::support::{SEATS, act, cards, check_to_the_showdown, deciding, view, views};

/// Who has the button, who posted the small blind if anyone did, and who posted the big blind.
pub type Posts = (Seat, Option<Seat>, Seat);

/// The button and the blinds of the hand now being played, on which every view agrees with the
/// public history.
pub fn posts(evening: &Evening) -> Posts {
    let views = views(evening);
    let posted = |wanted: Blind| {
        views[0].history.iter().find_map(|event| match event {
            Event::BlindPosted { seat, blind, .. } if *blind == wanted => Some(*seat),
            _ => None,
        })
    };
    let (small, big) = (posted(Blind::Small), posted(Blind::Big));
    for view in &views {
        assert_eq!((view.small_blind, view.big_blind), (small, big));
        assert_eq!(view.button, views[0].button);
    }
    let big = big.expect("somebody always posts the big blind");
    (views[0].button, small, big)
}

/// Finishes the hand being played, plays so many more and says who posts in each of them.
pub fn next_posts(evening: &mut Evening, hands: usize) -> Vec<Posts> {
    let next = |_| {
        everyone_folds(evening);
        next_hand(evening);
        posts(evening)
    };
    (0..hands).map(next).collect()
}

/// The key's first hand, played out, after which the members at `leaving` leave.
fn after_the_first_hand(leaving: &[Seat]) -> Evening {
    after_a_first_hand_with([200; 4], leaving)
}

/// The same with these opening stacks. Everyone folds to B, who wins 1 from A.
pub fn after_a_first_hand_with(opening_stacks: [u32; 4], leaving: &[Seat]) -> Evening {
    let human = SEATS.into_iter().find(|seat| !leaving.contains(seat));
    let mut evening = four_members(human.expect("somebody stays"), opening_stacks);
    everyone_folds(&mut evening);
    for seat in leaving {
        leave(&mut evening, *seat);
    }
    evening
}

/// The first line is the key's: "D button, A small blind, B big blind". The hands after it are
/// author-derived.
#[test]
fn with_four_members_the_button_and_both_blinds_move_one_seat_clockwise() {
    let mut evening = four_members(Seat::A, [200; 4]);
    assert_eq!(posts(&evening), (Seat::D, Some(Seat::A), Seat::B));
    let expected = [
        (Seat::A, Some(Seat::B), Seat::C),
        (Seat::B, Some(Seat::C), Seat::D),
        (Seat::C, Some(Seat::D), Seat::A),
        (Seat::D, Some(Seat::A), Seat::B),
    ];
    assert_eq!(next_posts(&mut evening, 4), expected);
}

/// Key, "Button movement": "If B leaves, C is due the big blind, B's former seat is the missing
/// small blind and A holds the button."
///
/// The hands after it are author-derived. In the third hand the button takes the small blind's
/// position of the second, which is B's empty seat.
#[test]
fn when_the_big_blind_leaves_the_next_hand_has_no_small_blind_and_then_a_dead_button() {
    let mut evening = after_the_first_hand(&[Seat::B]);
    let expected = [
        (Seat::A, None, Seat::C),
        (Seat::B, Some(Seat::C), Seat::D),
        (Seat::C, Some(Seat::D), Seat::A),
        (Seat::D, Some(Seat::A), Seat::C),
        (Seat::A, Some(Seat::C), Seat::D),
    ];
    assert_eq!(next_posts(&mut evening, 5), expected);
}

/// Key, "Button movement": "If A leaves instead, C is due the big blind, B posts the small
/// blind and A's former seat holds the dead button." The hands after it are author-derived.
#[test]
fn when_the_small_blind_leaves_the_button_stands_at_the_empty_seat() {
    let mut evening = after_the_first_hand(&[Seat::A]);
    let expected = [
        (Seat::A, Some(Seat::B), Seat::C),
        (Seat::B, Some(Seat::C), Seat::D),
        (Seat::C, Some(Seat::D), Seat::B),
        (Seat::D, Some(Seat::B), Seat::C),
    ];
    assert_eq!(next_posts(&mut evening, 4), expected);
}

/// Author-derived. Neither C nor D has a blind to pass on after the first hand, so the button
/// and the blinds only step over their empty seats. If C leaves, the big blind goes on to D.
/// If D leaves, it goes to C, and then past D to A.
#[test]
fn the_empty_seat_of_a_member_who_posted_no_blind_is_stepped_over() {
    let mut evening = after_the_first_hand(&[Seat::C]);
    let expected = [
        (Seat::A, Some(Seat::B), Seat::D),
        (Seat::B, Some(Seat::D), Seat::A),
        (Seat::D, Some(Seat::A), Seat::B),
    ];
    assert_eq!(next_posts(&mut evening, 3), expected);

    let mut evening = after_the_first_hand(&[Seat::D]);
    let expected = [
        (Seat::A, Some(Seat::B), Seat::C),
        (Seat::B, Some(Seat::C), Seat::A),
        (Seat::C, Some(Seat::A), Seat::B),
    ];
    assert_eq!(next_posts(&mut evening, 3), expected);
}

/// Key, "Button movement": "If C and D leave, B had the most recent big blind and takes the
/// button and small blind, A the big blind. With funded stacks of 20 each, after posting B has
/// 19, A 18, pot 3. B acts first preflop and the other way round after the flop." "The
/// following heads-up hand swaps the blinds."
///
/// In the first hand everyone folds to B, who wins A's small blind of 1. So A starts with 21
/// and B with 19 to have 20 each afterwards.
#[test]
fn when_four_members_become_two_the_last_big_blind_takes_the_button_and_the_small_blind() {
    let mut evening = four_members(Seat::A, [21, 19, 50, 50]);
    everyone_folds(&mut evening);
    leave(&mut evening, Seat::C);
    leave(&mut evening, Seat::D);
    assert_eq!(stacks(&evening), [(Seat::A, 20), (Seat::B, 20)]);

    next_hand(&mut evening);
    assert_eq!(posts(&evening), (Seat::B, Some(Seat::B), Seat::A));
    assert_eq!(stacks(&evening), [(Seat::A, 18), (Seat::B, 19)]);
    assert_eq!(view(&evening, Seat::A).pot.total(), 3);
    let order = [vec![Seat::B, Seat::A], vec![Seat::A, Seat::B]];
    assert_eq!(order_of_play(&mut evening), order);

    let exchanged = [
        (Seat::A, Some(Seat::A), Seat::B),
        (Seat::B, Some(Seat::B), Seat::A),
    ];
    assert_eq!(next_posts(&mut evening, 2), exchanged);
}

/// Key, "Button movement": "If A and D remained after the first hand, neither had yet posted
/// the big blind: D takes the big blind as next clockwise from B, A takes button/small blind.
/// The following heads-up hand swaps the blinds."
#[test]
fn when_neither_of_two_members_has_posted_a_big_blind_the_next_one_clockwise_does() {
    let mut evening = after_the_first_hand(&[Seat::B, Seat::C]);
    let expected = [
        (Seat::A, Some(Seat::A), Seat::D),
        (Seat::D, Some(Seat::D), Seat::A),
    ];
    assert_eq!(next_posts(&mut evening, 2), expected);
}

/// Author-derived. Each case says how many hands are played with four members, who leaves
/// after them, who leaves after one more hand with three members, and which big blinds that
/// makes. Of the two who remain, the one who comes later in that list has the button.
#[test]
fn the_more_recent_big_blind_has_the_button_however_long_ago_it_was() {
    use Seat::{A, B, C, D};
    type Case = (
        usize,
        &'static [Seat],
        &'static [Seat],
        &'static [Seat],
        Seat,
        Seat,
    );
    let cases: [Case; 15] = [
        // A and D have posted none, and D is the next clockwise from C.
        (1, &[B], &[C], &[B, C], A, D),
        (1, &[B], &[A], &[B, C], C, D),
        (1, &[B], &[D], &[B, C], C, A),
        (1, &[A], &[B], &[B, C], C, D),
        (1, &[A], &[C], &[B, C], B, D),
        (1, &[A], &[D], &[B, C], C, B),
        (1, &[C], &[B], &[B, D], D, A),
        (1, &[C], &[D], &[B, D], B, A),
        (1, &[D], &[C], &[B, C], B, A),
        (2, &[A, D], &[], &[B, C], C, B),
        (2, &[C, D], &[], &[B, C], B, A),
        // Both blinds of the fourth hand leave.
        (4, &[A, D], &[], &[B, C, D, A], C, B),
        (4, &[A, C], &[], &[B, C, D, A], D, B),
        (4, &[A, B], &[], &[B, C, D, A], D, C),
        (4, &[B, C], &[], &[B, C, D, A], A, D),
    ];
    for (hands, first, second, big_blinds, button, other) in cases {
        let mut evening = four_members(button, [200; 4]);
        let mut posted = vec![posts(&evening).2];
        for _ in 1..hands {
            posted.extend(next_posts(&mut evening, 1).iter().map(|posts| posts.2));
        }
        for leaving in [first, second] {
            if leaving.is_empty() {
                continue;
            }
            assert!(posted.len() <= big_blinds.len());
            everyone_folds(&mut evening);
            for seat in leaving {
                leave(&mut evening, *seat);
            }
            if occupied(&evening).len() == 2 {
                assert_eq!(posted, big_blinds);
            }
            next_hand(&mut evening);
            posted.push(posts(&evening).2);
        }
        let expected = (button, Some(button), other);
        assert_eq!(posts(&evening), expected, "{first:?}, then {second:?}");
    }
}

/// Who decides before the flop and on the flop, in order, while nobody bets or folds.
pub fn order_of_play(evening: &mut Evening) -> [Vec<Seat>; 2] {
    let mut order = [vec![], vec![]];
    while let Some(seat) = deciding(evening) {
        let view = view(evening, seat);
        match view.round {
            BettingRound::BeforeTheFlop => order[0].push(seat),
            BettingRound::Flop => order[1].push(seat),
            BettingRound::Turn | BettingRound::River => {}
        }
        let owes = view.members[&seat].commitment < view.target;
        let action = if owes { Action::Call } else { Action::Check };
        act(evening, seat, action);
    }
    order
}

/// Author-derived from "The button and deal" in the rules: "Preflop betting starts clockwise
/// after the big blind. On every subsequent round it starts clockwise after the button". Both
/// hold when the small blind is missing and when the button stands at an empty seat.
#[test]
fn play_goes_clockwise_from_the_button_also_past_an_empty_seat() {
    // B has left. A has the button, C posts the big blind and nobody the small one.
    let mut evening = after_the_first_hand(&[Seat::B]);
    next_hand(&mut evening);
    let order = [
        vec![Seat::D, Seat::A, Seat::C],
        vec![Seat::C, Seat::D, Seat::A],
    ];
    assert_eq!(order_of_play(&mut evening), order);

    // The button stands at B's empty seat. C posts the small blind and D the big blind.
    next_hand(&mut evening);
    let order = [
        vec![Seat::A, Seat::C, Seat::D],
        vec![Seat::C, Seat::D, Seat::A],
    ];
    assert_eq!(order_of_play(&mut evening), order);
}

/// Author-derived from "Ending the hand" in the rules: "Split a tied pot equally in whole
/// chips, with any leftovers awarded one apiece to tied winners clockwise after the button".
///
/// The button stands at B's empty seat, C posts 1 and D posts 2. A raises to 5, C folds and D
/// calls. The board plays for both, so the pot of 11 gives 5 each, and the odd chip goes to D,
/// who comes before A clockwise after B.
#[test]
fn the_odd_chip_goes_clockwise_from_a_button_at_an_empty_seat() {
    let mut evening = after_the_first_hand(&[Seat::B]);
    next_hand(&mut evening);
    everyone_folds(&mut evening);
    let mut deal = deal_to([Seat::A, Seat::C, Seat::D]);
    deal.private_cards = BTreeMap::from([
        (Seat::A, cards("2♥ 3♦")),
        (Seat::C, cards("6♦ 7♥")),
        (Seat::D, cards("4♥ 5♣")),
    ]);
    deal.board = cards("A♠ K♠ Q♠ J♠ T♠");
    evening.next_staged_hand(deal).unwrap();
    assert_eq!(posts(&evening), (Seat::B, Some(Seat::C), Seat::D));

    act(&mut evening, Seat::A, Action::Raise { to: 5 });
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Call);
    assert_eq!(deciding(&evening), Some(Seat::D));
    check_to_the_showdown(&mut evening);
    let settlement = view(&evening, Seat::A).settlement.unwrap();
    let [pot] = &settlement.pots[..] else {
        panic!("one pot was contested");
    };
    let awards: Vec<(Seat, u32)> = pot.awards.iter().map(|a| (a.seat, a.amount)).collect();
    assert_eq!(awards, [(Seat::D, 6), (Seat::A, 5)]);
}

/// Author-derived from "Ending the hand" in the rules: "A layer with only one contributor is
/// unmatched excess and returns to that contributor". With no small blind and no call, that is
/// the whole big blind, and nothing is left to award.
#[test]
fn with_no_small_blind_a_big_blind_that_nobody_calls_goes_back_and_wins_nothing() {
    let mut evening = after_the_first_hand(&[Seat::B]);
    next_hand(&mut evening);
    everyone_folds(&mut evening);
    let expected = Settlement {
        returns: vec![Return {
            seat: Seat::C,
            amount: 2,
        }],
        pots: vec![],
        // The first hand moved A's small blind of 1 to B, who left with 201.
        closing_stacks: BTreeMap::from([(Seat::A, 199), (Seat::C, 200), (Seat::D, 200)]),
    };
    for view in views(&evening) {
        assert_eq!(view.settlement.as_ref(), Some(&expected));
        assert_eq!((view.pot.total(), view.decision), (0, None));
    }
}
