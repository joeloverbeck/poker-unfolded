//! What the stand-ins say aloud. `docs/foundation/people.md`, "Talk at reading speed": "A folded
//! member can stay in the company without coaching live players or sharing concealed cards."
//! Ticket #39 asks for a long speech, a sentence over the 58 characters of the chosen still,
//! and "Dorn's claim about throwing away a six when he folds".

use poker_unfolded::{Action, Rank, Seat, StagedDeal, Suit, View};
use staged_hand::{Next, Speech, StagedHand, cards, prepared, prepared_talk, table};

use super::support::{card, go_on, submit};

/// The 58 characters of the sentence in the still's balloon, without its quotation marks.
const STILLS_SENTENCE: usize = 58;

/// Every view on show along the worked line, from the blinds to the last award: A calls, bets
/// 20 on the flop, calls 10 at 88 and bets 80 on the turn.
fn worked_line(cards: StagedDeal) -> Vec<View> {
    let mut hand = StagedHand::with(table(), cards, prepared).expect("a legal deal");
    let mut seen = vec![hand.view().clone()];
    let mut actions = [
        Action::Call,
        Action::Bet { to: 20 },
        Action::Call,
        Action::Bet { to: 80 },
    ]
    .into_iter();
    loop {
        while hand.next() == Next::Continue {
            hand.go_on();
            seen.push(hand.view().clone());
        }
        if hand.next() != Next::YourDecision {
            break;
        }
        let action = actions.next().expect("an action for each decision");
        submit(&mut hand, action).expect("a legal action");
        seen.push(hand.view().clone());
    }
    assert_eq!(actions.next(), None, "the line is played to its end");
    seen
}

/// The speeches along a line, each with the event it answers.
fn spoken(line: &[View]) -> Vec<(usize, Speech)> {
    let said = line.iter().filter_map(|view| {
        let speech = prepared_talk(view)?;
        Some((view.history.len(), speech))
    });
    said.collect()
}

#[test]
fn dorn_claims_a_six_when_he_folds_and_says_more_than_the_still_holds() {
    let line = worked_line(cards());
    let dorn: Vec<Speech> = spoken(&line)
        .into_iter()
        .map(|(_, speech)| speech)
        .filter(|speech| speech.speaker == Seat::D)
        .collect();
    let [speech] = dorn[..] else {
        panic!("Dorn speaks once: {dorn:?}");
    };
    assert!(speech.lines.len() > 1, "a speech of several sentences");
    assert!(speech.lines[0].contains("threw away a six"), "{speech:?}");
    let longest = speech.lines.iter().map(|line| line.chars().count()).max();
    assert!(longest > Some(STILLS_SENTENCE), "{speech:?}");

    // He speaks right after his fold, which everyone saw.
    let folded = line
        .iter()
        .find(|view| prepared_talk(view).is_some_and(|speech| speech.speaker == Seat::D));
    let folded = folded.expect("the moment he speaks");
    let last = folded.history.last().expect("an event");
    assert!(matches!(
        last,
        poker_unfolded::Event::Acted {
            seat: Seat::D,
            action: Action::Fold,
            ..
        }
    ));
}

/// The still has Bram and Calla speak before Dorn at 88. They speak again no more than once
/// each on the worked line, and the owner is never a speaker.
#[test]
fn the_talk_is_finite_and_nobody_speaks_for_you() {
    let speakers: Vec<Seat> = spoken(&worked_line(cards()))
        .into_iter()
        .map(|(_, speech)| speech.speaker)
        .collect();
    assert_eq!(
        speakers[..3],
        [Seat::B, Seat::C, Seat::D],
        "the still's order"
    );
    assert!(!speakers.contains(&Seat::A));
    assert!(speakers.len() <= 6, "{speakers:?}");
}

/// Spec #36, "Branch and concealment": "Change folded Dorn to Q♣ T♣ and keep all public events
/// fixed. No other member's information or award changes." With Bram's Q♥ 5♥ in the deal too,
/// and with another turn and river, the same public events bring the same words.
#[test]
fn what_is_said_follows_only_what_everyone_saw() {
    let worked = worked_line(cards());
    let mut dorn = cards();
    dorn.private_cards.insert(
        Seat::D,
        [card(Rank::Queen, Suit::Clubs), card(Rank::Ten, Suit::Clubs)],
    );
    let mut bram = cards();
    bram.private_cards.insert(
        Seat::B,
        [
            card(Rank::Queen, Suit::Hearts),
            card(Rank::Five, Suit::Hearts),
        ],
    );
    for other in [dorn, bram] {
        let other = worked_line(other);
        // Up to the showdown the public events are the same, and so is the talk.
        let before_showdown = |line: &[View]| {
            let shown = line.iter().take_while(|view| {
                !view
                    .history
                    .iter()
                    .any(|event| matches!(event, poker_unfolded::Event::Showdown { .. }))
            });
            spoken(&shown.cloned().collect::<Vec<_>>())
        };
        assert!(
            before_showdown(&worked).len() >= 3,
            "there is talk to compare"
        );
        assert_eq!(before_showdown(&worked), before_showdown(&other));
    }
}

/// `people.md`: "A folded member can stay in the company". Dorn's speech comes on the fold path
/// too, where the owner folds at 88 instead.
#[test]
fn dorn_speaks_whatever_you_do_next() {
    let mut hand = StagedHand::start();
    go_on(&mut hand);
    submit(&mut hand, Action::Call).expect("A calls");
    go_on(&mut hand);
    submit(&mut hand, Action::Bet { to: 20 }).expect("A bets 20");
    let mut said = Vec::new();
    while hand.next() == Next::Continue {
        hand.go_on();
        said.extend(prepared_talk(hand.view()));
    }
    let speakers: Vec<Seat> = said.iter().map(|speech| speech.speaker).collect();
    assert_eq!(speakers, [Seat::B, Seat::C, Seat::D]);
}
