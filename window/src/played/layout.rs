//! What the layout has put where: words that cannot be read, cards edged in gold, columns that scroll,
//! and the plates on the sides of Help.

use std::collections::BTreeMap;

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::input::touch::TouchPhase;
use bevy::prelude::*;
use bevy::text::{EditableText, TextLayoutInfo};
use bevy::ui::{CalculatedClip, ComputedStackIndex, UiGlobalTransform};
use bevy::window::WindowEvent;
use poker_unfolded::Seat;

use super::Played;
use crate::art::{Art, GOLD};
use crate::brought::Packed;
use crate::buttons::Area;
#[cfg(test)]
use crate::buttons::Cap;
use crate::cards::{self, CARD, LARGE_TILE, NEXT_CARD, TILE};
#[cfg(test)]
use crate::chip::{self, Chip};
#[cfg(test)]
use crate::fading::There;
#[cfg(test)]
use crate::fall::Where;
#[cfg(test)]
use crate::going::{Going, Part, Place};
#[cfg(test)]
use crate::lying::{Lies, Looks};
use crate::named::{Control, Covers};
#[cfg(test)]
use crate::opening::{Paper, Sheet, Veil};
use crate::outlined::{Outline, Paint};
use crate::paint::STILL;
use crate::pieces::{Painted, Piece};
use crate::plates::{BUT, PLAIN_PLATE, RIVALS_HAND, YOUR_HAND};
#[cfg(test)]
use crate::pot::LIGHT;
#[cfg(test)]
use crate::rolling::Rolling;
#[cfg(test)]
use crate::tossed::{Counts, OnItsWay};
#[cfg(test)]
use crate::tossing::Counted;

/// Where each card of the table lies: the board, yours, and the others' once they are shown.
const CARDS: [(&str, f32, f32); 13] = [
    ("board 1", 1124.0, 1444.0),
    ("board 2", 1332.0, 1444.0),
    ("board 3", 1540.0, 1444.0),
    ("board 4", 1748.0, 1444.0),
    ("board 5", 1956.0, 1444.0),
    ("yours 1", 560.0, 1378.0),
    ("yours 2", 814.0, 1378.0),
    ("Bram 1", 622.0, 1092.0),
    ("Bram 2", 743.0, 1092.0),
    ("Calla 1", 1778.0, 1046.0),
    ("Calla 2", 1899.0, 1046.0),
    ("Dorn 1", 2224.0, 1092.0),
    ("Dorn 2", 2345.0, 1092.0),
];

/// Where a box lies, and whether it is on show.
type Laid<'a> = (
    &'a ComputedNode,
    &'a UiGlobalTransform,
    &'a InheritedVisibility,
);

/// A chip of an event that moves some, in its pot or on its way.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub struct LaidChip {
    /// Which one of them it is.
    pub number: usize,
    pub is: Where,
    pub middle: Vec2,
    /// The higher, the nearer to the front of the window.
    pub depth: u32,
}

/// The pot or the pan of a side pot, with what stands on it and every chip in it, from the back to the front.
#[cfg(test)]
#[derive(Debug, PartialEq)]
pub struct LaidPot {
    pub area: Rect,
    pub number: String,
    pub chips: Vec<(Rect, Chip)>,
    /// So many of them lie behind its front.
    pub behind_the_front: usize,
    /// The faces beside it, from left to right, and what each shows: the first letter of a name, "you" for the
    /// owner's picture, or "a portrait".
    pub faces: Vec<(Rect, String)>,
}

/// A line that comes or goes.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineOnItsWay {
    /// How much is seen of it, from 0 to 1.
    pub there: f32,
    /// How large it is drawn for its size at rest.
    pub large: f32,
    pub middle: Vec2,
}

/// A sheet that is open or still closes.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaidSheet {
    /// Where its board is drawn.
    pub area: Rect,
    /// How much is seen of it, and of its veil if it has one, from 0 to 1.
    pub there: f32,
    pub veil: Option<f32>,
}

/// The table or the hall while the window goes from one place to another.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaidPlace {
    /// Where it is drawn.
    pub area: Rect,
    /// How much is seen of it, and of the words and buttons around the table, from 0 to 1.
    pub there: f32,
    pub around: f32,
}

/// How a button is seen now, against the area in which it can be pressed.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaidButton {
    pub area: Rect,
    pub is_closed: bool,
    /// How far it stands above that, and how far to the right.
    pub up: f32,
    pub aside: f32,
    /// How far its shadow reaches out below it, and how strong it is.
    pub shadow: f32,
    pub dark: f32,
}

/// A row on Help's page after a hand: of a hand that was shown, or of somebody who folded.
#[cfg(test)]
#[derive(Debug, PartialEq)]
pub struct LaidRow {
    pub area: Rect,
    /// Whether it has the gold line of whoever has won something.
    pub is_gold: bool,
    /// What stands in it beside its cards and pots, from left to right, or from the top down where all of it is
    /// centred.
    pub words: Vec<String>,
    /// Its cards from left to right, as in "K♠". One with a wide gold edge has a star after it, and one with a
    /// narrow edge a dot.
    pub cards: Vec<String>,
    pub pots: Vec<LaidPot>,
    /// Where everything lies that may not run into something else: the words, the cards, and each pot with the
    /// faces beside it.
    pub parts: Vec<(String, Rect)>,
}

/// A plate on one of the sides of Help.
#[derive(Debug, PartialEq)]
pub struct LaidPlate {
    pub area: Rect,
    /// The corners that it is drawn with, one after another. A plain one has none.
    pub outline: Vec<Vec2>,
    /// The same for the piece that is torn out of it, and where the words on that lie.
    pub torn: Option<(Vec<Vec2>, Vec<Rect>)>,
    /// Where the words lie that are on neither a card nor the piece.
    pub lines: Vec<Rect>,
    /// Whether it has a sentence in place of a hand.
    pub is_plain: bool,
    /// Whether the hand is the owner's.
    pub is_yours: bool,
    /// Its cards and tiles in the order in which they were drawn.
    pub cards: Vec<LaidCard>,
    /// Everything else that it says, from its top down.
    pub words: Vec<String>,
}

/// A card or a tile on a plate.
#[derive(Clone, Debug, PartialEq)]
pub struct LaidCard {
    /// Which form it has, by the name of its control.
    pub form: &'static str,
    /// The room that it takes.
    pub area: Rect,
    /// How wide it is itself, which is less where it is turned.
    pub width: f32,
    /// By how many degrees it is turned clockwise.
    pub turned: f32,
    /// The rank or the word on it.
    pub mark: String,
}

/// What Bevy laid out for the text inside the balloon's scrolling `"line"` column.
#[cfg(test)]
#[derive(Debug)]
pub struct LaidLine {
    pub size: f32,
    pub lines: usize,
    pub area: Rect,
    pub column: Rect,
    pub text: String,
}

/// A painted piece on show.
#[cfg(test)]
#[derive(Debug)]
pub struct LaidPiece {
    pub piece: Piece,
    pub area: Rect,
    /// What a test calls the box, if anything.
    pub name: Option<&'static str>,
    /// What stands on it.
    pub words: Vec<String>,
    /// How large one of its corners is drawn, in the still's pixels.
    pub corner: Vec2,
    /// How large the picture is that it is drawn from, in the pixels of the painted piece.
    pub picture: UVec2,
}

/// Words on show, and what they lie in or on.
struct Line {
    words: String,
    area: Rect,
    /// The box that they are written in, such as a button or a card.
    inside: Option<LaidBox>,
}

/// A box on show, and how far up it lies among all that overlap.
#[derive(Clone, Copy)]
struct LaidBox {
    area: Rect,
    order: u32,
}

/// What a test calls the button that this is part of.
pub fn button_around(world: &World, part: Entity) -> Option<&'static str> {
    let area = area_around(world, part)?;
    world.get::<Control>(area).map(|it| it.0)
}

/// The area of the button that this is part of.
fn area_around(world: &World, part: Entity) -> Option<Entity> {
    let around = |it: &Entity| Some(world.get::<ChildOf>(*it)?.0);
    let mut around = std::iter::successors(Some(part), around);
    around.find(|it| world.entity(*it).contains::<Area>())
}

/// Whether a node is drawn at full `UiTransform` scale, rather than inside the sheet's miniature
/// picture of the table.
fn is_full_size(place: &UiGlobalTransform) -> bool {
    place.to_scale_angle_translation().0.x >= 0.9
}

/// How much of a line's height the letters leave empty, above and as much below.
fn above_letters(font: &TextFont) -> f32 {
    match font.font_size {
        FontSize::Px(size) => 0.18 * size,
        _ => 0.0,
    }
}

/// Whether what a node holds can be scrolled into view, down or to the right.
fn that_scrolls(node: &Node) -> bool {
    [node.overflow.x, node.overflow.y].contains(&OverflowAxis::Scroll)
}

/// Whether this place lies inside an outline whose corners all point outwards.
#[cfg(feature = "undrawn")]
fn inside_of(outline: &[Vec2], place: Vec2) -> bool {
    let next = outline.iter().cycle().skip(1);
    let mut sides = outline
        .iter()
        .zip(next)
        .map(|(from, to)| (to - from).perp_dot(place - from) >= 0.0);
    let first = sides.next();
    sides.all(|side| Some(side) == first)
}

/// Where a node lies in physical pixels, taking any `UiTransform` scale into account.
fn physical_area(node: &ComputedNode, place: &UiGlobalTransform) -> Rect {
    let (scale, angle, translation) = place.to_scale_angle_translation();
    let turned = Vec2::from_angle(angle).abs();
    let size = node.size() * scale;
    let size = Vec2::new(size.dot(turned), size.dot(turned.yx()));
    Rect::from_center_size(translation, size)
}

/// Where a node lies on the table, whatever the scale of the display.
/// The room that a box takes, which is more than its size where it is turned.
fn area(node: &ComputedNode, place: &UiGlobalTransform) -> Rect {
    let scale = node.inverse_scale_factor();
    let physical = physical_area(node, place);
    Rect {
        min: physical.min * scale,
        max: physical.max * scale,
    }
}

/// Where a text's box and its laid-out glyphs reach, including ink that spills out of a fixed box
/// (without counting trailing spaces on wrapped lines).
fn text_area(node: &ComputedNode, info: &TextLayoutInfo, place: &UiGlobalTransform) -> Rect {
    let box_area = area(node, place);
    let (transform_scale, angle, _) = place.to_scale_angle_translation();
    let turned = Vec2::from_angle(angle).abs();
    let ink_x = info
        .glyphs
        .iter()
        .filter(|glyph| glyph.atlas_info.rect.width() > 0.0)
        .map(|glyph| glyph.position.x + 0.5 * glyph.atlas_info.rect.width())
        .fold(0.0_f32, f32::max);
    let drawn = Vec2::new(ink_x, info.size.y) * transform_scale;
    let drawn = Vec2::new(drawn.dot(turned), drawn.dot(turned.yx())) * node.inverse_scale_factor();
    Rect {
        min: box_area.min,
        max: box_area.max.max(box_area.min + drawn),
    }
}

impl Played {
    /// How high the topmost sheet or veil lies. What is lower is out of sight.
    fn cover(&mut self) -> Option<u32> {
        let world = self.app.world_mut();
        let mut covers = world.query_filtered::<&ComputedStackIndex, With<Covers>>();
        covers.iter(world).map(|cover| cover.0).max()
    }

    /// Every line of words on show that does not scroll, and every box that words are written in,
    /// with the backs of the cards, which have none. What the small picture of the table says is
    /// left out, and what lies under a sheet or a veil.
    fn written(&mut self) -> (Vec<Line>, Vec<LaidBox>) {
        let covered_up_to = self.cover();
        let world = self.app.world_mut();
        let mut images = world.query::<(&ImageNode, Laid, &ComputedStackIndex)>();
        let mut texts = world.query::<(
            &Text,
            &TextFont,
            &TextLayoutInfo,
            Laid,
            &ChildOf,
            &ComputedStackIndex,
        )>();
        let mut boxes = world.query::<(
            Laid,
            Option<&BackgroundColor>,
            Has<Painted>,
            &ComputedStackIndex,
        )>();
        let area = |(node, place, _): Laid| area(node, place);
        // What lies in a column that scrolls can be brought into view.
        let panels = world.query::<(&Node, Option<&ChildOf>)>();
        let world = &*world;
        let scrolls = |mut it: Entity| {
            while let Ok((node, parent)) = panels.get_manual(world, it) {
                match parent {
                    _ if that_scrolls(node) => return true,
                    Some(parent) => it = parent.0,
                    None => return false,
                }
            }
            false
        };
        // It is small in the picture on the sheet.
        let left_out = |place: &UiGlobalTransform, order: &ComputedStackIndex| {
            !is_full_size(place) || covered_up_to.is_some_and(|cover| order.0 < cover)
        };
        let mut lines = Vec::new();
        for (text, font, info, laid, parent, order) in texts.iter(world) {
            let (node, place, seen) = laid;
            if left_out(place, order) {
                continue;
            }
            if !seen.get() || node.size() == Vec2::ZERO || scrolls(parent.0) {
                continue;
            }
            let inside = boxes.get(world, parent.0).ok();
            let inside = inside.filter(|(_, colour, painted, _)| {
                *painted || colour.is_some_and(|it| it.0.alpha() > 0.5)
            });
            let mut letters = text_area(node, info, place);
            let empty = above_letters(font);
            letters.min.y += empty;
            letters.max.y -= empty;
            lines.push(Line {
                words: text.0.clone(),
                area: letters,
                inside: inside.map(|(laid, .., order)| LaidBox {
                    area: area(laid),
                    order: order.0,
                }),
            });
        }
        let art = world.resource::<Art>();
        let backs = images.iter(world).filter(|(image, laid, order)| {
            art.is_card_back(&image.image) && !left_out(laid.1, order)
        });
        let backs = backs.map(|(_, laid, order)| LaidBox {
            area: area(laid),
            order: order.0,
        });
        let boxes = lines.iter().filter_map(|line| line.inside);
        let boxes = boxes.chain(backs).collect();
        (lines, boxes)
    }

    /// What cannot be read: a line of words that is not whole inside the window and inside
    /// its box, or that runs into another line or into another box, unless its own lies over that.
    pub fn unreadable(&mut self) -> Vec<String> {
        let (lines, boxes) = self.written();
        assert!(lines.len() >= 3, "something is laid out");
        let window = Rect::from_corners(Vec2::ZERO, STILL);
        let holds = |outer: Rect, inner: Rect| {
            let outer = outer.inflate(1.0);
            outer.contains(inner.min) && outer.contains(inner.max)
        };
        let meet = |one: Rect, other: Rect| !one.intersect(other).inflate(-0.5).is_empty();
        let mut problems = Vec::new();
        for (
            index,
            Line {
                words,
                area,
                inside,
            },
        ) in lines.iter().enumerate()
        {
            let holder = inside.map_or(window, |it| it.area);
            if !holds(holder, *area) {
                problems.push(format!("{words:?} leaves {holder:?}: {area:?}"));
            }
            for other in lines[index + 1..].iter().filter(|it| meet(*area, it.area)) {
                let (there, it) = (other.area, &other.words);
                problems.push(format!("{words:?} {area:?} meets {it:?} {there:?}"));
            }
            for it in boxes
                .iter()
                .filter(|it| inside.is_none_or(|own| own.order <= it.order))
                .filter(|it| !holds(it.area, *area) && meet(*area, it.area))
            {
                let it = it.area;
                problems.push(format!("{words:?} {area:?} runs into a box at {it:?}"));
            }
        }
        problems
    }
}

impl Played {
    /// Every line of words in a column on show, from its top down, scrolled out of sight or not.
    pub fn lines_in(&mut self, column: &str) -> Vec<String> {
        let texts = self.texts_in(column);
        texts.into_iter().map(|(_, words)| words).collect()
    }

    /// Those lines, and where each lies as far as the column is scrolled now.
    pub fn texts_in(&mut self, column: &str) -> Vec<(Rect, String)> {
        let world = self.app.world_mut();
        let mut columns = world.query::<(Entity, &Control, &Node)>();
        let mut columns = columns.iter(world);
        let found = columns.find(|(_, control, node)| control.0 == column && that_scrolls(node));
        let column = found.expect("a column that scrolls").0;
        let texts = self.texts_under(column).into_iter();
        texts.map(|(_, area, words)| (area, words)).collect()
    }

    /// Every line of words in a part of the window, from its top down, and where each lies.
    fn texts_under(&mut self, part: Entity) -> Vec<(Entity, Rect, String)> {
        let world = self.app.world_mut();
        let texts = world.query::<(
            Entity,
            &Text,
            &TextLayoutInfo,
            &ComputedNode,
            &UiGlobalTransform,
        )>();
        let parents = world.query::<&ChildOf>();
        let world = &*world;
        let lies_in = |text: Entity| {
            let up = |it: &Entity| parents.get_manual(world, *it).ok().map(|parent| parent.0);
            std::iter::successors(Some(text), up).any(|it| it == part)
        };
        let lines = texts.iter_manual(world);
        let lines = lines.filter(|(text, ..)| lies_in(*text));
        let lines = lines.map(|(text, _, info, node, place)| (text, text_area(node, info, place)));
        let (texts, places): (Vec<_>, Vec<_>) = lines.unzip();
        let words = self.read_whole(texts.clone());
        let lines = texts.into_iter().zip(places).zip(words);
        let mut lines: Vec<_> = lines
            .map(|((text, area), words)| (text, area, words))
            .collect();
        lines.sort_by(|one, other| one.1.center().y.total_cmp(&other.1.center().y));
        lines
    }

    /// The plates on the two sides of Help, from the left to the right and from the top down.
    pub fn plates(&mut self) -> Vec<LaidPlate> {
        let world = self.app.world_mut();
        let mut outlined = world.query::<(Entity, &Control, &Outline)>();
        let outlined = outlined.iter(world);
        let outlined: Vec<(Entity, &str, Vec<Vec2>)> = outlined
            .map(|(it, control, outline)| (it, control.0, outline.0.clone()))
            .collect();
        let mut controls = world.query::<(
            Entity,
            &Control,
            &ComputedNode,
            &UiGlobalTransform,
            &ComputedStackIndex,
        )>();
        // In the order in which they are drawn.
        let mut controls: Vec<_> = controls.iter(world).collect();
        controls.sort_by_key(|it| it.4.0);
        let laid = controls.into_iter().map(|(it, control, node, place, _)| {
            let wide = node.size().x * node.inverse_scale_factor();
            let turned = place.to_scale_angle_translation().1.to_degrees();
            (it, control.0, area(node, place), [wide, turned])
        });
        let (cards, others): (Vec<_>, Vec<_>) =
            laid.partition(|(_, name, ..)| [CARD, NEXT_CARD, TILE, LARGE_TILE].contains(name));
        let parents: Vec<(Entity, Entity)> = {
            let mut parents = world.query_filtered::<(Entity, &ChildOf), With<Text>>();
            parents.iter(world).map(|(text, on)| (text, on.0)).collect()
        };
        // Each torn piece, with where its words lie.
        let pieces = outlined.iter().filter(|(_, name, _)| *name == BUT);
        let pieces: Vec<_> = pieces
            .map(|(piece, _, outline)| {
                let words = self.texts_under(*piece).into_iter();
                let words = words.map(|(text, area, _)| (text, area));
                (outline.clone(), words.collect::<Vec<_>>())
            })
            .collect();
        let mut plates = Vec::new();
        for (plate, name, area, _) in others {
            if ![RIVALS_HAND, YOUR_HAND, PLAIN_PLATE].contains(&name) {
                continue;
            }
            let outline = outlined.iter().find(|(it, ..)| *it == plate);
            let mut laid = LaidPlate {
                area,
                outline: outline.map_or(Vec::new(), |it| it.2.clone()),
                torn: None,
                lines: Vec::new(),
                is_plain: name == PLAIN_PLATE,
                is_yours: name == YOUR_HAND,
                cards: Vec::new(),
                words: Vec::new(),
            };
            let mut marks = BTreeMap::new();
            for (text, lies, words) in self.texts_under(plate) {
                let mut pieces = pieces.iter();
                let piece = pieces.find(|(_, texts)| texts.iter().any(|it| it.0 == text));
                if let Some((outline, texts)) = piece {
                    let lines = texts.iter().map(|it| it.1).collect();
                    laid.torn = Some((outline.clone(), lines));
                    laid.words.push(words);
                    continue;
                }
                let on = parents.iter().find(|(it, _)| *it == text).map(|it| it.1);
                match cards.iter().position(|(card, ..)| Some(*card) == on) {
                    Some(card) => drop(marks.insert(card, words)),
                    None => {
                        laid.lines.push(lies);
                        laid.words.push(words);
                    }
                }
            }
            let on_it = marks.into_iter().map(|(card, mark)| {
                let (_, form, area, [width, turned]) = cards[card];
                LaidCard {
                    form,
                    area,
                    width,
                    turned,
                    mark,
                }
            });
            laid.cards = on_it.collect();
            plates.push(laid);
        }
        let place = |plate: &LaidPlate| plate.area.min.x * 10.0 + plate.area.min.y;
        plates.sort_by(|one, other| place(one).total_cmp(&place(other)));
        plates
    }

    /// The corners of everything on show with this name that is drawn from an outline, from the top down.
    pub fn outlines_of(&mut self, name: &str) -> Vec<Vec<Vec2>> {
        let world = self.app.world_mut();
        let mut outlined = world.query::<(&Control, &Outline)>();
        let named = outlined.iter(world).filter(|(it, _)| it.0 == name);
        let mut outlines: Vec<Vec<Vec2>> = named.map(|(_, outline)| outline.0.clone()).collect();
        let top = |outline: &Vec<Vec2>| outline.iter().map(|it| it.y).fold(f32::MAX, f32::min);
        outlines.sort_by(|one, other| top(one).total_cmp(&top(other)));
        outlines
    }

    /// How everything on show with this name is painted that is drawn from an outline.
    pub fn paints_of(&mut self, name: &str) -> Vec<Paint> {
        let world = self.app.world_mut();
        let mut outlined = world.query::<(&Control, &Outline)>();
        let named = outlined.iter(world).filter(|(it, _)| it.0 == name);
        named.map(|(_, outline)| outline.1).collect()
    }

    /// Every line of words on show that lies in this place, but for those on a tag or a button, and where
    /// its letters are.
    pub fn lines_on(&mut self, place: Rect) -> Vec<(Rect, String)> {
        let (lines, _) = self.written();
        let on_a_sheet = |line: &Line| {
            line.inside
                .is_none_or(|it| it.area.contains(place.center()))
        };
        let there = lines.into_iter().filter(on_a_sheet);
        let there = there.filter(|line| place.contains(line.area.center()));
        there.map(|line| (line.area, line.words)).collect()
    }

    /// Where the control of this name lies.
    pub fn area_of(&mut self, name: &str) -> Rect {
        *self.areas_of(name).first().expect("the control")
    }

    /// The same of every one of this name, from the back to the front of the window.
    pub fn areas_of(&mut self, name: &str) -> Vec<Rect> {
        let world = self.app.world_mut();
        let mut controls = world.query::<(
            &Control,
            &ComputedNode,
            &UiGlobalTransform,
            &ComputedStackIndex,
        )>();
        let named = controls.iter(world).filter(|(it, ..)| it.0 == name);
        let mut named: Vec<_> = named.collect();
        named.sort_by_key(|(.., depth)| depth.0);
        let areas = named.into_iter();
        areas.map(|(_, node, place, _)| area(node, place)).collect()
    }

    /// Whether the one of this name is seen at this place on the still, and not cut off there by what it lies in.
    #[cfg(test)]
    pub fn is_seen_at(&mut self, name: &str, place: Vec2) -> bool {
        let world = self.app.world_mut();
        let mut controls = world.query::<(
            &Control,
            &ComputedNode,
            &UiGlobalTransform,
            Option<&CalculatedClip>,
        )>();
        let mut named = controls.iter(world).filter(|(it, ..)| it.0 == name);
        let (_, node, at, clip) = named.next().expect("the control");
        let physical = place / node.inverse_scale_factor();
        area(node, at).contains(place) && clip.is_none_or(|it| it.contains_point(physical))
    }

    /// How the one button of this name is seen now.
    #[cfg(test)]
    pub fn button_of(&mut self, name: &str) -> LaidButton {
        let buttons = self.buttons_of(name);
        assert_eq!(buttons.len(), 1, "{name}");
        buttons[0]
    }

    /// How each button of this name is seen now, from the top to the bottom and from the left to the right.
    #[cfg(test)]
    pub fn buttons_of(&mut self, name: &str) -> Vec<LaidButton> {
        let pixels = |it: Val| match it {
            Val::Px(it) => it,
            other => panic!("{other:?} is no number of pixels"),
        };
        let world = self.app.world_mut();
        let mut boards =
            world.query_filtered::<(Entity, &Painted, &UiTransform, &BoxShadow), With<Cap>>();
        let named = boards
            .iter(world)
            .filter_map(|(board, painted, at, shadow)| {
                let around = area_around(world, board)?;
                (world.get::<Control>(around)?.0 == name).then_some((around, painted, at, shadow))
            });
        let mut laid: Vec<LaidButton> = named
            .map(|(around, painted, at, shadow)| {
                let node = world.get::<ComputedNode>(around).expect("a box");
                let place = world.get::<UiGlobalTransform>(around).expect("its place");
                let below = shadow.iter().map(|it| {
                    let reach = [it.y_offset, it.spread_radius, it.blur_radius];
                    reach.map(pixels).iter().sum::<f32>()
                });
                LaidButton {
                    area: area(node, place),
                    is_closed: painted.piece == Piece::ClosedButton,
                    up: -pixels(at.translation.y),
                    aside: pixels(at.translation.x),
                    shadow: below.fold(0.0, f32::max),
                    dark: shadow.iter().map(|it| it.color.alpha()).sum(),
                }
            })
            .collect();
        laid.sort_by(|one, other| {
            let place = |it: &LaidButton| it.area.min;
            let (one, other) = (place(one), place(other));
            one.y.total_cmp(&other.y).then(one.x.total_cmp(&other.x))
        });
        laid
    }

    /// Which amount is seen on its way to the one in the field, and how strong.
    #[cfg(test)]
    pub fn rolls(&mut self) -> Option<(u32, f32)> {
        let world = self.app.world_mut();
        let mut numbers = world.query_filtered::<(&Node, &Text, &TextColor), With<Rolling>>();
        let (node, text, ink) = numbers.single(world).expect("one number");
        let is_seen = node.display != Display::None;
        is_seen.then(|| (text.0.parse().expect("a number"), ink.0.alpha()))
    }

    /// What can be pressed here without being a button.
    #[cfg(test)]
    pub fn pressed_without_a_button(&mut self) -> Vec<&'static str> {
        let world = self.app.world_mut();
        let mut pressed =
            world.query_filtered::<&Control, (With<crate::play::Press>, Without<Area>)>();
        pressed.iter(world).map(|it| it.0).collect()
    }

    /// Where everything of this name lies from the back to the front of the window.
    #[cfg(test)]
    pub fn depths_of(&mut self, name: &str) -> Vec<u32> {
        let world = self.app.world_mut();
        let mut controls = world.query::<(&Control, &ComputedStackIndex)>();
        let named = controls.iter(world).filter(|(it, _)| it.0 == name);
        named.map(|(_, depth)| depth.0).collect()
    }

    /// The same of every line that says just this.
    #[cfg(test)]
    pub fn depths_of_line(&mut self, says: &str) -> Vec<u32> {
        let world = self.app.world_mut();
        let mut lines = world.query::<(&Text, &ComputedStackIndex)>();
        let those = lines.iter(world).filter(|(it, _)| it.0 == says);
        those.map(|(_, depth)| depth.0).collect()
    }

    /// How soft the shadow of each one of this name is, from the back to the front of the window. It grows softer the
    /// higher something is in the air.
    #[cfg(test)]
    pub fn shadows_of(&mut self, name: &str) -> Vec<f32> {
        let world = self.app.world_mut();
        let mut controls = world.query::<(&Control, &BoxShadow, &ComputedStackIndex)>();
        let named = controls.iter(world).filter(|(it, ..)| it.0 == name);
        let mut named: Vec<_> = named.collect();
        named.sort_by_key(|(.., depth)| depth.0);
        let blur = |shadow: &BoxShadow| match shadow[0].blur_radius {
            Val::Px(it) => it,
            other => panic!("{other:?} is no number of pixels"),
        };
        named.iter().map(|(_, shadow, _)| blur(shadow)).collect()
    }

    /// Every word, picture, edge and shadow in the window, with where it is, on show or not.
    #[cfg(test)]
    pub fn everything(&mut self) -> Vec<String> {
        let world = self.app.world_mut();
        let mut texts = world.query::<(&Text, &ComputedNode, &UiGlobalTransform)>();
        let mut images = world.query::<(
            &ImageNode,
            Option<&Painted>,
            &ComputedNode,
            &UiGlobalTransform,
        )>();
        let mut edges = world.query::<(
            AnyOf<(&bevy::ui::Outline, &BorderColor, &BoxShadow)>,
            &ComputedNode,
            &UiGlobalTransform,
        )>();
        let edges = edges
            .iter(world)
            .map(|(edges, node, place)| format!("{edges:?} {:?} {place:?}", node.size()));
        let texts = texts.iter(world).map(|(text, node, place)| {
            let words = &text.0;
            format!("{words:?} {:?} {place:?}", node.size())
        });
        let images = images.iter(world).map(|(image, painted, node, place)| {
            // The pieces are cut to size in no fixed order.
            let picture = match painted {
                Some(painted) => format!("{:?}", painted.piece),
                None => format!("{:?}", image.image.id()),
            };
            format!("{picture} {:?} {place:?}", node.size())
        });
        let mut everything: Vec<_> = texts.chain(images).chain(edges).collect();
        everything.sort();
        everything
    }

    /// The painted pieces on show, from the back to the front.
    #[cfg(test)]
    pub fn pieces(&mut self) -> Vec<LaidPiece> {
        let world = self.app.world_mut();
        let pictures = world.resource::<Assets<Image>>().iter();
        let pictures: std::collections::HashMap<_, _> =
            pictures.map(|(it, image)| (it, image.size())).collect();
        let mut painted = world.query::<(
            Entity,
            &Painted,
            &ImageNode,
            Laid,
            &ComputedStackIndex,
            Option<&Control>,
        )>();
        let mut found: Vec<_> = painted
            .iter(world)
            .filter(|(_, _, _, (node, place, seen), ..)| {
                seen.get() && is_full_size(place) && !node.is_empty()
            })
            .map(|(it, painted, image, (node, place, _), order, control)| {
                let NodeImageMode::Sliced(slicer) = &image.image_mode else {
                    panic!("{painted:?} is not cut to its size");
                };
                // The engine leaves the padding of a box unpainted otherwise.
                assert_eq!(image.visual_box, VisualBox::BorderBox, "{painted:?}");
                // The engine cuts a box that it measures as the still does, in any window.
                let corner = slicer.border.min_inset * slicer.max_corner_scale;
                let laid = LaidPiece {
                    piece: painted.piece,
                    area: area(node, place),
                    name: control.map(|it| it.0).or_else(|| button_around(world, it)),
                    words: Vec::new(),
                    corner,
                    picture: pictures[&image.image.id()],
                };
                (order.0, it, laid)
            })
            .collect();
        found.sort_by_key(|(order, ..)| *order);
        let texts = world.query_filtered::<(Entity, &ChildOf), With<Text>>();
        let on: Vec<(Entity, Entity)> = texts
            .iter_manual(world)
            .map(|(text, on)| (text, on.0))
            .collect();
        let mut pieces = Vec::new();
        for (_, piece, mut laid) in found {
            let texts = on.iter().filter(|(_, it)| *it == piece);
            laid.words = self.read_whole(texts.map(|it| it.0).collect());
            pieces.push(laid);
        }
        pieces
    }

    /// The piece that these words stand on.
    #[cfg(test)]
    pub fn piece_under(&mut self, words: &str) -> Piece {
        let pieces = self.pieces();
        let laid = pieces
            .iter()
            .find(|it| it.words.iter().any(|it| it == words));
        laid.unwrap_or_else(|| panic!("{words:?} stands on no painted piece: {pieces:#?}"))
            .piece
    }

    /// Every box on show that has a colour of its own in place of a painted piece, but for a card or
    /// the place of one, and what lies behind a face or a letter and around the small table. A key, a
    /// rule and a scrollbar are smaller than a box for words.
    #[cfg(test)]
    pub fn unpainted(&mut self) -> Vec<Rect> {
        use crate::marks;

        let cards = CARDS.map(|(name, ..)| self.card(name).inflate(2.0));
        let world = self.app.world_mut();
        type Coloured<'a> = (
            Laid<'a>,
            &'a BackgroundColor,
            &'a BorderColor,
            Option<&'a Control>,
        );
        let mut boxes = world.query_filtered::<Coloured, Without<ImageNode>>();
        let may_be_plain = [
            "portrait",
            "face tile",
            "round face",
            "tonight",
            "open",
            "round corners",
            TILE,
            LARGE_TILE,
            marks::RED_DISC,
            marks::GREEN_DISC,
            marks::EQUALS,
            marks::FAINT,
        ];
        boxes
            .iter(world)
            .filter(|((node, place, seen), fill, edge, control)| {
                let edged = node.border().min_inset.x > 0.0 && edge.left.alpha() > 0.0;
                let coloured = seen.get() && (fill.0.alpha() > 0.0 || edged);
                let plain = control.is_some_and(|it| may_be_plain.contains(&it.0));
                coloured && is_full_size(place) && !plain
            })
            .map(|((node, place, _), ..)| area(node, place))
            .filter(|it| it.width() >= 40.0 && it.height() >= 40.0 && it.size() != STILL)
            .filter(|it| {
                !cards
                    .iter()
                    .any(|card| card.contains(it.min) && card.contains(it.max))
            })
            .collect()
    }

    /// The family of the typeface that these words are set in, or both when they stand in two places that differ.
    #[cfg(test)]
    pub fn typeface_of(&mut self, words: &str) -> String {
        let texts = self.full_size_texts().into_iter();
        let texts = texts.filter(|(.., text)| text == words);
        let world = self.app.world();
        let fonts = texts.map(|(text, ..)| &world.get::<TextFont>(text).expect("its font").font);
        let families = fonts.map(|font| match font {
            FontSource::Family(family) => family.to_string(),
            other => panic!("no family: {other:?}"),
        });
        let families: std::collections::BTreeSet<String> = families.collect();
        assert!(!families.is_empty(), "no {words:?}");
        Vec::from_iter(families).join(" and ")
    }

    /// The colour of what is typed into this field.
    #[cfg(test)]
    pub fn ink_in(&mut self, field: &str) -> Color {
        let world = self.app.world_mut();
        let mut fields = world.query::<(&Control, &TextColor)>();
        let ink = fields.iter(world).find(|(it, _)| it.0 == field);
        ink.expect("the field").1.0
    }

    /// The size of the type in which a text ends with these words.
    pub fn size_of(&mut self, words: &str) -> f32 {
        *self.sizes_of(words).first().expect("the words")
    }

    /// The sizes of the type in which every text ending with these words is set, smallest first.
    pub fn sizes_of(&mut self, words: &str) -> Vec<f32> {
        let world = self.app.world_mut();
        let mut texts = world.query::<(AnyOf<(&Text, &TextSpan)>, &TextFont)>();
        let mut sizes: Vec<f32> = texts
            .iter(world)
            .filter(|((text, span), _)| {
                text.is_some_and(|it| it.0.ends_with(words))
                    || span.is_some_and(|it| it.0.ends_with(words))
            })
            .map(|(_, font)| match font.font_size {
                FontSize::Px(size) => size,
                other => panic!("no size in pixels: {other:?}"),
            })
            .collect();
        sizes.sort_by(f32::total_cmp);
        sizes
    }

    /// The colour of this whole text.
    pub fn colour_of(&mut self, words: &str) -> Color {
        let world = self.app.world_mut();
        let mut texts = world.query::<(&Text, &TextColor)>();
        let text = texts.iter(world).find(|(text, _)| text.0 == words);
        text.expect("the words").1.0
    }

    /// Each span's text and colour inside the visible full-size text matching `words`.
    pub fn span_colours_of(&mut self, words: &str) -> Vec<(String, Color)> {
        let entity = self
            .full_size_texts()
            .into_iter()
            .find(|(_, _, text)| text == words)
            .map(|(entity, ..)| entity)
            .unwrap_or_else(|| panic!("no text {words:?}"));
        let world = self.app.world_mut();
        let children: Vec<Entity> = world
            .get::<Children>(entity)
            .map(|children| children.iter().collect())
            .unwrap_or_default();
        children
            .into_iter()
            .filter_map(|child| {
                let span = world.get::<TextSpan>(child)?;
                let colour = world.get::<TextColor>(child)?;
                Some((span.0.clone(), colour.0))
            })
            .collect()
    }

    /// How wide this text is, wherever it stands, from the smallest on.
    pub fn widths_of(&mut self, words: &str) -> Vec<f32> {
        let world = self.app.world_mut();
        let mut texts = world.query::<(&Text, &ComputedNode)>();
        let texts = texts.iter(world).filter(|(text, _)| text.0 == words);
        let widths = texts.map(|(_, node)| node.size().x * node.inverse_scale_factor());
        let mut widths: Vec<f32> = widths.collect();
        widths.sort_by(f32::total_cmp);
        widths
    }

    /// How many cards that begin in this part have a gold edge.
    #[cfg(test)]
    pub fn gold_in(&mut self, area: Rect) -> usize {
        let world = self.app.world_mut();
        let mut shapes = world.query::<(&ComputedNode, &UiGlobalTransform, &BorderColor)>();
        let shapes = shapes.iter(world).filter(|(node, place, edge)| {
            let corner = place.translation - 0.5 * node.size();
            edge.top == GOLD && area.contains(corner * node.inverse_scale_factor())
        });
        shapes.count()
    }

    /// The cards that have a gold edge.
    pub fn gold(&mut self) -> Vec<&'static str> {
        let world = self.app.world_mut();
        let mut shapes = world.query::<(&ComputedNode, &UiGlobalTransform, &BorderColor)>();
        let shapes: Vec<(Vec2, bool)> = shapes
            .iter(world)
            .map(|(node, place, edge)| {
                let corner = place.translation - 0.5 * node.size();
                (corner * node.inverse_scale_factor(), edge.top == GOLD)
            })
            .collect();
        let gold = CARDS.into_iter().filter(|&(_, x, y)| {
            let lies = |at: Vec2| at.distance(Vec2::new(x, y)) < 1.0;
            shapes.iter().any(|&(at, gold)| gold && lies(at))
        });
        gold.map(|(card, ..)| card).collect()
    }

    /// How wide the line is that shows around this card, and how strongly a light in the colour of gold shines
    /// around it, or `None` where it doesn't lie face up.
    #[cfg(test)]
    pub fn gold_around(&mut self, name: &str) -> Option<(f32, f32)> {
        let middle = self.card(name).center();
        let world = self.app.world_mut();
        let mut cards = world.query::<(
            &ComputedNode,
            &UiGlobalTransform,
            &bevy::ui::Outline,
            &BoxShadow,
        )>();
        let mut cards = cards.iter(world);
        let lies = |(node, place, ..): &(&ComputedNode, &UiGlobalTransform, _, _)| {
            area(node, place).center().distance(middle) < 1.0
        };
        let (_, _, line, around) = cards.find(lies)?;
        let Val::Px(width) = line.width else {
            panic!("{line:?}");
        };
        let gold = around.iter().map(|it| it.color.to_srgba());
        let gold = gold.filter(|it| it.red > 0.5).map(|it| it.alpha);
        Some((width * line.color.alpha(), gold.sum()))
    }

    /// What has this line around it on the wall, by the names of the portraits and the mirror, row by
    /// row: the gold one of "tonight" or the pale one of what is "open".
    pub fn lined(&mut self, line: &str) -> Vec<&'static str> {
        let world = self.app.world_mut();
        let mut lines = world.query::<(&Control, &ChildOf)>();
        let mut names = world.query::<&Control>();
        let lines = lines.iter(world).filter(|(it, _)| it.0 == line);
        let on: Vec<Entity> = lines.map(|(_, on)| on.0).collect();
        let names = on.into_iter().map(|on| names.get(world, on));
        let names = names.map(|it| it.expect("a portrait or the mirror").0);
        let mut names: Vec<_> = names.collect();
        names.sort_by_key(|name| {
            let place = self.area_of(name).min.round().as_ivec2();
            (place.y, place.x)
        });
        names
    }

    /// Which of the eight frames, counted from 1, hangs around this portrait.
    #[cfg(test)]
    pub fn frame_of(&mut self, portrait: &str) -> usize {
        let place = self.area_of(portrait);
        let frames = self.app.world().resource::<Art>().frames.clone();
        let hangs_there = |frame: &Handle<Image>| {
            let areas = self.image_areas(std::slice::from_ref(frame), true);
            areas.iter().any(|it| place.contains(it.center()))
        };
        1 + frames.iter().position(hangs_there).expect("a frame")
    }

    /// The main pot on the table, if it is there.
    #[cfg(test)]
    pub fn pot(&mut self) -> Option<LaidPot> {
        self.pots().into_iter().next()
    }

    /// Every main pot on show: the one on the table, and that in the picture of it on the sheet.
    #[cfg(test)]
    pub fn pots(&mut self) -> Vec<LaidPot> {
        let mut pots = self.pots_called("pot");
        pots.sort_by(|one, other| other.area.width().total_cmp(&one.area.width()));
        pots
    }

    /// The pans of the side pots on the table, from left to right.
    #[cfg(test)]
    pub fn pans(&mut self) -> Vec<LaidPot> {
        let mut pans = self.pots_called("pan");
        pans.sort_by(|one, other| one.area.min.x.total_cmp(&other.area.min.x));
        for (area, shows) in self.round_faces(false) {
            let beside = pans.iter_mut().rfind(|pan| pan.area.min.x < area.min.x);
            beside.expect("its pan").faces.push((area, shows));
        }
        pans
    }

    /// The rows on Help's page after a hand, from the top down and from left to right.
    #[cfg(test)]
    pub fn rows_in_help(&mut self) -> Vec<LaidRow> {
        let mut pots = self.pots_called("pot in help");
        pots.extend(self.pots_called("pan in help"));
        pots.sort_by(|one, other| one.area.min.x.total_cmp(&other.area.min.x));
        let faces = self.round_faces(true);
        for (area, shows) in &faces {
            let beside = |pot: &&mut LaidPot| {
                let foot = pot.area.max.y;
                pot.area.min.x < area.min.x && (foot - area.center().y).abs() < area.height()
            };
            // Whoever brought no picture along has a face with a letter in their row too.
            if let Some(pot) = pots.iter_mut().rfind(beside) {
                pot.faces.push((*area, shows.clone()));
            }
        }
        let cards = self.cards_in_the_rows();
        let (lines, _) = self.written();
        let mut rows = Vec::new();
        for (area, is_gold) in self.rows() {
            let cards: Vec<_> = cards
                .iter()
                .filter(|it| area.contains(it.0.center()))
                .collect();
            let pots = pots.extract_if(.., |it| area.contains(it.area.center()));
            let pots: Vec<_> = pots.collect();
            let taken = cards.iter().map(|it| it.0);
            let taken = taken.chain(pots.iter().map(|it| it.area));
            let taken: Vec<Rect> = taken.chain(faces.iter().map(|it| it.0)).collect();
            let lines = lines.iter().filter(|line| {
                let place = line.area.center();
                area.contains(place) && !taken.iter().any(|it| it.contains(place))
            });
            let mut lines: Vec<_> = lines.map(|line| (line.words.clone(), line.area)).collect();
            let middle = area.center().x;
            let are_centred = lines
                .iter()
                .all(|it| (it.1.center().x - middle).abs() < 6.0);
            lines.sort_by_key(|(_, it)| {
                let along = if are_centred {
                    0
                } else {
                    it.min.x.round() as i32
                };
                (along, it.min.y.round() as i32)
            });
            let mut parts = lines.clone();
            parts.extend(cards.iter().map(|(area, card)| (card.clone(), *area)));
            // The handle of a pan reaches over the faces beside it.
            parts.extend(pots.iter().map(|pot| {
                let faces = pot.faces.iter().map(|it| it.0);
                let whole = faces.fold(pot.area, |whole, face| whole.union(face));
                (format!("the pot of {}", pot.number), whole)
            }));
            rows.push(LaidRow {
                area,
                is_gold,
                words: lines.into_iter().map(|it| it.0).collect(),
                cards: cards.into_iter().map(|it| it.1.clone()).collect(),
                pots,
                parts,
            });
        }
        assert_eq!(pots, [], "every pot stands in a row");
        rows
    }

    /// Where those rows lie, each with whether it is a gold one.
    #[cfg(test)]
    fn rows(&mut self) -> Vec<(Rect, bool)> {
        let rows = self.pieces().into_iter();
        let rows = rows.filter(|it| it.name == Some("row in help"));
        let mut rows: Vec<_> = rows
            .map(|it| (it.area, it.piece == Piece::GoldRow))
            .collect();
        rows.sort_by(|(one, _), (other, _)| {
            let down = one.min.y.total_cmp(&other.min.y);
            down.then(one.min.x.total_cmp(&other.min.x))
        });
        rows
    }

    /// The cards in those rows from left to right, with their edges as in [`LaidRow::cards`]. Those on the table
    /// lie under the page.
    #[cfg(test)]
    fn cards_in_the_rows(&mut self) -> Vec<(Rect, String)> {
        use poker_unfolded::Suit;
        let forms = [
            &cards::OF_TWO_HANDS,
            &cards::OF_THREE_HANDS,
            &cards::OF_FOUR_HANDS,
        ];
        let cover = self.cover();
        let world = self.app.world_mut();
        let art = world.resource::<Art>();
        let suits = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];
        let suits = suits.map(|suit| (art.pip(suit), ["♣", "♦", "♥", "♠"][suit as usize]));
        let mut shapes = world.query::<(Entity, &BorderColor, Laid, &ComputedStackIndex)>();
        let mut images = world.query::<(&ImageNode, &ChildOf)>();
        let cards = shapes
            .iter(world)
            .filter(|(.., order)| cover.is_some_and(|cover| order.0 > cover))
            .filter_map(|(card, edge, (node, place, _), _)| {
                let area = area(node, place);
                let form = forms
                    .into_iter()
                    .find(|form| area.size().distance(Vec2::new(form.width, form.height)) < 2.0)?;
                let gold = node.outline_width() * node.inverse_scale_factor();
                let edge = match edge.top == GOLD {
                    true if gold > 0.017 * form.width => "*",
                    true => "·",
                    false => "",
                };
                Some((card, area, edge))
            });
        let cards: Vec<_> = cards.collect();
        let marked = cards.into_iter().filter_map(|(card, area, edge)| {
            let world = self.app.world_mut();
            let mut on_it = images.iter(world).filter(|(_, on)| on.0 == card);
            let suit = on_it.find_map(|(image, _)| suits.iter().find(|it| it.0 == image.image));
            // The place of a card on the board that never came has none.
            let suit = suit?.1;
            let rank: String = self.texts_under(card).into_iter().map(|it| it.2).collect();
            Some((area, format!("{rank}{suit}{edge}")))
        });
        let mut marked: Vec<_> = marked.collect();
        marked.sort_by(|one, other| one.0.min.x.total_cmp(&other.0.min.x));
        marked
    }

    /// Every chip that is to be seen while some move, by its number.
    #[cfg(test)]
    pub fn moving_chips(&mut self) -> Vec<LaidChip> {
        let world = self.app.world_mut();
        let mut chips = world.query::<(&OnItsWay, &Where, Laid, &ComputedStackIndex)>();
        let seen = chips.iter(world).filter(|(_, _, laid, _)| laid.2.get());
        let chips = seen.map(|(number, is, laid, depth)| LaidChip {
            number: number.0,
            is: *is,
            middle: area(laid.0, laid.1).center(),
            depth: depth.0,
        });
        let mut chips: Vec<_> = chips.collect();
        chips.sort_by_key(|it| it.number);
        chips
    }

    /// What a number says that counts chips on their way, how large it is for its size at rest, and its middle.
    #[cfg(test)]
    pub fn counting(&mut self, what: Counted) -> Option<(String, f32, Vec2)> {
        let world = self.app.world_mut();
        let mut numbers = world.query::<(&Counts, &Text, &UiGlobalTransform)>();
        let (_, says, place) = numbers.iter(world).find(|it| it.0.0 == what)?;
        let (scale, _, middle) = place.to_scale_angle_translation();
        Some((says.0.clone(), scale.x, middle))
    }

    /// The same of every control with this name that is seen at all, from left to right.
    #[cfg(test)]
    pub fn controls_on_their_way(&mut self, name: &str) -> Vec<LineOnItsWay> {
        let world = self.app.world_mut();
        let mut controls = world.query::<(&Control, &There, Laid)>();
        let controls = controls.iter(world);
        let named = controls.filter(|(control, _, laid)| control.0 == name && laid.2.get());
        let mut named: Vec<LineOnItsWay> = named
            .map(|(_, there, laid)| LineOnItsWay {
                there: there.0,
                large: laid.1.to_scale_angle_translation().0.x,
                middle: area(laid.0, laid.1).center(),
            })
            .collect();
        named.sort_by(|one, other| one.middle.x.total_cmp(&other.middle.x));
        named
    }

    /// Where everything of this name lies of which something is seen, and how much, from left to right.
    #[cfg(test)]
    pub fn seen_by_name(&mut self, name: &str) -> Vec<(Rect, f32)> {
        let world = self.app.world_mut();
        let mut controls = world.query::<(&Control, &There, Laid)>();
        let named = controls.iter(world);
        let named = named.filter(|(it, there, laid)| it.0 == name && laid.2.get() && there.0 > 0.0);
        let mut named: Vec<_> = named
            .map(|(_, there, laid)| (area(laid.0, laid.1), there.0))
            .collect();
        named.sort_by(|one, other| one.0.min.x.total_cmp(&other.0.min.x));
        named
    }

    /// Where the part of this scrollbar lies that moves.
    #[cfg(test)]
    pub fn thumb_of(&mut self, scrollbar: &str) -> Rect {
        let world = self.app.world_mut();
        let mut bars = world.query::<(&Control, &Children)>();
        let mut thumbs = world
            .query_filtered::<(&ComputedNode, &UiGlobalTransform), With<bevy::ui_widgets::ScrollbarThumb>>();
        let (_, inside) = bars.iter(world).find(|it| it.0.0 == scrollbar).expect("it");
        let thumb = inside.iter().find_map(|it| thumbs.get(world, it).ok());
        let (node, place) = thumb.expect("what moves on it");
        area(node, place)
    }

    /// How much is seen of each chip that lies in something of this name.
    #[cfg(test)]
    pub fn chips_seen_in(&mut self, name: &str) -> Vec<f32> {
        let world = self.app.world_mut();
        let mut controls = world.query::<(Entity, &Control)>();
        let mut chips = world.query::<(&MaterialNode<chip::Paint>, &ChildOf)>();
        let mut lies_in = world.query::<&ChildOf>();
        let named: Vec<_> = controls
            .iter(world)
            .filter(|(_, it)| it.0 == name)
            .map(|(entity, _)| entity)
            .collect();
        let paints = world.resource::<Assets<chip::Paint>>();
        let lies_in = lies_in.query(world);
        let there = chips.iter(world).filter(|(_, chip)| {
            let mut around = lies_in.iter_ancestors(chip.parent());
            around.any(|it| named.contains(&it))
        });
        let there = there.filter_map(|(paint, _)| paints.get(&paint.0));
        there.map(chip::Paint::there).collect()
    }

    /// How this sheet is seen now, if it is at all.
    #[cfg(test)]
    pub fn sheet_on_show(&mut self, which: Sheet) -> Option<LaidSheet> {
        let world = self.app.world_mut();
        let mut papers = world.query::<(&Paper, &There, &Children)>();
        let mut boards =
            world.query_filtered::<(&ComputedNode, &UiGlobalTransform), With<Painted>>();
        let mut veils = world.query::<(&Veil, &There)>();
        let papers: Vec<_> = papers.iter(world).filter(|it| it.0.0 == which).collect();
        assert!(papers.len() < 2, "{which:?} is there twice");
        let (_, there, holds) = papers.into_iter().next()?;
        let board = holds.iter().find_map(|it| boards.get(world, it).ok());
        let (node, place) = board.expect("its board");
        let veil = veils.iter(world).find(|it| it.0.0 == which);
        Some(LaidSheet {
            area: area(node, place),
            there: there.0,
            veil: veil.map(|it| it.1.0),
        })
    }

    /// How this place is drawn while the window leaves it or comes to it, if it does.
    #[cfg(test)]
    pub fn on_its_way(&mut self, place: Place) -> Option<LaidPlace> {
        let world = self.app.world_mut();
        let going = world.resource::<Going>();
        if !going.leaves(place) && !going.comes_to(place) {
            return None;
        }
        let mut parts = world.query::<(&Part, &ComputedNode, &UiGlobalTransform, &There)>();
        let parts: Vec<_> = parts.iter(world).collect();
        let of = |part: Part| *parts.iter().find(|it| *it.0 == part).expect("this part");
        let (_, node, at, there) = of(match place {
            Place::Hall => Part::Hall,
            Place::Table => Part::Cut,
            Place::Sheet => panic!("the sheet doesn't move"),
        });
        Some(LaidPlace {
            area: area(node, at),
            there: there.0,
            around: of(Part::Around).3.0,
        })
    }

    /// What stands in the two fields of the owner's page as long as they are seen.
    #[cfg(test)]
    pub fn fields_of_the_hall(&mut self) -> Vec<String> {
        let world = self.app.world_mut();
        let mut fields = world
            .query_filtered::<(&EditableText, &InheritedVisibility), With<crate::writing::Writes>>(
            );
        let seen = fields.iter(world).filter(|(_, seen)| seen.get());
        let mut texts: Vec<String> = seen.map(|(text, _)| text.value().to_string()).collect();
        texts.sort();
        texts
    }

    /// Where every card lies on the table that is on its way, and on the small picture on the sheet.
    #[cfg(test)]
    pub fn cards_of_both_tables(&mut self) -> [Vec<Rect>; 2] {
        let world = self.app.world_mut();
        let mut cards = world.query::<(Entity, &Lies, &ComputedNode, &UiGlobalTransform)>();
        let mut pictures = world.query_filtered::<&Control, ()>();
        let mut lies_in = world.query::<&ChildOf>();
        let (pictures, lies_in) = (pictures.query(world), lies_in.query(world));
        let (small, large): (Vec<_>, Vec<_>) = cards
            .iter(world)
            .filter(|it| it.1.looks.pose().is_some())
            .partition(|(card, ..)| {
                let mut around = lies_in.iter_ancestors(*card);
                around.any(|it| pictures.get(it).is_ok_and(|it| it.0 == "picture"))
            });
        [large, small].map(|them| {
            let mut areas: Vec<Rect> = them.iter().map(|it| area(it.2, it.3)).collect();
            areas.sort_by(|one, other| {
                let key = |it: &Rect| (it.min.x, it.min.y, it.max.x);
                key(one).partial_cmp(&key(other)).expect("a place")
            });
            areas
        })
    }

    /// How many cards with this name lie there with their face up.
    #[cfg(test)]
    pub fn faces_of(&mut self, name: &str) -> usize {
        let world = self.app.world_mut();
        let mut cards = world.query::<(&Control, &Lies)>();
        let named = cards.iter(world).filter(|(it, _)| it.0 == name);
        named
            .filter(|(_, it)| matches!(it.looks, Looks::Card { .. }))
            .count()
    }

    /// How this whole line is seen that may be on its way to where it stands at rest, if anything is seen of it.
    #[cfg(test)]
    pub fn line_on_its_way(&mut self, words: &str) -> Option<LineOnItsWay> {
        let world = self.app.world_mut();
        let mut texts = world.query::<(&Text, &TextColor, Laid)>();
        let mut texts = texts.iter(world);
        let (_, colour, laid) = texts.find(|(text, _, laid)| text.0 == words && laid.2.get())?;
        Some(LineOnItsWay {
            there: colour.0.alpha(),
            large: laid.1.to_scale_angle_translation().0.x,
            middle: area(laid.0, laid.1).center(),
        })
    }

    /// The pots and pans that stand at whoever won them, from left to right.
    #[cfg(test)]
    pub fn won(&mut self) -> Vec<LaidPot> {
        let mut won = self.pots_called("won pot");
        won.extend(self.pots_called("won pan"));
        won.sort_by(|one, other| one.area.min.x.total_cmp(&other.area.min.x));
        won
    }

    /// The round faces beside the side pots, from left to right, and what each shows: those on the table, or
    /// those in Help over it.
    #[cfg(test)]
    fn round_faces(&mut self, in_help: bool) -> Vec<(Rect, String)> {
        let cover = self.cover();
        let world = self.app.world_mut();
        let you = world.resource::<Art>().you.clone();
        let mut controls = world.query::<(Entity, &Control, Laid, &ComputedStackIndex)>();
        let faces = controls.iter(world).filter(|it| {
            let is_there = it.1.0 == "round face" && it.2.2.get();
            is_there && cover.is_some_and(|cover| it.3.0 > cover) == in_help
        });
        let faces: Vec<_> = faces
            .map(|(it, _, laid, _)| (it, area(laid.0, laid.1)))
            .collect();
        let mut images = world.query::<(&ImageNode, &ChildOf)>();
        let images: Vec<_> = images
            .iter(world)
            .map(|(image, on)| (on.0, image.image.clone()))
            .collect();
        let mut found: Vec<_> = faces
            .into_iter()
            .map(|(face, area)| {
                let shows = match images.iter().find(|(on, _)| *on == face) {
                    Some((_, image)) if Some(image) == you.as_ref() => "you".to_owned(),
                    Some(_) => "a portrait".to_owned(),
                    None => self.texts_under(face).into_iter().map(|it| it.2).collect(),
                };
                (area, shows)
            })
            .collect();
        found.sort_by(|one, other| one.0.min.x.total_cmp(&other.0.min.x));
        found
    }

    #[cfg(test)]
    fn pots_called(&mut self, name: &str) -> Vec<LaidPot> {
        let world = self.app.world_mut();
        let mut controls = world.query::<(Entity, &Control, Laid)>();
        let pots = controls.iter(world);
        let pots = pots.filter(|(_, it, laid)| it.0 == name && laid.2.get());
        let pots: Vec<_> = pots
            .map(|(it, _, laid)| (it, area(laid.0, laid.1)))
            .collect();
        let drawn = world.query::<(
            Option<(&Chip, Option<&Where>)>,
            Has<ImageNode>,
            Option<&ZIndex>,
            Laid,
        )>();
        let mut found = Vec::new();
        for (pot, area_of_it) in pots {
            let world = self.app.world();
            let (mut chips, mut behind_the_front) = (Vec::new(), 0);
            let parts = world.get::<Children>(pot).expect("its parts").iter();
            let parts = parts.map(|it| drawn.get_manual(world, it).expect("a part"));
            let mut parts: Vec<_> = parts.collect();
            parts.sort_by_key(|(_, _, over, _)| over.map_or(0, |it| it.0));
            for (chip, is_picture, _, laid) in parts {
                if let Some((chip, is)) = chip {
                    // Those on their way are not in it.
                    if laid.2.get() && is.is_none_or(|it| *it == Where::InThePot) {
                        chips.push((area(laid.0, laid.1), *chip));
                    }
                } else if is_picture {
                    // The front of the pot is the last picture.
                    behind_the_front = chips.len();
                }
            }
            let words = self.texts_under(pot).into_iter().map(|it| it.2);
            found.push(LaidPot {
                area: area_of_it,
                number: words.collect(),
                chips,
                behind_the_front,
                faces: Vec::new(),
            });
        }
        found
    }

    /// Where this card lies, or where it would.
    #[cfg(test)]
    pub fn card(&self, name: &str) -> Rect {
        let (_, x, y) = CARDS.into_iter().find(|it| it.0 == name).expect("a card");
        let face = match name.split_once(' ').expect("a number").0 {
            "board" => cards::ON_THE_BOARD,
            "yours" => cards::YOURS,
            _ => cards::SHOWN,
        };
        Rect::new(x, y, x + face.width, y + face.height)
    }

    /// The places of the owner's two cards and the five shared ones.
    #[cfg(test)]
    pub fn strip(&self) -> Vec<Rect> {
        let strip = CARDS.map(|it| it.0).into_iter();
        let strip = strip.filter(|it| it.starts_with("board") || it.starts_with("yours"));
        strip.map(|it| self.card(it)).collect()
    }

    /// What is drawn over the owner's two cards and the five shared ones, or over their places.
    #[cfg(test)]
    pub fn on_the_strip(&mut self) -> Vec<String> {
        self.around_the_strip().0
    }

    /// What is drawn in each of those places itself: the card with its mark and edge, or the place of
    /// one. Under a veil it is what is drawn over that.
    #[cfg(test)]
    pub fn in_the_strip(&mut self) -> Vec<Vec<String>> {
        self.around_the_strip().1
    }

    #[cfg(test)]
    fn around_the_strip(&mut self) -> (Vec<String>, Vec<Vec<String>>) {
        let strip = self.strip();
        let world = self.app.world_mut();
        let table = world.resource::<Art>().table.clone();
        let mut all = world.query::<(
            Laid,
            &ComputedStackIndex,
            Option<&ImageNode>,
            Option<(&Text, &TextFont)>,
            Option<(&BackgroundColor, &BorderColor)>,
            Option<&CalculatedClip>,
            Option<&Control>,
        )>();
        let fills = |colours: Option<(&BackgroundColor, &BorderColor)>| {
            colours.is_some_and(|it| it.0.0.alpha() > 0.0)
        };
        let is_table = |image: Option<&ImageNode>| image.is_some_and(|it| it.image == table);
        let below = all.iter(world).filter(|(laid, _, image, _, colours, ..)| {
            let covers_all = laid.0.size() * laid.0.inverse_scale_factor() == STILL;
            is_table(*image) || (laid.2.get() && covers_all && fills(*colours))
        });
        let below = below.map(|it| it.1.0).max().expect("the table");
        let (mut over, mut within) = (Vec::new(), vec![Vec::new(); strip.len()]);
        for ((node, place, seen), order, image, text, colours, clip, control) in all.iter(world) {
            let is_light = control.is_some_and(|it| it.0 == LIGHT);
            let draws = !is_light && (image.is_some() || text.is_some() || fills(colours));
            if order.0 <= below || !seen.get() || !draws || node.is_empty() {
                continue;
            }
            let mut area = area(node, place);
            if let Some((_, font)) = text {
                let empty = above_letters(font);
                (area.min.y, area.max.y) = (area.min.y + empty, area.max.y - empty);
            }
            let covers = |card: &Rect| {
                let whole = card.inflate(4.0);
                let its_own = whole.contains(area.min) && whole.contains(area.max);
                let over = card.intersect(area).inflate(-0.5);
                // What is scrolled out of a column is not drawn.
                let place = over.center() / node.inverse_scale_factor();
                let cut_off = clip.is_some_and(|it| !it.contains_point(place));
                !its_own && !over.is_empty() && !cut_off
            };
            let own = |card: &Rect| card.inflate(4.0).contains(area.center()) && !covers(card);
            if let Some(card) = strip.iter().position(own) {
                let picture = image.map(|it| it.image.id());
                let words = text.map(|it| &it.0.0);
                let edge = colours.map(|it| (it.0.0, it.1.top));
                let drawn = format!("{picture:?} {words:?} {edge:?} at {area:?}");
                within[card].push((order.0, drawn));
            }
            if strip.iter().any(covers) {
                let what = text.map_or("a box or a picture", |it| &it.0.0);
                over.push(format!("{what:?} at {area:?}"));
            }
        }
        let within = within.into_iter().map(|mut it| {
            it.sort();
            it.into_iter().map(|(_, drawn)| drawn).collect()
        });
        (over, within.collect())
    }

    /// The size of each picture on show that whoever sits here brought along.
    pub fn wears(&mut self, seat: Seat) -> Vec<UVec2> {
        let world = self.app.world_mut();
        let brought = world.resource::<Art>().brought.of(seat);
        let mut images = world.query::<&ImageNode>();
        let shown: Vec<_> = images.iter(world).map(|it| it.image.clone()).collect();
        let shown = shown.iter().filter(|it| brought.contains(it));
        let images = world.resource::<Assets<Image>>();
        shown
            .map(|it| images.get(it).expect("it is unpacked").size())
            .collect()
    }

    /// How many visible portraits of `seat` on show right now use this exact built-in picture.
    /// At the table that is 1, and one more beside each side pot that they can win; on the sheet between
    /// hands it is 2 (the row tile and the small picture of the table).
    pub fn wears_picture(&mut self, seat: Seat, bytes: &'static [u8]) -> usize {
        let world = self.app.world_mut();
        let Some((handle, _)) = world.resource::<Art>().brought.worn(Packed { seat, bytes }) else {
            return 0;
        };
        let mut images = world.query::<(&ImageNode, &InheritedVisibility)>();
        images
            .iter(world)
            .filter(|(image, seen)| seen.get() && image.image == handle)
            .count()
    }

    /// Whether this picture can be drawn at once if whoever sits here wears it next.
    #[cfg(test)]
    pub fn has_ready(&self, seat: Seat, bytes: &'static [u8]) -> bool {
        let art = self.app.world().resource::<Art>();
        art.brought.is_ready(Packed { seat, bytes })
    }

    /// How many pictures show in this place, whatever they are of. The room does not count, and
    /// neither do the wall with its frames and the table with the cards and the chips on it: they are
    /// there whoever comes.
    pub fn pictures_in(&mut self, place: Rect) -> usize {
        let world = self.app.world_mut();
        let art = world.resource::<Art>();
        let room = [&art.room, &art.dim_room, &art.wall, &art.table];
        let around: Vec<_> = room
            .into_iter()
            .chain(&art.frames)
            .chain(&art.chip)
            .chain(art.pots.pictures())
            .chain(art.card_pictures())
            .cloned()
            .collect();
        let mut images =
            world.query_filtered::<(&ImageNode, Laid, Option<&CalculatedClip>), Without<Painted>>();
        let there = images.iter(world).filter(|(image, laid, clip)| {
            let (node, at, seen) = laid;
            let area = physical_area(node, at);
            // If it reaches into the place at all, it does so here.
            let nearest = area.center().clamp(place.min, place.max);
            let shows = seen.get() && !area.is_empty() && area.contains(nearest);
            let cut_off = clip.is_some_and(|it| !it.contains_point(nearest));
            shows && !cut_off && !around.contains(&image.image)
        });
        there.count()
    }

    /// Every visible image matching one of `handles` at full `UiTransform` scale (`full_size`) or
    /// scaled down (`!full_size`), in physical pixels, narrowest first.
    fn image_areas(&mut self, handles: &[Handle<Image>], full_size: bool) -> Vec<Rect> {
        let world = self.app.world_mut();
        let mut images = world.query::<(&ImageNode, Laid)>();
        let mut areas: Vec<Rect> = images
            .iter(world)
            .filter(|(image, (_, place, seen))| {
                handles.contains(&image.image) && seen.get() && is_full_size(place) == full_size
            })
            .map(|(_, (node, place, _))| physical_area(node, place))
            .collect();
        areas.sort_by(|one, other| one.width().total_cmp(&other.width()));
        areas
    }

    /// Every visible scaled-down portrait of whoever sits at `seat` (such as in the small picture
    /// of the table on the sheet), in physical pixels, narrowest first.
    pub fn miniature_portrait_areas(&mut self, seat: Seat) -> Vec<Rect> {
        let handles = self.app.world().resource::<Art>().brought.of(seat);
        self.image_areas(&handles, false)
    }

    /// How many distinct pictures of whoever takes `seat` have been unpacked so far.
    #[cfg(feature = "undrawn")]
    pub fn unpacked_count(&self, seat: Seat) -> usize {
        self.app.world().resource::<Art>().brought.of(seat).len()
    }

    /// Where the hall's background lies before the window clips it.
    #[cfg(test)]
    pub fn hall_area(&mut self) -> Rect {
        let wall = self.app.world().resource::<Art>().wall.clone();
        let areas = self.image_areas(&[wall], true);
        assert_eq!(areas.len(), 1, "expected one wall: {areas:?}");
        areas[0]
    }

    /// Where the room lies in physical pixels, excluding any miniature picture of the table.
    #[cfg(test)]
    pub fn room_area(&mut self) -> Rect {
        let room = self.app.world().resource::<Art>().room.clone();
        let areas = self.image_areas(&[room], true);
        assert_eq!(areas.len(), 1, "expected one full-size room: {areas:?}");
        areas[0]
    }

    /// The pictures at full size from the back to the front, up to the table: the room, whose
    /// portrait it is, and the table. Nothing else may lie under it.
    #[cfg(test)]
    pub fn first_drawn(&mut self) -> Vec<String> {
        let world = self.app.world_mut();
        let art = world.resource::<Art>();
        let mut known = vec![(art.room.clone(), "room".to_owned())];
        for seat in [Seat::B, Seat::C, Seat::D] {
            let theirs = art.brought.of(seat).into_iter();
            known.extend(theirs.map(|it| (it, format!("{seat:?}"))));
        }
        let table = art.table.clone();
        let mut drawn = world.query::<(&ComputedStackIndex, Laid, Has<Text>, Option<&ImageNode>)>();
        let mut drawn: Vec<_> = drawn
            .iter(world)
            .filter(|(_, (node, place, seen), is_text, image)| {
                let shows = seen.get() && !node.is_empty() && is_full_size(place);
                shows && (*is_text || image.is_some())
            })
            .map(|(order, _, _, image)| (order.0, image.map(|it| it.image.clone())))
            .collect();
        drawn.sort_by_key(|it| it.0);
        let mut names = Vec::new();
        for (_, image) in drawn {
            if image.as_ref() == Some(&table) {
                names.push("table".to_owned());
                break;
            }
            let name = known.iter().find(|(it, _)| Some(it) == image.as_ref());
            names.push(name.map_or("something else".to_owned(), |it| it.1.clone()));
        }
        names
    }

    /// Whether the table's picture hides the lowest row of pixels of the portrait at this place,
    /// all along it.
    pub fn ends_behind_the_table(&mut self, seat: Seat) -> bool {
        let areas = self.portrait_areas(seat);
        let [portrait] = areas[..] else {
            panic!("one portrait of {seat:?}: {areas:?}");
        };
        let world = self.app.world();
        let picture = &world.resource::<Art>().table;
        let table = world.resource::<Assets<Image>>().get(picture);
        let table = table.expect("the table");
        assert_eq!(table.size().as_vec2(), STILL);
        let row = portrait.max.y as u32 - 1;
        let from = portrait.min.x.max(0.0) as u32;
        let to = portrait.max.x.min(STILL.x) as u32;
        (from..to).all(|x| {
            let pixel = table.get_color_at(x, row).expect("a pixel");
            pixel.alpha() == 1.0
        })
    }

    /// How much of the balloon on show lies over a portrait: whose it is, and how many of its
    /// pixels, of a window of the still's size.
    #[cfg(feature = "undrawn")]
    pub fn covered_by_the_balloon(&mut self) -> Vec<(Seat, usize)> {
        let around = self.area_of("balloon");
        let world = self.app.world_mut();
        let mut boards = world.query::<(&Painted, Laid)>();
        let on_it = |(painted, (node, place, seen)): (&Painted, Laid)| {
            let board = area(node, place);
            let is_part = [Piece::Paper, Piece::PlumTag].contains(&painted.piece);
            (is_part && seen.get() && around.contains(board.center())).then_some(board)
        };
        let boards: Vec<Rect> = boards.iter(world).filter_map(on_it).collect();
        assert_eq!(boards.len(), 2, "its paper and the name of whoever speaks");
        let pointer = self.outlines_of(crate::talk::POINTS).pop();
        let pointer = pointer.expect("its pointer");
        let mut covered = Vec::new();
        for seat in [Seat::B, Seat::C, Seat::D] {
            let worn = self.app.world().resource::<Art>().brought.of(seat);
            for face in worn {
                let areas = self.image_areas(std::slice::from_ref(&face), true);
                let Some(portrait) = areas.first().copied() else {
                    continue;
                };
                let images = self.app.world().resource::<Assets<Image>>();
                let shows = |image: &Handle<Image>, area: Rect, at: Vec2| {
                    let image = images.get(image).expect("its pixels");
                    let part = (at - area.min) / area.size();
                    let pixel = (part * image.size().as_vec2()).as_uvec2();
                    let colour = image.get_color_at(pixel.x, pixel.y);
                    colour.expect("a pixel").alpha() > 0.5
                };
                let both = around.intersect(portrait);
                let (columns, rows) = (both.width() as usize, both.height() as usize);
                let count = (0..columns * rows)
                    .map(|it| {
                        both.min + Vec2::new((it % columns) as f32, (it / columns) as f32) + 0.5
                    })
                    .filter(|&at| {
                        let lies =
                            boards.iter().any(|it| it.contains(at)) || inside_of(&pointer, at);
                        lies && shows(&face, portrait, at)
                    })
                    .count();
                if count > 0 {
                    covered.push((seat, count));
                }
            }
        }
        covered
    }

    /// Every visible portrait of whoever sits here at full `UiTransform` scale, in physical pixels.
    pub fn portrait_areas(&mut self, seat: Seat) -> Vec<Rect> {
        let handles = self.app.world().resource::<Art>().brought.of(seat);
        self.image_areas(&handles, true)
    }

    /// Whether the pointer of the balloon on show stands out at its left side.
    #[cfg(test)]
    pub fn balloon_points_left(&mut self) -> bool {
        let balloon = self.area_of("balloon");
        let pointers = self.outlines_of(crate::talk::POINTS);
        let [pointer] = &pointers[..] else {
            panic!("one balloon has one pointer: {pointers:?}");
        };
        let tip = pointer
            .iter()
            .max_by(|one, other| one.y.total_cmp(&other.y));
        tip.expect("its corners").x < balloon.center().x
    }

    /// How many balloon-count dots are drawn inside the speech balloon on show.
    #[cfg(test)]
    pub fn balloon_dots(&mut self) -> usize {
        let balloon = self.area_of("balloon");
        let dot = crate::talk::DOT_SIZE;
        let world = self.app.world_mut();
        let mut nodes = world.query::<(&Node, &BackgroundColor, Laid)>();
        nodes
            .iter(world)
            .filter(|(node, fill, (computed, place, seen))| {
                if !seen.get() || !is_full_size(place) || fill.0.alpha() <= 0.5 {
                    return false;
                }
                let box_area = area(computed, place);
                node.border_radius == BorderRadius::all(px(dot / 2.0))
                    && (box_area.width() - dot).abs() < 1.0
                    && (box_area.height() - dot).abs() < 1.0
                    && balloon.contains(box_area.center())
            })
            .count()
    }

    /// The font size, rendered line count, text bounds, column bounds, and text laid out inside
    /// the `"line"` scrolling column on show.
    #[cfg(test)]
    pub fn line_layout(&mut self) -> LaidLine {
        let world = self.app.world_mut();
        let mut columns = world.query::<(Entity, &Control, &Node, Laid)>();
        let (column_entity, column) = columns
            .iter(world)
            .find(|(_, control, node, (_, place, seen))| {
                control.0 == "line" && that_scrolls(node) && seen.get() && is_full_size(place)
            })
            .map(|(entity, _, _, (computed, place, _))| (entity, area(computed, place)))
            .expect("the scrolling line column");
        let mut texts = world.query::<(
            &Text,
            &TextFont,
            &TextLayoutInfo,
            &ComputedNode,
            &UiGlobalTransform,
            &ChildOf,
        )>();
        let mut found = texts
            .iter(world)
            .filter(|(.., parent)| parent.0 == column_entity)
            .map(|(text, font, info, node, place, _)| {
                let size = match font.font_size {
                    FontSize::Px(px) => px,
                    other => panic!("no size in pixels: {other:?}"),
                };
                let lines = info
                    .glyphs
                    .iter()
                    .map(|glyph| glyph.line_index)
                    .max()
                    .map_or(0, |last| last as usize + 1);
                LaidLine {
                    size,
                    lines,
                    area: text_area(node, info, place),
                    column,
                    text: text.0.clone(),
                }
            });
        let laid = found.next().expect("text inside the line column");
        assert!(found.next().is_none(), "more than one text in line column");
        laid
    }

    /// Turns the wheel over a column by so many notches, down where that is more than nothing.
    pub fn turn_the_wheel(&mut self, over: &str, notches: f32) {
        self.point(over);
        self.turns_the_wheel(notches);
    }

    /// The same where the pointer is.
    pub fn turns_the_wheel(&mut self, notches: f32) {
        self.scroll(MouseScrollUnit::Line, notches);
    }

    /// Two fingers move a column by so many pixels on a touchpad.
    #[cfg(test)]
    pub fn on_the_touchpad(&mut self, over: &str, pixels: f32) {
        self.point(over);
        self.scroll(MouseScrollUnit::Pixel, pixels);
    }

    fn scroll(&mut self, unit: MouseScrollUnit, down: f32) {
        self.wheel(unit, down);
        self.next();
    }

    pub fn wheel(&mut self, unit: MouseScrollUnit, down: f32) {
        self.coming.push(WindowEvent::MouseWheel(MouseWheel {
            unit,
            x: 0.0,
            y: -down,
            window: self.window,
            phase: TouchPhase::Moved,
        }));
    }

    /// How far the words in a field are scrolled, in the still's pixels.
    pub fn scrolled_in(&mut self, field: &str) -> f32 {
        self.moved_in(field).y
    }

    /// How much of the words in a field is cut off at its left.
    #[cfg(test)]
    pub fn cut_at_the_left(&mut self, field: &str) -> f32 {
        self.moved_in(field).x
    }

    fn moved_in(&mut self, field: &str) -> Vec2 {
        let world = self.app.world_mut();
        let mut fields = world.query::<(&Control, &EditableText, &ComputedNode)>();
        let mut fields = fields.iter(world);
        let (_, text, node) = fields.find(|it| it.0.0 == field).expect("the field");
        (text.viewport.offset * node.inverse_scale_factor()).round()
    }

    /// Where a field shows words, and how far those in it reach from there.
    #[cfg(test)]
    pub fn reach_in(&mut self, field: &str) -> [Rect; 2] {
        let world = self.app.world_mut();
        let mut fields =
            world.query::<(&Control, &TextLayoutInfo, &ComputedNode, &UiGlobalTransform)>();
        let mut fields = fields.iter(world);
        let (_, info, node, place) = fields.find(|it| it.0.0 == field).expect("the field");
        [area(node, place), text_area(node, info, place)]
    }

    /// How far a column on show is scrolled, down or to the right. Bevy gives every box a scroll
    /// place, which stays zero where nothing scrolls, so the name of a panel around the column is
    /// refused.
    pub fn scrolled(&mut self, column: &str) -> f32 {
        let world = self.app.world_mut();
        let mut columns = world.query::<(&Control, &Node, &ScrollPosition)>();
        let mut that_scroll = columns
            .iter(world)
            .filter(|(_, node, _)| that_scrolls(node));
        let place = that_scroll.find(|(it, ..)| it.0 == column);
        let place = place.unwrap_or_else(|| panic!("no {column:?} scrolls")).2;
        place.x.max(place.y)
    }
}

impl Played {
    /// Where this whole text lies, if it is on show.
    pub fn place_of(&mut self, words: &str) -> Option<Rect> {
        let mut places = self.places_of(&[words]);
        places.pop().map(|(place, _)| place)
    }

    /// Every place where this whole text lies at full size.
    pub fn all_places_of(&mut self, words: &str) -> Vec<Rect> {
        self.places_of(&[words])
            .into_iter()
            .map(|(place, _)| place)
            .collect()
    }

    /// Where the number of chips stands on the plate with this name.
    pub fn stack_beside(&mut self, name: &str) -> Rect {
        let name = self.place_of(name).expect("the name on a plate");
        let on_the_plate = |(_, it, words): &(Entity, Rect, String)| {
            words.parse::<u32>().is_ok()
                && (it.center().y - name.center().y).abs() < 10.0
                && (0.0..crate::table::PLATE.x).contains(&(it.max.x - name.min.x))
        };
        let mut numbers = self.full_size_texts();
        numbers.retain(on_the_plate);
        let [(_, stack, _)] = numbers[..] else {
            panic!("expected one number beside the name: {numbers:?}");
        };
        stack
    }

    /// Those of these texts that are on show, as often as they are, from the left to the right.
    pub fn left_to_right(&mut self, words: &[&str]) -> Vec<String> {
        let mut places = self.places_of(words);
        places.sort_by(|one, other| one.0.min.x.total_cmp(&other.0.min.x));
        places.into_iter().map(|(_, words)| words).collect()
    }

    fn full_size_texts(&mut self) -> Vec<(Entity, Rect, String)> {
        let world = self.app.world_mut();
        let mut texts = world.query::<(Entity, &Text, &TextLayoutInfo, Laid)>();
        let (entities, areas): (Vec<_>, Vec<_>) = texts
            .iter(world)
            .filter(|(_, _, _, (_, place, seen))| seen.get() && is_full_size(place))
            .map(|(entity, _, info, (node, place, _))| (entity, text_area(node, info, place)))
            .unzip();
        let whole = self.read_whole(entities.clone());
        entities
            .into_iter()
            .zip(areas)
            .zip(whole)
            .map(|((entity, area), text)| (entity, area, text))
            .collect()
    }

    pub fn places_of(&mut self, words: &[&str]) -> Vec<(Rect, String)> {
        self.full_size_texts()
            .into_iter()
            .filter(|(_, _, text)| words.contains(&text.as_str()))
            .map(|(_, area, text)| (area, text))
            .collect()
    }

    /// The cards at the head of Help from the left to the right, each with whether its edge is gold.
    pub fn cards_in_help(&mut self) -> Vec<bool> {
        let world = self.app.world_mut();
        let mut shapes = world.query::<(&ComputedNode, &UiGlobalTransform, &BorderColor)>();
        let cards = shapes.iter(world).filter_map(|(node, place, edge)| {
            let area = area(node, place);
            let size = Vec2::new(cards::IN_HELP.width, cards::IN_HELP.height);
            let is_one = area.size().distance(size) < 1.0;
            is_one.then_some((area.min.x, edge.top == GOLD))
        });
        let mut cards: Vec<_> = cards.collect();
        cards.sort_by(|one, other| one.0.total_cmp(&other.0));
        cards.into_iter().map(|(_, gold)| gold).collect()
    }
}

#[cfg(test)]
impl Played {
    /// Pictures on the card at this place, in order of increasing height.
    pub fn pictures_on(&mut self, card: Rect) -> Vec<Rect> {
        let world = self.app.world_mut();
        let mut images = world.query_filtered::<Laid, With<ImageNode>>();
        let mut shown: Vec<_> = images
            .iter(world)
            .filter(|(_, _, seen)| seen.get())
            .map(|(node, place, _)| area(node, place))
            .filter(|picture| card.contains(picture.center()))
            .collect();
        shown.sort_by(|a, b| a.height().total_cmp(&b.height()));
        shown
    }
}
