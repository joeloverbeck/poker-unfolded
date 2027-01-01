//! Hand after hand, and what happens between two of them.

use std::time::Duration;

use poker_unfolded::{BetweenHands, Event, Moment, Refusal, Seat, Seed, View};
use running_evening::{Asks, Refused, Reply, RunningEvening, WaitsFor};

use crate::support::{
    Scripted, YOU, all_in, buy_in, calls, dealt, diagnostic_deal, evening, folds, let_them_talk,
    only_words_came_late, seconds, to_the_end, until, until_you, varies,
};

/// Everything at the table: the stacks and what lies in the middle.
fn chips(view: &View) -> u32 {
    let stacks: u32 = view.members.values().map(|member| member.stack).sum();
    stacks + view.pot.total()
}

/// The button and the blinds move after every hand, and buy-ins are the only chips that come in.
/// Twenty hands with folds, raises and all-ins, in which everyone at zero buys in again.
#[test]
fn hands_follow_one_another_and_no_chip_is_lost() {
    let mut evening = evening(Seat::C, 40);
    let mut seats = Scripted::new(4.0, varies);
    let mut now = seconds(0.0);
    let mut bought = 800;
    let mut button = Seat::C;
    let mut rebuys = 0;
    for hand in 1..=20 {
        assert_eq!(evening.view().moment.hand, hand);
        assert_eq!(evening.view().button, button, "hand {hand}");
        for (_, view) in to_the_end(&mut evening, &mut seats, &mut now, varies) {
            if let Some(Event::Rebought { amount, .. }) = view.history.last() {
                bought += amount;
                rebuys += 1;
            }
            assert_eq!(chips(&view), bought, "{:?}", view.moment);
        }
        if evening.waits_for() == WaitsFor::YourBuyIn {
            buy_in(&mut evening, &mut seats, &mut now);
            bought += 200;
            rebuys += 1;
        }
        assert_eq!(evening.waits_for(), WaitsFor::Deal, "after hand {hand}");
        assert_eq!(chips(evening.view()), bought);
        assert!(evening.deal(hand, Seed::recorded(100 + u64::from(hand))));
        // Everyone stays, so the button goes round the four seats.
        button = match button {
            Seat::A => Seat::B,
            Seat::B => Seat::C,
            Seat::C => Seat::D,
            Seat::D => Seat::A,
        };
    }
    assert!(rebuys > 0, "nobody ever bought in again");
    assert!(only_words_came_late(&seats));
}

/// The same seeds and answers give the same evening.
#[test]
fn an_evening_can_be_replayed_from_its_seeds() {
    let play = || {
        let (mut evening, mut seats) = (evening(Seat::A, 9), Scripted::new(4.0, varies));
        let (mut now, mut shown) = (seconds(0.0), Vec::new());
        for hand in 1..=5 {
            shown.extend(to_the_end(&mut evening, &mut seats, &mut now, varies));
            assert!(evening.deal(hand, Seed::recorded(u64::from(hand))));
        }
        shown
    };
    assert_eq!(play(), play());
}

/// Nothing starts the next hand early: not during a hand, nor while the owner has no chips. How a
/// deal waits for the others is tested in `ending.rs`.
#[test]
fn the_next_hand_does_not_start_early() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    assert!(
        !evening.deal(1, Seed::recorded(1)),
        "nothing has been played"
    );
    // B wins 800 with three sixes. A, C and D have nothing left.
    for _ in 0..2_000 {
        if evening.waits_for() == WaitsFor::YourBuyIn {
            break;
        }
        assert!(
            !evening.deal(1, Seed::recorded(1)),
            "at {:?}",
            evening.view().moment
        );
        evening.pass(now, &mut seats);
        if evening.waits_for() == WaitsFor::YourDecision {
            crate::support::act(&mut evening, all_in);
        }
        now += seconds(0.5);
    }
    let whether_they_stay = Asks::BuyInOrLeave { after_hand: 1 };
    let asked = seats.asked.iter();
    let asked: Vec<_> = asked.filter(|it| it.asks == whether_they_stay).collect();
    let asked: Vec<_> = asked.iter().map(|it| it.seat).collect();
    assert_eq!(asked, [Seat::C, Seat::D]);
    assert!(!evening.deal(1, Seed::recorded(1)), "A has no chips");
    buy_in(&mut evening, &mut seats, &mut now);
    assert!(evening.deal(1, Seed::recorded(1)));
    let stacks = evening.view().members.values().map(|member| member.stack);
    assert_eq!(stacks.collect::<Vec<_>>(), [200, 800, 200, 200]);
}

/// Everybody calls A's all-in, and whoever has nothing left goes home.
fn everyone_leaves_at_zero(
    deal: poker_unfolded::StagedDeal,
) -> (RunningEvening, Scripted, Duration) {
    let leaves = |view: &View| match view.choices {
        Some(_) => calls(view),
        None => Reply::BetweenHands(BetweenHands::Leave),
    };
    let mut evening = dealt(deal);
    let mut seats = Scripted::new(4.0, leaves);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    crate::support::act(&mut evening, all_in);
    until_you(&mut evening, &mut seats, &mut now);
    (evening, seats, now)
}

/// Those who go home are gone once the talk ends or the next hand starts, and the evening goes on
/// with whoever is left.
#[test]
fn the_evening_goes_on_without_those_who_left() {
    let (mut evening, mut seats, mut now) = everyone_leaves_at_zero(diagnostic_deal());
    assert_eq!(evening.waits_for(), WaitsFor::YourBuyIn);
    let seated = |view: &View| view.members.keys().copied().collect::<Vec<_>>();
    // C and D are going home while B still has a chance to speak after the hand.
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        seated(evening.view()) == [Seat::A, Seat::B]
    });
    buy_in(&mut evening, &mut seats, &mut now);
    assert!(evening.deal(1, Seed::recorded(1)));
    assert_eq!(seated(evening.view()), [Seat::A, Seat::B]);
}

/// The evening ends once fewer than two members remain. With the cards of A
/// and B exchanged, A wins everything and the others go home.
#[test]
fn the_evening_is_over_once_nobody_else_is_left() {
    let mut deal = diagnostic_deal();
    let (a, b) = (deal.private_cards[&Seat::A], deal.private_cards[&Seat::B]);
    deal.private_cards.insert(Seat::A, b);
    deal.private_cards.insert(Seat::B, a);
    let (mut evening, mut seats, _) = everyone_leaves_at_zero(deal);
    assert_eq!(evening.waits_for(), WaitsFor::Nothing);
    assert_eq!(evening.due(&seats), None);
    let asked = seats.asked.len();
    evening.pass(seconds(9000.0), &mut seats);
    assert_eq!(seats.asked.len(), asked);
    assert!(!evening.deal(1, Seed::recorded(1)));
}

/// "A question is withdrawn once it no longer matters." The owner leaves while C still thinks
/// about buying in again.
#[test]
fn a_question_is_withdrawn_when_the_evening_ends() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    crate::support::act(&mut evening, all_in);
    until(&mut evening, &mut seats, &mut now, |_, seats| {
        seats.last().asks == Asks::BuyInOrLeave { after_hand: 1 }
    });
    let open = seats.last().number;
    now += seconds(2.0);
    evening.pass(now, &mut seats);
    assert_eq!(evening.choose(1, BetweenHands::Leave), Ok(0));
    evening.pass(now, &mut seats);
    assert_eq!(seats.withdrawn, [open]);
    assert_eq!(evening.waits_for(), WaitsFor::Nothing);
    evening.pass(now + seconds(10.0), &mut seats);
    let [(late, Refused::NotOpen)] = &seats.refused[..] else {
        panic!("{:?}", seats.refused);
    };
    assert_eq!(late.question, open);
}

/// Spec #85, story 26: "everything public that has happened since I was last asked". Put end to
/// end, what a member was told is the public record from the start of the evening, each event once.
#[test]
fn a_member_is_told_everything_public_once() {
    let mut evening = evening(Seat::B, 3);
    let mut seats = Scripted::new(4.0, varies);
    let mut now = seconds(0.0);
    let mut record: Vec<(Moment, Event)> = Vec::new();
    for hand in 1..=8 {
        to_the_end(&mut evening, &mut seats, &mut now, varies);
        if evening.waits_for() == WaitsFor::YourBuyIn {
            buy_in(&mut evening, &mut seats, &mut now);
        }
        let events = evening.view().history.iter().enumerate();
        record.extend(events.map(|(index, event)| {
            (
                Moment {
                    hand,
                    position: index + 1,
                },
                event.clone(),
            )
        }));
        assert!(evening.deal(hand, Seed::recorded(u64::from(hand))));
    }
    for seat in [Seat::B, Seat::C, Seat::D] {
        let asked = seats.asked.iter().filter(|question| question.seat == seat);
        let told = asked.flat_map(|question| &question.since);
        let told: Vec<_> = told.map(|it| (it.at, it.event.clone())).collect();
        assert!(told.len() > 40, "{seat:?} was told {} events", told.len());
        assert_eq!(told, record[..told.len()], "{seat:?}");
    }
    assert!(seats.asked.iter().all(|question| question.seat != YOU));
}

/// The game has settled a hand as soon as the last fold is in. The next is still dealt only once
/// the owner has seen that fold and the award.
#[test]
fn the_next_hand_waits_until_the_end_of_this_one_is_on_show() {
    let mut evening = evening(Seat::A, 1);
    let mut seats = Scripted::new(4.0, folds);
    let mut now = seconds(0.0);
    // D, first after the big blind, folds. A folds, B folds, and C has the pot.
    until_you(&mut evening, &mut seats, &mut now);
    crate::support::act(&mut evening, folds);
    let mut dealt_too_early = Vec::new();
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.waits_for() == WaitsFor::Time
    });
    let position = evening.view().moment.position;
    for _ in 0..3 {
        if evening.waits_for() != WaitsFor::Deal && evening.deal(1, Seed::recorded(2)) {
            dealt_too_early.push(evening.view().moment);
        }
        now += seconds(0.3);
        evening.pass(now, &mut seats);
    }
    assert_eq!(dealt_too_early, [], "from position {position}");
    until_you(&mut evening, &mut seats, &mut now);
    assert!(evening.deal(1, Seed::recorded(2)));
}

/// Between hands the owner's buttons come by themselves, where others stood a moment before. So
/// nothing can be pressed until the end of the hand has been there for its time. Spec #85: "A press
/// made for the last question, the last hand or a sheet that has just closed does nothing."
#[test]
fn nothing_can_be_chosen_before_the_end_of_a_hand_has_had_its_time() {
    let mut evening = evening(Seat::A, 1);
    let mut seats = Scripted::new(4.0, folds);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    crate::support::act(&mut evening, folds);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        matches!(evening.view().history.last(), Some(Event::PotAwarded(_)))
    });
    assert_eq!(evening.waits_for(), WaitsFor::Time);
    assert!(!evening.between_hands());
    for choice in [BetweenHands::Leave, BetweenHands::TopUp] {
        assert_eq!(evening.choose(1, choice), Err(Refusal::HandBeingPlayed));
    }
    let due = now + seconds(2.0);
    assert_eq!(
        evening.due(&seats),
        Some(due),
        "it wakes the window for that"
    );
    // Time that passes while the table is out of reach brings no button either.
    evening.hold(true);
    evening.pass(now + seconds(60.0), &mut seats);
    assert_eq!(evening.waits_for(), WaitsFor::Time);
    assert_eq!(evening.due(&seats), None);
    evening.hold(false);
    evening.pass(now + seconds(60.0), &mut seats);
    assert_eq!(evening.waits_for(), WaitsFor::Deal);
    assert!(evening.between_hands());
    now += seconds(60.0);
    let_them_talk(&mut evening, &mut seats, &mut now);
    assert_eq!(evening.due(&seats), None, "and now it waits for the owner");
}

/// Issue #238: "'Continue' can be pressed before that, as every button can." An owner who goes on has seen the end,
/// so nothing waits for its time any more. That counts for the hand on show alone, and not before it has ended.
#[test]
fn an_owner_who_goes_on_has_seen_the_end() {
    let mut evening = evening(Seat::A, 1);
    let mut seats = Scripted::new(4.0, folds);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    assert!(!evening.go_on_from_the_end(1), "it is being played");
    crate::support::act(&mut evening, folds);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        matches!(evening.view().history.last(), Some(Event::PotAwarded(_)))
    });
    assert!(!evening.go_on_from_the_end(2), "another hand");
    assert_eq!(evening.waits_for(), WaitsFor::Time);
    assert!(evening.go_on_from_the_end(1));
    assert_eq!(evening.waits_for(), WaitsFor::Deal);
    assert!(evening.between_hands() && evening.deal(1, Seed::recorded(2)));
    assert_eq!(evening.view().moment.hand, 2);
}

/// What the owner buys is on show for its second like any other event. A deal waits for that, and
/// they can leave all the while.
#[test]
fn a_deal_comes_after_what_was_bought_has_had_its_time() {
    let mut evening = dealt(diagnostic_deal());
    let mut seats = Scripted::new(4.0, calls);
    let mut now = seconds(0.0);
    until_you(&mut evening, &mut seats, &mut now);
    crate::support::act(&mut evening, all_in);
    until_you(&mut evening, &mut seats, &mut now);
    assert_eq!(evening.waits_for(), WaitsFor::YourBuyIn);
    assert_eq!(evening.choose(1, BetweenHands::Rebuy), Ok(200));
    evening.pass(now, &mut seats);
    assert!(evening.deal(1, Seed::recorded(1)));
    for later in [0.0, 0.9] {
        evening.pass(now + seconds(later), &mut seats);
        assert_eq!(evening.waits_for(), WaitsFor::Time, "after {later} s");
        assert_eq!(evening.view().moment.hand, 1);
        assert!(evening.between_hands());
    }
    evening.pass(now + seconds(1.0), &mut seats);
    assert_eq!(evening.view().moment.hand, 2);
    assert!(!evening.between_hands());
}

/// A win by folds ends the hand without a question about cards, and the next can be dealt.
#[test]
fn a_hand_that_ends_by_folds_is_followed_by_the_next() {
    let mut evening = evening(Seat::D, 1);
    let mut seats = Scripted::new(4.0, folds);
    let mut now = seconds(0.0);
    to_the_end(&mut evening, &mut seats, &mut now, folds);
    let last = evening.view().history.last();
    assert!(matches!(last, Some(Event::PotAwarded(_))), "{last:?}");
    assert_eq!(evening.waits_for(), WaitsFor::Deal);
    assert!(evening.deal(1, Seed::recorded(2)));
    assert_eq!(evening.view().moment.hand, 2);
}
