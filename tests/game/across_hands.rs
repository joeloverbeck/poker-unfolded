//! What holds over a whole evening: earlier views, concealed cards and every chip.
//!
//! One evening of five hands serves every test here. It has two showdowns, an all-in, wins by
//! folds, a top-up, a rebuy, departures, a missing small blind, a dead button and the switch
//! to two members. Its cards and actions are author-chosen. What the tests expect of it is
//! author-derived from the rules they quote.

use std::collections::{BTreeMap, BTreeSet};

use poker_unfolded::{
    Action, BetweenHands, Evening, Event, Moment, Seat, StagedDeal, Submission,
    SubmissionBetweenHands, View,
};

use crate::detector::{Detector, Objection, moved_deals};
use crate::evenings::{choose, table_for_four};
use crate::support::{SEATS, answer, cards, everything_readable};

/// Something that a member submitted, or the start of the next hand.
#[derive(Clone, Copy)]
enum Step {
    Acted(Submission),
    BetweenHands(SubmissionBetweenHands),
    NextHand,
}

/// An evening that keeps its cards and its steps, so that a test can play it again.
pub struct PlayedEvening {
    /// The cards of each hand.
    deals: Vec<StagedDeal>,
    steps: Vec<Step>,
    pub evening: Evening,
}

impl PlayedEvening {
    fn act(&mut self, actions: &[(Seat, Action)]) {
        for (seat, action) in actions {
            let submission = answer(&self.evening, *seat, *action);
            self.take(Step::Acted(submission));
        }
    }

    fn between_hands(&mut self, seat: Seat, choice: BetweenHands) {
        let submission = choose(&self.evening, seat, choice);
        self.take(Step::BetweenHands(submission));
    }

    fn take(&mut self, step: Step) {
        take(&mut self.evening, step, &self.deals);
        self.steps.push(step);
    }

    /// The same steps over other cards.
    fn replayed_with(&self, deals: &[StagedDeal]) -> Evening {
        let mut evening = start(Seat::A, deals);
        for step in &self.steps {
            take(&mut evening, *step, deals);
        }
        evening
    }

    /// Finds everything in a view of this hand that its member may not know.
    fn detector(&self, hand: u32) -> Detector {
        let views = everything_readable(&self.evening);
        let mut views = views.into_iter();
        let last = views.rfind(|view| view.moment.hand == hand);
        let last = last.expect("the hand was played");
        let deal = self.deals[hand as usize - 1].clone();
        Detector::new(deal, last.history, ALL_BUY_INS)
    }
}

/// 200 from each of four members, 163 for A's top-up and 200 for A's rebuy.
const ALL_BUY_INS: u32 = 1163;

fn start(human: Seat, deals: &[StagedDeal]) -> Evening {
    let table = table_for_four(human, [200; 4]);
    Evening::staged(table, deals[0].clone()).expect("a legal staged evening")
}

fn take(evening: &mut Evening, step: Step, deals: &[StagedDeal]) {
    match step {
        Step::Acted(submission) => {
            evening.submit(submission).expect("a legal action");
        }
        Step::BetweenHands(submission) => {
            let submitted = evening.submit_between_hands(submission);
            submitted.expect("a legal choice");
        }
        Step::NextHand => {
            let views = everything_readable(evening);
            let played = views.last().unwrap().moment.hand as usize;
            let started = evening.next_staged_hand(deals[played].clone());
            started.expect("nothing keeps the next hand from starting");
        }
    }
}

/// The evening of this module.
pub fn an_evening(human: Seat) -> PlayedEvening {
    use Action::{Bet, Call, Check, Fold, Raise};
    use Seat::{A, B, C, D};
    let deal = |private_cards: &[(Seat, &str)], board| StagedDeal {
        private_cards: private_cards
            .iter()
            .map(|(s, two)| (*s, cards(two)))
            .collect(),
        board: cards(board),
    };
    let deals = vec![
        deal(
            &[(A, "A♣ Q♦"), (B, "K♥ K♦"), (C, "J♥ T♦"), (D, "8♣ 8♠")],
            "K♠ 9♥ 7♦ 4♣ 2♠",
        ),
        deal(
            &[(A, "A♥ 5♦"), (B, "Q♥ Q♠"), (C, "3♣ 3♦"), (D, "J♠ T♠")],
            "Q♣ 9♦ 6♣ 4♠ 2♥",
        ),
        deal(
            &[(A, "7♣ 7♥"), (B, "K♣ J♦"), (D, "T♥ 5♠")],
            "7♠ 8♦ 2♣ A♦ 3♥",
        ),
        deal(
            &[(A, "6♥ 6♦"), (B, "9♠ 4♥"), (D, "A♠ 5♣")],
            "J♣ T♣ 3♠ 2♦ 8♥",
        ),
        deal(&[(A, "9♣ 4♦"), (B, "K♥ 7♦")], "9♥ Q♦ 5♥ 6♠ 2♠"),
    ];
    let mut played = PlayedEvening {
        evening: start(human, &deals),
        deals,
        steps: Vec::new(),
    };

    // D has the button. A loses 163 to B at the showdown and tops up.
    played.act(&[(C, Fold), (D, Fold), (A, Raise { to: 163 }), (B, Call)]);
    played.act(&[(A, Check), (B, Check)].repeat(3));
    played.between_hands(A, BetweenHands::TopUp);
    played.take(Step::NextHand);

    // A has the button, goes all-in and loses 200 to B. C folds the big blind of 2 and leaves.
    played.act(&[(D, Fold), (A, Raise { to: 200 }), (B, Call), (C, Fold)]);
    played.between_hands(C, BetweenHands::Leave);
    played.between_hands(A, BetweenHands::Rebuy);
    played.take(Step::NextHand);

    // B has the button, nobody posts the small blind and D posts 2, which A wins on the flop.
    played.act(&[(A, Call), (B, Fold), (D, Check)]);
    played.act(&[(D, Check), (A, Bet { to: 10 }), (D, Fold)]);
    played.take(Step::NextHand);

    // The button stands at C's empty seat. D posts 1, which A wins with the big blind.
    played.act(&[(B, Fold), (D, Fold)]);
    played.between_hands(D, BetweenHands::Leave);
    played.take(Step::NextHand);

    // A has the button and wins 2 from B at the showdown. That ends with A's departure.
    played.act(&[(A, Call), (B, Check)]);
    played.act(&[(B, Check), (A, Check)].repeat(3));
    played.between_hands(A, BetweenHands::Leave);
    assert!(played.evening.is_over());
    played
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
    let detectors: Vec<Detector> = (1..=5).map(|hand| played.detector(hand)).collect();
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
        detectors[2].concealed_in(leaking.seat, leaking.moment, &leaking),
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
    let views_of = |evening: &Evening, seat: Seat| -> Vec<View> {
        let mut views = everything_readable(evening);
        views.retain(|view| view.seat == seat);
        views
    };
    let accounts_of = |evening: &Evening| SEATS.map(|seat| evening.account(seat));
    let accounts = accounts_of(&played.evening);
    let mut twins = 0;
    for seat in SEATS {
        let views = views_of(&played.evening, seat);
        for (at, deal) in played.deals.iter().enumerate() {
            let hand = at as u32 + 1;
            // A member who has left has no view of the later hands.
            let Some(last) = views.iter().rfind(|view| view.moment.hand == hand) else {
                continue;
            };
            let known = played.detector(hand).known_cards(seat, last.moment);
            // Every seventh is enough: each of them changes every concealed card.
            for moved in moved_deals(deal, &known).into_iter().step_by(7) {
                let mut deals = played.deals.clone();
                deals[at] = moved;
                let twin = played.replayed_with(&deals);
                assert_eq!(views_of(&twin, seat), views, "{seat:?}, hand {hand}");
                assert_eq!(accounts_of(&twin), accounts);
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
