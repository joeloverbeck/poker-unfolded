//! What help says while no hand is in progress, and in the hands after the first.
//!
//! All of it is author-derived from "House information boundary" in the rules: the inputs of
//! help are "facts available to them at that moment", also "on a revisit [...] later in the
//! hand or evening".

use std::collections::BTreeMap;

use poker_unfolded::{Action, BetweenHands, Evening, Help, Moment, Seat};

use crate::across_hands::an_evening;
use crate::evenings::{between_hands, four_members, leave, stacks};
use crate::support::{SEATS, act, everything_readable, views};

/// The help of everyone at the table now, by seat. Its text is made as well.
fn help_for_everyone(evening: &Evening) -> BTreeMap<Seat, Help> {
    let helps = views(evening).into_iter().map(|view| {
        let help = Help::of(&view);
        assert!(!help.to_string().is_empty());
        (view.seat, help)
    });
    helps.collect()
}

/// The first hand, up to its last award: A and B show their cards for 200 each, and C and D
/// have folded.
fn a_hand_with_a_showdown(human: Seat) -> Evening {
    let mut evening = four_members(human, [200; 4]);
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Raise { to: 200 });
    act(&mut evening, Seat::B, Action::Call);
    evening
}

/// The first hand, up to its last award: everyone sees the flop, B bets and the others fold.
fn a_hand_won_on_the_flop(human: Seat) -> Evening {
    use Seat::{A, B, C, D};
    let mut evening = four_members(human, [200; 4]);
    for seat in [C, D, A] {
        act(&mut evening, seat, Action::Call);
    }
    for (seat, action) in [
        (B, Action::Check),
        (A, Action::Check),
        (B, Action::Bet { to: 10 }),
        (C, Action::Fold),
        (D, Action::Fold),
        (A, Action::Fold),
    ] {
        act(&mut evening, seat, action);
    }
    evening
}

/// Nothing about the finished hand changes when somebody buys in or leaves: the names, the
/// cards shown, the returns and the awards stay, also those of a member who has left. Only the
/// stacks are those at the table now.
#[test]
fn between_hands_help_keeps_the_finished_hand_and_follows_the_stacks() {
    use Seat::{A, B, C, D};
    // The two who showed their cards leave, or the two who folded, or a winner who showed
    // nothing. A departure does not show those cards.
    let hands = [
        (a_hand_with_a_showdown(C), B, A),
        (a_hand_with_a_showdown(B), C, D),
        (a_hand_won_on_the_flop(C), B, A),
    ];
    for (mut evening, first, second) in hands {
        let at_the_end = help_for_everyone(&evening);
        assert_eq!(at_the_end.len(), 4);
        let nothing_changed_but_the_stacks = |evening: &Evening| {
            let now = help_for_everyone(evening);
            let at_the_table = BTreeMap::from_iter(stacks(evening));
            assert!(now.keys().eq(at_the_table.keys()));
            for (seat, help) in now {
                let stacks = at_the_table.clone();
                let expected = Help {
                    stacks,
                    ..at_the_end[&seat].clone()
                };
                assert_eq!(help, expected, "{seat:?}");
            }
        };
        leave(&mut evening, first);
        nothing_changed_but_the_stacks(&evening);
        if second == D {
            between_hands(&mut evening, A, BetweenHands::Rebuy);
            nothing_changed_but_the_stacks(&evening);
        }
        leave(&mut evening, second);
        nothing_changed_but_the_stacks(&evening);

        // Whoever has left has no view of the table now, and so no help on it.
        for seat in [first, second] {
            assert_eq!(evening.view(seat), None);
        }
    }
}

/// Help reads one view, so a later hand starts without a word on the hands before it or on
/// whoever left after them.
#[test]
fn help_in_a_later_hand_speaks_of_that_hand_only() {
    let evening = an_evening(Seat::A).evening;
    let mut starts = Vec::new();
    for hand in 1..=5 {
        let start = Moment { hand, position: 0 };
        let there = SEATS.into_iter().filter_map(|seat| {
            let help = Help::of(&evening.view_at(seat, start)?);
            assert!(help.returns.is_empty() && help.awarded.is_empty() && help.shown.is_empty());
            Some((seat, help))
        });
        let there: BTreeMap<Seat, Help> = there.collect();
        for help in there.values() {
            assert!(help.names.keys().eq(there.keys()));
            assert!(help.stacks.keys().eq(there.keys()));
        }
        starts.push(there.len());
    }
    // C leaves after the second hand and D after the fourth.
    assert_eq!(starts, [4, 4, 3, 3, 2]);

    // Every moment of the evening has a text for each member who was there.
    for view in everything_readable(&evening) {
        assert!(!Help::of(&view).to_string().is_empty());
    }
}
