//! The two fields of the owner's page in the hall: a line for their name, and their own words about
//! themselves. Both outlive every redrawing, so nothing that arrives cuts off the typing or moves
//! what is being read.
//!
//! The words scroll within their field, by the keys, the wheel and a scrollbar beside them. Bevy's
//! text field scrolls by itself only as far as its caret goes, and has no scrollbar. So an unseen
//! column lies over the field, as high as its words, and the scrollbar takes hold of that.
//! Whichever of the two is moved, the other follows.
//!
//! More fits into the fields than a name and an introduction may have, 200 and 6,000 characters. So
//! a somewhat longer text that is pasted is not lost, its length shows, and the owner shortens it
//! themselves. One that is longer still is not taken in.

use std::time::Duration;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseScrollUnit;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::input_focus::{FocusCause, FocusedInput, InputFocus};
use bevy::picking::events::PointerScroll;
use bevy::prelude::*;
use bevy::sprite::update_text2d_layout;
use bevy::text::{EditableText, FontCx, LayoutCx, LineBreak, TextCursorStyle, TextEdit};
use bevy::ui::UiSystems;
use bevy::ui_widgets::TextInput;
use bevy::window::RequestRedraw;

use crate::art::{self, NAVY};
use crate::by_itself::Clock;
use crate::gliding::Glide;
use crate::keys;
use crate::named::Control;
use crate::paint::{Parent, Type, at, set};
use crate::play::Table;
use crate::scrolling::{self, Dragged};
use crate::tonight::{Door, InTheHall, Page};

/// The paper of the two fields, as `art/rounds/06-wall/moment-your-page.jpg` has it. The second goes
/// 22 pixels further down there. Here why the owner cannot sit down has its place below it too.
pub const NAME: (f32, f32, f32, f32) = (2036.0, 336.0, 640.0, 92.0);
pub const WORDS: (f32, f32, f32, f32) = (2036.0, 512.0, 922.0, 688.0);

/// How far what is written keeps from the sides of its paper.
const INSET: f32 = 34.0;

/// How the owner's words are set, and their name, which is smaller where it would not fit.
const TYPED: Type = set(37.0, 600, NAVY).line(52.0);
const NAMED: Type = set(42.0, 700, NAVY).line(60.0);

/// The caret, as red as the board draws it.
const CARET: Color = Color::srgb_u8(0xcd, 0x47, 0x3b);

/// How many lines of the introduction show at a time.
const LINES: f32 = 12.0;

/// The most characters that the two fields take in, whatever may be shared of them.
const FITS_THE_NAME: usize = 200;
const FITS_THE_WORDS: usize = 6000;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Writes {
    Name,
    Words,
}

/// The column that the scrollbar takes hold of, and where the two last agreed that the words are
/// scrolled to.
#[derive(Component)]
#[require(Dragged)]
pub struct Height {
    agreed: f32,
}

/// Where the words are to be scrolled to, in the window's own pixels, and how they glide there. Bevy's field knows
/// only where they are shown, so that a click finds the letter that is seen.
#[derive(Resource, Default)]
pub struct Read {
    to: f32,
    shown: f32,
    glide: Glide,
    /// What the wheel or a press on the scrollbar adds in this frame.
    further: f32,
    /// The next edit that scrolls them does so at once.
    at_once: bool,
}

impl Read {
    /// Has the words come to where they are read.
    pub fn finish(&mut self) {
        self.glide = Glide::default();
    }

    /// Whether they [still move](crate::moving::still_moves) by now.
    pub fn moves(&self, now: Duration) -> Option<(Duration, Duration)> {
        self.glide.moves(now)
    }
}

/// All of it, which is seen only on the owner's own page.
#[derive(Component)]
pub struct YourPage;

pub fn add(app: &mut App) {
    app.init_resource::<Read>();
    app.add_observer(wheel);
    // The edits of the frame are in the fields by then, and the rest of the window is laid out.
    let taken = written.after(crate::typed).before(UiSystems::PostLayout);
    // This one lays out words that are no part of a page. The window has none of those, but both
    // use the typefaces.
    app.add_systems(PostUpdate, taken.before(update_text2d_layout));
    // Bevy brings the caret of a field that has just got the keyboard into view only as it lays out the words.
    let scrolled = (glide, follow).chain().after(UiSystems::PostLayout);
    let scrolled = scrolled.after(keys::count_the_rows);
    app.add_systems(PostUpdate, scrolled.after(scrolling::show_the_scrollbar));
}

pub fn fields(parent: &mut Parent) {
    let whole = at(0.0, 0.0, 0.0, 0.0);
    parent
        .spawn((whole, YourPage, Visibility::Hidden, Pickable::IGNORE))
        .with_children(|page| {
            let (x, y, width, _) = NAME;
            let name = at(x + INSET, y + 16.0, width - 2.0 * INSET, NAMED.line);
            page.spawn((name, field("your name", Writes::Name)))
                .observe(on_to_the_words);
            let (x, y, width, _) = WORDS;
            let words = at(x + INSET, y + 28.0, width - 92.0, LINES * TYPED.line);
            page.spawn((words.clone(), field("your introduction", Writes::Words)));
            let shows = Node {
                flex_direction: FlexDirection::Column,
                overflow: Overflow::scroll_y(),
                ..words
            };
            let height = (shows, Height { agreed: 0.0 }, Pickable::IGNORE);
            let mut column = page.spawn(height);
            let inside = (scrolling::whole(), Pickable::IGNORE);
            let column = column.with_child(inside).id();
            let bar = (x + width - 40.0, y + 32.0, 12.0, LINES * TYPED.line - 8.0);
            let name = Control("your introduction scrollbar");
            scrolling::bar(page, column, bar, 64.0, scrolling::BAR_ON_PAPER, name);
        });
}

fn field(name: &'static str, writes: Writes) -> impl Bundle {
    let words = writes == Writes::Words;
    // A space at the end of a full line, or a long word, does not move the lines sideways.
    let breaks = if words {
        LineBreak::WordOrCharacter
    } else {
        LineBreak::NoWrap
    };
    (
        writes,
        Control(name),
        TextInput,
        // With this a press on the field gives it the keyboard. A press elsewhere takes it away.
        TabIndex(0),
        EditableText {
            max_characters: Some(if words { FITS_THE_WORDS } else { FITS_THE_NAME }),
            allow_newlines: words,
            // As thin as the board draws it.
            cursor_width: 0.1,
            // The box gives it its height.
            visible_lines: None,
            // The window sleeps between events, so a caret that blinks would stop anywhere.
            cursor_blink_period: Duration::MAX,
            ..default()
        },
        TextCursorStyle {
            color: CARET,
            selection_color: art::SELECTED_ON_PAPER,
            ..default()
        },
        if words { TYPED.font() } else { NAMED.font() },
        TextLayout::linebreak(breaks),
    )
}

/// Enter and Tab go from the name on to the words, where Enter makes a new line.
fn on_to_the_words(
    pressed: On<FocusedInput<KeyboardInput>>,
    fields: Query<(Entity, &Writes)>,
    mut focus: ResMut<InputFocus>,
) {
    let input = &pressed.input;
    let on = matches!(input.logical_key, Key::Enter | Key::Tab);
    if !on || !input.state.is_pressed() || input.repeat {
        return;
    }
    if let Some((words, _)) = fields.iter().find(|(_, it)| **it == Writes::Words) {
        focus.set(words, FocusCause::Navigated);
    }
}

/// Whether the owner's page is open to be written on.
fn is_written_on(hall: &InTheHall) -> bool {
    hall.page == Page::Yours && *hall.door() == Door::Open
}

/// Shows the fields on the owner's page alone, and puts in them what was kept last time.
pub fn put_the_fields(
    mut table: ResMut<Table>,
    mut fields: Query<(Entity, &Writes, &mut EditableText)>,
    mut page: Single<&mut Visibility, With<YourPage>>,
    mut focus: ResMut<InputFocus>,
    mut read: ResMut<Read>,
) {
    if !table.is_changed() {
        return;
    }
    let is_the_hall = table.hall().is_some();
    let hall = table.bypass_change_detection().hall_mut();
    let writes = hall.filter(|hall| is_written_on(hall));
    let wanted = match writes {
        Some(_) => Visibility::Inherited,
        None => Visibility::Hidden,
    };
    // Once the owner has left the hall, `going` hides it with that.
    if is_the_hall && **page != wanted {
        **page = wanted;
    }
    let Some(hall) = writes else {
        // The keyboard goes from them with the page.
        if focus.get().is_some_and(|it| fields.contains(it)) {
            focus.clear();
        }
        return;
    };
    if !std::mem::take(&mut hall.draft_set) {
        return;
    }
    let draft = hall.draft();
    read.at_once = true;
    for (_, writes, mut text) in &mut fields {
        let kept = match writes {
            Writes::Name => &draft.name,
            Writes::Words => &draft.words,
        };
        text.editor_mut().set_text(kept);
        // It is written on at its end, and read from its beginning.
        text.queue_edit(TextEdit::TextEnd(false));
        text.queue_edit(TextEdit::ScrollTo(Vec2::ZERO));
    }
}

/// While there is no name yet, the line for it has the keyboard, unless the introduction has. A
/// press beside the two takes it away, and changes nothing else that the window could notice.
pub fn ask_for_a_name(
    table: Res<Table>,
    fields: Query<(Entity, &Writes)>,
    mut focus: ResMut<InputFocus>,
) {
    let hall = table.hall().filter(|hall| is_written_on(hall));
    if hall.is_none_or(|hall| !hall.draft().name.trim().is_empty()) {
        return;
    }
    // At the start Bevy gives it to the window itself, so it can be somewhere and in neither field.
    if focus.get().is_some_and(|it| fields.contains(it)) {
        return;
    }
    if let Some((name, _)) = fields.iter().find(|(_, it)| **it == Writes::Name) {
        focus.set(name, FocusCause::Navigated);
    }
}

/// Takes what the owner has written.
fn written(
    mut fields: Query<(&Writes, &mut EditableText, &mut TextFont)>,
    mut table: ResMut<Table>,
    mut fonts: ResMut<FontCx>,
    mut layouts: ResMut<LayoutCx>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let Some(hall) = table.bypass_change_detection().hall_mut() else {
        return;
    };
    if *hall.door() != Door::Open || !fields.iter_mut().any(|(_, text, _)| text.is_changed()) {
        return;
    }
    let mut draft = hall.draft().clone();
    for (writes, mut text, mut font) in &mut fields {
        if text.is_composing() {
            continue;
        }
        let value = text.value().to_string();
        let (written, clean_of): (_, fn(&str) -> String) = match writes {
            Writes::Name => (&mut draft.name, on_one_line),
            Writes::Words => (&mut draft.words, in_lines),
        };
        let clean = clean_of(&value);
        if clean != value {
            // The caret stays behind the same letter.
            let caret = text.editor().raw_selection().focus().index();
            let caret = clean_of(&value[..caret]).len();
            let editor = text.editor_mut();
            editor.set_text(&clean);
            let mut driver = editor.driver(&mut fonts, &mut layouts.0);
            driver.move_to_byte(caret);
            redraw.write(RequestRedraw);
        }
        if *writes == Writes::Name {
            // The caret stands behind it, and the field keeps as much room again in sight.
            let room = NAME.2 - 2.0 * INSET - 30.0;
            let size = FontSize::Px(NAMED.fitted_to(room, &clean).size);
            if font.font_size != size {
                font.font_size = size;
                redraw.write(RequestRedraw);
            }
        }
        *written = clean;
    }
    if draft != *hall.draft() {
        hall.write(draft);
        table.set_changed();
        redraw.write(RequestRedraw);
    }
}

/// Without the signs that show nothing. Pasted text brings them, and nobody could find them to take
/// them out. Every other space becomes a plain one, and every other end of a line that of Enter.
fn in_lines(words: &str) -> String {
    let words = words.replace("\r\n", "\n");
    let seen = words.chars().filter(|sign| !shows_nothing(*sign));
    let plain = seen.map(|sign| match sign {
        '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}' => '\n',
        sign if sign.is_whitespace() => ' ',
        sign => sign,
    });
    plain.collect()
}

/// The control characters, and what Unicode calls Default_Ignorable_Code_Point: hyphens and spaces
/// that show only at the end of a line, signs that turn or join the letters beside them, and marks
/// of other scripts and programs.
#[rustfmt::skip]
fn shows_nothing(sign: char) -> bool {
    matches!(
        sign,
        '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}'..='\u{1160}' | '\u{17b4}'..='\u{17b5}'
        | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}'
        | '\u{fff0}'..='\u{fff8}' | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}'
        | '\u{e0000}'..='\u{e0fff}'
    ) || (sign.is_control() && !sign.is_whitespace())
}

fn on_one_line(name: &str) -> String {
    in_lines(name).replace('\n', " ")
}

/// Scrolls the words by the wheel, a line at each notch. What counts in pixels, as a touchpad does, follows the hand.
fn wheel(
    turned: On<PointerScroll>,
    mut fields: Query<(&Writes, &mut EditableText, &ComputedNode)>,
    mut read: ResMut<Read>,
) {
    let Ok((Writes::Words, mut text, node)) = fields.get_mut(turned.entity) else {
        return;
    };
    // The field counts in the window's own pixels.
    let down = |by: f32| -turned.y * by / node.inverse_scale_factor();
    match turned.unit {
        MouseScrollUnit::Line => read.further += down(TYPED.line),
        MouseScrollUnit::Pixel => {
            read.at_once = true;
            text.queue_edit(TextEdit::ScrollBy(Vec2::new(0.0, down(1.0))));
        }
    }
}

type WordsAlone = (With<Writes>, Without<Height>);

/// The scrollbar has moved the column, and the words go there too. They follow the hand that drags it, with the edits
/// of this frame, and glide on by a page.
pub fn moved_by_the_bar(
    mut column: Single<(&mut ScrollPosition, &mut Height, &mut Dragged)>,
    mut fields: Query<(&Writes, &mut EditableText, &ComputedNode), WordsAlone>,
    mut read: ResMut<Read>,
) {
    let (place, height, dragged) = &mut *column;
    let glides = !std::mem::take(&mut dragged.0);
    if place.y == height.agreed {
        return;
    }
    let by = place.y - height.agreed;
    if glides {
        // It goes there with the words.
        place.y = height.agreed;
    }
    height.agreed = place.y;
    for (writes, mut text, node) in &mut fields {
        if *writes != Writes::Words {
            continue;
        }
        let scale = node.inverse_scale_factor();
        if glides {
            read.further += by / scale;
            continue;
        }
        read.at_once = true;
        // Bevy's edit that scrolls to a point leaves one alone that is in view already.
        let down = place.y / scale - text.viewport.offset.y;
        text.queue_edit(TextEdit::ScrollBy(Vec2::new(0.0, down)));
    }
}

/// Shows the words where they are by now on their way. The edits of this frame are in by then, and where one has
/// scrolled them, as the caret does that goes out of sight, they glide there from where they were.
fn glide(
    mut fields: Query<(&Writes, &mut EditableText), WordsAlone>,
    (mut read, clock): (ResMut<Read>, Res<Clock>),
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let words = fields.iter_mut().find(|(it, _)| **it == Writes::Words);
    let Some((_, mut text)) = words else {
        return;
    };
    let Some(layout) = text.editor().try_layout() else {
        return;
    };
    let most = (layout.height() - text.viewport.size.y).max(0.0);
    let (now, scrolled) = (clock.now(), text.viewport.offset.y);
    let at_once = std::mem::take(&mut read.at_once);
    if at_once {
        (read.to, read.glide) = (scrolled, Glide::default());
    } else if scrolled != read.shown {
        let lacks = scrolled - read.shown;
        (read.to, read.glide) = (scrolled, Glide::from(lacks, now));
    }
    let to = (read.to + std::mem::take(&mut read.further)).clamp(0.0, most);
    let by = to - read.to;
    if by != 0.0 {
        read.to = to;
        read.glide.goes_on_by(by, now);
    }
    read.shown = (to - read.glide.lacks(now)).clamp(0.0, most);
    if read.shown != scrolled {
        text.bypass_change_detection().viewport.offset.y = read.shown;
    }
    if read.moves(now).is_some() {
        redraw.write(RequestRedraw);
    }
}

/// The column is as high as the words, and scrolled as far as they are.
fn follow(
    column: Single<(&mut ScrollPosition, &mut Height, &Children)>,
    mut inside: Query<&mut Node>,
    fields: Query<(&Writes, &EditableText, &ComputedNode), WordsAlone>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let (mut place, mut agreed, children) = column.into_inner();
    let words = fields.iter().find(|(writes, ..)| **writes == Writes::Words);
    let Some((_, text, node)) = words else {
        return;
    };
    let scale = node.inverse_scale_factor();
    let Some(layout) = text.editor().try_layout() else {
        redraw.write(RequestRedraw);
        return;
    };
    let height = px((layout.height() * scale).round());
    for child in children {
        if let Ok(mut inside) = inside.get_mut(*child)
            && inside.height != height
        {
            inside.height = height;
            redraw.write(RequestRedraw);
        }
    }
    let scrolled = text.viewport.offset.y * scale;
    if (scrolled - agreed.agreed).abs() > 0.5 {
        agreed.agreed = scrolled;
        place.y = scrolled;
        redraw.write(RequestRedraw);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_that_show_nothing_are_left_out() {
        let pasted = "Tall.\r\nGrey\tjumper.\rInk\u{7} on one cuff.\n";
        let clean = "Tall.\nGrey jumper.\nInk on one cuff.\n";
        assert_eq!(in_lines(pasted), clean);
        assert_eq!(on_one_line("Robin\n"), "Robin ");
        assert_eq!(in_lines(clean), clean);
        // A web page or another program can bring these along, and nobody would see them.
        for unseen in [
            '\u{ad}',
            '\u{200b}',
            '\u{200d}',
            '\u{200e}',
            '\u{202e}',
            '\u{2060}',
            '\u{2069}',
            '\u{fe0f}',
            '\u{feff}',
            '\u{e0001}',
        ] {
            assert_eq!(in_lines(&format!("Ro{unseen}bin")), "Robin", "{unseen:?}");
        }
        for wide in ['\u{2003}', '\u{202f}', '\u{3000}'] {
            assert_eq!(in_lines(&format!("Robin{wide}Vale")), "Robin Vale");
        }
        for ends in ['\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}'] {
            assert_eq!(in_lines(&format!("Tall.{ends}Grey.")), "Tall.\nGrey.");
        }
    }
}
