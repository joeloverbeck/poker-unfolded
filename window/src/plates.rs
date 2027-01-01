//! The panels on the two sides of Help: a kind of hand on each that a rival or the owner could hold,
//! now or after a card to come, with the cards that make it, its name and the reason. A rival's is a plum
//! painted board and the owner's is gold. The arrangement is that of alternative T of
//! `art/rounds/03-help`, and the look that of `art/rounds/05-overhaul`. What stands on a panel comes from
//! `words/`, but for whose hand it is in the corner, "any" on a card that counts for its suit, and "+", "or"
//! and "=" between cards. `holdings` says where its cards lie, and `cards` draws each at the scale that fits
//! the panel. `panels` works out where each panel stands and points, and `outlined` draws it.

use std::iter::zip;

use bevy::prelude::*;
use poker_unfolded::OrderOfHands;
use poker_words::{Example, ForARival, Plate};

use crate::art::{Art, GOLD, PLUM, PLUM_EDGE, WHITE, YOURS, YOURS_EDGE};
use crate::holdings::{Fans, Picture};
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

/// Cards and tiles get no smaller than this part of their size. They get no smaller than the other where that
/// only spares the panels an arm, or where the holdings have room in another arrangement.
const LEAST: f32 = 2.0 / 3.0;
const LARGE_ENOUGH: f32 = 0.8;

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
        stroke: outlined::EDGE,
        edge: YOURS_EDGE,
        line: (4.0, GOLD),
        ..Paint::plain(YOURS[0])
    },
    pointer: [YOURS[1], YOURS_POINTER_EDGE],
    control: YOUR_HAND,
};
/// The line around a gold pointer.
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
/// enough, or a row of cards is too wide, do the cards and tiles of all get smaller. Before they get much
/// smaller, holdings of two cards stand in another arrangement or as tiles, on as few of the panels as will do.
fn fitted<'a>(order: &OrderOfHands, panels: &'a [Panel<'a>]) -> Vec<Fitted<'a>> {
    let scales = (0..=20_u8).map(|step| 1.0 - (1.0 - LEAST) * f32::from(step) / 20.0);
    let (large, small): (Vec<f32>, Vec<f32>) = scales.partition(|it| *it >= LARGE_ENOUGH);
    let all = arrangements(panels);
    let largest = |scales: &[f32]| {
        let mut all = all.iter();
        all.find_map(|fans| at_the_largest(scales, order, panels, fans))
    };
    let fitted = largest(&large).or_else(|| largest(&small));
    // Nothing that the game can name comes to the last.
    fitted.unwrap_or_else(|| at_scale(LEAST, order, panels, &all[all.len() - 1]).0)
}

/// Every way in which the holdings of these panels can stand beside each other, those with the fewest in tiles
/// first.
fn arrangements(panels: &[Panel]) -> Vec<Vec<Fans>> {
    let mut all = vec![Vec::new()];
    for panel in panels {
        let fans = Fans::to_try(panel.example, panels.len() > 1);
        let with = all.iter().flat_map(|before: &Vec<Fans>| {
            let after = fans.iter().map(|it| [&before[..], &[*it]].concat());
            after.collect::<Vec<_>>()
        });
        all = with.collect();
    }
    all.sort_by_key(|fans| fans.iter().filter(|it| **it == Fans::Tiles).count());
    all
}

/// The panels of a side with their holdings in these arrangements, at the largest of the scales that has room
/// for them. A little smaller they also get where no panel then needs an arm.
fn at_the_largest<'a>(
    scales: &[f32],
    order: &OrderOfHands,
    panels: &'a [Panel<'a>],
    fans: &[Fans],
) -> Option<Vec<Fitted<'a>>> {
    let mut largest = None;
    for scale in scales {
        let (fitted, has_room) = at_scale(*scale, order, panels, fans);
        if !has_room {
            continue;
        }
        if *scale < LARGE_ENOUGH || !fitted.iter().any(Fitted::is_beside_an_arm) {
            return Some(fitted);
        }
        largest.get_or_insert(fitted);
    }
    largest
}

/// The panels of a side with their cards at one scale, and whether all that stands on them has room.
fn at_scale<'a>(
    scale: f32,
    order: &OrderOfHands,
    panels: &'a [Panel<'a>],
    fans: &[Fans],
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
        let pictures = zip(zip(panels, &widths), fans);
        let pictures = pictures
            .map(|((it, width), fans)| Picture::of(it.example, inside(*width), scale, *fans));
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
    fn is_beside_an_arm(&self) -> bool {
        let mut torn = self.torn.iter().map(|(_, laid)| laid);
        self.laid.is_beside_an_arm() || torn.any(Laid::is_beside_an_arm)
    }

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
                picture.draw(column, art, aside.max(0.0), ABOVE_THE_NAME);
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
