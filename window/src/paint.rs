//! How the window sets type and shapes. Every place and size is in the pixels of the chosen
//! still, 3072 by 1728, which the window scales to its own size.

use bevy::input::mouse::MouseScrollUnit;
use bevy::prelude::*;
use bevy::text::{FontSize, FontSource, FontWeight, LetterSpacing, LineHeight};
use poker_unfolded::Card;
use skrifa::instance::Size;
use skrifa::{FontRef, MetadataProvider, Tag};

use crate::art::{self, Art, DEEP_NAVY};
use crate::named::Covers;

pub const STILL: Vec2 = Vec2::new(3072.0, 1728.0);

pub type Parent<'a> = ChildSpawnerCommands<'a>;

/// How words are set.
#[derive(Clone, Copy)]
pub struct Type {
    pub size: f32,
    pub weight: u16,
    pub colour: Color,
    pub spacing: f32,
    /// The distance from one line to the next.
    pub line: f32,
}

/// Default line height relative to font size.
const LINE: f32 = 1.364;

/// Nunito in one of the still's weights: 900 is Black, 800 ExtraBold, 700 Bold, 600 SemiBold.
pub const fn set(size: f32, weight: u16, colour: Color) -> Type {
    Type {
        size,
        weight,
        colour,
        spacing: 0.0,
        line: size * LINE,
    }
}

/// How much smaller a line in one of the two heaviest weights has to be set than another.
const HEAVY: f32 = 0.88;

impl Type {
    pub const fn spaced(self, spacing: f32) -> Self {
        Self { spacing, ..self }
    }

    pub const fn line(self, line: f32) -> Self {
        Self { line, ..self }
    }

    /// The default line height of this type's size, after fitting has made it smaller.
    pub const fn own_line(self) -> Self {
        Self {
            line: self.size * LINE,
            ..self
        }
    }

    /// Scales the font size and letter spacing by `factor`, keeping weight and colour.
    pub const fn scaled(self, factor: f32) -> Self {
        Self {
            size: self.size * factor,
            spacing: self.spacing * factor,
            ..self
        }
    }

    /// [`Self::scaled`], and the line height with it.
    pub const fn scaled_with_its_line(self, factor: f32) -> Self {
        self.scaled(factor).line(self.line * factor)
    }

    /// How wide one line of `words` is in the shipped typeface.
    pub fn width_of(self, words: &str) -> f32 {
        with_face(self, |face| face.width(words))
    }

    /// Sets this type as large as it can be, up to its own size, so that one line of `words` is no
    /// wider than `width` in the shipped typeface.
    pub fn fitted_to(self, width: f32, words: &str) -> Self {
        let (glyphs, gaps) = with_face(self, |face| face.measure(words));
        if glyphs + gaps <= width || glyphs == 0.0 {
            return self;
        }
        Self {
            size: self.size * ((width - gaps).max(0.0) / glyphs),
            ..self
        }
    }

    /// Sets this type as large as it can be, up to its own size, so that no single
    /// whitespace-separated word of `words` is wider than `width` in the shipped typeface.
    pub fn fitted_words_to(self, width: f32, words: &str) -> Self {
        let scale = with_face(self, |face| {
            let mut scale = 1.0_f32;
            for word in words.split_whitespace() {
                let (glyphs, gaps) = face.measure(word);
                if glyphs + gaps > width && glyphs > 0.0 {
                    scale = scale.min((width - gaps).max(0.0) / glyphs);
                }
            }
            scale
        });
        Self {
            size: self.size * scale,
            ..self
        }
    }

    /// Largest scale in `0.0..=1.0` (for [`Self::scaled`]) at which greedy word-wrapping of
    /// `words` fits in at most two lines of `width` in the shipped typeface.
    pub fn two_line_scale(self, width: f32, words: &str) -> f32 {
        with_face(self, |face| {
            two_line_fit(width, words, |first, second| {
                (face.width(first), face.width(second))
            })
        })
    }

    /// Smaller where one line of these words would be wider than `width`. A letter counts for half
    /// its size, a little more than the letters of this face take on average.
    pub fn fitted(self, width: f32, words: &str) -> Self {
        let size = 2.0 * width / words.chars().count() as f32;
        Self {
            size: self.size.min(size),
            ..self
        }
    }

    /// The same for a name in one of the two heaviest weights, whose letters are wider than that.
    pub fn fitted_name(self, width: f32, name: &str) -> Self {
        self.fitted(HEAVY * width, name)
    }

    /// How wide [`Self::fitted_name`] takes a line of these words to be.
    pub fn width_of_name(self, name: &str) -> f32 {
        0.5 * self.size * name.chars().count() as f32 / HEAVY
    }

    pub fn font(self) -> impl Bundle {
        (
            TextFont {
                font: FontSource::family(art::FACE),
                font_size: FontSize::Px(self.size),
                weight: FontWeight(self.weight),
                ..default()
            },
            TextColor(self.colour),
            LetterSpacing::Px(self.spacing),
            LineHeight::Px(self.line),
        )
    }
}

/// Built-in typeface metrics at one size, weight and letter-spacing.
struct Typeface<'a> {
    metrics: skrifa::metrics::GlyphMetrics<'a>,
    charmap: skrifa::charmap::Charmap<'a>,
    spacing: f32,
}

fn with_face<T>(type_: Type, run: impl FnOnce(&Typeface) -> T) -> T {
    let typeface = FontRef::new(art::TYPEFACE).expect("the built-in typeface");
    let location = typeface
        .axes()
        .location([(Tag::new(b"wght"), f32::from(type_.weight))]);
    let face = Typeface {
        metrics: typeface.glyph_metrics(Size::new(type_.size), &location),
        charmap: typeface.charmap(),
        spacing: type_.spacing,
    };
    run(&face)
}

impl Typeface<'_> {
    fn measure(&self, words: &str) -> (f32, f32) {
        let mut count = 0usize;
        let mut glyphs = 0.0_f32;
        for letter in words.chars() {
            count += 1;
            let glyph = self.charmap.map(letter).unwrap_or_default();
            glyphs += self.metrics.advance_width(glyph).unwrap_or(0.0);
        }
        let gaps = self.spacing * count.saturating_sub(1) as f32;
        (glyphs, gaps)
    }

    fn width(&self, words: &str) -> f32 {
        let (glyphs, gaps) = self.measure(words);
        glyphs + gaps
    }
}

/// Largest scale in `0.0..=1.0` at which greedy word-wrapping fits in at most two lines of `width`.
fn two_line_fit(width: f32, words: &str, measure_pair: impl Fn(&str, &str) -> (f32, f32)) -> f32 {
    if width <= 0.0 {
        return 0.0;
    }
    let (single, _) = measure_pair(words, "");
    if single <= width || single == 0.0 {
        return 1.0;
    }
    let mut widest = single;
    for (at, _) in words.match_indices(' ') {
        let first = words[..at].trim_end_matches(' ');
        let second = words[at + 1..].trim_start_matches(' ');
        if !first.is_empty() && !second.is_empty() {
            let (w1, w2) = measure_pair(first, second);
            widest = widest.min(w1.max(w2));
        }
    }
    if widest <= width { 1.0 } else { width / widest }
}

/// A box at a place.
pub fn at(x: f32, y: f32, width: f32, height: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(width),
        height: px(height),
        ..default()
    }
}

/// A box over this area.
pub fn covering(area: Rect) -> Node {
    at(area.min.x, area.min.y, area.width(), area.height())
}

/// One line of words, from its top left corner.
pub fn words(parent: &mut Parent, x: f32, y: f32, set: Type, words: impl Into<String>) {
    line_of(parent, x, y, set, words);
}

/// The same on the painted room or table, with a shadow under it.
pub fn shaded_words(parent: &mut Parent, x: f32, y: f32, set: Type, words: impl Into<String>) {
    let shadow = TextShadow {
        offset: Vec2::new(0.0, (set.size / 20.0).max(2.0)),
        color: Color::BLACK.with_alpha(0.6),
    };
    line_of(parent, x, y, set, words).insert(shadow);
}

fn line_of<'a>(
    parent: &'a mut Parent,
    x: f32,
    y: f32,
    set: Type,
    words: impl Into<String>,
) -> EntityCommands<'a> {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(x),
            top: px(y),
            ..default()
        },
        Text::new(words),
        TextLayout::no_wrap(),
        set.font(),
        Pickable::IGNORE,
    ))
}

/// One line of words fitted to `width` and vertically centred in `full`'s line height.
pub fn fitted_words(
    parent: &mut Parent,
    x: f32,
    y: f32,
    width: f32,
    full: Type,
    text: impl Into<String>,
) {
    let text = text.into();
    let fitted = full.fitted_to(width, &text).own_line();
    let top = y + 0.5 * (full.line - fitted.line);
    words(parent, x, top, fitted, text);
}

/// Words that wrap within `width`. What stands between asterisks is a number of chips, in
/// `gold`.
pub fn paragraph<'a>(
    parent: &'a mut Parent,
    node: Node,
    set: Type,
    gold: Type,
    words: &str,
) -> EntityCommands<'a> {
    let mut paragraph = parent.spawn((node, Text::default(), set.font(), Pickable::IGNORE));
    paragraph.with_children(|text| {
        for (index, part) in words.split('*').enumerate() {
            let own = if index % 2 == 1 { gold } else { set };
            if !part.is_empty() {
                text.spawn((TextSpan::new(part), own.line(set.line).font()));
            }
        }
    });
    paragraph
}

/// How wide one line of a `*gold*`-marked paragraph is in the shipped typeface.
pub fn paragraph_width(set: Type, gold: Type, words: &str) -> f32 {
    with_face(set, |plain| {
        with_face(gold, |accent| {
            paragraph_width_from(plain, accent, words, false)
        })
    })
}

fn paragraph_width_from(
    plain: &Typeface,
    accent: &Typeface,
    words: &str,
    starts_gold: bool,
) -> f32 {
    words
        .split('*')
        .enumerate()
        .map(|(index, part)| {
            let is_gold = (index % 2 == 1) ^ starts_gold;
            if is_gold {
                accent.width(part)
            } else {
                plain.width(part)
            }
        })
        .sum()
}

/// Largest scale in `0.0..=1.0` (for [`Type::scaled`]) at which greedy word-wrapping of a
/// `*gold*`-marked paragraph fits in at most two lines of `width` in the shipped typeface.
pub fn two_line_paragraph_scale(set: Type, gold: Type, width: f32, words: &str) -> f32 {
    with_face(set, |plain| {
        with_face(gold, |accent| {
            two_line_fit(width, words, |first, second| {
                let in_gold = first.bytes().filter(|&b| b == b'*').count() % 2 == 1;
                (
                    paragraph_width_from(plain, accent, first, false),
                    paragraph_width_from(plain, accent, second, in_gold),
                )
            })
        })
    })
}

/// Words that wrap within `node`, exactly as they are. A [`paragraph`] would take asterisks in them
/// for its marks.
pub fn text(parent: &mut Parent, node: Node, set: Type, words: &str) {
    parent.spawn((node, Text::new(words), set.font(), Pickable::IGNORE));
}

/// A veil over the whole table, which no click goes through.
pub fn veil() -> impl Bundle {
    (
        at(0.0, 0.0, STILL.x, STILL.y),
        BackgroundColor(art::over(art::FELT, DEEP_NAVY, 0.78)),
        Pickable::default(),
        Covers,
    )
}

/// A rounded shape with a line around it.
pub fn shape(node: Node, radius: f32, fill: Color, stroke: f32, line: Color) -> impl Bundle {
    (
        Node {
            border: UiRect::all(px(stroke)),
            border_radius: BorderRadius::all(px(radius)),
            ..node
        },
        BackgroundColor(fill),
        BorderColor::all(line),
        Pickable::IGNORE,
    )
}

/// A shape of navy glass on `ground`, with a line of white glass around it.
pub fn glass(
    node: Node,
    radius: f32,
    (ground, alpha): (Color, f32),
    (stroke, line): (f32, f32),
) -> impl Bundle {
    let fill = art::over(ground, art::NAVY, alpha);
    let under = art::mixed(ground, art::NAVY, alpha);
    let line = art::over(under, art::WHITE, line);
    shape(node, radius, fill, stroke, line)
}

/// The pills along the upper edge of the table: their top, and how high they are.
pub const UPPER_EDGE: (f32, f32) = (28.0, 62.0);

/// A pill of navy glass on `ground` with a few words in it.
pub fn pill<'a>(
    parent: &'a mut Parent,
    ground: Color,
    (x, y, width, height): (f32, f32, f32, f32),
    (ink, words): (Color, &str),
) -> EntityCommands<'a> {
    let node = centred(at(x, y, width, height));
    let mut pill = parent.spawn(glass(node, height / 2.0, (ground, 0.8), (2.0, 0.4)));
    pill.with_children(|pill| placed(pill, set(27.0, 700, ink), words));
    pill
}

/// A node whose one line of words stands in its middle.
pub fn centred(node: Node) -> Node {
    Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..node
    }
}

/// Words that a [`centred`] box or a column places.
pub fn placed(parent: &mut Parent, set: Type, words: impl Into<String>) {
    parent.spawn((
        Text::new(words),
        TextLayout::no_wrap(),
        set.font(),
        Pickable::IGNORE,
    ));
}

/// How a large button looks.
pub struct Look {
    pub fill: Color,
    pub line: Color,
    pub title: Color,
    pub note: Color,
    pub glows: bool,
}

/// What goes on.
pub const CORAL_BUTTON: Look = Look {
    fill: art::CORAL,
    line: art::WHITE,
    title: art::WHITE,
    note: art::WHITE,
    glows: true,
};

/// A button with a line under its title that says what it does. Both are as large as its height
/// allows.
pub fn large(
    parent: &mut Parent,
    node: Node,
    inset: f32,
    look: &Look,
    title: &str,
    note: &str,
    press: impl Bundle,
) {
    let glow = match look.glows {
        true => vec![glow(28.0, art::CORAL)],
        false => Vec::new(),
    };
    let inner = match node.width {
        Val::Px(width) => Some((width - 8.0 - 2.0 * inset).max(0.0)),
        _ => None,
    };
    let (full_title, full_note) = (
        set(52.0, 900, look.title).line(62.0),
        set(28.0, 700, look.note),
    );
    let full_note = full_note.line(40.0);
    let height = match node.height {
        Val::Px(height) => height - 8.0 - 2.0 * 6.0,
        _ => f32::INFINITY,
    };
    let scale = (height / (full_title.line + full_note.line)).min(1.0);
    let [full_title, full_note] =
        [full_title, full_note].map(|set| set.scaled_with_its_line(scale));
    let column = Node {
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        padding: UiRect::horizontal(px(inset)),
        ..node
    };
    parent
        .spawn((
            shape(column, 30.0, look.fill, 4.0, look.line),
            BoxShadow(glow),
        ))
        .insert(press)
        .with_children(|button| {
            placed(button, full_title, title);
            match inner {
                Some(width) => {
                    let target = (width - 12.0).max(0.0);
                    let one_line = full_note.fitted_to(target, note);
                    if one_line.size >= 20.0 {
                        let fitted = if one_line.size < full_note.size {
                            one_line.own_line()
                        } else {
                            one_line
                        };
                        placed(button, fitted, note);
                    } else {
                        // Two lines keep very long waiting lists readable inside the button.
                        let base = set(24.0, 700, look.note);
                        let scale = base.two_line_scale(target, note);
                        let two = base.scaled(scale).line(29.0 * scale);
                        let box_ = Node {
                            width: percent(100),
                            ..default()
                        };
                        text(button, box_, two, note);
                    }
                }
                None => placed(button, full_note, note),
            }
        });
}

pub fn picture(parent: &mut Parent, node: Node, image: Handle<Image>) {
    parent.spawn((node, ImageNode::new(image), Pickable::IGNORE));
}

pub fn shadow(down: f32, blur: f32, colour: Color) -> ShadowStyle {
    ShadowStyle {
        color: colour,
        x_offset: px(0),
        y_offset: px(down),
        spread_radius: px(0),
        blur_radius: px(blur),
    }
}

/// Light around a shape that counts. The still draws it wider and at 0.6, and it looks
/// the same: see `art::over`.
pub fn glow(blur: f32, colour: Color) -> ShadowStyle {
    shadow(0.0, blur * 0.7, colour.with_alpha(0.28))
}

// ---- Cards ----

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

// ---- Scrolling ----

/// How far a panel that scrolls holds more than it shows, to the right and down, in the still's
/// pixels.
pub fn hidden(node: &ComputedNode) -> Vec2 {
    (node.content_size() - node.size()).max(Vec2::ZERO) * node.inverse_scale_factor()
}

/// Where a panel scrolled to `from` comes to after the wheel was `turned` by so many of its units.
/// A notch moves it by one `line`. It stays within what the panel has `hidden`.
pub fn scrolled(from: f32, hidden: f32, unit: MouseScrollUnit, turned: f32, line: f32) -> f32 {
    let line = match unit {
        MouseScrollUnit::Line => line,
        MouseScrollUnit::Pixel => 1.0,
    };
    (from.min(hidden) - turned * line).clamp(0.0, hidden)
}

// ---- Chips ----

/// The most chips in one pile.
const TALLEST: usize = 4;

/// A pile of these chips from its lower edge up.
fn pile(
    parent: &mut Parent,
    (x, y): (f32, f32),
    width: f32,
    chips: impl IntoIterator<Item = Handle<Image>>,
) {
    let height = 0.75 * width;
    for (index, chip) in chips.into_iter().enumerate() {
        // The picture is empty for a seventh of its height below the chip. Each chip stands a sixth
        // of its width above the one under it.
        let top = y - 0.86 * height - width / 6.0 * index as f32;
        picture(parent, at(x, top, width, height), chip);
    }
}

/// A pile of chips that stands for an amount, from its left end and its lower edge on. The
/// number beside it is the amount. The pile only grows with it: the largest chips that fit
/// the amount, four at most. It stays below the plate of whoever it lies before.
pub fn chips(parent: &mut Parent, art: &Art, (x, y): (f32, f32), amount: u32) {
    let chips = chips_for(art, amount).into_iter().take(TALLEST);
    pile(parent, (x + 8.0, y), 88.0, chips);
}

/// The pot's chips, in one pile beside the number at their right. Once that has no more room it moves
/// to the left, and the smallest chips stand in a pile of their own between it and the number.
pub fn pot_chips(parent: &mut Parent, art: &Art, (x, y): (f32, f32), amount: u32) {
    let mut chips = chips_for(art, amount);
    let smallest = chips.split_off(chips.len().min(TALLEST));
    // A little lower, but clear of the line under them that says where they came from.
    let beside_the_number = (x + 112.0, y + 4.0);
    if smallest.is_empty() {
        pile(parent, beside_the_number, 104.0, chips);
    } else {
        pile(parent, (x, y), 104.0, chips);
        let smallest = smallest.into_iter().take(TALLEST - 1);
        pile(parent, beside_the_number, 104.0, smallest);
    }
}

fn chips_for(art: &Art, mut amount: u32) -> Vec<Handle<Image>> {
    let chips = &art.chips;
    let kinds = [
        (50, &chips.blue),
        (10, &chips.coral),
        (5, &chips.gold),
        (1, &chips.cream),
    ];
    let mut pile = Vec::new();
    for (worth, chip) in kinds {
        while amount >= worth && pile.len() < 2 * TALLEST {
            pile.push(chip.clone());
            amount -= worth;
        }
    }
    pile
}
