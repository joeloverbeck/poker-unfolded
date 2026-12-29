//! What somebody says, beside their face, until the owner has read it.
//!
//! One line waits at a time, in a balloon, until the owner reads it with Next or Space, or sends a
//! reply. Then [`table_talk`](crate::table_talk) has it, where everything said stays to be read
//! again. Nothing expires and nothing is replaced while it is on show. At the owner's decision it
//! closes their actions until then ([`read_first`]).
//!
//! The balloon joins short sentences from the front while all of it fits in three lines of the
//! small type, and counts balloons (or shows only "waiting" when one balloon holds the whole line).
//! In an evening the running evening knows what was said and which line waits, and [`Table`] which
//! of its balloons the owner has come to. The line is read with its last balloon, or at once by a
//! reply. On the sheet between hands the whole line stands.
//!
//! The staged hand has prepared speeches, and [`Talk`] goes through their sentences. A reply answers
//! the waiting sentence, if its speech has been on show, and puts the rest of that speech in Table
//! Talk. A stand-in who would speak while a sentence waits is held, and when the balloon is free the
//! newest of them speaks.
//!
//! Nothing here touches the hand: what is said and typed moves no chip and answers no decision.

use bevy::ecs::message::MessageUpdateSystems;
use bevy::prelude::*;
use poker_unfolded::{Moment, Seat, View};
use poker_words as say;
use running_evening::Unsayable;
use staged_hand::{Speech, YOU, prepared_talk};

use crate::arrivals;
use crate::art::{Art, CORAL, GREY_LILAC, NAVY, WHITE};
use crate::keys::ReplyOnItsWay;
use crate::named::Control;
use crate::paint::{Parent, Type, at, centred, fitted_words, placed, set, shape, text, words};
use crate::play::{Press, Shown, Table, pressed};
use crate::scrolling::{self, LongText};

/// Everything said at the staged hand and the sentence that waits there, and at any table which
/// words the presses are for.
#[derive(Resource, Default)]
pub struct Talk {
    /// The last moment whose talk has been heard.
    heard: Option<Moment>,
    /// What Table Talk holds, oldest first.
    said: Vec<Said>,
    waiting: Option<Waiting>,
    /// A speech that came while a sentence waited. Only the newest is kept.
    held: Option<Speech>,
    /// Counts every sentence of the staged hand put in the balloon, so a press says which one it
    /// read.
    shown: u32,
    /// What waited to be read in the last frame that the window had drawn when this one began.
    drawn: Shown,
    /// The same when the presses of this frame were made. What came later has not been seen yet.
    seen: Shown,
    pub not_said: Option<NotSaid>,
}

/// What the owner could not say.
pub struct NotSaid {
    /// The words as they typed them.
    pub words: String,
    /// The reason, as the window says it.
    pub why: String,
}

struct Said {
    seat: Seat,
    words: String,
}

#[derive(Clone, Copy)]
struct Waiting {
    speech: Speech,
    /// Which of its lines is on show.
    line: usize,
}

impl Talk {
    /// Takes in what happened at the moment of `view`: a stand-in may speak.
    fn hear(&mut self, view: &View) {
        self.heard = Some(view.moment);
        if let Some(speech) = prepared_talk(view) {
            match self.waiting {
                Some(_) => self.held = Some(speech),
                None => self.start(speech),
            }
        }
    }

    /// Whether a sentence of the staged hand waits in the balloon.
    pub fn waits(&self) -> bool {
        self.waiting.is_some()
    }

    /// Who said what at the staged hand and has been read, oldest first.
    pub fn said(&self) -> impl Iterator<Item = (Seat, &str)> {
        self.said.iter().map(|said| (said.seat, &said.words[..]))
    }

    /// The sentence on show now.
    #[cfg(test)]
    pub fn on_show(&self) -> u32 {
        self.shown
    }

    pub fn drawn(&self) -> Shown {
        self.drawn
    }

    /// Notes the balloon that was on show when the presses of this frame were made.
    pub fn presses_are_for(&mut self, shown: Shown) {
        self.seen = shown;
    }

    /// The balloon that was on show when the presses of this frame were made. They read no other.
    pub fn seen(&self) -> Shown {
        self.seen
    }

    /// Reads the sentence on show into Table Talk and shows the next one, if `shown` is still
    /// the sentence on show. A late press reads nothing.
    pub fn read(&mut self, shown: u32) {
        let Some(Waiting { speech, line }) = self.waiting else {
            return;
        };
        if shown != self.shown {
            return;
        }
        self.say(speech.speaker, speech.lines[line]);
        if line + 1 < speech.lines.len() {
            self.waiting = Some(Waiting {
                speech,
                line: line + 1,
            });
            self.shown += 1;
        } else {
            self.waiting = None;
            self.start_held();
        }
    }

    /// What Table Talk holds, the sentence on show, and the first one of the speech held behind it.
    #[cfg(test)]
    pub fn told(&self) -> (Vec<&str>, Option<&str>, Option<&str>) {
        let said = self.said.iter().map(|said| said.words.as_str()).collect();
        let shown = self.waiting.map(|it| it.speech.lines[it.line]);
        (said, shown, self.held.map(|speech| speech.lines[0]))
    }

    /// The owner's reply, which is only text. It answers the waiting sentence, if
    /// its speech has been on show.
    pub fn reply(&mut self, words: &str) {
        self.answer();
        self.say(YOU, words);
    }

    /// The sentence on show and the rest of its speech go to Table Talk. A speech that was
    /// not on show when the presses of this frame were made stays.
    fn answer(&mut self) {
        let Some(Waiting { speech, line }) = self.waiting else {
            return;
        };
        let first = self.shown - line as u32;
        if first > self.seen.line {
            return;
        }
        self.waiting = None;
        for line in &speech.lines[line..] {
            self.say(speech.speaker, line);
        }
        self.start_held();
    }

    fn start(&mut self, speech: Speech) {
        self.waiting = Some(Waiting { speech, line: 0 });
        self.shown += 1;
    }

    fn start_held(&mut self) {
        if let Some(speech) = self.held.take() {
            self.start(speech);
        }
    }

    fn say(&mut self, seat: Seat, words: &str) {
        let words = words.to_owned();
        self.said.push(Said { seat, words });
    }
}

pub fn add(app: &mut App) {
    app.init_resource::<Talk>();
    let note = note_the_drawn.before(MessageUpdateSystems);
    app.add_systems(First, note.before(arrivals::hand_on));
}

/// Whether a line waits to be read.
pub fn waits(table: &Table, talk: &Talk) -> bool {
    talk.waits() || table.unread().is_some()
}

/// Why the owner cannot act at their decision yet, if a line waits to be read there. An evening
/// refuses their action by itself, but the staged hand knows nothing of what is said at it.
pub fn read_first(table: &Table, talk: &Talk) -> Option<String> {
    table.choices()?;
    if table.looking_back().is_some() {
        return None;
    }
    let name = if let Some(said) = table.unread() {
        table.names().remove(&said.by)?
    } else {
        say::name(table.view(), talk.waiting?.speech.speaker)
    };
    Some(say::read_first(&name))
}

/// The owner says something. `began_at` is the line that was on show when they began to write, and
/// in an evening their words read no other. It says why, if they cannot be said.
pub fn reply(
    table: &mut Table,
    talk: &mut Talk,
    words: &str,
    began_at: u32,
) -> Result<(), Unsayable> {
    match table.runs_by_itself() {
        true => table.say(words, Some(began_at)),
        false => {
            talk.reply(words);
            Ok(())
        }
    }
}

/// Goes on from what waits to be read, if it still stands on show.
pub fn read(table: &mut Table, talk: &mut Talk, shown: Shown) {
    match table.runs_by_itself() {
        true => table.read(shown),
        false => talk.read(shown.line),
    }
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

/// Hears each moment that play has come to since the last one heard, before the table is drawn.
/// Each can have a line of its own. An earlier moment on show is not heard again.
///
/// While a reply is on its way, all of it waits for the next frame. The reply is handled at the
/// end of this one, and until then the sentence that it answers is still on show: a new line
/// would take the place of the one held behind it.
///
/// Only the staged hand has prepared lines. In an evening nobody says any of them.
pub fn hear(table: Res<Table>, mut talk: ResMut<Talk>, reply: Res<ReplyOnItsWay>) {
    if reply.0 || table.runs_by_itself() {
        return;
    }
    for view in table.since(talk.heard) {
        talk.hear(&view);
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

/// Where a speaker's balloon stands: the top left corner of the picture, and whether its tail
/// points left. The still draws Dorn's alone; the others are placed beside their faces in the
/// same way, clear of every face's eyes and of every control. The one at the left is clear of
/// Petronella's hair, too.
fn balloon_place(seat: Seat) -> (f32, f32, bool) {
    match seat {
        Seat::B => (602.0, 250.0, true),
        Seat::C => (730.0, 190.0, false),
        _ => (1800.0, 236.0, false),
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
    /// The speaker's face and their listener. The staged hand has neither.
    pub manner: String,
}

/// The line that waits to be read. While the owner looks back it waits out of sight: it was said
/// later than the moment on show.
pub fn on_show(table: &Table, talk: &Talk) -> Option<OnShow> {
    if table.looking_back().is_some() {
        return None;
    }
    if let Some((said, shown)) = table.unread().zip(table.shown()) {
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
        return Some(OnShow {
            shown,
            speaker: said.by,
            name: names[&said.by].clone(),
            words,
            count,
            manner: say::manner(said, YOU, |seat| names[&seat].clone()),
        });
    }
    let Waiting { speech, line } = talk.waiting?;
    Some(OnShow {
        shown: Shown {
            line: talk.shown,
            balloon: None,
        },
        speaker: speech.speaker,
        name: say::name(table.view(), speech.speaker),
        words: speech.lines[line].to_owned(),
        count: Some((line, speech.lines.len())),
        manner: String::new(),
    })
}

/// The balloon on show, its speaker, its place in the line, how the line is said, and Next.
pub fn balloon(parent: &mut Parent, art: &Art, table: &Table, talk: &Talk) {
    let Some(line) = on_show(table, talk) else {
        return;
    };
    let (x, y, tail_left) = balloon_place(line.speaker);
    // The speaker's tab stands 20 above the picture, and belongs to the balloon.
    let place = at(x, y - 20.0, 640.0, 440.0);
    parent
        .spawn((place, Control("balloon"), Pickable::IGNORE))
        .with_children(|balloon| {
            balloon.spawn((
                at(0.0, 20.0, 640.0, 420.0),
                ImageNode {
                    image: art.balloon.clone(),
                    flip_x: tail_left,
                    ..default()
                },
                Pickable::IGNORE,
            ));
            // The body of the picture: its tail takes 18 of the 640 on one side.
            let left = if tail_left { 18.0 } else { 0.0 };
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
                .spawn(shape(tab, 28.0, CORAL, 4.0, NAVY))
                .with_children(|tab| {
                    placed(tab, name, &*line.name);
                });

            // Large where the quoted words fit in three lines of it, small otherwise; drawn as
            // broken so what is counted is what is drawn.
            let (style, lines) = set_balloon(&line.words);
            let shows = (left + 48.0, 66.0, style.wraps, 184.0);
            let bar = (left + 590.0, 70.0, 12.0, 176.0);
            let which = LongText::Line(line.shown);
            scrolling::column(balloon, table, which, shows, bar, |column| {
                column.spawn((
                    scrolling::whole(),
                    Text::new(lines.join("\n")),
                    TextLayout::no_wrap(),
                    style.paint().font(),
                    Pickable::IGNORE,
                ));
            });

            // Room to the left of Next (which stands at left + 384): 320 px keeps a 14 px gap.
            // Short manners sit on one line beside Next; longer ones wrap onto two inside the
            // balloon's white body, nudging the balloon count up to make room.
            let small = set(26.0, 700, GREY_LILAC);
            let one_line = small.fitted_to(320.0, &line.manner).own_line();
            let two_lines = !line.manner.is_empty() && one_line.size < 22.0;
            let counts = match (line.manner.is_empty(), two_lines) {
                (true, _) => 298.0,
                (false, false) => 278.0,
                (false, true) => 262.0,
            };
            if let Some(count) = line.count {
                counted(balloon, left + 50.0, counts, small, count);
            }
            if !line.manner.is_empty() {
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
            }
            next(balloon, left + 384.0, 282.0, line.shown);
        });
}

/// Which balloon of how many this is: a dot for each, and the count in words. Where one balloon
/// holds the whole line, only "waiting" stands there, without a dot. More than four dots would
/// leave the words no room before Next, and then there are none.
fn counted(balloon: &mut Parent, x: f32, y: f32, set: Type, (index, count): (usize, usize)) {
    let dots = if (2..=4).contains(&count) { count } else { 0 };
    for dot in 0..dots {
        let colour = match dot == index {
            true => CORAL,
            false => Color::srgb_u8(0xd6, 0xd0, 0xe8),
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
        Pickable::IGNORE,
    ));
}

/// Next, with the key that does the same beside its name.
pub fn next(parent: &mut Parent, x: f32, y: f32, shown: Shown) {
    let next = Node {
        column_gap: px(10),
        ..centred(at(x, y, 212.0, 60.0))
    };
    parent
        .spawn(shape(next, 30.0, CORAL, 4.0, NAVY))
        .insert(pressed("next", Press::Next(shown)))
        .with_children(|next| {
            let key = centred(Node {
                padding: UiRect::axes(px(8), px(2)),
                ..default()
            });
            next.spawn(shape(
                key,
                8.0,
                crate::art::over(CORAL, WHITE, 0.2),
                2.0,
                WHITE,
            ))
            .with_children(|key| placed(key, set(20.0, 900, WHITE), "Space"));
            placed(next, set(32.0, 900, WHITE), "Next \u{203a}");
        });
}

#[cfg(test)]
mod tests {
    use poker_unfolded::Action;
    use staged_hand::Next;

    use crate::played::{BRAM, CALLA, DORN, Played};

    use super::*;

    /// The sentence on show, and the first line of the speech held behind it.
    fn on_show_and_held(talk: &Talk) -> (Option<&str>, Option<&str>) {
        let (_, shown, held) = talk.told();
        (shown, held)
    }

    // What each of them says first after the bet of 20.
    const BRAM_SAYS: Option<&str> = Some(BRAM);
    const CALLA_SAYS: Option<&str> = Some(CALLA);
    const DORN_SAYS: Option<&str> = Some(DORN);

    /// #48: a slow frame can hold both clicks of a double click on Continue. Bram goes all-in and
    /// speaks, and Calla calls and speaks. Bram's line was the first, so it waits to be read.
    #[test]
    fn two_clicks_in_one_frame_lose_no_line() {
        let mut hand = Played::bet_on_the_flop();
        hand.clicks(Press::Continue, 2);
        assert_eq!(on_show_and_held(hand.talk()), (BRAM_SAYS, CALLA_SAYS));
        assert!(said(hand.talk()).is_empty(), "nothing is read yet");
    }

    /// With Bram's line read, the same two clicks pass Calla's call and Dorn's fold.
    #[test]
    fn two_clicks_show_the_first_line_and_hold_the_next() {
        let mut hand = Played::bet_on_the_flop();
        hand.clicks(Press::Continue, 1);
        hand.read();
        assert_eq!(on_show_and_held(hand.talk()), (None, None));
        hand.clicks(Press::Continue, 2);
        assert_eq!(on_show_and_held(hand.talk()), (CALLA_SAYS, DORN_SAYS));
        assert_eq!(said(hand.talk()), ["All of it, then."]);
    }

    /// Only the newest line that comes while another waits is held, however the clicks fall into
    /// frames.
    #[test]
    fn three_clicks_leave_the_same_talk_in_one_frame_as_in_three() {
        for frames in [&[3][..], &[1, 1, 1], &[1, 2], &[2, 1]] {
            let mut hand = Played::bet_on_the_flop();
            for clicks in frames {
                hand.clicks(Press::Continue, *clicks);
            }
            assert_eq!(
                on_show_and_held(hand.talk()),
                (BRAM_SAYS, DORN_SAYS),
                "{frames:?}"
            );
            assert!(said(hand.talk()).is_empty(), "{frames:?}");
        }
    }

    /// #61: a click on Continue in the frame of a reply brings its line only once the reply has
    /// answered the sentence on show, as it does when they come one at a time.
    #[test]
    fn a_reply_and_a_click_on_continue_in_one_frame_lose_no_line() {
        let mut hand = Played::bet_on_the_flop();
        hand.clicks(Press::Continue, 1);
        hand.clicks(Press::Continue, 1);
        assert_eq!(on_show_and_held(hand.talk()), (BRAM_SAYS, CALLA_SAYS));
        hand.fill("reply", "Well folded.");
        hand.enter();
        hand.clicks(Press::Continue, 1);
        assert_eq!(said(hand.talk()), ["All of it, then.", "Well folded."]);
        assert_eq!(on_show_and_held(hand.talk()), (CALLA_SAYS, DORN_SAYS));
    }

    /// The same with nobody waiting: the line that the click brings is not the one answered.
    #[test]
    fn a_reply_does_not_answer_a_line_that_came_with_it() {
        let mut hand = Played::bet_on_the_flop();
        hand.fill("reply", "Well folded.");
        hand.enter();
        hand.clicks(Press::Continue, 1);
        assert_eq!(said(hand.talk()), ["Well folded."]);
        assert_eq!(on_show_and_held(hand.talk()), (BRAM_SAYS, None));
    }

    /// Enter with nothing to send says nothing, and holds up no line that came with it: the window
    /// asks for the frame that brings it. While the table is out of reach Enter sends nothing.
    #[test]
    fn enter_that_sends_nothing_keeps_no_line_back() {
        for words in ["", "   "] {
            let mut hand = Played::bet_on_the_flop();
            hand.fill("reply", words);
            hand.enter();
            hand.clicks(Press::Continue, 1);
            assert!(said(hand.talk()).is_empty(), "{words:?}");
            assert_eq!(
                on_show_and_held(hand.talk()),
                (BRAM_SAYS, None),
                "{words:?}"
            );
        }
        for cover in [Press::Pause, Press::OpenHelp, Press::Earlier] {
            let mut hand = Played::bet_on_the_flop();
            hand.clicks(Press::Continue, 1);
            hand.clicks(cover, 1);
            hand.fill("reply", "Well folded.");
            hand.enter();
            hand.next();
            assert!(said(hand.talk()).is_empty(), "{cover:?}");
            assert_eq!(
                on_show_and_held(hand.talk()),
                (BRAM_SAYS, None),
                "{cover:?}"
            );
        }
    }

    /// Issue #118: "The practice hand follows the same rule." Nothing is placed before the whole
    /// speech has been read.
    #[test]
    fn a_speech_is_read_before_the_owner_acts() {
        let mut hand = Played::bet_on_the_flop();
        for _ in [BRAM, CALLA] {
            hand.clicks(Press::Continue, 1);
            hand.read();
        }
        hand.clicks(Press::Continue, 1);
        let decision = hand.table().view().clone();
        let first = "Dorn\u{2019}s line waits. Read it first, then choose.".to_owned();
        for _ in 0..3 {
            let (so_far, on_show) = (said(hand.talk()).len(), on_show_and_held(hand.talk()).0);
            let on_show = on_show.map(str::to_owned);
            assert!(hand.words().contains(&first) && hand.buttons_are_closed());
            for control in ["fold", "call", "closed raise"] {
                hand.click(control);
                hand.next();
                assert_eq!(hand.table().view(), &decision, "{control}");
                assert_eq!(on_show_and_held(hand.talk()).0, on_show.as_deref());
                assert_eq!(said(hand.talk()).len(), so_far, "{control}");
                assert!(hand.words().contains(&first), "{control}");
            }
            hand.read();
        }
        assert!(!hand.words().contains(&first) && !hand.buttons_are_closed());
        assert_eq!(hand.table().refusal, None);
        hand.act(Action::Call);
    }

    /// #61: a call in the frame of a reply leaves the held speech that the reply brings on show,
    /// for it is not drawn yet. Issue #118: "A line that arrives just as the owner presses a button
    /// costs them nothing". Here the call does nothing, since a sentence waited when it came.
    #[test]
    fn a_reply_and_a_call_in_one_frame_leave_the_held_speech_on_show() {
        let mut hand = Played::bet_on_the_flop();
        hand.go_on();
        assert_eq!(on_show_and_held(hand.talk()), (BRAM_SAYS, DORN_SAYS));
        hand.fill("reply", "Well folded.");
        hand.enter();
        hand.click("call");
        hand.next();
        assert_eq!(hand.table().next(), Next::YourDecision, "nothing is placed");
        assert_eq!(said(hand.talk()), ["All of it, then.", "Well folded."]);
        assert_eq!(on_show_and_held(hand.talk()), (DORN_SAYS, None));
        // Dorn has been on show now, so the next answer takes his whole speech.
        hand.fill("reply", "A long one.");
        hand.enter();
        hand.next();
        assert_eq!(said(hand.talk()).len(), 6);
        assert_eq!(on_show_and_held(hand.talk()), (None, None));
    }

    /// Every line of the hand is said once, and a look back and the return from it say nothing.
    #[test]
    fn no_line_is_said_twice() {
        let mut hand = Played::bet_on_the_flop();
        hand.clicks(Press::Continue, 2);
        for press in [
            Press::Earlier,
            Press::Earlier,
            Press::Later,
            Press::BackToNow,
        ] {
            hand.clicks(press, 1);
            assert_eq!(
                on_show_and_held(hand.talk()),
                (BRAM_SAYS, CALLA_SAYS),
                "{press:?}"
            );
        }
        hand.read();
        hand.read();
        assert_eq!(on_show_and_held(hand.talk()), (None, None));
        hand.clicks(Press::Continue, 1);
        assert_eq!(on_show_and_held(hand.talk()), (DORN_SAYS, None));
        hand.read_everything();
        hand.act(Action::Call);
        hand.go_on();
        hand.read_everything();
        hand.act(Action::Fold);
        let everything = [
            "All of it, then.",
            "I\u{2019}ll look.",
            "I threw away a six, and now the board shows me its twin.",
            "My grandmother always said that whoever folds first gets to tell the longest story \
             afterwards.",
            "So take your time, all of you, because I have nowhere else to be tonight.",
            "Nothing left for me to do now but watch.",
        ];
        assert_eq!(said(hand.talk()), everything);

        hand.go_on();
        assert_eq!(said(hand.talk()), everything, "nobody speaks after that");
    }

    /// Lines that wait and lines that were read both end with the try they were said in.
    #[test]
    fn playing_again_starts_with_nobody_having_spoken() {
        let mut hand = Played::bet_on_the_flop();
        hand.clicks(Press::Continue, 1);
        hand.read();
        hand.clicks(Press::Continue, 2);
        hand.read_everything();
        hand.act(Action::Fold);
        hand.go_on();
        assert!(!said(hand.talk()).is_empty(), "there is talk to forget");
        for press in [Press::PlayAgain, Press::Continue] {
            hand.clicks(press, 1);
            assert_eq!(on_show_and_held(hand.talk()), (None, None), "{press:?}");
            assert!(said(hand.talk()).is_empty(), "{press:?}");
        }
    }

    const THREE: Speech = Speech {
        speaker: Seat::D,
        lines: &["One.", "Two.", "Three."],
    };
    const HELD: Speech = Speech {
        speaker: Seat::C,
        lines: &["Later."],
    };

    fn said(talk: &Talk) -> Vec<&str> {
        talk.told().0
    }

    /// A press carries the sentence it was drawn for, so a second press that comes before the
    /// next sentence is drawn reads nothing, and no sentence is skipped.
    #[test]
    fn a_late_press_reads_nothing() {
        let mut talk = Talk::default();
        talk.start(THREE);
        let first = talk.on_show();
        talk.read(first);
        talk.read(first);
        assert_eq!(said(&talk), ["One."]);
        talk.read(talk.on_show());
        assert_eq!(said(&talk), ["One.", "Two."]);
    }

    /// A reply answers the sentence on show and puts the rest of its speech before the reply.
    /// Only then does a held speech take the balloon.
    #[test]
    fn a_reply_answers_the_rest_of_the_speech() {
        let mut talk = Talk::default();
        talk.start(THREE);
        talk.seen.line = talk.on_show();
        talk.read(talk.on_show());
        talk.held = Some(HELD);
        talk.reply("Well folded.");
        assert_eq!(said(&talk), ["One.", "Two.", "Three.", "Well folded."]);
        talk.read(talk.on_show());
        assert_eq!(said(&talk).last(), Some(&"Later."));
        assert!(!talk.waits());
    }

    /// #61: Space or Next can read the sentence on show in the frame of an answer. The speech that
    /// was held behind it then takes the balloon, and no answer takes it before it is drawn.
    #[test]
    fn an_answer_leaves_a_speech_that_is_not_drawn_yet() {
        let mut talk = Talk::default();
        talk.start(HELD);
        talk.seen.line = talk.on_show();
        talk.held = Some(THREE);
        talk.read(talk.on_show());
        talk.reply("Now?");
        assert_eq!(said(&talk), ["Later.", "Now?"]);
        assert!(talk.waits(), "the speech waits to be seen");
        talk.seen.line = talk.on_show();
        talk.reply("I see.");
        let everything = ["Later.", "Now?", "One.", "Two.", "Three.", "I see."];
        assert_eq!(said(&talk), everything);
    }

    /// Issue #171: joining runs greedily from the front with no exceptions (also for a short last
    /// sentence), never cuts a sentence in two, keeps all words in order, lets long sentences stand
    /// alone, and leaves the practice hand's prepared sentences unjoined.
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

        // Practice hand's Dorn speech: none of its three sentences is short enough to join.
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

    /// Issue #171: the practice hand's prepared sentences still stand one to a balloon and follow
    /// the same rules for type size and balloon count ("waiting" without a dot for a single
    /// balloon, dots and "k of 3 · waiting" for Dorn's three).
    #[test]
    fn practice_hand_follows_balloon_type_and_count_rules() {
        let mut hand = Played::bet_on_the_flop();

        // Bram ("All of it, then.") and Calla ("I'll look.") each take one balloon in large type.
        for expected in [BRAM, CALLA] {
            hand.clicks(Press::Continue, 1);
            let laid = hand.line_layout();
            assert_eq!(
                laid.text.replace('\n', " "),
                format!("\u{201c}{expected}\u{201d}")
            );
            assert_eq!(laid.size, LARGE.size, "{expected}: {laid:?}");
            assert!(laid.lines <= BALLOON_LINES, "{expected}: {laid:?}");
            assert!(laid.area.max.x <= laid.column.max.x + 1.0, "{laid:?}");
            assert!(!hand.on_show("line scrollbar"), "{expected}");
            assert_eq!(hand.balloon_dots(), 0, "{expected}");
            assert_eq!(hand.words().iter().filter(|w| *w == "waiting").count(), 1);
            assert!(!hand.words().iter().any(|w| w.contains("1 of 1")));
            assert_eq!(hand.unreadable(), Vec::<String>::new(), "{expected}");
            hand.read();
        }

        // Dorn's three prepared sentences stay one to a balloon with 3 dots and measured type sizes.
        hand.clicks(Press::Continue, 1);
        for (index, expected_size) in [(0, LARGE.size), (1, SMALL.size), (2, SMALL.size)] {
            let laid = hand.line_layout();
            assert_eq!(laid.size, expected_size, "Dorn balloon {index}: {laid:?}");
            assert!(laid.area.max.x <= laid.column.max.x + 1.0, "{laid:?}");
            assert!(!hand.on_show("line scrollbar"), "Dorn balloon {index}");
            assert_eq!(hand.balloon_dots(), 3, "Dorn balloon {index}");
            let count = format!("{} of 3 \u{b7} waiting", index + 1);
            assert!(hand.words().iter().any(|w| w == &count), "{count}");
            assert_eq!(hand.unreadable(), Vec::<String>::new());
            hand.read();
        }

        // Call to reach the turn, where Bram speaks one balloon ("Nothing left for me to do now but
        // watch.").
        hand.act(Action::Call);
        hand.go_on();
        let laid = hand.line_layout();
        assert_eq!(laid.size, LARGE.size, "Bram turn: {laid:?}");
        assert!(laid.lines <= BALLOON_LINES, "Bram turn: {laid:?}");
        assert!(!hand.on_show("line scrollbar"));
        assert_eq!(hand.balloon_dots(), 0);
        assert_eq!(hand.words().iter().filter(|w| *w == "waiting").count(), 1);
        assert_eq!(hand.unreadable(), Vec::<String>::new());
    }
}
