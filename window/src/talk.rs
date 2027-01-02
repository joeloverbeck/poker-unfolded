//! What somebody says, beside their face, until the owner has read it.
//!
//! One line waits at a time, in a balloon, until the owner reads it with Next or Space, or sends a
//! reply. Then [`so_far`](crate::so_far) has it, where everything done and said stays to be read
//! again. Nothing expires and nothing is replaced while it is on show. At the owner's decision it
//! closes their silent actions until then ([`waiting_speaker`]).
//!
//! The balloon is light paper with a pointer to whoever speaks. It joins short sentences from the
//! front while all of it fits in three lines of the small type, and counts balloons (or shows only
//! "waiting" when one balloon holds the whole line).
//! The running evening knows what was said and which line waits, and [`Table`] which of its balloons
//! the owner has come to. The line is read with its last balloon, or at once by a reply. On the sheet
//! between hands the whole line stands.
//!
//! Nothing here touches the hand: what is said and typed moves no chip and answers no decision.

use bevy::ecs::message::MessageUpdateSystems;
use bevy::prelude::*;
use bevy::text::LineBreak;
use poker_unfolded::Seat;
use poker_words::{self as say, YOU};

use crate::arrivals;
use crate::art::{self, NAVY, ON_PAPER, WHITE};
use crate::buttons::Button;
use crate::named::Control;
use crate::outlined::{self, Paint};
use crate::paint::{
    Parent, Type, at, centred, covering, fitted_words, placed, set, shape, text, words,
};
use crate::pieces::{Painted, Piece, painted};
use crate::play::{Latest, Press, Shown, Table};
use crate::reacting::{Grows, Says};
use crate::scrolling::{self, LongText};

/// Which words the presses are for, what the owner could not say, and how the field in which they
/// write stands.
#[derive(Resource, Default)]
pub struct Talk {
    /// What waited to be read in the last frame that the window had drawn when this one began.
    drawn: Shown,
    /// The same when the presses of this frame were made. What came later has not been seen yet.
    seen: Shown,
    pub not_said: Option<NotSaid>,
    /// The field in which the owner writes, with all that it holds while it is out of sight too.
    pub typed: ReplyField,
}

/// What the rest of the window has to know of the field in which the owner writes.
#[derive(Clone, Copy)]
pub struct ReplyField {
    /// Whether it holds anything but spaces.
    pub has_words: bool,
    /// How many rows its words take. An empty one has a single row.
    pub rows: usize,
}

impl Default for ReplyField {
    fn default() -> Self {
        ReplyField {
            has_words: false,
            rows: 1,
        }
    }
}

impl ReplyField {
    /// The way from one row to the next.
    pub const ROW: f32 = 44.0;

    /// How much taller it is than with a single row. Its lower edge stays, so that is how far it
    /// reaches up.
    pub fn grown(self) -> f32 {
        (self.rows - 1) as f32 * Self::ROW
    }
}

/// What the owner could not say.
pub struct NotSaid {
    /// The words as they typed them.
    pub words: String,
    /// The reason, as the window says it.
    pub why: String,
    /// What was on show then. At the table the line that has the reason says something else once that
    /// has changed.
    pub then: Latest,
}

impl Talk {
    pub fn drawn(&self) -> Shown {
        self.drawn
    }

    /// The field as it stands on show. What it holds while nothing can be said there waits out of
    /// sight.
    pub fn reply_field(&self, table: &Table) -> ReplyField {
        match table.takes_words() {
            true => self.typed,
            false => ReplyField::default(),
        }
    }

    /// Notes the balloon that was on show when the presses of this frame were made.
    pub fn presses_are_for(&mut self, shown: Shown) {
        self.seen = shown;
    }

    /// The balloon that was on show when the presses of this frame were made. They read no other.
    pub fn seen(&self) -> Shown {
        self.seen
    }
}

pub fn add(app: &mut App) {
    app.init_resource::<Talk>();
    let note = note_the_drawn.before(MessageUpdateSystems);
    app.add_systems(First, note.before(arrivals::hand_on));
}

/// Whose line the owner can answer with their action.
pub fn waiting_speaker(table: &Table) -> Option<String> {
    table.choices()?;
    let speaker = table.unread()?.by;
    table.names().remove(&speaker)
}

/// Notes which balloon is drawn as a frame begins, before any press in it. The Next button carries
/// it.
fn note_the_drawn(controls: Query<&Press>, mut talk: ResMut<Talk>) {
    for press in &controls {
        if let Press::Next(shown) = press {
            // It changes nothing on show, so the table is not drawn again for it.
            talk.bypass_change_detection().drawn = *shown;
        }
    }
}

// ---- The balloon ----

/// One of the balloon's two type sizes, its line height and the width its words wrap within.
#[derive(Clone, Copy)]
struct BalloonType {
    size: f32,
    line: f32,
    wraps: f32,
}

/// Large type: fits three lines in the balloon's 184 px text box (3 × 60 = 180).
const LARGE: BalloonType = BalloonType {
    size: 46.0,
    line: 60.0,
    wraps: 470.0,
};

/// Small type: joins up to three lines (3 × 46 = 138), and scrolls beyond four (4 × 46 = 184).
const SMALL: BalloonType = BalloonType {
    size: 36.0,
    line: 46.0,
    wraps: 530.0,
};

const BALLOON_WEIGHT: u16 = 800;
const BALLOON_LINES: usize = 3;

/// Diameter of each balloon-count dot, shared with layout tests.
pub(crate) const DOT_SIZE: f32 = 20.0;

/// A breakable piece of quoted balloon text, with any breakable whitespace before it.
struct Unit<'a> {
    before: &'a str,
    text: &'a str,
}

fn is_breakable_space(c: char) -> bool {
    matches!(c, ' ' | '\u{2008}'..='\u{200a}')
}

/// Splits `text` into breakable units: at ASCII or breakable Unicode spaces (U+2008..=U+200A),
/// after compound hyphens (alphanumeric-alphabetic, as in `unfolded_lettering::pieces`), and after
/// em-dashes, en-dashes or slashes when followed by a non-closing character.
fn units(text: &str) -> Vec<Unit<'_>> {
    let mut out = Vec::new();
    let mut index = 0;
    let bytes = text.len();
    while index < bytes {
        let space_start = index;
        while let Some(c) = text[index..].chars().next() {
            if is_breakable_space(c) {
                index += c.len_utf8();
            } else {
                break;
            }
        }
        let before = &text[space_start..index];
        let run_start = index;
        while let Some(c) = text[index..].chars().next() {
            if is_breakable_space(c) {
                break;
            }
            index += c.len_utf8();
        }
        if run_start == index {
            break;
        }
        let run = &text[run_start..index];
        let mut part_start = 0;
        let mut previous: Option<char> = None;
        let mut chars = run.char_indices().peekable();
        while let Some((at, c)) = chars.next() {
            let next = chars.peek().map(|&(_, next)| next);
            let compound_hyphen = c == '-'
                && previous.is_some_and(char::is_alphanumeric)
                && next.is_some_and(char::is_alphabetic);
            let dash_or_slash = matches!(c, '\u{2014}' | '\u{2013}' | '/')
                && next.is_some_and(|n| {
                    !matches!(
                        n,
                        '\u{201d}'
                            | '"'
                            | '\''
                            | '\u{2019}'
                            | '.'
                            | ','
                            | '!'
                            | '?'
                            | ')'
                            | ']'
                            | ';'
                    )
                });
            if compound_hyphen || dash_or_slash {
                let end = at + c.len_utf8();
                out.push(Unit {
                    before: if part_start == 0 { before } else { "" },
                    text: &run[part_start..end],
                });
                part_start = end;
            }
            previous = Some(c);
        }
        if part_start < run.len() {
            out.push(Unit {
                before: if part_start == 0 { before } else { "" },
                text: &run[part_start..],
            });
        }
    }
    out
}

fn join_units(units: &[Unit<'_>]) -> String {
    let mut line = String::new();
    for (index, unit) in units.iter().enumerate() {
        if index > 0 {
            line.push_str(unit.before);
        }
        line.push_str(unit.text);
    }
    line
}

/// Breaks a single unbroken unit that still exceeds `width` along non-combining character
/// boundaries so nothing spills horizontally past the balloon.
fn wrap_overwide(
    setting: &unfolded_lettering::Setting<'_>,
    width: f32,
    text: &str,
    out: &mut Vec<String>,
) {
    let boundaries: Vec<usize> = text
        .char_indices()
        .filter(|&(at, c)| at == 0 || !(0x0300..=0x036f).contains(&(c as u32)))
        .map(|(at, _)| at)
        .chain(std::iter::once(text.len()))
        .collect();
    let mut start = 0usize;
    while start + 1 < boundaries.len() {
        let mut end = start + 1;
        while end + 1 < boundaries.len() {
            let candidate = &text[boundaries[start]..boundaries[end + 1]];
            if setting.shaped_width(candidate, 0.0) <= width {
                end += 1;
            } else {
                break;
            }
        }
        out.push(text[boundaries[start]..boundaries[end]].to_owned());
        start = end;
    }
}

impl BalloonType {
    fn lettering(self) -> unfolded_lettering::Setting<'static> {
        unfolded_lettering::Setting {
            file: crate::art::TYPEFACE,
            weight: BALLOON_WEIGHT,
            size: self.size,
        }
    }

    /// Breaks `words` (with quotation marks included) into lines within `self.wraps` at spaces,
    /// compound hyphens, dashes, or slashes, falling back to character boundaries for a single
    /// unbroken token wider than `self.wraps`.
    fn lines(self, words: &str) -> Vec<String> {
        let setting = self.lettering();
        let quoted = format!("\u{201c}{words}\u{201d}");
        let units = units(&quoted);
        let spans = unfolded_lettering::filled(
            units.len(),
            |_| self.wraps,
            |range| setting.shaped_width(&join_units(&units[range]), 0.0),
        );
        let mut out = Vec::with_capacity(spans.len());
        for span in spans {
            let line = join_units(&units[span]);
            if setting.shaped_width(&line, 0.0) <= self.wraps {
                out.push(line);
            } else {
                wrap_overwide(&setting, self.wraps, &line, &mut out);
            }
        }
        out
    }

    /// Breaks `words` if every word-level line fits within `self.wraps` without mid-word breaks
    /// and there are at most three lines.
    fn fits(self, words: &str) -> Option<Vec<String>> {
        let setting = self.lettering();
        let quoted = format!("\u{201c}{words}\u{201d}");
        let units = units(&quoted);
        let spans = unfolded_lettering::filled(
            units.len(),
            |_| self.wraps,
            |range| setting.shaped_width(&join_units(&units[range]), 0.0),
        );
        if spans.len() > BALLOON_LINES {
            return None;
        }
        let mut lines = Vec::with_capacity(spans.len());
        for span in spans {
            let line = join_units(&units[span]);
            if setting.shaped_width(&line, 0.0) > self.wraps {
                return None;
            }
            lines.push(line);
        }
        Some(lines)
    }

    fn paint(self) -> Type {
        set(self.size, BALLOON_WEIGHT, NAVY).line(self.line)
    }
}

/// Divides a spoken line into balloons under limit B (`art/rounds/01-table`, "Short sentences share
/// a balloon"): each balloon begins with the next sentence and takes in those after it while all of
/// it fits in three lines of the small type.
pub fn balloons(line: &str) -> Vec<String> {
    let mut sentences = say::sentences(line).into_iter();
    let Some(first) = sentences.next() else {
        return Vec::new();
    };
    let mut balloons = Vec::new();
    let mut current = first.to_owned();
    for sentence in sentences {
        let joined = format!("{current} {sentence}");
        if SMALL.fits(&joined).is_some() {
            current = joined;
        } else {
            balloons.push(current);
            current = sentence.to_owned();
        }
    }
    balloons.push(current);
    balloons
}

/// Chooses large type where `words` (quoted) fit in three lines of it, and small type otherwise,
/// returning the type and the pre-broken lines to draw without wrapping again.
fn set_balloon(words: &str) -> (BalloonType, Vec<String>) {
    match LARGE.fits(words) {
        Some(lines) => (LARGE, lines),
        None => (SMALL, SMALL.lines(words)),
    }
}

/// Where a speaker's balloon stands: its top left corner, and whether its pointer points left. Each
/// is beside its speaker and clear of every face that anybody at the table wears while they speak,
/// Petronella's hair and Hedvig's raised hand included. Whoever has a wider head than others brings
/// along how much further away theirs stands. What still goes under is the tip of an ear where
/// Leopold is annoyed, and a part of the far horn or its ribbon where Gundula is furious or sad,
/// under her own balloon and under Hedvig's, and under Hedvig's while she dozes. The pointer of
/// Gottlieb's ends on the fur of his far shoulder.
fn balloon_place(table: &Table, seat: Seat) -> (f32, f32, bool) {
    let further = table.portraits(seat).map_or(0.0, |it| it.balloon_further);
    match seat {
        Seat::B => (602.0 + further, 250.0, true),
        Seat::C => (644.0 - further, 190.0, false),
        _ => (1732.0 - further, 236.0, false),
    }
}

/// What waits to be read, as it stands on show, and what a press on Next has to name to go on.
pub struct OnShow {
    pub shown: Shown,
    speaker: Seat,
    pub name: String,
    pub words: String,
    /// Which balloon of the line this is, counted from 0, and how many there are.
    count: Option<(usize, usize)>,
    /// The speaker's face and their listener.
    pub manner: String,
}

/// The line that waits to be read. While the owner looks back it waits out of sight: it was said
/// later than the moment on show.
pub fn on_show(table: &Table) -> Option<OnShow> {
    let (said, shown) = table.unread().zip(table.shown())?;
    let names = table.names();
    let (words, count) = match shown.balloon {
        Some(index) => {
            let balloons = balloons(&said.words);
            let count = balloons.len();
            let words = balloons.into_iter().nth(index).unwrap_or_default();
            (words, Some((index, count)))
        }
        None => (said.words.clone(), None),
    };
    Some(OnShow {
        shown,
        speaker: said.by,
        name: names[&said.by].clone(),
        words,
        count,
        manner: say::manner(said, YOU, |seat| names[&seat].clone()),
    })
}

/// How large the balloon is with its pointer.
const BALLOON: Vec2 = Vec2::new(640.0, 420.0);

/// Its paper. The pointer takes the rest of the width at one side, and of the height.
const BALLOONS_PAPER: Vec2 = Vec2::new(622.0, 352.0);

/// The pointer of a balloon beside somebody at the right. It begins behind the paper.
const POINTER: [Vec2; 3] = [
    Vec2::new(536.0, 330.0),
    Vec2::new(607.0, 330.0),
    Vec2::new(634.0, 408.0),
];

/// What a test calls the pointer.
pub const POINTS: &str = "pointer";

/// The right end of the balloon on show.
pub fn balloon_ends(table: &Table) -> Option<f32> {
    let speaker = on_show(table)?.speaker;
    Some(balloon_place(table, speaker).0 + BALLOON.x)
}

/// The balloon on show, its speaker, its place in the line, how the line is said, and Next.
pub fn balloon(parent: &mut Parent, table: &Table) {
    let Some(line) = on_show(table) else {
        return;
    };
    let (x, y, tail_left) = balloon_place(table, line.speaker);
    // The speaker's tab stands 20 above the picture, and belongs to the balloon.
    let top_left = Vec2::new(x, y - 20.0);
    let area = Rect::from_corners(top_left, Vec2::new(x, y) + BALLOON);
    let pointer = POINTER.map(|it| match tail_left {
        true => Vec2::new(x + BALLOON.x - it.x, y + it.y),
        false => Vec2::new(x, y) + it,
    });
    let [.., tip] = pointer;
    let left = if tail_left {
        BALLOON.x - BALLOONS_PAPER.x
    } else {
        0.0
    };
    let grows = Grows::out_of(tip, area);
    parent
        .spawn((covering(area), Control("balloon"), grows, Pickable::IGNORE))
        .with_children(|balloon| {
            let paint = Paint {
                stroke: 4.0,
                edge: art::FRAME,
                ..Paint::plain(art::PAPER)
            };
            let (_, mut pointer) = outlined::shape(balloon, top_left, pointer.to_vec(), &paint);
            pointer.insert(Control(POINTS));
            let paper = at(left, 20.0, BALLOONS_PAPER.x, BALLOONS_PAPER.y);
            balloon.spawn((paper, painted(Piece::Paper)));
            // Grow with the speaker's name up to the balloon body's width, then fit inside it.
            let tab = Node {
                width: Val::Auto,
                min_width: px(140),
                max_width: px(540),
                padding: UiRect::horizontal(px(20)),
                ..centred(at(left + 40.0, 0.0, 0.0, 56.0))
            };
            let name = set(32.0, 900, WHITE)
                .fitted_to(488.0, &line.name)
                .own_line();
            balloon
                .spawn((tab, painted(Piece::PlumTag)))
                .with_children(|tab| {
                    placed(tab, name, &*line.name);
                });

            // Large where the quoted words fit in three lines of it, small otherwise; drawn as
            // broken so what is counted is what is drawn.
            let (style, lines) = set_balloon(&line.words);
            let shows = (left + 48.0, 66.0, style.wraps, 184.0);
            let bar = (left + 590.0, 70.0, 12.0, 176.0);
            let which = LongText::Line(line.shown);
            let whole = at(0.0, 0.0, area.width(), area.height());
            balloon
                .spawn((whole, Says, Pickable::IGNORE))
                .with_children(|words| {
                    scrolling::column(words, table, which, shows, bar, |column| {
                        column.spawn((
                            scrolling::whole(),
                            Text::new(lines.join("\n")),
                            TextLayout::no_wrap(),
                            style.paint().font(),
                            Pickable::IGNORE,
                        ));
                    });
                });

            // Room to the left of Next (which stands at left + 384): 320 px keeps a 14 px gap.
            // Short manners sit on one line beside Next; longer ones wrap onto two inside the
            // balloon's paper, nudging the balloon count up to make room.
            let small = set(26.0, 700, ON_PAPER);
            let one_line = small.fitted_to(320.0, &line.manner).own_line();
            let two_lines = one_line.size < 22.0;
            let counts = if two_lines { 262.0 } else { 278.0 };
            if let Some(count) = line.count {
                counted(balloon, left + 50.0, counts, small, count);
            }
            if two_lines {
                let base = set(22.0, small.weight, small.colour);
                let scale = base.two_line_scale(312.0, &line.manner);
                let fitted = base.scaled(scale).line(28.0 * scale);
                let top = 296.0 + 0.5 * (56.0 - 2.0 * fitted.line);
                let place = Node {
                    height: Val::Auto,
                    ..at(left + 50.0, top, 320.0, 0.0)
                };
                text(balloon, place, fitted, &line.manner);
            } else {
                fitted_words(balloon, left + 50.0, 312.0, 320.0, small, line.manner);
            }
        });
    // It can be pressed in its place while the balloon still grows.
    let corner = top_left + Vec2::new(left + 384.0, 282.0);
    next(parent, corner.into(), line.shown, Some(tip));
}

/// Which balloon of how many this is: a dot for each, and the count in words. Where one balloon
/// holds the whole line, only "waiting" stands there, without a dot. More than four dots would
/// leave the words no room before Next, and then there are none.
fn counted(balloon: &mut Parent, x: f32, y: f32, set: Type, (index, count): (usize, usize)) {
    let dots = if (2..=4).contains(&count) { count } else { 0 };
    for dot in 0..dots {
        let colour = match dot == index {
            true => ON_PAPER,
            false => art::mixed(art::PAPER, ON_PAPER, 0.3),
        };
        let node = at(x + 30.0 * dot as f32, y + 8.0, DOT_SIZE, DOT_SIZE);
        balloon.spawn(shape(node, DOT_SIZE / 2.0, colour, 0.0, colour));
    }
    let after_dots = if dots > 0 {
        30.0 * dots as f32 + 6.0
    } else {
        0.0
    };
    let counter = if count <= 1 {
        "waiting".to_owned()
    } else {
        format!("{} of {count} \u{b7} waiting", index + 1)
    };
    words(balloon, x + after_dots, y, set, counter);
}

/// The words on show, as they were said.
pub fn quoted(column: &mut Parent, set: Type, words: &str) {
    let whole = Node {
        flex_shrink: 0.0,
        ..default()
    };
    column.spawn((
        whole,
        Text::new(format!("\u{201c}{words}\u{201d}")),
        set.font(),
        // A word that is wider than the column goes on below, so all of it can be read.
        TextLayout::linebreak(LineBreak::WordOrCharacter),
        Pickable::IGNORE,
    ));
}

/// The way on from the line on show, from its upper left corner, with the key that does the same
/// beside its name. On a balloon it is seen to grow out of this point.
pub fn next(paper: &mut Parent, (x, y): (f32, f32), shown: Shown, out_of: Option<Vec2>) {
    let area = Rect::new(x, y, x + 212.0, y + 60.0);
    let node = Node {
        column_gap: px(10),
        ..centred(covering(area))
    };
    let mut next = Button::new("next", Press::Next(shown));
    if let Some(point) = out_of {
        next = next.grows(Grows::out_of(point, area));
    }
    next.draw(paper, node, Painted::at(Piece::CoralButton, 0.42))
        .with_children(|next| {
            let key = centred(Node {
                padding: UiRect::axes(px(8), px(2)),
                ..default()
            });
            next.spawn(shape(key, 8.0, Color::NONE, 2.0, WHITE))
                .with_children(|key| placed(key, set(20.0, 900, WHITE), "Space"));
            placed(next, set(30.0, 900, WHITE), "Next \u{203a}");
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Issue #171: joining runs greedily from the front with no exceptions (also for a short last
    /// sentence), never cuts a sentence in two, keeps all words in order, and lets long sentences
    /// stand alone.
    #[test]
    fn balloons_join_from_the_front_and_preserve_all_words() {
        // Owner's example 1 with straight and curly apostrophes.
        for apostrophe in ['\'', '\u{2019}'] {
            let line = format!(
                "So. I{apostrophe}ve lost. I would have wished something better for such an \
                 evening, but it seems luck isn{apostrophe}t with me. Tomorrow then."
            );
            assert_eq!(
                balloons(&line),
                [
                    format!("So. I{apostrophe}ve lost."),
                    format!(
                        "I would have wished something better for such an evening, but it seems \
                         luck isn{apostrophe}t with me."
                    ),
                    "Tomorrow then.".to_owned(),
                ]
            );
        }

        // Owner's example 2: one balloon.
        let ha = "Ha ha! I knew I had it. You were bluffing!";
        assert_eq!(balloons(ha), [ha]);

        // Sheet row B.
        let sheet = "Oh, that was unkind. I had such plans for those chips. A new coat. \
                     A small boat, perhaps. Deal again.";
        assert_eq!(
            balloons(sheet),
            [
                "Oh, that was unkind. I had such plans for those chips. A new coat.",
                "A small boat, perhaps. Deal again.",
            ]
        );

        // No exception for a short last sentence: front-greedy fills balloon 1 through line 3,
        // leaving "Yes." alone in balloon 2 rather than rebalancing.
        let short_last = "Oh, that was unkind. I had such plans for those chips. A new coat of dark velvet cloth. Yes.";
        assert_eq!(
            balloons(short_last),
            [
                "Oh, that was unkind. I had such plans for those chips. A new coat of dark velvet cloth.",
                "Yes.",
            ]
        );
        // Conversely, a short last sentence joins when it does fit on line 3.
        assert_eq!(
            balloons("Oh, that was unkind. I had such plans for those chips. A new coat. Yes."),
            ["Oh, that was unkind. I had such plans for those chips. A new coat. Yes."]
        );

        // None of these three sentences is short enough to join.
        let dorn = [
            "I threw away a six, and now the board shows me its twin.",
            "My grandmother always said that whoever folds first gets to tell the longest story \
             afterwards.",
            "So take your time, all of you, because I have nowhere else to be tonight.",
        ];
        assert_eq!(balloons(&dorn.join(" ")), dorn);

        // Over-wide single unbroken word (> SMALL.wraps) cannot join with what follows.
        let wide_word = format!("{}. Hi.", "W".repeat(20));
        assert_eq!(
            balloons(&wide_word),
            [format!("{}.", "W".repeat(20)), "Hi.".to_owned()]
        );

        // Empty input yields no balloons.
        assert!(balloons("").is_empty());
        assert!(balloons("   ").is_empty());

        // Partition invariant: every balloon is a non-empty contiguous run of sentences in order.
        for sample in [ha, sheet, short_last, &dorn.join(" "), &wide_word] {
            let parts = say::sentences(sample);
            let grouped = balloons(sample);
            assert_eq!(grouped.join(" "), parts.join(" "), "{sample:?}");
            let mut rest = parts.as_slice();
            for chunk in &grouped {
                let mut joined = String::new();
                let mut taken = 0;
                for sentence in rest {
                    if !joined.is_empty() {
                        joined.push(' ');
                    }
                    joined.push_str(sentence);
                    taken += 1;
                    if joined == *chunk {
                        break;
                    }
                }
                assert_eq!(joined, *chunk, "sentence was cut in two for {sample:?}");
                rest = &rest[taken..];
            }
            assert!(rest.is_empty(), "leftover sentences for {sample:?}");
        }
    }

    /// Issue #171: large vs small type follows measured lines in the shipped typeface (the rule of
    /// 60 characters is gone), and quotation marks are included in both the type choice and joining.
    #[test]
    fn large_and_small_type_follow_shipped_typeface_and_include_quotation_marks() {
        // Narrow text over 60 characters fits in 3 lines of large type (46 px).
        let narrow = "It is a little tilt, still I'll sit till it lifts; it fits all right.";
        assert!(narrow.chars().count() > 60);
        let (style, lines) = set_balloon(narrow);
        assert_eq!(style.size, LARGE.size, "{lines:?}");
        assert!(lines.len() <= BALLOON_LINES, "{lines:?}");

        // Wide text of 60 characters or fewer exceeds 3 lines of large type -> small type (36 px).
        let wide = "WWWWWW WWWWWW WWWWWW WWWWWW WWWWWW.";
        assert!(wide.chars().count() <= 60);
        let (style, lines) = set_balloon(wide);
        assert_eq!(style.size, SMALL.size, "{lines:?}");
        assert!(lines.len() <= BALLOON_LINES, "{lines:?}");

        // Single unbroken word wider than LARGE.wraps (470) but fitting SMALL.wraps (530) drops to
        // small type even though it has only 13 characters.
        let one_wide_word = format!("{}.", "W".repeat(12));
        assert!(one_wide_word.chars().count() <= 60);
        let (style, lines) = set_balloon(&one_wide_word);
        assert_eq!(style.size, SMALL.size, "{lines:?}");
        assert_eq!(lines.len(), 1);

        // Quotation marks are included when judging 3 lines of large type: unquoted fits in 3
        // lines, quoted takes 4 -> chooses small type.
        let large_edge = "Alpha bravo charlie delta echo foxtrot golf hotel india juliet.";
        let unquoted = unfolded_lettering::broken(
            large_edge,
            |_| LARGE.wraps,
            |line| LARGE.lettering().shaped_width(line, 0.0),
        );
        let quoted = LARGE.lines(large_edge);
        assert_eq!(unquoted.len(), 3, "unquoted lines: {unquoted:?}");
        assert_eq!(quoted.len(), 4, "quoted lines: {quoted:?}");
        assert_eq!(set_balloon(large_edge).0.size, SMALL.size);

        // Quotation marks are included when judging 3 lines of small type for joining: unquoted
        // fits in 3 lines, quoted takes 4 -> sentences do not join.
        let small_first = "Oh, that was unkind. I had such plans for those chips.";
        let small_second = "A new coat of dark velvet cloths.";
        let combined = format!("{small_first} {small_second}");
        let unquoted = unfolded_lettering::broken(
            &combined,
            |_| SMALL.wraps,
            |line| SMALL.lettering().shaped_width(line, 0.0),
        );
        let quoted = SMALL.lines(&combined);
        assert_eq!(unquoted.len(), 3, "unquoted lines: {unquoted:?}");
        assert_eq!(quoted.len(), 4, "quoted lines: {quoted:?}");
        assert_eq!(balloons(&combined), [small_first, small_second]);
    }
}
