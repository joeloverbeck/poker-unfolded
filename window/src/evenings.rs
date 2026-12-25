//! Evenings of shuffled hands in the window's own app, laid out and never drawn.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::input::ButtonState;
use poker_unfolded::{
    Action, Card, Choice, Evening, Event, Seat, Seed, StagedDeal, StagedTable, View,
};
use running_evening::{Question, Reply, RunningEvening};

use crate::answers::{Answers, Sends, calls, reply};
use crate::play::{Afterwards, Label, Press, Underway};
use crate::played::Played;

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
        seeds: Box::new(move || Some(Seed::recorded(numbers.next().expect("a number")))),
        label: Label {
            pill: "Test evening",
            line: "the members answer as a test tells them",
        },
    }
}

/// Folds, calls, bets, raises and goes all-in, whatever the cards are. What it does follows from
/// the moment alone, so everybody plays through every kind of hand.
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
    at_the_table(table, deal, sends)
}

/// Two cards for each member from the owner on, and the board.
fn cards(each: [&str; 4], board: &str) -> StagedDeal {
    let card = |card: &str| card.parse().expect("a card");
    let two = |cards: &str| {
        let (first, second) = cards.split_once(' ').expect("two cards");
        [card(first), card(second)]
    };
    let board: Vec<Card> = board.split_whitespace().map(card).collect();
    StagedDeal {
        private_cards: [Seat::A, Seat::B, Seat::C, Seat::D]
            .into_iter()
            .zip(each.map(two))
            .collect(),
        board: board.try_into().expect("five cards"),
    }
}

fn at_the_table(table: StagedTable, deal: StagedDeal, sends: Sends) -> Played {
    let evening = Evening::staged(table, deal).expect("a legal deal");
    let mut underway = shuffled(0, sends);
    underway.evening = RunningEvening::start(evening, Seat::A);
    Played::evening(underway)
}

fn slowly(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    vec![(4 * SECOND, reply(question, calls))]
}

fn all_in(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    vec![(SECOND, reply(question, most))]
}

/// Raises everything, or calls where that is closed.
fn most(view: &View) -> Action {
    match view.choices.as_ref().expect("a decision").raise {
        Choice::Offered(sizes) => Action::Raise {
            to: sizes.most.total,
        },
        Choice::Closed(_) => Action::Call,
    }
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

impl Played {
    /// Plays on until the owner can go on after the hand.
    fn play_to_the_end(&mut self, plays: impl Fn(&View) -> Action) {
        while self.table().afterwards().is_none() {
            match self.table().choices() {
                Some(_) => self.act(plays(self.table().view())),
                None => self.until_due(),
            }
        }
    }

    /// Lets the evening go on by itself until this kind of event is the last.
    fn watch_for(&mut self, event: impl Fn(&Event) -> bool) {
        while !self.table().view().history.last().is_some_and(&event) {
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
    hand.turn_the_wheel("so far", -1.0);
    let read = hand.scrolled("so far");
    let before = hand.position();
    while hand.table().choices().is_none() {
        hand.until_due();
        assert_eq!(hand.scrolled("so far"), read, "where they were reading");
        assert_eq!(hand.typed_in("reply"), "Bold of m");
        assert_eq!(hand.has_the_keyboard(), Some("reply"));
    }
    assert!(hand.position() > before + 3, "three calls and a flop");
    assert_eq!(hand.table().amount, "2", "the least bet of a new decision");
}

/// Issue #86: "While Help is open, while the owner looks back and while the table is paused, an
/// arriving answer is neither lost nor shown, and nobody after it is asked. What came meanwhile
/// then appears one event after another."
fn nothing_comes_between(away: Press, back: Press) {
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
        assert_eq!(hand.position(), 2);
        assert_eq!(hand.words(), words);
    }
    hand.clicks(back, 1);
    assert_eq!(hand.position(), 3, "the call of C");
    // D is asked only now that the owner can see that call.
    hand.later(3 * SECOND);
    assert_eq!(hand.position(), 3);
    hand.later(SECOND);
    assert_eq!(hand.position(), 4, "the call of D");
}

#[test]
fn nothing_comes_while_the_table_is_paused() {
    nothing_comes_between(Press::Pause, Press::Resume);
}

#[test]
fn nothing_comes_while_help_is_open() {
    nothing_comes_between(Press::OpenHelp, Press::CloseHelp);
}

#[test]
fn nothing_comes_while_the_owner_looks_back() {
    nothing_comes_between(Press::Earlier, Press::BackToNow);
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
    hand.play_to_the_end(calls);
    assert!(hand.says("The hand is over. Deal the next one or leave, at the top right."));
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

/// The hand ends by itself, under the pointer of an owner who is just about to say that they stay
/// after all. Spec #85: "A press made for the last question, the last hand or a sheet that has
/// just closed does nothing." So "Leave" is there two seconds after the end, and is another button.
#[test]
fn a_press_to_stay_does_not_leave() {
    // How long after the end of the hand the button of the mouse goes down and comes up again.
    let presses = [(-1, 0), (-1, 3), (0, 0), (0, 1), (1, 1), (1, 3)];
    let left = presses.into_iter().filter(|&(down, up)| {
        let hand = pressed(down, up);
        assert!(
            hand.table().leaving,
            "{down} s, {up} s: it takes nothing back"
        );
        hand.table().left
    });
    assert_eq!(left.collect::<Vec<_>>(), []);

    assert!(!pressed(-1, -1).table().leaving, "in time, it does");
    assert!(pressed(2, 2).table().left, "\"Leave\" leaves");
}

/// The owner has folded and said that they leave after this hand, and the pointer stays there. The
/// button of the mouse goes down and up so many seconds after the hand has ended.
fn pressed(down: i32, up: i32) -> Played {
    let mut hand = known(slowly);
    hand.watch();
    hand.act(Action::Fold);
    hand.clicks(Press::LeaveAfter { hand: 1 }, 1);
    assert!(hand.table().leaving && hand.says("Leaving after this hand"));
    // The cards are shown two seconds before the pot is awarded.
    hand.watch_for(|event| matches!(event, Event::Showdown { .. }));
    let mut now = -2;
    for (at, state) in [(down, ButtonState::Pressed), (up, ButtonState::Released)] {
        for _ in now..at {
            hand.later(SECOND);
        }
        now = at;
        hand.button(state);
        hand.next();
    }
    hand
}

/// Where the owner has bought in, the next hand can be dealt. The second click of two finds
/// nothing.
#[test]
fn a_double_click_on_buying_in_deals_nothing() {
    let deal = cards(["5♣ 4♦", "A♥ 3♥", "J♣ 9♣", "T♣ 8♦"], "K♠ K♦ 6♠ 6♥ 2♣");
    let mut hand = dealt(deal, all_in);
    hand.play_to_the_end(most);
    assert!(hand.says("You have no chips left. Buy in again or leave, at the top right."));
    hand.clicks(Press::BuyIn { after: 1 }, 1);
    // One after the other, as two clicks reach the window.
    for state in [ButtonState::Pressed, ButtonState::Released] {
        hand.button(state);
        hand.next();
    }
    assert_eq!(hand.table().live_view().moment.hand, 1);
    assert_eq!(hand.table().live_view().members[&Seat::A].stack, 200);
    assert!(hand.says("You buy 200."));
    hand.later(SECOND);
    hand.clicks(Press::Deal { after: 1 }, 1);
    assert_eq!(hand.table().live_view().moment.hand, 2);
}

/// Spec #85, story 57: "each pot's eligible members, the first card that decided it or the exact
/// tie". The worked stacks, all-in before the flop, make three pots. Each is awarded by itself,
/// and why it went where it did stays below the one before.
#[test]
fn every_pot_stays_to_be_read() {
    let mut hand = at_the_table(staged_hand::table(), staged_hand::cards(), all_in);
    let pots = ["Side pot 2, 200:", "Side pot 1, 204:", "The main pot, 128:"];
    let mut to_read = Vec::new();
    let mut read = None;
    while hand.table().afterwards().is_none() {
        let there = pots.map(|pot| hand.says(pot));
        to_read.push(there);
        if there == [true, true, false] && read.is_none() {
            hand.turn_the_wheel("settled", 1.0);
            read = Some(hand.scrolled("settled"));
        }
        match hand.table().choices() {
            Some(_) => hand.act(most(hand.table().view())),
            None => hand.until_due(),
        }
    }
    to_read.dedup();
    let one_more = [0, 1, 2, 3].map(|count| [0, 1, 2].map(|pot| pot < count));
    assert_eq!(to_read, one_more);
    let place = hand.scrolled("settled");
    assert!(place > 0.0 && read == Some(place), "{read:?}, then {place}");
}

// ---- How a hand ends ----

/// Issue #86: "The winning cards are edged in gold". Gold are the five that won, here Bram's
/// third six with both sixes, the ace and the king of the board.
#[test]
fn the_five_cards_that_won_are_gold() {
    let mut hand = known(slowly);
    hand.play_to_the_end(calls);
    let five = ["board 1", "board 3", "board 4", "board 5", "Bram 1"];
    assert_eq!(hand.gold(), five);
}

/// Author-derived: two straights to the ten share the pot. The owner has a nine of their own,
/// and Calla needs the one on the board. House rules: no suit outranks another, so the pot is
/// split.
#[test]
fn the_cards_of_everyone_who_shares_a_pot_are_gold() {
    let deal = cards(["T♣ 9♦", "A♥ 3♥", "T♦ 2♣", "Q♣ 4♦"], "6♠ 7♥ 8♣ 9♠ K♦");
    let mut hand = dealt(deal, slowly);
    hand.play_to_the_end(calls);
    assert!(hand.says("You and Calla split 8 with a straight"));
    let gold = [
        "board 1", "board 2", "board 3", "board 4", "yours 1", "yours 2", "Calla 1",
    ];
    assert_eq!(hand.gold(), gold);
    assert!(hand.says("yours: 2 this hand"), "beside the chips you won");
}

/// Everybody folds to the owner's bet on the flop. No card has won anything, on the board or
/// off it.
#[test]
fn a_win_by_folds_leaves_no_card_gold() {
    let folds = |question: &Question, _: u32| {
        let plays = |view: &View| match view.board.is_empty() {
            true => calls(view),
            false
                if view.history.iter().any(|it| {
                    matches!(
                        it,
                        Event::Acted {
                            action: Action::Bet { .. },
                            ..
                        }
                    )
                }) =>
            {
                Action::Fold
            }
            false => Action::Check,
        };
        vec![(SECOND, reply(question, plays))]
    };
    let mut hand = known(folds);
    hand.play_to_the_end(|view| match view.board.is_empty() {
        true => Action::Call,
        false => Action::Bet { to: 20 },
    });
    assert!(hand.says("You win 8: everyone else folded"));
    assert_eq!(hand.gold(), Vec::<&str>::new());
}

/// Nothing has to be pressed to see how the hand goes on without the owner.
#[test]
fn whoever_has_no_more_choices_is_told_that_play_goes_on() {
    for (action, done) in [
        (Action::Fold, "You have folded."),
        (Action::Raise { to: 200 }, "All your chips are in."),
    ] {
        let mut hand = known(slowly);
        hand.watch();
        hand.act(action);
        let goes_on = hand
            .words()
            .into_iter()
            .any(|line| line.contains(done) && line.ends_with("Play goes on by itself."));
        assert!(goes_on, "{action:?}: {:?}", hand.words());
        assert!(!hand.says("Continue"), "{action:?}");
    }
}

/// The computer gives no seed. The hand stays as it is, and the owner is told and can try again.
#[test]
fn a_hand_that_cannot_be_shuffled_is_not_dealt() {
    let mut underway = shuffled(0, slowly);
    let mut tries = 0;
    underway.seeds = Box::new(move || {
        tries += 1;
        (tries > 1).then(|| Seed::recorded(7))
    });
    let mut hand = Played::evening(underway);
    hand.play_to_the_end(|_| Action::Fold);
    hand.clicks(Press::Deal { after: 1 }, 1);
    assert_eq!(hand.table().live_view().moment.hand, 1);
    assert!(hand.says("Not dealt.") && hand.says("Try again."));
    assert_eq!(hand.unreadable(), Vec::<String>::new());
    hand.clicks(Press::Deal { after: 1 }, 1);
    assert_eq!(hand.table().live_view().moment.hand, 2);
    assert!(!hand.says("Not dealt."));
}

/// Four hands of kings and sixes, which only the fifth card tells apart. Why the pot went where
/// it did is then longer than the action area. It scrolls there, and stays where the owner has
/// scrolled it while a member buys in again.
#[test]
fn a_long_explanation_scrolls_and_keeps_its_place() {
    let deal = cards(["5♣ 4♦", "A♥ 3♥", "J♣ 9♣", "T♣ 8♦"], "K♠ K♦ 6♠ 6♥ 2♣");
    let mut hand = dealt(deal, all_in);
    hand.watch();
    hand.act(Action::Call);
    while !hand.says("Bram wins 800 with two pair") {
        assert!(!hand.on_show("settled scrollbar"));
        hand.until_due();
    }
    assert!(hand.on_show("settled scrollbar"));
    assert_eq!(hand.scrolled("settled"), 0.0, "it begins at its top");
    hand.turn_the_wheel("settled", 1.0);
    let read = hand.scrolled("settled");
    assert!(read > 0.0);
    assert!(hand.says("Calla has no chips left") && hand.says("Thinking"));
    while !hand.says("Calla buys 200.") {
        hand.until_due();
    }
    hand.next();
    assert_eq!(hand.scrolled("settled"), read);
}
