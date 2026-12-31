//! How a hand came out for everybody who was dealt in.

use std::cmp::Reverse;

use super::five_on_the_board;
use crate::best_five::{BestFive, Difference};
use crate::decision::Action;
use crate::settlement::Award;
use crate::table::{BettingRound, Chips, Seat};
use crate::view::{Event, Member, Status, View};

/// How a hand came out. There is an outcome from the moment that the cards are shown, or that everybody but one
/// has folded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Everybody who did not fold. The strongest hand comes first, and those that tie stand in the order of
    /// their seats.
    pub still_in: Vec<StillIn>,
    /// Everybody who folded, the last of them first.
    pub folded: Vec<Folded>,
}

/// A member who did not fold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StillIn {
    pub seat: Seat,
    /// Nothing when everybody else folded, because the cards stay private then.
    pub hand: Option<ShownHand>,
    /// All they got back or won, less all they put in. Nothing while there is still a pot that they could win.
    pub net: Option<i64>,
}

/// A hand among those that were shown, on the complete board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownHand {
    /// The five on the board where they are as good as any.
    pub best_five: BestFive,
    /// Whether they are, so that this member needs neither of their own cards.
    pub board_alone: bool,
    /// What decides between this hand and the next one. Nothing when the two tie, and for the last hand.
    pub over_the_next: Option<Difference>,
}

/// A member who folded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Folded {
    pub seat: Seat,
    /// The betting round in which they did.
    pub round: BettingRound,
    /// Nothing or less than nothing, because nothing comes back to whoever folds.
    pub net: i64,
}

impl Outcome {
    pub(super) fn of(view: &View) -> Option<Outcome> {
        let dealt_in = view.dealt_in();
        let still_in = dealt_in.iter();
        let still_in = still_in.filter(|(_, member)| member.status != Status::Folded);
        let still_in: Vec<(Seat, &Member)> = still_in.map(|(seat, it)| (*seat, *it)).collect();
        let shown = still_in.iter().any(|(_, it)| it.revealed_cards.is_some());
        if !shown && still_in.len() > 1 {
            return None;
        }
        let mut still_in: Vec<StillIn> = still_in
            .into_iter()
            .map(|(seat, member)| StillIn {
                seat,
                hand: ShownHand::of(member, view),
                net: is_settled_for(seat, view).then(|| net(seat, member, view)),
            })
            .collect();
        still_in.sort_by_key(|it| Reverse(it.hand.map(|hand| hand.best_five.strength())));
        for place in 1..still_in.len() {
            let next = still_in[place].hand;
            let hand = still_in[place - 1].hand.as_mut();
            if let Some((hand, next)) = hand.zip(next) {
                hand.over_the_next = hand.best_five.first_difference(&next.best_five);
            }
        }
        let folded = folds(view).into_iter().rev().map(|(seat, round)| Folded {
            seat,
            round,
            net: net(seat, dealt_in[&seat], view),
        });
        Some(Outcome {
            still_in,
            folded: folded.collect(),
        })
    }
}

impl ShownHand {
    fn of(member: &Member, view: &View) -> Option<ShownHand> {
        let every = BestFive::every(member.revealed_cards?, &view.board);
        let on_the_board = five_on_the_board(&every, &view.board);
        Some(ShownHand {
            best_five: *on_the_board.or(every.first())?,
            board_alone: on_the_board.is_some(),
            over_the_next: None,
        })
    }
}

/// Whether nothing in the middle can still go to this member.
fn is_settled_for(seat: Seat, view: &View) -> bool {
    let unmatched = view.unmatched.iter().flat_map(|it| &it.eligible);
    let pots = view.pots.iter().flat_map(|pot| &pot.eligible);
    pots.chain(unmatched).all(|eligible| *eligible != seat)
}

/// What a member put in no longer counts what went back to them.
fn net(seat: Seat, member: &Member, view: &View) -> i64 {
    let awards = view.history.iter().flat_map(|event| match event {
        Event::PotAwarded(awarded) => &awarded.awards[..],
        _ => &[],
    });
    let own = awards.filter(|award: &&Award| award.seat == seat);
    let won: Chips = own.map(|award| award.amount).sum();
    i64::from(won) - i64::from(member.contribution)
}

/// Who folded in which betting round, in the order in which they did.
fn folds(view: &View) -> Vec<(Seat, BettingRound)> {
    let mut now = BettingRound::BeforeTheFlop;
    let mut folds = Vec::new();
    for event in &view.history {
        match event {
            Event::BoardDealt { round, .. } => now = *round,
            Event::Acted {
                seat,
                action: Action::Fold,
                ..
            } => folds.push((*seat, now)),
            _ => {}
        }
    }
    folds
}
