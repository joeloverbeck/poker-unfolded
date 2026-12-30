//! What the layout has put where: words that cannot be read, cards edged in gold, columns that scroll,
//! and the plates on the sides of Help.

use std::collections::BTreeMap;

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::input::touch::TouchPhase;
use bevy::prelude::*;
use bevy::text::{EditableText, TextLayoutInfo};
use bevy::ui::{CalculatedClip, ComputedStackIndex, UiGlobalTransform};
use bevy::window::WindowEvent;
use poker_unfolded::{Seat, Suit};

use super::Played;
use crate::art::{Art, GOLD, WHITE};
use crate::named::{Control, Covers};
use crate::outlined::Outline;
use crate::paint::{self, STILL};
use crate::plates::{
    BUT, CARD, LARGE_TILE, NEXT_CARD, PAIR_TILE, PLAIN_PLATE, RIVALS_HAND, TILE, YOUR_HAND,
};

/// Where each card of the table lies: the board, yours, and the others' once they are shown.
const CARDS: [(&str, f32, f32); 13] = [
    ("board 1", 1071.0, 1166.0),
    ("board 2", 1261.0, 1166.0),
    ("board 3", 1451.0, 1166.0),
    ("board 4", 1641.0, 1166.0),
    ("board 5", 1831.0, 1166.0),
    ("yours 1", 100.0, 1384.0),
    ("yours 2", 346.0, 1384.0),
    ("Bram 1", 610.0, 1092.0),
    ("Bram 2", 708.0, 1092.0),
    ("Calla 1", 1366.0, 884.0),
    ("Calla 2", 1464.0, 884.0),
    ("Dorn 1", 2408.0, 1080.0),
    ("Dorn 2", 2506.0, 1080.0),
];

/// Where a box lies, and whether it is on show.
type Laid<'a> = (
    &'a ComputedNode,
    &'a UiGlobalTransform,
    &'a InheritedVisibility,
);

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
    /// The room that it takes, which is more than its own width where it leans.
    pub area: Rect,
    pub width: f32,
    /// The rank or the word on it.
    pub mark: String,
    /// How many degrees it leans to the right.
    pub leans: i32,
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

/// Whether a node is drawn at full `UiTransform` scale, rather than inside the sheet's miniature
/// picture of the table.
fn is_full_size(place: &UiGlobalTransform) -> bool {
    place.to_scale_angle_translation().0.x >= 0.9
}

/// Whether what a node holds can be scrolled into view, down or to the right.
fn that_scrolls(node: &Node) -> bool {
    [node.overflow.x, node.overflow.y].contains(&OverflowAxis::Scroll)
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
    /// Every line of words on show that does not scroll, and every box that words are written in,
    /// with the backs of the cards, which have none. What the small picture of the table says is
    /// left out, and what lies under a sheet or a veil.
    fn written(&mut self) -> (Vec<Line>, Vec<LaidBox>) {
        let world = self.app.world_mut();
        let back = world.resource::<Art>().card_back.clone();
        let mut images = world.query::<(&ImageNode, Laid, &ComputedStackIndex)>();
        let mut texts = world.query::<(
            &Text,
            &TextFont,
            &TextLayoutInfo,
            Laid,
            &ChildOf,
            &ComputedStackIndex,
        )>();
        let mut boxes = world.query::<(Laid, &BackgroundColor, &ComputedStackIndex)>();
        let mut covers = world.query_filtered::<&ComputedStackIndex, With<Covers>>();
        let covered_up_to = covers.iter(world).map(|cover| cover.0).max();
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
            let inside = inside.filter(|(_, colour, _)| colour.0.alpha() > 0.5);
            // The letters leave some of a line's height empty, above and below.
            let mut letters = text_area(node, info, place);
            let empty = match font.font_size {
                FontSize::Px(size) => 0.18 * size,
                _ => 0.0,
            };
            letters.min.y += empty;
            letters.max.y -= empty;
            lines.push(Line {
                words: text.0.clone(),
                area: letters,
                inside: inside.map(|(laid, _, order)| LaidBox {
                    area: area(laid),
                    order: order.0,
                }),
            });
        }
        let backs = images.iter(world);
        let backs =
            backs.filter(|(image, laid, order)| image.image == back && !left_out(laid.1, order));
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
        let mut controls = world.query::<(Entity, &Control, &ComputedNode, &UiGlobalTransform)>();
        let controls = controls.iter(world);
        let laid = controls.map(|(it, control, node, place)| {
            let turned = place.to_scale_angle_translation().1;
            let leans = turned.to_degrees().round() as i32;
            let width = node.size().x * node.inverse_scale_factor();
            (it, control.0, area(node, place), (width, leans))
        });
        let (cards, others): (Vec<_>, Vec<_>) = laid.partition(|(_, name, ..)| {
            [CARD, NEXT_CARD, TILE, LARGE_TILE, PAIR_TILE].contains(name)
        });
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
                let (_, form, area, (width, leans)) = cards[card];
                LaidCard {
                    form,
                    area,
                    width,
                    mark,
                    leans,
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
        let world = self.app.world_mut();
        let mut controls = world.query::<(&Control, &ComputedNode, &UiGlobalTransform)>();
        let control = controls.iter(world).find(|(it, ..)| it.0 == name);
        let (_, node, place) = control.expect("the control");
        area(node, place)
    }

    /// The size of the type in which a text ends with these words.
    pub fn size_of(&mut self, words: &str) -> f32 {
        *self.sizes_of(words).first().expect("the words")
    }

    /// The sizes of the type in which every text ending with these words is set, smallest first.
    pub fn sizes_of(&mut self, words: &str) -> Vec<f32> {
        let world = self.app.world_mut();
        let mut texts = world.query::<(&Text, &TextFont)>();
        let mut sizes: Vec<f32> = texts
            .iter(world)
            .filter(|(text, _)| text.0.ends_with(words))
            .map(|(_, font)| match font.font_size {
                FontSize::Px(size) => size,
                other => panic!("no size in pixels: {other:?}"),
            })
            .collect();
        sizes.sort_by(f32::total_cmp);
        sizes
    }

    /// The colour of this whole text, and of the box that it stands in.
    pub fn colours_of(&mut self, words: &str) -> (Color, Option<Color>) {
        let world = self.app.world_mut();
        let mut texts = world.query::<(&Text, &TextColor, &ChildOf)>();
        let text = texts.iter(world).find(|(text, ..)| text.0 == words);
        let (_, ink, parent) = text.expect("the words");
        let fill = world.get::<BackgroundColor>(parent.0).map(|it| it.0);
        (ink.0, fill)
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

    /// How strongly each picture of this member in the hall shows, 1 being the whole of it.
    pub fn shows_in_the_hall(&mut self, seat: Seat) -> Vec<f32> {
        let world = self.app.world_mut();
        let theirs = world.resource::<Art>().unpacked(seat);
        let mut images = world.query::<&ImageNode>();
        let faces = images.iter(world);
        let faces = faces.filter(|it| theirs.contains(&it.image));
        faces.map(|it| it.color.alpha()).collect()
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

    /// The faces on the page of a seat that stand in a white frame.
    pub fn framed(&mut self) -> Vec<&'static str> {
        let world = self.app.world_mut();
        let faces = world.query::<(&Control, &Children)>();
        let tiles = world.query::<(&Node, &BorderColor)>();
        let world = &*world;
        let in_a_frame = |tile: Entity| {
            let tile = tiles.get_manual(world, tile);
            tile.is_ok_and(|(node, edge)| node.border.left == px(6) && edge.left == WHITE)
        };
        let faces = faces.iter_manual(world);
        let faces = faces.filter(|(control, _)| control.0.ends_with(" face"));
        let framed = faces.filter(|(_, tile)| in_a_frame(tile[0]));
        framed.map(|(control, _)| control.0).collect()
    }

    /// How many dealer buttons lie on the table.
    pub fn buttons(&mut self) -> usize {
        let world = self.app.world_mut();
        let button = world.resource::<Art>().button.clone();
        let mut images = world.query::<&ImageNode>();
        images.iter(world).filter(|it| it.image == button).count()
    }

    /// The size of each picture on show that whoever sits here brought along.
    pub fn wears(&mut self, seat: Seat) -> Vec<UVec2> {
        let world = self.app.world_mut();
        let brought = world.resource::<Art>().unpacked(seat);
        let mut images = world.query::<&ImageNode>();
        let shown: Vec<_> = images.iter(world).map(|it| it.image.clone()).collect();
        let shown = shown.iter().filter(|it| brought.contains(it));
        let images = world.resource::<Assets<Image>>();
        shown
            .map(|it| images.get(it).expect("it is unpacked").size())
            .collect()
    }

    /// How many pictures show in this place, whatever they are of. The room does not count, and
    /// neither does the table with the cards and the chips on it: they are there whoever comes.
    pub fn pictures_in(&mut self, place: Rect) -> usize {
        let world = self.app.world_mut();
        let art = world.resource::<Art>();
        let room = [
            &art.wall,
            &art.hall,
            &art.table,
            &art.button,
            &art.card_back,
        ];
        let chips = &art.chips;
        let chips = [&chips.coral, &chips.gold, &chips.cream, &chips.blue];
        let suits = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];
        let around = room.into_iter().chain(chips).cloned();
        let around: Vec<_> = around.chain(suits.map(|suit| art.pip(suit))).collect();
        let mut images = world.query::<(&ImageNode, Laid, Option<&CalculatedClip>)>();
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

    /// Every visible full-size image matching one of `handles`, in physical pixels, narrowest
    /// first.
    fn full_size_image_areas(&mut self, handles: &[Handle<Image>]) -> Vec<Rect> {
        let world = self.app.world_mut();
        let mut images = world.query::<(&ImageNode, Laid)>();
        let mut areas: Vec<Rect> = images
            .iter(world)
            .filter(|(image, (_, place, seen))| {
                handles.contains(&image.image) && seen.get() && is_full_size(place)
            })
            .map(|(_, (node, place, _))| physical_area(node, place))
            .collect();
        areas.sort_by(|one, other| one.width().total_cmp(&other.width()));
        areas
    }

    /// Every visible scaled-down image matching one of `handles` (such as in the small picture of
    /// the table on the sheet), in physical pixels, narrowest first.
    pub fn miniature_portrait_areas(&mut self, seat: Seat) -> Vec<Rect> {
        let handles = self.app.world().resource::<Art>().unpacked(seat);
        let world = self.app.world_mut();
        let mut images = world.query::<(&ImageNode, Laid)>();
        let mut areas: Vec<Rect> = images
            .iter(world)
            .filter(|(image, (_, place, seen))| {
                handles.contains(&image.image) && seen.get() && !is_full_size(place)
            })
            .map(|(_, (node, place, _))| physical_area(node, place))
            .collect();
        areas.sort_by(|one, other| one.width().total_cmp(&other.width()));
        areas
    }

    /// Where the room's wall lies in physical pixels, excluding any miniature picture of the table.
    #[cfg(test)]
    pub fn wall_area(&mut self) -> Rect {
        let wall = self.app.world().resource::<Art>().wall.clone();
        let areas = self.full_size_image_areas(&[wall]);
        assert_eq!(areas.len(), 1, "expected one full-size wall: {areas:?}");
        areas[0]
    }

    /// Every visible portrait of whoever sits here at full `UiTransform` scale, in physical pixels.
    pub fn portrait_areas(&mut self, seat: Seat) -> Vec<Rect> {
        let handles = self.app.world().resource::<Art>().unpacked(seat);
        self.full_size_image_areas(&handles)
    }

    /// Whether the speech balloon on show has its tail pointing left (`flip_x`).
    #[cfg(test)]
    pub fn balloon_points_left(&mut self) -> bool {
        let world = self.app.world_mut();
        let balloon = world.resource::<Art>().balloon.clone();
        let mut images = world.query::<(&ImageNode, &InheritedVisibility)>();
        let mut found = images
            .iter(world)
            .filter(|(image, seen)| image.image == balloon && seen.get())
            .map(|(image, _)| image.flip_x);
        let points_left = found.next().expect("a speech balloon is on show");
        assert!(found.next().is_none(), "more than one speech balloon");
        points_left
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
        self.coming.push(WindowEvent::MouseWheel(MouseWheel {
            unit: MouseScrollUnit::Line,
            x: 0.0,
            y: -notches,
            window: self.window,
            phase: TouchPhase::Moved,
        }));
        self.next();
    }

    /// How far the words in a field are scrolled, in the still's pixels.
    pub fn scrolled_in(&mut self, field: &str) -> f32 {
        let world = self.app.world_mut();
        let mut fields = world.query::<(&Control, &EditableText, &ComputedNode)>();
        let mut fields = fields.iter(world);
        let (_, text, node) = fields.find(|it| it.0.0 == field).expect("the field");
        (text.viewport.offset.y * node.inverse_scale_factor()).round()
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

    /// Where the chip lies on the plate beside this name, in the still's pixels.
    pub fn chip_beside(&mut self, name: &str) -> Rect {
        let places = self.places_of(&[name]);
        assert_eq!(places.len(), 1, "expected one {name:?} on show: {places:?}");
        let label = places[0].0;
        let world = self.app.world_mut();
        let chip = world.resource::<Art>().chips.cream.clone();
        let mut images = world.query::<(&ImageNode, Laid)>();
        let mut found = images
            .iter(world)
            .filter(|(image, (_, place, seen))| {
                image.image == chip && seen.get() && is_full_size(place)
            })
            .map(|(_, (node, place, _))| area(node, place))
            .filter(|chip| {
                (chip.center().y - label.center().y).abs() < 42.0
                    && chip.min.x > label.min.x
                    && chip.min.x - label.min.x < 460.0
            });
        let chip = found.next().expect("a chip beside the name");
        assert!(found.next().is_none(), "more than one chip beside {name}");
        chip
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

    fn places_of(&mut self, words: &[&str]) -> Vec<(Rect, String)> {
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
            let size = Vec2::new(paint::IN_HELP.width, paint::IN_HELP.height);
            let is_one = area.size().distance(size) < 1.0;
            is_one.then_some((area.min.x, edge.top == GOLD))
        });
        let mut cards: Vec<_> = cards.collect();
        cards.sort_by(|one, other| one.0.total_cmp(&other.0));
        cards.into_iter().map(|(_, gold)| gold).collect()
    }
}
