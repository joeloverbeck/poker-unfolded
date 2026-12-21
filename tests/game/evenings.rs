//! What carries over from one hand to the next: the button and the blinds, departures, buy-ins
//! and each member's account for the evening.
//!
//! The answer key gives the rulings "Button movement" and "Top-up, rebuy and departure". Each
//! is reached here by legal play and legal departures. What the key does not state is labelled
//! author-derived, with the sentence of the rules it follows from.

use std::collections::BTreeMap;

use poker_unfolded::{
    Account, Action, BetweenHands, Blind, Choice, ChoicesBetweenHands, ClosedBy, Evening, Event,
    NoNextHand, Refusal, Return, Seat, Settlement, StagedDeal, StagedMember, StagedTable,
    StagingError, Submission, SubmissionBetweenHands, View,
};

use crate::support::{SEATS, act, answer, cards, deciding, everything_readable, view, views};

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

/// Every decision left in the hand is a check.
fn check_to_the_showdown(evening: &mut Evening) {
    while let Some(seat) = deciding(evening) {
        act(evening, seat, Action::Check);
    }
}

/// Every buy-in of the member at `seat`, what they took away, and their net result.
fn account(evening: &Evening, seat: Seat) -> (Vec<u32>, Option<u32>, Option<i64>) {
    let account = evening.account(seat).expect("somebody sat here");
    let total: u32 = account.buy_ins.iter().sum();
    assert_eq!(account.total_buy_ins(), total);
    (account.buy_ins.clone(), account.taken_away, account.net())
}

/// Key, "Top-up, rebuy and departure": "Member first buys 200, falls to 37 and pays 163 to top
/// up to 200. Total buy-ins 363. Loses all 200, elects to rebuy for 200, total 563, and later
/// leaves at 240. Net −323."
///
/// The hands that take A there are author-derived, with their arithmetic beside them.
#[test]
fn a_member_tops_up_rebuys_and_leaves_with_the_keys_net_result() {
    let mut evening = four_members([200; 4]);

    // A and B put in 163 each, and B's three kings take the pot of 326.
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Raise { to: 163 });
    act(&mut evening, Seat::B, Action::Call);
    check_to_the_showdown(&mut evening);
    let [a, b, c, d] = [Seat::A, Seat::B, Seat::C, Seat::D];
    assert_eq!(stacks(&evening), [(a, 37), (b, 363), (c, 200), (d, 200)]);
    assert_eq!(account(&evening, Seat::A), (vec![200], None, None));

    between_hands(&mut evening, Seat::A, BetweenHands::TopUp);
    assert_eq!(stacks(&evening), [(a, 200), (b, 363), (c, 200), (d, 200)]);
    assert_eq!(account(&evening, Seat::A), (vec![200, 163], None, None));
    assert_eq!(evening.account(Seat::A).unwrap().total_buy_ins(), 363);

    // A goes all-in for 200 and B calls. C folds the big blind of 2, so B takes 402.
    next_hand(&mut evening);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Raise { to: 200 });
    act(&mut evening, Seat::B, Action::Call);
    act(&mut evening, Seat::C, Action::Fold);
    assert_eq!(stacks(&evening), [(a, 0), (b, 565), (c, 198), (d, 200)]);

    between_hands(&mut evening, Seat::A, BetweenHands::Rebuy);
    assert_eq!(stacks(&evening), [(a, 200), (b, 565), (c, 198), (d, 200)]);
    let bought_in = vec![200, 163, 200];
    assert_eq!(account(&evening, Seat::A), (bought_in.clone(), None, None));
    assert_eq!(evening.account(Seat::A).unwrap().total_buy_ins(), 563);

    // With B's kings, A takes 39 from D and the small blind of 1 that C folds.
    let mut deal = deal_to(occupied(&evening));
    deal.private_cards.insert(Seat::A, cards("K♥ K♦"));
    deal.private_cards.insert(Seat::B, cards("A♣ Q♦"));
    evening.next_staged_hand(deal).unwrap();
    act(&mut evening, Seat::A, Action::Raise { to: 39 });
    act(&mut evening, Seat::B, Action::Fold);
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Call);
    check_to_the_showdown(&mut evening);
    assert_eq!(stacks(&evening), [(a, 240), (b, 565), (c, 197), (d, 161)]);

    leave(&mut evening, Seat::A);
    assert_eq!(stacks(&evening), [(b, 565), (c, 197), (d, 161)]);
    let closed = (bought_in, Some(240), Some(-323));
    assert_eq!(account(&evening, Seat::A), closed);
    // The others bought in once and are still at the table.
    for seat in [Seat::B, Seat::C, Seat::D] {
        assert_eq!(account(&evening, seat), (vec![200], None, None));
    }
    // "Every addition counts", and no later hand reopens what A took away.
    next_hand(&mut evening);
    everyone_folds(&mut evening);
    assert_eq!(account(&evening, Seat::A), closed);
}

/// Key, "Top-up, rebuy and departure": "A member can leave at zero without another buy-in."
/// Author-derived: A bought in for 200 and takes nothing away, a net result of −200.
#[test]
fn a_member_at_zero_can_leave_without_another_buy_in() {
    let mut evening = a_loses_everything();
    leave(&mut evening, Seat::A);
    assert_eq!(account(&evening, Seat::A), (vec![200], Some(0), Some(-200)));
    next_hand(&mut evening);
    assert_eq!(occupied(&evening), [Seat::B, Seat::C, Seat::D]);
}

/// The first hand, in which A goes all-in for 200, B calls and wins, and C and D fold.
fn a_loses_everything() -> Evening {
    let mut evening = four_members([200; 4]);
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Raise { to: 200 });
    act(&mut evening, Seat::B, Action::Call);
    assert_eq!(stacks(&evening)[..2], [(Seat::A, 0), (Seat::B, 400)]);
    evening
}

/// Everything that anyone can read of an evening: every view of every moment and every account.
fn everything(evening: &Evening) -> (Vec<View>, Vec<Option<Account>>) {
    let accounts = SEATS.iter().map(|seat| evening.account(*seat)).collect();
    (everything_readable(evening), accounts)
}

/// The choice is refused for this reason, by a check as by a commitment, and changes nothing.
fn assert_refused(evening: &mut Evening, submission: SubmissionBetweenHands, refusal: Refusal) {
    let before = everything(evening);
    assert_eq!(evening.check_between_hands(submission), Err(refusal));
    assert_eq!(evening.submit_between_hands(submission), Err(refusal));
    assert_eq!(everything(evening), before);
}

const CHOICES: [BetweenHands; 3] = [
    BetweenHands::TopUp,
    BetweenHands::Rebuy,
    BetweenHands::Leave,
];

/// Author-derived from "Sit down and leave" in the rules, where a member may top up, rebuy or
/// leave "between hands". Here D has folded, B has gone all-in and has nothing left, and A and
/// C have less than 200.
#[test]
fn a_top_up_a_rebuy_and_a_departure_are_refused_during_a_hand() {
    let mut evening = four_members([100, 30, 150, 200]);
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Call);
    act(&mut evening, Seat::B, Action::Raise { to: 30 });
    assert_eq!(deciding(&evening), Some(Seat::C));
    for seat in SEATS {
        for choice in CHOICES {
            let submission = choose(&evening, seat, choice);
            assert_refused(&mut evening, submission, Refusal::HandBeingPlayed);
        }
        assert_eq!(view(&evening, seat).choices_between_hands, None);
    }
}

/// Author-derived from "House action boundary" in the rules: "Only a legal commitment at the
/// current decision changes chips". Between hands nobody has a decision. The first submission
/// repeats the one that ended the hand.
#[test]
fn a_betting_action_is_refused_between_hands() {
    let mut evening = four_members([200; 4]);
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Fold);
    let last = answer(&evening, Seat::A, Action::Fold);
    act(&mut evening, Seat::A, Action::Fold);

    let before = everything(&evening);
    let now = view(&evening, Seat::A).moment;
    let actions = [
        Action::Check,
        Action::Bet { to: 2 },
        Action::Call,
        Action::Raise { to: 4 },
        Action::Fold,
    ];
    let mut submissions = vec![last];
    submissions.extend(SEATS.into_iter().flat_map(|seat| {
        actions.map(|action| Submission {
            decision: now,
            seat,
            action,
        })
    }));
    for submission in submissions {
        assert_eq!(evening.check(submission), Err(Refusal::BetweenHands));
        assert_eq!(evening.submit(submission), Err(Refusal::BetweenHands));
    }
    assert_eq!(everything(&evening), before);
    for view in views(&evening) {
        assert_eq!((view.decision, view.choices), (None, None));
    }
}

/// Author-derived from "Sit down and leave" in the rules: "Between hands a member may keep a
/// positive stack or, if below 200, buy enough to reach exactly 200. At zero they may rebuy
/// for 200 or leave." "They ... may leave between hands with their entire remaining stack."
///
/// The first hand leaves A at 0 and B at 400. C and D have folded, C with 199 and D with 200.
#[test]
fn between_hands_each_member_sees_what_their_stack_lets_them_do() {
    let mut evening = four_members([200, 200, 199, 200]);
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Raise { to: 200 });
    act(&mut evening, Seat::B, Action::Call);

    let at_or_above = |stack| Choice::Closed(ClosedBy::StackAtBuyIn { stack });
    let chips_left = |stack| Choice::Closed(ClosedBy::ChipsLeft { stack });
    let expected = [
        (
            Seat::A,
            Choice::Closed(ClosedBy::NoChipsLeft),
            Choice::Offered(200),
            0,
        ),
        (Seat::B, at_or_above(400), chips_left(400), 400),
        (Seat::C, Choice::Offered(1), chips_left(199), 199),
        (Seat::D, at_or_above(200), chips_left(200), 200),
    ];
    for (seat, top_up, rebuy, leave) in expected {
        let choices = view(&evening, seat).choices_between_hands;
        let offered = ChoicesBetweenHands {
            top_up,
            rebuy,
            leave,
        };
        assert_eq!(choices, Some(offered), "{seat:?}");

        // What is closed is refused for the reason the view gives. A check of what is offered
        // names its chips and commits nothing.
        let before = everything(&evening);
        for (choice, listed) in [(BetweenHands::TopUp, top_up), (BetweenHands::Rebuy, rebuy)] {
            let submission = choose(&evening, seat, choice);
            match listed {
                Choice::Offered(chips) => {
                    assert_eq!(evening.check_between_hands(submission), Ok(chips));
                }
                Choice::Closed(rule) => {
                    assert_refused(&mut evening, submission, Refusal::ClosedAction(rule));
                }
            }
        }
        let leaving = choose(&evening, seat, BetweenHands::Leave);
        assert_eq!(evening.check_between_hands(leaving), Ok(leave));
        assert_eq!(everything(&evening), before);
    }
}

/// Author-derived from "House action boundary" in the rules: "Reject illegal, duplicate, stale
/// and out-of-turn submissions". A choice names the hand it follows, so one that comes a hand
/// later buys nothing, and one that comes twice acts once.
#[test]
fn a_late_or_repeated_choice_between_hands_buys_nothing() {
    let mut evening = four_members([199, 199, 200, 200]);
    everyone_folds(&mut evening);
    // A has lost the small blind of 1, and B has won it.
    assert_eq!(stacks(&evening)[..2], [(Seat::A, 198), (Seat::B, 200)]);
    let late = choose(&evening, Seat::A, BetweenHands::TopUp);
    let leaving = choose(&evening, Seat::D, BetweenHands::Leave);
    next_hand(&mut evening);
    assert_refused(&mut evening, late, Refusal::HandBeingPlayed);
    everyone_folds(&mut evening);
    for late in [late, leaving] {
        let refusal = Refusal::NotTheLastHand { last: 2 };
        assert_refused(&mut evening, late, refusal);
    }

    // A lost nothing on the button, so 2 chips bring the stack back to 200.
    let top_up = choose(&evening, Seat::A, BetweenHands::TopUp);
    assert_eq!(evening.submit_between_hands(top_up), Ok(2));
    let closed = ClosedBy::StackAtBuyIn { stack: 200 };
    assert_refused(&mut evening, top_up, Refusal::ClosedAction(closed));

    let leaving = choose(&evening, Seat::D, BetweenHands::Leave);
    assert_eq!(evening.submit_between_hands(leaving), Ok(200));
    for choice in CHOICES {
        let submission = choose(&evening, Seat::D, choice);
        assert_refused(&mut evening, submission, Refusal::NotAtTheTable);
    }
}

/// The rebuy half of the test above: a second rebuy finds chips.
#[test]
fn a_repeated_rebuy_buys_nothing() {
    let mut evening = a_loses_everything();
    let rebuy = choose(&evening, Seat::A, BetweenHands::Rebuy);
    assert_eq!(evening.submit_between_hands(rebuy), Ok(200));
    let closed = ClosedBy::ChipsLeft { stack: 200 };
    assert_refused(&mut evening, rebuy, Refusal::ClosedAction(closed));
    assert_eq!(account(&evening, Seat::A).0, [200, 200]);
}

/// Ticket #24: "The next hand does not start while a member at zero has neither rebought nor
/// left." Author-derived from "At zero they may rebuy for 200 or leave" in the rules.
#[test]
fn the_next_hand_waits_until_a_member_at_zero_has_rebought_or_left() {
    for (choice, playing) in [
        (
            BetweenHands::Rebuy,
            vec![Seat::A, Seat::B, Seat::C, Seat::D],
        ),
        (BetweenHands::Leave, vec![Seat::B, Seat::C, Seat::D]),
    ] {
        let mut evening = a_loses_everything();
        let before = everything(&evening);
        for seats in [&SEATS[..], &SEATS[1..]] {
            let deal = deal_to(seats.iter().copied());
            let refused = evening.next_staged_hand(deal);
            assert_eq!(refused, Err(NoNextHand::RebuyOrDeparturePending(Seat::A)));
        }
        assert_eq!(everything(&evening), before);

        between_hands(&mut evening, Seat::A, choice);
        next_hand(&mut evening);
        assert_eq!(occupied(&evening), playing);
    }
}
