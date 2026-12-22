//! What A cannot see changes nothing on the screen. The same presses on two deals draw the same
//! pixels until the game discloses what differs. This runs at the still's size alone.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::OnceLock;

use super::desk::{Desk, STILLS};

const AT_88: &[&str] = &[
    "continue", "continue", "continue", "continue", "call", "continue", "continue", "=20", "bet",
    "continue", "continue", "continue",
];

/// One screen of a journey: the press that led to it, its words and what its pixels hash to.
type Step = (String, Vec<String>, u64);

/// Every screen on the way, with Help opened over each decision of A's.
fn play(journey: &'static str, hand: Option<&str>, presses: &[&[&str]]) -> Vec<Step> {
    let mut desk = match hand {
        Some(hand) => Desk::open_on(hand, journey, STILLS),
        None => Desk::open(journey, STILLS),
    };
    let mut screen = desk.look();
    let mut steps = Vec::new();
    for press in presses.iter().copied().flatten() {
        screen = match press.strip_prefix('=') {
            Some(total) => desk.type_into(&screen, "amount", total),
            None => desk.press(&screen, press),
        };
        let mut keep = |press: String, shown: &super::Screen| {
            let mut pixels = DefaultHasher::new();
            shown.frame.as_raw().hash(&mut pixels);
            let words = shown.words().into_iter().map(str::to_owned).collect();
            steps.push((press, words, pixels.finish()));
        };
        keep((*press).to_owned(), &screen);
        if screen.control("fold").is_some() && !press.starts_with('=') {
            let mut help = desk.press(&screen, "help");
            keep(format!("help after {press}"), &help);
            // The column to its end, and back to its top. The same turns of the wheel on every
            // deal, whether or not the column scrolls.
            let column = "your hand in help";
            let end = desk.wheel(&help, column, true, super::TO_THE_END);
            keep(format!("help to its end after {press}"), &end);
            help = desk.wheel(&end, column, false, super::TO_THE_END);
            // Every example of what could change, up to the first again, each to its end too.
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
/// where they have to differ.
fn expect_alike(worked: &[Step], other: &[Step], until: Option<&str>) {
    // Where the deals differ, Help can hold a different number of examples, so the number of
    // steps after it can differ too.
    let steps = worked.iter().zip(other).enumerate();
    for (index, (worked, other)) in steps {
        let (press, words, _) = worked;
        if let Some(until) = until
            && words.iter().any(|line| line.contains(until))
        {
            assert_ne!(worked.1, other.1, "step {index} discloses what differs");
            assert!(index > 6, "and there was something to compare before it");
            return;
        }
        assert_eq!(worked.1, other.1, "the words at step {index}, {press}");
        assert!(worked.2 == other.2, "the pixels at step {index}, {press}");
    }
    assert_eq!(until, None, "nothing was disclosed");
    assert_eq!(worked.len(), other.len(), "the same number of steps");
}

/// The worked line from the blinds to the showdown.
const WORKED_LINE: [&[&str]; 2] = [
    AT_88,
    &[
        "call", "continue", "=80", "bet", "continue", "continue", "continue", "continue",
        "continue", "continue",
    ],
];

/// A folds at 88.
const FOLD_AT_88: [&[&str]; 2] = [AT_88, &["fold", "continue", "continue"]];

/// A bets the most on the flop and wins the hand by the folds.
const WON_BY_FOLDS: [&[&str]; 2] = [
    AT_88.split_at(7).0,
    &[
        "most", "bet", "continue", "continue", "continue", "continue", "continue",
    ],
];

/// A line on the worked deal that several comparisons share. Whichever needs it first plays it,
/// and the others wait for it, so each comparison has only its other deal to play and they can
/// run side by side.
struct Worked {
    journey: &'static str,
    line: [&'static [&'static str]; 2],
    steps: OnceLock<Vec<Step>>,
}

impl Worked {
    const fn new(journey: &'static str, line: [&'static [&'static str]; 2]) -> Self {
        Worked {
            journey,
            line,
            steps: OnceLock::new(),
        }
    }

    /// Plays `hand` along the same line, and fails unless it looks the same as the worked deal
    /// to the end, or to the first step that says `until`.
    fn against(&self, journey: &'static str, hand: &str, until: Option<&str>) {
        let worked = self
            .steps
            .get_or_init(|| play(self.journey, None, &self.line));
        let other = play(journey, Some(hand), &self.line);
        expect_alike(worked, &other, until);
    }
}

static WORKED_LINE_PLAYED: Worked = Worked::new("the_worked_line", WORKED_LINE);
static WON_BY_FOLDS_PLAYED: Worked = Worked::new("a_win_by_folds", WON_BY_FOLDS);

// `house-rules.md`: a private card is seen by nobody else before the showdown, and a folded or
// uncontested hand stays concealed. The deals are the key's variants, with Calla's cards
// changed too, and one with another turn and river.

/// The worked line looks the same until Bram shows his cards.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn the_worked_line_looks_the_same_until_bram_shows() {
    let journey = "the_worked_line_looks_the_same_until_bram_shows";
    WORKED_LINE_PLAYED.against(journey, "rivals-dealt-otherwise", Some("Bram shows"));
}

/// The worked line looks the same until another turn is dealt.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn the_worked_line_looks_the_same_until_the_turn() {
    let journey = "the_worked_line_looks_the_same_until_the_turn";
    WORKED_LINE_PLAYED.against(journey, "another-turn-and-river", Some("The turn:"));
}

/// Dorn folded, so his cards are never shown.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn the_worked_line_never_shows_dorns_folded_cards() {
    let journey = "the_worked_line_never_shows_dorns_folded_cards";
    WORKED_LINE_PLAYED.against(journey, "dorn-dealt-otherwise", None);
}

/// The same after A folds at 88, until Bram and Calla show their cards.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_fold_at_88_shows_nothing_that_was_concealed() {
    let journey = "a_fold_at_88_shows_nothing_that_was_concealed";
    let worked = play(journey, None, &FOLD_AT_88);
    let rivals = play(journey, Some("rivals-dealt-otherwise"), &FOLD_AT_88);
    expect_alike(&worked, &rivals, None);
}

/// A hand that A wins by the folds shows no rival's cards, to its very end.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_win_by_folds_shows_no_rivals_cards() {
    let journey = "a_win_by_folds_shows_no_rivals_cards";
    WON_BY_FOLDS_PLAYED.against(journey, "rivals-dealt-otherwise", None);
}

/// Nor the turn and river that were never dealt.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_win_by_folds_shows_no_turn_or_river_to_come() {
    let journey = "a_win_by_folds_shows_no_turn_or_river_to_come";
    WON_BY_FOLDS_PLAYED.against(journey, "another-turn-and-river", None);
}
