//! How help says that a hand came out: how the shown hands rank and what decides between each and the next,
//! who folded when, and what everybody gained or lost. The quotes are from issue #234 or its spec, #229.

use poker_unfolded::{
    Action, BettingRound, Category, Difference, Evening, Event, Help, Outcome, Rank, Seat,
    ShownHand,
};

use crate::evenings::{after_a_first_hand_with, everyone_folds, four_members, leave, next_hand};
use crate::key_hands::{a_calls, everyone_folds_to_b};
use crate::support::{act, best_five, call_down, key_deal, staged, view, view_after, views};

fn outcome(evening: &Evening) -> Outcome {
    let outcome = |seat| Help::of(&view(evening, seat)).outcome;
    outcome(Seat::A).expect("the hand is over")
}

fn nets(outcome: &Outcome) -> Vec<(Seat, Option<i64>)> {
    let shown = outcome.still_in.iter().map(|it| (it.seat, it.net));
    let folded = outcome.folded.iter().map(|it| (it.seat, Some(it.net)));
    shown.chain(folded).collect()
}

fn hands(outcome: &Outcome) -> Vec<(Seat, ShownHand)> {
    let hands = outcome.still_in.iter();
    hands.map(|it| (it.seat, it.hand.expect("shown"))).collect()
}

fn rank(position: usize, stronger: Rank, weaker: Rank) -> Option<Difference> {
    Some(Difference::Rank {
        position,
        stronger,
        weaker,
    })
}

/// "Two rows with you and Petronella, between them 'Two pair beats a pair', +201 and −200. At the bottom
/// Casimir −1 and Hedvig 0, both folded before the flop."
#[test]
fn the_shown_hands_rank_with_what_decides_between_them() {
    let members = [
        (Seat::A, 200, "J♣ 5♠"),
        (Seat::B, 200, "J♥ T♠"),
        (Seat::C, 200, "9♦ 3♦"),
        (Seat::D, 200, "8♦ 3♠"),
    ];
    let mut evening = staged(Seat::C, &members, "5♥ 2♣ 4♣ A♥ A♠");
    act(&mut evening, Seat::B, Action::Raise { to: 200 });
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Call);

    let outcome = outcome(&evening);
    let two_pair_over_a_pair = Difference::Category {
        stronger: Category::TwoPair,
        weaker: Category::OnePair,
    };
    let expected = [
        (
            Seat::A,
            ShownHand {
                board_alone: false,
                best_five: best_five(Category::TwoPair, "A♥ A♠ 5♠ 5♥ J♣"),
                over_the_next: Some(two_pair_over_a_pair),
            },
        ),
        (
            Seat::B,
            ShownHand {
                board_alone: false,
                best_five: best_five(Category::OnePair, "A♥ A♠ J♥ T♠ 5♥"),
                over_the_next: None,
            },
        ),
    ];
    assert_eq!(hands(&outcome), expected);
    // Whoever folded last stands first, as on the boards of round 8.
    let expected = [
        (Seat::A, Some(201)),
        (Seat::B, Some(-200)),
        (Seat::D, Some(-1)),
        (Seat::C, Some(0)),
    ];
    assert_eq!(nets(&outcome), expected);
    let rounds: Vec<_> = outcome.folded.iter().map(|it| it.round).collect();
    assert_eq!(rounds, [BettingRound::BeforeTheFlop; 2]);
}

/// "The page takes the place of Help's ordinary one from the moment that the cards are shown", and "what somebody
/// gained or lost stands there once the moment on show has it, and never earlier".
///
/// Key, "Settlement": A wins 68 of the side pot and C the other 68, and then B wins 98 with three sixes. The four
/// began with 200, 32, 100 and 200, and end with 168, 98, 68 and 198.
#[test]
fn what_somebody_gained_is_there_once_no_pot_is_left_that_they_could_win() {
    let hand = a_calls(key_deal());
    let mut said: Vec<Option<Vec<_>>> = Vec::new();
    for moment in hand.moments() {
        let view = hand.evening.view_at(Seat::A, moment).unwrap();
        let shown = |event: &Event| matches!(event, Event::Showdown { .. });
        let outcome = Help::of(&view).outcome;
        assert_eq!(outcome.is_some(), view.history.iter().any(shown));
        let nets = outcome.as_ref().map(nets);
        if said.last() != Some(&nets) {
            said.push(nets);
        }
    }
    let all = |b, a, c| {
        let shown = [(Seat::B, b), (Seat::A, a), (Seat::C, c)];
        Some([&shown[..], &[(Seat::D, Some(-2))]].concat())
    };
    let expected = [
        None,
        all(None, None, None),
        // A and C can still win the main pot after they have split the side pot.
        all(Some(66), Some(-32), Some(-32)),
    ];
    assert_eq!(said, expected);
}

/// "The game says how the shown hands rank, with the first difference between each and the next, also between two
/// rivals." It is the hand of `moment-help-two-pots.jpg` of round 8, with the numbers there.
#[test]
fn two_rivals_rank_against_each_other_after_a_fold() {
    let members = [
        (Seat::A, 235, "8♠ 7♠"),
        (Seat::B, 310, "K♦ J♣"),
        (Seat::C, 260, "K♠ Q♣"),
        (Seat::D, 60, "A♥ 9♥"),
    ];
    let mut evening = staged(Seat::D, &members, "K♥ 8♥ 3♠ 5♦ 2♥");
    act(&mut evening, Seat::C, Action::Raise { to: 60 });
    for seat in [Seat::D, Seat::A, Seat::B] {
        act(&mut evening, seat, Action::Call);
    }
    act(&mut evening, Seat::A, Action::Bet { to: 30 });
    act(&mut evening, Seat::B, Action::Call);
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::A, Action::Check);
    act(&mut evening, Seat::B, Action::Bet { to: 50 });
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::A, Action::Fold);
    act(&mut evening, Seat::B, Action::Check);
    act(&mut evening, Seat::C, Action::Check);

    let now = outcome(&evening);
    let expected = [
        (Seat::D, Some(180)),
        (Seat::C, Some(50)),
        (Seat::B, Some(-140)),
        (Seat::A, Some(-90)),
    ];
    assert_eq!(nets(&now), expected);
    assert_eq!(now.folded[0].round, BettingRound::Turn);
    let decided: Vec<_> = hands(&now)
        .iter()
        .map(|(_, hand)| hand.over_the_next)
        .collect();
    let flush_over_a_pair = Difference::Category {
        stronger: Category::Flush,
        weaker: Category::OnePair,
    };
    let queen_over_jack = rank(2, Rank::Queen, Rank::Jack);
    assert_eq!(decided, [Some(flush_over_a_pair), queen_over_jack, None]);

    // Once the side pot has gone, all three can still win the main pot.
    let history = view(&evening, Seat::A).history;
    let side_pot = history.iter().find(|it| matches!(it, Event::PotAwarded(_)));
    let then = view_after(&evening, Seat::A, side_pot.expect("a side pot"));
    let then = nets(&Help::of(&then).outcome.expect("the cards are shown"));
    let main_pot_left = [None, None, None, Some(-90)];
    let known: Vec<_> = then.iter().map(|(_, net)| *net).collect();
    assert_eq!(known, main_pot_left);
}

/// "From the moment [...] that everybody else has folded", with "the winner, the pot and who folded when".
///
/// Author-derived: A has put in the small blind, and C and D nothing. B also gets back the chip that nobody
/// matched.
#[test]
fn when_everybody_else_folds_there_is_a_winner_without_a_hand() {
    let hand = everyone_folds_to_b();
    let folds = |event: &&Event| {
        let Event::Acted { action, .. } = event else {
            return false;
        };
        *action == Action::Fold
    };
    for moment in hand.moments() {
        let view = hand.evening.view_at(Seat::A, moment).unwrap();
        let folded = view.history.iter().filter(folds).count();
        let settled = view.settlement.is_some();
        let outcome = Help::of(&view).outcome;
        assert_eq!(outcome.is_some(), folded == 3);
        let Some(outcome) = outcome else { continue };
        let expected = [
            (Seat::B, settled.then_some(1)),
            (Seat::A, Some(-1)),
            (Seat::D, Some(0)),
            (Seat::C, Some(0)),
        ];
        assert_eq!(nets(&outcome), expected);
        assert_eq!(outcome.still_in[0].hand, None);
    }
}

/// "Nobody calls the big blind (with no small blind)": it goes back, and nobody has gained or lost anything.
#[test]
fn a_big_blind_that_nobody_calls_gains_nothing() {
    let mut evening = after_a_first_hand_with([200; 4], &[Seat::B]);
    next_hand(&mut evening);
    everyone_folds(&mut evening);
    let expected = [(Seat::C, Some(0)), (Seat::A, Some(0)), (Seat::D, Some(0))];
    assert_eq!(nets(&outcome(&evening)), expected);
}

/// "Three tie for a pot with two odd chips", and "all four play the board". Tied hands stand in the order of the
/// seats, and nothing decides between them.
#[test]
fn hands_that_tie_have_nothing_between_them() {
    let members = [
        (Seat::A, 200, "2♥ 3♦"),
        (Seat::B, 200, "4♥ 5♣"),
        (Seat::C, 200, "6♦ 7♥"),
        (Seat::D, 200, "8♦ 9♥"),
    ];
    let mut evening = staged(Seat::D, &members, "A♠ K♠ Q♠ J♠ T♠");
    call_down(&mut evening);
    let now = outcome(&evening);
    let alike: Vec<_> = hands(&now)
        .into_iter()
        .map(|(seat, hand)| (seat, hand.over_the_next))
        .collect();
    let seats = [Seat::A, Seat::B, Seat::C, Seat::D];
    assert_eq!(alike, seats.map(|seat| (seat, None)));
    assert!(hands(&now).iter().all(|(_, hand)| hand.board_alone));
    assert_eq!(nets(&now), seats.map(|seat| (seat, Some(0))));

    // Key, "Settlement": A and C have aces and sixes with the king of the board, below the three sixes of B.
    let hand = a_calls(key_deal());
    let hands = hands(&outcome(&hand.evening));
    let [(Seat::B, sixes), (Seat::A, a), (Seat::C, c)] = &hands[..] else {
        panic!("{hands:?}");
    };
    assert!(sixes.over_the_next.is_some());
    assert_eq!([sixes, a, c].map(|hand| hand.board_alone), [false; 3]);
    assert_eq!((a.over_the_next, c.over_the_next), (None, None));
}

/// A hand comes out alike for whoever asks. Who leaves afterwards has still played it.
#[test]
fn everybody_reads_the_same_outcome_also_once_somebody_has_left() {
    let mut evening = four_members(Seat::A, [200; 4]);
    everyone_folds(&mut evening);
    let before = outcome(&evening);
    let read = |view| Help::of(view).outcome.expect("the hand is over");
    assert!(views(&evening).iter().all(|view| read(view) == before));
    leave(&mut evening, Seat::C);
    assert_eq!(outcome(&evening), before);
}
