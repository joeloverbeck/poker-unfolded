//! The dealer's deck at the end of their name plate, and the folded and burned cards that lie face down
//! and crosswise under it, where `art/rounds/08-pot-and-movement` has them. The picture counts the cards
//! that are out. It knows neither which they are nor whose they were.

use bevy::prelude::*;
use poker_unfolded::{Event, Seat, Status, View};

use crate::art::Art;
use crate::cards::{self, Pose};
use crate::fading::There;
use crate::lying::{Is, Laid, Looks};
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

/// How each card under the deck lies, from the lowest up: two of each member who has folded, also of whoever
/// has left since, and one burned for each time that cards came to the board.
pub fn under_the_deck(view: &View) -> impl Iterator<Item = Pose> {
    let dealt_in = view.members.values().chain(view.departed.values());
    let folded = dealt_in.filter(|member| member.status == Status::Folded);
    let dealt = |event: &&Event| matches!(event, Event::BoardDealt { .. });
    let count = 2 * folded.count() + view.history.iter().filter(dealt).count();
    let (_, middle) = place(view.button);
    let lie = UNDER.into_iter().map(move |(off, turned)| Pose {
        middle: middle + off,
        width: WIDTH,
        turned,
    });
    lie.take(count)
}

/// Where the card on top of the deck lies, from which the next one comes.
pub fn top(button: Seat) -> Pose {
    let (corner, _) = place(button);
    Pose {
        middle: corner + 0.5 * Vec2::new(WIDTH, WIDTH * cards::BACK_HEIGHT),
        width: WIDTH,
        turned: 0.0,
    }
}

/// Where a burned card has left the deck, so that it can slide under it from there. The name of your hand stands
/// below yours.
pub fn beside(button: Seat) -> Pose {
    let (corner, under) = place(button);
    let down = if button == Seat::A { -40.0 } else { 131.0 };
    Pose {
        middle: Vec2::new(under.x, corner.y + down),
        width: WIDTH,
        turned: 90.0,
    }
}

/// The deck of whoever deals. Where nobody sits any more it lies alone.
pub fn deck(parent: &mut Parent, art: &Art, view: &View, laid: &mut Laid) {
    for (index, pose) in under_the_deck(view).enumerate() {
        laid.lay(parent, art, Is::UnderTheDeck(index), Looks::Back(pose));
    }
    let (corner, _) = place(view.button);
    laid.lay(parent, art, Is::Deck, Looks::Deck(corner));
}

/// The deck alone, with its upper left corner here.
pub fn draw<'a>(parent: &'a mut Parent, art: &Art, corner: Vec2) -> EntityCommands<'a> {
    let size = Vec2::new(WIDTH, WIDTH * cards::BACK_HEIGHT) + f32::from(CARDS - 1) * APART;
    let mut deck = parent.spawn((
        at(corner.x, corner.y, size.x, size.y),
        Pickable::IGNORE,
        Control("deck"),
        There(1.0),
    ));
    deck.with_children(|deck| {
        for card in (0..CARDS).rev() {
            cards::in_the_deck(deck, art, f32::from(card) * APART, WIDTH, card + 1 == CARDS);
        }
    });
    deck
}
