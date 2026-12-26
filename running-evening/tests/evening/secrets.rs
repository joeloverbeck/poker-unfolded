//! Nobody is told what they could not know.

use poker_unfolded::{Event, Seat, Seed, StagedDeal, View};
use running_evening::{Face, Question, Said, WaitsFor};

use crate::support::{
    Plays, Scripted, act, dealt, diagnostic_deal, everybody_always_talks, folds, seconds, varies,
};

type Shown = (View, Vec<Said>, [Option<Face>; 4]);

const SEATS: [Seat; 4] = [Seat::A, Seat::B, Seat::C, Seat::D];

/// Two hands, the first with these cards and the second the same for every caller. Everybody
/// always talks, and the owner says something at each of their decisions. Gives what each member
/// was asked, and what was on show with everything said by then and the face at each seat.
fn played(deal: StagedDeal, plays: Plays) -> (Vec<Question>, Vec<Shown>) {
    let mut evening = dealt(deal);
    let mut seats = Scripted::new(4.0, plays);
    seats.says = everybody_always_talks;
    let (mut now, mut spoke, mut shown) = (seconds(0.0), None, Vec::new());
    for _ in 0..20_000 {
        evening.pass(now, &mut seats);
        let faces = SEATS.map(|seat| evening.face(seat));
        let on_show = (evening.view().clone(), evening.said().to_vec(), faces);
        if shown.last() != Some(&on_show) {
            shown.push(on_show);
        }
        let moment = evening.view().moment;
        if let Some(line) = evening.unread().map(|it| it.number) {
            evening.read(line);
        } else if evening.looks_for_words().is_some() {
            now += seconds(0.1);
        } else {
            match evening.waits_for() {
                WaitsFor::YourDecision if spoke != Some(moment) => {
                    evening.say("Anybody?", None).expect("words");
                    spoke = Some(moment);
                }
                WaitsFor::YourDecision => act(&mut evening, plays),
                WaitsFor::Deal if moment.hand == 1 => {
                    assert!(evening.deal(1, Seed::recorded(77)));
                }
                WaitsFor::Deal | WaitsFor::YourBuyIn => return (seats.asked, shown),
                _ => now += seconds(0.1),
            }
        }
    }
    panic!("it never ended, at {:?}", evening.view().moment);
}

fn cards(pair: [&str; 2]) -> [poker_unfolded::Card; 2] {
    pair.map(|card| card.parse().expect("a card"))
}

/// Issue #86: "The same scripted evening with different concealed cards and the same public play
/// gives every other seat the same questions, and the owner the same picture, until a showdown
/// reveals the difference." Nothing that is said gives it away either, before a hand is over or
/// after it. Issue #96: nor does a face, because "nothing reads a hand to choose" one.
#[test]
fn concealed_cards_change_nothing_for_anybody_else() {
    // The board and everybody else's cards stay the same. These lie nowhere in the deal.
    let others = [cards(["Q♥", "4♥"]), cards(["T♣", "3♦"])];
    let plays: [(&str, Plays); 2] = [("by folds", folds), ("varied", varies)];
    let mut without_a_showdown = 0;
    for (how, plays) in plays {
        for seat in SEATS {
            for pair in others {
                let mut otherwise = diagnostic_deal();
                otherwise.private_cards.insert(seat, pair);
                let (asked, shown) = played(diagnostic_deal(), plays);
                let (asked_otherwise, shown_otherwise) = played(otherwise, plays);

                let showdown = |view: &View| {
                    let events = view.history.iter();
                    let mut showdowns = events.filter(|it| matches!(it, Event::Showdown { .. }));
                    showdowns.next().is_some()
                };
                let first_hand_ends_shown = shown
                    .iter()
                    .any(|(view, ..)| view.moment.hand == 1 && showdown(view));
                let comparable = |view: &View| match first_hand_ends_shown {
                    true => view.moment.hand == 1 && !showdown(view),
                    false => true,
                };
                without_a_showdown += usize::from(!first_hand_ends_shown);

                let told = |asked: &[Question]| -> Vec<Question> {
                    let asked = asked.iter().filter(|question| {
                        let own_cards_differ =
                            question.seat == seat && question.view.moment.hand == 1;
                        !own_cards_differ && comparable(&question.view)
                    });
                    asked.cloned().collect()
                };
                assert!(!told(&asked).is_empty());
                assert_eq!(
                    told(&asked),
                    told(&asked_otherwise),
                    "{how}, cards of {seat:?}"
                );
                if seat != Seat::A {
                    let seen = |shown: &[Shown]| -> Vec<Shown> {
                        shown
                            .iter()
                            .filter(|(view, ..)| comparable(view))
                            .cloned()
                            .collect()
                    };
                    assert_eq!(
                        seen(&shown),
                        seen(&shown_otherwise),
                        "{how}, cards of {seat:?}"
                    );
                }
            }
        }
    }
    assert!(
        without_a_showdown > 0,
        "every first hand came to a showdown"
    );
}

/// A question holds its member's own cards and nobody else's.
#[test]
fn a_question_holds_only_its_members_cards() {
    let deal = diagnostic_deal();
    let (asked, _) = played(diagnostic_deal(), varies);
    for question in asked
        .iter()
        .filter(|question| question.view.moment.hand == 1)
    {
        assert_eq!(question.view.seat, question.seat);
        assert_eq!(
            question.view.private_cards,
            Some(deal.private_cards[&question.seat])
        );
    }
}
