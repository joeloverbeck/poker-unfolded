//! The comic panels on the two sides of Help: a kind of hand on each that a rival or the owner could hold,
//! now or after a card to come, with the cards that make it, its name and the reason. The look is that of
//! alternative T of `art/rounds/03-help`. What stands on a panel comes from `words/`, but for whose hand
//! it is in the corner, "any" on a card that counts for its suit, and "+" and "or" between cards. The
//! sizes of all that are made here. `panels` works out where each panel stands and points, and
//! `outlined` draws it.

use std::iter::zip;

use bevy::prelude::*;
use poker_unfolded::{Category, OrderOfHands, Suit, Unseen};
use poker_words::{self as say, Example, ForARival, PAIRS_AS_CARDS, Plate, Row, ToCome};

use crate::art::{
    self, Art, CORAL, GOLD, GREY_LILAC, NAVY, PLATE, RIVALS, RIVALS_EDGE, TO_COME, TO_COME_EDGE,
    WHITE, YOURS, YOURS_EDGE,
};
use crate::named::Control;
use crate::outlined::{self, Paint, Rays};
use crate::paint::{Parent, Type, at, centred, placed, set, shape};
use crate::panels::{self, Between, Laid, Piece, WIDTH};

/// On which side of the order of hands a panel stands.
#[derive(Clone, Copy)]
pub enum Beside {
    Left,
    Right,
}

const STROKE: f32 = 5.0;
/// What a panel leaves free around what stands on it, and what it does beside a torn edge.
const MARGIN: f32 = 24.0;
const TORN_MARGIN: f32 = 36.0;
/// What a torn piece leaves free at its other side.
const PIECE_MARGIN: f32 = 14.0;
/// What says whose hand it is, in the corner of its panel.
const WHOSE: Vec2 = Vec2::new(105.0, 42.0);
const WHOSE_AT: f32 = 16.0;

const NAME: Type = set(50.0, 900, WHITE).line(62.0);
const REASON: Type = set(31.0, 700, WHITE).line(39.0);
/// Between the picture and the name.
const ABOVE_THE_NAME: f32 = 12.0;
/// The most between the name and the reason. Where a panel has no room to spare, nothing is.
const BELOW_THE_NAME: f32 = 10.0;

/// Cards and tiles get no smaller than this part of their size.
const LEAST: f32 = 2.0 / 3.0;

/// How far below a torn piece its spikes close in, and how far below a panel the rays rise from.
const BELOW_A_PIECE: f32 = 388.0;
const BELOW_A_PANEL: f32 = 40.0;

/// Whose hand a panel shows, which its colours and its corner say.
struct Whose {
    says: &'static str,
    corner: Color,
    corner_width: f32,
    fill: [Color; 2],
    edge: Color,
    name: Color,
    control: &'static str,
}

const A_RIVALS: Whose = Whose {
    says: "a rival",
    corner: CORAL,
    corner_width: WHOSE.x,
    fill: RIVALS,
    edge: RIVALS_EDGE,
    name: WHITE,
    control: RIVALS_HAND,
};
const THE_OWNERS: Whose = Whose {
    says: "you",
    corner: GOLD,
    corner_width: 74.0,
    fill: YOURS,
    edge: YOURS_EDGE,
    name: GOLD,
    control: YOUR_HAND,
};

/// What stands on a panel, or on the piece torn out of one.
#[derive(Clone, Copy)]
enum Part<'a> {
    Hand(&'a Whose, &'a Example),
    /// With the hand that it points at.
    But(&'a ForARival, Option<Category>),
}

/// The panels of one side, the first on top.
pub fn side(
    parent: &mut Parent,
    art: &Art,
    order: &OrderOfHands,
    beside: Beside,
    plates: &[Plate],
) {
    if let [Plate::Plain(said)] = plates {
        return plain(parent, beside, said);
    }
    let parts = worked_out(order, plates);
    for (place, (part, fitted)) in parts.iter().enumerate() {
        let (Part::Hand(whose, example), Some(picture)) = (part, &fitted.picture) else {
            continue;
        };
        let torn = match parts.get(place + 1) {
            Some((Part::But(but, _), fitted)) => Some((*but, fitted)),
            _ => None,
        };
        hand(
            parent,
            art,
            beside,
            (whose, example),
            (fitted, picture),
            torn,
        );
    }
}

/// Every part of the panels of one side from its top down, with its place and the size of its cards.
fn worked_out<'a>(order: &OrderOfHands, plates: &'a [Plate]) -> Vec<(Part<'a>, Fitted)> {
    let hands = plates.iter().filter_map(|plate| match plate {
        Plate::Rival(example) => Some((&A_RIVALS, example)),
        Plate::Yours(example) => Some((&THE_OWNERS, example)),
        Plate::Plain(_) => None,
    });
    let (parts, between) = stacked(hands);
    let fitted = fitted(order, &parts, &between);
    zip(parts, fitted).collect()
}

/// What stands on a side from its top down, and what lies between each two. A piece is torn out at the foot
/// of the owner's panel, where its line follows on the reason.
fn stacked<'a>(
    hands: impl Iterator<Item = (&'a Whose, &'a Example)>,
) -> (Vec<Part<'a>>, Vec<Between>) {
    let (mut parts, mut between) = (Vec::new(), Vec::new());
    for (whose, example) in hands {
        if !parts.is_empty() {
            between.push(Between::Panels);
        }
        parts.push(Part::Hand(whose, example));
        if let Some(but) = &example.but {
            between.push(Between::Torn);
            // From the foot its pointer would cross the panel's own on the way to a higher row.
            let points_at = but.makes.filter(|it| *it <= example.makes);
            parts.push(Part::But(but, points_at));
        }
    }
    (parts, between)
}

/// Where a part has its place, and the cards on it.
struct Fitted {
    laid: Laid,
    picture: Option<Picture>,
    /// What it leaves free above and below what stands on it.
    margins: [f32; 2],
}

/// The parts of a side with room for all that stands on them. Only when moving the lines between them is not
/// enough, or a row is too wide, do the cards and tiles of all get smaller.
fn fitted(order: &OrderOfHands, parts: &[Part], between: &[Between]) -> Vec<Fitted> {
    let torn = |place: Option<usize>| {
        let between = place.and_then(|it| between.get(it));
        between == Some(&Between::Torn)
    };
    let mut scales = (0..=20_u8).map(|step| 1.0 - (1.0 - LEAST) * f32::from(step) / 20.0);
    loop {
        let scale = scales.next().unwrap_or(LEAST);
        // An arm takes some of a neighbour's width, and in less width its contents can need more height.
        let mut widths = vec![WIDTH; parts.len()];
        let (fitted, pieces) = loop {
            let on_them = zip(parts, &widths)
                .enumerate()
                .map(|(place, (part, width))| {
                    let picture = part.picture(inside(*width), scale);
                    let torn = [torn(place.checked_sub(1)), torn(Some(place))];
                    let margins = margins(picture.as_ref(), torn);
                    (picture, margins)
                });
            let on_them: Vec<(Option<Picture>, [f32; 2])> = on_them.collect();
            let pieces = zip(parts, &on_them).map(|(part, (picture, [head, foot]))| Piece {
                row: part.row(order),
                needs: head + part.height(picture.as_ref()) + foot,
            });
            let pieces: Vec<Piece> = pieces.collect();
            let laid = panels::laid(&pieces, between);
            let free = zip(&widths, &laid).map(|(width, it)| width.min(it.free.width()));
            let free: Vec<f32> = free.collect();
            if free == widths {
                let fitted = zip(laid, on_them).map(|(laid, (picture, margins))| Fitted {
                    laid,
                    picture,
                    margins,
                });
                break (fitted.collect::<Vec<_>>(), pieces);
            }
            widths = free;
        };
        let fits = zip(&fitted, pieces).all(|(it, piece)| {
            let wide = |it: &Picture| it.size().x <= it.inside;
            it.laid.free.height() >= piece.needs - 0.1 && it.picture.as_ref().is_none_or(wide)
        });
        if fits || scale <= LEAST {
            return fitted;
        }
    }
}

/// What a panel with this width left has between its margins.
fn inside(width: f32) -> f32 {
    width - 2.0 * MARGIN
}

impl Part<'_> {
    fn picture(&self, inside: f32, scale: f32) -> Option<Picture> {
        match self {
            Part::Hand(_, example) => Some(Picture::of(example, inside, scale)),
            Part::But(..) => None,
        }
    }

    /// The height of what stands on it, one under another.
    fn height(&self, picture: Option<&Picture>) -> f32 {
        match self {
            Part::But(but, _) => REASON.line * but.said.len() as f32,
            Part::Hand(_, example) => {
                let words = NAME.line + REASON.line * example.reason.len() as f32;
                picture.map_or(0.0, |it| it.size().y) + ABOVE_THE_NAME + words
            }
        }
    }

    /// The row that it points at, if it points at one.
    fn row(&self, order: &OrderOfHands) -> Option<usize> {
        let makes = match self {
            Part::Hand(_, example) => Some(example.makes),
            Part::But(_, makes) => *makes,
        };
        order
            .strongest_first
            .iter()
            .position(|it| Some(*it) == makes)
    }
}

/// What a part leaves free above and below what stands on it, where its head and its foot are torn or not.
/// Its picture stands below the corner that says whose hand it is only where it is too wide to stand beside
/// that.
fn margins(picture: Option<&Picture>, torn: [bool; 2]) -> [f32; 2] {
    let Some(picture) = picture else {
        return torn.map(|torn| if torn { TORN_MARGIN } else { PIECE_MARGIN });
    };
    let [head, foot] = torn.map(|torn| if torn { TORN_MARGIN } else { MARGIN });
    // Beside the corner it can come as near to the other edge as the corner is to this one.
    let room = picture.inside - AFTER_THE_CORNER + MARGIN - WHOSE_AT;
    match picture.size().x <= room {
        true => [head, foot],
        false => [BELOW_THE_CORNER + head - MARGIN, foot],
    }
}

/// Where the corner that says whose hand it is has ended, from the left margin on and from the top on.
const AFTER_THE_CORNER: f32 = WHOSE_AT + WHOSE.x + 12.0 - MARGIN;
const BELOW_THE_CORNER: f32 = WHOSE_AT + WHOSE.y + 12.0;

impl Beside {
    /// The place on the still of one that is counted from the edge at the order of hands.
    fn on_the_still(self, place: Vec2) -> Vec2 {
        match self {
            Beside::Left => Vec2::new(1112.0 - place.x, place.y),
            Beside::Right => Vec2::new(1960.0 + place.x, place.y),
        }
    }

    fn area(self, of: Rect) -> Rect {
        Rect::from_corners(self.on_the_still(of.min), self.on_the_still(of.max))
    }

    /// The panel from its head to its foot, across the whole side.
    fn whole(self, laid: &Laid) -> Rect {
        self.area(Rect::new(0.0, laid.free.min.y, WIDTH, laid.free.max.y))
    }

    fn outline(self, laid: &Laid) -> Vec<Vec2> {
        let corners = laid.outline.iter();
        corners.map(|it| self.on_the_still(*it)).collect()
    }
}

/// A hand that somebody could have, with the piece that is torn out of its panel.
fn hand(
    parent: &mut Parent,
    art: &Art,
    beside: Beside,
    (whose, example): (&Whose, &Example),
    (fitted, picture): (&Fitted, &Picture),
    torn: Option<(&ForARival, &Fitted)>,
) {
    let (free, whole) = (beside.area(fitted.laid.free), beside.whole(&fitted.laid));
    // The cards stand in the middle with what is under them, but for a wide row beside the corner.
    let [head, foot] = fitted.margins;
    let stands = Part::Hand(whose, example).height(Some(picture));
    let spare = free.height() - head - foot - stands;
    let below_the_name = (0.5 * spare).clamp(0.0, BELOW_THE_NAME);
    let top = head + 0.5 * (spare - below_the_name);
    let cards = free.min.y + top + 0.5 * picture.size().y;
    let aside = match head < BELOW_THE_CORNER && top < BELOW_THE_CORNER {
        true => AFTER_THE_CORNER + 0.5 * (picture.size().x - picture.inside),
        false => 0.0,
    };
    let paint = Paint {
        fill: whose.fill,
        gradient: whole,
        stroke: STROKE,
        edge: whose.edge,
        rays: match whose.control {
            RIVALS_HAND => Rays::CloseIn(Vec2::new(free.center().x, cards)),
            _ => Rays::Rise(Vec2::new(free.center().x, free.max.y + BELOW_A_PANEL)),
        },
        alpha: 1.0,
    };
    let outline = beside.outline(&fitted.laid);
    let (from, mut panel) = outlined::shape(parent, Vec2::ZERO, outline, &paint);
    let name = Type {
        colour: whose.name,
        // The names of hands are in small letters, which take less than `fitted_name` allows for: a
        // little less than half their size.
        ..NAME.fitted(1.04 * picture.inside, &example.name)
    };
    panel.insert(Control(whose.control)).with_children(|panel| {
        let mut corner = whole.min - from + WHOSE_AT;
        // On this side an arm of a neighbour can lie where the corner is.
        if matches!(beside, Beside::Right) {
            let top = whole.min.y + WHOSE_AT;
            corner.x += fitted.laid.taken_between(top, top + WHOSE.y + 12.0);
        }
        let corner = centred(at(corner.x, corner.y, whose.corner_width, WHOSE.y));
        panel
            .spawn(shape(
                corner,
                0.5 * WHOSE.y,
                whose.corner,
                0.0,
                whose.corner,
            ))
            .with_children(|corner| placed(corner, set(24.0, 900, NAVY), whose.says));
        column(panel, from, free, fitted.margins, |column| {
            picture.draw(column, art, aside.max(0.0));
            placed(column, name, &example.name);
            column.spawn(Node {
                height: px(below_the_name),
                flex_shrink: 0.0,
                ..default()
            });
            lines(column, &example.reason, picture.inside);
        });
        if let Some((but, fitted)) = torn {
            piece(panel, from, beside, but, fitted);
        }
    });
}

/// What stands in the middle of a panel, one under another. Its places are counted from `from`.
fn column(
    parent: &mut Parent,
    from: Vec2,
    free: Rect,
    [head, foot]: [f32; 2],
    stands: impl FnOnce(&mut Parent),
) {
    let place = free.min - from;
    let place = Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect::top(px(head)).with_bottom(px(foot)),
        ..centred(at(place.x, place.y, free.width(), free.height()))
    };
    parent
        .spawn((place, Pickable::IGNORE))
        .with_children(|column| stands(column));
}

/// Lines of words, all of one size, which is smaller where the longest would be too wide.
fn lines(parent: &mut Parent, said: &[String], inside: f32) {
    let longest = said.iter().max_by_key(|line| line.chars().count());
    let set = longest.map_or(REASON, |line| REASON.fitted(1.04 * inside, line));
    for line in said {
        placed(parent, set, line);
    }
}

/// The piece torn out of the owner's panel, in the colours of a rival's.
fn piece(parent: &mut Parent, from: Vec2, beside: Beside, but: &ForARival, fitted: &Fitted) {
    let free = beside.area(fitted.laid.free);
    let below = Vec2::new(free.center().x, free.max.y + BELOW_A_PIECE);
    let paint = Paint {
        fill: RIVALS,
        gradient: beside.whole(&fitted.laid),
        stroke: STROKE,
        edge: RIVALS_EDGE,
        rays: Rays::CloseIn(below),
        alpha: 1.0,
    };
    let (corner, mut piece) = outlined::shape(parent, from, beside.outline(&fitted.laid), &paint);
    piece.insert(Control(BUT)).with_children(|piece| {
        column(piece, corner, free, fitted.margins, |column| {
            lines(column, &but.said, inside(free.width()));
        });
    });
}

/// One true sentence, where there is no hand to show.
fn plain(parent: &mut Parent, beside: Beside, said: &str) {
    let free = Rect::new(0.0, 590.0, WIDTH, 1536.0);
    let area = beside.area(free);
    let place = at(area.min.x, area.min.y, area.width(), area.height());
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

/// What the tests call each kind of plate, its torn piece, and each form of a card on one.
pub const RIVALS_HAND: &str = "a rival's hand";
pub const YOUR_HAND: &str = "a hand of yours";
pub const PLAIN_PLATE: &str = "plain plate";
pub const BUT: &str = "but on a plate";
pub const CARD: &str = "card on a plate";
pub const NEXT_CARD: &str = "card to come on a plate";
pub const TILE: &str = "tile on a plate";
pub const LARGE_TILE: &str = "large tile on a plate";
pub const PAIR_TILE: &str = "tile of a pair on a plate";
pub const STRUCK: &str = "a suit that does not count";

// ---- Cards that nobody has seen ----

/// How a card that nobody has seen is drawn.
#[derive(Clone, Copy)]
enum Form {
    /// Like the other cards on the table.
    Card,
    /// The same for one that is still to come.
    ToCome,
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

/// Between a card and what stands beside it, upright and where the card leans, and between two tiles.
const CARDS_APART: f32 = 12.0;
const LEANING_APART: f32 = 18.0;
/// The room of a "+" or an "or" between two cards.
const PLUS_WIDTH: f32 = 66.0;
const OR_WIDTH: f32 = 72.0;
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
const PLUS: Type = set(60.0, 900, WHITE);
const OR: Type = set(36.0, 700, WHITE);

/// A card or a tile in its place, at its full size.
struct PlacedCard {
    shows: Unseen,
    /// The suits that do not count, of a card of any suit.
    struck: Vec<Suit>,
    form: Form,
    at: Vec2,
    /// How much of its right and of its foot lies under another.
    covered: Vec2,
    /// Whether it has room around it to lean.
    is_free: bool,
}

impl PlacedCard {
    fn leaning(self) -> PlacedCard {
        PlacedCard {
            is_free: true,
            ..self
        }
    }
}

/// The cards of one plate: those to come, and beside them the holdings, row under row. Everything in it
/// is placed at its full size, counted from the middle of its top, and gets smaller by one scale when
/// it is drawn.
struct Picture {
    full: Vec2,
    cards: Vec<PlacedCard>,
    /// What stands before a row or between two cards, and where.
    captions: Vec<Caption>,
    scale: f32,
    /// The width that it may take on its plate.
    inside: f32,
}

/// Words in a picture. Those before a row begin at its left end, and those between two cards stand in
/// the middle.
struct Caption {
    says: &'static str,
    set: Type,
    is_centred: bool,
    place: Rect,
}

impl Picture {
    fn of(example: &Example, inside: f32, scale: f32) -> Picture {
        let alone = example.picture.len() == 1;
        let to_come = to_come(&example.to_come, !example.picture.is_empty());
        let mut picture = Picture {
            full: Vec2::ZERO,
            cards: Vec::new(),
            captions: Vec::new(),
            scale,
            inside,
        };
        for row in &example.picture {
            let mut cards = laid(row, alone, inside / scale - to_come.width);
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
                picture.captions.push(Caption {
                    says: said,
                    set: CAPTION,
                    is_centred: false,
                    place,
                });
            }
            picture.full = Vec2::new(picture.full.x.max(size.x), picture.full.y + size.y);
        }
        picture.after(to_come)
    }

    /// The same with the cards to come at its left, in the middle of its height.
    fn after(mut self, to_come: CardsToCome) -> Picture {
        if to_come.cards.is_empty() {
            return self;
        }
        let high = Form::ToCome.size().y;
        let full = Vec2::new(to_come.width + self.full.x, self.full.y.max(high));
        let aside = Vec2::new(0.5 * to_come.width, 0.5 * (full.y - self.full.y));
        self.cards.iter_mut().for_each(|it| it.at += aside);
        for Caption { place, .. } in &mut self.captions {
            *place = Rect::from_corners(place.min + aside, place.max + aside);
        }
        let from = Vec2::new(-0.5 * full.x, 0.5 * (full.y - high));
        let mut cards = to_come.cards;
        cards.iter_mut().for_each(|it| it.at += from);
        cards.append(&mut self.cards);
        for (said, set, left, width) in to_come.between {
            let corner = from + Vec2::new(left, 0.0);
            self.captions.push(Caption {
                says: said,
                set,
                is_centred: true,
                place: Rect::from_corners(corner, corner + Vec2::new(width, high)),
            });
        }
        Picture {
            full,
            cards,
            ..self
        }
    }

    fn size(&self) -> Vec2 {
        self.scale * self.full
    }

    /// How many degrees each card leans to the right. Of those that have the room the first leans to the
    /// left and the last to the right, unless tiles come after it.
    fn leans(&self) -> Vec<f32> {
        let free = |it: &&PlacedCard| it.is_free;
        let (count, mut before) = (self.cards.iter().filter(free).count(), 0);
        let last = self.cards.len() - 1;
        let leans = self.cards.iter().enumerate().map(|(place, card)| {
            if !card.is_free {
                return 0.0;
            }
            before += 1;
            match (before, place == last) {
                (1, true) => 5.0,
                (_, true) => 7.0,
                (1, false) if count > 1 || matches!(card.form, Form::ToCome) => -7.0,
                _ => -5.0,
            }
        });
        leans.collect()
    }

    /// So far to the right of the middle.
    fn draw(&self, plate: &mut Parent, art: &Art, aside: f32) {
        let (size, scale) = (self.size(), self.scale);
        let place = Node {
            width: px(size.x),
            height: px(size.y),
            margin: UiRect::bottom(px(ABOVE_THE_NAME)).with_left(px(2.0 * aside)),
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
                for caption in &self.captions {
                    let place = place_of(caption.place.min, caption.place.size());
                    let place = match caption.is_centred {
                        true => centred(place),
                        false => Node {
                            align_items: AlignItems::Center,
                            ..place
                        },
                    };
                    let Type {
                        size,
                        weight,
                        colour,
                        ..
                    } = caption.set;
                    picture
                        .spawn((place, Pickable::IGNORE))
                        .with_children(|room| {
                            placed(room, set(scale * size, weight, colour), caption.says);
                        });
                }
                for (card, leans) in self.cards.iter().zip(self.leans()) {
                    let place = place_of(card.at, card.form.size());
                    card.draw(picture, art, place, scale, leans);
                }
            });
    }
}

/// The cards to come from the left end of a picture, and how much of its width they take.
struct CardsToCome {
    cards: Vec<PlacedCard>,
    /// What stands between them or behind them, from where on and how wide.
    between: Vec<(&'static str, Type, f32, f32)>,
    width: f32,
}

/// `beside` is whether a holding stands beside them.
fn to_come(cards: &ToCome, beside: bool) -> CardsToCome {
    let wide = Form::ToCome.size().x;
    let card = |shows: Unseen, struck: &[Suit], x: f32| PlacedCard {
        shows,
        struck: struck.to_vec(),
        form: Form::ToCome,
        at: Vec2::new(x, 0.0),
        covered: Vec2::ZERO,
        is_free: true,
    };
    let (cards, mut between, mut width) = match cards {
        ToCome::Nothing => (Vec::new(), Vec::new(), 0.0),
        ToCome::Next { shows, struck } => (vec![card(*shows, struck, 0.0)], Vec::new(), wide),
        ToCome::Either([one, other]) => {
            let second = wide + OR_WIDTH;
            let cards = vec![card(*one, &[], 0.0), card(*other, &[], second)];
            (cards, vec![("or", OR, wide, OR_WIDTH)], second + wide)
        }
        ToCome::All(all) => {
            let places = (0..all.len()).map(|place| (wide + LEANING_APART) * place as f32);
            let cards = all.iter().zip(places).map(|(it, x)| card(*it, &[], x));
            let width = (wide + LEANING_APART) * all.len() as f32 - LEANING_APART;
            (cards.collect(), Vec::new(), width)
        }
    };
    if beside && !cards.is_empty() {
        between.push(("+", PLUS, width, PLUS_WIDTH));
        width += PLUS_WIDTH;
    }
    CardsToCome {
        cards,
        between,
        width,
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
            [one] if alone => leaning(&[*one]),
            many if alone => tiles(many, tile),
            many => beside(many, tile),
        },
        Row::Pairs(all) => match &all[..] {
            [two] if alone => leaning(two),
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
            // Before several lines that are read as rows it stands as straight as they do.
            let is_free = alone && (lines.len() == 1 || lines.iter().all(|line| line.len() == 1));
            let apart = if is_free { LEANING_APART } else { CARDS_APART };
            let from = Vec2::new(size.x + apart, (0.5 * (size.y - high)).max(0.0));
            others.iter_mut().for_each(|it| it.at += from);
            let card = PlacedCard {
                shows: *card,
                struck: Vec::new(),
                form: Form::Card,
                at: Vec2::new(0.0, (0.5 * (high - size.y)).max(0.0)),
                covered: Vec2::ZERO,
                is_free,
            };
            [vec![card], others].into_iter().flatten().collect()
        }
    }
}

/// Whole cards that have a plate to themselves.
fn leaning(cards: &[Unseen]) -> Vec<PlacedCard> {
    let cards = beside(cards, Form::Card)
        .into_iter()
        .map(PlacedCard::leaning);
    let mut cards: Vec<PlacedCard> = cards.collect();
    for (place, card) in cards.iter_mut().enumerate() {
        card.at.x += (LEANING_APART - CARDS_APART) * place as f32;
    }
    cards
}

/// One beside another.
fn beside(cards: &[Unseen], form: Form) -> Vec<PlacedCard> {
    let apart = match form {
        Form::Card => CARDS_APART,
        _ => TILES_APART,
    };
    let cards = cards.iter().enumerate().map(|(place, card)| PlacedCard {
        shows: *card,
        struck: Vec::new(),
        form,
        at: Vec2::new((form.size().x + apart) * place as f32, 0.0),
        covered: Vec2::ZERO,
        is_free: false,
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
            struck: Vec::new(),
            form,
            at,
            covered,
            is_free: false,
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
    fn draw(&self, picture: &mut Parent, art: &Art, place: Node, scale: f32, leans: f32) {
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
