//! What a member may do between hands, what it does to their account, and how an evening ends.
//!
//! The answer key's ruling "Top-up, rebuy and departure" is reached here by legal play. What
//! the key does not state is labelled author-derived. It follows from "Sit down and leave" in
//! the rules, unless another section is named.

use std::collections::BTreeMap;

use poker_unfolded::{
    Account, Action, BetweenHands, Choice, ChoicesBetweenHands, ClosedBetweenHands, Evening,
    Moment, NoNextHand, Refusal, Seat, StagedTable, StagingError, Submission,
    SubmissionBetweenHands, View,
};

use crate::evenings::{
    between_hands, choose, deal_to, everyone_folds, four_members, leave, next_hand, occupied,
    stacks,
};
use crate::support::{
    SEATS, act, answer, cards, check_to_the_showdown, deciding, everything_readable, view, views,
};

const CHOICES: [BetweenHands; 3] = [
    BetweenHands::TopUp,
    BetweenHands::Rebuy,
    BetweenHands::Leave,
];

/// Every buy-in of the member at `seat`, what they took away, and their net result.
fn account(evening: &Evening, seat: Seat) -> (Vec<u32>, Option<u32>, Option<i64>) {
    let account = evening.account(seat).expect("somebody sat here");
    let net = account.net();
    (account.buy_ins, account.taken_away, net)
}

/// Everything that anyone can read of an evening: every view of every moment and every account.
fn everything(evening: &Evening) -> (Vec<View>, [Option<Account>; 4]) {
    let accounts = SEATS.map(|seat| evening.account(seat));
    (everything_readable(evening), accounts)
}

/// The choice is refused for this reason, by a check as by a commitment, and changes nothing.
fn assert_refused(evening: &mut Evening, submission: SubmissionBetweenHands, refusal: Refusal) {
    let before = everything(evening);
    assert_eq!(evening.check_between_hands(submission), Err(refusal));
    assert_eq!(evening.submit_between_hands(submission), Err(refusal));
    assert_eq!(everything(evening), before);
}

/// The first hand, in which A goes all-in for 200, B calls and wins, and C and D fold.
fn a_loses_everything(human: Seat) -> Evening {
    let mut evening = four_members(human, [200; 4]);
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Raise { to: 200 });
    act(&mut evening, Seat::B, Action::Call);
    let [a, b, c, d] = SEATS;
    assert_eq!(stacks(&evening), [(a, 0), (b, 400), (c, 200), (d, 200)]);
    evening
}

/// Author-derived: "The owner and three independently played opponents start at four seats with
/// 200 chips each", with "fixed small/big blinds of 1/2". The staged evening names the members,
/// the human's seat, the button and the cards.
#[test]
fn an_evening_starts_with_four_members_who_each_buy_in_for_200() {
    let names = ["Ada", "Bram", "Cleo", "Dirk"].map(str::to_owned);
    let table = StagedTable::for_a_new_evening(names, Seat::C, Seat::B);
    let evening = Evening::staged(table, deal_to(SEATS)).unwrap();
    let before_the_blinds = Moment {
        hand: 1,
        position: 0,
    };
    for seat in SEATS {
        let opening = evening.view_at(seat, before_the_blinds).unwrap();
        let members = opening.members.values();
        let members: Vec<(&str, u32)> = members.map(|m| (&m.name[..], m.stack)).collect();
        let expected = [("Ada", 200), ("Bram", 200), ("Cleo", 200), ("Dirk", 200)];
        assert_eq!(members, expected);
        assert_eq!((opening.blinds.small, opening.blinds.big), (1, 2));
        assert_eq!(account(&evening, seat), (vec![200], None, None));
        assert_eq!(evening.account(seat).unwrap().total_buy_ins(), 200);
    }
    // "Normally the first seat clockwise from the button posts 1, the next posts 2."
    let [_, _, c, d] = SEATS;
    assert_eq!(stacks(&evening)[2..], [(c, 199), (d, 198)]);
}

/// Author-derived: a staged stack is what the member brings into play, so it counts as their
/// first buy-in. A seat that nobody took has no account.
#[test]
fn a_staged_stack_counts_as_the_first_buy_in() {
    let names = SEATS.map(|seat| format!("Member {seat:?}"));
    let mut table = StagedTable::for_a_new_evening(names, Seat::A, Seat::D);
    table.members.remove(&Seat::C);
    table.members.get_mut(&Seat::B).unwrap().stack = 32;
    let evening = Evening::staged(table, deal_to([Seat::A, Seat::B, Seat::D])).unwrap();
    assert_eq!(account(&evening, Seat::B), (vec![32], None, None));
    assert_eq!(evening.account(Seat::C), None);
}

/// Key, "Top-up, rebuy and departure": "Member first buys 200, falls to 37 and pays 163 to top
/// up to 200. Total buy-ins 363. Loses all 200, elects to rebuy for 200, total 563, and later
/// leaves at 240. Net −323."
///
/// The hands that take A there are author-derived, with their arithmetic beside them.
#[test]
fn a_member_tops_up_rebuys_and_leaves_with_the_keys_net_result() {
    let mut evening = four_members(Seat::B, [200; 4]);
    let [a, b, c, d] = SEATS;
    let total = |evening: &Evening| evening.account(Seat::A).unwrap().total_buy_ins();

    // A and B put in 163 each, and B's three kings take the pot of 326.
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Raise { to: 163 });
    act(&mut evening, Seat::B, Action::Call);
    check_to_the_showdown(&mut evening);
    assert_eq!(stacks(&evening), [(a, 37), (b, 363), (c, 200), (d, 200)]);

    let top_up = choose(&evening, Seat::A, BetweenHands::TopUp);
    assert_eq!(evening.submit_between_hands(top_up), Ok(163));
    assert_eq!(stacks(&evening), [(a, 200), (b, 363), (c, 200), (d, 200)]);
    assert_eq!(account(&evening, Seat::A), (vec![200, 163], None, None));
    assert_eq!(total(&evening), 363);

    // A goes all-in for 200 and B calls. C folds the big blind of 2, so B takes 402.
    next_hand(&mut evening);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Raise { to: 200 });
    act(&mut evening, Seat::B, Action::Call);
    act(&mut evening, Seat::C, Action::Fold);
    assert_eq!(stacks(&evening), [(a, 0), (b, 565), (c, 198), (d, 200)]);

    let rebuy = choose(&evening, Seat::A, BetweenHands::Rebuy);
    assert_eq!(evening.submit_between_hands(rebuy), Ok(200));
    assert_eq!(stacks(&evening), [(a, 200), (b, 565), (c, 198), (d, 200)]);
    let bought_in = vec![200, 163, 200];
    assert_eq!(account(&evening, Seat::A), (bought_in.clone(), None, None));
    assert_eq!(total(&evening), 563);

    // With the kings that B held, A takes 39 from D and the small blind of 1 that C folds.
    let mut deal = deal_to(SEATS);
    deal.private_cards.insert(Seat::A, cards("K♥ K♦"));
    deal.private_cards.insert(Seat::B, cards("A♣ Q♦"));
    evening.next_staged_hand(deal).unwrap();
    act(&mut evening, Seat::A, Action::Raise { to: 39 });
    act(&mut evening, Seat::B, Action::Fold);
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Call);
    check_to_the_showdown(&mut evening);
    assert_eq!(stacks(&evening), [(a, 240), (b, 565), (c, 197), (d, 161)]);

    let leaving = choose(&evening, Seat::A, BetweenHands::Leave);
    assert_eq!(evening.submit_between_hands(leaving), Ok(240));
    assert_eq!(stacks(&evening), [(b, 565), (c, 197), (d, 161)]);
    let closed = (bought_in, Some(240), Some(-323));
    assert_eq!(account(&evening, Seat::A), closed);
    // The others bought in once and are still at the table.
    for seat in [Seat::B, Seat::C, Seat::D] {
        assert_eq!(account(&evening, seat), (vec![200], None, None));
    }

    // The next hand is played without A, and A's account stays as it was.
    next_hand(&mut evening);
    everyone_folds(&mut evening);
    assert_eq!(account(&evening, Seat::A), closed);
}

/// Key, "Top-up, rebuy and departure": "A member can leave at zero without another buy-in."
/// Author-derived: A bought in for 200 and takes nothing away, a net result of −200.
#[test]
fn a_member_at_zero_can_leave_without_another_buy_in() {
    let mut evening = a_loses_everything(Seat::B);
    leave(&mut evening, Seat::A);
    assert_eq!(account(&evening, Seat::A), (vec![200], Some(0), Some(-200)));
    next_hand(&mut evening);
    assert_eq!(occupied(&evening), [Seat::B, Seat::C, Seat::D]);
}

/// Author-derived: a member may top up, rebuy or leave "between hands". Here D has folded, B
/// has gone all-in and has nothing left, and A and C have less than 200.
#[test]
fn a_top_up_a_rebuy_and_a_departure_are_refused_during_a_hand() {
    let mut evening = four_members(Seat::A, [100, 30, 150, 200]);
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
    let mut evening = four_members(Seat::A, [200; 4]);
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

/// Author-derived: "Between hands a member may keep a positive stack or, if below 200, buy
/// enough to reach exactly 200. At zero they may rebuy for 200 or leave." They "may leave
/// between hands with their entire remaining stack."
///
/// A goes all-in for 200 and loses to B, while C, with 199, and D, with 200, have folded.
#[test]
fn between_hands_each_member_sees_what_their_stack_lets_them_do() {
    let mut evening = four_members(Seat::A, [200, 200, 199, 200]);
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Raise { to: 200 });
    act(&mut evening, Seat::B, Action::Call);

    let no_chips_left = Choice::Closed(ClosedBetweenHands::NoChipsLeft);
    let at_buy_in = |stack| Choice::Closed(ClosedBetweenHands::StackAtBuyIn { stack });
    let chips_left = |stack| Choice::Closed(ClosedBetweenHands::ChipsLeft { stack });
    let expected = [
        (Seat::A, no_chips_left, Choice::Offered(200), 0),
        (Seat::B, at_buy_in(400), chips_left(400), 400),
        (Seat::C, Choice::Offered(1), chips_left(199), 199),
        (Seat::D, at_buy_in(200), chips_left(200), 200),
    ];
    for (seat, top_up, rebuy, leave) in expected {
        let listed = ChoicesBetweenHands {
            top_up,
            rebuy,
            leave,
        };
        let view = view(&evening, seat);
        assert_eq!(view.choices_between_hands, Some(listed), "{seat:?}");

        // A check names the chips of what is offered and commits nothing. What is closed is
        // refused for the reason in the view.
        let before = everything(&evening);
        let leaving = choose(&evening, seat, BetweenHands::Leave);
        assert_eq!(evening.check_between_hands(leaving), Ok(leave));
        for (choice, listed) in [(BetweenHands::TopUp, top_up), (BetweenHands::Rebuy, rebuy)] {
            let submission = choose(&evening, seat, choice);
            match listed {
                Choice::Offered(chips) => {
                    assert_eq!(evening.check_between_hands(submission), Ok(chips));
                }
                Choice::Closed(rule) => {
                    let refusal = Refusal::ClosedBetweenHands(rule);
                    assert_refused(&mut evening, submission, refusal);
                }
            }
        }
        assert_eq!(everything(&evening), before);
    }
}

/// Author-derived from "House action boundary" in the rules: "Reject illegal, duplicate, stale
/// and out-of-turn submissions". A choice names the hand it follows, so one that comes a hand
/// later buys nothing, and one that comes twice acts once.
#[test]
fn a_late_or_repeated_choice_between_hands_does_nothing() {
    let mut evening = four_members(Seat::A, [199, 199, 200, 200]);
    everyone_folds(&mut evening);
    // The small blind of 1 has gone from A to B.
    assert_eq!(stacks(&evening)[..2], [(Seat::A, 198), (Seat::B, 200)]);
    let late = choose(&evening, Seat::A, BetweenHands::TopUp);
    let leaving_late = choose(&evening, Seat::D, BetweenHands::Leave);
    next_hand(&mut evening);
    assert_refused(&mut evening, late, Refusal::HandBeingPlayed);
    everyone_folds(&mut evening);
    let refusal = Refusal::NotTheLastHand { last: 2 };
    assert_refused(&mut evening, late, refusal);
    assert_refused(&mut evening, leaving_late, refusal);

    // A had the button and no blind to lose, so 2 chips are still missing.
    let top_up = choose(&evening, Seat::A, BetweenHands::TopUp);
    assert_eq!(evening.submit_between_hands(top_up), Ok(2));
    let closed = Refusal::ClosedBetweenHands(ClosedBetweenHands::StackAtBuyIn { stack: 200 });
    assert_refused(&mut evening, top_up, closed);

    leave(&mut evening, Seat::D);
    for choice in CHOICES {
        let submission = choose(&evening, Seat::D, choice);
        assert_refused(&mut evening, submission, Refusal::NotAtTheTable);
    }

    let mut evening = a_loses_everything(Seat::A);
    let rebuy = choose(&evening, Seat::A, BetweenHands::Rebuy);
    assert_eq!(evening.submit_between_hands(rebuy), Ok(200));
    let closed = Refusal::ClosedBetweenHands(ClosedBetweenHands::ChipsLeft { stack: 200 });
    assert_refused(&mut evening, rebuy, closed);
}

/// Author-derived from "Finish by reconciling all awards and returns with the total chips
/// committed and the opening/closing stacks" in the rules. Those are the closing stacks of the
/// hand, so what the members do before the next one leaves its settlement as it was.
#[test]
fn the_settlement_keeps_the_closing_stacks_of_the_hand() {
    let mut evening = a_loses_everything(Seat::C);
    let settlement_seen_by_c = |evening: &Evening| {
        let view = evening.view(Seat::C).unwrap();
        view.settlement.expect("the hand is over")
    };
    let settlement = settlement_seen_by_c(&evening);
    let [a, b, c, d] = SEATS;
    let closing_stacks = [(a, 0), (b, 400), (c, 200), (d, 200)];
    assert_eq!(settlement.closing_stacks, BTreeMap::from(closing_stacks));

    between_hands(&mut evening, Seat::A, BetweenHands::Rebuy);
    assert_eq!(settlement_seen_by_c(&evening), settlement);
    leave(&mut evening, Seat::B);
    assert_eq!(settlement_seen_by_c(&evening), settlement);
    assert_eq!(stacks(&evening), [(a, 200), (c, 200), (d, 200)]);
}

/// Author-derived: one hand follows another, between all the members still at the table. "The
/// button and deal" gives each of them two cards of "a standard 52-card deck".
#[test]
fn the_next_hand_starts_only_after_the_last_one_with_cards_for_everyone_at_the_table() {
    let mut evening = four_members(Seat::A, [200; 4]);
    let before = everything(&evening);
    let refused = evening.next_staged_hand(deal_to(SEATS));
    assert_eq!(refused, Err(NoNextHand::HandBeingPlayed));
    assert_eq!(everything(&evening), before);

    everyone_folds(&mut evening);
    leave(&mut evening, Seat::D);
    let before = everything(&evening);
    let mismatch = NoNextHand::Staging(StagingError::PrivateCardsDoNotMatchMembers);
    let refused = evening.next_staged_hand(deal_to(SEATS));
    assert_eq!(refused, Err(mismatch));
    let mut one_card_twice = deal_to(occupied(&evening));
    let [ace_of_clubs] = cards("A♣");
    one_card_twice.board[0] = ace_of_clubs;
    let refused = evening.next_staged_hand(one_card_twice);
    let card_twice = NoNextHand::Staging(StagingError::CardTwice(ace_of_clubs));
    assert_eq!(refused, Err(card_twice));
    assert_eq!(everything(&evening), before);

    next_hand(&mut evening);
    assert_eq!(occupied(&evening), [Seat::A, Seat::B, Seat::C]);
}

/// Author-derived: "At zero they may rebuy for 200 or leave." Until A does one or the other,
/// there is no next hand, with A or without.
#[test]
fn the_next_hand_waits_until_a_member_at_zero_has_rebought_or_left() {
    for (choice, playing) in [
        (BetweenHands::Rebuy, &SEATS[..]),
        (BetweenHands::Leave, &SEATS[1..]),
    ] {
        let mut evening = a_loses_everything(Seat::B);
        let before = everything(&evening);
        for seats in [&SEATS[..], &SEATS[1..]] {
            let refused = evening.next_staged_hand(deal_to(seats.iter().copied()));
            assert_eq!(refused, Err(NoNextHand::RebuyOrDeparturePending(Seat::A)));
        }
        assert_eq!(everything(&evening), before);

        between_hands(&mut evening, Seat::A, choice);
        next_hand(&mut evening);
        assert_eq!(occupied(&evening), playing);
    }
}

/// The evening is over: no hand, no betting action and no choice between hands any more, and
/// nobody at the table who could have a view.
fn assert_over(evening: &mut Evening) {
    assert!(evening.is_over());
    assert_eq!(views(evening), []);
    let before = everything(evening);
    let last = before.0.last().unwrap().moment;
    let refused = evening.next_staged_hand(deal_to(SEATS));
    assert_eq!(refused, Err(NoNextHand::EveningOver));
    for seat in SEATS {
        let fold = Submission {
            decision: last,
            seat,
            action: Action::Fold,
        };
        assert_eq!(evening.submit(fold), Err(Refusal::EveningOver));
        for choice in CHOICES {
            let submission = SubmissionBetweenHands {
                after_hand: last.hand,
                seat,
                choice,
            };
            assert_refused(evening, submission, Refusal::EveningOver);
        }
    }
    assert_eq!(everything(evening), before);
}

/// Author-derived: "Continue with three or two funded members, ending when the owner leaves or
/// fewer than two remain after rebuy decisions". Everyone's result is due when the evening
/// ends: "The evening's net equals all chips returned on departure less all buy-ins that
/// evening". Chips only pass from member to member, so the net results total zero.
#[test]
fn the_evening_ends_when_the_human_leaves_and_everyone_takes_their_stack() {
    let mut evening = a_loses_everything(Seat::A);
    leave(&mut evening, Seat::D);
    between_hands(&mut evening, Seat::A, BetweenHands::Rebuy);
    next_hand(&mut evening);
    // A wins B's small blind of 1 and C's big blind of 2.
    act(&mut evening, Seat::A, Action::Raise { to: 6 });
    act(&mut evening, Seat::B, Action::Fold);
    act(&mut evening, Seat::C, Action::Fold);
    assert!(!evening.is_over());
    let (views_before, _) = everything(&evening);

    leave(&mut evening, Seat::A);
    assert_over(&mut evening);
    // Every view that anyone had is still there.
    assert_eq!(everything_readable(&evening), views_before);
    let closed = [
        (vec![200, 200], Some(203), Some(-197)),
        (vec![200], Some(399), Some(199)),
        (vec![200], Some(198), Some(-2)),
        (vec![200], Some(200), Some(0)),
    ];
    assert_eq!(SEATS.map(|seat| account(&evening, seat)), closed);
}

/// Author-derived from the same sentence. The evening goes on with three members and with two.
/// It ends when one is left, who then takes their stack away as well.
#[test]
fn the_evening_ends_when_fewer_than_two_members_remain() {
    let mut evening = four_members(Seat::A, [200; 4]);
    for (leaving, remaining) in [(Seat::C, 3), (Seat::D, 2)] {
        everyone_folds(&mut evening);
        leave(&mut evening, leaving);
        assert!(!evening.is_over());
        next_hand(&mut evening);
        assert_eq!(occupied(&evening).len(), remaining);
    }
    // The small blind of 1 has gone from A to B, from B to D, and now goes from B to A.
    everyone_folds(&mut evening);
    assert_eq!(stacks(&evening), [(Seat::A, 200), (Seat::B, 199)]);
    leave(&mut evening, Seat::B);
    assert_over(&mut evening);
    let nets = SEATS.map(|seat| evening.account(seat).unwrap().net());
    assert_eq!(nets, [Some(0), Some(-1), Some(0), Some(1)]);
}

/// Author-derived from "fewer than two remain after rebuy decisions": a member at zero is
/// still at the table until they decide. When the other one leaves first, no rebuy could bring
/// back a rival, because "nobody joins during an evening".
#[test]
fn a_member_at_zero_keeps_the_evening_open_until_they_decide() {
    let a_at_zero_against_b = || {
        let mut evening = a_loses_everything(Seat::A);
        leave(&mut evening, Seat::C);
        leave(&mut evening, Seat::D);
        assert_eq!(stacks(&evening), [(Seat::A, 0), (Seat::B, 400)]);
        assert!(!evening.is_over());
        evening
    };
    let mut evening = a_at_zero_against_b();
    between_hands(&mut evening, Seat::A, BetweenHands::Rebuy);
    next_hand(&mut evening);
    assert_eq!(stacks(&evening), [(Seat::A, 198), (Seat::B, 399)]);

    let mut evening = a_at_zero_against_b();
    leave(&mut evening, Seat::B);
    assert_over(&mut evening);
    assert_eq!(account(&evening, Seat::A), (vec![200], Some(0), Some(-200)));
}

/// Author-derived: the evening ends "when the owner leaves", so it needs to know their seat,
/// and somebody must sit there.
#[test]
fn the_human_cannot_be_staged_at_an_empty_seat() {
    let names = SEATS.map(|seat| format!("Member {seat:?}"));
    let mut table = StagedTable::for_a_new_evening(names, Seat::A, Seat::D);
    table.members.remove(&Seat::A);
    let refused = Evening::staged(table, deal_to([Seat::B, Seat::C, Seat::D]));
    assert_eq!(refused.err(), Some(StagingError::HumanAtEmptySeat));
}
