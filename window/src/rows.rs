//! The rows of the order of hands in the middle of Help: where each lies on the still, which one a hand has,
//! and whether the rival's hand that a "but" names has a higher one than the owner's. The order is the
//! game's.

use bevy::math::Rect;
use poker_unfolded::{Category, OrderOfHands};
use poker_words::Example;

/// The sides of the rows.
const LEFT: f32 = 1176.0;
pub const RIGHT: f32 = 1896.0;
/// Where the first begins, how high each is, and how far it is from one to the next.
const FIRST: f32 = 590.0;
const HIGH: f32 = 98.0;
pub const NEXT: f32 = 106.0;

/// How round the corners of a row are, and those of one with an outline.
pub const ROUND: f32 = 14.0;
pub const OUTLINED_ROUND: f32 = 20.0;

/// The place of a row, counted from the strongest hand.
pub fn row(place: usize) -> Rect {
    let top = FIRST + NEXT * place as f32;
    Rect::new(LEFT, top, RIGHT, top + HIGH)
}

/// The row of a kind of hand.
pub fn row_of(order: &OrderOfHands, hand: Category) -> usize {
    let mut rows = order.strongest_first.into_iter();
    rows.position(|it| it == hand)
        .expect("every kind of hand has a row")
}

/// The row of the rival's hand that a "but" names, beside that of the owner's hand that the same card makes.
#[derive(Clone, Copy)]
pub enum RivalsRow {
    Higher(usize),
    Same(usize),
}

impl RivalsRow {
    /// None if this hand of the owner's has no "but", or one that names no one hand.
    pub fn beside(yours: &Example, order: &OrderOfHands) -> Option<Self> {
        let rivals = row_of(order, yours.but.as_ref()?.makes?);
        Some(match rivals < row_of(order, yours.makes) {
            true => RivalsRow::Higher(rivals),
            // It would beat the owner's, so it is never in a lower one.
            false => RivalsRow::Same(rivals),
        })
    }
}
