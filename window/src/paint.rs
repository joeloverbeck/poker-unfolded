//! How the window sets type and shapes. Every place and size is in the pixels of the chosen
//! still, 3072 by 1728, which the window scales to its own size.

use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::events::PointerScroll;
use bevy::prelude::*;
use bevy::text::{FontSize, FontSource, FontWeight, LetterSpacing, LineHeight};
use skrifa::instance::Size;
use skrifa::{FontRef, MetadataProvider, Tag};

use crate::art;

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
    pub face: Face,
}

/// Which typeface words are set in.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// For all that is read.
    Nunito,
    /// The club's lettering.
    Sansita,
}

impl Face {
    fn file(self) -> &'static [u8] {
        match self {
            Face::Nunito => art::TYPEFACE,
            Face::Sansita => art::LETTERING_FACE,
        }
    }

    /// The family that its file brings.
    fn family(self) -> &'static str {
        match self {
            Face::Nunito => art::FACE,
            Face::Sansita => art::LETTERING,
        }
    }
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
        face: Face::Nunito,
    }
}

/// A name or a heading in the club's lettering, Sansita ExtraBold. It has far fewer letters than
/// Nunito, and a heading with one that it lacks is in Nunito as a whole.
pub fn heading(size: f32, colour: Color, words: &str) -> Type {
    let nunito = set(size, 900, colour);
    let sansita = Type {
        weight: 800,
        face: Face::Sansita,
        ..nunito
    };
    match with_face(sansita, |face| face.draws(words)) {
        true => sansita,
        false => nunito,
    }
}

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

    /// The same, and how far below the top of its own line it has to stand to be in the middle of it.
    fn in_its_line(self, width: f32, words: &str) -> (f32, Self) {
        let fitted = self.fitted_to(width, words).own_line();
        (0.5 * (self.line - fitted.line), fitted)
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

    /// The two lines of `words` of which the wider is the narrowest, and how wide that one is. They
    /// part at a space. Without one the second is empty.
    pub fn two_lines(self, words: &str) -> (&str, &str, f32) {
        with_face(self, |face| {
            narrowest_pair(words, |first, second| {
                (face.width(first), face.width(second))
            })
        })
    }

    pub fn font(self) -> impl Bundle {
        (
            TextFont {
                font: FontSource::family(self.face.family()),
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
    let typeface = FontRef::new(type_.face.file()).expect("a built-in typeface");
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
    /// Whether it has every letter of these words.
    fn draws(&self, words: &str) -> bool {
        words
            .chars()
            .all(|letter| self.charmap.map(letter).is_some())
    }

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
    let (.., widest) = narrowest_pair(words, measure_pair);
    if widest <= width { 1.0 } else { width / widest }
}

/// What [`Type::two_lines`] says, by this measure.
fn narrowest_pair(
    words: &str,
    measure_pair: impl Fn(&str, &str) -> (f32, f32),
) -> (&str, &str, f32) {
    let mut narrowest = (words, "", measure_pair(words, "").0);
    for (at, _) in words.match_indices(' ') {
        let first = words[..at].trim_end_matches(' ');
        let second = words[at + 1..].trim_start_matches(' ');
        if !first.is_empty() && !second.is_empty() {
            let (w1, w2) = measure_pair(first, second);
            if w1.max(w2) < narrowest.2 {
                narrowest = (first, second, w1.max(w2));
            }
        }
    }
    narrowest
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
    line_of(parent, x, y, set, words).insert(shaded(set));
}

/// The shadow under words that are set like this.
pub fn shaded(set: Type) -> TextShadow {
    TextShadow {
        offset: Vec2::new(0.0, (set.size / 20.0).max(2.0)),
        color: Color::BLACK.with_alpha(0.6),
    }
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
    let (top, fitted) = full.in_its_line(width, &text);
    words(parent, x, y + top, fitted, text);
}

/// The same with a shadow under it, on the painted table.
pub fn fitted_shaded_words(
    parent: &mut Parent,
    (x, y): (f32, f32),
    width: f32,
    full: Type,
    text: &str,
) {
    let (top, fitted) = full.in_its_line(width, text);
    shaded_words(parent, x, y + top, fitted, text);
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
    parent.spawn(wrapping(node, set, words));
}

/// What [`text`] draws.
pub fn wrapping(node: Node, set: Type, words: &str) -> impl Bundle {
    (node, Text::new(words), set.font(), Pickable::IGNORE)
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

/// The labels along the upper edge of the table: their top, and how high they are.
pub const UPPER_EDGE: (f32, f32) = (28.0, 62.0);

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
    parent.spawn(in_one_line(set, words));
}

/// What [`placed`] draws.
pub fn in_one_line(set: Type, words: impl Into<String>) -> impl Bundle {
    (
        Text::new(words),
        TextLayout::no_wrap(),
        set.font(),
        Pickable::IGNORE,
    )
}

/// Draws something so large while this point, seen from its middle, stays where it is.
pub fn sized_around(point: Vec2, size: Vec2) -> UiTransform {
    let off = point * (1.0 - size);
    UiTransform {
        translation: Val2::px(off.x, off.y),
        scale: size,
        ..default()
    }
}

pub fn picture(parent: &mut Parent, node: Node, image: Handle<Image>) {
    parent.spawn(pictured(node, image));
}

/// What [`picture`] draws.
pub fn pictured(node: Node, image: Handle<Image>) -> impl Bundle {
    (node, ImageNode::new(image), Pickable::IGNORE)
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

// ---- Scrolling ----

/// How far a panel that scrolls holds more than it shows, in the still's pixels.
pub fn hidden(node: &ComputedNode) -> f32 {
    (node.content_size().y - node.size().y).max(0.0) * node.inverse_scale_factor()
}

/// Where a panel scrolled to `from` comes to after a turn of the wheel, whose notch moves it by
/// one `line`. It stays within what the panel holds.
pub fn scrolled(from: f32, node: &ComputedNode, turned: &PointerScroll, line: f32) -> f32 {
    let line = match turned.unit {
        MouseScrollUnit::Line => line,
        MouseScrollUnit::Pixel => 1.0,
    };
    let hidden = hidden(node);
    (from.min(hidden) - turned.y * line).clamp(0.0, hidden)
}
