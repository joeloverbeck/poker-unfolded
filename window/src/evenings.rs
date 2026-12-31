//! Evenings of shuffled hands in the window's own app, laid out and never drawn. What happens
//! before the first hand is in `in_the_hall`, how the members hang there in `the_wall`, whom the owner
//! asks to come in `another_member`, what happens between the hands in `at_the_sheet`, what is said in
//! `talking`, what Help shows in `in_help`, which pictures of the members are on show in `faces`, who
//! dozes off and is woken in `waking`, the private record in `recording`, the field and "Say" in
//! `saying`, and several presses in one frame in `in_one_frame`.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::input::ButtonState;
use poker_unfolded::{
    Action, Card, Choice, Evening, Event, Moment, Seat, Seed, StagedDeal, StagedTable, View,
};
use running_evening::{Afterwards, Question, Reply, RunningEvening};

use crate::answers::{Answers, Means, Sends, calls, most, reply};
use crate::play::{Label, Press, Table, Underway};
use crate::played::Played;

mod another_member;
mod at_the_sheet;
mod at_the_table;
mod faces;
mod in_help;
mod in_one_frame;
mod in_the_hall;
mod painted;
mod recording;
mod saying;
mod so_far;
mod talking;
mod the_wall;
mod waking;

const SECOND: Duration = Duration::from_secs(1);

/// Widest-glyph, all-caps, and mixed-case 24-letter rival names for layout tests.
const WIDE_NAMES: [&str; 3] = [
    "WWWWWWWWWWWWWWWWWWWWWWWW",
    "BARTHOLOMEW FEATHERSTONE",
    "Wolframmwintersteinbrook",
];

/// An evening of hands that are shuffled from this number and those after it.
fn shuffled(number: u64, sends: Sends) -> Underway {
    who_mean(number, sends, |_| None)
}

fn names() -> [String; 4] {
    ["You", "Bram", "Calla", "Dorn"].map(str::to_owned)
}

fn who_mean(number: u64, sends: Sends, means: Means) -> Underway {
    let seeds = (Seed::recorded(number), Seed::recorded(1000 * number));
    let evening = Evening::live(names(), Seat::A, seeds.0, seeds.1);
    let mut numbers = 1000 * number + 1..;
    Underway {
        evening: RunningEvening::start(evening, Seat::A),
        seats: Box::new(Answers::of(sends, means)),
        seeds: Box::new(move || Some(Seed::recorded(numbers.next().expect("a number")))),
        label: Label {
            pill: "Test evening",
            line: "the members answer as a test tells them".into(),
        },
        portraits: BTreeMap::new(),
        record: None,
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

/// More moments than any of these evenings has, so that one that stands still fails.
const FOR_EVER: usize = 1000;

/// Tops up below 100 chips, and leaves from the sixth hand on, one member before another.
fn means_anything(view: &View) -> Option<Afterwards> {
    let leaves = view.moment.hand == 4 + 2 * view.seat as u32;
    let short = view.members[&view.seat].stack < 100;
    match (leaves, short) {
        (true, _) => Some(Afterwards::Leave),
        (false, true) => Some(Afterwards::TopUp),
        (false, false) => Some(Afterwards::Stay),
    }
}

/// Issue #86: "Everything that the staged hand shows and explains holds for shuffled hands", with
/// "split pots, side pots and short stacks". Issue #87: "After a departure the evening goes on
/// with three or two."
#[test]
fn every_moment_of_shuffled_hands_can_be_read() {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    let mut problems = BTreeMap::new();
    for number in 0..6 {
        let mut hand = Played::evening(who_mean(number, plays_anything, means_anything));
        let mut moments = 0;
        while hand.table().view().moment.hand < 9 && !hand.table().has_ended() {
            moments += 1;
            assert!(moments < FOR_EVER, "evening {number} never ends");
            for problem in hand.unreadable() {
                let at = hand.table().view().moment;
                problems.entry(problem).or_insert((number, at));
            }
            *seen.entry("moments").or_default() += 1;
            if let Some(Event::PotAwarded(pot)) = hand.table().view().history.last() {
                *seen.entry("pots").or_default() += 1;
                *seen.entry("split pots").or_default() += usize::from(pot.awards.len() > 1);
            }
            if hand.table().view().members.len() < 4 {
                *seen.entry("empty places").or_default() += 1;
            }
            *seen.entry(hand.plays_on()).or_default() += 1;
        }
    }
    println!("{seen:?}");
    for what in [
        "buying in",
        "topping up",
        "split pots",
        "empty places",
        "a deal that waits",
    ] {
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
    first_dealt(deal, Answers::of(sends, |_| None))
}

/// An evening whose first hand has these cards, with 200 for everyone and the button at D.
fn first_dealt(deal: StagedDeal, members: Answers) -> Played {
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    at_the_table(table, deal, members)
}

/// The same, with these three rival names at seats B, C and D.
fn first_dealt_with(rivals: [&str; 3], deal: StagedDeal, members: Answers) -> Played {
    let names = ["You", rivals[0], rivals[1], rivals[2]].map(str::to_owned);
    let table = StagedTable::for_a_new_evening(names, Seat::A, Seat::D);
    at_the_table(table, deal, members)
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

fn at_the_table(table: StagedTable, deal: StagedDeal, members: Answers) -> Played {
    Played::evening(underway(table, deal, members))
}

fn underway(table: StagedTable, deal: StagedDeal, members: Answers) -> Underway {
    let evening = Evening::staged(table, deal).expect("a legal deal");
    Underway {
        evening: RunningEvening::start(evening, Seat::A),
        seats: Box::new(members),
        ..shuffled(0, slowly)
    }
}

/// The worked cards and stacks, which make three pots when everybody goes all-in.
fn three_pots(members: Answers) -> Played {
    at_the_table(staged_hand::table(), staged_hand::cards(), members)
}

/// The worked cards at the owner's first decision, without a window. Three have called, and nobody has
/// said anything.
pub fn at_your_decision() -> (Table, Moment) {
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let members = Answers::of(slowly, |_| None);
    let mut table = Table::at(underway(table, staged_hand::cards(), members));
    while table.choices().is_none() {
        table.pass(table.due().expect("the others go on by themselves"));
    }
    let decision = table.view().decision.expect("the owner decides");
    (table, decision.moment)
}

fn slowly(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    vec![(4 * SECOND, reply(question, calls))]
}

fn all_in(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    vec![(SECOND, reply(question, most))]
}

fn never(_: &Question, _: u32) -> Vec<(Duration, Reply)> {
    Vec::new()
}

impl Played {
    /// Clicks the control that does this, and lets the time pass in which a second click would
    /// still count for what was there before.
    fn presses(&mut self, press: Press) {
        self.clicks(press, 1);
        self.later(crate::JUST_NOW);
    }

    /// Does what comes next for an owner who keeps 200 chips and plays on, and says what it was.
    fn plays_on(&mut self) -> &'static str {
        if self.table().choices().is_some() {
            self.act(anything(self.table().view()));
            return "decisions";
        }
        let after = self.table().live_view().moment.hand;
        if !self.table().at_the_sheet() {
            match self.table().hand_is_over() {
                true => self.presses(Press::ToTheSheet { after }),
                false => self.until_due(),
            }
            return "watching";
        }
        let offered = self.offered();
        let there = |name| offered.contains(&name);
        if there("buy in") {
            self.presses(Press::BuyIn { after });
            "buying in"
        } else if there("top up") {
            self.presses(Press::TopUp { after });
            "topping up"
        } else if there("deal") {
            self.presses(Press::Deal { after });
            "dealing"
        } else {
            self.until_due();
            "a deal that waits"
        }
    }

    fn position(&self) -> usize {
        self.table().live_view().moment.position
    }

    fn says(&mut self, words: &str) -> bool {
        self.words().iter().any(|line| {
            line.contains(words)
                || (!words.contains('\n') && line.replace('\n', " ").contains(words))
        })
    }

    /// How often this whole line stands on show.
    fn times(&mut self, line: &str) -> usize {
        self.words().iter().filter(|it| *it == line).count()
    }

    /// Lets the evening go on by itself to the owner's next decision or the end of the hand.
    fn watch(&mut self) {
        while self.table().choices().is_none() && !self.table().hand_is_over() {
            self.until_due();
        }
    }
}

impl Played {
    /// Plays on until the owner can go on after the hand.
    fn play_to_the_end(&mut self, plays: impl Fn(&View) -> Action) {
        while !self.table().hand_is_over() {
            self.goes_on(&plays);
        }
    }

    /// Acts where a decision is the owner's, and otherwise waits for the next event.
    fn goes_on(&mut self, plays: impl Fn(&View) -> Action) {
        match self.table().choices() {
            Some(_) => self.act(plays(self.table().view())),
            None => self.until_due(),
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
    hand.act(Action::Fold);
    while hand.table().live_view().settlement.is_none() {
        hand.until_due();
    }
    // It has just ended. The way on comes two seconds later.
    assert!(hand.says("The hand is over.") && !hand.says("Continue"));
}

/// Issue #86: "An event changes no scroll place, no open Help page and no typed text. The amount
/// field starts afresh only at a new decision of the owner's." Nothing comes on show at the table
/// while they read "So far", so its place there is looked at in `so_far`.
#[test]
fn an_event_takes_nothing_from_the_owner() {
    let mut hand = known(slowly);
    hand.watch();
    hand.act(Action::Raise { to: 10 });
    assert!(hand.table().choices().is_none());
    hand.fill("reply", "Bold of m");
    hand.next();
    let before = hand.position();
    while hand.table().choices().is_none() {
        hand.until_due();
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

/// The hand ends by itself, under the pointer of an owner who is just about to say that they stay
/// after all. Spec #85: "A press made for the last question, the last hand or a sheet that has
/// just closed does nothing."
#[test]
fn a_press_to_stay_comes_too_late_once_the_hand_has_ended() {
    // How long after the end of the hand the button of the mouse goes down and comes up again.
    for (down, up) in [(-1, 0), (-1, 3), (0, 0), (0, 1), (1, 1), (1, 3), (2, 2)] {
        let mut hand = pressed(down, up);
        assert!(
            hand.table().leaving(),
            "{down} s, {up} s: it takes nothing back"
        );
        assert!(!hand.table().left);
        hand.later(2 * SECOND);
        assert!(hand.table().has_ended());
    }
    assert!(!pressed(-1, -1).table().leaving(), "in time, it does");
}

/// The owner has folded and said that they leave after this hand, and the pointer stays there. The
/// button of the mouse goes down and up so many seconds after the hand has ended.
fn pressed(down: i32, up: i32) -> Played {
    let mut hand = known(slowly);
    hand.watch();
    hand.act(Action::Fold);
    hand.clicks(Press::LeaveAfter { hand: 1 }, 1);
    assert!(hand.table().leaving() && hand.says("Leaving after this hand"));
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

/// Spec #85, story 57: "each pot's eligible members, the first card that decided it or the exact
/// tie". The worked stacks, all-in before the flop, make three pots. Each is awarded by itself,
/// and why it went where it did stays below the one before. While they lie on the table, all three
/// are named over the number of the whole pot.
#[test]
fn every_pot_stays_to_be_read() {
    let mut hand = three_pots(Answers::of(all_in, |_| None));
    let pots = ["Side pot 2, 200:", "Side pot 1, 204:", "The main pot, 128:"];
    let mut to_read = Vec::new();
    let mut read = None;
    let mut all_three = 0;
    while !hand.table().hand_is_over() {
        assert_eq!(hand.unreadable(), Vec::<String>::new());
        let named = ["main 128", "side 204", "side 200"];
        all_three += usize::from(named.map(|pot| hand.times(pot)) == [1; 3]);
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
    assert!(all_three > 3, "from the last call to the showdown");
    to_read.dedup();
    let one_more = [0, 1, 2, 3].map(|count| [0, 1, 2].map(|pot| pot < count));
    assert_eq!(to_read, one_more);
    let place = hand.scrolled("settled");
    assert!(place > 0.0 && read == Some(place), "{read:?}, then {place}");
    // It has made room for "Continue", and all of it is still there.
    assert!(hand.on_show("continue") && hand.on_show("settled scrollbar"));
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
    // Issue #231: "'This hand', 'this round' and 'earlier rounds' are gone."
    assert!(!hand.says("this hand"), "{:?}", hand.words());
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
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.presses(Press::Deal { after: 1 });
    assert_eq!(hand.table().live_view().moment.hand, 1);
    assert!(hand.says("Not dealt.") && hand.says("Try again."));
    assert_eq!(hand.unreadable(), Vec::<String>::new());
    hand.presses(Press::Deal { after: 1 });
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
    while hand.table().waits_for().is_none() {
        hand.until_due();
    }
    // Calla keeps the mark that says why she is asked. The sheet has what she does now.
    assert!(hand.says("ALL-IN") && !hand.says("Thinking"));
    hand.watch_for(|event| matches!(event, Event::Rebought { .. }));
    let so_far = hand.so_far();
    assert_eq!(so_far.last().map(|it| &**it), Some("Calla buys 200."));
    assert_eq!(hand.scrolled("settled"), read);
}

/// Issue #167: the line that says what was done last stays in its place over the field (preserving
/// gold chip numbers) for Petronella and 24-letter names, and `under()` stays inside the window
/// even with three 24-letter names in a multi-pot all-in.
#[test]
fn controls_status_line_and_under_stay_in_their_places_with_long_names() {
    use crate::art::GOLD;
    use poker_unfolded::StagedMember;
    use running_evening::{Asks, Expression, LONGEST_NAME, Line, To};

    let check_status = |hand: &mut Played, expected: &str, gold_numbers: &[&str]| {
        let line = hand
            .place_of(expected)
            .unwrap_or_else(|| panic!("missing status {expected:?} in {:#?}", hand.words()));
        let [field, so_far] = ["reply", "open so far"].map(|it| hand.area_of(it));
        assert!(
            line.max.y < field.min.y,
            "{expected:?} ({line:?}) reaches the field ({field:?})"
        );
        assert!(
            line.max.x < so_far.min.x,
            "{expected:?} ({line:?}) reaches \"So far\" ({so_far:?})"
        );
        assert!(
            line.height() < 66.0,
            "{expected:?} takes more than two rows ({line:?})"
        );
        let spans = hand.span_colours_of(expected);
        for number in gold_numbers {
            assert!(
                spans
                    .iter()
                    .any(|(text, ink)| text == number && *ink == GOLD),
                "missing gold {number:?} in {spans:?}"
            );
        }
        assert_eq!(hand.unreadable(), Vec::<String>::new(), "{expected:?}");
    };

    // Case 1: Petronella on the small blind facing Caldra, Hedvig, or Casimir's big blind, plus
    // a postflop bet facing Petronella.
    for big_blind in ["Caldra", "Hedvig", "Casimir"] {
        let names = ["You", "Petronella", big_blind, "Lucian"].map(str::to_owned);
        let table = StagedTable::for_a_new_evening(names, Seat::A, Seat::A);
        let mut hand = at_the_table(table, staged_hand::cards(), Answers::of(slowly, |_| None));
        let first = format!("{big_blind} posts the big blind, 2. Lucian decides first.");
        while !hand.says(&first) {
            hand.until_due();
        }
        check_status(&mut hand, &first, &["2"]);
        hand.watch();
        check_status(&mut hand, "Lucian calls 2. You have 0 in.", &["2", "0"]);
        hand.act(Action::Call);
        check_status(&mut hand, "You call 2. Petronella decides.", &["2"]);
    }
    {
        // Postflop: button at C -> on flop D (Casimir) bets 20, You call, Petronella decides.
        let names = ["You", "Petronella", "Hedvig", "Casimir"].map(str::to_owned);
        let table = StagedTable::for_a_new_evening(names, Seat::A, Seat::C);
        let bet_on_flop = |question: &Question, _: u32| {
            let play = |view: &View| {
                if !view.board.is_empty() && view.seat == Seat::D && view.target == 0 {
                    Action::Bet { to: 20 }
                } else {
                    calls(view)
                }
            };
            vec![(SECOND, reply(question, play))]
        };
        let mut hand = at_the_table(
            table,
            staged_hand::cards(),
            Answers::of(bet_on_flop, |_| None),
        );
        while hand.table().view().board.is_empty() {
            hand.goes_on(calls);
        }
        hand.watch();
        check_status(&mut hand, "Casimir bets 20. You have 0 in.", &["20", "0"]);
        hand.act(Action::Call);
        check_status(&mut hand, "You call 20. Petronella decides.", &["20"]);
    }

    // Case 2: 24-letter wide/all-caps names after the big blind, on the flop, with a line that waits
    // and with a member who has dozed off.
    for name in WIDE_NAMES {
        assert_eq!(name.chars().count(), LONGEST_NAME);
    }
    {
        let names = ["You", WIDE_NAMES[0], WIDE_NAMES[1], WIDE_NAMES[2]].map(str::to_owned);
        let table = StagedTable::for_a_new_evening(names, Seat::A, Seat::A);
        let mut hand = at_the_table(table, staged_hand::cards(), Answers::of(slowly, |_| None));
        let first = format!(
            "{} posts the big blind, 2. {} decides first.",
            WIDE_NAMES[1], WIDE_NAMES[2]
        );
        while !hand.says(&first) {
            hand.until_due();
        }
        check_status(&mut hand, &first, &["2"]);
        hand.watch();
        hand.act(Action::Call);
        let flop = format!("{} checks. {} decides.", WIDE_NAMES[0], WIDE_NAMES[1]);
        while !hand.says(&flop) {
            hand.until_due();
        }
        check_status(&mut hand, &flop, &[]);
    }

    // `read_first` at the owner's decision with a 24-letter wide name.
    {
        let speaks_before_you = |question: &Question| {
            (question.seat == Seat::D
                && matches!(question.asks, Asks::Decide(_))
                && question.view.board.is_empty())
            .then(|| Line {
                to: To::Table,
                words: "Steady now.".to_owned(),
                expression: Expression::AtEase,
            })
        };
        let mut hand = first_dealt_with(
            [WIDE_NAMES[1], WIDE_NAMES[2], WIDE_NAMES[0]],
            staged_hand::cards(),
            Answers::of(slowly, |_| None).who_say(speaks_before_you),
        );
        let read_first = format!(
            "{} calls 2. {}\u{2019}s line waits. Read it, or answer.",
            WIDE_NAMES[0], WIDE_NAMES[0]
        );
        while !hand.says(&read_first) {
            hand.until_due();
        }
        check_status(&mut hand, &read_first, &["2"]);
    }

    // Dozed off with 24-letter name.
    {
        let mut hand = first_dealt_with(
            WIDE_NAMES,
            staged_hand::cards(),
            Answers::of(never, |_| None),
        );
        while hand.position() < 2 {
            hand.until_due();
        }
        hand.later(120 * SECOND);
        let dozed = format!(
            "{} posts the big blind, 2. {} has dozed off. The answer stays with {}.",
            WIDE_NAMES[0], WIDE_NAMES[1], WIDE_NAMES[1]
        );
        check_status(&mut hand, &dozed, &["2"]);
    }

    // Case 3: `under()` with two 24-letter names able to add (the 4-seat maximum, since the raiser
    // already covers your all-in) and a 3-pot all-in + unmatched return at a 3x24-letter table.
    let member = |name: &str, stack| StagedMember {
        name: name.to_owned(),
        stack,
    };
    {
        // Button at You (50); D raises to 80 (120 left), so B and C can still add to You's pot.
        let mut table = staged_hand::table();
        table.button = Seat::A;
        table.members.insert(Seat::A, member("You", 50));
        table.members.insert(Seat::B, member(WIDE_NAMES[0], 200));
        table.members.insert(Seat::C, member(WIDE_NAMES[1], 200));
        table.members.insert(Seat::D, member(WIDE_NAMES[2], 200));
        let raises_80 = |question: &Question, _: u32| {
            vec![(SECOND, reply(question, |_| Action::Raise { to: 80 }))]
        };
        let mut hand = at_the_table(
            table,
            staged_hand::cards(),
            Answers::of(raises_80, |_| None),
        );
        hand.watch();
        let expected_under = format!(
            "This call is all-in. You could win a pot of 103. {} and {} can still add to that.",
            WIDE_NAMES[0], WIDE_NAMES[1]
        );
        let under = hand
            .place_of(&expected_under)
            .unwrap_or_else(|| panic!("missing under {expected_under:?} in {:#?}", hand.words()));
        assert!(
            under.max.y < 1728.0,
            "{expected_under:?} leaves window: {under:?}"
        );
        assert_eq!(hand.unreadable(), Vec::<String>::new());
    }
    {
        // Button at C: SB D (200), BB A (60). B (20) all-in, C (40) all-in, D (200) raises all-in
        // to 200 -> A decides facing main pot, side pot 1, side pot 2 AND unmatched return to D.
        let mut table = staged_hand::table();
        table.button = Seat::C;
        table.members.insert(Seat::A, member("You", 60));
        table.members.insert(Seat::B, member(WIDE_NAMES[2], 20));
        table.members.insert(Seat::C, member(WIDE_NAMES[1], 40));
        table.members.insert(Seat::D, member(WIDE_NAMES[0], 200));
        let mut hand = at_the_table(table, staged_hand::cards(), Answers::of(all_in, |_| None));
        hand.watch();
        let expected_under = format!(
            "This call is all-in. You could win the main pot of 80, side pot 1 of 60 and side pot \
             2 of 40. Nobody can add to that. 140 go back to {} at once, unmatched.",
            WIDE_NAMES[0]
        );
        let under = hand.place_of(&expected_under).unwrap_or_else(|| {
            panic!(
                "missing multi-pot under {expected_under:?} in {:#?}",
                hand.words()
            )
        });
        assert!(
            under.max.y < 1728.0,
            "{expected_under:?} leaves window: {under:?}"
        );
        assert_eq!(hand.unreadable(), Vec::<String>::new());
    }
}

/// Issue #167: the pot's `unmatched` line stays clear of the board "So far" for Petronella (including
/// 3-digit amounts) and 24-letter wide/all-caps names, while shorter club names stay at 24.
#[test]
fn pot_unmatched_line_stays_clear_of_so_far_with_long_names() {
    use running_evening::LONGEST_NAME;

    // Petronella raises all-in to 200 against a big blind of 2 -> "198 of it Petronella’s, unmatched".
    {
        let mut hand = first_dealt_with(
            ["Caldra", "Petronella", "Lucian"],
            staged_hand::cards(),
            Answers::of(all_in, |_| None),
        );
        // C (Petronella) decides first preflop and goes all-in to 200.
        let expected = "198 of it Petronella\u{2019}s, unmatched";
        while !hand.says(expected) {
            hand.until_due();
        }
        let line = hand.place_of(expected).expect("Petronella unmatched line");
        hand.clicks(Press::OpenSoFar, 1);
        let so_far = hand.area_of("so far panel");
        assert!(
            line.max.x < so_far.min.x,
            "{expected:?} ({line:?}) reaches \"So far\" ({so_far:?})"
        );
        assert_eq!(hand.unreadable(), Vec::<String>::new());
    }

    // Caldra posting the big blind leaves "1 of it Caldra’s, unmatched" at full size 24.
    {
        let mut hand = first_dealt_with(
            ["Caldra", "Petronella", "Lucian"],
            staged_hand::cards(),
            Answers::of(slowly, |_| None),
        );
        let expected = "1 of it Caldra\u{2019}s, unmatched";
        while !hand.says(expected) {
            hand.until_due();
        }
        assert_eq!(hand.size_of(expected), 24.0);
        let line = hand.place_of(expected).expect("Caldra unmatched line");
        hand.clicks(Press::OpenSoFar, 1);
        let so_far = hand.area_of("so far panel");
        assert!(line.max.x < so_far.min.x);
        assert_eq!(hand.unreadable(), Vec::<String>::new());
    }

    // 24-letter wide, all-caps, and mixed-case names with 3-digit unmatched amounts.
    for name in WIDE_NAMES {
        assert_eq!(name.chars().count(), LONGEST_NAME);
        let mut hand = first_dealt_with(
            ["Caldra", name, "Lucian"],
            staged_hand::cards(),
            Answers::of(all_in, |_| None),
        );
        let expected = format!("198 of it {name}\u{2019}s, unmatched");
        while !hand.says(&expected) {
            hand.until_due();
        }
        let line = hand.place_of(&expected).expect("24-letter unmatched line");
        hand.clicks(Press::OpenSoFar, 1);
        let so_far = hand.area_of("so far panel");
        assert!(
            line.max.x < so_far.min.x,
            "{expected:?} ({line:?}) reaches \"So far\" ({so_far:?})"
        );
        assert_eq!(hand.unreadable(), Vec::<String>::new());
    }
}
