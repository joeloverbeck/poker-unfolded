//! The dealer's deck at the end of their name plate, and the folded and burned cards that lie face down
//! and crosswise under it, where `art/rounds/08-pot-and-movement` has them. The picture counts the cards
//! that are out. It knows neither which they are nor whose they were. For a card that goes under it the deck
//! rises, as `art/rounds/09-under-the-deck` has it. When it does is in [`moving`](crate::moving).

use bevy::prelude::*;
use poker_unfolded::{Event, Seat, Status, View};

use crate::art::Art;
use crate::cards::{self, Pose};
use crate::fading::There;
use crate::lying::{Is, Laid, Looks};
use crate::named::Control;
use crate::paint::{Parent, at};

/// How far the deck rises for a card that goes under it, by which part of its size it grows meanwhile, and how many
/// degrees it turns.
const RISES: f32 = 26.0;
const GROWS: f32 = 0.08;
const TURNS: f32 = -2.0;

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

/// The room that the deck takes where it lies.
pub fn area(button: Seat) -> Rect {
    let (corner, _) = place(button);
    Rect::from_corners(corner, corner + size())
}

/// The room that the cards under the deck take, all but their corners.
pub fn area_under(button: Seat) -> Rect {
    let (_, middle) = place(button);
    Rect::from_center_half_size(middle, Vec2::new(48.0, 38.0))
}

fn size() -> Vec2 {
    Vec2::new(WIDTH, WIDTH * cards::BACK_HEIGHT) + f32::from(CARDS - 1) * APART
}

/// How the deck is seen: how far from its place, how high in the air from 0 to 1, and how much of it.
pub struct Stance {
    pub off: Vec2,
    pub lifted: f32,
    pub there: f32,
}

impl Stance {
    pub const AT_REST: Self = Stance {
        off: Vec2::ZERO,
        lifted: 0.0,
        there: 1.0,
    };

    /// The room that it takes then, if this is where it lies.
    pub fn area(&self, rest: Rect) -> Rect {
        let middle = rest.center() + self.risen();
        Rect::from_center_size(middle, rest.size() * self.scale())
    }

    /// How far it is from where it lies.
    fn risen(&self) -> Vec2 {
        self.off - Vec2::new(0.0, RISES * self.lifted)
    }

    fn scale(&self) -> f32 {
        1.0 + GROWS * self.lifted
    }

    /// How it is moved and turned, and the shadow of its lowest card.
    pub fn seen(&self) -> (UiTransform, BoxShadow) {
        let off = self.risen();
        let turn = UiTransform {
            translation: Val2::px(off.x, off.y),
            scale: Vec2::splat(self.scale()),
            rotation: Rot2::degrees(TURNS * self.lifted),
        };
        let (down, blur) = (5.0 + 30.0 * self.lifted, 10.0 + 16.0 * self.lifted);
        let shadow = cards::shadow_below(&turn, down, blur, 0.6 - 0.16 * self.lifted);
        (turn, BoxShadow(vec![shadow]))
    }
}

/// The lowest card of the deck. Only this one throws a shadow on the table.
#[derive(Component)]
pub struct Lowest;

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
    let size = size();
    let mut deck = parent.spawn((
        at(corner.x, corner.y, size.x, size.y),
        Pickable::IGNORE,
        Control("deck"),
        There(1.0),
    ));
    deck.with_children(|deck| {
        for card in (0..CARDS).rev() {
            let mut drawn = cards::in_the_deck(deck, art, f32::from(card) * APART, WIDTH);
            if card + 1 == CARDS {
                drawn.insert((Lowest, Stance::AT_REST.seen().1));
            } else {
                // A thin dark line parts it from the one below.
                let line = Color::srgba_u8(60, 30, 20, 140);
                drawn.insert(Outline::new(px(1), px(0), line));
            }
        }
    });
    deck
}
