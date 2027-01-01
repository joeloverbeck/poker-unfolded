//! How the owner leaves, how everyone stood, and what the evening cost them.

use std::collections::BTreeMap;
use std::time::Duration;

use poker_unfolded::{Account, Action, BetweenHands, Event, Refusal, Seat, Seed, StagedDeal, View};
use running_evening::{
    Afterwards, Asks, Doing, NotPlaced, Refused, Reply, RunningEvening, State, WaitsFor,
};

use crate::support::{
    Scripted, YOU, act, all_in, calls, dealt, diagnostic_deal, evening, folds, is_free,
    let_them_talk, seconds, sit_down, the_hall, to_the_end, until, until_you, varies,
};

/// Whoever left with these chips after sitting down with 200.
fn left_with(taken_away: u32) -> Account {
    Account {
        buy_ins: vec![200],
        taken_away: Some(taken_away),
    }
}

fn nets(accounts: &BTreeMap<Seat, Account>) -> Vec<i64> {
    let nets = accounts.values().map(|account| account.net());
    nets.map(|net| net.expect("the evening is over")).collect()
}

/// The diagnostic deal with the cards of A and B exchanged, so that A has the three sixes.
fn your_three_sixes() -> StagedDeal {
    let mut deal = diagnostic_deal();
    let (a, b) = (deal.private_cards[&Seat::A], deal.private_cards[&Seat::B]);
    deal.private_cards.insert(Seat::A, b);
    deal.private_cards.insert(Seat::B, a);
    deal
}

fn started(deal: StagedDeal) -> (RunningEvening, Scripted, Duration) {
    let mut evening = dealt(deal);
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    (evening, seats, now)
}

// ---- The account of the answer key ----

/// The members in the key's evening. In the first two hands B alone stays in against A. In the
/// third B alone folds.
fn against_you(view: &View) -> Reply {
    match (view.moment.hand, view.seat) {
        (1 | 2, Seat::B) | (3, Seat::C | Seat::D) => calls(view),
        _ => folds(view),
    }
}

/// A raises to this total before the flop and checks to the end.
fn raise_to(
    evening: &mut RunningEvening,
    seats: &mut Scripted,
    now: &mut Duration,
    to: u32,
) -> u32 {
    until_you(evening, seats, now);
    let decision = evening.view().decision.expect("A decides").moment;
    let raise = Action::Raise { to };
    evening.submit(decision, raise).expect("a legal raise");
    to_the_end(evening, seats, now, calls);
    evening.view().members[&YOU].stack
}

/// `worked-answers.md`, "Top-up, rebuy and departure": "Member first buys 200, falls to 37 and
/// pays 163 to top up to 200. Total buy-ins 363. Loses all 200, elects to rebuy for 200, total 563,
/// and later leaves at 240. Net −323."
///
/// The decks of the second and third hand are the first that come out so.
#[test]
fn the_account_of_the_answer_key() {
    let first_two_hands = |second: u64| {
        let mut evening = dealt(diagnostic_deal());
        let mut seats = Scripted::new(4.0, against_you);
        let mut now = seconds(0.0);
        assert_eq!(raise_to(&mut evening, &mut seats, &mut now, 163), 37);
        let yours = |evening: &RunningEvening| {
            let standing = &evening.standings()[&YOU];
            (standing.chips, standing.this_hand, standing.tonight())
        };
        assert_eq!(yours(&evening), (37, Some(-163), -163));
        assert_eq!(evening.choose(1, BetweenHands::TopUp), Ok(163));
        // "Each addition counts as cost and leaves "tonight" unchanged."
        assert_eq!(yours(&evening), (200, Some(-163), -163));
        until_you(&mut evening, &mut seats, &mut now);
        assert!(evening.deal(1, Seed::recorded(second)));
        let stack = raise_to(&mut evening, &mut seats, &mut now, 200);
        (stack == 0).then(|| {
            assert_eq!(yours(&evening), (0, Some(-200), -363));
            assert_eq!(evening.choose(2, BetweenHands::Rebuy), Ok(200));
            assert_eq!(yours(&evening), (200, Some(-200), -363));
            until_you(&mut evening, &mut seats, &mut now);
            (evening, seats, now)
        })
    };
    let second = (0..200).find(|second| first_two_hands(*second).is_some());
    let second = second.expect("one of the decks beats A");
    let mut evenings = (0..200).filter_map(|third| {
        let (mut evening, mut seats, mut now) = first_two_hands(second)?;
        assert!(evening.deal(2, Seed::recorded(third)));
        let stack = raise_to(&mut evening, &mut seats, &mut now, 20);
        (stack == 240).then_some(evening)
    });
    let mut evening = evenings.next().expect("one of the decks wins 40 for A");
    assert_eq!(evening.ending(), None);
    assert_eq!(evening.choose(3, BetweenHands::Leave), Ok(240));
    let ending = evening.ending().expect("the owner has left");
    assert_eq!(ending.unfinished, None);
    let yours = &ending.accounts[&YOU];
    assert_eq!(yours.buy_ins, [200, 163, 200]);
    assert_eq!(yours.taken_away, Some(240));
    assert_eq!(yours.net(), Some(-323));
    assert_eq!(nets(&ending.accounts).iter().sum::<i64>(), 0);
}

// ---- Everyone's standing ----

/// Issue #87: "This hand" is the change of the stack from the start of the hand to its settlement,
/// and "tonight" the stack less all buy-ins. B wins 8 with the diagnostic deal, and then D leaves
/// and C tops up.
#[test]
fn everyone_stands_as_the_events_on_show_say() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, calls);
    seats.means = |view| match view.seat {
        Seat::C => Some(Afterwards::TopUp),
        Seat::D => Some(Afterwards::Leave),
        _ => None,
    };
    let mut now = seconds(0.0);
    let rows = |evening: &RunningEvening| {
        let standings = evening.standings().into_iter();
        let rows = standings.map(|(seat, it)| {
            let bought = it.account.total_buy_ins();
            (seat, it.chips, it.this_hand, it.tonight(), bought, it.doing)
        });
        rows.collect::<Vec<_>>()
    };
    to_the_end(&mut evening, &mut seats, &mut now, calls);
    // D's row says at once that they are going home, and they stay until the talk ends or Deal.
    let expected = [
        (Seat::A, 198, Some(-2), -2, 200, Doing::Staying),
        (Seat::B, 206, Some(6), 6, 200, Doing::Staying),
        (Seat::C, 200, Some(-2), -2, 202, Doing::ToppedUp(2)),
        (Seat::D, 198, Some(-2), -2, 200, Doing::GoingHome),
    ];
    assert_eq!(rows(&evening), expected);
    let_them_talk(&mut evening, &mut seats, &mut now);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.standings()[&Seat::D].doing == Doing::Left { after_hand: 1 }
    });

    // D has no part in the next hand, and what they took away stays theirs.
    assert!(evening.deal(1, Seed::recorded(1)));
    to_the_end(&mut evening, &mut seats, &mut now, calls);
    let rows = rows(&evening);
    let d = (Seat::D, 198, None, -2, 200, Doing::Left { after_hand: 1 });
    assert_eq!(rows[3], d);
    let this_hand: i64 = rows.iter().filter_map(|row| row.2).sum();
    let tonight: i64 = rows.iter().map(|row| row.3).sum();
    assert_eq!((this_hand, tonight), (0, 0));
}

/// Over evenings that chance decides, in which members top up, leave, buy in again and go home,
/// both columns add up to zero after every hand, and so do the nets at the end. What the rows said
/// last is what everyone takes away.
#[test]
fn both_columns_add_up_to_zero_after_every_hand() {
    fn by_turns(view: &View) -> usize {
        view.moment.hand as usize * 7 + view.seat as usize * 3
    }
    let plays = |view: &View| match (&view.choices, by_turns(view) % 4) {
        (None, 0) => Reply::BetweenHands(BetweenHands::Leave),
        _ => varies(view),
    };
    let means = |view: &View| match by_turns(view) % 11 {
        0 | 5 => Some(Afterwards::TopUp),
        3 => Some(Afterwards::Leave),
        _ => None,
    };
    let (mut hands, mut ended_by_itself, mut left) = (0, 0, 0);
    for deck in 0..40 {
        let button = [Seat::A, Seat::B, Seat::C, Seat::D][deck % 4];
        let mut evening = evening(button, deck as u64);
        let mut seats = Scripted::new(4.0, plays);
        seats.means = means;
        let mut now = seconds(0.0);
        for hand in 1..=12 {
            to_the_end(&mut evening, &mut seats, &mut now, varies);
            hands += 1;
            let standings = evening.standings();
            let this_hand: i64 = standings.values().filter_map(|it| it.this_hand).sum();
            let tonight: i64 = standings.values().map(|it| it.tonight()).sum();
            assert_eq!((this_hand, tonight), (0, 0), "deck {deck}, hand {hand}");
            if evening.waits_for() == WaitsFor::Nothing {
                ended_by_itself += 1;
                break;
            }
            if evening.waits_for() == WaitsFor::YourBuyIn {
                evening.choose(hand, BetweenHands::Rebuy).expect("at zero");
                until_you(&mut evening, &mut seats, &mut now);
            }
            assert!(evening.deal(hand, Seed::recorded(u64::from(hand) + 50)));
        }
        let standings = evening.standings();
        let gone = standings.values();
        left += gone
            .filter(|it| matches!(it.doing, Doing::Left { .. }))
            .count();
        evening.end();
        let ending = evening.ending().expect("it has ended");
        assert_eq!(nets(&ending.accounts).iter().sum::<i64>(), 0, "deck {deck}");
        for (seat, standing) in standings {
            let account = &ending.accounts[&seat];
            assert_eq!(account.buy_ins, standing.account.buy_ins, "{seat:?}");
            if ending.unfinished.is_none() {
                assert_eq!(account.taken_away, Some(standing.chips), "{seat:?}");
            }
        }
    }
    assert!(hands > 100 && ended_by_itself > 5 && left > 40);
}

// ---- Leaving after the hand ----

/// "An owner who marked leaving and loses the last chip." The evening ends once the end of the
/// hand has had its time, and nobody at zero is asked about a hand that will not come.
#[test]
fn an_owner_who_leaves_after_the_hand_can_lose_the_last_chip() {
    let (mut evening, mut seats, mut now) = started(diagnostic_deal());
    assert!(evening.leave_after(1, true));
    assert!(evening.is_leaving());
    act(&mut evening, all_in);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().settlement.is_some()
    });
    let settled = now;
    evening.pass(settled + seconds(1.9), &mut seats);
    assert_eq!(evening.ending(), None);
    assert_eq!(evening.due(&seats), Some(settled + seconds(2.0)));
    evening.pass(settled + seconds(2.0), &mut seats);
    let ending = evening.ending().expect("the owner has left");
    let expected = [(Seat::A, 0), (Seat::B, 800), (Seat::C, 0), (Seat::D, 0)];
    let expected = expected.map(|(seat, taken)| (seat, left_with(taken)));
    assert_eq!(ending.accounts, expected.into());
    assert_eq!(nets(&ending.accounts), [-200, 600, -200, -200]);
    assert_eq!(evening.waits_for(), WaitsFor::Nothing);
    let after = seats.asked.iter();
    let after = after.filter(|it| matches!(it.asks, Asks::BuyInOrLeave { .. }));
    assert_eq!(after.count(), 0);
}

/// "Take the mark back until the hand ends."
#[test]
fn the_mark_can_be_taken_back_until_the_hand_has_ended() {
    let (mut evening, mut seats, mut now) = started(diagnostic_deal());
    assert!(!evening.leave_after(2, true), "that hand has not come");
    assert!(evening.leave_after(1, true));
    act(&mut evening, calls);
    until_you(&mut evening, &mut seats, &mut now);
    while evening.waits_for() == WaitsFor::YourDecision {
        act(&mut evening, calls);
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            let over = evening.view().settlement.is_some();
            over || evening.waits_for() == WaitsFor::YourDecision
        });
    }
    assert!(evening.leave_after(1, false), "the end is still on show");
    until_you(&mut evening, &mut seats, &mut now);
    assert_eq!(evening.waits_for(), WaitsFor::Deal);
    assert!(!evening.leave_after(1, true), "the hand is over");
    assert!(evening.deal(1, Seed::recorded(1)));
    assert!(!evening.leave_after(1, true), "that hand is gone");
    assert!(!evening.is_leaving());
}

// ---- Ending it ----

/// "That hand then changes no total." B wins 8 in the first hand. In the second A has raised and
/// C is asked when the owner ends the evening.
#[test]
fn a_hand_that_is_cut_short_counts_for_nobody() {
    let (mut evening, mut seats, mut now) = started(diagnostic_deal());
    to_the_end(&mut evening, &mut seats, &mut now, calls);
    let_them_talk(&mut evening, &mut seats, &mut now);
    assert!(evening.deal(1, Seed::recorded(1)));
    until_you(&mut evening, &mut seats, &mut now);
    act(&mut evening, all_in);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        matches!(evening.waits_for(), WaitsFor::Answer(..))
    });
    let (open, shown) = (seats.last().number, evening.view().clone());
    evening.end();
    let ending = evening.ending().expect("it has ended");
    assert_eq!(ending.unfinished, Some(2));
    let expected = [
        (Seat::A, 198),
        (Seat::B, 206),
        (Seat::C, 198),
        (Seat::D, 198),
    ];
    let expected = expected.map(|(seat, taken)| (seat, left_with(taken)));
    assert_eq!(ending.accounts, expected.into());

    // Nothing goes on, and the question that is open no longer matters.
    assert_eq!(evening.due(&seats), Some(now));
    for later in [0.0, 5.0, 500.0] {
        evening.pass(now + seconds(later), &mut seats);
        assert_eq!(evening.waits_for(), WaitsFor::Nothing);
        assert_eq!(evening.due(&seats), None);
    }
    assert_eq!(seats.withdrawn, [open]);
    assert!(matches!(seats.refused[..], [(_, Refused::NotOpen)]));
    assert_eq!(evening.view(), &shown);
    assert!(!evening.deal(2, Seed::recorded(1)));
    assert_eq!(evening.ending(), Some(ending));
}

/// The owner's own decision is gone with the evening.
#[test]
fn no_decision_is_left_once_the_evening_has_ended() {
    let (mut evening, _, _) = started(diagnostic_deal());
    let decision = evening.view().decision.expect("A decides").moment;
    evening.end();
    assert_eq!(evening.waits_for(), WaitsFor::Nothing);
    let late = evening.submit(decision, Action::Call);
    assert_eq!(late, Err(NotPlaced::ByTheGame(Refusal::EveningOver)));
    let everyone = [Seat::A, Seat::B, Seat::C, Seat::D];
    let expected = everyone.map(|seat| (seat, left_with(200)));
    let ending = evening.ending().expect("it has ended");
    assert_eq!(ending.accounts, expected.into());
}

/// The game can have settled a hand whose end the owner has not seen. The question said that the
/// hand counts for nobody, so it counts for nobody.
#[test]
fn an_end_that_was_not_on_show_yet_counts_for_nobody() {
    let mut evening = evening(Seat::A, 1);
    let mut seats = Scripted::new(4.0, folds);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    act(&mut evening, folds);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        let last = evening.view().history.last();
        matches!(last, Some(Event::Acted { seat: Seat::B, .. }))
    });
    // B's fold has settled the hand, and the award is not on show.
    assert_eq!(evening.waits_for(), WaitsFor::Time);
    evening.end();
    let ending = evening.ending().expect("it has ended");
    assert_eq!(ending.unfinished, Some(1));
    assert_eq!(nets(&ending.accounts), [0; 4]);
}

/// Between hands the last one counts, from the moment its end is on show.
#[test]
fn the_last_hand_counts_once_its_end_is_on_show() {
    for later in [0.0, 1.0, 30.0] {
        let (mut evening, mut seats, mut now) = started(diagnostic_deal());
        act(&mut evening, calls);
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            matches!(evening.waits_for(), WaitsFor::YourDecision)
        });
        while evening.view().settlement.is_none() {
            act(&mut evening, calls);
            until(&mut evening, &mut seats, &mut now, |evening, _| {
                let over = evening.view().settlement.is_some();
                over || evening.waits_for() == WaitsFor::YourDecision
            });
        }
        evening.pass(now + seconds(later), &mut seats);
        evening.end();
        let ending = evening.ending().expect("it has ended");
        assert_eq!(ending.unfinished, None, "after {later} s");
        assert_eq!(nets(&ending.accounts), [-2, 6, -2, -2], "after {later} s");
    }
}

/// "The evening also ends by itself, with the same totals, when fewer than two people stay." A
/// wins everything, and the others go home one after another.
#[test]
fn the_evening_ends_by_itself_with_everyones_totals() {
    let (mut evening, mut seats, mut now) = started(your_three_sixes());
    seats.plays = |view| match view.choices {
        Some(_) => calls(view),
        None => Reply::BetweenHands(BetweenHands::Leave),
    };
    act(&mut evening, all_in);
    until_you(&mut evening, &mut seats, &mut now);
    let ending = evening.ending().expect("nobody else is left");
    assert_eq!(ending.unfinished, None);
    assert_eq!(nets(&ending.accounts), [600, -200, -200, -200]);
    let left = [(Seat::B, 1), (Seat::C, 1), (Seat::D, 1)];
    assert_eq!(ending.left, left.into(), "D has left too, who was the last");
}

/// B and C go home after the first hand. The evening then ends when the owner leaves D alone, or
/// D the owner, and only the second is a departure of D's.
#[test]
fn only_whoever_went_home_before_the_end_has_left() {
    for owner_leaves in [true, false] {
        let mut evening = dealt(diagnostic_deal());
        let mut seats = Scripted::new(4.0, calls);
        seats.means = |view| match (view.seat, view.moment.hand) {
            (Seat::B | Seat::C, 1) | (Seat::D, 2) => Some(Afterwards::Leave),
            _ => None,
        };
        let mut now = seconds(0.0);
        to_the_end(&mut evening, &mut seats, &mut now, calls);
        until_you(&mut evening, &mut seats, &mut now);
        assert!(evening.deal(1, Seed::recorded(1)));
        until_you(&mut evening, &mut seats, &mut now);
        if owner_leaves {
            seats.means = |_| Some(Afterwards::Stay);
        }
        to_the_end(&mut evening, &mut seats, &mut now, calls);
        until_you(&mut evening, &mut seats, &mut now);
        if owner_leaves {
            assert_eq!(evening.ending(), None);
            evening.end();
        }
        let ending = evening.ending().expect("it has ended");
        let mut left = BTreeMap::from([(Seat::B, 1), (Seat::C, 1)]);
        if !owner_leaves {
            left.insert(Seat::D, 2);
        }
        assert_eq!(ending.left, left);
        assert_eq!(nets(&ending.accounts).iter().sum::<i64>(), 0);
    }
}

/// Issue #99: "The clients are closed when the evening ends". Whoever plays a member is told once
/// that nothing more is asked of them, when they go home and of everybody else at the end.
#[test]
fn whoever_goes_home_is_told_of_once() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, calls);
    seats.means = |view| (view.seat == Seat::C).then_some(Afterwards::Leave);
    let mut now = seconds(0.0);
    to_the_end(&mut evening, &mut seats, &mut now, calls);
    until_you(&mut evening, &mut seats, &mut now);
    // C still sits at the table while the talk after the hand runs.
    assert_eq!(seats.gone_home, []);
    let_them_talk(&mut evening, &mut seats, &mut now);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.view().members.contains_key(&Seat::C)
    });
    assert_eq!(seats.gone_home, [Seat::C]);
    evening.end();
    for _ in 0..2 {
        evening.pass(now, &mut seats);
    }
    assert_eq!(seats.gone_home, [Seat::C, Seat::B, Seat::D]);
}

/// The same of those who have not taken their seat when the owner ends the evening.
#[test]
fn whoever_is_still_on_the_way_is_told_of_the_end() {
    let mut seats = Scripted::new(4.0, calls);
    let mut hall = the_hall();
    hall.pass(seconds(0.0), &mut seats);
    let mut evening = sit_down(hall);
    evening.pass(seconds(0.0), &mut seats);
    assert_eq!(seats.gone_home, []);
    evening.end();
    evening.pass(seconds(0.0), &mut seats);
    assert_eq!(seats.gone_home, [Seat::B, Seat::C, Seat::D]);
}

// ---- A deal that waits ----

/// An evening after a hand in which A won everything, once the end has had its time. B is asked
/// whether they buy in again, and then C and D.
fn everyone_else_at_zero() -> (RunningEvening, Scripted, Duration) {
    let (mut evening, mut seats, mut now) = started(your_three_sixes());
    act(&mut evening, all_in);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.between_hands()
    });
    (evening, seats, now)
}

/// Issue #87: "Pressed while somebody at zero still has to decide, it holds the next hand, names
/// them, and can be taken back until the hand starts."
#[test]
fn a_deal_waits_for_everyone_at_zero_and_starts_by_itself() {
    let (mut evening, mut seats, now) = everyone_else_at_zero();
    assert!(!evening.deal_waits());
    assert!(evening.deal(1, Seed::recorded(1)));
    assert!(evening.deal_waits());
    let doing = |evening: &RunningEvening| {
        let standings = evening.standings().into_values();
        standings.map(|it| it.doing).collect::<Vec<_>>()
    };
    let thinks = Doing::AtZero(Some(State::Thinking));
    let expected = [
        Doing::Staying,
        thinks,
        Doing::AtZero(None),
        Doing::AtZero(None),
    ];
    assert_eq!(doing(&evening), expected);

    // B was asked two seconds ago. Each takes four, and the last has a second on show.
    for (later, waits) in [(9.9, true), (10.0, true), (10.9, true), (11.0, false)] {
        for tenth in 0..=(later * 10.0) as u64 {
            evening.pass(now + Duration::from_millis(tenth * 100), &mut seats);
        }
        assert_eq!(evening.deal_waits(), waits, "after {later} s");
        assert_eq!(evening.view().moment.hand, if waits { 1 } else { 2 });
    }
    let stacks = evening.view().members.values().map(|it| it.stack);
    assert_eq!(stacks.collect::<Vec<_>>(), [800, 200, 200, 200]);
    // It started once. Neither press means anything for the hand after.
    evening.take_back_deal(1);
    assert!(!evening.deal(1, Seed::recorded(2)));
    assert_eq!(evening.view().moment.hand, 2);
}

/// What somebody has done by the time the owner goes on from the end comes on show at once.
#[test]
fn what_others_did_meanwhile_comes_once_the_owner_goes_on() {
    let mut evening = dealt(your_three_sixes());
    let mut seats = Scripted::new(1.0, all_in);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    act(&mut evening, all_in);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().settlement.is_some()
    });
    let won = evening.view().moment.position;
    for later in [0.0, 1.0, 1.1] {
        evening.pass(now + seconds(later), &mut seats);
        assert_eq!(evening.view().moment.position, won, "after {later} s");
    }
    assert!(evening.go_on_from_the_end(1));
    evening.pass(now + seconds(1.1), &mut seats);
    let last = evening.view().history.last();
    assert!(matches!(last, Some(Event::Rebought { .. })), "{last:?}");
    assert!(evening.between_hands());
}

/// Issue #242: whoever shows the evening can still move something when the owner has gone on from the end of the hand.
/// What the others do waits for that. The owner can go on at once, and leaves at once if they have settled that.
#[test]
fn what_follows_the_hand_waits_for_what_moves() {
    for leaves in [false, true] {
        let mut evening = dealt(your_three_sixes());
        let mut seats = Scripted::new(1.0, all_in);
        let mut now = seconds(0.0);
        until_you(&mut evening, &mut seats, &mut now);
        act(&mut evening, all_in);
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.view().settlement.is_some()
        });
        let won = evening.view().moment.position;
        now += seconds(1.1);
        evening.pass(now, &mut seats);
        assert!(!leaves || evening.leave_after(1, true));

        assert!(evening.go_on_from_the_end(1));
        let at_rest = now + seconds(0.8);
        evening.moves_until(at_rest);
        evening.pass(now, &mut seats);
        assert_eq!(evening.ending().is_some(), leaves);
        if leaves {
            continue;
        }
        assert!(evening.between_hands());
        assert_eq!(evening.due(&seats), Some(at_rest));
        evening.pass(at_rest - Duration::from_millis(1), &mut seats);
        assert_eq!(evening.view().moment.position, won);
        evening.pass(at_rest, &mut seats);
        let last = evening.view().history.last();
        assert!(matches!(last, Some(Event::Rebought { .. })), "{last:?}");
    }
}

#[test]
fn a_deal_can_be_taken_back_until_the_hand_starts() {
    let (mut evening, mut seats, mut now) = everyone_else_at_zero();
    assert!(evening.deal(1, Seed::recorded(1)));
    evening.take_back_deal(2);
    assert!(evening.deal_waits(), "that is not this hand");
    assert!(!evening.deal(2, Seed::recorded(1)), "nor is that");
    evening.take_back_deal(1);
    assert!(!evening.deal_waits());
    until_you(&mut evening, &mut seats, &mut now);
    assert_eq!(evening.waits_for(), WaitsFor::Deal);
    evening.pass(now + seconds(60.0), &mut seats);
    assert_eq!(evening.view().moment.hand, 1);
}

/// Whoever goes home ends the wait too, and the evening with it when nobody else is left.
#[test]
fn a_deal_that_waits_goes_with_the_evening() {
    let (mut evening, mut seats, mut now) = everyone_else_at_zero();
    seats.plays = |_| Reply::BetweenHands(BetweenHands::Leave);
    for (_, answer) in &mut seats.coming {
        answer.reply = Reply::BetweenHands(BetweenHands::Leave);
    }
    assert!(evening.deal(1, Seed::recorded(1)));
    until_you(&mut evening, &mut seats, &mut now);
    assert_eq!(evening.waits_for(), WaitsFor::Nothing);
    assert_eq!(evening.view().moment.hand, 1);
    assert!(evening.ending().is_some());
}

/// The owner can top up while the deal waits for somebody, and leave.
#[test]
fn the_owner_can_choose_while_somebody_is_asked() {
    let mut evening = dealt(diagnostic_deal());
    // A calls and checks. B and C go all-in against each other before the flop, and D folds.
    let mut seats = Scripted::new(4.0, |view| match (view.seat, &view.choices) {
        (Seat::B | Seat::C, Some(choices)) if !is_free(choices) => all_in(view),
        _ => folds(view),
    });
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    act(&mut evening, folds);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.between_hands()
    });
    assert_eq!(
        evening.waits_for(),
        WaitsFor::Answer(Seat::C, State::Thinking)
    );
    assert!(evening.deal(1, Seed::recorded(1)));
    // A posted the small blind.
    assert_eq!(evening.choose(1, BetweenHands::TopUp), Ok(1));
    assert!(evening.deal_waits());
    // C's answer is in and not on show yet. The owner can still leave.
    evening.hold(true);
    evening.pass(now + seconds(10.0), &mut seats);
    assert_eq!(evening.choose(1, BetweenHands::Leave), Ok(200));
    let ending = evening.ending().expect("the owner has left");
    assert_eq!(nets(&ending.accounts).iter().sum::<i64>(), 0);
}
