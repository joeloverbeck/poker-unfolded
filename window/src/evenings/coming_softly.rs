//! The labels on the plates and the numbers under the names as they come and go. Where each stands at rest is in
//! `at_the_table`.
//!
//! The quotes are from issue #238 unless otherwise marked.

use bevy::prelude::Vec2;

use super::at_the_table::plates;
use super::moving::{BOARD, HANDS, near, seconds};
use super::*;

/// So many numbers stand under a name or above the owner's plate now, each with how it is seen.
fn commitments(hand: &mut Played) -> Vec<(f32, Vec2)> {
    let all = hand.controls_on_their_way("commitment");
    all.into_iter().map(|it| (it.there, it.middle)).collect()
}

/// "'ALL-IN', 'FOLDED' and 'BOUGHT IN 200' come in slightly too large and settle."
#[test]
fn labels_come_in_slightly_too_large_and_settle() {
    let folds = |question: &Question, _: u32| vec![(SECOND, reply(question, |_| Action::Fold))];
    let alone = || known(folds);
    let all = || three_pots(Answers::of(all_in, |_| None));
    for (words, begin) in [
        ("FOLDED", &alone as &dyn Fn() -> Played),
        ("ALL-IN", &all),
        ("BOUGHT IN 200", &all),
    ] {
        let mut hand = begin();
        while !hand.says(words) {
            hand.stop_within(seconds(0.02));
            hand.goes_on(most);
        }
        let mut last = hand.line_on_its_way(words).expect(words);
        assert!((1.15..1.3).contains(&last.large), "{last:?}");
        assert!(last.there < 0.4, "{last:?}");
        for time in [0.1, 0.2, 0.3, 0.4, 0.5] {
            hand.on_to(seconds(time));
            let now = hand.line_on_its_way(words).expect(words);
            assert!(
                now.large <= last.large && now.there >= last.there,
                "{now:?}"
            );
            assert!(
                now.middle.distance(last.middle) < 1.5,
                "it grows in its place"
            );
            last = now;
        }
        assert_eq!((last.large, last.there), (1.0, 1.0), "{words}");
    }
}

/// "The numbers under the names come and go softly".
#[test]
fn the_number_under_a_name_comes_and_goes_softly() {
    // The small blind is yours, and the big one Bram's.
    let mut hand = known(slowly);
    hand.until_due();
    hand.stop_within(Duration::ZERO);
    hand.until_due();
    let mut time = 0.0;
    while commitments(&mut hand).len() < 2 {
        time += 0.02;
        hand.on_to(seconds(time));
    }
    assert!(
        (0.05..0.25).contains(&time),
        "with the first chip, not after {time} s"
    );
    let (there, began) = commitments(&mut hand)[1];
    assert!(there < 0.5);
    hand.on_to(seconds(time + 0.5));
    let (there, ends) = commitments(&mut hand)[1];
    assert_eq!(there, 1.0);
    assert!(
        began.y < ends.y - 5.0 && began.x == ends.x,
        "{began} {ends}"
    );

    while hand.table().view().board.is_empty() {
        let lie = commitments(&mut hand);
        hand.stop_within(Duration::ZERO);
        hand.goes_on(calls);
        if !hand.table().view().board.is_empty() {
            assert_eq!(commitments(&mut hand), lie, "nothing is gone yet");
        }
    }
    hand.on_to(seconds(0.15));
    let fading = commitments(&mut hand);
    assert_eq!(fading.len(), 4);
    assert!(
        fading.iter().all(|it| (0.2..0.8).contains(&it.0)),
        "{fading:?}"
    );
    hand.on_to(seconds(0.3));
    assert_eq!(commitments(&mut hand), []);
}

/// "And the owner's slides so that what stands above the plate stays centred."
#[test]
fn your_number_slides_as_your_decision_comes_and_goes() {
    let members = Answers::of(slowly, |_| None);
    let mut hand = first_dealt(cards(HANDS, BOARD), members);
    hand.until_due();
    let centre = plates(false)[0].center().x;
    let yours = |hand: &mut Played| {
        let all = hand.controls_on_their_way("commitment");
        let yours = all.into_iter().find(|it| it.middle.y > 1290.0);
        yours.expect("your number").middle.x
    };
    while hand.table().choices().is_none() {
        assert!(
            (yours(&mut hand) - centre).abs() < 1.0,
            "alone in the middle"
        );
        hand.stop_within(Duration::ZERO);
        hand.until_due();
    }
    assert!(
        (yours(&mut hand) - centre).abs() < 1.0,
        "it has not gone yet"
    );
    hand.on_to(seconds(0.15));
    let halfway = yours(&mut hand);
    hand.next();
    let beside = yours(&mut hand);
    assert!(
        centre < halfway && halfway < beside,
        "{centre} {halfway} {beside}"
    );
    let label = hand.place_of("Your decision").expect("your decision");
    let (left, right) = (label.min.x - 20.0, beside + 70.0);
    assert!(
        (0.5 * (left + right) - centre).abs() < 3.0,
        "{left} to {right}"
    );

    hand.stop_within(Duration::ZERO);
    hand.act(Action::Call);
    assert!(!hand.says("Your decision"));
    assert!((yours(&mut hand) - beside).abs() < 1.0);
    hand.next();
    assert!((yours(&mut hand) - centre).abs() < 1.0);
}

/// "A member who buys in sees 0 count up to the new stack."
#[test]
fn whoever_buys_in_sees_0_count_up() {
    let mut hand = three_pots(Answers::of(all_in, |_| None));
    hand.stop_within(Duration::ZERO);
    while !hand.says("BOUGHT IN")
        && !matches!(
            hand.table().view().history.last(),
            Some(Event::Rebought { .. })
        )
    {
        hand.next();
        hand.stop_within(Duration::ZERO);
        hand.goes_on(most);
    }
    let Some(Event::Rebought { seat, amount }) = hand.table().view().history.last().cloned() else {
        panic!("nobody has bought in");
    };
    let whose = seat as usize;
    assert_eq!((hand.reads(whose).stack, amount), (0, 200));
    let won = hand.won();
    let mut seen = vec![0];
    for time in [0.1, 0.2, 0.3, 0.4, 0.5, 0.6] {
        hand.on_to(seconds(time));
        seen.push(hand.reads(whose).stack);
        assert_eq!(hand.won(), won, "what was won stays");
    }
    assert!(
        seen.is_sorted() && seen[3] > 20 && seen[3] < 180,
        "{seen:?}"
    );
    hand.next();
    assert_eq!(hand.reads(whose).stack, 200);
}

/// A label that is gone fades where it was: whoever wins with everything they had is all-in no more.
#[test]
fn all_in_goes_once_the_pot_has_come() {
    let mut hand = three_pots(Answers::of(all_in, |_| None));
    let are_all_in = |hand: &mut Played| {
        let places = hand.places_of(&["ALL-IN"]);
        let mut middles: Vec<Vec2> = places.iter().map(|it| it.0.center()).collect();
        middles.sort_by(|one, other| one.x.total_cmp(&other.x));
        middles
    };
    let mut before = Vec::new();
    while hand.table().view().settlement.is_none() {
        hand.next();
        before = are_all_in(&mut hand);
        hand.stop_within(Duration::ZERO);
        hand.goes_on(most);
    }
    // Bram wins the last one, and everybody else has either won or lost before.
    hand.on_to(seconds(0.9));
    let still = are_all_in(&mut hand);
    assert_eq!(still.len(), before.len());
    assert!(before.iter().zip(still).all(|it| near(*it.0, it.1)));
    hand.next();
    assert_eq!(are_all_in(&mut hand).len(), before.len() - 1);
}
