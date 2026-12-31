//! What lies on the table: the cards, the deck and the pots with their chips. Each of them is kept from one
//! picture to the next for as long as it lies there and looks the same, so that it can move. The plates, the
//! words and everything else around them are drawn afresh.

use bevy::prelude::*;
use poker_unfolded::{Card, Seat};

use crate::art::Art;
use crate::cards::{self, Edge, Face, Pose};
use crate::deck;
use crate::named::Control;
use crate::paint::Parent;
use crate::pot::{self, OnShow};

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
}

/// A thing that lies on the table.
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
                    _ => unreachable!("nothing else lies face down"),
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
                if *dimmed {
                    cards::dim(&mut drawn, face);
                }
                drawn
            }
            Looks::Deck(corner) => deck::draw(parent, art, *corner),
            Looks::Pot(on_show) => pot::stand(parent, art, on_show.name(), on_show),
        };
        thing.insert(self.clone()).id()
    }
}

/// What lay on the table in the last picture and has not been laid there again yet. The picture of the table
/// on the sheet and the cards over Help's veil keep nothing.
#[derive(Default)]
pub struct Laid<'a>(Vec<(Entity, &'a Lies)>);

impl<'a> Laid<'a> {
    pub fn lay_before(&mut self, thing: Entity, lies: &'a Lies) {
        self.0.push((thing, lies));
    }

    /// Lays this on the table, over everything that has been drawn before it.
    pub fn lay(&mut self, parent: &mut Parent, art: &Art, is: Is, looks: Looks) {
        let lies = Lies { is, looks };
        match self.0.iter().position(|(_, it)| **it == lies) {
            Some(index) => {
                let (thing, _) = self.0.swap_remove(index);
                let table = parent.target_entity();
                // The last one that is put there lies on top.
                parent.commands().entity(table).add_child(thing);
            }
            None => drop(lies.draw(parent, art)),
        }
    }

    /// Whatever has not been laid there again is gone.
    pub fn gone(self) -> impl Iterator<Item = Entity> {
        self.0.into_iter().map(|(thing, _)| thing)
    }
}
