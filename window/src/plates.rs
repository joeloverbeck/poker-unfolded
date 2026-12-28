//! The plates on the two sides of Help: a kind of hand that a rival could hold on each, with every
//! holding drawn, the name of the hand and why it beats the owner. The look is that of alternative T
//! of `art/rounds/03-help`. What stands on a plate comes from `words/`, but for "a rival" in its
//! corner and "any" on a card that counts for its suit. The places and sizes are made here.

use bevy::prelude::*;
use poker_unfolded::{Suit, Unseen};
use poker_words::{self as say, Example, PAIRS_AS_CARDS, Plate, Row};

use crate::art::{self, Art, CORAL, GREY_LILAC, NAVY, PLATE, RIVALS, WHITE};
use crate::named::Control;
use crate::paint::{Parent, Type, at, centred, placed, set, shape};

/// The place of one side.
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Between two plates.
const APART: f32 = 16.0;
const STROKE: f32 = 4.0;
/// What a plate leaves free at its left, its right and its foot.
const MARGIN: f32 = 20.0;
/// What says whose hand it is, in the corner of its plate.
const WHOSE: Vec2 = Vec2::new(106.0, 42.0);
const WHOSE_AT: f32 = 12.0;

const NAME: Type = set(50.0, 900, WHITE).line(62.0);
const REASON: Type = set(31.0, 600, WHITE).line(39.0);
/// Between the picture and the name.
const ABOVE_THE_NAME: f32 = 12.0;

/// Cards and tiles get no smaller than this part of their size.
const LEAST: f32 = 2.0 / 3.0;

/// The plates of one side, the first on top.
pub fn side(parent: &mut Parent, art: &Art, area: &Area, plates: &[Plate]) {
    let examples: Vec<&Example> = plates
        .iter()
        .filter_map(|plate| match plate {
            Plate::Rival(example) => Some(example),
            Plate::Plain(_) => None,
        })
        .collect();
    let mut y = area.y;
    for (example, (picture, height)) in examples.iter().zip(pictures(&examples, area)) {
        let place = at(area.x, y, area.width, height);
        rival(parent, art, place, example, picture);
        y += height + APART;
    }
    for plate in plates {
        if let Plate::Plain(said) = plate {
            plain(parent, at(area.x, area.y, area.width, area.height), said);
        }
    }
}

/// What is drawn on each plate, and the plate's height. The plates are equal until one needs more. Then
/// the line between them moves, and only when that is not enough, or a row is too wide, do the cards and
/// tiles of both get smaller.
fn pictures(examples: &[&Example], area: &Area) -> Vec<(Picture, f32)> {
    let gaps = APART * examples.len().saturating_sub(1) as f32;
    let (room, plates) = (area.height - gaps, examples.len().max(1) as f32);
    let equal = room / plates;
    let inside = inside(area.width);
    let mut scales = (0..=20_u8).map(|step| 1.0 - (1.0 - LEAST) * f32::from(step) / 20.0);
    loop {
        let scale = scales.next().unwrap_or(LEAST);
        let pictures = examples.iter().map(|it| Picture::of(it, inside, scale));
        let pictures: Vec<Picture> = pictures.collect();
        let needs = pictures.iter().zip(examples);
        let needs: Vec<f32> = needs.map(|(it, of)| needs_height(it, of)).collect();
        let fits = pictures.iter().all(|it| it.size().x <= inside);
        if scale > LEAST && !(fits && needs.iter().sum::<f32>() <= room) {
            continue;
        }
        // Whoever needs more than an equal part takes it from the others.
        let more: f32 = needs.iter().map(|need| (need - equal).max(0.0)).sum();
        let spare: f32 = needs.iter().map(|need| (equal - need).max(0.0)).sum();
        let gives = if spare > 0.0 { more / spare } else { 0.0 };
        let heights = needs.iter().map(|need| match *need > equal {
            true => *need,
            false => equal - gives * (equal - need),
        });
        return pictures.into_iter().zip(heights).collect();
    }
}

/// What a plate of this width has between its margins.
fn inside(width: f32) -> f32 {
    width - 2.0 * (STROKE + MARGIN)
}

/// The height that a plate takes with this picture.
fn needs_height(picture: &Picture, example: &Example) -> f32 {
    let words = NAME.line + REASON.line * example.reason.len() as f32;
    head(picture) + picture.size().y + ABOVE_THE_NAME + words + MARGIN + 2.0 * STROKE
}

/// What a plate leaves free above its picture. A narrow one can stand beside the corner that says
/// whose hand it is.
fn head(picture: &Picture) -> f32 {
    let beside = WHOSE_AT + WHOSE.x + 12.0 - MARGIN;
    match picture.size().x <= picture.inside - 2.0 * beside {
        true => MARGIN,
        false => WHOSE_AT + WHOSE.y + 12.0,
    }
}

/// A kind of hand that a rival could hold.
fn rival(parent: &mut Parent, art: &Art, place: Node, example: &Example, picture: Picture) {
    let place = Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect::top(px(head(&picture))).with_bottom(px(MARGIN)),
        ..centred(place)
    };
    // The names of hands are in small letters, which take less than `fitted_name` allows for: a
    // little less than half their size.
    let name = NAME.fitted(1.04 * picture.inside, &example.name);
    parent
        .spawn((
            shape(place, 0.0, RIVALS, STROKE, WHITE),
            Control(RIVALS_HAND),
        ))
        .with_children(|plate| {
            let corner = centred(at(WHOSE_AT, WHOSE_AT, WHOSE.x, WHOSE.y));
            plate
                .spawn(shape(corner, 0.5 * WHOSE.y, CORAL, 0.0, CORAL))
                .with_children(|corner| placed(corner, set(25.0, 900, NAVY), "a rival"));
            picture.draw(plate, art);
            placed(plate, name, &example.name);
            for line in &example.reason {
                placed(plate, REASON, line);
            }
        });
}

/// One true sentence, where there is no hand to show.
fn plain(parent: &mut Parent, place: Node, said: &str) {
    parent
        .spawn((
            shape(centred(place), 0.0, PLATE, STROKE, GREY_LILAC),
            Control(PLAIN_PLATE),
        ))
        .with_children(|plate| {
            let set = set(36.0, 700, WHITE).line(50.0);
            let wraps = Node {
                max_width: percent(80),
                ..default()
            };
            plate.spawn((
                Text::new(said),
                TextLayout::justify(Justify::Center),
                wraps,
                set.font(),
                Pickable::IGNORE,
            ));
        });
}

/// What the tests call the two kinds of plate, and each form of a card on one.
pub const RIVALS_HAND: &str = "a rival's hand";
pub const PLAIN_PLATE: &str = "plain plate";
pub const CARD: &str = "card on a plate";
pub const TILE: &str = "tile on a plate";
pub const LARGE_TILE: &str = "large tile on a plate";
pub const PAIR_TILE: &str = "tile of a pair on a plate";

// ---- Cards that nobody has seen ----

/// How a card that nobody has seen is drawn.
#[derive(Clone, Copy)]
enum Form {
    /// Like the other cards on the table.
    Card,
    /// A tile that stands beside a card or among other rows.
    Tile,
    /// A tile of a row that has the plate to itself.
    LargeTile,
    /// A tile of a pair of tiles.
    PairTile,
}

impl Form {
    const fn size(self) -> Vec2 {
        match self {
            Form::Card => Vec2::new(98.0, 140.0),
            Form::Tile => Vec2::splat(65.0),
            Form::LargeTile => Vec2::splat(78.0),
            Form::PairTile => Vec2::splat(70.0),
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Form::Card => CARD,
            Form::Tile => TILE,
            Form::LargeTile => LARGE_TILE,
            Form::PairTile => PAIR_TILE,
        }
    }
}

/// Between a card and what stands beside it, and between two tiles.
const CARDS_APART: f32 = 12.0;
const TILES_APART: f32 = 9.0;
/// How far the second card of a pair lies from the first, which it covers in part, and how far a pair
/// is from the next. First for cards, then for tiles.
const SECOND_CARD: Vec2 = Vec2::new(68.0, 0.0);
const PAIRS_APART: f32 = 18.0;
const SECOND_TILE: Vec2 = Vec2::new(12.0, 54.0);
const TILE_PAIRS_APART: f32 = 13.0;

const ROWS_APART: f32 = 12.0;
/// The most tiles that stand in one line where nothing is said of the lines.
const IN_A_LINE: usize = 6;

const CAPTION: Type = set(28.0, 700, WHITE);
const CAPTION_WIDTH: f32 = 140.0;

/// A card or a tile in its place, at its full size.
struct PlacedCard {
    shows: Unseen,
    form: Form,
    at: Vec2,
    /// How much of its right and of its foot lies under another.
    covered: Vec2,
}

/// The holdings of one plate, row under row. Everything in it is placed at its full size, counted from
/// the middle of its top, and gets smaller by one scale when it is drawn.
struct Picture {
    full: Vec2,
    cards: Vec<PlacedCard>,
    /// What stands before a row, and where.
    captions: Vec<(&'static str, Rect)>,
    scale: f32,
    /// The width that it may take on its plate.
    inside: f32,
}

impl Picture {
    fn of(example: &Example, inside: f32, scale: f32) -> Picture {
        let alone = example.picture.len() == 1;
        let mut picture = Picture {
            full: Vec2::ZERO,
            cards: Vec::new(),
            captions: Vec::new(),
            scale,
            inside,
        };
        for row in &example.picture {
            let mut cards = laid(row, alone, inside / scale);
            let caption = example.caption(row);
            if caption.is_some() {
                cards.iter_mut().for_each(|it| it.at.x += CAPTION_WIDTH);
            }
            let ends = cards.iter().map(|it| it.at + it.form.size());
            let size = ends.fold(Vec2::ZERO, Vec2::max);
            if picture.full.y > 0.0 {
                picture.full.y += ROWS_APART;
            }
            let from = Vec2::new(-0.5 * size.x, picture.full.y);
            cards.iter_mut().for_each(|it| it.at += from);
            picture.cards.append(&mut cards);
            if let Some(said) = caption {
                let room = Vec2::new(CAPTION_WIDTH, size.y);
                let place = Rect::from_corners(from, from + room);
                picture.captions.push((said, place));
            }
            picture.full = Vec2::new(picture.full.x.max(size.x), picture.full.y + size.y);
        }
        picture
    }

    fn size(&self) -> Vec2 {
        self.scale * self.full
    }

    fn draw(self, plate: &mut Parent, art: &Art) {
        let (size, scale) = (self.size(), self.scale);
        let place = Node {
            width: px(size.x),
            height: px(size.y),
            margin: UiRect::bottom(px(ABOVE_THE_NAME)),
            flex_shrink: 0.0,
            ..default()
        };
        let middle = 0.5 * size.x;
        let place_of = |from: Vec2, size: Vec2| {
            let (from, size) = (scale * from, scale * size);
            at(middle + from.x, from.y, size.x, size.y)
        };
        plate
            .spawn((place, Pickable::IGNORE))
            .with_children(|picture| {
                for (said, place) in self.captions {
                    let place = Node {
                        align_items: AlignItems::Center,
                        ..place_of(place.min, place.size())
                    };
                    let set = set(scale * CAPTION.size, CAPTION.weight, CAPTION.colour);
                    picture
                        .spawn((place, Pickable::IGNORE))
                        .with_children(|before| placed(before, set, said));
                }
                for card in self.cards {
                    let place = place_of(card.at, card.form.size());
                    card.draw(picture, art, place, scale);
                }
            });
    }
}

/// The cards and tiles of a row, from its left end. `alone` is whether the plate has no other, and
/// `width` is what a line of pairs may take.
fn laid(row: &Row, alone: bool, width: f32) -> Vec<PlacedCard> {
    let tile = if alone { Form::LargeTile } else { Form::Tile };
    match row {
        // Two whole cards side by side are one holding, so cards that each do it alone are tiles unless
        // there is only one.
        Row::Ones(ones) => match &ones[..] {
            [one] if alone => beside(&[*one], Form::Card),
            many if alone => tiles(many, tile),
            many => beside(many, tile),
        },
        Row::Pairs(all) => match &all[..] {
            [two] => beside(two, Form::Card),
            few if few.len() <= PAIRS_AS_CARDS => pairs(few, Form::Card, few.len()),
            many => {
                let pair = Form::PairTile.size().x + SECOND_TILE.x + TILE_PAIRS_APART;
                let in_a_line = ((width + TILE_PAIRS_APART) / pair).floor().max(1.0);
                // Lines of one length, as far as they go.
                let lines = many.len().div_ceil(in_a_line as usize);
                pairs(many, Form::PairTile, many.len().div_ceil(lines))
            }
        },
        Row::AnyTwo(cards) => beside(cards, tile),
        Row::Beside(card, lines) => {
            let mut others = match &lines[..] {
                // Nothing is said of the only line, so a long one can take two.
                [only] if alone => tiles(only, Form::Tile),
                _ => under(lines.iter().map(|line| beside(line, Form::Tile))),
            };
            let size = Form::Card.size();
            let ends = others.iter().map(|it| it.at.y + it.form.size().y);
            let high = ends.fold(0.0, f32::max);
            let from = Vec2::new(size.x + CARDS_APART, (0.5 * (size.y - high)).max(0.0));
            others.iter_mut().for_each(|it| it.at += from);
            let card = PlacedCard {
                shows: *card,
                form: Form::Card,
                at: Vec2::new(0.0, (0.5 * (high - size.y)).max(0.0)),
                covered: Vec2::ZERO,
            };
            [vec![card], others].into_iter().flatten().collect()
        }
    }
}

/// One beside another.
fn beside(cards: &[Unseen], form: Form) -> Vec<PlacedCard> {
    let apart = match form {
        Form::Card => CARDS_APART,
        _ => TILES_APART,
    };
    let cards = cards.iter().enumerate().map(|(place, card)| PlacedCard {
        shows: *card,
        form,
        at: Vec2::new((form.size().x + apart) * place as f32, 0.0),
        covered: Vec2::ZERO,
    });
    cards.collect()
}

/// Lines of tiles, one under another from the same left end.
fn under(lines: impl Iterator<Item = Vec<PlacedCard>>) -> Vec<PlacedCard> {
    let mut all: Vec<PlacedCard> = Vec::new();
    for mut line in lines {
        let below = all
            .iter()
            .map(|it| it.at.y + it.form.size().y + TILES_APART);
        let below = below.fold(0.0, f32::max);
        line.iter_mut().for_each(|it| it.at.y += below);
        all.append(&mut line);
    }
    all
}

/// Tiles in one line, or in two where they are many.
fn tiles(cards: &[Unseen], form: Form) -> Vec<PlacedCard> {
    let lines = cards.len().div_ceil(IN_A_LINE);
    let lines = cards.chunks(cards.len().div_ceil(lines));
    under(lines.map(|line| beside(line, form)))
}

/// Pairs whose second card covers a part of the first, so many in a line.
fn pairs(pairs: &[[Unseen; 2]], form: Form, in_a_line: usize) -> Vec<PlacedCard> {
    let size = form.size();
    // The second card lies to the right of the first, and the second tile below it.
    let (second, apart, covered) = match form {
        Form::Card => {
            let covered = Vec2::new(size.x - SECOND_CARD.x, 0.0);
            (SECOND_CARD, PAIRS_APART, covered)
        }
        _ => {
            let covered = Vec2::new(0.0, size.y - SECOND_TILE.y);
            (SECOND_TILE, TILE_PAIRS_APART, covered)
        }
    };
    let cards = pairs.iter().enumerate().flat_map(|(place, pair)| {
        let (line, place) = (place / in_a_line, place % in_a_line);
        let wide = size.x + second.x + apart;
        let high = size.y + second.y + ROWS_APART;
        let first = Vec2::new(wide * place as f32, high * line as f32);
        let lies = |shows, at, covered| PlacedCard {
            shows,
            form,
            at,
            covered,
        };
        [
            lies(pair[0], first, covered),
            lies(pair[1], first + second, Vec2::ZERO),
        ]
    });
    cards.collect()
}

impl PlacedCard {
    /// At this place, which is as large as the scale makes it. What it shows stands in the middle of
    /// what no other card covers.
    fn draw(&self, picture: &mut Parent, art: &Art, place: Node, scale: f32) {
        let wide = scale * self.form.size().x;
        let covered = scale * self.covered;
        let place = Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::right(px(covered.x)).with_bottom(px(covered.y)),
            ..centred(place)
        };
        let is_card = matches!(self.form, Form::Card);
        let face = shape(place, 0.16 * wide, WHITE, 0.055 * wide, CORAL);
        picture
            .spawn((face, Control(self.form.name())))
            .with_children(|face| match (self.shows, is_card) {
                (Unseen::Rank(rank), true) => {
                    mark(face, 0.54 * wide, NAVY, say::rank_mark(rank));
                    four_suits(face, art, 0.31 * wide);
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
    let place = Node {
        width: px(size),
        height: px(size),
        flex_shrink: 0.0,
        ..default()
    };
    face.spawn((ImageNode::new(art.pip(suit)), place, Pickable::IGNORE));
}

/// Four small suits: a card of its rank in any of them.
fn four_suits(face: &mut Parent, art: &Art, size: f32) {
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
                pip(suits, art, size, suit);
            }
        });
}
