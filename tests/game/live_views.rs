//! What members are shown of live hands, with a real seed, a real state of the generator, real
//! burn cards and the rest of a real deck behind them.
//!
//! "House information boundary" in the rules: "Concealed cards of other members, burn cards,
//! deck order, opponent notes and future events cannot affect it, including on a revisit after
//! folding or later in the hand or evening." The spec, #19, adds the seed and the state of the
//! generator. A live hand is shuffled from both and must show neither.

use std::collections::BTreeSet;
use std::fmt::Debug;

use poker_unfolded::{Action, Card, Evening, Event, Help, Seat, View};

use crate::detector::{Detector, Objection, moved_deals};
use crate::evenings::{deal_to, everyone_folds};
use crate::live_evenings::{
    ShuffledDeck, button_from, call_down, evening_seed_for, live_evening, next_live_hand, seed,
};
use crate::random_play::RandomEvening;
use crate::support::{SEATS, act, everything_readable};

/// Help without the two lists that name unseen cards on purpose. Other tests cover those.
fn help_without_possibilities(view: &View) -> Help {
    let mut help = Help::of(view);
    if let Some(made) = &mut help.made_hand {
        made.improved_by = None;
        made.beaten_by = None;
    }
    help
}

/// Everything that `views` say, with help worked out from each, in values and in print.
fn views_and_help(views: Vec<View>) -> Vec<(View, Help, String)> {
    let shown = views.into_iter().map(|view| {
        let help = Help::of(&view);
        let printed = format!("{view:?} {help:?}");
        (view, help, printed)
    });
    shown.collect()
}

/// Whole evenings of random play, with the cards that the test itself deals from each seed.
#[test]
fn the_detector_finds_nothing_concealed_in_views_and_help_of_live_hands() {
    for number in 0..6 {
        let played = RandomEvening::play(number);
        let views = everything_readable(&played.evening);
        for (hand, dealt) in (1..).zip(played.dealt()) {
            let of_hand = || views.iter().filter(|view| view.moment.hand == hand);
            let last = of_hand().next_back().expect("the hand was played");
            let detector = Detector::new(dealt.deal, last.history.clone(), played.bought_in());
            for view in of_hand() {
                assert_eq!(detector.objections(view.seat, view.moment, view), []);
                let help = help_without_possibilities(view);
                assert_eq!(detector.concealed_in(view.seat, view.moment, &help), []);
            }
        }
    }
}

/// The detector can object to each of the real values that a live hand conceals.
#[test]
fn the_detector_objects_to_a_real_seed_a_generator_state_burn_cards_and_the_rest_of_the_deck() {
    let (evening_seed, hand_seed) = (evening_seed_for(Seat::D), seed(1));
    let mut evening = live_evening(Seat::A, evening_seed, hand_seed);
    call_down(&mut evening);
    let deck = ShuffledDeck::of(hand_seed);
    let dealt = deck.dealt(Seat::D, &SEATS);
    // Four members have eight cards, three are burned and five make the board.
    assert_eq!((dealt.burned.len(), dealt.undealt.len()), (3, 36));

    // At the end A knows all thirteen cards that were dealt, and no other.
    let view = evening.view(Seat::A).unwrap();
    let detector = Detector::new(dealt.deal, view.history.clone(), 800);
    let found = |shown: &dyn Debug| detector.concealed_in(Seat::A, view.moment, &shown);
    assert_eq!(found(&view), []);

    for number in [evening_seed, hand_seed, deck.generator_state] {
        let objections = found(&(&view, number));
        assert_eq!(objections, [Objection::LargeNumber(number.to_string())]);
    }
    let concealed = |cards: &[Card]| -> Vec<Objection> {
        let in_order: BTreeSet<Card> = cards.iter().copied().collect();
        in_order.into_iter().map(Objection::Concealed).collect()
    };
    assert_eq!(found(&(&view, dealt.burned)), concealed(&dealt.burned));
    assert_eq!(found(&(&view, &dealt.undealt)), concealed(&dealt.undealt));
    let out_of_play = [&dealt.burned[..], &dealt.undealt].concat();
    assert_eq!(found(&(&view, &deck.cards)), concealed(&out_of_play));

    // The burn card that lay on top of the flop, dealt with it.
    let mut burned_with_the_flop = view.clone();
    let boards = burned_with_the_flop.history.iter_mut();
    let mut flop = boards.filter_map(|event| match event {
        Event::BoardDealt { cards, .. } => Some(cards),
        _ => None,
    });
    flop.next().unwrap().insert(0, dealt.burned[0]);
    let objections = found(&burned_with_the_flop);
    assert_eq!(objections, concealed(&dealt.burned[..1]));
}

/// A staged hand never had a seed, a generator, a burn card or a deck. So a live hand that reads
/// in every way like the staged hand with its cards shows nothing of them, in any form.
#[test]
fn live_evenings_read_exactly_like_staged_evenings_with_the_same_cards() {
    for number in 0..6 {
        let played = RandomEvening::play(number);
        let deals: Vec<_> = played.dealt().into_iter().map(|dealt| dealt.deal).collect();
        let staged = played.staged_with(&deals);
        let live = views_and_help(everything_readable(&played.evening));
        assert_eq!(views_and_help(everything_readable(&staged)), live);
        let accounts = |evening: &Evening| SEATS.map(|seat| evening.account(seat));
        assert_eq!(accounts(&staged), accounts(&played.evening));
    }
}

/// Every card of a live hand that a member has not learned by its end is changed for another
/// one: the other members' cards and what never came of the board. That member is shown the
/// same all evening long.
#[test]
fn no_concealed_card_of_a_live_hand_changes_what_a_member_is_shown() {
    let mut compared = 0;
    for number in 0..3 {
        let played = RandomEvening::play(number);
        let deals: Vec<_> = played.dealt().into_iter().map(|dealt| dealt.deal).collect();
        let shown_to = |seat, evening: &Evening| -> Vec<View> {
            let views = everything_readable(evening).into_iter();
            views.filter(|view| view.seat == seat).collect()
        };
        for seat in SEATS {
            let expected = shown_to(seat, &played.evening);
            for (at, deal) in deals.iter().enumerate() {
                let hand = at as u32 + 1;
                let Some(last) = expected.iter().rfind(|view| view.moment.hand == hand) else {
                    // The member had left by then.
                    continue;
                };
                let chips = played.bought_in();
                let detector = Detector::new(deal.clone(), last.history.clone(), chips);
                let known = detector.known_cards(seat, last.moment);
                let mut changed = deals.clone();
                changed[at] = moved_deals(deal, &known).swap_remove(at);
                if changed[at] == *deal {
                    // Everyone went to the showdown, so nothing stayed concealed.
                    assert_eq!(known.len(), 2 * deal.private_cards.len() + 5);
                    continue;
                }
                let twin = played.staged_with(&changed);
                assert_eq!(shown_to(seat, &twin), expected);
                compared += 1;
            }
        }
    }
    assert!(compared >= 30, "only {compared}");
}

/// Seeds that deal A the same two cards and the same flop when D has the button. The last five
/// were found by trying the 1.2 billion seeds after the first one.
const SAME_FOR_A_THROUGH_THE_FLOP: [u64; 6] = [
    7_000_000_000_000_000_001,
    7_000_000_000_156_744_413,
    7_000_000_000_274_375_364,
    7_000_000_000_728_267_857,
    7_000_000_000_773_711_645,
    7_000_000_001_045_505_541,
];

/// A knows the same in all these evenings, whatever the seeds, the burn cards, the others' cards
/// and the rest of the deck are. So A is shown the same at every moment, also later on.
#[test]
fn a_member_cannot_tell_apart_two_seeds_that_deal_them_the_same_cards() {
    let button_at_d = (0..).map(seed).filter(|s| button_from(*s) == Seat::D);
    let evenings = button_at_d.zip(SAME_FOR_A_THROUGH_THE_FLOP);
    let mut concealed = Vec::new();
    let mut shown_to_a = Vec::new();
    for (evening_seed, hand_seed) in evenings {
        let mut evening = live_evening(Seat::A, evening_seed, hand_seed);
        // B bets the flop, A raises and wins when the others fold.
        for (seat, action) in [
            (Seat::C, Action::Call),
            (Seat::D, Action::Raise { to: 8 }),
            (Seat::A, Action::Call),
            (Seat::B, Action::Call),
            (Seat::C, Action::Fold),
            (Seat::A, Action::Check),
            (Seat::B, Action::Bet { to: 10 }),
            (Seat::D, Action::Call),
            (Seat::A, Action::Raise { to: 40 }),
            (Seat::B, Action::Fold),
            (Seat::D, Action::Fold),
        ] {
            act(&mut evening, seat, action);
        }
        assert!(evening.view(Seat::A).unwrap().settlement.is_some());
        next_live_hand(&mut evening, seed(2));

        let mut views = everything_readable(&evening);
        views.retain(|view| view.seat == Seat::A);
        shown_to_a.push(views_and_help(views));
        let dealt = ShuffledDeck::of(hand_seed).dealt(Seat::D, &SEATS);
        concealed.push((dealt.deal.private_cards[&Seat::B], dealt.burned[0]));
    }
    assert_eq!(shown_to_a.len(), 6);
    assert!(shown_to_a.iter().all(|shown| *shown == shown_to_a[0]));
    concealed.sort_unstable();
    concealed.dedup();
    assert_eq!(concealed.len(), 6);
}

/// #25: "A staged hand played under different seeds gives every member identical views and help
/// at every moment." A staged hand takes no seed of its own. The seeds of its evening are those
/// that picked the first button and shuffled the live hands before and after it.
#[test]
fn a_staged_hand_between_live_hands_reads_the_same_whatever_their_seeds() {
    let shown_under = |place: u64, evening_seed: u64| -> [Vec<(View, Help, String)>; 3] {
        let mut evening = live_evening(Seat::A, evening_seed, seed(100 + place));
        // Whatever the cards are, B wins 1 from A, so every staged hand opens with the same
        // stacks.
        everyone_folds(&mut evening);
        evening.next_staged_hand(deal_to(SEATS)).unwrap();
        act(&mut evening, Seat::D, Action::Raise { to: 20 });
        call_down(&mut evening);
        let of_hand = |evening: &Evening, hand| {
            let mut views = everything_readable(evening);
            views.retain(|view| view.moment.hand == hand);
            views_and_help(views)
        };
        let at_the_time = of_hand(&evening, 2);
        next_live_hand(&mut evening, seed(200 + place));
        call_down(&mut evening);
        assert_eq!(of_hand(&evening, 2), at_the_time);
        [1, 2, 3].map(|hand| of_hand(&evening, hand))
    };
    let mut button_at_d = (0..).map(seed).filter(|s| button_from(*s) == Seat::D);
    let [first, staged, last] = shown_under(0, button_at_d.next().unwrap());
    for (place, evening_seed) in (1..6).zip(button_at_d) {
        let others = shown_under(place, evening_seed);
        assert_eq!(others[1], staged);
        // The live hands around it do differ.
        assert!(others[0] != first && others[2] != last);
    }
}
