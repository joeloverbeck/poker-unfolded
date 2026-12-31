//! The gold edges of the cards on the table: those of the best five that the owner has, or of what has won.

use poker_unfolded::{BestFive, Card, Help, Status, View};
use poker_words::{self as say, YOU};

use crate::art::GOLD;
use crate::cards::{self, Edge, edge};
use crate::lying::Is;

/// The cards with a gold edge, in the order in which the edges come: the rivals', then the board's and yours, each
/// from left to right.
pub struct Gold(Vec<(Is, Edge)>);

/// How wide an edge is on a card that only belongs to a hand and on one that names it, and how far the latter
/// glows.
type Widths = (f32, f32, f32);
const RIVALS: Widths = (3.0, 6.0, 14.0);
const BOARD: Widths = (4.0, 8.0, 22.0);
const YOURS: Widths = (5.0, 9.0, 28.0);

impl Gold {
    /// By what this help knows of the owner's hand.
    pub fn on_the_table(view: &View, help: &Help) -> Self {
        let won = say::winning_fives(view);
        let made = help.made_hand.as_ref().filter(|_| !you_folded(view));
        // Gold marks the cards that won. Where a pot is shared, the winners can use different cards of the board.
        let fives: Vec<_> = match (&won, made) {
            (Some(winners), _) => winners.iter().map(|(seat, five)| (*seat, five)).collect(),
            (None, made) => made.iter().map(|it| (YOU, &it.best_five)).collect(),
        };
        let of = |seat| fives.iter().filter(move |it| it.0 == seat).map(|it| it.1);
        let mut gold = Vec::new();
        let members = view.members.iter().chain(&view.departed);
        for (seat, member) in members.filter(|(seat, _)| **seat != YOU) {
            for (index, card) in member.revealed_cards.into_iter().flatten().enumerate() {
                let edge = playing(of(*seat), card, RIVALS);
                gold.push((Is::Rivals(*seat, index), edge));
            }
        }
        for (index, card) in view.board.iter().enumerate() {
            let edge = playing(fives.iter().map(|it| it.1), *card, BOARD);
            gold.push((Is::Board(index), edge));
        }
        let yours = view.private_cards.filter(|_| !you_folded(view));
        for (index, card) in yours.into_iter().flatten().enumerate() {
            let edge = match (&won, made) {
                // Before the flop both are all there is of a hand.
                (None, None) => edge(YOURS.0, GOLD),
                _ => playing(of(YOU), card, YOURS),
            };
            gold.push((Is::Yours(index), edge));
        }
        gold.retain(|(_, edge)| *edge != cards::PLAIN);
        Gold(gold)
    }

    pub fn edge(&self, card: Is) -> Edge {
        let edges = self.0.iter();
        let mut its = edges.filter(|it| it.0 == card).map(|it| it.1);
        its.next().unwrap_or(cards::PLAIN)
    }

    /// The edges that were not like this before, each with how wide it was then.
    pub fn new_since(&self, before: &Gold) -> impl Iterator<Item = (Is, f32)> {
        let edges = self
            .0
            .iter()
            .map(|(card, edge)| (*card, *edge, before.edge(*card)));
        let new = edges.filter(|(_, edge, before)| edge != before);
        new.map(|(card, _, before)| (card, before.width))
    }
}

/// The edge of a card: thin gold when it is in one of these best fives, and wide with a glow when it is part of
/// what names the hand.
fn playing<'a>(
    fives: impl IntoIterator<Item = &'a BestFive>,
    card: Card,
    (thin, wide, glow): Widths,
) -> Edge {
    let places = fives.into_iter().filter_map(|five| {
        let place = five.cards.iter().position(|playing| *playing == card)?;
        Some(place < say::making(five))
    });
    match places.max() {
        Some(true) => Edge {
            glow,
            ..edge(wide, GOLD)
        },
        Some(false) => edge(thin, GOLD),
        None => cards::PLAIN,
    }
}

pub fn you_folded(view: &View) -> bool {
    view.members[&YOU].status == Status::Folded
}
