//! The talk after a hand.
//!
//! Issue #88: "Up to four lines may be said after a hand. The member whose chips changed most is
//! asked first, then the others clockwise, once each, and whoever is spoken to comes next."

use std::time::Duration;

use poker_unfolded::{Action, BetweenHands, Event, Seat, Seed, StagedDeal};
use running_evening::{
    Afterwards, Asks, Doing, Expression, Invitation, Line, Question, Reply, RunningEvening, To,
    WaitsFor,
};

use crate::support::{
    Plays, Says, Scripted, act, all_in, calls, dealt, diagnostic_deal, folds, is_free, seconds,
    to_the_end, until,
};

fn line(to: To) -> Option<Line> {
    Some(Line {
        to,
        words: "Well played.".to_owned(),
        expression: Expression::Amused,
    })
}

/// The diagnostic deal, in which B wins, or with B's cards for this seat instead.
fn won_by(winner: Seat) -> StagedDeal {
    let mut deal = diagnostic_deal();
    let (best, other) = (deal.private_cards[&Seat::B], deal.private_cards[&winner]);
    deal.private_cards.insert(Seat::B, other);
    deal.private_cards.insert(winner, best);
    deal
}

/// The evening just after a hand, once the owner can go on. Nobody has had the time to answer.
fn after_a_hand(
    deal: StagedDeal,
    plays: Plays,
    says: Says,
) -> (RunningEvening, Scripted, Duration) {
    after_a_hand_who_mean(deal, plays, says, |_| None)
}

fn after_a_hand_who_mean(
    deal: StagedDeal,
    plays: Plays,
    says: Says,
    means: crate::support::Means,
) -> (RunningEvening, Scripted, Duration) {
    let mut evening = dealt(deal);
    let mut seats = Scripted::new(4.0, plays);
    seats.says = says;
    seats.means = means;
    let mut now = seconds(0.0);
    while !evening.between_hands() {
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.between_hands() || evening.waits_for() == WaitsFor::YourDecision
        });
        if evening.waits_for() == WaitsFor::YourDecision {
            act(&mut evening, plays);
        }
    }
    (evening, seats, now)
}

/// After the hand, and only then, whoever is asked something says this.
fn then(question: &Question, line: Option<Line>) -> Option<Line> {
    line.filter(|_| !matches!(question.asks, Asks::Decide(_)))
}

/// Lets five minutes pass, with an owner who goes on from every line. Gives who was asked for
/// something to say after the hand, and who said something.
fn goes_on(
    evening: &mut RunningEvening,
    seats: &mut Scripted,
    now: &mut Duration,
) -> (Vec<Seat>, Vec<Seat>) {
    let lines = evening.said().len();
    for _ in 0..3000 {
        evening.pass(*now, seats);
        assert_ne!(evening.waits_for(), WaitsFor::YourDecision);
        if let Some(line) = evening.unread().map(|it| it.number) {
            evening.read(line);
        }
        *now += Duration::from_millis(100);
    }
    let asked = seats.asked.iter().filter(|it| it.asks == Asks::Speak);
    let said = evening.said()[lines..].iter().map(|it| it.by);
    (asked.map(|it| it.seat).collect(), said.collect())
}

/// Everybody has put in 2, so whoever wins has changed by 6 and the others by 2.
#[test]
fn everybody_has_one_chance_and_whoever_changed_most_comes_first() {
    for (winner, order) in [
        (Seat::B, [Seat::B, Seat::C, Seat::D]),
        (Seat::C, [Seat::C, Seat::D, Seat::B]),
        (Seat::D, [Seat::D, Seat::B, Seat::C]),
        // A won, and the three others have changed alike.
        (Seat::A, [Seat::B, Seat::C, Seat::D]),
    ] {
        for (says, lines) in [
            ((|_| None) as Says, 0),
            (|question| then(question, line(To::Table)), 3),
            (|question| then(question, line(To::Member(Seat::A))), 3),
        ] {
            let (mut evening, mut seats, mut now) = after_a_hand(won_by(winner), calls, says);
            let shown = evening.view().clone();
            let (asked, said) = goes_on(&mut evening, &mut seats, &mut now);
            assert_eq!(asked, order, "{winner:?} won");
            assert_eq!(said, order[..lines], "{winner:?} won");
            assert_eq!(evening.view(), &shown);
            assert_eq!(evening.due(&seats), None, "the talk is over");
        }
    }
}

/// Losing counts as much as winning. A and B share a pot of 60 and have won 10 each, and C has lost
/// 20 in it. D has folded for nothing.
#[test]
fn whoever_lost_the_most_comes_first_too() {
    let mut deal = diagnostic_deal();
    for (seat, cards) in [
        (Seat::B, ["A♦", "8♣"]),
        (Seat::C, ["7♣", "2♠"]),
        (Seat::D, ["6♥", "5♥"]),
    ] {
        let cards = cards.map(|card| card.parse().expect("a card"));
        deal.private_cards.insert(seat, cards);
    }
    let plays: Plays = |view| match &view.choices {
        Some(choices) if view.seat == Seat::C && view.board.is_empty() && !is_free(choices) => {
            Reply::Act(Action::Raise { to: 20 })
        }
        _ if view.seat == Seat::D => folds(view),
        _ => calls(view),
    };
    let (mut evening, mut seats, mut now) = after_a_hand(deal, plays, |_| None);
    let standings = evening.standings().into_values();
    let changes: Vec<_> = standings.map(|it| it.this_hand).collect();
    assert_eq!(changes, [Some(10), Some(10), Some(-20), Some(0)]);
    let (asked, _) = goes_on(&mut evening, &mut seats, &mut now);
    assert_eq!(asked, [Seat::C, Seat::D, Seat::B]);
}

/// B won. They speak to D, who comes next, and C still has a chance afterwards.
#[test]
fn whoever_is_spoken_to_comes_next() {
    let says: Says = |question| match question.seat {
        Seat::B => then(question, line(To::Member(Seat::D))),
        _ => None,
    };
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::B), calls, says);
    let (asked, said) = goes_on(&mut evening, &mut seats, &mut now);
    assert_eq!(asked, [Seat::B, Seat::D, Seat::C]);
    assert_eq!(said, [Seat::B]);
}

/// #221: Bram mentions Dorn to the owner. Dorn gets his one chance ahead of Calla,
/// then mentions Bram to the table. Bram has had his turn, so he gets another.
#[test]
fn mentions_bring_forward_or_renew_a_chance_after_the_hand() {
    let says: Says = |question| {
        if question.asks != Asks::Speak {
            return None;
        }
        let (to, words) = match question.seat {
            Seat::B if question.said.is_empty() => (To::Member(Seat::A), "Dorn heard that!"),
            Seat::D => (To::Table, "Only Bram could say that."),
            Seat::B => (To::Table, "Of course."),
            _ => (To::Table, "Bram and Dorn, really?"),
        };
        Some(Line {
            to,
            words: words.into(),
            expression: Expression::Amused,
        })
    };
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::B), calls, says);
    let (asked, said) = goes_on(&mut evening, &mut seats, &mut now);
    assert_eq!(asked, [Seat::B, Seat::D, Seat::B, Seat::C]);
    assert_eq!(said, asked);
    let reasons: Vec<_> = seats
        .asked
        .iter()
        .filter(|q| q.asks == Asks::Speak)
        .map(|q| q.invitation)
        .collect();
    assert_eq!(
        reasons,
        [
            None,
            Some(Invitation::MentionedBy(Seat::B)),
            Some(Invitation::MentionedBy(Seat::D)),
            None
        ]
    );
}

/// "Members who always answer each other still get back to play after two more lines, and after
/// four between hands." B and C speak to each other, so D has no chance.
#[test]
fn the_talk_ends_after_four_lines() {
    let says: Says = |question| match question.seat {
        Seat::B => then(question, line(To::Member(Seat::C))),
        Seat::C => then(question, line(To::Member(Seat::B))),
        _ => then(question, line(To::Table)),
    };
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::B), calls, says);
    let (asked, said) = goes_on(&mut evening, &mut seats, &mut now);
    assert_eq!(said, [Seat::B, Seat::C, Seat::B, Seat::C]);
    assert_eq!(asked, said);
}

/// "'Deal' is open throughout, and somebody who is only looking for something to say doesn't hold
/// it up." It starts at once while B looks for words, and reads the line that B has said.
#[test]
fn the_next_hand_starts_during_the_talk() {
    let says: Says = |question| then(question, line(To::Member(Seat::C)));
    for said in [false, true] {
        let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::B), calls, says);
        if said {
            until(&mut evening, &mut seats, &mut now, |evening, _| {
                evening.unread().is_some()
            });
        } else {
            assert_eq!(evening.looks_for_words(), Some(Seat::B));
        }
        assert_eq!(evening.waits_for(), WaitsFor::Deal);
        let open = seats.last().number;
        assert!(evening.deal(1, Seed::recorded(1)));
        assert_eq!(evening.view().moment.hand, 2);
        assert_eq!((evening.unread(), evening.looks_for_words()), (None, None));

        // What B still wanted to say comes too late, and nobody goes on with that talk.
        now += seconds(10.0);
        let asked = seats.asked.len();
        evening.pass(now, &mut seats);
        assert_eq!(seats.withdrawn, [open][usize::from(said)..]);
        assert_eq!(seats.refused.len(), usize::from(!said));
        assert_eq!(evening.said().len(), usize::from(said));
        let speaking = seats.asked[asked..]
            .iter()
            .filter(|it| it.asks == Asks::Speak);
        assert_eq!(speaking.count(), 0);
    }
}

/// A line that has come and is not on show yet doesn't hold up the next hand either, and it is not
/// lost. It goes into "So far", and play doesn't stop at it. B's comes while the evening is held.
#[test]
fn a_line_on_its_way_does_not_hold_up_the_next_hand() {
    let says: Says = |question| then(question, line(To::Member(Seat::C)));
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::B), calls, says);
    assert_eq!(evening.looks_for_words(), Some(Seat::B));
    evening.hold(true);
    now += seconds(10.0);
    evening.pass(now, &mut seats);
    assert_eq!((evening.unread(), evening.said()), (None, &[][..]));

    assert!(evening.deal(1, Seed::recorded(1)));
    assert_eq!(evening.view().moment.hand, 2);
    assert_eq!(evening.unread(), None);
    let heard = evening.said().iter().map(|it| (it.by, it.at.hand));
    assert_eq!(heard.collect::<Vec<_>>(), [(Seat::B, 1)]);
    evening.hold(false);
    evening.pass(now, &mut seats);
    assert_eq!(evening.looks_for_words(), None, "C has no chance any more");
    assert_eq!((seats.withdrawn, seats.refused), (vec![], vec![]));
}

/// "The action and its line appear together", and "play stops at it". So a deal takes nothing from
/// what is said with a purchase. B's comes while the evening is held, and the owner deals before it
/// is on show. It comes on show with the chips, and the next hand waits until it is read.
#[test]
fn a_deal_leaves_what_comes_with_a_purchase_to_be_read() {
    let says: Says = |question| match question.seat {
        Seat::B => then(question, line(To::Member(Seat::A))),
        _ => None,
    };
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::A), all_in, says);
    evening.hold(true);
    now += seconds(10.0);
    evening.pass(now, &mut seats);
    assert_eq!((evening.unread(), evening.said()), (None, &[][..]));
    assert_eq!(evening.view().members[&Seat::B].stack, 0);

    assert!(evening.deal(1, Seed::recorded(1)));
    evening.hold(false);
    evening.pass(now, &mut seats);
    let on_show = evening.unread().map(|it| (it.by, it.at.hand));
    assert_eq!(on_show, Some((Seat::B, 1)));
    assert_eq!(evening.view().members[&Seat::B].stack, 200);
    now += seconds(600.0);
    evening.pass(now, &mut seats);
    assert_eq!(evening.view().moment.hand, 1);
    assert!(evening.deal_waits() && evening.read(1));
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().moment.hand == 2
    });
}

/// A member who has been spoken to looks for an answer, and whoever only has their chance after
/// the hand doesn't. The owner speaks to C while B still looks for something to say, and later
/// without a name, which goes back to C as whoever was asked first after the owner's own last line.
#[test]
fn whoever_was_spoken_to_looks_for_an_answer() {
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::B), calls, |_| None);
    let mut looks = |evening: &mut RunningEvening| {
        evening.pass(now, &mut seats);
        let before = seats.asked.len();
        let looks = (evening.looks_for_words(), evening.looks_for_an_answer());
        until(evening, &mut seats, &mut now, |evening, seats| {
            seats.asked.len() > before || evening.looks_for_words().is_none()
        });
        looks
    };
    evening.say("Good night, Calla.", None).expect("words");
    assert_eq!(looks(&mut evening), (Some(Seat::B), false));
    assert_eq!(looks(&mut evening), (Some(Seat::C), true));
    assert_eq!(looks(&mut evening), (Some(Seat::D), false));
    assert_eq!(looks(&mut evening), (None, false));

    evening.say("Good night, all.", None).expect("words");
    assert_eq!(looks(&mut evening), (Some(Seat::C), true));
    assert_eq!(looks(&mut evening), (None, false));
}

/// "If the owner speaks after that, an exchange follows as during a hand." While the talk goes on
/// their words only settle who comes next, and four lines remain the most.
#[test]
fn the_owner_can_speak_during_the_talk_and_after_it() {
    let says: Says = |question| match question.seat {
        Seat::B => then(question, line(To::Member(Seat::C))),
        _ => then(question, line(To::Member(Seat::B))),
    };
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::B), calls, says);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    evening
        .say("Were you ever ahead, Dorn?", Some(1))
        .expect("words");
    let (_, said) = goes_on(&mut evening, &mut seats, &mut now);
    // B's line was the first of the four. C has been spoken to as well, after D.
    assert_eq!(said, [Seat::D, Seat::C, Seat::B]);

    for _ in 0..2 {
        evening.say("Good hand, Dorn.", None).expect("words");
        let (_, said) = goes_on(&mut evening, &mut seats, &mut now);
        assert_eq!(said, [Seat::D, Seat::B]);
    }
}

/// Whoever has lost everything is asked for that first, and it is their chance to speak too. All
/// but B have: C buys in again and D goes home. What they say counts among the four.
#[test]
fn a_member_at_zero_speaks_as_they_buy_in_or_go_home() {
    let says: Says = |question| match question.seat {
        Seat::B => then(question, line(To::Member(Seat::C))),
        _ => then(question, line(To::Member(Seat::B))),
    };
    let plays: Plays = |view| match (view.seat, &view.choices) {
        (Seat::D, None) => Reply::BetweenHands(BetweenHands::Leave),
        _ => all_in(view),
    };
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::B), plays, says);
    let (asked, said) = goes_on(&mut evening, &mut seats, &mut now);
    assert_eq!(said, [Seat::C, Seat::D, Seat::B, Seat::C]);
    assert_eq!(asked, [Seat::B, Seat::C], "for something to say");

    // C's words came on show together with their purchase, and D left once the talk ended.
    let did = |line: usize| {
        let position = evening.said()[line].at.position;
        evening.view().history[position - 1].clone()
    };
    assert!(matches!(did(0), Event::Rebought { seat: Seat::C, .. }));
    assert!(matches!(
        evening.view().history.last(),
        Some(Event::Left { taken_away }) if taken_away.contains_key(&Seat::D)
    ));
    assert_eq!(evening.waits_for(), WaitsFor::YourBuyIn);
    assert_eq!(seats.refused, []);
}

/// The owner deals while C still has to buy in, so the hand waits for C, and nobody else is asked
/// for something to say. What C says then has to be read before the hand starts.
#[test]
fn a_line_that_comes_while_a_deal_waits_is_read_first() {
    let says: Says = |question| then(question, line(To::Table));
    let plays: Plays = |view| match view.seat {
        Seat::D => folds(view),
        _ => all_in(view),
    };
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::A), plays, says);
    assert!(evening.deal(1, Seed::recorded(1)));
    assert!(evening.deal_waits());
    for _ in 0..2 {
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.unread().is_some()
        });
        now += seconds(60.0);
        evening.pass(now, &mut seats);
        assert_eq!(evening.waits_for(), WaitsFor::Reading);
        assert_eq!(evening.view().moment.hand, 1);
        let line = evening.unread().expect("a line").number;
        evening.read(line);
    }
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.view().moment.hand == 2
    });
    assert!(seats.asked.iter().all(|it| it.asks != Asks::Speak));
}

/// A deal that is taken back lets the others go on talking.
#[test]
fn the_talk_goes_on_when_a_deal_is_taken_back() {
    let plays: Plays = |view| match view.seat {
        Seat::D => folds(view),
        _ => all_in(view),
    };
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::A), plays, |_| None);
    assert!(evening.deal(1, Seed::recorded(1)));
    evening.take_back_deal(1);
    let (asked, _) = goes_on(&mut evening, &mut seats, &mut now);
    // B and C had their chance as they bought in.
    assert_eq!(asked, [Seat::D]);
}

/// Somebody can say goodbye and go. "It may also say what the member means to do after this hand".
#[test]
fn a_member_can_leave_with_their_words() {
    let says: Says = |question| match question.seat {
        Seat::B => then(question, line(To::Member(Seat::C))),
        _ => None,
    };
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::B), calls, says);
    seats.means = |view| (view.seat == Seat::C).then_some(Afterwards::Leave);
    let (asked, said) = goes_on(&mut evening, &mut seats, &mut now);
    assert_eq!(
        (&asked[..], &said[..]),
        (&[Seat::B, Seat::C, Seat::D][..], &[Seat::B][..])
    );
    assert!(!evening.view().members.contains_key(&Seat::C));
    assert!(evening.deal(1, Seed::recorded(1)));
    assert_eq!(evening.view().members.len(), 3);
}

/// The mark can still be set while the end of the hand is on show. By then B looks for words, and
/// the owner does not wait for them.
#[test]
fn the_owner_leaves_while_somebody_looks_for_words() {
    let mut evening = dealt(won_by(Seat::B));
    let mut seats = Scripted::new(60.0, calls);
    let mut now = seconds(0.0);
    while evening.looks_for_words().is_none() {
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.looks_for_words().is_some() || evening.waits_for() == WaitsFor::YourDecision
        });
        if evening.waits_for() == WaitsFor::YourDecision {
            act(&mut evening, calls);
        }
    }
    let open = seats.last().number;
    assert!(evening.leave_after(1, true));
    for _ in 0..2 {
        now += seconds(2.0);
        evening.pass(now, &mut seats);
    }
    assert!(evening.ending().is_some());
    assert_eq!(seats.withdrawn, [open]);
}

/// D goes home at zero with a word for the table, and once the talk ends D has actually left.
/// Afterwards the owner speaks to nobody in particular, so whoever has been silent longest may
/// answer: C, for B spoke as they bought in.
#[test]
fn words_to_somebody_who_has_gone_are_answered_by_another() {
    let says: Says = |question| match question.seat {
        Seat::C => None,
        _ => then(question, line(To::Table)),
    };
    let plays: Plays = |view| match (view.seat, &view.choices) {
        (Seat::D, None) => Reply::BetweenHands(BetweenHands::Leave),
        _ => all_in(view),
    };
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::A), plays, says);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    assert!(evening.read(1));
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    assert_eq!(evening.unread().map(|it| it.by), Some(Seat::D));
    // D still sits there while their farewell waits, then leaves once the talk ends.
    assert!(evening.view().members.contains_key(&Seat::D));
    assert!(evening.read(2));
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        !evening.view().members.contains_key(&Seat::D)
    });
    evening.say("Safe home.", None).expect("words");
    let (asked, _) = goes_on(&mut evening, &mut seats, &mut now);
    assert_eq!(asked, [Seat::C]);
}

/// If the owner goes home after the hand, nobody is asked for a word before they do.
#[test]
fn nobody_is_asked_when_the_owner_leaves() {
    let mut evening = dealt(won_by(Seat::B));
    let mut seats = Scripted::new(4.0, calls);
    assert!(evening.leave_after(1, true));
    to_the_end(&mut evening, &mut seats, &mut seconds(0.0), calls);
    assert!(evening.ending().is_some());
    assert!(seats.asked.iter().all(|it| it.asks != Asks::Speak));
}

/// The last of the others goes home with a word for the owner. That ends the evening, and what
/// they said is still heard. "It never expires."
#[test]
fn the_last_words_of_an_evening_are_heard() {
    let says: Says = |question| then(question, line(To::Member(Seat::A)));
    let plays: Plays = |view| match &view.choices {
        None => Reply::BetweenHands(BetweenHands::Leave),
        _ => all_in(view),
    };
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::A), plays, says);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        if let Some(line) = evening.unread() {
            assert_ne!(line.by, Seat::D, "nothing is left to go on with");
        }
        evening.ending().is_some() || evening.unread().is_some()
    });
    while evening.ending().is_none() {
        let line = evening.unread().expect("a farewell").number;
        assert!(evening.read(line));
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.ending().is_some() || evening.unread().is_some()
        });
    }
    let heard: Vec<_> = evening.said().iter().map(|it| it.by).collect();
    assert_eq!(heard, [Seat::B, Seat::C, Seat::D]);
    assert_eq!(evening.unread(), None);
    evening.pass(now, &mut seats);
    assert_eq!(evening.said().len(), 3);
}

/// What was said since the last pot was awarded, which the sheet sets apart from the rest.
#[test]
fn what_is_said_after_a_hand_is_known_from_the_rest() {
    let says: Says = |question| match question.asks {
        Asks::Decide(_) => (question.number == 1).then(|| line(To::Table))?,
        _ => line(To::Table),
    };
    let mut evening = dealt(won_by(Seat::B));
    let mut seats = Scripted::new(4.0, calls);
    seats.says = says;
    let mut now = seconds(0.0);
    for _ in 0..1200 {
        evening.pass(now, &mut seats);
        if let Some(line) = evening.unread().map(|it| it.number) {
            evening.read(line);
        }
        if evening.waits_for() == WaitsFor::YourDecision {
            assert_eq!(evening.said_after_the_hand(), []);
            act(&mut evening, calls);
        }
        now += seconds(0.1);
    }
    assert_eq!(evening.said().len(), 4);
    assert_eq!(evening.said_after_the_hand(), &evening.said()[1..]);
    assert!(evening.deal(1, Seed::recorded(1)));
    assert_eq!(evening.said_after_the_hand(), []);
}

/// The owner ends the evening over a line they have not read. It stays among all that was said,
/// and there is nothing left to go on with.
#[test]
fn an_evening_can_be_ended_over_a_line() {
    let says: Says = |question| then(question, line(To::Member(Seat::A)));
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::B), calls, says);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    let said = evening.said().to_vec();
    evening.end();
    assert_eq!(evening.unread(), None);
    assert_eq!(evening.said(), said);
}

/// Issue #117: "somebody who goes home after the hand still sits there until the talk after it has
/// ended or the owner presses Deal, whichever comes first. Their row says at once that they are
/// going, and they can be spoken to and can answer. Then they go with their whole stack, as today."
#[test]
fn a_member_who_says_they_go_home_stays_for_goodbyes_and_can_answer() {
    let says: Says = |question| match (question.seat, question.asks) {
        (Seat::B, Asks::Speak) if question.said.is_empty() => Some(Line {
            to: To::Table,
            words: "I\u{2019}ll be off.".to_owned(),
            expression: Expression::Sincere,
        }),
        (Seat::B, Asks::Speak) => Some(Line {
            to: To::Member(Seat::A),
            words: "Until next week.".to_owned(),
            expression: Expression::Amused,
        }),
        (Seat::C, Asks::Speak) => Some(Line {
            to: To::Member(Seat::B),
            words: "Safe home, Bram.".to_owned(),
            expression: Expression::Sincere,
        }),
        _ => None,
    };
    let (mut evening, mut seats, mut now) =
        after_a_hand_who_mean(won_by(Seat::B), calls, says, |view| {
            (view.seat == Seat::B && view.settlement.is_some()).then_some(Afterwards::Leave)
        });
    // B speaks first (won 6), says "I'll be off." with Afterwards::Leave.
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    let farewell = evening.unread().expect("B's farewell").clone();
    assert_eq!(
        (farewell.by, &farewell.words[..]),
        (Seat::B, "I\u{2019}ll be off.")
    );
    assert_eq!(evening.standings()[&Seat::B].doing, Doing::GoingHome);
    assert!(evening.view().members.contains_key(&Seat::B));
    assert!(evening.face(Seat::B).is_some());
    assert!(seats.gone_home.is_empty());

    // The owner writes to Bram, and Bram answers.
    evening
        .say("Good night, Bram.", Some(farewell.number))
        .expect("words");
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    let reply = evening.unread().expect("B's reply").clone();
    assert_eq!((reply.by, &reply.words[..]), (Seat::B, "Until next week."));
    assert_eq!(evening.standings()[&Seat::B].doing, Doing::GoingHome);
    assert!(evening.read(reply.number));

    // Calla says goodbye to Bram, which counts, and Bram answers again before leaving.
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    let goodbye = evening.unread().expect("C's goodbye").clone();
    assert_eq!((goodbye.by, goodbye.to), (Seat::C, To::Member(Seat::B)));
    assert_eq!(seats.refused, [], "Calla's goodbye was not refused");
    assert!(evening.read(goodbye.number));

    // Once the talk after the hand ends, Bram leaves with their whole stack (206).
    let (_, _) = goes_on(&mut evening, &mut seats, &mut now);
    assert!(!evening.view().members.contains_key(&Seat::B));
    let bram = &evening.standings()[&Seat::B];
    assert_eq!(
        (bram.chips, bram.account.taken_away, bram.doing),
        (206, Some(206), Doing::Left { after_hand: 1 })
    );
    assert_eq!(seats.gone_home, [Seat::B]);
    assert_eq!(seats.refused, []);
}

/// Issue #117: a member who goes home at zero stays for goodbyes, is not asked to buy in again,
/// and leaves with 0 once the talk ends.
#[test]
fn a_member_who_goes_home_at_zero_stays_for_goodbyes() {
    let says: Says = |question| match (question.seat, question.asks) {
        (Seat::D, Asks::BuyInOrLeave { .. }) => Some(Line {
            to: To::Table,
            words: "Cleaned out. Good night.".to_owned(),
            expression: Expression::Sad,
        }),
        (Seat::D, Asks::Speak) => Some(Line {
            to: To::Member(Seat::A),
            words: "See you Friday.".to_owned(),
            expression: Expression::Sincere,
        }),
        (Seat::C, Asks::Speak) => Some(Line {
            to: To::Member(Seat::D),
            words: "Mind the cobbles, Dorn.".to_owned(),
            expression: Expression::Amused,
        }),
        _ => None,
    };
    let plays: Plays = |view| match (view.seat, &view.choices) {
        (Seat::D, None) => Reply::BetweenHands(BetweenHands::Leave),
        (Seat::C, Some(_)) => folds(view),
        _ => all_in(view),
    };
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::A), plays, says);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    let farewell = evening.unread().expect("D's farewell").clone();
    assert_eq!(farewell.by, Seat::D);
    assert_eq!(evening.standings()[&Seat::D].doing, Doing::GoingHome);
    assert!(evening.view().members.contains_key(&Seat::D));

    // Owner replies directly to Dorn's farewell; Dorn answers.
    evening
        .say("Safe home, Dorn.", Some(farewell.number))
        .expect("words");
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    let reply = evening.unread().expect("D's reply").clone();
    assert_eq!((reply.by, &reply.words[..]), (Seat::D, "See you Friday."));
    assert!(evening.read(reply.number));

    let (_, _) = goes_on(&mut evening, &mut seats, &mut now);
    assert_eq!(seats.refused, [], "Calla's goodbye to Dorn counted");
    assert!(
        evening
            .said()
            .iter()
            .any(|it| it.by == Seat::C && it.to == To::Member(Seat::D))
    );
    let asked_to_buy = seats
        .asked_of(Seat::D)
        .into_iter()
        .filter(|it| matches!(it.asks, Asks::BuyInOrLeave { .. }))
        .count();
    assert_eq!(asked_to_buy, 1, "not asked to buy in again");
    assert!(!evening.view().members.contains_key(&Seat::D));
    assert_eq!(
        evening.standings()[&Seat::D].doing,
        Doing::Left { after_hand: 1 }
    );
    assert_eq!(evening.standings()[&Seat::D].account.taken_away, Some(0));
}

/// Issue #117: "Deal never waits for a goodbye." "They are dealt no further hand, are not asked to
/// buy in again, and leave with the stack they had. The blinds and the button of the next hand are
/// what they are today."
#[test]
fn deal_never_waits_for_a_goodbye() {
    let says: Says = |question| match (question.seat, question.asks) {
        (Seat::B, Asks::Speak) => Some(Line {
            to: To::Table,
            words: "I\u{2019}ll be off.".to_owned(),
            expression: Expression::Sincere,
        }),
        _ => None,
    };
    for read_first in [false, true] {
        let (mut evening, mut seats, mut now) =
            after_a_hand_who_mean(won_by(Seat::B), calls, says, |view| {
                (view.seat == Seat::B && view.settlement.is_some()).then_some(Afterwards::Leave)
            });
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.unread().is_some()
        });
        if read_first {
            let number = evening.unread().expect("line").number;
            assert!(evening.read(number));
            evening.pass(now, &mut seats);
            // Calla is thinking of something to say while Bram still sits there going home.
            assert_eq!(evening.looks_for_words(), Some(Seat::C));
        }
        assert_eq!(evening.standings()[&Seat::B].doing, Doing::GoingHome);
        assert_eq!(evening.waits_for(), WaitsFor::Deal);
        assert!(evening.deal(1, Seed::recorded(1)));
        assert!(!evening.deal_waits(), "Deal never waits for a goodbye");
        assert_eq!(evening.view().moment.hand, 2);
        assert!(!evening.view().members.contains_key(&Seat::B));
        assert_eq!(
            evening.standings()[&Seat::B].doing,
            Doing::Left { after_hand: 1 }
        );
        assert_eq!(evening.standings()[&Seat::B].account.taken_away, Some(206));
        // Key, "Button movement": with B gone, A holds the button, small blind is empty, C posts
        // the big blind, and D decides first.
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.view().decision.is_some()
        });
        let view = evening.view();
        assert_eq!(
            (view.button, view.small_blind, view.big_blind),
            (Seat::A, None, Some(Seat::C))
        );
        assert_eq!(view.decision.map(|it| it.seat), Some(Seat::D));
    }
}

/// Issue #117: "The evening still ends by itself when only the owner is left, with those last
/// words heard." The owner can answer the last member's farewell before the evening ends.
#[test]
fn the_last_member_going_home_can_hear_a_goodbye_before_the_evening_ends() {
    let says: Says = |question| match (question.seat, question.asks) {
        (Seat::D, Asks::BuyInOrLeave { .. }) => Some(Line {
            to: To::Member(Seat::A),
            words: "That\u{2019}s me done.".to_owned(),
            expression: Expression::Sad,
        }),
        (Seat::D, Asks::Speak) => Some(Line {
            to: To::Member(Seat::A),
            words: "Good night, friend.".to_owned(),
            expression: Expression::Sincere,
        }),
        _ => None,
    };
    let plays: Plays = |view| match &view.choices {
        None => Reply::BetweenHands(BetweenHands::Leave),
        _ => all_in(view),
    };
    let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::A), plays, says);
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    let farewell = evening.unread().expect("D's farewell").clone();
    assert_eq!(farewell.by, Seat::D);
    assert_eq!(evening.ending(), None, "D stays for goodbyes");
    assert_eq!(evening.standings()[&Seat::D].doing, Doing::GoingHome);
    assert!(!evening.deal(1, Seed::recorded(1)), "nobody else stays");

    evening
        .say("Good night, Dorn.", Some(farewell.number))
        .expect("words");
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    let last_words = evening.unread().expect("D's answer").clone();
    assert_eq!(
        (last_words.by, &last_words.words[..]),
        (Seat::D, "Good night, friend.")
    );
    assert!(evening.read(last_words.number));
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.ending().is_some()
    });
    let ending = evening.ending().expect("only the owner is left");
    assert_eq!(
        ending.left,
        [(Seat::B, 1), (Seat::C, 1), (Seat::D, 1)].into()
    );
    assert_eq!(evening.said().len(), 3);
}

/// Issue #117: once a member is going home, they cannot change their mind in a goodbye and are
/// dealt no further hand, not asked to buy in again, and leave with the stack they had.
#[test]
fn a_member_going_home_cannot_stay_or_top_up_in_a_goodbye() {
    let says: Says = |question| {
        (question.seat == Seat::D && question.asks == Asks::Speak).then(|| Line {
            to: To::Table,
            words: "Good night.".to_owned(),
            expression: Expression::Sincere,
        })
    };
    let (mut evening, mut seats, mut now) =
        after_a_hand_who_mean(won_by(Seat::B), calls, says, |view| {
            if view.seat != Seat::D {
                return None;
            }
            // Says Leave during the hand, then tries to say TopUp during the goodbye.
            match view.settlement {
                None => Some(Afterwards::Leave),
                Some(_) => Some(Afterwards::TopUp),
            }
        });
    assert_eq!(evening.standings()[&Seat::D].doing, Doing::GoingHome);
    let (_, _) = goes_on(&mut evening, &mut seats, &mut now);
    let dorn = &evening.standings()[&Seat::D];
    assert_eq!(
        (dorn.chips, dorn.account.taken_away, dorn.doing),
        (198, Some(198), Doing::Left { after_hand: 1 })
    );
    assert!(!evening.view().members.contains_key(&Seat::D));
}

/// Issue #117: if the owner pressed Deal while the last staying member was at zero, and that
/// member chooses to leave with a farewell line, the waiting deal clears at once so the owner can
/// still say goodbye and hear an answer before the evening ends by itself.
#[test]
fn a_waiting_deal_clears_when_the_last_member_at_zero_leaves() {
    let says: Says = |question| match (question.seat, question.asks) {
        (Seat::D, Asks::BuyInOrLeave { .. }) => Some(Line {
            to: To::Table,
            words: "That\u{2019}s me done, good night.".to_owned(),
            expression: Expression::Sincere,
        }),
        (Seat::D, Asks::Speak) => Some(Line {
            to: To::Member(Seat::A),
            words: "See you next week.".to_owned(),
            expression: Expression::AtEase,
        }),
        _ => None,
    };
    let mut evening = dealt(won_by(Seat::A));
    let mut seats = Scripted::new(4.0, |view| match (view.seat, &view.choices) {
        (_, Some(_)) => all_in(view),
        (_, None) => Reply::BetweenHands(BetweenHands::Leave),
    });
    seats.says = says;
    seats.means = |view| (view.seat != Seat::D).then_some(Afterwards::Leave);
    let mut now = seconds(0.0);
    while !evening.between_hands() {
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.between_hands() || evening.waits_for() == WaitsFor::YourDecision
        });
        if evening.waits_for() == WaitsFor::YourDecision {
            act(&mut evening, all_in);
        }
    }
    // B and C are going home; D is at zero and still deciding. Owner presses Deal.
    assert!(evening.deal(1, Seed::recorded(9)));
    assert!(evening.deal_waits());
    assert!(!evening.view().members.contains_key(&Seat::B));
    assert!(!evening.view().members.contains_key(&Seat::C));

    // D chooses Leave with a farewell line. Deal stops waiting and D stays for goodbyes.
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    let farewell = evening.unread().expect("Dorn's farewell").clone();
    assert_eq!(farewell.words, "That\u{2019}s me done, good night.");
    assert!(!evening.deal_waits());
    assert!(evening.nobody_else_stays());
    assert_eq!(evening.standings()[&Seat::D].doing, Doing::GoingHome);

    // Owner replies to Dorn's farewell without needing to take back the deal, and Dorn answers.
    evening
        .say("Good night, Dorn.", Some(farewell.number))
        .expect("words");
    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.unread().is_some()
    });
    let reply = evening.unread().expect("Dorn answers goodbye").clone();
    assert_eq!(
        (reply.by, &reply.words[..]),
        (Seat::D, "See you next week.")
    );
    assert!(evening.read(reply.number));

    until(&mut evening, &mut seats, &mut now, |evening, _| {
        evening.ending().is_some()
    });
    assert!(evening.ending().is_some());
    assert!(
        evening
            .said()
            .iter()
            .any(|it| it.words == "See you next week.")
    );
}

/// Issue #142: after a hand, an owner line spoken while only an asleep member's interrupted chance
/// remains keeps that chance behind the newer listener and keeps the four-line limit after a hand.
#[test]
fn an_owner_line_after_a_hand_keeps_an_asleep_members_chance_and_the_four_line_limit() {
    // 1. B's chance after the hand is interrupted; C and D finish silently; owner speaks to C
    // while B still sleeps; B wakes and still gets their chance behind C.
    {
        let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::B), calls, |_| None);
        evening.pass(now, &mut seats);
        assert_eq!(
            (seats.last().seat, seats.last().asks),
            (Seat::B, Asks::Speak)
        );
        seats.ends(Seat::B, 1, now);
        evening.pass(now, &mut seats);
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.looks_for_words().is_none()
        });
        assert_eq!(
            evening.dozing(Seat::B),
            Some(running_evening::Dozing::SessionEnded)
        );

        evening.say("Calla, good hand?", None).expect("words");
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.looks_for_words().is_none()
        });

        let before_wake = seats.asked.len();
        assert!(evening.wake(Seat::B));
        until(&mut evening, &mut seats, &mut now, |evening, _| {
            evening.dozing(Seat::B).is_none()
                && !evening.comes_back(Seat::B)
                && evening.looks_for_words().is_none()
        });
        let asks: Vec<(Seat, Asks)> = seats.asked[before_wake..]
            .iter()
            .map(|it| (it.seat, it.asks))
            .collect();
        assert_eq!(
            asks,
            [(Seat::B, Asks::ComeBack), (Seat::B, Asks::Speak)],
            "B keeps their chance after waking"
        );
    }

    // 2. Three lines after the hand have been spoken (ending with C speaking to asleep B, leaving
    // one line of the four). An owner line naming C and D must allow only one more member line
    // (four total after the hand, not five).
    {
        let says: Says = |question| match question.asks {
            Asks::Speak => match (question.seat, question.said.len()) {
                (Seat::C, 0) => line(To::Member(Seat::D)),
                (Seat::D, _) => line(To::Member(Seat::C)),
                (Seat::C, _) => line(To::Member(Seat::B)),
                _ => None,
            },
            _ => None,
        };
        let (mut evening, mut seats, mut now) = after_a_hand(won_by(Seat::B), calls, says);
        evening.pass(now, &mut seats);
        assert_eq!(
            (seats.last().seat, seats.last().asks),
            (Seat::B, Asks::Speak)
        );
        seats.ends(Seat::B, 1, now);
        evening.pass(now, &mut seats);

        // Read the three lines (C -> D -> C -> asleep B) until nobody awake looks for words.
        for _ in 0..3 {
            until(&mut evening, &mut seats, &mut now, |evening, _| {
                evening.unread().is_some()
            });
            let number = evening.unread().expect("a line").number;
            assert!(evening.read(number));
        }
        evening.pass(now, &mut seats);
        assert_eq!(evening.looks_for_words(), None);
        assert_eq!(evening.said_after_the_hand().len(), 3);

        // Now everyone would reply if asked; the four-line limit after a hand still allows one.
        seats.says = |question| then(question, line(To::Table));
        evening
            .say("Calla and Dorn, well played!", None)
            .expect("words");
        let (_, said) = goes_on(&mut evening, &mut seats, &mut now);
        assert_eq!(
            said,
            [Seat::C],
            "only the fourth member line after the hand"
        );
        let member_lines = evening
            .said_after_the_hand()
            .iter()
            .filter(|it| it.by != Seat::A)
            .count();
        assert_eq!(member_lines, 4);
    }
}
