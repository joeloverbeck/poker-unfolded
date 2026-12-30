//! The panels on the two sides of Help: a kind of hand on each that a rival or the owner could hold,
//! now or after a card to come, with the cards that make it, its name and the reason. A rival's is a plum
//! painted board and the owner's is gold. The arrangement is that of alternative T of
//! `art/rounds/03-help`, and the look that of `art/rounds/05-overhaul`. What stands on a panel comes
//! from `words/`, but for whose hand it is in the corner, "any" on a card that counts for its suit,
//! and "+" and "or" between cards. `cards` draws each card at the scale that fits the panel.
//! `panels` works out where each panel stands and points, and
//! `outlined` draws it.

use std::iter::zip;

use bevy::prelude::*;
use poker_unfolded::{OrderOfHands, Suit, Unseen};
use poker_words::{Example, ForARival, PAIRS_AS_CARDS, Plate, Row, ToCome};

use crate::art::{Art, GOLD, PLUM, PLUM_EDGE, WHITE, YOURS, YOURS_EDGE};
use crate::cards::{Form, PlacedCard};
use crate::named::Control;
use crate::outlined::{self, Paint};
use crate::paint::{self, Parent, Type, at, centred, covering, placed, set};
use crate::panels::{self, Beside, Between, Laid, Part, WIDTH};
use crate::pieces::{self, Piece, painted_at};
use crate::rows::{RivalsRow, row_of};

/// What a panel leaves free around what stands on it, and what it does beside a torn edge.
const MARGIN: f32 = 26.0;
const TORN_MARGIN: f32 = 34.0;
/// What a torn piece leaves free above and below what stands on it.
const PIECE_MARGINS: [f32; 2] = [28.0, 24.0];
/// What says whose hand it is, in the corner of its panel.
const WHOSE: Vec2 = Vec2::new(132.0, 44.0);
const WHOSE_AT: f32 = 32.0;

const NAME_SIZE: f32 = 50.0;
const NAME_LINE: f32 = 58.0;
/// The words of a reason on either colour.
const PALE: Color = Color::srgb_u8(0xf7, 0xec, 0xfb);
const REASON: Type = set(31.0, 700, PALE).line(37.0);
/// Between the picture and the name.
const ABOVE_THE_NAME: f32 = 12.0;
/// The most between the name and the reason. Where a panel has no room to spare, nothing is.
const BELOW_THE_NAME: f32 = 10.0;

/// Cards and tiles get no smaller than this part of their size, and no smaller than the other where that
/// only spares the panels an arm.
const LEAST: f32 = 2.0 / 3.0;
const LEAST_FOR_NO_ARM: f32 = 0.8;

/// Whose hand a panel shows, which its colour and its corner say.
struct Whose {
    says: &'static str,
    corner: Piece,
    corner_width: f32,
    /// How a panel or a torn piece is painted that lies here.
    paint: fn(Rect) -> Paint,
    /// A pointer, and the line around it.
    pointer: [Color; 2],
    control: &'static str,
}

const A_RIVALS: Whose = Whose {
    says: "a rival",
    corner: Piece::BlueTag,
    corner_width: WHOSE.x,
    paint: |_| Paint::board(Piece::PlumButton),
    pointer: [PLUM, PLUM_EDGE],
    control: RIVALS_HAND,
};
const THE_OWNERS: Whose = Whose {
    says: "you",
    corner: Piece::GoldTag,
    corner_width: 95.0,
    paint: |lies| Paint {
        fill: YOURS,
        // From the top straight down.
        gradient: Rect {
            max: Vec2::new(lies.min.x, lies.max.y),
            ..lies
        },
        stroke: 9.0,
        edge: YOURS_EDGE,
        line: (4.0, GOLD),
        ..Paint::plain(YOURS[0])
    },
    pointer: [YOURS[1], YOURS_POINTER_EDGE],
    control: YOUR_HAND,
};
const YOURS_POINTER_EDGE: Color = Color::srgb_u8(0x88, 0x5c, 0x18);

impl Whose {
    /// The pointer of a part that lies here, if it has one.
    fn points(&self, parent: &mut Parent, beside: Beside, laid: &Laid) {
        let Some(corners) = beside.pointer(laid) else {
            return;
        };
        let [fill, edge] = self.pointer;
        let paint = Paint {
            stroke: 3.0,
            edge,
            ..Paint::plain(fill)
        };
        let (_, mut pointer) = outlined::shape(parent, Vec2::ZERO, corners, &paint);
        pointer.insert(Control(POINTS));
    }
}

/// A hand that somebody could have, with the piece that is torn out of its panel.
struct Panel<'a> {
    whose: &'a Whose,
    example: &'a Example,
    torn: Option<TornPiece<'a>>,
}

/// The piece at the foot of the owner's panel, where its line follows on the reason. It is plum as a
/// rival's panel is.
struct TornPiece<'a> {
    but: &'a ForARival,
    points_at: Option<usize>,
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
    let panels = panels_of(order, plates);
    let panels = fitted(order, &panels);
    // Every pointer begins behind the board that it belongs to.
    for Fitted {
        panel, laid, torn, ..
    } in &panels
    {
        panel.whose.points(parent, beside, laid);
        if let Some((_, laid)) = torn {
            A_RIVALS.points(parent, beside, laid);
        }
    }
    for panel in &panels {
        panel.draw(parent, art, beside);
    }
}

fn panels_of<'a>(order: &OrderOfHands, plates: &'a [Plate]) -> Vec<Panel<'a>> {
    let hands = plates.iter().filter_map(|plate| match plate {
        Plate::Rival(example) => Some((&A_RIVALS, example)),
        Plate::Yours(example) => Some((&THE_OWNERS, example)),
        Plate::Plain(_) => None,
    });
    let hands: Vec<(&Whose, &Example)> = hands.collect();
    let rows: Vec<usize> = hands
        .iter()
        .map(|(_, example)| row_of(order, example.makes))
        .collect();
    let panels = hands.into_iter().map(|(whose, example)| Panel {
        whose,
        example,
        torn: example.but.as_ref().map(|but| TornPiece {
            but,
            points_at: piece_points_at(RivalsRow::beside(example, order), &rows),
        }),
    });
    panels.collect()
}

/// The row that a torn piece points at, beside panels that point at these rows.
fn piece_points_at(rivals: Option<RivalsRow>, panels: &[usize]) -> Option<usize> {
    match rivals? {
        // The tear in the order of hands shows it. From the foot a pointer would cross the panel's own.
        RivalsRow::Higher(_) => None,
        RivalsRow::Same(row) => {
            // The owner's panel points there too. Where a rival's does as well and there is no room for
            // three, the owner's shows the row for its piece.
            let both_panels = panels.iter().filter(|it| **it == row).count() == 2;
            (!both_panels || panels::three_can_point_at(row)).then_some(row)
        }
    }
}

/// A panel in its place, with its cards in the size that fits.
struct Fitted<'a> {
    panel: &'a Panel<'a>,
    picture: Picture,
    laid: Laid,
    torn: Option<(&'a TornPiece<'a>, Laid)>,
}

/// The panels of a side with room for all that stands on them. Only when moving the lines between them is not
/// enough, or a row of cards is too wide, do the cards and tiles of all get smaller. A little smaller they
/// also get where no panel then needs an arm.
fn fitted<'a>(order: &OrderOfHands, panels: &'a [Panel<'a>]) -> Vec<Fitted<'a>> {
    let scales = (0..=20_u8).map(|step| 1.0 - (1.0 - LEAST) * f32::from(step) / 20.0);
    let mut largest = None;
    for scale in scales {
        let (fitted, has_room) = at_scale(scale, order, panels);
        if !has_room && scale > LEAST {
            continue;
        }
        let mut laid = fitted.iter().flat_map(|it| {
            let torn = it.torn.iter().map(|(_, laid)| laid);
            [&it.laid].into_iter().chain(torn)
        });
        if scale >= LEAST_FOR_NO_ARM && !laid.any(Laid::is_beside_an_arm) {
            drop(laid);
            return fitted;
        }
        drop(laid);
        let largest = largest.get_or_insert(fitted);
        if scale < LEAST_FOR_NO_ARM {
            return std::mem::take(largest);
        }
    }
    largest.unwrap_or_default()
}

/// The panels of a side with their cards at one scale, and whether all that stands on them has room.
fn at_scale<'a>(
    scale: f32,
    order: &OrderOfHands,
    panels: &'a [Panel<'a>],
) -> (Vec<Fitted<'a>>, bool) {
    let between = panels.iter().flat_map(|panel| {
        let torn = panel.torn.as_ref().map(|_| Between::Torn);
        [Some(Between::Panels), torn].into_iter().flatten()
    });
    // Nothing lies above the first panel.
    let between: Vec<Between> = between.skip(1).collect();
    // An arm takes some of a neighbour's width, and in less width its contents can need more height.
    let mut widths = vec![WIDTH; panels.len()];
    loop {
        let pictures =
            zip(panels, &widths).map(|(it, width)| Picture::of(it.example, inside(*width), scale));
        let pictures: Vec<Picture> = pictures.collect();
        let parts = zip(panels, &pictures).flat_map(|(panel, picture)| panel.parts(order, picture));
        let parts: Vec<Part> = parts.collect();
        let laid = panels::laid(&parts, &between);
        let has_room = zip(&laid, &parts).all(|(it, part)| it.free.height() >= part.needs - 0.1)
            && pictures.iter().all(|it| it.size().x <= it.inside);
        let mut laid = laid.into_iter();
        let mut next = || laid.next().expect("a place for each part");
        let fitted = zip(panels, pictures).map(|(panel, picture)| Fitted {
            panel,
            picture,
            laid: next(),
            torn: panel.torn.as_ref().map(|piece| (piece, next())),
        });
        let fitted: Vec<Fitted> = fitted.collect();
        let free = zip(&widths, &fitted).map(|(width, it)| width.min(it.laid.free.width()));
        let free: Vec<f32> = free.collect();
        if free == widths {
            return (fitted, has_room);
        }
        widths = free;
    }
}

/// What a panel with this width left has between its margins.
fn inside(width: f32) -> f32 {
    width - 2.0 * MARGIN
}

impl Panel<'_> {
    /// The panel with these cards on it, and the piece torn out of it.
    fn parts(&self, order: &OrderOfHands, picture: &Picture) -> impl Iterator<Item = Part> {
        let [head, foot] = self.margins(picture);
        let panel = Part {
            row: Some(row_of(order, self.example.makes)),
            needs: head + self.height(picture) + foot,
        };
        let torn = self.torn.as_ref().map(|piece| {
            let [head, foot] = PIECE_MARGINS;
            Part {
                row: piece.points_at,
                needs: head + REASON.line * piece.but.said.len() as f32 + foot,
            }
        });
        [Some(panel), torn].into_iter().flatten()
    }

    /// The height of what stands on it, one under another.
    fn height(&self, picture: &Picture) -> f32 {
        let words = NAME_LINE + REASON.line * self.example.reason.len() as f32;
        picture.size().y + ABOVE_THE_NAME + words
    }

    /// What it leaves free above and below what stands on it. Its picture stands below the corner that says
    /// whose hand it is only where it is too wide to stand beside that.
    fn margins(&self, picture: &Picture) -> [f32; 2] {
        // Beside the corner it can come as near to the other edge as the corner is to this one.
        let room = picture.inside - AFTER_THE_CORNER + MARGIN - WHOSE_AT;
        let head = match picture.size().x <= room {
            true => MARGIN,
            false => BELOW_THE_CORNER,
        };
        let foot = match self.torn {
            Some(_) => TORN_MARGIN,
            None => MARGIN,
        };
        [head, foot]
    }
}

/// Where the corner that says whose hand it is has ended, from the left margin on and from the top on.
const AFTER_THE_CORNER: f32 = WHOSE_AT + WHOSE.x + 12.0 - MARGIN;
const BELOW_THE_CORNER: f32 = WHOSE_AT + WHOSE.y + 12.0;

impl Fitted<'_> {
    fn draw(&self, parent: &mut Parent, art: &Art, beside: Beside) {
        let Fitted {
            panel,
            picture,
            laid,
            torn,
        } = self;
        let Panel { whose, example, .. } = panel;
        let (free, whole) = (beside.area(laid.free), beside.whole(laid));
        // They stand in the middle with what is under them, but for a wide row beside the corner.
        let [head, foot] = panel.margins(picture);
        let spare = free.height() - head - foot - panel.height(picture);
        let below_the_name = (0.5 * spare).clamp(0.0, BELOW_THE_NAME);
        let top = head + 0.5 * (spare - below_the_name);
        let aside = match head < BELOW_THE_CORNER && top < BELOW_THE_CORNER {
            true => AFTER_THE_CORNER + 0.5 * (picture.size().x - picture.inside),
            false => 0.0,
        };
        let (paint, outline) = ((whose.paint)(whole), beside.outline(laid));
        let (from, mut drawn) = outlined::torn_shape(parent, Vec2::ZERO, outline, &paint);
        let name = paint::heading(NAME_SIZE, WHITE, &example.name)
            .line(NAME_LINE)
            .fitted_to(picture.inside, &example.name);
        drawn.insert(Control(whose.control)).with_children(|panel| {
            let mut corner = whole.min - from + WHOSE_AT;
            // On this side an arm of a neighbour can lie where the corner is.
            if matches!(beside, Beside::Right) {
                let top = whole.min.y + WHOSE_AT;
                corner.x += laid.taken_between(top, top + WHOSE.y + 12.0);
            }
            let corner = (corner.x, corner.y, whose.corner_width, WHOSE.y);
            pieces::tag(panel, whose.corner, corner, whose.says);
            column(panel, from, free, [head, foot], |column| {
                picture.draw(column, art, aside.max(0.0));
                placed(column, name, &example.name);
                column.spawn(Node {
                    height: px(below_the_name),
                    flex_shrink: 0.0,
                    ..default()
                });
                lines(column, &example.reason, picture.inside);
            });
            if let Some((piece, laid)) = torn {
                piece.draw(panel, from, beside, laid);
            }
        });
    }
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
    let set = said
        .iter()
        .fold(REASON, |set, line| set.fitted_to(inside, line));
    for line in said {
        placed(parent, set, line);
    }
}

impl TornPiece<'_> {
    fn draw(&self, panel: &mut Parent, from: Vec2, beside: Beside, laid: &Laid) {
        let free = beside.area(laid.free);
        let (paint, outline) = ((A_RIVALS.paint)(beside.whole(laid)), beside.outline(laid));
        let (corner, mut piece) = outlined::torn_shape(panel, from, outline, &paint);
        piece.insert(Control(BUT)).with_children(|piece| {
            column(piece, corner, free, PIECE_MARGINS, |column| {
                lines(column, &self.but.said, inside(free.width()));
            });
        });
    }
}

/// One true sentence, where there is no hand to show.
fn plain(parent: &mut Parent, beside: Beside, said: &str) {
    let place = centred(covering(beside.level_with_the_rows()));
    parent
        .spawn((place, painted_at(Piece::Row, 1.0), Control(PLAIN_PLATE)))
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

/// What the tests call a panel of each kind, the torn piece and a plain plate.
pub const RIVALS_HAND: &str = "a rival's hand";
pub const YOUR_HAND: &str = "a hand of yours";
pub const PLAIN_PLATE: &str = "plain plate";
pub const BUT: &str = "but on a plate";
/// The pointer of a panel or of a torn piece.
pub const POINTS: &str = "pointer of a plate";
/// Between a card and what stands beside it, and between two tiles.
const CARDS_APART: f32 = 12.0;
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

/// The cards of one panel: those to come, and beside them the holdings, row under row. Everything in it
/// is placed at its full size, counted from the middle of its top, and gets smaller by one scale when
/// it is drawn.
struct Picture {
    full: Vec2,
    cards: Vec<PlacedCard>,
    /// What stands before a row or between two cards, and where.
    captions: Vec<Caption>,
    scale: f32,
    /// The width that it may take on its panel.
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
            let mut cards = cards_of(row, alone, inside / scale - to_come.width);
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

    /// So far to the right of the middle.
    fn draw(&self, panel: &mut Parent, art: &Art, aside: f32) {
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
        panel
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
                for card in &self.cards {
                    let from = Vec2::new(middle, 0.0) + scale * card.at;
                    let place = Rect::from_corners(from, from + scale * card.form.size());
                    card.draw(picture, art, place, scale);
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
            let places = (0..all.len()).map(|place| (wide + CARDS_APART) * place as f32);
            let cards = all.iter().zip(places).map(|(it, x)| card(*it, &[], x));
            let width = (wide + CARDS_APART) * all.len() as f32 - CARDS_APART;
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

/// The cards and tiles of a row, from its left end. `alone` is whether the panel has no other, and
/// `width` is what a line of pairs may take.
fn cards_of(row: &Row, alone: bool, width: f32) -> Vec<PlacedCard> {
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
                struck: Vec::new(),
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
        struck: Vec::new(),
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
            struck: Vec::new(),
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
