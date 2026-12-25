//! Pairs of presses, made at once and made one at a time: each control that the table offers from
//! seven starts, and six keys. Both ways have to come to the same, but for the differences that
//! `Meant` names, and each pair that it names has to differ. What such a pair leaves in the talk
//! and the reply is not judged here: `arrivals.rs` and the native test do that for single cases.
//!
//! Three presses at once are not tried, nor a click that one frame cuts in two, nor a start under
//! Help, a pause or a look back.

use std::collections::BTreeSet;
use std::fmt::Write;
use std::sync::Mutex;

use bevy::input::ButtonState;
use bevy::input::keyboard::Key;
use bevy::prelude::*;
use poker_unfolded::{Action, Event, Moment};
use staged_hand::Next;

use crate::play::Press;
use crate::played::Played;

const REPLY: &str = "Well folded";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Made {
    Click(&'static str),
    /// Taps the keys that type this.
    Keys(&'static str),
    Escape,
    /// A letter that a dead key composes.
    Composed(&'static str),
}

const SPACE: Made = Made::Keys(" ");
const ENTER: Made = Made::Keys("\n");
const KEYS: [Made; 6] = [
    SPACE,
    ENTER,
    Made::Escape,
    Made::Keys("7"),
    Made::Keys("M"),
    Made::Composed("\u{e9}"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Deal {
    /// The owner can check or bet, and nobody has spoken.
    ToBet,
    /// Bram's line is on show, and Calla's is held behind it.
    CallaHeld,
    /// Bram's line is on show, Dorn's speech is held behind it, and the owner can call or fold.
    DornHeld,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Keyboard {
    Nowhere,
    Reply,
    /// Only while the owner can bet: the field is put away otherwise.
    Amount,
}

const STARTS: [(Deal, Keyboard); 7] = [
    (Deal::ToBet, Keyboard::Nowhere),
    (Deal::ToBet, Keyboard::Reply),
    (Deal::ToBet, Keyboard::Amount),
    (Deal::CallaHeld, Keyboard::Nowhere),
    (Deal::CallaHeld, Keyboard::Reply),
    (Deal::DornHeld, Keyboard::Nowhere),
    (Deal::DornHeld, Keyboard::Reply),
];

/// How the second press comes after the first.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Comes {
    OneFrame,
    NextFrame,
    /// The pointer has also moved a little after the first press, in its frame.
    NextFrameAfterAMove,
}

/// Why two presses in one frame may leave something else than the same two one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Meant {
    /// Space counts for the sentence that was on show when it came, and for nothing else. So it
    /// reads that one though the click before it has opened Help, paused the table, looked back or
    /// gone to the reply, which misses the space then. Pull request 74 leaves these four as they
    /// are. It reads nothing once that one is read or answered. After Continue it reads before the
    /// new line comes, so the line held behind is not lost.
    SpaceIsForWhatWasOnShow,
    /// A call or a fold answers what was on show when it came, and not what the press before it
    /// has shown since. What a sent reply uncovers is drawn a frame after Enter.
    AMoveIsForWhatWasOnShow,
    /// Enter goes with the click before it and to the field that had the keyboard before that. So
    /// it sends the reply though the click has taken the keyboard from it, unless Help, a pause or
    /// a look back has put the table out of reach. And after a click from the amount to the reply
    /// it sends nothing, which pull request 74 leaves as it is.
    EnterIsForTheFieldBefore,
}

fn meant(from: (Deal, Keyboard), first: Made, second: Made, comes: Comes) -> Option<Meant> {
    use Deal::{DornHeld, ToBet};
    use Keyboard::{Amount, Nowhere, Reply};
    use Made::Click;
    let (deal, keyboard) = from;
    let spoken = deal != ToBet;
    let differs = match (keyboard, first, second) {
        (Reply, ENTER, Click("call" | "fold")) if deal == DornHeld => {
            return Some(Meant::AMoveIsForWhatWasOnShow);
        }
        _ if comes != Comes::OneFrame => return None,
        (Nowhere, SPACE, Click("call" | "fold")) | (_, Click("next"), Click("call" | "fold"))
            if spoken =>
        {
            Meant::AMoveIsForWhatWasOnShow
        }
        (Nowhere, SPACE, SPACE) if spoken => Meant::SpaceIsForWhatWasOnShow,
        (Nowhere, Click("reply"), SPACE) => Meant::SpaceIsForWhatWasOnShow,
        (Nowhere, Click("continue" | "help" | "pause" | "look back"), SPACE) if spoken => {
            Meant::SpaceIsForWhatWasOnShow
        }
        (Nowhere | Reply, Click("next" | "call" | "fold"), SPACE) if spoken => {
            Meant::SpaceIsForWhatWasOnShow
        }
        (Reply, Click("reply" | "help" | "pause" | "look back"), ENTER) => return None,
        (Reply, Click(_), ENTER) | (Amount, Click("reply"), ENTER) => {
            Meant::EnterIsForTheFieldBefore
        }
        _ => return None,
    };
    Some(differs)
}

/// What a player can tell afterwards, and where the keyboard is. Neither the place of the caret nor
/// how far anything is scrolled is looked at.
#[derive(Clone, Debug, PartialEq)]
struct Came {
    said: Vec<String>,
    on_show: Option<String>,
    held: Option<String>,
    history: Vec<Event>,
    shown: Moment,
    next: Next,
    refusal: Option<String>,
    amount: String,
    help_open: bool,
    paused: bool,
    leaving: bool,
    in_the_reply: String,
    in_the_amount: String,
    keyboard: Option<&'static str>,
}

impl Came {
    /// All but what a difference that is meant can change: the talk, and what is left in the reply.
    fn but_for(&self, why: Meant) -> Came {
        let mut rest = Came {
            said: Vec::new(),
            on_show: None,
            held: None,
            ..self.clone()
        };
        if why != Meant::AMoveIsForWhatWasOnShow {
            rest.in_the_reply.clear();
        }
        rest
    }
}

fn came(hand: &mut Played) -> Came {
    let (in_the_reply, in_the_amount) = (hand.typed_in("reply"), hand.typed_in("amount"));
    let (said, on_show, held) = hand.talk().told();
    let table = hand.table();
    Came {
        said: said.into_iter().map(str::to_string).collect(),
        on_show: on_show.map(str::to_string),
        held: held.map(str::to_string),
        history: table.live_view().history.clone(),
        shown: table.view().moment,
        next: table.next(),
        refusal: table.refusal.clone(),
        amount: table.amount.clone(),
        help_open: table.help_open,
        paused: table.paused,
        leaving: table.leaving(),
        in_the_reply,
        in_the_amount,
        keyboard: hand.has_the_keyboard(),
    }
}

/// Starts over in the app that is there. A new one takes much longer.
fn start(hand: &mut Played, (deal, keyboard): (Deal, Keyboard)) {
    hand.deal_again();
    hand.reach_the_bet();
    let moves_on = match deal {
        Deal::ToBet => 0,
        Deal::CallaHeld => 2,
        Deal::DornHeld => 3,
    };
    if deal != Deal::ToBet {
        hand.act(Action::Bet { to: 20 });
    }
    for _ in 0..moves_on {
        hand.clicks(Press::Continue, 1);
    }
    // With the caret in front, so that a click further on moves it, and with Shift would select.
    hand.fill("reply", REPLY);
    hand.key(KeyCode::Home, Key::Home, ButtonState::Pressed);
    hand.key(KeyCode::Home, Key::Home, ButtonState::Released);
    hand.next();
    let has_it = match keyboard {
        Keyboard::Nowhere => {
            hand.leave_the_field();
            None
        }
        Keyboard::Reply => Some("reply"),
        Keyboard::Amount => {
            hand.fill("amount", "15");
            Some("amount")
        }
    };
    hand.next();
    assert_eq!(hand.has_the_keyboard(), has_it, "{deal:?}");
}

fn make(hand: &mut Played, made: Made) {
    match made {
        Made::Click(control) => hand.click(control),
        Made::Keys(words) => hand.keys(words),
        Made::Escape => {
            hand.key(KeyCode::Escape, Key::Escape, ButtonState::Pressed);
            hand.key(KeyCode::Escape, Key::Escape, ButtonState::Released);
        }
        Made::Composed(letter) => hand.compose(letter),
    }
}

/// Tries every pair from one start. Gives how many there are, which differences are meant, and what
/// is wrong.
fn try_all(from: (Deal, Keyboard)) -> (usize, BTreeSet<Meant>, String) {
    let mut hand = Played::dealt();
    start(&mut hand, from);
    let started = came(&mut hand);
    let clicks = hand.offered().into_iter().map(Made::Click);
    let all: Vec<Made> = clicks.chain(KEYS).collect();

    let (mut seen, mut wrong) = (BTreeSet::new(), String::new());
    for (first, second) in all
        .iter()
        .flat_map(|it| all.iter().map(|then| (*it, *then)))
    {
        // Both are aimed at the table as it is before either.
        start(&mut hand, from);
        assert_eq!(
            came(&mut hand),
            started,
            "each pair starts from the same table"
        );
        make(&mut hand, first);
        make(&mut hand, second);
        for event in std::mem::take(&mut hand.coming) {
            hand.coming.push(event);
            hand.next();
        }
        let apart = came(&mut hand);

        for comes in [
            Comes::OneFrame,
            Comes::NextFrame,
            Comes::NextFrameAfterAMove,
        ] {
            start(&mut hand, from);
            make(&mut hand, first);
            if comes == Comes::NextFrameAfterAMove {
                hand.move_a_little();
            }
            let of_the_first = hand.coming.len();
            make(&mut hand, second);
            if comes != Comes::OneFrame {
                let of_the_second = hand.coming.split_off(of_the_first);
                hand.frame();
                hand.coming = of_the_second;
            }
            hand.next();
            let together = came(&mut hand);
            let why = meant(from, first, second, comes);
            seen.extend(why);
            let right = match why {
                None => together == apart,
                Some(why) => together != apart && together.but_for(why) == apart.but_for(why),
            };
            if !right {
                let _ = write!(
                    wrong,
                    "\n{from:?}: {first:?}, then {second:?} {comes:?}. Meant to differ: {why:?}\n  \
                     leaves     {together:?}\n  and not as {apart:?}\n"
                );
            }
        }
    }
    (all.len() * all.len(), seen, wrong)
}

#[test]
fn two_presses_at_once_come_to_the_same_as_one_at_a_time() {
    let at_once = std::thread::available_parallelism().map_or(1, |it| it.get().min(STARTS.len()));
    let starts = Mutex::new(STARTS.to_vec());
    let came = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..at_once {
            scope.spawn(|| {
                loop {
                    let next = starts.lock().expect("the starts").pop();
                    let Some(from) = next else {
                        return;
                    };
                    let tried = try_all(from);
                    came.lock().expect("what came").push(tried);
                }
            });
        }
    });
    let came = came.into_inner().expect("what came");
    let wrong: String = came.iter().map(|(_, _, wrong)| wrong.as_str()).collect();
    assert!(wrong.is_empty(), "{wrong}");
    let pairs: usize = came.iter().map(|(pairs, _, _)| pairs).sum();
    println!("{pairs} pairs of presses");
    let seen: BTreeSet<Meant> = came.into_iter().flat_map(|(_, seen, _)| seen).collect();
    let all = [
        Meant::SpaceIsForWhatWasOnShow,
        Meant::AMoveIsForWhatWasOnShow,
        Meant::EnterIsForTheFieldBefore,
    ];
    assert_eq!(seen, all.into(), "each reason has a pair that needs it");
}
