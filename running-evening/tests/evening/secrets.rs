//! Nobody is told what they could not know.

use std::collections::{BTreeMap, BTreeSet};

use poker_unfolded::{Event, Seat, Seed, StagedDeal, View};
use running_evening::{Asks, Dozing, Expression, Face, News, Question, Said, TurnedAway, WaitsFor};

use crate::support::{
    Plays, SEATS, Scripted, act, dealt, diagnostic_deal, everybody_always_talks, folds, seconds,
    varies,
};

type Shown = (View, Vec<Said>, [Option<Face>; 4], [Option<Dozing>; 4]);

/// A face to wear that follows from nothing but what everybody sees, and often changes.
fn by_the_table(question: &Question) -> Option<Expression> {
    use Expression::{Amused, AtEase, Smug, Worried};
    let view = &question.view;
    let turn = view.moment.position + view.pot.total() as usize + question.seat as usize;
    [None, Some(Amused), Some(AtEase), Some(Smug), Some(Worried)][turn % 5]
}

/// Two hands, the first with these cards and the second the same for every caller. The
/// owner says something at each of their decisions. Gives what each member
/// was asked, and what was on show with everything said by then, the face at each seat and how it
/// is with waking whoever sits there.
///
/// Where sessions `end`, each member's does over their first decision in each hand. The first
/// attempt to wake them fails, and the second brings a fresh one.
///
/// Where the members are `silent`, their faces alone change, and otherwise they all always talk.
fn played(deal: StagedDeal, plays: Plays, end: bool, silent: bool) -> (Vec<Question>, Vec<Shown>) {
    let mut evening = dealt(deal);
    let mut seats = Scripted::new(4.0, plays);
    seats.says = match silent {
        true => |_| None,
        false => everybody_always_talks,
    };
    seats.wears = by_the_table;
    let not_awake = TurnedAway {
        why: "Nobody opens.".to_owned(),
        remedy: "Try again.".to_owned(),
    };
    let first_fails = [News::TurnedAway(not_awake), News::Here];
    let wakings = first_fails.map(|news| Some((1.0, news)));
    seats.wakings = wakings.into_iter().cycle().take(20).collect();
    let (mut now, mut spoke, mut shown) = (seconds(0.0), None, Vec::new());
    let mut ended = BTreeSet::new();
    for _ in 0..20_000 {
        evening.pass(now, &mut seats);
        if let Some(last) = seats.asked.last().filter(|_| end)
            && matches!(last.asks, Asks::Decide(_))
            && ended.insert((last.seat, last.view.moment.hand))
        {
            let (seat, session) = (last.seat, last.session);
            seats.ends(seat, session, now);
            continue;
        }
        let faces = SEATS.map(|seat| evening.face(seat));
        let dozing = SEATS.map(|seat| evening.dozing(seat));
        let on_show = (
            evening.view().clone(),
            evening.said().to_vec(),
            faces,
            dozing,
        );
        if shown.last() != Some(&on_show) {
            shown.push(on_show);
        }
        let wakes = SEATS.map(|seat| evening.wake(seat));
        let moment = evening.view().moment;
        if wakes.contains(&true) {
            continue;
        }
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
/// after it. Issue #96: nor does a face, because "nothing reads a hand to choose" one. Issue #97:
/// nor does it when members lose their sessions, "fresh ones included". Issue #276: "The same evening with other
/// concealed cards and the same answers shows the same faces."
#[test]
fn concealed_cards_change_nothing_for_anybody_else() {
    // The board and everybody else's cards stay the same. These lie nowhere in the deal.
    let others = [cards(["Q♥", "4♥"]), cards(["T♣", "3♦"])];
    let plays: [(&str, Plays, bool, bool); 5] = [
        ("by folds", folds, false, false),
        ("varied", varies, false, false),
        ("by folds, with fresh sessions", folds, true, false),
        ("varied, with fresh sessions", varies, true, false),
        ("varied, without a word", varies, false, true),
    ];
    let mut without_a_showdown = 0;
    for (how, plays, end, silent) in plays {
        for seat in SEATS {
            for pair in others {
                let mut otherwise = diagnostic_deal();
                otherwise.private_cards.insert(seat, pair);
                let (asked, shown) = played(diagnostic_deal(), plays, end, silent);
                let (asked_otherwise, shown_otherwise) = played(otherwise, plays, end, silent);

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
                        let told_of_the_first =
                            question.view.moment.hand == 1 || question.recalls.is_some();
                        let own_cards_differ = question.seat == seat && told_of_the_first;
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
    let (to_the_end, _) = played(diagnostic_deal(), varies, false, false);
    let (asked, _) = played(diagnostic_deal(), folds, true, false);
    for question in to_the_end
        .iter()
        .chain(&asked)
        .filter(|question| question.view.moment.hand == 1)
    {
        assert_eq!(question.view.seat, question.seat);
        assert_eq!(
            question.view.private_cards,
            Some(deal.private_cards[&question.seat])
        );
    }
    let fresh = asked
        .iter()
        .filter_map(|it| Some((it, it.recalls.as_ref()?)));
    let fresh: Vec<_> = fresh.collect();
    for (question, recalls) in &fresh {
        let mut own = BTreeMap::from([(1, deal.private_cards[&question.seat])]);
        if question.view.moment.hand == 2 {
            let cards = question.view.private_cards;
            own.insert(2, cards.expect("they decide in the second hand"));
        }
        assert_eq!((&recalls.cards, question.asks), (&own, Asks::ComeBack));
    }
    // Everybody folds to the big blind, which is at B and then at C.
    let decided = fresh.iter().map(|(question, _)| question.seat);
    let decided: Vec<Seat> = decided.collect();
    assert_eq!(decided, [Seat::C, Seat::D, Seat::D, Seat::B]);
}
