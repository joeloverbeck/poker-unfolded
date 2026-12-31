//! Who can still play for the chips that nobody has matched yet. The first hand and its amounts are those of
//! issues #229 and #232. What the other hands lead to is author-derived from "Ending the
//! hand" in the rules: what goes back is the "excess above the largest opposing contribution".

use poker_unfolded::{Action, Event, Pot, Return, Seat, Unmatched, View};

use crate::support::{act, cost, deciding, staged, view, view_after};

const BOARD: &str = "A♥ J♠ 6♣ K♦ 6♠";

/// The pots without their names, from the main pot up: how much each holds, and who can win it.
fn pots(view: &View) -> Vec<(u32, Vec<Seat>)> {
    let pots = view.pots.iter();
    pots.map(
        |Pot {
             amount, eligible, ..
         }| (*amount, eligible.clone()),
    )
    .collect()
}

fn unmatched(seat: Seat, amount: u32, eligible: &[Seat]) -> Option<Unmatched> {
    let eligible = eligible.to_vec();
    Some(Unmatched {
        seat,
        amount,
        eligible,
    })
}

/// "Somebody is all-in for 40, somebody for 100, and Petronella has raised beyond both. I have 100 in. Three
/// pots at my decision: 160 without faces, 180 with three and 60 with two." And: "The same, and I fold. Her 60
/// go back and are nobody's winnings."
#[test]
fn whoever_is_all_in_can_no_longer_play_for_chips_above_their_own() {
    use Seat::{A, B, C, D};
    let members = [
        (A, 230, "8♠ 7♠"),
        (B, 300, "Q♥ Q♦"),
        (C, 100, "A♦ 8♣"),
        (D, 40, "7♣ 2♠"),
    ];
    let mut evening = staged(C, &members, BOARD);
    // C deals, so D and A post the blinds.
    act(&mut evening, B, Action::Raise { to: 100 });
    // Nobody is all-in yet, so everybody can play for all of it.
    let raised = view(&evening, A);
    assert_eq!(pots(&raised), [(5, vec![A, B, C, D])]);
    assert_eq!(raised.unmatched, unmatched(B, 98, &[A, B, C, D]));
    act(&mut evening, C, Action::Call);
    act(&mut evening, D, Action::Call);
    act(&mut evening, A, Action::Call);
    assert_eq!(view(&evening, A).unmatched, None);
    act(&mut evening, A, Action::Check);
    act(&mut evening, B, Action::Bet { to: 60 });

    assert_eq!(deciding(&evening), Some(A));
    let three = [(160, vec![A, B, C, D]), (180, vec![A, B, C])];
    let yours = view(&evening, A);
    assert_eq!(pots(&yours), three);
    assert_eq!(yours.unmatched, unmatched(B, 60, &[A, B]));
    // It is the same for everybody.
    assert_eq!(view(&evening, D).unmatched, yours.unmatched);

    act(&mut evening, A, Action::Fold);
    let fold = Event::Acted {
        seat: A,
        action: Action::Fold,
        cost: cost(0, 0, 0, 130),
    };
    let folded = view_after(&evening, A, &fold);
    assert_eq!(folded.unmatched, unmatched(B, 60, &[B]));
    let returned = Event::Returned(Return {
        seat: B,
        amount: 60,
    });
    let back = view_after(&evening, A, &returned);
    assert_eq!(back.unmatched, None);
    assert_eq!(pots(&back), [(160, vec![B, C, D]), (180, vec![B, C])]);
}

/// Issue #232: "Chips that somebody who is all-in can't win lie apart from the moment they are bet." Here the
/// small blind is all that A has, so the big blind's second chip is for the others alone.
#[test]
fn a_blind_can_be_too_short_to_play_for_the_other_one() {
    use Seat::{A, B, C, D};
    for (stack, can_play) in [(1, vec![B, C, D]), (20, vec![A, B, C, D])] {
        let members = [
            (A, stack, "A♣ 9♦"),
            (B, 20, "6♥ 5♥"),
            (C, 20, "A♦ 8♣"),
            (D, 20, "7♣ 2♠"),
        ];
        let evening = staged(D, &members, BOARD);
        let posted = view(&evening, D);
        assert_eq!(pots(&posted), [(2, vec![A, B, C, D])]);
        assert_eq!(posted.unmatched, unmatched(B, 1, &can_play), "{stack}");
    }
}

/// Issue #232: "The game says who can still play for the chips that nobody has matched yet." Calla has matched 60
/// of the 100, and all that A has is 30. A can still call, but not for any of the other 40.
#[test]
fn a_stack_that_ends_below_what_is_matched_cannot_play_for_the_rest() {
    use Seat::{A, B, C, D};
    for (stack, can_play) in [(30, vec![B]), (60, vec![B]), (61, vec![A, B])] {
        let members = [
            (A, stack, "8♠ 7♠"),
            (B, 200, "Q♥ Q♦"),
            (C, 60, "A♦ 8♣"),
            (D, 200, "7♣ 2♠"),
        ];
        // C deals, so D and A post the blinds.
        let mut evening = staged(C, &members, BOARD);
        act(&mut evening, B, Action::Raise { to: 100 });
        assert_eq!(view(&evening, A).unmatched, unmatched(B, 98, &[A, B, C, D]));
        act(&mut evening, C, Action::Call);
        act(&mut evening, D, Action::Fold);
        assert_eq!(deciding(&evening), Some(A));
        let yours = view(&evening, A);
        assert_eq!(yours.unmatched, unmatched(B, 40, &can_play), "{stack}");
    }
}
