//! The first end-to-end check of issue #85: one evening that crosses most of the edges, without a
//! screen, and with its record. The comments in quotes are its rows.
//!
//! The four decks were looked for once and are always the same. So the cards below are known, and
//! what follows from them is worked out by hand:
//!
//! - Hand 1: Jon 3\u{2660} 7\u{2665}, Lucian 2\u{2665} 6\u{2666}, Hedvig 8\u{2660} 2\u{2666}, Casimir 3\u{2666} 10\u{2660}.
//!   The board is J\u{2666} K\u{2666} 7\u{2663} | 7\u{2660} | 8\u{2665}. Lucian and Casimir go all-in. Both have
//!   7 7 K J, and Casimir's ten beats the eight of the board.
//! - Hand 2: the flop is 7\u{2665} 2\u{2665} 4\u{2660}, and nobody shows.
//! - Hand 3 ends before the flop.
//! - Hand 4: Jon K\u{2666} 9\u{2660}, Hedvig 8\u{2663} 9\u{2666}. The board is Q\u{2660} 10\u{2665} 2\u{2666} | 4\u{2663} | Q\u{2666}.
//!   Both have Q Q, and Jon's king beats the ten of the board.
//!
//! | After hand | Jon | Lucian | Hedvig | Casimir |
//! | --- | ---: | ---: | ---: | ---: |
//! | 1 | 200 \u{2212} 2 = 198 | 0, goes home | 200 \u{2212} 8 = 192 | 210 + 200 = 410 |
//! | 2 | 198 \u{2212} 2 = 196, tops up 4 | | 192 + 2 = 194 | 410, goes home |
//! | 3 | 200 + 1 = 201 | | 194 \u{2212} 1 = 193 | |
//! | 4 | 201 + 193 = 394 | | 0, goes home | |

use std::collections::BTreeMap;

use poker_unfolded::{Action, BetweenHands, Card, Help, Refusal, Seat, Seed, Standing, View};
use running_evening::{
    Afterwards, Asks, Doing, Dozing, Expression, Hall, Introduction, Line, News, Question, Refused,
    Reply, State, To, TurnedAway, WaitsFor,
};

use super::playing::*;
use super::support::*;

const JON: Seat = Seat::A;
const LUCIAN: Seat = Seat::B;
const HEDVIG: Seat = Seat::C;
const CASIMIR: Seat = Seat::D;

fn introduces(seat: Seat) -> Introduction {
    let (name, words) = match seat {
        Seat::A => ("Jon", "Wears a cardigan in July."),
        Seat::B => ("Lucian", "Plays by a script tonight."),
        Seat::C => ("Hedvig", "Plays by a script too."),
        Seat::D => ("Casimir", "Plays by a third script, and comes late."),
    };
    Introduction::new(name, words).expect("an introduction")
}

/// What each member does, from what is public in their own view.
fn plays(view: &View) -> Reply {
    if view.choices_between_hands.is_some() {
        return Reply::BetweenHands(BetweenHands::Leave);
    }
    let before_the_flop = view.board.is_empty();
    Reply::Act(match (view.moment.hand, view.seat) {
        (1, LUCIAN) if before_the_flop => Action::Raise { to: 8 },
        (1, LUCIAN) => Action::Bet { to: 192 },
        (1, HEDVIG) if !before_the_flop => Action::Fold,
        (2, CASIMIR) | (3, HEDVIG) => Action::Fold,
        (2, HEDVIG) if before_the_flop => Action::Check,
        (2, HEDVIG) => Action::Bet { to: 2 },
        _ => Action::Call,
    })
}

fn says(question: &Question) -> Option<Line> {
    let raised = question.view.target == 8 && question.view.board.is_empty();
    let line = |to, words: &str, expression| Line {
        to,
        words: words.to_owned(),
        expression,
    };
    match (question.asks, question.seat, question.view.moment.hand) {
        (Asks::Decide(_), LUCIAN, 1) if question.view.board.is_empty() => {
            let words = "Hedvig, shall we wake the table up?";
            Some(line(To::Member(HEDVIG), words, Expression::Sly))
        }
        (Asks::Decide(_), HEDVIG, 1) if raised => {
            let words = "I have been awake since noon.";
            Some(line(To::Member(LUCIAN), words, Expression::Bored))
        }
        (Asks::Decide(_), CASIMIR, 1) if raised => {
            let words = "I was only resting my eyes.";
            Some(line(To::Table, words, Expression::Flustered))
        }
        _ => None,
    }
}

fn means(view: &View) -> Option<Afterwards> {
    ((view.moment.hand, view.seat) == (2, CASIMIR)).then_some(Afterwards::Leave)
}

fn card(card: &str) -> Card {
    card.parse().expect("a card")
}

#[test]
fn the_whole_evening_in_one_run() {
    // "I sit down. Casimir isn't here yet."
    let mut seats = Scripted::new(3.0, plays);
    (seats.says, seats.means) = (says, means);
    seats.arrives.insert(CASIMIR, Arrives::After(seconds(20.0)));
    let not_awake = TurnedAway {
        why: "Their client did not start.".to_owned(),
        remedy: "Try again.".to_owned(),
    };
    let wakings = [News::TurnedAway(not_awake.clone()), News::Here];
    seats.wakings = wakings.map(|news| Some((2.0, news))).into();
    let mut hall = Hall::open(
        JON,
        [LUCIAN, HEDVIG, CASIMIR].map(|seat| vec![introduces(seat)]),
    );
    hall.pass(seconds(0.0), &mut seats);
    assert!(seats.asked.is_empty(), "nobody is asked before I sit down");
    // The first seed puts the button at D.
    let evening = hall.sit_down(introduces(JON), Seed::recorded(0), Seed::recorded(61));
    let mut it = Playing::new(evening, seats);
    it.until(|evening| {
        !evening.standings().contains_key(&CASIMIR) && evening.standings().len() == 3
    });
    it.until(|evening| evening.looks_for_words().is_none());
    let all_four: BTreeMap<_, _> = SEATS.map(|seat| (seat, introduces(seat))).into();
    let taken: Vec<_> = it
        .seats
        .asked
        .iter()
        .filter(|it| it.asks == Asks::TakeSeat)
        .collect();
    assert_eq!(taken.len(), 2);
    for (question, seat) in taken.iter().zip([LUCIAN, HEDVIG]) {
        assert_eq!((question.seat, &question.introductions), (seat, &all_four));
        assert!(question.said.is_empty() && question.since.is_empty());
    }
    assert!(it.evening.view().history.is_empty(), "nothing is dealt");

    // "Casimir arrives. Hand 1 is dealt with 1 and 2 posted and 800 in chips and pots together."
    it.until(|evening| evening.view().big_blind.is_some());
    let view = it.evening.view();
    let stacks = SEATS.map(|seat| view.members[&seat].stack);
    assert_eq!((view.button, stacks), (CASIMIR, [199, 198, 200, 200]));
    assert_eq!(view.pot.earlier_rounds + view.pot.this_round, 3);

    // "Lucian raises and says a line to Hedvig, who is next. The raise and the line appear
    // together. Hedvig isn't asked until I've gone on."
    it.until(|evening| evening.waits_for() == WaitsFor::YourDecision);
    acts(&mut it, Action::Call);
    let asked = |it: &Playing| it.seats.asked_of(HEDVIG).len();
    let before = asked(&it);
    it.until(|evening| evening.view().target == 8);
    let line = it.evening.unread().expect("his line").clone();
    assert_eq!((line.by, &line.to), (LUCIAN, &To::Member(HEDVIG)));
    assert_eq!(line.at, it.evening.view().moment);
    it.later(30.0);
    assert_eq!(asked(&it), before);
    it.does(|evening| evening.read(line.number));

    // "Hedvig raises by too little, then calls, then the same call comes again. The first is refused
    // with the reason. The second counts. The third changes nothing." 8 rose by 6 from 2, so the
    // least is 14.
    it.pass();
    let question = it.seats.last().clone();
    assert_eq!(question.seat, HEDVIG);
    assert_eq!(question.said.last(), Some(&line));
    let too_little = to(&question, Reply::Act(Action::Raise { to: 9 }));
    let again = to(&question, Reply::Act(Action::Call));
    it.seats.coming.push((it.now + seconds(1.0), too_little));
    it.seats.coming.push((it.now + seconds(4.0), again));
    it.until(|evening| evening.unread().is_some());
    let answer = it.evening.unread().expect("her answer").clone();
    assert_eq!((answer.by, answer.to), (HEDVIG, To::Member(LUCIAN)));
    it.later(2.0);
    let refused: Vec<Refused> = it.seats.refused.iter().map(|(_, why)| *why).collect();
    let least = Refusal::BelowTheLeast { least: 14 };
    assert_eq!(refused, [Refused::ByTheGame(least), Refused::NotOpen]);
    assert_eq!(it.evening.view().members[&HEDVIG].stack, 192);
    it.does(|evening| evening.read(answer.number));
    // She spoke to Lucian, who may answer first and has nothing to say.
    it.until(|evening| matches!(evening.waits_for(), WaitsFor::Answer(CASIMIR, _)));

    // "Casimir's client ends while he decides. He dozes off, his decision stays open, and nobody
    // folds him."
    let question = it.seats.last().clone();
    assert_eq!((question.seat, question.session), (CASIMIR, 1));
    it.now += seconds(1.0);
    it.seats.ends(CASIMIR, 1, it.now);
    it.pass();
    it.later(300.0);
    assert_eq!(it.evening.dozing(CASIMIR), Some(Dozing::SessionEnded));
    assert_eq!(it.evening.view().decision.map(|it| it.seat), Some(CASIMIR));
    // "The first \"Wake\" fails and says why."
    assert!(it.does(|evening| evening.wake(CASIMIR)));
    it.pass();
    it.later(2.0);
    assert_eq!(
        it.evening.dozing(CASIMIR),
        Some(Dozing::NotWoken(Some(not_awake)))
    );
    // "The second starts a fresh session, which gets his cards, public play and the talk, and nobody
    // else's cards. The old session's answer is refused."
    assert!(it.does(|evening| evening.wake(CASIMIR)));
    it.pass();
    it.later(2.0);
    let fresh = it.seats.last().clone();
    assert_eq!(
        (fresh.seat, fresh.session, fresh.asks),
        (CASIMIR, 2, Asks::ComeBack)
    );
    let recalls = fresh.recalls.as_ref().expect("his own cards");
    let his = [card("3\u{2666}"), card("T\u{2660}")];
    let mut recalled = recalls.cards[&1];
    recalled.sort();
    let mut expected = his;
    expected.sort();
    assert_eq!((recalls.cards.len(), recalled), (1, expected));
    // The blinds, two calls, my call, the raise and the call.
    assert_eq!((fresh.since.len(), fresh.said.len()), (7, 2));
    let from_the_old = to(&question, Reply::Act(Action::Fold));
    it.seats.coming.push((it.now, from_the_old));
    it.pass();
    assert_eq!(
        it.seats.refused.last().map(|(_, why)| *why),
        Some(Refused::Replaced)
    );

    // "I type a reply, and Casimir's line arrives before I send it. Sending it doesn't read
    // Casimir's line."
    let began_at = it.evening.unread().map(|line| line.number);
    it.until(|evening| evening.unread().is_some());
    it.does(|evening| evening.say("Take your time.", began_at))
        .unwrap();
    let line = it.evening.unread().expect("it is still there").clone();
    assert_eq!(
        (line.by, &line.words[..]),
        (CASIMIR, "I was only resting my eyes.")
    );
    // Issue #118: a line that waits is read before I act.
    it.does(|evening| evening.read(line.number));

    // "I fold and open Help. Help explains my cards, claims no share of the pot, and is the same
    // whatever the others hold. The others' next event waits until I close it." It is made from my
    // own view, which has nobody else's cards.
    acts(&mut it, Action::Fold);
    let help = Help::of(it.evening.view());
    let own = ["3\u{2660}", "7\u{2665}"].map(|card| card.parse().expect("a card"));
    assert_eq!(help.private_cards.as_ref().map(|it| it.cards), Some(own));
    assert!(help.shown.is_empty() && help.awarded.is_empty());
    assert_eq!(help.standing, Standing::Folded);
    let at = it.evening.view().moment;
    it.does(|evening| evening.hold(true));
    it.later(60.0);
    assert_eq!(it.evening.view().moment, at);
    it.does(|evening| evening.hold(false));

    // "Lucian loses his whole stack at a showdown. The winner, amount and hand [...]. The comparison
    // ends at the first card that decides. [...] The column for this hand adds up to zero."
    it.until(|evening| evening.between_hands());
    let view = it.evening.view();
    let pot = &view.settlement.as_ref().expect("it is settled").pots[0];
    let why = "both have 7 7 K J, then Casimir\u{2019}s ten beats Lucian\u{2019}s eight.";
    assert!(poker_words::awarded(view, pot).contains(why));
    let standings = it.evening.standings();
    let this_hand = SEATS.map(|seat| standings[&seat].this_hand);
    assert_eq!(this_hand, [-2, -200, -8, 210].map(Some));

    // "I press \"Deal\" while Lucian decides about buying in again. The hand waits for him by name. He
    // goes home with 0. The next hand has three members, his place is empty, and the button and
    // blinds stand where the button movement case puts them."
    let waits = |it: &Playing| it.evening.standings()[&LUCIAN].doing;
    assert_eq!(waits(&it), Doing::AtZero(Some(State::Thinking)));
    assert!(it.does(|evening| evening.deal(1, Seed::recorded(62))));
    assert!(it.evening.deal_waits() && it.evening.view().moment.hand == 1);
    it.until(|evening| evening.view().big_blind.is_some() && evening.view().moment.hand == 2);
    let view = it.evening.view();
    assert_eq!(
        view.members.keys().copied().collect::<Vec<_>>(),
        [JON, HEDVIG, CASIMIR]
    );
    let positions = (view.button, view.small_blind, view.big_blind);
    assert_eq!(positions, (JON, None, Some(HEDVIG)));
    assert_eq!(waits(&it), Doing::Left { after_hand: 1 });

    // "I have less than 200 and top up. I have exactly 200. My cost grew by what I added, and
    // \"tonight\" didn't change."
    it.until(|evening| evening.waits_for() == WaitsFor::YourDecision);
    acts(&mut it, Action::Call);
    it.until(|evening| evening.waits_for() == WaitsFor::YourDecision);
    acts(&mut it, Action::Fold);
    it.until(|evening| evening.between_hands());
    let mine = |it: &Playing| {
        let standing = &it.evening.standings()[&JON];
        (
            standing.chips,
            standing.account.total_buy_ins(),
            standing.tonight(),
        )
    };
    assert_eq!(mine(&it), (196, 200, -4));
    let topped_up = it.does(|evening| evening.choose(2, BetweenHands::TopUp));
    assert_eq!((topped_up, mine(&it)), (Ok(4), (200, 204, -4)));

    // "Casimir leaves. Hedvig and I exchange the blinds each hand, and the button acts first before
    // the flop."
    for (hand, button, other) in [(3, HEDVIG, JON), (4, JON, HEDVIG)] {
        it.until(|evening| {
            evening.waits_for() == WaitsFor::Deal && evening.looks_for_words().is_none()
        });
        assert!(it.does(|evening| evening.deal(hand - 1, Seed::recorded(60 + u64::from(hand)))));
        it.until(|evening| evening.view().big_blind.is_some());
        let view = it.evening.view();
        assert_eq!(
            view.members.keys().copied().collect::<Vec<_>>(),
            [JON, HEDVIG]
        );
        let positions = (view.button, view.small_blind, view.big_blind);
        assert_eq!(positions, (button, Some(button), Some(other)));
        assert_eq!(view.decision.map(|it| it.seat), Some(button));
    }

    // "Hedvig is at zero and goes home. The evening ends. The four nets add up to zero."
    acts(&mut it, Action::Raise { to: 201 });
    it.until(|evening| evening.ending().is_some());
    let ending = it.evening.ending().expect("it is over");
    let nets = SEATS.map(|seat| ending.accounts[&seat].net());
    assert_eq!(nets, [190, -200, -200, 210].map(Some));
    assert_eq!(ending.left, [(LUCIAN, 1), (HEDVIG, 4), (CASIMIR, 2)].into());

    the_record_is_whole(&it.to_read());
}

fn acts(it: &mut Playing, action: Action) {
    let decision = it.evening.view().decision.expect("my decision").moment;
    it.does(|evening| evening.submit(decision, action))
        .expect("a legal action");
}

/// "The record to read holds no card that the table didn't see", and tells the evening as it was.
fn the_record_is_whole(to_read: &str) {
    let hands: Vec<&str> = to_read.split("\nHAND ").collect();
    let seen = [
        "",
        "J\u{2666} K\u{2666} 7\u{2663} 7\u{2660} 8\u{2665} 2\u{2665} 6\u{2666} 3\u{2666} T\u{2660}",
        "7\u{2665} 2\u{2665} 4\u{2660}",
        "",
        "Q\u{2660} T\u{2665} 2\u{2666} 4\u{2663} Q\u{2666} K\u{2666} 9\u{2660} 8\u{2663} 9\u{2666}",
    ];
    assert_eq!(hands.len(), seen.len());
    let ranks = [
        "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "jack",
    ];
    let ranks = ranks
        .into_iter()
        .chain(["queen", "king", "ace"])
        .zip("23456789TJQKA".chars());
    let ranks: Vec<_> = ranks.collect();
    let suits = [
        ("clubs", '\u{2663}'),
        ("diamonds", '\u{2666}'),
        ("hearts", '\u{2665}'),
        ("spades", '\u{2660}'),
    ];
    for (hand, seen) in hands.iter().zip(seen) {
        for (rank, r) in &ranks {
            for (suit, s) in suits {
                let there = hand.contains(&format!("{rank} of {suit}"));
                let saw = seen.contains(&format!("{r}{s}"));
                assert_eq!(there, saw, "the {rank} of {suit} in {hand}");
            }
        }
        assert!(!suits.iter().any(|(_, sign)| hand.contains(*sign)));
    }

    // Without the times.
    let lines: Vec<&str> = to_read
        .lines()
        .map(|line| line.get(10..).unwrap_or(line))
        .collect();
    let in_order = [
        "Casimir takes their seat (after 3.0 s).",
        "Lucian raises to 8, adding 6 (after 3.0 s).",
        "Lucian, sly, to Hedvig: \u{201c}Hedvig, shall we wake the table up?\u{201d}",
        "Hedvig calls 6 (after 3.0 s).",
        "Hedvig, bored, to Lucian: \u{201c}I have been awake since noon.\u{201d}",
        "Casimir dozes off: their session has ended.",
        "You wake Casimir. Their own session is to go on.",
        "Casimir can\u{2019}t be woken. Their client did not start. Try again.",
        "You wake Casimir. A fresh session is to take the place of theirs.",
        "Casimir comes back to their seat, in a fresh session (after 3.0 s).",
        "Casimir calls 6 (after 3.0 s).",
        "Casimir, flustered, to everybody: \u{201c}I was only resting my eyes.\u{201d}",
        "You, to everybody: \u{201c}Take your time.\u{201d}",
        "You fold.",
        "Lucian bets 192, all-in (after 3.0 s).",
        "The pot, 410, goes to Casimir, with a pair of sevens.",
        "You end with 198, Lucian with 0, Hedvig with 192 and Casimir with 410.",
        "Lucian goes home with nothing (after 3.0 s).",
        "You top up with 4, which makes 200.",
        "Casimir goes home with 410.",
        "You raise to 201, adding 200, all-in.",
        "The pot, 386, goes to you, with a pair of queens.",
        "Hedvig goes home with nothing (after 3.0 s).",
    ];
    let mut rest = lines.iter();
    for line in in_order {
        assert!(
            rest.any(|it| *it == line),
            "{line:?} is not there in its place: {to_read}"
        );
    }
    let totals = "\
Jon: bought in 204, took away 394, net +190.
Lucian: bought in 200, took away 0, net \u{2212}200. They left after hand 1.
Hedvig: bought in 200, took away 0, net \u{2212}200. They left after hand 4.
Casimir: bought in 200, took away 410, net +210. They left after hand 2.
All together: bought in 804, took away 804, net 0.
";
    let totals = totals.replacen("Jon", "You", 1);
    assert!(to_read.ends_with(&totals), "{to_read}");
}
