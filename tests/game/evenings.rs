//! What carries over from one hand to the next: the button and the blinds, departures, buy-ins
//! and each member's account for the evening.
//!
//! The answer key gives the rulings "Button movement" and "Top-up, rebuy and departure". Each
//! is reached here by legal play and legal departures. What the key does not state is labelled
//! author-derived, with the sentence of the rules it follows from.

use std::collections::BTreeMap;

use poker_unfolded::{
    Action, BetweenHands, Blind, Evening, Event, NoNextHand, Return, Seat, Settlement, StagedDeal,
    StagedMember, StagedTable, StagingError, SubmissionBetweenHands,
};

use crate::support::{act, cards, deciding, everything_readable, view, views};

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

/// Finishes the hand being played, plays so many more and says who posts in each of them.
fn next_posts(evening: &mut Evening, hands: usize) -> Vec<Posts> {
    let next = |_| {
        everyone_folds(evening);
        next_hand(evening);
        posts(evening)
    };
    (0..hands).map(next).collect()
}

/// Author-derived from "The button and deal" in the rules: "assign the big blind to the next
/// remaining member clockwise from the previous big blind", "the small blind takes the previous
/// hand's big-blind position, and the button takes its small-blind position". The first line is
/// the key's: "D button, A small blind, B big blind".
#[test]
fn with_four_members_the_button_and_both_blinds_move_one_seat_clockwise() {
    let mut evening = four_members([200; 4]);
    assert_eq!(posts(&evening), (Seat::D, Some(Seat::A), Seat::B));
    let expected = [
        (Seat::A, Some(Seat::B), Seat::C),
        (Seat::B, Some(Seat::C), Seat::D),
        (Seat::C, Some(Seat::D), Seat::A),
        (Seat::D, Some(Seat::A), Seat::B),
    ];
    assert_eq!(next_posts(&mut evening, 4), expected);
}

/// Author-derived from "The button and deal" in the rules, which place the button and the
/// blinds "between hands" and deal every member two cards of "a standard 52-card deck".
#[test]
fn a_next_hand_that_cannot_start_is_refused_and_changes_nothing() {
    let mut evening = four_members([200; 4]);
    let before = everything_readable(&evening);
    let everyone = deal_to([Seat::A, Seat::B, Seat::C, Seat::D]);
    let refused = evening.next_staged_hand(everyone.clone());
    assert_eq!(refused, Err(NoNextHand::HandBeingPlayed));
    assert_eq!(everything_readable(&evening), before);

    everyone_folds(&mut evening);
    let before = everything_readable(&evening);
    let without_d = deal_to([Seat::A, Seat::B, Seat::C]);
    assert_eq!(
        evening.next_staged_hand(without_d),
        Err(NoNextHand::Staging(
            StagingError::PrivateCardsDoNotMatchMembers
        ))
    );
    let mut one_card_twice = everyone;
    one_card_twice.board[0] = one_card_twice.private_cards[&Seat::A][0];
    assert_eq!(
        evening.next_staged_hand(one_card_twice.clone()),
        Err(NoNextHand::Staging(StagingError::CardTwice(
            one_card_twice.board[0]
        )))
    );
    assert_eq!(everything_readable(&evening), before);
}

/// The member at `seat` leaves between hands.
fn leave(evening: &mut Evening, seat: Seat) {
    between_hands(evening, seat, BetweenHands::Leave);
}

/// The member at `seat` makes this choice before the next hand.
fn between_hands(evening: &mut Evening, seat: Seat, choice: BetweenHands) {
    let submission = choose(evening, seat, choice);
    evening
        .submit_between_hands(submission)
        .expect("the choice is legal");
}

/// This choice of the member at `seat`, after the hand that has just been played.
fn choose(evening: &Evening, seat: Seat, choice: BetweenHands) -> SubmissionBetweenHands {
    SubmissionBetweenHands {
        after_hand: views(evening)[0].moment.hand,
        seat,
        choice,
    }
}

/// The key's first hand, played out, after which the members at `leaving` leave.
fn after_the_first_hand(leaving: &[Seat]) -> Evening {
    let mut evening = four_members([200; 4]);
    everyone_folds(&mut evening);
    for seat in leaving {
        leave(&mut evening, *seat);
    }
    evening
}

/// Key, "Button movement": "If B leaves, C is due the big blind, B's former seat is the missing
/// small blind and A holds the button."
///
/// The hands after it are author-derived from the same sentences of the rules. In the third
/// hand the small blind of the second, B's empty seat, gives a dead button.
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

/// Key, "Button movement": "If A leaves instead, C is due the big blind, B posts the small
/// blind and A's former seat holds the dead button."
///
/// The hands after it are author-derived from the same sentences of the rules.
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

/// Author-derived from "The button and deal" in the rules. Neither C nor D has a blind to take
/// over after the first hand, so their empty seats are only passed by. If C leaves, the big
/// blind goes on to D. If D leaves, it goes to C, and then past D to A.
#[test]
fn the_empty_seat_of_a_member_who_posted_no_blind_is_passed_by() {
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
fn when_four_members_become_two_the_last_big_blind_takes_the_button_and_small_blind() {
    let mut evening = four_members([21, 19, 50, 50]);
    everyone_folds(&mut evening);
    leave(&mut evening, Seat::C);
    leave(&mut evening, Seat::D);
    assert_eq!(stacks(&evening), [(Seat::A, 20), (Seat::B, 20)]);

    next_hand(&mut evening);
    assert_eq!(posts(&evening), (Seat::B, Some(Seat::B), Seat::A));
    assert_eq!(stacks(&evening), [(Seat::A, 18), (Seat::B, 19)]);
    assert_eq!(view(&evening, Seat::A).pot.total(), 3);
    act(&mut evening, Seat::B, Action::Call);
    act(&mut evening, Seat::A, Action::Check);
    act(&mut evening, Seat::A, Action::Check);
    act(&mut evening, Seat::B, Action::Check);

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

/// Every stack at the table now, by seat.
fn stacks(evening: &Evening) -> Vec<(Seat, u32)> {
    let members = views(evening)[0].members.clone();
    members.iter().map(|(seat, m)| (*seat, m.stack)).collect()
}

/// Author-derived from "The button and deal" in the rules: "give the button and small blind to
/// the one who posted a big blind more recently", and "if neither has posted one, assign the
/// big blind to the next member clockwise from the last big blind". The big blinds of the
/// evening so far are written beside each case.
#[test]
fn a_departure_later_in_the_evening_leaves_the_more_recent_big_blind_on_the_button() {
    let after = |hands: usize, leaving: [&[Seat]; 2]| {
        let mut evening = four_members([200; 4]);
        for _ in 1..hands {
            everyone_folds(&mut evening);
            next_hand(&mut evening);
        }
        for seats in leaving {
            everyone_folds(&mut evening);
            for seat in seats {
                leave(&mut evening, *seat);
            }
            if !seats.is_empty() {
                next_hand(&mut evening);
            }
        }
        posts(&evening)
    };
    let heads_up = |button, other| (button, Some(button), other);
    use Seat::{A, B, C, D};

    // One hand with four members, one with three, and then a second member leaves.
    // B, C. A and D have posted none, and D is the next clockwise from C.
    assert_eq!(after(1, [&[B], &[C]]), heads_up(A, D));
    // B, C.
    assert_eq!(after(1, [&[B], &[A]]), heads_up(C, D));
    assert_eq!(after(1, [&[B], &[D]]), heads_up(C, A));
    assert_eq!(after(1, [&[A], &[B]]), heads_up(C, D));
    assert_eq!(after(1, [&[A], &[C]]), heads_up(B, D));
    assert_eq!(after(1, [&[A], &[D]]), heads_up(C, B));
    // B, D.
    assert_eq!(after(1, [&[C], &[B]]), heads_up(D, A));
    assert_eq!(after(1, [&[C], &[D]]), heads_up(B, A));

    // Two members leave together after several hands. B, C.
    assert_eq!(after(2, [&[A, D], &[]]), heads_up(C, B));
    assert_eq!(after(2, [&[C, D], &[]]), heads_up(B, A));
    // B, C, D, A. Neither blind of the last hand is still at the table in the first of these.
    assert_eq!(after(4, [&[A, D], &[]]), heads_up(C, B));
    assert_eq!(after(4, [&[A, C], &[]]), heads_up(D, B));
    assert_eq!(after(4, [&[A, B], &[]]), heads_up(D, C));
    assert_eq!(after(4, [&[B, C], &[]]), heads_up(A, D));
}
