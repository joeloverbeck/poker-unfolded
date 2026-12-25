//! Evenings of shuffled hands in the window's own app, laid out and never drawn.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::prelude::*;
use bevy::ui::{CalculatedClip, UiGlobalTransform};
use poker_unfolded::{Action, Choice, Evening, Event, Seat, Seed, StagedDeal, StagedTable, View};
use running_evening::{Question, Reply, RunningEvening};

use crate::answers::{Answers, Sends, calls, reply};
use crate::paint::STILL;
use crate::play::{Afterwards, Label, Press, Table, Underway};
use crate::played::Played;
use crate::scrolling::Which;

const SECOND: Duration = Duration::from_secs(1);

/// An evening of hands that are shuffled from this number and those after it.
fn shuffled(number: u64, sends: Sends) -> Underway {
    let names = ["You", "Bram", "Calla", "Dorn"].map(str::to_owned);
    let seeds = (Seed::recorded(number), Seed::recorded(1000 * number));
    let evening = Evening::live(names, Seat::A, seeds.0, seeds.1);
    let mut numbers = 1000 * number + 1..;
    Underway {
        evening: RunningEvening::start(evening, Seat::A),
        seats: Box::new(Answers::of(sends)),
        seeds: Box::new(move || Ok(Seed::recorded(numbers.next().expect("a number")))),
        label: Label {
            pill: "Test evening",
            line: "the members answer as a test tells them",
        },
    }
}

/// Folds, calls, bets, raises and goes all-in, whatever the cards are. What it does follows from the
/// moment alone, so everybody plays through every kind of hand.
fn anything(view: &View) -> Action {
    let choices = view.choices.as_ref().expect("a decision");
    let free = matches!(choices.check, Choice::Offered(_));
    let wager = match (&choices.bet, &choices.raise) {
        (Choice::Offered(sizes), _) => Some((*sizes, false)),
        (_, Choice::Offered(sizes)) => Some((*sizes, true)),
        _ => None,
    };
    let to = |to, raises| match raises {
        true => Action::Raise { to },
        false => Action::Bet { to },
    };
    let moment = view.moment;
    match ((moment.position * 5 + moment.hand as usize * 7) % 13, wager) {
        (0 | 6, _) if !free => Action::Fold,
        (2 | 7, Some((sizes, raises))) => to(sizes.least.total, raises),
        (9, Some((sizes, raises))) => to(sizes.most.total, raises),
        _ if free => Action::Check,
        _ => Action::Call,
    }
}

fn plays_anything(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    vec![(SECOND, reply(question, anything))]
}

/// Words on show, and what they lie in or on.
struct Line {
    words: String,
    area: Rect,
    /// The box that they are written in, such as a button or a card.
    inside: Option<Rect>,
}

impl Played {
    /// Every line of words on show that does not scroll, and every box that words are written in.
    fn written(&mut self) -> (Vec<Line>, Vec<Rect>) {
        type Laid<'a> = (
            &'a ComputedNode,
            &'a UiGlobalTransform,
            &'a InheritedVisibility,
        );
        let world = self.app.world_mut();
        let mut texts =
            world.query::<(&Text, &TextFont, Laid, Option<&CalculatedClip>, &ChildOf)>();
        let mut boxes = world.query::<(Laid, &BackgroundColor)>();
        let area = |(node, place, _): Laid| {
            let scale = node.inverse_scale_factor();
            Rect::from_center_size(place.translation * scale, node.size() * scale)
        };
        let whole = Rect::from_corners(Vec2::ZERO, STILL);
        let mut lines = Vec::new();
        for (text, font, laid, clip, parent) in texts.iter(world) {
            let (node, _, seen) = laid;
            // Only the panels that scroll cut anything smaller than the table.
            let cut = clip.is_some_and(|clip| !clip.contains_point(whole.center()));
            if !seen.get() || node.size() == Vec2::ZERO || cut {
                continue;
            }
            let inside = boxes.get(world, parent.0).ok();
            let inside = inside.filter(|(_, colour)| colour.0.alpha() > 0.5);
            // The letters leave some of a line's height empty, above and below.
            let mut letters = area(laid);
            let empty = match font.font_size {
                FontSize::Px(size) => 0.18 * size,
                _ => 0.0,
            };
            letters.min.y += empty;
            letters.max.y -= empty;
            lines.push(Line {
                words: text.0.clone(),
                area: letters,
                inside: inside.map(|(laid, _)| area(laid)),
            });
        }
        let boxes = lines.iter().filter_map(|line| line.inside).collect();
        (lines, boxes)
    }

    /// What cannot be read: a line of words that is not whole inside the window and inside its box, or
    /// that runs into another line or another box.
    fn unreadable(&mut self) -> Vec<String> {
        let (lines, boxes) = self.written();
        assert!(lines.len() > 10, "the table is laid out");
        let window = Rect::from_corners(Vec2::ZERO, STILL);
        let holds = |outer: Rect, inner: Rect| {
            let outer = outer.inflate(1.0);
            outer.contains(inner.min) && outer.contains(inner.max)
        };
        let meet = |one: Rect, other: Rect| !one.intersect(other).inflate(-0.5).is_empty();
        let mut problems = Vec::new();
        for (
            index,
            Line {
                words,
                area,
                inside,
            },
        ) in lines.iter().enumerate()
        {
            if !holds(inside.unwrap_or(window), *area) {
                problems.push(format!("{words:?} leaves {inside:?}: {area:?}"));
            }
            for other in lines[index + 1..].iter().filter(|it| meet(*area, it.area)) {
                let (there, it) = (other.area, &other.words);
                problems.push(format!("{words:?} {area:?} meets {it:?} {there:?}"));
            }
            for it in boxes
                .iter()
                .filter(|it| !holds(**it, *area) && meet(*area, **it))
            {
                problems.push(format!("{words:?} {area:?} runs into a box at {it:?}"));
            }
        }
        problems
    }
}

/// Issue #86: "Everything that the staged hand shows and explains holds for shuffled hands", with
/// "split pots, side pots and short stacks".
#[test]
fn every_moment_of_shuffled_hands_can_be_read() {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    let mut problems = BTreeMap::new();
    for number in 0..6 {
        let mut hand = Played::evening(shuffled(number, plays_anything));
        while hand.table().view().moment.hand < 9 {
            for problem in hand.unreadable() {
                let at = hand.table().view().moment;
                problems.entry(problem).or_insert((number, at));
            }
            *seen.entry("moments").or_default() += 1;
            if let Some(Event::PotAwarded(pot)) = hand.table().view().history.last() {
                *seen.entry("pots").or_default() += 1;
                *seen.entry("split pots").or_default() += usize::from(pot.awards.len() > 1);
            }
            let table = hand.table();
            match (table.choices(), table.afterwards()) {
                (Some(_), _) if table.looking_back().is_none() => {
                    let action = anything(table.view());
                    hand.act(action);
                }
                (_, Some(Afterwards::Deal { after })) => hand.clicks(Press::Deal { after }, 1),
                (_, Some(Afterwards::BuyIn { after, .. })) => {
                    *seen.entry("buying in").or_default() += 1;
                    hand.clicks(Press::BuyIn { after }, 1);
                }
                _ => hand.until_due(),
            }
        }
    }
    println!("{seen:?}");
    for what in ["buying in", "split pots"] {
        assert!(seen.get(what).is_some_and(|times| *times > 0), "no {what}");
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

// ---- What an evening does ----

/// The worked cards and stacks of 200. D has the button, so C decides first, and the owner third.
fn known(sends: Sends) -> Played {
    dealt(staged_hand::cards(), sends)
}

fn dealt(deal: StagedDeal, sends: Sends) -> Played {
    let names = ["You", "Bram", "Calla", "Dorn"].map(str::to_owned);
    let table = StagedTable::for_a_new_evening(names, Seat::A, Seat::D);
    let evening = Evening::staged(table, deal).expect("a legal deal");
    let mut underway = shuffled(0, sends);
    underway.evening = RunningEvening::start(evening, Seat::A);
    Played::evening(underway)
}

fn slowly(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    vec![(4 * SECOND, reply(question, calls))]
}

fn never(_: &Question, _: u32) -> Vec<(Duration, Reply)> {
    Vec::new()
}

impl Played {
    fn position(&self) -> usize {
        self.table().live_view().moment.position
    }

    fn says(&mut self, words: &str) -> bool {
        self.words().iter().any(|line| line.contains(words))
    }

    /// Lets the evening go on by itself to the owner's next decision or the end of the hand.
    fn watch(&mut self) {
        while self.table().choices().is_none() && self.table().afterwards().is_none() {
            self.until_due();
        }
    }
}

/// Issue #86: "No press is needed between the owner's decisions."
#[test]
fn an_evening_goes_on_while_the_owner_watches() {
    let mut hand = known(slowly);
    assert!(!hand.on_show("continue"));
    let mut shown = Vec::new();
    while hand.table().choices().is_none() {
        assert!(hand.says("Play goes on by itself."));
        hand.until_due();
        shown.push(hand.position());
    }
    // Two blinds, the call of C and that of D, each after a time of its own.
    shown.dedup();
    assert_eq!(shown.last(), Some(&4));
    assert!(hand.says("Your decision"));
    let before = hand.position();
    hand.later(3600 * SECOND);
    assert_eq!(hand.position(), before, "nobody hurries the owner");
}

/// Issue #86: "An event changes no scroll place, no open Help page and no typed text. The amount
/// field starts afresh only at a new decision of the owner's."
#[test]
fn an_event_takes_nothing_from_the_owner() {
    let mut hand = known(slowly);
    hand.watch();
    hand.act(Action::Raise { to: 10 });
    assert!(hand.table().choices().is_none());
    hand.fill("reply", "Bold of m");
    hand.next();
    let mut table = hand.app.world_mut().resource_mut::<Table>();
    *table.reading.place_mut(Which::Settled) = 0.0;
    table.reading.history = 33.0;
    let before = hand.position();
    while hand.table().choices().is_none() {
        hand.until_due();
        assert_eq!(
            hand.table().reading.history,
            33.0,
            "where they were reading"
        );
        assert_eq!(hand.typed_in("reply"), "Bold of m");
        assert_eq!(hand.has_the_keyboard(), Some("reply"));
    }
    assert!(hand.position() > before + 3, "three calls and a flop");
    assert_eq!(hand.table().amount, "2", "the least bet of a new decision");
}

/// Issue #86: "While Help is open, while the owner looks back and while the table is paused, an
/// arriving answer is neither lost nor shown, and nobody after it is asked. What came meanwhile then
/// appears one event after another."
#[test]
fn nothing_comes_while_the_table_is_out_of_reach() {
    let ways = [
        (Press::Pause, Press::Resume),
        (Press::OpenHelp, Press::CloseHelp),
        (Press::Earlier, Press::BackToNow),
    ];
    for (away, back) in ways {
        let mut hand = known(slowly);
        while hand.position() < 2 {
            hand.until_due();
        }
        // C has been asked, and answers in four seconds.
        hand.later(SECOND);
        hand.clicks(away, 1);
        let words = hand.words();
        for _ in 0..20 {
            hand.later(SECOND);
            assert_eq!(hand.position(), 2, "{away:?}");
            assert_eq!(hand.words(), words, "{away:?}");
        }
        hand.clicks(back, 1);
        assert_eq!(hand.position(), 3, "{back:?}: the call of C");
        // D is asked only now that the owner can see that call.
        hand.later(3 * SECOND);
        assert_eq!(hand.position(), 3, "{back:?}");
        hand.later(SECOND);
        assert_eq!(hand.position(), 4, "{back:?}: the call of D");
    }
}

/// Issue #86: "After two minutes without an answer [...] they are seen to have dozed off, play is
/// held, and nobody acts for them."
#[test]
fn a_silent_member_is_seen_to_doze_off() {
    let mut hand = known(never);
    while hand.position() < 2 {
        hand.until_due();
    }
    // Calla is asked as soon as the owner has seen the big blind.
    hand.later(119 * SECOND);
    assert!(hand.says("Deciding") && !hand.says("Dozed off"));
    hand.later(SECOND);
    assert!(hand.says("Dozed off") && !hand.says("Deciding"));
    assert!(hand.says("Calla has dozed off."));
    assert!(hand.says("Play waits for Calla") && !hand.says("by itself"));
    assert_eq!(hand.unreadable(), Vec::<String>::new());
    hand.later(3600 * SECOND);
    assert_eq!(hand.position(), 2);
    assert_eq!(hand.table().due(), None, "the window sleeps");
}

/// A hand is dealt once, however often the button is pressed, and it starts with an empty history.
#[test]
fn the_next_hand_is_dealt_once() {
    let mut hand = known(slowly);
    while hand.table().afterwards().is_none() {
        hand.watch();
        if hand.table().choices().is_some() {
            hand.act(calls(hand.table().view()));
        }
    }
    assert!(hand.says("Bram wins 8 with three of a kind"));
    assert!(hand.says("Bram\u{2019}s three of a kind"));
    let deal = Press::Deal { after: 1 };
    assert_eq!(
        hand.table().afterwards(),
        Some(Afterwards::Deal { after: 1 })
    );
    hand.clicks(deal, 2);
    let view = hand.table().live_view();
    assert_eq!((view.moment.hand, view.moment.position), (2, 0));
    assert_eq!(view.button, Seat::A, "it moved on from D");
    assert!(!hand.says("Bram wins 8"));
}

/// Four hands of kings and sixes, which only the fifth card tells apart. Why the pot went where it did
/// is then longer than the action area. It scrolls there, and stays where the owner has scrolled it
/// while a member buys in again.
#[test]
fn a_long_explanation_scrolls_and_keeps_its_place() {
    let card = |card: &str| card.parse().expect("a card");
    let two = |cards: &str| {
        let (first, second) = cards.split_once(' ').expect("two cards");
        [card(first), card(second)]
    };
    let deal = StagedDeal {
        private_cards: [
            (Seat::A, two("5♣ 4♦")),
            (Seat::B, two("A♥ 3♥")),
            (Seat::C, two("J♣ 9♣")),
            (Seat::D, two("T♣ 8♦")),
        ]
        .into(),
        board: ["K♠", "K♦", "6♠", "6♥", "2♣"].map(card),
    };
    let all_in = |question: &Question, _: u32| {
        let most = |view: &View| match view.choices.as_ref().expect("a decision").raise {
            Choice::Offered(sizes) => Action::Raise {
                to: sizes.most.total,
            },
            Choice::Closed(_) => Action::Call,
        };
        vec![(SECOND, reply(question, most))]
    };
    let mut hand = dealt(deal, all_in);
    hand.watch();
    hand.act(Action::Call);
    // As an earlier pot could have left it.
    let mut table = hand.app.world_mut().resource_mut::<Table>();
    *table.reading.place_mut(Which::Settled) = 34.0;
    while !hand.says("Bram wins 800 with two pair") {
        assert!(!hand.on_show("settled scrollbar"));
        hand.until_due();
    }
    assert!(hand.on_show("settled scrollbar"));
    let reading = hand.table().reading;
    assert_eq!(reading.place(Which::Settled), 0.0, "it begins at its top");
    let mut table = hand.app.world_mut().resource_mut::<Table>();
    *table.reading.place_mut(Which::Settled) = 34.0;
    while !hand.says("Calla buys 200.") {
        hand.until_due();
    }
    hand.next();
    let world = hand.app.world_mut();
    let mut columns = world.query::<(&ScrollPosition, &crate::scrolling::Column)>();
    let place = columns
        .iter(world)
        .find(|(_, column)| column.which == Which::Settled);
    assert_eq!(place.expect("the explanation").0.y, 34.0);
}
