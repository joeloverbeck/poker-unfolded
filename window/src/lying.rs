//! What lies on the table: the cards, the deck and the pots with their chips. Each of them is kept from one
//! picture to the next for as long as it lies there and looks the same, so that it can move. The plates, the
//! words and everything else around them are drawn afresh. Of a card on its way it lays what can be seen by then,
//! so nothing that lies there knows its card while its back shows.

use std::sync::Arc;

use bevy::prelude::*;
use poker_unfolded::{Card, Seat, View};
use poker_words::YOU;

use crate::art::Art;
use crate::cards::{self, Edge, Face, Pose, Slant};
use crate::deck;
use crate::moving::{Before, Movement, Seen};
use crate::named::Control;
use crate::paint::Parent;
use crate::pot::{self, OnShow};
use crate::tossed;
use crate::tossing::Tossing;

/// Which thing on the table it is. What there are several of is counted from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Is {
    /// A card beside a rival's name.
    Rivals(Seat, usize),
    Board(usize),
    Yours(usize),
    /// A card face down where the name of your hand was, once you have folded.
    Folded(usize),
    /// From the lowest up.
    UnderTheDeck(usize),
    Deck,
    /// From the farthest to the nearest.
    Pot(usize),
    /// While chips are on their way, from the main pot up.
    PotOnItsWay(usize),
    /// Under the chips in the air.
    Shadows,
    /// A card of the last hand, on its way to the deck.
    Gathered(usize),
}

impl Is {
    /// This one of the cards of whoever sits here.
    pub fn held_by(seat: Seat, index: usize) -> Self {
        match seat {
            YOU => Is::Yours(index),
            _ => Is::Rivals(seat, index),
        }
    }
}

/// How it lies there at rest, with all that can be seen of it.
#[derive(Clone, PartialEq)]
pub enum Looks {
    /// A card face down. It doesn't say which one it is.
    Back(Pose),
    Card {
        corner: Vec2,
        face: &'static Face,
        card: Card,
        edge: Edge,
        dimmed: bool,
    },
    /// The deck, by its upper left corner.
    Deck(Vec2),
    Pot(OnShow),
    /// All that moves with the chips of one event.
    OnTheirWay(Arc<Tossing>),
}

impl Looks {
    /// Where a card lies.
    pub fn pose(&self) -> Option<Pose> {
        match self {
            Looks::Back(pose) => Some(*pose),
            Looks::Card { corner, face, .. } => Some(face.pose(*corner)),
            _ => None,
        }
    }
}

/// A thing that lies on the table, or a card on its way there.
#[derive(Component, Clone, PartialEq)]
pub struct Lies {
    pub is: Is,
    pub looks: Looks,
}

impl Lies {
    fn draw(&self, parent: &mut Parent, art: &Art) -> Entity {
        let mut thing = match &self.looks {
            Looks::Back(pose) => {
                let name = match self.is {
                    Is::UnderTheDeck(_) => "card under the deck",
                    Is::Folded(_) => "folded card",
                    Is::Rivals(..) => "covered card",
                    Is::Yours(_) => "your covered card",
                    Is::Board(_) => "covered board card",
                    Is::Gathered(_) => "gathered card",
                    _ => unreachable!("nothing else is seen face down"),
                };
                let mut back = cards::back(parent, art, *pose);
                back.insert(Control(name));
                back
            }
            Looks::Card {
                corner: Vec2 { x, y },
                face,
                card,
                edge,
                dimmed,
            } => {
                let mut drawn = cards::card(parent, art, *x, *y, face, *card, *edge);
                let name = match self.is {
                    Is::Gathered(_) => "gathered card",
                    _ => "card face up",
                };
                drawn.insert((Control(name), Slant::default()));
                if *dimmed {
                    cards::dim(&mut drawn, face);
                }
                drawn
            }
            Looks::Deck(corner) => deck::draw(parent, art, *corner),
            Looks::Pot(on_show) => pot::stand(parent, art, on_show.name(), on_show),
            Looks::OnTheirWay(tossing) => match self.is {
                Is::PotOnItsWay(pot) => tossed::stand(parent, art, tossing, pot),
                _ => tossed::shadows(parent),
            },
        };
        thing.insert(self.clone()).id()
    }
}

/// What lay on the table in the last picture and has not been laid there again yet, and what moves there now.
/// The picture of the table on the sheet and the cards over Help's veil keep nothing, and nothing moves in them.
#[derive(Default)]
pub struct Laid<'a> {
    before: Vec<(Entity, &'a Lies)>,
    movement: Option<&'a Movement>,
}

impl<'a> Laid<'a> {
    pub fn moving(movement: Option<&'a Movement>) -> Self {
        Laid {
            movement,
            ..default()
        }
    }

    pub fn lay_before(&mut self, thing: Entity, lies: &'a Lies) {
        self.before.push((thing, lies));
    }

    /// Lays this on the table, over everything that has been drawn before it. A card in the air shows no more
    /// than can be seen of it, and passes in front of everything in the window.
    pub fn lay(&mut self, parent: &mut Parent, art: &Art, is: Is, looks: Looks) {
        let looks = match self.seen(is) {
            Seen::Nothing => return,
            Seen::Back => Looks::Back(looks.pose().expect("a card")),
            Seen::Face | Seen::Lies => looks,
        };
        let lies = Lies { is, looks };
        let thing = match self.before.iter().position(|(_, it)| **it == lies) {
            Some(index) => {
                let (thing, _) = self.before.swap_remove(index);
                let table = parent.target_entity();
                // The last one that is put there lies on top.
                parent.commands().entity(table).add_child(thing);
                thing
            }
            None => lies.draw(parent, art),
        };
        let mut commands = parent.commands();
        let mut thing = commands.entity(thing);
        match self.movement.and_then(|it| it.in_front(is)) {
            Some(place) => thing.insert(GlobalZIndex(1 + place as i32)),
            None => thing.remove::<GlobalZIndex>(),
        };
    }

    fn seen(&self, card: Is) -> Seen {
        self.movement.map_or(Seen::Lies, |it| it.seen(card))
    }

    /// Whether this card is still to come to its place.
    pub fn is_to_come(&self, card: Is) -> bool {
        self.seen(card) != Seen::Lies
    }

    /// The chips that are on their way.
    pub fn tossing(&self) -> Option<&'a Arc<Tossing>> {
        self.movement?.tossing()
    }

    /// What was known before a card or a pot that is still on its way.
    pub fn before(&self) -> Option<&'a Before> {
        self.movement?.before()
    }

    /// What the owner saw before the event, while something moves for it.
    pub fn was(&self) -> Option<&'a View> {
        Some(self.movement?.was())
    }

    /// The cards of the last hand, which go to the deck.
    pub fn gathered(&self) -> &'a [Looks] {
        self.movement.map_or(&[], |it| it.gathered())
    }

    /// Whatever has not been laid there again is gone.
    pub fn gone(self) -> impl Iterator<Item = Entity> {
        self.before.into_iter().map(|(thing, _)| thing)
    }
}
