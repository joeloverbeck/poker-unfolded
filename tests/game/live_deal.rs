//! Live evenings: the first button, the shuffled deck and the order of the deal.
//!
//! The answer key fixes its cards and its button, so everything here is author-derived from
//! "The button and deal" in the rules, unless a test says otherwise.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs::File;
use std::process::Command;
use std::{env, io};

use poker_unfolded::{
    Action, BetweenHands, Card, Evening, Moment, NoFreshSeed, NoNextHand, Seat, Seed,
};

use crate::evenings::{between_hands, everyone_folds, leave, stacks};
use crate::key_hands::CARDS_DEALT;
use crate::live_evenings::{
    ShuffledDeck, button_from, evening_seed_for, live_evening, next_live_hand, seed,
};
use crate::support::{SEATS, act, call_down, everything_readable, names, view, views};

/// "Choose the first button fairly at random."
#[test]
fn the_evenings_seed_picks_the_first_button_and_favours_no_seat() {
    let mut picked = BTreeMap::new();
    for place in 0..400 {
        let evening = live_evening(Seat::A, seed(place), seed(0));
        let button = views(&evening)[0].button;
        assert_eq!(button, button_from(seed(place)));
        *picked.entry(button).or_insert(0) += 1;
    }
    // 100 for each seat on average, with a standard deviation below 9.
    let counts = SEATS.map(|seat| picked[&seat]);
    assert!(counts.iter().all(|c| (60..=140).contains(c)), "{counts:?}");
}

/// "Starting with the first occupied seat clockwise after the button, deal one face-down card
/// per member in clockwise order, then another in the same order. Heads-up the big blind
/// receives the first card." Then "burn one concealed card, deal the three flop cards
/// together", "Burn another card before the turn and again before the river".
///
/// Where the button stands after a departure is the ruling of "Button movement" in the key.
#[test]
fn a_live_hand_is_dealt_from_the_top_of_its_shuffled_deck_in_the_accepted_order() {
    use Seat::{A, B, C, D};

    // The places in the deck, counted from 1 at the top. Four members take places 1 to 8 and
    // place 9 is burned. The flop is 10 to 12, 13 is burned, the turn is 14, 15 is burned and
    // the river is 16. Each member fewer moves everything after the first cards up.
    type Places = (&'static [[usize; 2]], [usize; 5]);
    let places_for = |members: usize| -> Places {
        match members {
            4 => (&[[1, 5], [2, 6], [3, 7], [4, 8]], [10, 11, 12, 14, 16]),
            3 => (&[[1, 4], [2, 5], [3, 6]], [8, 9, 10, 12, 14]),
            2 => (&[[1, 3], [2, 4]], [6, 7, 8, 10, 12]),
            _ => panic!("no hand has {members} members"),
        }
    };

    // The first button, who leaves after the first hand, the hand that is looked at, where its
    // button stands, and who is dealt a card first, second and so on.
    type Case = (Seat, &'static [Seat], u64, Seat, &'static [Seat]);
    let cases: [Case; 12] = [
        // The first hand, with the button at each seat.
        (D, &[], 1, D, &[A, B, C, D]),
        (A, &[], 1, A, &[B, C, D, A]),
        (B, &[], 1, B, &[C, D, A, B]),
        (C, &[], 1, C, &[D, A, B, C]),
        // The button moves on by one seat.
        (D, &[], 2, A, &[B, C, D, A]),
        // B leaves after posting the big blind. Nobody posts the next small blind, and in the
        // hand after that the button stands at B's empty seat.
        (D, &[B], 2, A, &[C, D, A]),
        (D, &[B], 3, B, &[C, D, A]),
        // A leaves after posting the small blind. The button stands at A's empty seat.
        (D, &[A], 2, A, &[B, C, D]),
        // C leaves before posting a blind. The button moves on to A.
        (D, &[C], 2, A, &[B, D, A]),
        // Two members are left, and the one without the button is the big blind.
        (D, &[C, D], 2, B, &[A, B]),
        (D, &[C, D], 3, A, &[B, A]),
        (D, &[A, B], 2, D, &[C, D]),
    ];
    for (first_button, leaving, hand, button, dealt_in_turn) in cases {
        let case = format!("button {first_button:?}, {leaving:?} leave, hand {hand}");
        let human = SEATS.into_iter().find(|seat| !leaving.contains(seat));
        let evening_seed = evening_seed_for(first_button);
        let mut evening = live_evening(human.unwrap(), evening_seed, seed(1));
        for number in 2..=hand {
            everyone_folds(&mut evening);
            if number == 2 {
                leaving.iter().for_each(|seat| leave(&mut evening, *seat));
            }
            next_live_hand(&mut evening, seed(number));
        }

        let deck = ShuffledDeck::of(seed(hand));
        let (private_cards, board) = places_for(dealt_in_turn.len());
        assert_eq!(views(&evening)[0].button, button, "{case}");
        assert_eq!(views(&evening).len(), dealt_in_turn.len(), "{case}");
        for (seat, places) in dealt_in_turn.iter().zip(private_cards) {
            let dealt = view(&evening, *seat).private_cards;
            assert_eq!(dealt, Some(deck.at(*places)), "{case}: {seat:?}");
        }
        call_down(&mut evening);
        assert_eq!(views(&evening)[0].board, deck.at(board), "{case}");
    }
}

/// The four members' private cards and then the board of a first hand with D on the button.
/// Everybody goes all-in before the flop.
fn thirteen_cards(hand_seed: u64) -> Vec<Card> {
    let mut evening = live_evening(Seat::A, evening_seed_for(Seat::D), hand_seed);
    act(&mut evening, Seat::C, Action::Raise { to: 200 });
    for seat in [Seat::D, Seat::A, Seat::B] {
        act(&mut evening, seat, Action::Call);
    }
    let views = views(&evening);
    let private_cards = views.iter().flat_map(|view| view.private_cards.unwrap());
    private_cards.chain(views[0].board.clone()).collect()
}

/// "Shuffle a standard 52-card deck without wild cards." No card is dealt twice, and each place
/// that is dealt from holds each of the 52 cards in some deal.
#[test]
fn every_deal_is_thirteen_distinct_cards_of_52_and_each_seed_gives_its_own() {
    let deals: BTreeSet<Vec<Card>> = (0..1000).map(|n| thirteen_cards(seed(n))).collect();
    assert_eq!(deals.len(), 1000);
    let mut dealt_at = [const { BTreeSet::new() }; 13];
    for deal in &deals {
        let distinct: BTreeSet<Card> = deal.iter().copied().collect();
        assert_eq!(distinct.len(), 13);
        for (place, card) in dealt_at.iter_mut().zip(deal) {
            place.insert(*card);
        }
    }
    assert!(dealt_at.iter().all(|cards| cards.len() == 52));
}

/// "Post blinds before exposing private cards."
#[test]
fn both_blinds_of_a_live_hand_are_posted_before_anyone_has_a_card() {
    let evening = live_evening(Seat::A, evening_seed_for(Seat::D), seed(0));
    let after = |position| {
        let moment = Moment { hand: 1, position };
        SEATS.map(|seat| evening.view_at(seat, moment).unwrap())
    };
    for view in [after(0), after(1)].concat() {
        assert_eq!(view.private_cards, None);
        assert!(view.members.values().all(|m| !m.holds_concealed_cards));
    }
    for view in after(CARDS_DEALT) {
        let blinds = (view.small_blind, view.big_blind);
        assert_eq!(blinds, (Some(Seat::A), Some(Seat::B)));
        assert!(view.private_cards.is_some());
        assert!(view.members.values().all(|m| m.holds_concealed_cards));
    }
    let now = evening.view(Seat::C).unwrap().moment;
    assert_eq!(now.position, CARDS_DEALT);
}

/// #25: "The same seed gives the same deal, and with the same actions the same hand." The
/// number of a fresh seed is enough to replay what was started from it.
#[test]
fn a_hand_started_from_fresh_seeds_replays_from_their_numbers() {
    let fresh = || Seed::fresh().expect("the operating system has randomness");
    let (evening_seed, hand_seed) = (fresh(), fresh());
    let numbers = (evening_seed.number(), hand_seed.number());
    assert_ne!(numbers.0, numbers.1);
    let mut played = Evening::live(names(), Seat::A, evening_seed, hand_seed);
    let mut replayed = live_evening(Seat::A, numbers.0, numbers.1);
    assert_eq!(everything_readable(&replayed), everything_readable(&played));
    call_down(&mut played);
    call_down(&mut replayed);
    assert_eq!(everything_readable(&replayed), everything_readable(&played));
}

/// Author-derived from "House information boundary": the first button is public, so it must not
/// say anything about the cards. The same hand seed puts the same card in each place of the
/// deck, wherever the evening's seed has put the button.
#[test]
fn the_evenings_seed_decides_the_first_button_and_no_card() {
    let hand_seed = seed(0);
    let dealt_in_turn = |evening_seed| {
        let mut evening = live_evening(Seat::A, evening_seed, hand_seed);
        call_down(&mut evening);
        let mut views = views(&evening);
        // The member after the button is dealt the first card.
        let first = SEATS.iter().position(|seat| *seat == views[0].button);
        views.rotate_left((first.unwrap() + 1) % 4);
        let private_cards: Vec<_> = views.iter().map(|view| view.private_cards).collect();
        (private_cards, views[0].board.clone())
    };
    let expected = dealt_in_turn(seed(0));
    for place in 1..40 {
        assert_eq!(dealt_in_turn(seed(place)), expected);
    }
}

/// The same refusals as for a staged hand, each of which changes nothing.
#[test]
fn a_live_hand_starts_only_when_the_last_one_is_over_and_everyone_has_chips() {
    fn refused(evening: &mut Evening) -> NoNextHand {
        let before = everything_readable(evening);
        let refusal = evening.next_live_hand(Seed::recorded(seed(9))).unwrap_err();
        assert_eq!(everything_readable(evening), before);
        refusal
    }
    let mut evening = live_evening(Seat::A, evening_seed_for(Seat::D), seed(0));
    assert_eq!(refused(&mut evening), NoNextHand::HandBeingPlayed);

    act(&mut evening, Seat::C, Action::Raise { to: 200 });
    act(&mut evening, Seat::D, Action::Call);
    everyone_folds(&mut evening);
    let lost_everything = |(_, stack): &(Seat, u32)| *stack == 0;
    let (loser, _) = stacks(&evening).into_iter().find(lost_everything).unwrap();
    let pending = NoNextHand::RebuyOrDeparturePending(loser);
    assert_eq!(refused(&mut evening), pending);

    between_hands(&mut evening, loser, BetweenHands::Rebuy);
    next_live_hand(&mut evening, seed(1));
    everyone_folds(&mut evening);
    leave(&mut evening, Seat::A);
    assert_eq!(refused(&mut evening), NoNextHand::EveningOver);
}

/// A process that may open no more files cannot read a seed, which makes a real failure to
/// test. It gets a process of its own, so that no other test runs out of files.
#[test]
fn a_fresh_seed_that_cannot_be_read_is_a_typed_error() {
    const WITHOUT_FILES: &str = "POKER_TEST_WITHOUT_FILES";
    if env::var_os(WITHOUT_FILES).is_none() {
        let this = "live_deal::a_fresh_seed_that_cannot_be_read_is_a_typed_error";
        let run = Command::new("bash")
            .args(["-c", "ulimit -n 64 && exec \"$0\" --exact \"$1\""])
            .arg(env::current_exe().unwrap())
            .arg(this)
            .env(WITHOUT_FILES, "yes")
            .output()
            .expect("bash is installed");
        let printed = String::from_utf8_lossy(&run.stdout);
        assert!(printed.contains("1 passed"), "{printed}");
        return;
    }
    let mut open = Vec::new();
    let out_of_files = loop {
        match File::open("/dev/null") {
            Ok(file) => open.push(file),
            Err(error) => break error,
        }
    };
    let error: NoFreshSeed = Seed::fresh().unwrap_err();
    let cause = error.source().unwrap().downcast_ref::<io::Error>();
    assert_eq!(cause.unwrap().kind(), out_of_files.kind());
}
