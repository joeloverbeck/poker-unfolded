//! All the cards in the window. The table and Help decide what is shown, where it
//! lies, and which cards count.

use std::collections::BTreeMap;
use std::f32::consts::PI;

use bevy::math::Affine2;
use bevy::prelude::*;
use bevy::text::{EditableTextSystems, FontWeight, LineHeight};
use bevy::ui::{UiGlobalTransform, UiSystems};
use poker_unfolded::{Card, Category, Rank, Suit, Unseen};
use poker_words as say;

use crate::art::{self, Art, GOLD, NAVY, PAPER, TO_COME_EDGE, WHITE};
use crate::named::Control;
use crate::outlined;
use crate::paint::{Parent, at, centred, covering, glow, picture, placed, set, shadow, shape};
use crate::play::Table;

macro_rules! painting {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../art/rounds/05-overhaul/elements/cards/",
            $name,
            ".png"
        ))
    };
}

/// The deck comes out at the first deal or when Help needs its suits.
/// Only the owner's cards and the board need an adventurer, and in Help the cards that were shown.
pub fn unpack(table: Res<Table>, mut art: ResMut<Art>, mut images: ResMut<Assets<Image>>) {
    if !table.is_changed() || table.hall().is_some() || (table.is_arriving() && !table.help_open) {
        return;
    }
    let deck = art.cards.get_or_insert_with(|| Pictures::new(&mut images));
    let view = table.view();
    let outcome = table.help().outcome.iter().filter(|_| table.help_open);
    let hands = outcome.flat_map(|it| &it.still_in);
    let shown = hands.filter_map(|it| it.hand.as_ref());
    let shown = shown.flat_map(|hand| &hand.best_five.cards);
    let yours = view.private_cards.iter().flatten();
    for &card in yours.chain(&view.board).chain(shown) {
        if let Some((bytes, height)) = adventurer(card) {
            deck.figures.entry(card).or_insert_with(|| {
                let (image, size) = art::picture_with_size(&mut images, bytes, "adventurer");
                Figure {
                    image,
                    height,
                    aspect: size.x as f32 / size.y as f32,
                }
            });
        }
    }
}

struct Figure {
    image: Handle<Image>,
    height: f32,
    aspect: f32,
}

// The height of each adventurer as a fraction of the card's, from round 5, "Places".
fn adventurer(card: Card) -> Option<(&'static [u8], f32)> {
    use Rank::{Jack, King, Queen};
    use Suit::{Clubs, Diamonds, Hearts, Spades};
    macro_rules! figure {
        ($name:literal, $height:literal) => {
            (painting!($name).as_slice(), $height)
        };
    }
    Some(match (card.suit, card.rank) {
        (Hearts, King) => figure!("king-of-hearts", 0.872),
        (Hearts, Queen) => figure!("queen-of-hearts", 0.899),
        (Hearts, Jack) => figure!("jack-of-hearts", 0.917),
        (Spades, King) => figure!("king-of-spades", 0.908),
        (Spades, Queen) => figure!("queen-of-spades", 0.890),
        (Spades, Jack) => figure!("jack-of-spades", 0.890),
        (Clubs, King) => figure!("king-of-clubs", 0.792),
        (Clubs, Queen) => figure!("queen-of-clubs", 0.836),
        (Clubs, Jack) => figure!("jack-of-clubs", 0.854),
        (Diamonds, King) => figure!("king-of-diamonds", 0.908),
        (Diamonds, Queen) => figure!("queen-of-diamonds", 0.854),
        (Diamonds, Jack) => figure!("jack-of-diamonds", 0.818),
        _ => return None,
    })
}

/// The pictures that every card is put together from.
pub struct Pictures {
    front: Handle<Image>,
    back: Handle<Image>,
    pips: BTreeMap<Suit, Handle<Image>>,
    figures: BTreeMap<Card, Figure>,
}

impl Pictures {
    fn new(images: &mut Assets<Image>) -> Self {
        macro_rules! part {
            ($name:literal) => {
                art::picture(images, painting!($name), $name)
            };
        }
        Self {
            front: part!("front"),
            back: part!("back"),
            pips: BTreeMap::from([
                (Suit::Clubs, part!("club")),
                (Suit::Diamonds, part!("diamond")),
                (Suit::Hearts, part!("heart")),
                (Suit::Spades, part!("spade")),
            ]),
            figures: BTreeMap::new(),
        }
    }

    #[cfg(any(test, feature = "undrawn"))]
    fn all(&self) -> impl Iterator<Item = &Handle<Image>> {
        self.pips
            .values()
            .chain([&self.front, &self.back])
            .chain(self.figures.values().map(|figure| &figure.image))
    }
}

impl Art {
    fn cards(&self) -> &Pictures {
        self.cards
            .as_ref()
            .expect("the deck is out before a card is drawn")
    }

    pub fn pip(&self, suit: Suit) -> Handle<Image> {
        self.cards().pips[&suit].clone()
    }

    #[cfg(any(test, feature = "undrawn"))]
    pub fn is_card_back(&self, image: &Handle<Image>) -> bool {
        self.cards.as_ref().is_some_and(|it| it.back == *image)
    }

    #[cfg(any(test, feature = "undrawn"))]
    pub fn card_pictures(&self) -> impl Iterator<Item = &Handle<Image>> {
        self.cards.iter().flat_map(Pictures::all)
    }
}

fn ink(suit: Suit) -> Color {
    match suit {
        Suit::Clubs => Color::srgb_u8(0x1a, 0x6e, 0x3d),
        Suit::Diamonds => Color::srgb_u8(0x24, 0x70, 0xc4),
        Suit::Hearts => Color::srgb_u8(0xde, 0x44, 0x25),
        Suit::Spades => Color::srgb_u8(0x17, 0x19, 0x24),
    }
}

/// How high a card's back is, of its width.
pub const BACK_HEIGHT: f32 = 1.4;

/// Where the middle of a card is, how wide it is, and by how many degrees it is turned clockwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub middle: Vec2,
    pub width: f32,
    pub turned: f32,
}

impl Pose {
    /// The room that the card takes, which is more than its size where it is turned.
    pub fn room(&self) -> Rect {
        let turned = Vec2::from_angle(self.turned.to_radians()).abs();
        let size = Vec2::new(self.width, self.width * BACK_HEIGHT);
        let size = Vec2::new(size.dot(turned), size.dot(turned.yx()));
        Rect::from_center_size(self.middle, size)
    }
}

/// How a card is at one moment: where, how far it is lifted off the table, and how far it has turned over, both
/// from 0 to 1.
#[derive(Clone, Copy)]
pub struct Stance {
    pub pose: Pose,
    pub lifted: f32,
    pub over: f32,
}

/// How far down the right side of a card has come for each pixel of its width, while it turns over. Bevy's own
/// transform has nothing for that.
#[derive(Component, Clone, Copy, Default, PartialEq)]
pub struct Slant(f32);

/// Slants what turns over, once Bevy has laid it out. It lays all of it out afresh for every picture.
fn slant(
    cards: Query<(Entity, &Slant)>,
    parts: Query<&Children>,
    mut places: Query<&mut UiGlobalTransform>,
) {
    for (card, slant) in cards.iter().filter(|(_, slant)| slant.0 != 0.0) {
        let Ok(place) = places.get(card).map(|it| it.affine()) else {
            continue;
        };
        let slants = Mat2::from_cols(Vec2::new(1.0, slant.0), Vec2::Y);
        let slanted = place * Affine2::from_mat2(slants) * place.inverse();
        for part in std::iter::once(card).chain(parts.iter_descendants(card)) {
            if let Ok(mut part) = places.get_mut(part) {
                *part = (slanted * part.affine()).into();
            }
        }
    }
}

pub fn add(app: &mut App) {
    // The field for text looks at where it is itself in the meantime.
    let slant = slant.after(UiSystems::Layout).after(EditableTextSystems);
    app.add_systems(PostUpdate, slant.before(UiSystems::PostLayout));
}

/// A card face down. There is deliberately no card argument, here or in [`Looks::Back`], through which the table
/// lays them. Every back is the same picture.
///
/// [`Looks::Back`]: crate::lying::Looks::Back
pub fn back<'a>(parent: &'a mut Parent, art: &Art, pose: Pose) -> EntityCommands<'a> {
    let exactly_there = LayoutConfig {
        use_rounding: false,
    };
    let picture = ImageNode::new(art.cards().back.clone());
    let stance = Stance::at_rest(pose);
    let there = (stance.node_of_a_back(), stance.back(), stance.slant());
    parent.spawn((there, picture, exactly_there, Pickable::IGNORE))
}

impl Stance {
    pub fn at_rest(pose: Pose) -> Self {
        Stance {
            pose,
            lifted: 0.0,
            over: 0.0,
        }
    }

    /// The node of a card face down that is here.
    pub fn node_of_a_back(&self) -> Node {
        let Pose { middle, width, .. } = self.pose;
        let size = Vec2::new(width, width * BACK_HEIGHT);
        of_a_back(middle - 0.5 * size, width)
    }

    /// How that node is turned, and its shadow.
    pub fn back(&self) -> (UiTransform, BoxShadow) {
        let turn = UiTransform {
            scale: self.scale(),
            ..UiTransform::from_rotation(Rot2::degrees(self.pose.turned))
        };
        let shadow = self.shadow(&turn, 4.0, 8.0, 0.5);
        (turn, BoxShadow(vec![shadow]))
    }

    /// How a card face up that lies here at rest is moved and turned to where it is now, with its shadow and the
    /// light of its edge.
    pub fn face(
        &self,
        rest: &Pose,
        face: &Face,
        edge: Edge,
        gilding: Gilding,
    ) -> (UiTransform, BoxShadow) {
        let Vec2 { x, y } = self.pose.middle - rest.middle;
        let turn = UiTransform {
            translation: Val2::px(x, y),
            scale: self.pose.width / rest.width * self.scale(),
            rotation: Rot2::degrees(self.pose.turned),
        };
        let mut around = Vec::new();
        if gilding.light > 0.0 {
            let light = Color::srgb_u8(0xff, 0xd6, 0x6e).with_alpha(0.5 * gilding.light);
            around.push(shadow(0.0, 0.7 * (edge.glow + 34.0 * gilding.light), light));
        }
        let glows = gilding.from.glow.lerp(edge.glow, gilding.far);
        if glows > 0.0 {
            around.push(glow(glows, edge.colour));
        }
        // The small ones throw none once they lie.
        let strength = if face.drop > 0.0 { 1.0 } else { self.lifted };
        if strength > 0.0 {
            around.push(self.shadow(&turn, 8.0, face.drop, 0.47 * strength));
        }
        (turn, BoxShadow(around))
    }

    /// As it turns over it gets narrow, and a little larger, since it comes nearer.
    fn scale(&self) -> Vec2 {
        let nearer = 1.0 + 0.05 * (PI * self.over).sin();
        let narrow = (PI * self.over).cos().abs().max(0.03);
        nearer * Vec2::new(narrow, 1.0)
    }

    /// Seven degrees at the most, down on the right while its back shows and up while its face does.
    pub fn slant(&self) -> Slant {
        let degrees = 7.0 * (PI * self.over).sin();
        Slant(degrees.to_radians().tan() * (PI * self.over).cos())
    }

    /// Its shadow at rest falls so far down and is so soft and strong. The higher the card is, the farther down
    /// it falls, and the softer.
    fn shadow(&self, turn: &UiTransform, down: f32, blur: f32, strength: f32) -> ShadowStyle {
        let (down, blur) = (down + 18.0 * self.lifted, blur + 12.0 * self.lifted);
        shadow_below(turn, down, blur, strength)
    }
}

/// The shadow of something that is turned and scaled like this. It turns with it, and still falls straight down.
pub fn shadow_below(turn: &UiTransform, down: f32, blur: f32, strength: f32) -> ShadowStyle {
    let down = turn.rotation.inverse() * Vec2::new(0.0, down) / turn.scale;
    ShadowStyle {
        x_offset: px(down.x),
        y_offset: px(down.y),
        ..shadow(0.0, blur, Color::BLACK.with_alpha(strength))
    }
}

/// How the two cards of a rival lie side by side around this middle, a little turned away from each other.
pub fn covered(middle: Vec2) -> [Pose; 2] {
    const WIDTH: f32 = 70.0;
    [-1.0, 1.0].map(|side| Pose {
        middle: middle + Vec2::new(0.32 * WIDTH * side, 0.0),
        width: WIDTH,
        turned: 9.0 * side,
    })
}

/// One card of a deck, seen from above.
pub fn in_the_deck<'a>(
    deck: &'a mut Parent,
    art: &Art,
    corner: Vec2,
    width: f32,
) -> EntityCommands<'a> {
    let picture = ImageNode::new(art.cards().back.clone());
    deck.spawn((of_a_back(corner, width), picture, Pickable::IGNORE))
}

/// The node of a back with its upper left corner here.
fn of_a_back(corner: Vec2, width: f32) -> Node {
    Node {
        border_radius: BorderRadius::all(px(0.08 * width)),
        ..at(corner.x, corner.y, width, width * BACK_HEIGHT)
    }
}

/// Face-up cards on the table and on the sheet. The cards on Help's panels
/// have less space, sometimes only part of a square (see PlacedCard).
#[derive(PartialEq)]
pub struct Face {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    illustrated: bool,
    drop: f32,
}

pub const ON_THE_BOARD: Face = Face {
    width: 193.0,
    height: 270.0,
    radius: 16.0,
    illustrated: true,
    drop: 12.0,
};

pub const YOURS: Face = Face {
    width: 240.0,
    height: 336.0,
    radius: 19.0,
    illustrated: true,
    drop: 14.0,
};

pub const IN_HELP: Face = Face {
    width: 135.0,
    height: 189.0,
    radius: 11.0,
    illustrated: true,
    drop: 0.0,
};

/// In a row of Help once a hand has come out, by how many hands were shown.
pub static OF_TWO_HANDS: Face = in_a_row(188.0);
pub static OF_THREE_HANDS: Face = in_a_row(146.0);
pub static OF_FOUR_HANDS: Face = Face {
    illustrated: false,
    ..in_a_row(128.0)
};

impl Face {
    /// Where one lies whose upper left corner is here.
    pub fn pose(&self, corner: Vec2) -> Pose {
        Pose {
            middle: corner + 0.5 * Vec2::new(self.width, self.height),
            width: self.width,
            turned: 0.0,
        }
    }
}

const fn in_a_row(width: f32) -> Face {
    Face {
        width,
        height: 1.4 * width,
        radius: 0.083 * width,
        illustrated: true,
        drop: 10.0,
    }
}

pub const BESIDE_YOURS: Face = Face {
    width: 84.0,
    height: 118.0,
    radius: 8.0,
    illustrated: false,
    drop: 0.0,
};

pub const SHOWN: Face = Face {
    width: 111.0,
    height: 155.0,
    radius: 9.0,
    ..BESIDE_YOURS
};

/// The line around a card, and whether it glows.
#[derive(Clone, Copy, PartialEq)]
pub struct Edge {
    pub width: f32,
    pub colour: Color,
    pub glow: f32,
}

pub const PLAIN: Edge = edge(0.0, Color::NONE);

pub const fn edge(width: f32, colour: Color) -> Edge {
    Edge {
        width,
        colour,
        glow: 0.0,
    }
}

/// How far a gold edge has come: how it was before, how far it is from there, from 0 to 1, and how strongly it
/// lights up meanwhile.
#[derive(Clone, Copy)]
pub struct Gilding {
    pub from: Edge,
    pub far: f32,
    pub light: f32,
}

impl Gilding {
    pub const DONE: Self = Gilding {
        from: PLAIN,
        far: 1.0,
        light: 0.0,
    };
}

/// How much of a card's edge lies on the card. The gold runs mostly outside the map, clear of the figures' hands
/// and feet.
fn inset(face: &Face, edge: Edge) -> f32 {
    (edge.width * 0.4).min(face.width * 0.02)
}

/// The line around a card, the part outside it and the part on it.
pub fn line(face: &Face, edge: Edge, gilding: Gilding) -> (Outline, BorderColor) {
    let width = gilding.from.width.lerp(edge.width, gilding.far) - inset(face, edge);
    let strength = match gilding.from.width > 0.0 {
        true => 1.0,
        false => (1.15 * gilding.far).min(1.0),
    };
    let colour = edge.colour.with_alpha(strength * edge.colour.alpha());
    // The five beside the hand have only eight pixels between neighbours.
    let width = width.clamp(0.0, 0.035 * face.width);
    (
        Outline::new(px(width), px(0), colour),
        BorderColor::all(colour),
    )
}

/// The map fills even the part of a pair that the next card will cover.
fn paper(art: &Art, place: Node, radius: f32, edge: Edge) -> impl Bundle {
    let map = ImageNode {
        image_mode: NodeImageMode::Stretch,
        visual_box: bevy::ui::VisualBox::PaddingBox,
        ..ImageNode::new(art.cards().front.clone())
    };
    (
        shape(
            place,
            radius,
            Color::srgb_u8(0xf4, 0xe7, 0xce),
            edge.width,
            edge.colour,
        ),
        map,
    )
}

fn rank_mark(art: &Art, size: f32, ink: Color, rank: Rank) -> impl Bundle {
    (
        Text::new(say::rank_mark(rank)),
        TextLayout::no_wrap(),
        TextFont::from_font_size(size)
            .with_font(art.sansita.clone())
            .with_font_weight(FontWeight::EXTRA_BOLD),
        TextColor(ink),
        LineHeight::Px(size),
        Pickable::IGNORE,
    )
}

/// A card face up, with its upper left corner here.
pub fn card<'a>(
    parent: &'a mut Parent,
    art: &Art,
    x: f32,
    y: f32,
    face: &Face,
    card: Card,
    edge: Edge,
) -> EntityCommands<'a> {
    let rest = face.pose(Vec2::new(x, y));
    let (w, h) = (face.width, face.height);
    let figure = art.cards().figures.get(&card).filter(|_| face.illustrated);
    let place = at(x, y, w, h);
    let inset = inset(face, edge);
    let (outside, _) = line(face, edge, Gilding::DONE);
    // The positions on the boards are relative to the outside of the card.
    let inside = |x, y, width, height| at(x - inset, y - inset, width, height);
    let mut drawn = parent.spawn((
        paper(
            art,
            place,
            face.radius,
            Edge {
                width: inset,
                ..edge
            },
        ),
        outside,
        Stance::at_rest(rest).face(&rest, face, edge, Gilding::DONE),
    ));
    drawn.with_children(|front| {
        let (top, size) = match (face.illustrated, figure.is_some()) {
            (_, true) => (-0.015, 0.44),
            (true, _) => (-0.018, 0.55),
            _ => (-0.005, 0.64),
        };
        let left = if card.rank == Rank::Jack { 0.11 } else { 0.075 };
        front.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(left * w - inset),
                top: px(top * h - inset),
                ..default()
            },
            rank_mark(art, size * w, ink(card.suit), card.rank),
        ));
        let mut suit = |left: f32, top: f32, width: f32| {
            let pip = inside(left * w, top * h, width * w, width * w);
            picture(front, pip, art.pip(card.suit));
        };
        if let Some(figure) = figure {
            // A queen's tail and a jack's hook hang lower than the king.
            let top = if card.rank == Rank::King { 0.30 } else { 0.365 };
            suit(0.09, top, 0.20);
            let height = figure.height * h;
            let width = height * figure.aspect;
            let place = inside(0.969 * w - width, 0.965 * h - height, width, height);
            picture(front, place, figure.image.clone());
        } else if face.illustrated {
            suit(0.098, 0.44, 0.254);
            let (size, top) = match card.suit {
                Suit::Clubs | Suit::Hearts => (0.56, 0.45),
                Suit::Spades | Suit::Diamonds => (0.50, 0.55),
            };
            suit(0.94 - size, top, size);
        } else {
            suit(0.415, 0.52, 0.50);
        }
    });
    drawn
}

/// Darkens a card without an edge that has been folded.
pub fn dim(card: &mut EntityCommands, face: &Face) {
    let dimmed = art::over(art::PAPER, NAVY, 0.55);
    let whole = at(0.0, 0.0, face.width, face.height);
    card.with_child(shape(whole, face.radius, dimmed, 0.0, Color::NONE));
}

/// A card in the pattern of a kind of hand.
#[derive(Clone, Copy, PartialEq)]
enum InAPattern {
    /// Of the rank that names the hand, and of a second one.
    First,
    Second,
    /// Of any rank or suit. The hand has it, but it does not name it.
    Any,
    /// Of five ranks in a row, or of one suit.
    Rank,
    Suited,
}

/// Five small cards that show what makes a kind of hand, on a row of this colour, from here on. Those of
/// five ranks in a row climb from left to right.
pub fn pattern(
    parent: &mut Parent,
    art: &Art,
    category: Category,
    Vec2 { x, y: middle }: Vec2,
    row: Color,
) {
    use InAPattern::{Any, First, Rank, Second, Suited};
    const TILE: Vec2 = Vec2::new(30.0, 32.0);
    let cards = match category {
        Category::StraightFlush | Category::Flush => [Suited; 5],
        Category::FourOfAKind => [First, First, First, First, Any],
        Category::FullHouse => [First, First, First, Second, Second],
        Category::Straight => [Rank; 5],
        Category::ThreeOfAKind => [First, First, First, Any, Any],
        Category::TwoPair => [First, First, Second, Second, Any],
        Category::OnePair => [First, First, Any, Any, Any],
        Category::HighCard => [First, Any, Any, Any, Any],
    };
    let climbs = match category {
        Category::StraightFlush | Category::Straight => 4.0,
        _ => 0.0,
    };
    for (place, card) in cards.into_iter().enumerate() {
        let place = place as f32;
        let top = middle - 0.5 * TILE.y + climbs * (2.0 - place);
        let tile = centred(at(x + 36.0 * place, top, TILE.x, TILE.y));
        let (fill, line) = match card {
            First => (GOLD, NAVY),
            Second => (SECOND_RANK, NAVY),
            Any => (Color::NONE, art::over(row, WHITE, 0.6)),
            Rank | Suited => (PAPER, NAVY),
        };
        let mut tile = parent.spawn(shape(
            tile,
            4.0,
            fill,
            if card == Any { 3.0 } else { 2.0 },
            line,
        ));
        if card == Suited {
            tile.with_children(|tile| pip(tile, art, 24.0, Suit::Diamonds));
        }
    }
}

/// The cards of a second rank in the pattern of a hand that has two.
const SECOND_RANK: Color = Color::srgb_u8(0x8a, 0x5f, 0xcf);

pub const CARD: &str = "card on a plate";
pub const NEXT_CARD: &str = "card to come on a plate";
pub const TILE: &str = "tile on a plate";
pub const LARGE_TILE: &str = "large tile on a plate";
pub const BACK: &str = "back of a card on a plate";
pub const STRUCK: &str = "a suit that does not count";
pub const TO_COME_AROUND: &str = "edge of a card to come";

// ---- Cards that nobody has seen ----

/// How large a whole card is on a panel, how far the edge of one to come goes out around it, and how wide
/// that is.
const WHOLE: Vec2 = Vec2::new(98.0, 140.0);
const AROUND: f32 = 9.0;
const TO_COME_STROKE: f32 = 6.0;

/// How a card that nobody has seen is drawn.
#[derive(Clone, Copy)]
pub enum Form {
    /// Like the other cards on the table.
    Card,
    /// The same for one that is still to come.
    ToCome,
    /// A tile that stands beside a card or among other rows, or lies on another as the two of a holding.
    Tile,
    /// A tile of a row that has the panel to itself.
    LargeTile,
}

impl Form {
    /// Whether it is a whole card and no tile.
    pub const fn is_card(self) -> bool {
        matches!(self, Form::Card | Form::ToCome)
    }

    /// The room that it takes. That of a card to come has its dashed edge around it.
    pub const fn size(self) -> Vec2 {
        match self {
            Form::Card => WHOLE,
            Form::ToCome => Vec2::new(WHOLE.x + 2.0 * AROUND, WHOLE.y + 2.0 * AROUND),
            Form::Tile => Vec2::splat(65.0),
            Form::LargeTile => Vec2::splat(78.0),
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Form::Card => CARD,
            Form::ToCome => NEXT_CARD,
            Form::Tile => TILE,
            Form::LargeTile => LARGE_TILE,
        }
    }
}

/// A card or a tile in its place, at its full size.
#[derive(Clone)]
pub struct PlacedCard {
    /// None of one that lies on its face, which can be any card.
    pub shows: Option<Unseen>,
    /// The suits that do not count, of a card of any suit.
    pub struck: Vec<Suit>,
    pub form: Form,
    /// Its upper left corner before it is turned.
    pub at: Vec2,
    /// By how many degrees it is turned clockwise around its middle.
    pub turned: f32,
    /// How much of its right lies under another.
    pub covered: f32,
}

impl PlacedCard {
    /// One that lies straight and whole.
    pub fn new(shows: Option<Unseen>, form: Form, at: Vec2) -> Self {
        PlacedCard {
            shows,
            struck: Vec::new(),
            form,
            at,
            turned: 0.0,
            covered: 0.0,
        }
    }

    /// At this place, which is as large as the scale makes it. What it shows stands in the middle of
    /// what no other card covers.
    pub fn draw(&self, picture: &mut Parent, art: &Art, mut place: Rect, scale: f32) {
        if matches!(self.form, Form::ToCome) {
            let stroke = scale * TO_COME_STROKE;
            let mut edge =
                outlined::dashes(picture, place, 0.17 * place.width(), stroke, TO_COME_EDGE);
            edge.insert(Control(TO_COME_AROUND));
            place = place.inflate(-scale * AROUND);
        }
        let wide = place.width();
        let turn = UiTransform::from_rotation(Rot2::degrees(self.turned));
        let under_it = shadow_below(&turn, 4.0, 7.0, 0.45);
        let Some(shows) = self.shows else {
            let place = Node {
                border_radius: BorderRadius::all(px(0.09 * wide)),
                ..covering(place)
            };
            picture.spawn((
                place,
                ImageNode::new(art.cards().back.clone()),
                BoxShadow(vec![under_it]),
                Pickable::IGNORE,
                Control(BACK),
            ));
            return;
        };
        let covered = scale * self.covered;
        let place = Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::right(px(covered)),
            // Sansita's Q and J descend below the other ranks.
            row_gap: px(0.08 * wide),
            ..centred(covering(place))
        };
        let is_card = self.form.is_card();
        let mut face = match is_card {
            true => picture.spawn(paper(art, place, 0.09 * wide, PLAIN)),
            false => picture.spawn(shape(place, 0.14 * wide, PAPER, 0.045 * wide, art::FRAME)),
        };
        // Even a ten and its suit must fit in the uncovered part of a pair.
        let marks = wide - 0.5 * covered;
        face.insert((BoxShadow(vec![under_it]), turn, Control(self.form.name())))
            .with_children(|face| match (shows, is_card) {
                (Unseen::Rank(rank), true) => {
                    face.spawn(rank_mark(art, 0.54 * marks, NAVY, rank));
                    four_suits(face, art, 0.31 * marks, &self.struck);
                }
                (Unseen::Rank(rank), false) => {
                    face.spawn(rank_mark(art, 0.64 * marks, NAVY, rank));
                }
                (Unseen::Card(card), _) => {
                    let (rank_scale, suit_scale) =
                        if is_card { (0.54, 0.52) } else { (0.44, 0.35) };
                    face.spawn(rank_mark(
                        art,
                        rank_scale * marks,
                        ink(card.suit),
                        card.rank,
                    ));
                    pip(face, art, suit_scale * marks, card.suit);
                }
                (Unseen::Suit(suit), _) => {
                    let (any_scale, suit_scale) = if is_card { (0.36, 0.62) } else { (0.34, 0.44) };
                    let size = any_scale * marks;
                    placed(face, set(size, 900, NAVY).line(size), "any");
                    pip(face, art, suit_scale * marks, suit);
                }
            });
    }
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
