//! The two fields of the owner's page in the hall: a line for their name, and their own words about
//! themselves. Both outlive every redrawing, so nothing that arrives cuts off the typing or moves
//! what is being read.
//!
//! The words scroll within their field, by the keys, the wheel and a scrollbar beside them. Bevy's
//! text field scrolls by itself only as far as its caret goes, and has no scrollbar. So an unseen
//! column lies over the field, as high as its words, and the scrollbar takes hold of that.
//! Whichever of the two is moved, the other follows.
//!
//! More fits into a field than an introduction may have. So a longer text that is pasted is not
//! lost, its length shows, and the owner shortens it themselves.

use std::time::Duration;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseScrollUnit;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::input_focus::{FocusCause, FocusedInput, InputFocus};
use bevy::picking::events::PointerScroll;
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle, TextEdit};
use bevy::ui::UiSystems;
use bevy::ui_widgets::TextInput;
use bevy::window::RequestRedraw;

use crate::art::{self, CORAL, LILAC, NAVY, WHITE};
use crate::paint::{Parent, Type, at, set};
use crate::play::Table;
use crate::report::Control;
use crate::scrolling;
use crate::tonight::{Door, Page};

/// The boxes of the two fields.
pub const NAME: (f32, f32, f32, f32) = (776.0, 396.0, 1086.0, 80.0);
pub const WORDS: (f32, f32, f32, f32) = (776.0, 548.0, 1086.0, 856.0);

/// How the owner's words are set, in lines as high as the board's.
const TYPED: Type = set(48.0, 600, WHITE).line(68.0);

/// How many lines of the introduction show at a time.
const LINES: f32 = 12.0;

/// The most that the fields take in, whatever an introduction may have.
const FITS: [usize; 2] = [200, 6000];

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Writes {
    Name,
    Words,
}

/// The column that the scrollbar takes hold of, and where the two last agreed that the words are
/// scrolled to.
#[derive(Component)]
pub struct Height {
    agreed: f32,
}

/// All of it, which is seen only on the owner's own page.
#[derive(Component)]
pub struct YourPage;

pub fn add(app: &mut App) {
    app.add_observer(wheel);
    // The edits of the frame are in the fields by then, and the rest of the window is laid out.
    let taken = (written, follow).chain().after(crate::typed);
    app.add_systems(PostUpdate, taken.before(UiSystems::PostLayout));
}

pub fn fields(parent: &mut Parent) {
    let whole = at(0.0, 0.0, 0.0, 0.0);
    parent
        .spawn((whole, YourPage, Visibility::Hidden, Pickable::IGNORE))
        .with_children(|page| {
            let (x, y, width, _) = NAME;
            let name = at(x + 24.0, y + 6.0, width - 48.0, TYPED.line);
            page.spawn((name, field("your name", Writes::Name)))
                .observe(on_to_the_words);
            let (x, y, width, _) = WORDS;
            let words = at(x + 24.0, y + 20.0, width - 84.0, LINES * TYPED.line);
            page.spawn((words.clone(), field("your introduction", Writes::Words)));
            let shows = Node {
                flex_direction: FlexDirection::Column,
                overflow: Overflow::scroll_y(),
                ..words
            };
            let height = (shows, Height { agreed: 0.0 }, Pickable::IGNORE);
            let inside = Node {
                flex_shrink: 0.0,
                ..default()
            };
            let mut column = page.spawn(height);
            let column = column.with_child((inside, Pickable::IGNORE)).id();
            let bar = (x + width - 32.0, y + 24.0, 12.0, LINES * TYPED.line - 8.0);
            let colours = [art::over(NAVY, WHITE, 0.12), LILAC];
            let name = Control("your introduction scrollbar");
            scrolling::bar(page, column, bar, 64.0, colours, name);
        });
}

fn field(name: &'static str, writes: Writes) -> impl Bundle {
    let words = writes == Writes::Words;
    (
        writes,
        Control(name),
        TextInput,
        // With this a press on the field gives it the keyboard. A press elsewhere takes it away.
        TabIndex(0),
        EditableText {
            max_characters: Some(FITS[usize::from(words)]),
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
            color: CORAL,
            selection_color: art::FOLDED,
            ..default()
        },
        TYPED.font(),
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

/// Shows the fields on the owner's page alone, and puts in them what was kept last time. Without a
/// name yet, the line for it has the keyboard at once.
pub fn put_the_fields(
    mut table: ResMut<Table>,
    mut fields: Query<(Entity, &Writes, &mut EditableText)>,
    mut page: Single<&mut Visibility, With<YourPage>>,
    mut focus: ResMut<InputFocus>,
) {
    if !table.is_changed() {
        return;
    }
    let hall = table.bypass_change_detection().hall_mut();
    let writes = hall.filter(|hall| hall.page == Page::Yours && *hall.door() == Door::Open);
    let wanted = match writes {
        Some(_) => Visibility::Inherited,
        None => Visibility::Hidden,
    };
    if **page != wanted {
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
    for (field, writes, mut text) in &mut fields {
        let kept = match writes {
            Writes::Name => &draft.name,
            Writes::Words => &draft.words,
        };
        text.editor_mut().set_text(kept);
        // It is written on at its end, and read from its beginning.
        text.queue_edit(TextEdit::TextEnd(false));
        text.queue_edit(TextEdit::ScrollTo(Vec2::ZERO));
        if *writes == Writes::Name && draft.name.is_empty() {
            focus.set(field, FocusCause::Navigated);
        }
    }
}

/// Takes what the owner has written.
fn written(
    mut fields: Query<(&Writes, &mut EditableText)>,
    mut table: ResMut<Table>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let Some(hall) = table.bypass_change_detection().hall_mut() else {
        return;
    };
    if *hall.door() != Door::Open || !fields.iter_mut().any(|(_, text)| text.is_changed()) {
        return;
    }
    let mut draft = hall.draft().clone();
    for (writes, mut text) in &mut fields {
        if text.is_composing() {
            continue;
        }
        let value = text.value().to_string();
        let (written, clean) = match writes {
            Writes::Name => (&mut draft.name, on_one_line(&value)),
            Writes::Words => (&mut draft.words, in_lines(&value)),
        };
        if clean != value {
            text.editor_mut().set_text(&clean);
            text.queue_edit(TextEdit::TextEnd(false));
            redraw.write(RequestRedraw);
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
/// them out.
fn in_lines(words: &str) -> String {
    let words = words.replace("\r\n", "\n").replace('\r', "\n");
    let words = words.replace('\t', " ");
    words.replace(|sign: char| sign.is_control() && sign != '\n', "")
}

fn on_one_line(name: &str) -> String {
    in_lines(name).replace('\n', " ")
}

/// Scrolls the words by the wheel, a line at each notch.
fn wheel(
    turned: On<PointerScroll>,
    mut fields: Query<(&Writes, &mut EditableText, &ComputedNode)>,
) {
    let Ok((Writes::Words, mut text, node)) = fields.get_mut(turned.entity) else {
        return;
    };
    let by = match turned.unit {
        MouseScrollUnit::Line => TYPED.line,
        MouseScrollUnit::Pixel => 1.0,
    };
    // The field counts in the window's own pixels.
    let down = -turned.y * by / node.inverse_scale_factor();
    text.queue_edit(TextEdit::ScrollBy(Vec2::new(0.0, down)));
}

type WordsAlone = (With<Writes>, Without<Height>);

/// The scrollbar has moved the column, and the words go there too. The field does so with the edits
/// of this frame.
pub fn moved_by_the_bar(
    mut column: Single<(&ScrollPosition, &mut Height)>,
    mut fields: Query<(&Writes, &mut EditableText, &ComputedNode), WordsAlone>,
) {
    let (place, height) = &mut *column;
    if place.y == height.agreed {
        return;
    }
    height.agreed = place.y;
    for (writes, mut text, node) in &mut fields {
        if *writes == Writes::Words {
            // Bevy's edit that scrolls to a point leaves one alone that is in view already.
            let down = place.y / node.inverse_scale_factor() - text.viewport.offset.y;
            text.queue_edit(TextEdit::ScrollBy(Vec2::new(0.0, down)));
        }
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
    }
}
