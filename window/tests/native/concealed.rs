//! What A cannot see changes nothing on the screen. The same presses on two deals draw the same
//! pixels until the game discloses what differs. Looked back at once the hand is over, every
//! earlier moment looks the same on both deals again, Help too, up to the moment that disclosed
//! it. This runs at the still's size alone.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::OnceLock;

use super::desk::{Desk, STILLS};

const AT_88: &[&str] = &[
    "continue", "continue", "continue", "continue", "call", "continue", "continue", "=20", "bet",
    "continue", "continue", "continue",
];

/// One screen of a journey: the press that led to it, its words, what its pixels hash to and,
/// while A looks back, the moment on show.
type Step = (String, Vec<String>, u64, Option<usize>);

/// The moment on show while A looks back, from the history's panel: "moment 11 of 20".
fn looked_back_at(words: &[String]) -> Option<usize> {
    words.iter().find_map(|line| {
        let rest = line.strip_prefix("moment ")?;
        rest.split(' ').next()?.parse().ok()
    })
}

/// Every screen on the way, with Help opened over each decision of A's. With `then_back`, A
/// then looks back at every moment, from the last to the first, with Help opened over each of
/// those decisions too.
fn play(
    journey: &'static str,
    hand: Option<&str>,
    presses: &[&[&str]],
    then_back: bool,
) -> Vec<Step> {
    let mut desk = match hand {
        Some(hand) => Desk::open_on(hand, journey, STILLS),
        None => Desk::open(journey, STILLS),
    };
    let mut screen = desk.look();
    let mut steps = Vec::new();
    let mut moment = None;
    let mut presses: Vec<&str> = presses.iter().copied().flatten().copied().collect();
    if then_back {
        presses.push("look back");
    }
    let mut index = 0;
    while let Some(&press) = presses.get(index) {
        index += 1;
        screen = match press.strip_prefix('=') {
            Some(total) => desk.type_into(&screen, "amount", total),
            None => desk.press(&screen, press),
        };
        let words: Vec<String> = screen.words().into_iter().map(str::to_owned).collect();
        if let Some(shown) = looked_back_at(&words) {
            moment = Some(shown);
            if shown > 0 {
                presses.push("earlier");
            }
        }
        let mut keep = |press: String, shown: &super::Screen| {
            let mut pixels = DefaultHasher::new();
            shown.frame.as_raw().hash(&mut pixels);
            let words = shown.words().into_iter().map(str::to_owned).collect();
            steps.push((press, words, pixels.finish(), moment));
        };
        keep(press.to_owned(), &screen);
        if screen.control("fold").is_some() && !press.starts_with('=') {
            let mut help = desk.press(&screen, "help");
            keep(format!("help after {press}"), &help);
            // The column to its end, and back to its top. The same turns of the wheel on every
            // deal, whether or not the column scrolls.
            let column = "your hand in help";
            let end = desk.wheel(&help, column, true, super::TO_THE_END);
            keep(format!("help to its end after {press}"), &end);
            help = desk.wheel(&end, column, false, super::TO_THE_END);
            // Every example, up to the first again, each to its end too.
            if help.control("another example").is_some() {
                loop {
                    help = desk.press(&help, "another example");
                    keep(format!("another example after {press}"), &help);
                    let end = desk.wheel(&help, column, true, super::TO_THE_END);
                    keep(format!("another example to its end after {press}"), &end);
                    help = desk.wheel(&end, column, false, super::TO_THE_END);
                    if help
                        .words()
                        .iter()
                        .any(|line| line.contains("First example again"))
                    {
                        break;
                    }
                }
            }
            screen = desk.press(&help, "close help");
        }
    }
    steps
}

/// Fails unless the two journeys agree to the end, or to the first step that says `until`,
/// where they have to differ. Looking back, they have to agree at every moment before
/// `disclosed`, and differ from it on.
fn expect_alike(worked: &[Step], other: &[Step], until: Option<&str>, disclosed: Option<usize>) {
    let live = |steps: &[Step]| steps.iter().take_while(|step| step.3.is_none()).count();
    let (worked, worked_back) = worked.split_at(live(worked));
    let (other, other_back) = other.split_at(live(other));
    // Where the deals differ, Help can hold a different number of examples, so the number of
    // steps after it can differ too.
    let mut told = None;
    for (index, (worked, other)) in worked.iter().zip(other).enumerate() {
        let (press, words, ..) = worked;
        if let Some(until) = until
            && words.iter().any(|line| line.contains(until))
        {
            assert_ne!(worked.1, other.1, "step {index} discloses what differs");
            assert!(index > 6, "and there was something to compare before it");
            told = Some(index);
            break;
        }
        assert_eq!(worked.1, other.1, "the words at step {index}, {press}");
        assert!(worked.2 == other.2, "the pixels at step {index}, {press}");
    }
    match told {
        None => {
            assert_eq!(until, None, "nothing was disclosed");
            assert_eq!(worked.len(), other.len(), "the same number of steps");
        }
        Some(_) => assert!(until.is_some()),
    }
    expect_alike_looking_back(worked_back, other_back, disclosed);
}

/// Every moment looked back at, on both deals: alike before `disclosed`, and from it on the
/// table differs.
fn expect_alike_looking_back(worked: &[Step], other: &[Step], disclosed: Option<usize>) {
    let at = |steps: &[Step], moment| -> Vec<Step> {
        let steps = steps.iter().filter(|step| step.3 == Some(moment));
        steps.cloned().collect()
    };
    let last = worked.first().and_then(|step| step.3);
    assert_eq!(
        last,
        other.first().and_then(|step| step.3),
        "the same last moment"
    );
    let Some(last) = last else {
        return;
    };
    for moment in (0..=last).rev() {
        let (worked, other) = (at(worked, moment), at(other, moment));
        assert!(
            !worked.is_empty() && !other.is_empty(),
            "moment {moment} is looked back at"
        );
        if disclosed.is_some_and(|disclosed| moment >= disclosed) {
            // The table as it was then. Help over it can hold other examples.
            assert!(
                worked[0].2 != other[0].2,
                "moment {moment} shows what differs"
            );
            continue;
        }
        assert_eq!(
            worked.len(),
            other.len(),
            "the same steps at moment {moment}"
        );
        for (worked, other) in worked.iter().zip(&other) {
            let press = &worked.0;
            assert_eq!(worked.1, other.1, "the words at moment {moment}, {press}");
            assert!(
                worked.2 == other.2,
                "the pixels at moment {moment}, {press}"
            );
        }
    }
}

/// The worked line from the blinds to the showdown.
const WORKED_LINE: [&[&str]; 2] = [
    AT_88,
    &[
        "call", "continue", "=80", "bet", "continue", "continue", "continue", "continue",
        "continue", "continue",
    ],
];

/// A folds at 88, and the hand goes on to Bram's and Calla's cards and the pot.
const FOLD_AT_88: [&[&str]; 2] = [
    AT_88,
    &["fold", "continue", "continue", "continue", "continue"],
];

/// A bets the most on the flop and wins the hand by the folds.
const WON_BY_FOLDS: [&[&str]; 2] = [
    AT_88.split_at(7).0,
    &[
        "most", "bet", "continue", "continue", "continue", "continue", "continue",
    ],
];

/// Plays the same presses on two deals side by side, each in a window of its own.
fn both<A: Send, B>(one: impl FnOnce() -> A + Send, other: impl FnOnce() -> B) -> (A, B) {
    std::thread::scope(|scope| {
        let one = scope.spawn(one);
        let other = other();
        (one.join().expect("both deals are played"), other)
    })
}

/// A line on the worked deal that several comparisons share. Whichever needs it first plays it,
/// beside its own other deal, so each comparison has only that one to play and they can run side
/// by side.
struct Worked {
    journey: &'static str,
    line: [&'static [&'static str]; 2],
    /// Whether A looks back at every moment once the line is played.
    then_back: bool,
    steps: OnceLock<Vec<Step>>,
}

impl Worked {
    const fn new(
        journey: &'static str,
        line: [&'static [&'static str]; 2],
        then_back: bool,
    ) -> Self {
        Worked {
            journey,
            line,
            then_back,
            steps: OnceLock::new(),
        }
    }

    /// Plays `hand` along the same line, and fails unless it looks the same as the worked deal
    /// to the end, or to the first step that says `until`, and, looking back, at every moment
    /// before `disclosed`.
    fn against(
        &self,
        journey: &'static str,
        hand: &str,
        until: Option<&str>,
        disclosed: Option<usize>,
    ) {
        let line = || play(self.journey, None, &self.line, self.then_back);
        let worked = || self.steps.get_or_init(line);
        let other = || play(journey, Some(hand), &self.line, self.then_back);
        let (other, worked) = both(other, worked);
        expect_alike(worked, &other, until, disclosed);
    }
}

// The worked line is looked back at after it ends. A win by the folds discloses nothing, so
// that there is nothing an earlier moment could tell too soon.
static WORKED_LINE_PLAYED: Worked = Worked::new("the_worked_line", WORKED_LINE, true);
static WON_BY_FOLDS_PLAYED: Worked = Worked::new("a_win_by_folds", WON_BY_FOLDS, false);

// `house-rules.md`: a private card is seen by nobody else before the showdown, and a folded or
// uncontested hand stays concealed. The deals are the key's variants, with Calla's cards
// changed too, and one with another turn and river.

/// The worked line looks the same until Bram shows his cards.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn the_worked_line_looks_the_same_until_bram_shows() {
    let journey = "the_worked_line_looks_the_same_until_bram_shows";
    // The worked line's 18th moment shows the cards.
    let shown = Some(18);
    WORKED_LINE_PLAYED.against(journey, "rivals-dealt-otherwise", Some("Bram shows"), shown);
}

/// The worked line looks the same until another turn is dealt.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn the_worked_line_looks_the_same_until_the_turn() {
    let journey = "the_worked_line_looks_the_same_until_the_turn";
    // The 13th deals the turn.
    let dealt = Some(13);
    WORKED_LINE_PLAYED.against(journey, "another-turn-and-river", Some("The turn:"), dealt);
}

/// Dorn folded, so his cards are never shown.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn the_worked_line_never_shows_dorns_folded_cards() {
    let journey = "the_worked_line_never_shows_dorns_folded_cards";
    WORKED_LINE_PLAYED.against(journey, "dorn-dealt-otherwise", None, None);
}

/// The same after A folds at 88, until Bram and Calla show their cards, and looked back at
/// afterwards up to the moment they showed them, the 15th.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_fold_at_88_shows_nothing_that_was_concealed() {
    let journey = "a_fold_at_88_shows_nothing_that_was_concealed";
    let on = |hand| move || play(journey, hand, &FOLD_AT_88, true);
    let (rivals, worked) = both(on(Some("rivals-dealt-otherwise")), on(None));
    expect_alike(&worked, &rivals, Some("Bram shows"), Some(15));
}

/// A hand that A wins by the folds shows no rival's cards, to its very end.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_win_by_folds_shows_no_rivals_cards() {
    let journey = "a_win_by_folds_shows_no_rivals_cards";
    WON_BY_FOLDS_PLAYED.against(journey, "rivals-dealt-otherwise", None, None);
}

/// Nor the turn and river that were never dealt.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_win_by_folds_shows_no_turn_or_river_to_come() {
    let journey = "a_win_by_folds_shows_no_turn_or_river_to_come";
    WON_BY_FOLDS_PLAYED.against(journey, "another-turn-and-river", None, None);
}
