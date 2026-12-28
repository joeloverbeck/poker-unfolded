//! The plates on the two sides of Help: a kind of hand that a rival could hold on each, with every
//! holding drawn, the name of the hand and why it beats the owner. The look is that of alternative T
//! of `art/rounds/03-help`. What stands on a plate comes from `words/`. Its place and size are made
//! here.

use bevy::prelude::*;
use poker_unfolded::{Holding, Suit, Unseen};
use poker_words::{self as say, Example, Plate, Row};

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
    let (heights, scale) = heights(&examples, area);
    let mut y = area.y;
    for (example, height) in examples.into_iter().zip(heights) {
        rival(
            parent,
            art,
            at(area.x, y, area.width, height),
            example,
            scale,
        );
        y += height + APART;
    }
    for plate in plates {
        if let Plate::Plain(said) = plate {
            plain(parent, at(area.x, area.y, area.width, area.height), said);
        }
    }
}

/// The height of each plate, and the size of the cards and tiles on them. The plates are equal until
/// one needs more. Then the line between them moves, and only when that is not enough do the cards
/// and tiles of both get smaller.
fn heights(examples: &[&Example], area: &Area) -> (Vec<f32>, f32) {
    let gaps = APART * examples.len().saturating_sub(1) as f32;
    let (room, plates) = (area.height - gaps, examples.len().max(1) as f32);
    let equal = room / plates;
    let steps = (0..=20_u8).map(|step| 1.0 - (1.0 - LEAST) * f32::from(step) / 20.0);
    let mut last = (Vec::new(), LEAST);
    for scale in steps {
        let needs = examples.iter().map(|it| needs(it, area.width, scale));
        let needs: Vec<f32> = needs.collect();
        let fits = needs.iter().sum::<f32>() <= room;
        // Whoever needs more than an equal part takes it from the others.
        let more: f32 = needs.iter().map(|need| (need - equal).max(0.0)).sum();
        let spare: f32 = needs.iter().map(|need| (equal - need).max(0.0)).sum();
        let gives = if spare > 0.0 { more / spare } else { 0.0 };
        let heights = needs.iter().map(|need| match *need > equal {
            true => *need,
            false => equal - gives * (equal - need),
        });
        last = (heights.collect(), scale);
        if fits {
            break;
        }
    }
    last
}

/// The height that a plate takes with its cards at this size.
fn needs(example: &Example, width: f32, scale: f32) -> f32 {
    let picture = Picture::of(example, width - 2.0 * (STROKE + MARGIN), scale);
    let words = NAME.line + REASON.line * example.reason.len() as f32;
    head(&picture, width) + picture.size.y + ABOVE_THE_NAME + words + MARGIN + 2.0 * STROKE
}

/// What a plate leaves free above its picture. A narrow one can stand beside the corner that says
/// whose hand it is.
fn head(picture: &Picture, width: f32) -> f32 {
    let beside = WHOSE_AT + WHOSE.x + 12.0;
    match picture.size.x <= width - 2.0 * (STROKE + beside) {
        true => MARGIN,
        false => WHOSE_AT + WHOSE.y + 12.0,
    }
}

/// A kind of hand that a rival could hold.
fn rival(parent: &mut Parent, art: &Art, place: Node, example: &Example, scale: f32) {
    let Val::Px(width) = place.width else {
        unreachable!("a plate has its width in pixels");
    };
    let inside = width - 2.0 * (STROKE + MARGIN);
    let picture = Picture::of(example, inside, scale);
    let place = Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect::top(px(head(&picture, width))).with_bottom(px(MARGIN)),
        ..centred(place)
    };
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
            // A letter of these names takes a little less than half its size.
            placed(
                plate,
                NAME.fitted(1.04 * inside, &example.name),
                &example.name,
            );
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

/// What the tests call the two kinds of plate, and a card or a tile on one.
pub const RIVALS_HAND: &str = "a rival's hand";
pub const PLAIN_PLATE: &str = "plain plate";
pub const ON_A_PLATE: &str = "card on a plate";

// ---- Cards that nobody has seen ----

const CARD: Vec2 = Vec2::new(98.0, 140.0);
/// How far a card lies from the one that it covers, and a pair from the next.
const COVERS_FROM: f32 = 68.0;
const PAIRS_APART: f32 = 18.0;
const CARDS_APART: f32 = 12.0;

/// A tile that stands beside a card or among other rows, and one of a row by itself.
const TILE: f32 = 65.0;
const LARGE_TILE: f32 = 78.0;
const TILES_APART: f32 = 9.0;
/// The tiles of a pair, and how far the second lies from the first.
const PAIR_TILE: f32 = 70.0;
const SECOND: Vec2 = Vec2::new(12.0, 54.0);
const TILE_PAIRS_APART: f32 = 13.0;

const ROWS_APART: f32 = 12.0;
/// The most tiles that stand in one line where nothing is said of the lines.
const IN_A_LINE: usize = 6;

/// The most pairs that are drawn as cards.
const AS_CARDS: usize = 3;

const CAPTION: Type = set(28.0, 700, WHITE);
const CAPTION_WIDTH: f32 = 140.0;

/// A card or a tile in its place.
struct Lies {
    shows: Unseen,
    at: Vec2,
    size: Vec2,
    /// How much of its right and of its foot lies under another.
    covered: Vec2,
}

/// The holdings of one plate, row under row.
struct Picture {
    size: Vec2,
    cards: Vec<Lies>,
    /// What stands before a row, how high it is, and at what size.
    captions: Vec<(&'static str, Rect, f32)>,
}

impl Picture {
    /// At this size, or smaller where a row would be wider than `width`.
    fn of(example: &Example, width: f32, scale: f32) -> Picture {
        let alone = example.picture.len() == 1;
        let mut picture = Picture {
            size: Vec2::ZERO,
            cards: Vec::new(),
            captions: Vec::new(),
        };
        let rows = example.picture.iter().map(|row| {
            let mut laid = laid(row, alone, width / scale);
            let caption = example.caption(row);
            if caption.is_some() {
                laid.iter_mut().for_each(|it| it.at.x += CAPTION_WIDTH);
            }
            (laid, caption)
        });
        for (mut row, caption) in rows {
            let size = row
                .iter()
                .fold(Vec2::ZERO, |size, it| size.max(it.at + it.size));
            let scale = scale.min(width / size.x);
            for it in &mut row {
                it.at *= scale;
                it.size *= scale;
                it.covered *= scale;
            }
            let size = scale * size;
            if picture.size.y > 0.0 {
                picture.size.y += scale * ROWS_APART;
            }
            // Its left end, for now, counted from the middle of the picture.
            let from = Vec2::new(-0.5 * size.x, picture.size.y);
            let moved = row.into_iter().map(|it| Lies {
                at: it.at + from,
                ..it
            });
            picture.cards.extend(moved);
            if let Some(said) = caption {
                let room = Vec2::new(scale * CAPTION_WIDTH, size.y);
                let place = Rect::from_corners(from, from + room);
                picture.captions.push((said, place, scale));
            }
            picture.size = Vec2::new(picture.size.x.max(size.x), picture.size.y + size.y);
        }
        picture
    }

    fn draw(self, plate: &mut Parent, art: &Art) {
        let place = Node {
            width: px(self.size.x),
            height: px(self.size.y),
            margin: UiRect::bottom(px(ABOVE_THE_NAME)),
            flex_shrink: 0.0,
            ..default()
        };
        let middle = 0.5 * self.size.x;
        plate
            .spawn((place, Pickable::IGNORE))
            .with_children(|picture| {
                for (said, place, scale) in self.captions {
                    let size = place.size();
                    let place = at(middle + place.min.x, place.min.y, size.x, size.y);
                    let set = set(scale * CAPTION.size, CAPTION.weight, CAPTION.colour);
                    let place = Node {
                        align_items: AlignItems::Center,
                        ..place
                    };
                    picture
                        .spawn((place, Pickable::IGNORE))
                        .with_children(|before| placed(before, set, said));
                }
                for card in self.cards {
                    card.draw(picture, art, middle);
                }
            });
    }
}

/// The cards and tiles of a row at their full size, from its left end. `alone` is whether the plate
/// has no other, and `width` is what a line of pairs may take.
fn laid(row: &Row, alone: bool, width: f32) -> Vec<Lies> {
    match row {
        Row::Holdings(holdings) => {
            let ones = holdings.iter().filter_map(|holding| match holding {
                Holding::One(one) => Some(*one),
                Holding::Two(..) => None,
            });
            let ones: Vec<Unseen> = ones.collect();
            let twos = holdings.iter().filter_map(|holding| match holding {
                Holding::One(_) => None,
                Holding::Two(one, other) => Some([*one, *other]),
            });
            let twos: Vec<[Unseen; 2]> = twos.collect();
            match (&ones[..], &twos[..]) {
                ([], [two]) => beside(two, CARD, CARDS_APART),
                ([], few) if few.len() <= AS_CARDS => {
                    pairs(few, CARD, COVERS_FROM * Vec2::X, PAIRS_APART, few.len())
                }
                ([], many) => {
                    let pair = PAIR_TILE + SECOND.x + TILE_PAIRS_APART;
                    let in_a_line = ((width + TILE_PAIRS_APART) / pair).floor().max(1.0);
                    // Lines of one length, as far as they go.
                    let lines = many.len().div_ceil(in_a_line as usize);
                    let in_a_line = many.len().div_ceil(lines);
                    pairs(
                        many,
                        Vec2::splat(PAIR_TILE),
                        SECOND,
                        TILE_PAIRS_APART,
                        in_a_line,
                    )
                }
                // Two whole cards side by side are one holding, so these are tiles unless there is
                // only one.
                ([one], _) if alone => beside(&[*one], CARD, CARDS_APART),
                (many, _) if alone => tiles(many, LARGE_TILE),
                (all, _) => beside(all, Vec2::splat(TILE), TILES_APART),
            }
        }
        Row::AnyTwo(cards) => {
            let size = if alone { LARGE_TILE } else { TILE };
            beside(cards, Vec2::splat(size), TILES_APART)
        }
        Row::Beside(card, lines) => {
            let mut others = match &lines[..] {
                // Nothing is said of the only line, so a long one can take two.
                [only] if alone => tiles(only, TILE),
                _ => under(
                    lines
                        .iter()
                        .map(|line| beside(line, Vec2::splat(TILE), TILES_APART)),
                ),
            };
            let high = others
                .iter()
                .map(|it| it.at.y + it.size.y)
                .fold(0.0, f32::max);
            let from = Vec2::new(CARD.x + CARDS_APART, (0.5 * (CARD.y - high)).max(0.0));
            others.iter_mut().for_each(|it| it.at += from);
            others.insert(
                0,
                Lies {
                    shows: *card,
                    at: Vec2::new(0.0, (0.5 * (high - CARD.y)).max(0.0)),
                    size: CARD,
                    covered: Vec2::ZERO,
                },
            );
            others
        }
    }
}

/// One beside another.
fn beside(cards: &[Unseen], size: Vec2, apart: f32) -> Vec<Lies> {
    let cards = cards.iter().enumerate().map(|(place, card)| Lies {
        shows: *card,
        at: Vec2::new((size.x + apart) * place as f32, 0.0),
        size,
        covered: Vec2::ZERO,
    });
    cards.collect()
}

/// Lines of cards, one under another from the same left end.
fn under(lines: impl Iterator<Item = Vec<Lies>>) -> Vec<Lies> {
    let mut all: Vec<Lies> = Vec::new();
    for mut line in lines {
        let below = all.iter().map(|it| it.at.y + it.size.y + TILES_APART);
        let below = below.fold(0.0, f32::max);
        line.iter_mut().for_each(|it| it.at.y += below);
        all.extend(line);
    }
    all
}

/// Tiles in one line, or in two where they are many.
fn tiles(cards: &[Unseen], size: f32) -> Vec<Lies> {
    let lines = cards.len().div_ceil(IN_A_LINE);
    let lines = cards.chunks(cards.len().div_ceil(lines));
    under(lines.map(|line| beside(line, Vec2::splat(size), TILES_APART)))
}

/// Pairs whose second card covers a part of the first, so many in a line.
fn pairs(
    pairs: &[[Unseen; 2]],
    size: Vec2,
    second: Vec2,
    apart: f32,
    in_a_line: usize,
) -> Vec<Lies> {
    let cards = pairs.iter().enumerate().flat_map(|(place, pair)| {
        let (line, place) = (place / in_a_line, place % in_a_line);
        let wide = size.x + second.x + apart;
        let high = size.y + second.y + ROWS_APART;
        let first = Vec2::new(wide * place as f32, high * line as f32);
        let covered = match second.y > 0.0 {
            true => Vec2::new(0.0, size.y - second.y),
            false => Vec2::new(size.x - second.x, 0.0),
        };
        [
            Lies {
                shows: pair[0],
                at: first,
                size,
                covered,
            },
            Lies {
                shows: pair[1],
                at: first + second,
                size,
                covered: Vec2::ZERO,
            },
        ]
    });
    cards.collect()
}

impl Lies {
    /// In a picture whose middle lies this far from its left end. What it shows stands in the middle
    /// of what no other card covers.
    fn draw(&self, picture: &mut Parent, art: &Art, middle: f32) {
        let (at, size) = (self.at, self.size);
        let is_card = size.y > 1.2 * size.x;
        let stroke = 0.055 * size.x;
        let place = Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::right(px(self.covered.x)).with_bottom(px(self.covered.y)),
            ..centred(self::at(middle + at.x, at.y, size.x, size.y))
        };
        let face = shape(place, 0.16 * size.x, WHITE, stroke, CORAL);
        picture
            .spawn((face, Control(ON_A_PLATE)))
            .with_children(|face| match (self.shows, is_card) {
                (Unseen::Rank(rank), true) => {
                    mark(face, 0.54 * size.x, NAVY, say::rank_mark(rank));
                    four_suits(face, art, 0.31 * size.x);
                }
                (Unseen::Rank(rank), false) => {
                    mark(face, 0.64 * size.x, NAVY, say::rank_mark(rank));
                }
                (Unseen::Card(card), _) => {
                    let (rank, below) = if is_card { (0.54, 0.52) } else { (0.46, 0.36) };
                    let ink = art::suit_colour(card.suit);
                    mark(face, rank * size.x, ink, say::rank_mark(card.rank));
                    pip(face, art, below * size.x, card.suit);
                }
                (Unseen::Suit(suit), _) => {
                    let (any, below) = if is_card { (0.36, 0.62) } else { (0.34, 0.44) };
                    mark(face, any * size.x, NAVY, "any");
                    pip(face, art, below * size.x, suit);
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
