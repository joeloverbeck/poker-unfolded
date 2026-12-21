//! What holds over a whole evening: earlier views, concealed cards and every chip.
//!
//! One evening of five hands, [`an_evening`], serves every test here. What the tests expect of
//! it is author-derived from the rules they quote.

use std::collections::{BTreeMap, BTreeSet};

use poker_unfolded::{Event, Moment, Seat, View};

use crate::detector::{Detector, Objection, moved_deals};
use crate::evenings::{PlayedEvening, an_evening, start, take};
use crate::support::{SEATS, accounts, cards, everything_readable, views_of};

/// 200 from each of four members, 163 for A's top-up and 200 for A's rebuy.
const ALL_BUY_INS: u32 = 1163;

/// Finds everything in a view of this hand that its member may not know.
fn detector(played: &PlayedEvening, hand: u32) -> Detector {
    let views = everything_readable(&played.evening);
    let mut views = views.into_iter();
    let last = views.rfind(|view| view.moment.hand == hand);
    let last = last.expect("the hand was played");
    let deal = played.deals[hand as usize - 1].clone();
    Detector::new(deal, last.history, ALL_BUY_INS)
}

/// Author-derived from "House information boundary" in the rules: what a member sees at a
/// moment holds only what was available then, also "on a revisit ... later in the hand or
/// evening". So a view, once read, never changes, also after its member has left.
#[test]
fn every_view_of_an_earlier_hand_reads_later_as_it_did_at_the_time() {
    let played = an_evening(Seat::A);
    let mut evening = start(Seat::A, &played.deals);
    let mut first_read: BTreeMap<(Moment, Seat), View> = BTreeMap::new();
    for step in &played.steps {
        for view in everything_readable(&evening) {
            let key = (view.moment, view.seat);
            let first = first_read.entry(key).or_insert_with(|| view.clone());
            assert_eq!(view, *first);
        }
        take(&mut evening, *step, &played.deals);
    }
    // The last step ends the evening. Nobody has a view after it, and none is lost.
    let views: Vec<View> = first_read.into_values().collect();
    assert_eq!(everything_readable(&evening), views);

    // Each member has views of the hands they played, by number, with the blinds.
    let hands_of = |seat: Seat| -> BTreeSet<u32> {
        let views = views.iter().filter(|view| view.seat == seat);
        views.map(|view| view.moment.hand).collect()
    };
    let hands = SEATS.map(hands_of);
    let through = |last: u32| BTreeSet::from_iter(1..=last);
    assert_eq!(hands, [through(5), through(5), through(2), through(4)]);
    assert!(
        views
            .iter()
            .all(|v| (v.blinds.small, v.blinds.big) == (1, 2))
    );
}

/// Author-derived from "House information boundary" and "Ending the hand" in the rules:
/// "Folded cards and an uncontested winner's cards stay private." That lasts all evening.
#[test]
fn a_hands_concealed_cards_stay_concealed_in_every_later_hand() {
    let played = an_evening(Seat::A);
    let detectors: Vec<Detector> = (1..=5).map(|hand| detector(&played, hand)).collect();
    let views = everything_readable(&played.evening);
    for view in &views {
        let detector = &detectors[view.moment.hand as usize - 1];
        assert_eq!(detector.objections(view.seat, view.moment, view), []);
    }

    // The detector can fail here: C folded J♥ T♦ in the first hand, and nobody is dealt either
    // in the third.
    let mut leaking = views.into_iter().find(|v| v.moment.hand == 3).unwrap();
    let private_cards = BTreeMap::from([(Seat::C, cards("T♦ J♥"))]);
    leaking.history.push(Event::Showdown { private_cards });
    let [ten, jack] = cards("T♦ J♥");
    assert_eq!(
        detector(&played, 3).concealed_in(leaking.seat, leaking.moment, &leaking),
        [Objection::Concealed(ten), Objection::Concealed(jack)]
    );
}

/// Author-derived from "House information boundary" in the rules: concealed cards, burn cards
/// and future events cannot affect what a member is shown, "including on a revisit after
/// folding or later in the hand or evening". Each hand in turn is dealt again with every card
/// changed that the member had not learned by its end. All their views of the whole evening
/// stay the same, and so does everyone's account.
#[test]
fn no_card_concealed_in_one_hand_changes_a_view_of_any_hand() {
    let played = an_evening(Seat::A);
    let mut twins = 0;
    for seat in SEATS {
        let views = views_of(&played.evening, seat);
        for (at, deal) in played.deals.iter().enumerate() {
            let hand = at as u32 + 1;
            // A member who has left has no view of the later hands.
            let Some(last) = views.iter().rfind(|view| view.moment.hand == hand) else {
                continue;
            };
            let known = detector(&played, hand).known_cards(seat, last.moment);
            // Every seventh is enough: each of them changes every concealed card.
            for moved in moved_deals(deal, &known).into_iter().step_by(7) {
                let mut deals = played.deals.clone();
                deals[at] = moved;
                let twin = played.replayed_with(&deals);
                assert_eq!(views_of(&twin, seat), views, "{seat:?}, hand {hand}");
                assert_eq!(accounts(&twin), accounts(&played.evening));
                twins += 1;
            }
        }
    }
    // Four members played 5, 5, 2 and 4 hands, and each hand has at least five twins.
    assert!(twins >= 80, "only {twins}");
}

/// Author-derived from "Finish by reconciling all awards and returns with the total chips
/// committed and the opening/closing stacks" and from "Every addition counts toward that
/// member's total buy-ins" in the rules. The ticket puts it for each member at every moment:
/// buy-ins plus awards and returns, less contributions and chips taken away, equals the stack.
#[test]
fn every_chip_of_every_member_is_accounted_for_at_every_moment() {
    let evening = an_evening(Seat::A).evening;
    let views = everything_readable(&evening);
    let mut chips: BTreeMap<Seat, i64> = SEATS.map(|seat| (seat, 200)).into();
    let mut bought_in = 800;
    let mut taken_away = 0;
    let mut hands_seen = 0;
    // The view of whoever is first at the table, at each moment in turn.
    let mut moments: BTreeMap<Moment, &View> = BTreeMap::new();
    for view in &views {
        moments.entry(view.moment).or_insert(view);
    }
    for (moment, view) in &moments {
        // Position 0 is the start of a hand. Every other one follows one entry.
        match view.history.last() {
            None => hands_seen += 1,
            Some(Event::BlindPosted { seat, amount, .. }) => {
                *chips.get_mut(seat).unwrap() -= i64::from(*amount);
            }
            Some(Event::Acted { seat, cost, .. }) => {
                *chips.get_mut(seat).unwrap() -= i64::from(cost.to_add);
            }
            Some(Event::Returned(returned)) => {
                *chips.get_mut(&returned.seat).unwrap() += i64::from(returned.amount);
            }
            Some(Event::PotAwarded(awarded)) => {
                for award in &awarded.awards {
                    *chips.get_mut(&award.seat).unwrap() += i64::from(award.amount);
                }
            }
            Some(Event::ToppedUp { seat, amount } | Event::Rebought { seat, amount }) => {
                *chips.get_mut(seat).unwrap() += i64::from(*amount);
                bought_in += amount;
            }
            Some(Event::Left { taken_away: stacks }) => {
                for (seat, stack) in stacks {
                    let left = chips.remove(seat).unwrap() - i64::from(*stack);
                    assert_eq!(left, 0, "{seat:?} left chips behind");
                    taken_away += stack;
                }
            }
            Some(Event::BoardDealt { .. } | Event::Showdown { .. }) => {}
        }
        let members = view.members.iter();
        let stacks: BTreeMap<Seat, i64> = members.map(|(s, m)| (*s, m.stack.into())).collect();
        assert_eq!(stacks, chips, "{moment:?}");
        // All the chips are in stacks, in the middle or taken away.
        let in_stacks: u32 = view.members.values().map(|member| member.stack).sum();
        assert_eq!(in_stacks + view.pot.total() + taken_away, bought_in);
    }
    assert_eq!((hands_seen, bought_in), (5, ALL_BUY_INS));

    // By hand: A bought in for 200 + 163 + 200, and won 2, 1 and 2 after the rebuy. B won 163
    // and 202, and lost 2 to A at the end. C lost 2, and D lost 2 and then 1.
    let results = SEATS.map(|seat| {
        let account = evening.account(seat).unwrap();
        (account.total_buy_ins(), account.taken_away, account.net())
    });
    let expected = [
        (563, Some(205), Some(-358)),
        (200, Some(563), Some(363)),
        (200, Some(198), Some(-2)),
        (200, Some(197), Some(-3)),
    ];
    assert_eq!(results, expected);
}

/// Author-derived from "Introductions and character" in the people foundation: the others know
/// the human by a public identity, and nothing in the rules makes the human's seat a fact of
/// the hand. The evening is over with A's departure in both cases, by either of its two rules.
#[test]
fn no_view_tells_which_member_is_the_human() {
    let [a, b] = [Seat::A, Seat::B].map(|human| everything_readable(&an_evening(human).evening));
    assert_eq!(a, b);
}
