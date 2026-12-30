//! All the cards in the window. The table and Help decide what is shown, where it
//! lies, and which cards count.

use bevy::prelude::*;
use poker_unfolded::{Card, Suit, Unseen};
use poker_words as say;

use crate::art::{self, Art, CORAL, NAVY, TO_COME, TO_COME_EDGE, WHITE};
use crate::named::Control;
use crate::paint::{Parent, at, centred, glow, picture, placed, set, shadow, shape, words};

pub fn covered(parent: &mut Parent, art: &Art, Vec2 { x, y }: Vec2) {
    picture(
        parent,
        at(x, y, SHOWN.width, SHOWN.height),
        art.card_back.clone(),
    );
}

/// How a card is drawn at one size. The pips' numbers are their size and place.
pub struct Face {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    rank: (f32, Vec2),
    small_pip: Option<(f32, Vec2)>,
    pip: (f32, Vec2),
    drop: f32,
}

pub const ON_THE_BOARD: Face = Face {
    width: 193.0,
    height: 270.0,
    radius: 22.0,
    rank: (109.0, Vec2::new(20.0, -14.0)),
    small_pip: Some((50.0, Vec2::new(25.0, 120.0))),
    pip: (107.0, Vec2::new(73.0, 147.0)),
    drop: 12.0,
};

pub const YOURS: Face = Face {
    width: 240.0,
    height: 336.0,
    radius: 27.0,
    rank: (131.0, Vec2::new(23.0, -17.0)),
    small_pip: Some((60.0, Vec2::new(29.0, 144.0))),
    pip: (131.0, Vec2::new(94.0, 188.0)),
    drop: 14.0,
};

/// One of the best five beside the owner's two cards.
pub const BESIDE_YOURS: Face = Face {
    width: 84.0,
    height: 118.0,
    radius: 13.0,
    rank: (51.0, Vec2::new(9.0, -9.0)),
    small_pip: None,
    pip: (42.0, Vec2::new(35.0, 65.0)),
    drop: 0.0,
};

/// A small card on the sheet of Help.
pub const SMALL: Face = Face {
    width: 76.0,
    height: 106.0,
    radius: 12.0,
    rank: (46.0, Vec2::new(8.0, -8.0)),
    small_pip: None,
    pip: (38.0, Vec2::new(32.0, 58.0)),
    drop: 0.0,
};

/// A card that a rival has shown. Covered, it is as large.
pub const SHOWN: Face = Face {
    width: 107.0,
    height: 150.0,
    radius: 16.0,
    rank: (64.0, Vec2::new(12.0, -11.0)),
    small_pip: None,
    pip: (54.0, Vec2::new(45.0, 82.0)),
    drop: 0.0,
};

/// One of the five at the head of Help.
pub const IN_HELP: Face = Face {
    width: 135.0,
    height: 189.0,
    radius: 16.0,
    rank: (76.0, Vec2::new(14.0, -9.0)),
    small_pip: None,
    pip: (76.0, Vec2::new(50.0, 101.0)),
    drop: 0.0,
};

/// The line around a card, and whether it glows.
#[derive(Clone, Copy)]
pub struct Edge {
    pub width: f32,
    pub colour: Color,
    pub glow: f32,
}

pub const fn edge(width: f32, colour: Color) -> Edge {
    Edge {
        width,
        colour,
        glow: 0.0,
    }
}

pub fn card(parent: &mut Parent, art: &Art, x: f32, y: f32, face: &Face, card: Card, edge: Edge) {
    let mut shadows = Vec::new();
    if edge.glow > 0.0 {
        shadows.push(glow(edge.glow, edge.colour));
    }
    if face.drop > 0.0 {
        shadows.push(shadow(8.0, face.drop, Color::BLACK.with_alpha(0.47)));
    }
    let colour = art::suit_colour(card.suit);
    let inside = |(size, at): (f32, Vec2)| (size, at - Vec2::splat(edge.width));
    parent
        .spawn((
            shape(
                self::at(x, y, face.width, face.height),
                face.radius,
                art::WHITE,
                edge.width,
                edge.colour,
            ),
            BoxShadow(shadows),
        ))
        .with_children(|card_face| {
            // Places inside a box count from inside its line.
            let (size, at) = inside(face.rank);
            words(
                card_face,
                at.x,
                at.y,
                set(size, 900, colour),
                poker_words::rank_mark(card.rank),
            );
            for (size, at) in face.small_pip.into_iter().chain([face.pip]).map(inside) {
                picture(
                    card_face,
                    self::at(at.x, at.y, size, size),
                    art.pip(card.suit),
                );
            }
        });
}

pub const CARD: &str = "card on a plate";
pub const NEXT_CARD: &str = "card to come on a plate";
pub const TILE: &str = "tile on a plate";
pub const LARGE_TILE: &str = "large tile on a plate";
pub const PAIR_TILE: &str = "tile of a pair on a plate";
pub const STRUCK: &str = "a suit that does not count";

// ---- Cards that nobody has seen ----

/// How a card that nobody has seen is drawn.
#[derive(Clone, Copy)]
pub enum Form {
    /// Like the other cards on the table.
    Card,
    /// The same for one that is still to come.
    ToCome,
    /// A tile that stands beside a card or among other rows.
    Tile,
    /// A tile of a row that has the panel to itself.
    LargeTile,
    /// A tile of a pair of tiles.
    PairTile,
}

impl Form {
    pub const fn size(self) -> Vec2 {
        match self {
            Form::Card | Form::ToCome => Vec2::new(98.0, 140.0),
            Form::Tile => Vec2::splat(65.0),
            Form::LargeTile => Vec2::splat(78.0),
            Form::PairTile => Vec2::splat(70.0),
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Form::Card => CARD,
            Form::ToCome => NEXT_CARD,
            Form::Tile => TILE,
            Form::LargeTile => LARGE_TILE,
            Form::PairTile => PAIR_TILE,
        }
    }
}

/// A card or a tile in its place, at its full size.
pub struct PlacedCard {
    pub shows: Unseen,
    /// The suits that do not count, of a card of any suit.
    pub struck: Vec<Suit>,
    pub form: Form,
    pub at: Vec2,
    /// How much of its right and of its foot lies under another.
    pub covered: Vec2,
    /// Whether it has room around it to lean.
    pub is_free: bool,
}

impl PlacedCard {
    pub fn leaning(self) -> PlacedCard {
        PlacedCard {
            is_free: true,
            ..self
        }
    }
}

impl PlacedCard {
    /// At this place, which is as large as the scale makes it. What it shows stands in the middle of
    /// what no other card covers.
    pub fn draw(&self, picture: &mut Parent, art: &Art, place: Node, scale: f32, leans: f32) {
        let wide = scale * self.form.size().x;
        let covered = scale * self.covered;
        let place = Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::right(px(covered.x)).with_bottom(px(covered.y)),
            ..centred(place)
        };
        let is_card = matches!(self.form, Form::Card | Form::ToCome);
        let (paper, edge) = match self.form {
            Form::ToCome => (TO_COME, TO_COME_EDGE),
            _ => (WHITE, CORAL),
        };
        let face = shape(place, 0.16 * wide, paper, 0.055 * wide, edge);
        picture
            .spawn((
                face,
                UiTransform::from_rotation(Rot2::degrees(leans)),
                Control(self.form.name()),
            ))
            .with_children(|face| match (self.shows, is_card) {
                (Unseen::Rank(rank), true) => {
                    mark(face, 0.54 * wide, NAVY, say::rank_mark(rank));
                    four_suits(face, art, 0.31 * wide, &self.struck);
                }
                (Unseen::Rank(rank), false) => {
                    mark(face, 0.64 * wide, NAVY, say::rank_mark(rank));
                }
                (Unseen::Card(card), _) => {
                    let (rank, below) = if is_card { (0.54, 0.52) } else { (0.46, 0.36) };
                    let ink = art::suit_colour(card.suit);
                    mark(face, rank * wide, ink, say::rank_mark(card.rank));
                    pip(face, art, below * wide, card.suit);
                }
                (Unseen::Suit(suit), _) => {
                    let (any, below) = if is_card { (0.36, 0.62) } else { (0.34, 0.44) };
                    mark(face, any * wide, NAVY, "any");
                    pip(face, art, below * wide, suit);
                }
            });
    }
}

fn mark(face: &mut Parent, size: f32, ink: Color, mark: &str) {
    placed(face, set(size, 900, ink).line(size), mark);
}

fn pip(face: &mut Parent, art: &Art, size: f32, suit: Suit) {
    let picture = ImageNode::new(art.pip(suit));
    face.spawn((picture, square(size), Pickable::IGNORE));
}

/// A suit that does not count: pale, with a stroke across it.
fn struck_pip(face: &mut Parent, art: &Art, size: f32, suit: Suit) {
    let pale = ImageNode {
        color: WHITE.with_alpha(0.3),
        ..ImageNode::new(art.pip(suit))
    };
    let (long, wide) = (1.15 * size, 0.13 * size);
    let stroke = at(0.5 * (size - long), 0.5 * (size - wide), long, wide);
    face.spawn((pale, square(size), Pickable::IGNORE))
        .with_children(|pip| {
            pip.spawn((
                stroke,
                UiTransform::from_rotation(Rot2::degrees(-45.0)),
                BackgroundColor(NAVY),
                Pickable::IGNORE,
                Control(STRUCK),
            ));
        });
}

fn square(size: f32) -> Node {
    Node {
        width: px(size),
        height: px(size),
        flex_shrink: 0.0,
        ..default()
    }
}

/// Four small suits: a card of its rank in any of them but those that are struck.
fn four_suits(face: &mut Parent, art: &Art, size: f32, struck: &[Suit]) {
    let place = Node {
        width: px(2.12 * size),
        height: px(2.06 * size),
        flex_wrap: FlexWrap::Wrap,
        justify_content: JustifyContent::SpaceBetween,
        align_content: AlignContent::SpaceBetween,
        flex_shrink: 0.0,
        ..default()
    };
    face.spawn((place, Pickable::IGNORE))
        .with_children(|suits| {
            for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
                match struck.contains(&suit) {
                    true => struck_pip(suits, art, size, suit),
                    false => pip(suits, art, size, suit),
                }
            }
        });
}
