//! Help as plain text. No test here compares a sentence: the wording is the window's to settle.
//! These read the text for what it must never hold.

use std::collections::{BTreeMap, BTreeSet};

use poker_unfolded::{BettingRound, Choice, Help, PotTotal, Seat, Standing, View};

use crate::evenings::c_faces_an_all_in_call;
use crate::key_hands::{a_holding, everyone_folds_to_b, help_on, key_hands};
use crate::support::{SEATS, everything_readable, numbers_in, view};

/// Every view of the key's hands, and of one that everybody folds to B.
fn every_view() -> Vec<View> {
    let mut hands = key_hands();
    hands.push(everyone_folds_to_b());
    let views = hands.iter().map(|hand| everything_readable(&hand.evening));
    views.flatten().collect()
}

/// #22: help holds no "counts of cards or holdings". Without the chips on the table all that the
/// text still tells is about the cards, and it has no number in it at all.
#[test]
fn the_text_about_the_cards_holds_no_number() {
    let own_and_board = [
        ("A♥ 9♥", "K♥ 4♥ 7♠ 2♣ 2♦"),
        ("9♥ 4♣", "K♥ 8♥ 3♥ 2♥ 9♣"),
        ("A♣ Q♦", "A♥ K♠ K♣ 2♦ Q♥"),
        ("2♥ 3♦", "A♠ K♠ Q♠ J♠ T♠"),
    ];
    let mut helps: Vec<Help> = every_view().iter().map(Help::of).collect();
    for (own, board) in own_and_board {
        let hand = a_holding(own, board);
        for round in [BettingRound::Flop, BettingRound::Turn, BettingRound::River] {
            helps.extend(SEATS.map(|seat| help_on(&hand, seat, round)));
        }
    }
    for help in helps {
        let without_chips = Help {
            pot: PotTotal {
                earlier_rounds: 0,
                this_round: 0,
            },
            stacks: BTreeMap::new(),
            returns: vec![],
            awarded: vec![],
            ..help
        };
        let text = without_chips.to_string();
        assert_eq!(numbers_in(&text), BTreeSet::new(), "{text}");
    }
}

/// Someone who calls all-in while others can still add to what they could win is told so, and
/// told who. Without that fact the text does not mention them there.
#[test]
fn the_text_says_who_can_still_add_to_what_an_all_in_call_could_win() {
    let evening = c_faces_an_all_in_call();
    let help = Help::of(&view(&evening, Seat::C));
    let mut final_amount = help.clone();
    let Standing::InTheHand {
        choices: Some(choices),
    } = &mut final_amount.standing
    else {
        panic!("C decides");
    };
    let Choice::Offered(call) = &mut choices.call else {
        panic!("C can call");
    };
    let can_still_add = &mut call.whole_stack.as_mut().unwrap().can_still_add;
    assert_eq!(std::mem::take(can_still_add), [Seat::D, Seat::A]);

    let mentions = |help: &Help, name: &str| help.to_string().matches(name).count();
    for name in ["Member D", "Member A"] {
        assert_eq!(mentions(&final_amount, name), 0);
        assert_eq!(mentions(&help, name), 1);
    }
}

/// Every other number in the text is a number of chips that the member's view shows.
#[test]
fn the_text_holds_no_number_that_the_view_does_not_show() {
    for view in every_view() {
        let text = Help::of(&view).to_string();
        let mut shown = numbers_in(&format!("{view:?}"));
        shown.insert(view.pot.total());
        assert!(numbers_in(&text).is_subset(&shown), "{text}");
    }
}

/// #22: "no odds, percentages, [...] grades, suggested actions or suggested sizes". A list of
/// words cannot prove that. It only catches the plainest ways to break it.
#[test]
fn the_text_uses_no_word_of_odds_or_advice() {
    let never = [
        "%",
        "percent",
        "odds",
        "chance",
        "probab",
        "likely",
        "outs",
        "should",
        "recommend",
        "advise",
        "suggest",
        "try ",
    ];
    for view in every_view() {
        let text = Help::of(&view).to_string().to_lowercase();
        for word in never {
            assert!(!text.contains(word), "{word:?} in {text}");
        }
    }
}
