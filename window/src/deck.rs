//! The dealer's deck at the end of their name plate, and the folded and burned cards that lie face down
//! and crosswise under it, where `art/rounds/08-pot-and-movement` has them. The picture counts the cards
//! that are out. It knows neither which they are nor whose they were.

use bevy::prelude::*;
use poker_unfolded::{Event, Seat, Status, View};

use crate::art::Art;
use crate::cards;
use crate::named::Control;
use crate::paint::{Parent, at};

/// How wide its cards are, how many of them can be seen, and how far each lies from the one above it.
const WIDTH: f32 = 62.0;
const CARDS: u8 = 6;
const APART: Vec2 = Vec2::new(2.6, 2.2);

/// Where the deck lies when this seat has the button, and from there the middle of the cards under it.
fn place(button: Seat) -> (Vec2, Vec2) {
    let (deck, under) = match button {
        Seat::A => ((34.0, 1354.0), (22.0, 38.0)),
        Seat::B => ((118.0, 1102.0), (13.0, 84.0)),
        Seat::C => ((1274.0, 1032.0), (13.0, 84.0)),
        Seat::D => ((2888.0, 1102.0), (57.0, 84.0)),
    };
    (deck.into(), Vec2::from(deck) + Vec2::from(under))
}

/// How each card under the deck lies, from the lowest up: how far from their middle, and how far it is
/// turned. There are never more than these: whoever wins has not folded, and three cards are burned.
const UNDER: [(Vec2, f32); 9] = [
    (Vec2::new(0.0, 0.0), 83.0),
    (Vec2::new(-5.0, 3.0), 95.0),
    (Vec2::new(4.0, -2.0), 88.0),
    (Vec2::new(-2.0, 4.0), 101.0),
    (Vec2::new(3.0, 1.0), 78.0),
    (Vec2::new(-4.0, -3.0), 93.0),
    (Vec2::new(1.0, 2.0), 98.0),
    (Vec2::new(-3.0, -1.0), 80.0),
    (Vec2::new(5.0, 3.0), 91.0),
];

/// How many cards lie under the deck: two of each member who has folded, also of whoever has left since,
/// and the one that was burned each time before the board got cards.
fn under_the_deck(view: &View) -> usize {
    let dealt_in = view.members.values().chain(view.departed.values());
    let folded = dealt_in.filter(|member| member.status == Status::Folded);
    let dealt = |event: &&Event| matches!(event, Event::BoardDealt { .. });
    2 * folded.count() + view.history.iter().filter(dealt).count()
}

/// The deck of whoever deals. Where nobody sits any more it lies alone.
pub fn deck(parent: &mut Parent, art: &Art, view: &View) {
    let (corner, middle) = place(view.button);
    for (off, turned) in UNDER.into_iter().take(under_the_deck(view)) {
        cards::back(parent, art, middle + off, WIDTH, turned)
            .insert(Control("card under the deck"));
    }
    let size = Vec2::new(WIDTH, WIDTH * cards::BACK_HEIGHT) + f32::from(CARDS - 1) * APART;
    parent
        .spawn((
            at(corner.x, corner.y, size.x, size.y),
            Pickable::IGNORE,
            Control("deck"),
        ))
        .with_children(|deck| {
            for card in (0..CARDS).rev() {
                cards::in_the_deck(deck, art, f32::from(card) * APART, WIDTH, card + 1 == CARDS);
            }
        });
}
