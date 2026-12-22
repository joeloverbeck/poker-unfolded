//! What A cannot see changes nothing on the screen. The same presses on two deals draw the same
//! pixels until the game discloses what differs. This runs at the still's size alone.

use std::hash::{DefaultHasher, Hash, Hasher};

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

/// `house-rules.md`: a private card is seen by nobody else before the showdown, and a folded or
/// uncontested hand stays concealed. The deals are the key's variants, with Calla's cards
/// changed too, and one with another turn and river.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn the_worked_line_looks_the_same_until_the_cards_are_shown() {
    let journey = "the_worked_line_looks_the_same_until_the_cards_are_shown";
    let to_the_end: &[&str] = &[
        "call", "continue", "=80", "bet", "continue", "continue", "continue", "continue",
        "continue", "continue",
    ];
    let line = [AT_88, to_the_end];
    let worked = play(journey, None, &line);
    let rivals = play(journey, Some("rivals-dealt-otherwise"), &line[..]);
    expect_alike(&worked, &rivals, Some("Bram shows"));
    let board = play(journey, Some("another-turn-and-river"), &line[..]);
    expect_alike(&worked, &board, Some("The turn:"));
    // Dorn folded, so his cards are never shown.
    let dorn = play(journey, Some("dorn-dealt-otherwise"), &line[..]);
    expect_alike(&worked, &dorn, None);
}

/// The same after A folds at 88, until Bram and Calla show their cards, and to the very end of
/// a hand that A wins by the folds.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_fold_and_a_win_by_folds_show_nothing_that_was_concealed() {
    let journey = "a_fold_and_a_win_by_folds_show_nothing_that_was_concealed";
    let fold = [AT_88, &["fold", "continue", "continue"]];
    let worked = play(journey, None, &fold);
    let rivals = play(journey, Some("rivals-dealt-otherwise"), &fold);
    expect_alike(&worked, &rivals, None);

    let won: &[&str] = &[
        "most", "bet", "continue", "continue", "continue", "continue", "continue",
    ];
    let won = [&AT_88[..7], won];
    let worked = play(journey, None, &won);
    for hand in ["rivals-dealt-otherwise", "another-turn-and-river"] {
        let other = play(journey, Some(hand), &won);
        expect_alike(&worked, &other, None);
    }
}
