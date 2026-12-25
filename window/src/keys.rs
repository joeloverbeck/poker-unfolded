//! The keyboard at the table: Space, the reply field, and which field has the keyboard.
//!
//! One fresh, unmodified press of Space reads the waiting sentence, as a click on Next does. It
//! does so only while the table itself has the keyboard: not while a field is being typed in or
//! composed, nor under Help or a pause. A press counts once. Holding the key, its repeats and a
//! key still held when the window gets the keyboard back read nothing until Space is let go.
//! Space reaches nothing else at the table: it never goes on with play, sends or places anything.
//!
//! What Space is doing is read from [`Keyed`]. It has the press that winit makes up for a key that
//! is already down when the window gets the keyboard back, which Bevy leaves out. Without it a
//! held key's first repeat would look like a fresh press.

use std::time::Duration;

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::input_focus::{FocusedInput, InputFocus, InputFocusSystems};
use bevy::picking::PickingSystems;
use bevy::prelude::*;
use bevy::text::{EditableText, EditableTextSystems, TextCursorStyle};
use bevy::ui_widgets::TextInput;
use bevy::window::RequestRedraw;

use crate::Amount;
use crate::arrivals::Keyed;
use crate::art::{self, GREY_LILAC, WHITE};
use crate::paint::{Parent, at, set};
use crate::play::Table;
use crate::report::Control;
use crate::scrolling;
use crate::talk::Talk;

/// Where the reply is typed, in the still's field.
const REPLY: (f32, f32, f32, f32) = (1442.0, 1651.0, 540.0, 34.0);

/// The reply field.
#[derive(Component)]
struct Reply;

/// What the reply field says while it is empty.
#[derive(Component)]
struct Placeholder;

/// Enter was pressed in the reply field, and what it holds is not handled yet: this frame still
/// puts the last keys typed into it.
#[derive(Resource, Default)]
pub struct ReplyOnItsWay(pub bool);

/// What Space is doing.
#[derive(Default)]
struct SpaceKey {
    down: bool,
    /// A dead key began a character that is not finished yet.
    composing: bool,
}

pub fn add(app: &mut App) {
    app.init_resource::<ReplyOnItsWay>();
    // Space or Enter can come with the click before it, and counts for what was there before that
    // click. So both are looked at before the click moves the keyboard or brings up another
    // sentence. Space is also looked at before Bevy hands the frame's keys to the field that has
    // the keyboard. An Escape among them takes the keyboard from it, and a Space before that would
    // be typed there and also read a sentence.
    let space = space.before(InputFocusSystems::Dispatch);
    app.add_systems(PreUpdate, space.before(crate::pressed));
    app.configure_sets(
        PreUpdate,
        InputFocusSystems::Dispatch.before(PickingSystems::Hover),
    );
    // Edits are applied after the layout, so what this changes is laid out on the next frame. It
    // comes after the columns that scroll, which are laid out by then too, and before the amount.
    let send = send
        .after(EditableTextSystems)
        .after(scrolling::show_the_scrollbar);
    app.add_systems(PostUpdate, send.before(crate::typed));
}

/// The reply field and the words it shows while it is empty. They outlive every redrawing of the
/// table, so that typing is never cut off.
pub fn reply_field(parent: &mut Parent) {
    let (x, y, width, height) = REPLY;
    let placeholder = set(25.0, 600, GREY_LILAC).line(height);
    parent.spawn((
        at(x, y, width, height),
        Text::new("Say something to the table\u{2026}"),
        TextLayout::no_wrap(),
        placeholder.font(),
        Pickable::IGNORE,
        Placeholder,
    ));
    let typed = set(25.0, 600, WHITE).line(height);
    parent
        .spawn((
            at(x, y, width, height),
            Reply,
            Control("reply"),
            TextInput,
            // With this a press on the field gives it the keyboard. A press elsewhere takes it
            // away.
            TabIndex(0),
            EditableText {
                max_characters: Some(140),
                // The window sleeps between events, so a caret that blinks would stop anywhere.
                cursor_blink_period: Duration::MAX,
                ..default()
            },
            TextCursorStyle {
                color: WHITE,
                selection_color: art::FOLDED,
                ..default()
            },
            typed.font(),
        ))
        .observe(enter);
}

fn enter(pressed: On<FocusedInput<KeyboardInput>>, mut on_its_way: ResMut<ReplyOnItsWay>) {
    let input = &pressed.input;
    if input.logical_key == Key::Enter && input.state == ButtonState::Pressed && !input.repeat {
        on_its_way.0 = true;
    }
}

/// Sends what the reply field holds, once its edits are in: only as text in Table Talk. Talk that
/// came in the same frame has waited for it and is heard in the next, whether or not there was
/// anything to send. It also shows the field's placeholder while the field is empty.
fn send(
    mut on_its_way: ResMut<ReplyOnItsWay>,
    table: Res<Table>,
    mut talk: ResMut<Talk>,
    mut reply: Single<&mut EditableText, With<Reply>>,
    mut placeholder: Single<&mut Node, (With<Placeholder>, Without<Reply>)>,
    mut field: Single<&mut Node, (With<Reply>, Without<Placeholder>)>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    // While the owner looks back or is at the sheet, the field and what it holds wait out of sight.
    let away = table.looking_back().is_some() || table.at_the_sheet();
    if on_its_way.0 {
        on_its_way.0 = false;
        redraw.write(RequestRedraw);
        let typed = reply.value().to_string();
        let words = typed.trim();
        if !table.frozen() && !reply.is_composing() && !words.is_empty() {
            talk.reply(words);
            reply.editor_mut().set_text("");
        }
    }
    let shown = if away { Display::None } else { Display::Flex };
    if field.display != shown {
        field.display = shown;
        redraw.write(RequestRedraw);
    }
    if reply.is_changed() || table.is_changed() {
        let empty = reply.value().to_string().is_empty();
        let display = if empty && !away {
            Display::Flex
        } else {
            Display::None
        };
        if placeholder.display != display {
            placeholder.display = display;
            redraw.write(RequestRedraw);
        }
    }
}

/// Reads the waiting sentence on a fresh press of Space at the table. A press counts for the
/// sentence that was on show when it came, as one on Next does. A slow frame can hold two presses,
/// and the second then reads nothing.
fn space(
    mut keys: MessageReader<Keyed>,
    mut key: Local<SpaceKey>,
    table: Res<Table>,
    mut talk: ResMut<Talk>,
    focus: Res<InputFocus>,
    fields: Query<&EditableText>,
) {
    for Keyed {
        input,
        modified,
        made_up,
    } in keys.read()
    {
        let pressed = input.state.is_pressed();
        if input.logical_key != Key::Space {
            if pressed {
                key.composing = matches!(input.logical_key, Key::Dead(_))
                    || (key.composing && input.text.is_none());
            }
            continue;
        }
        let fresh = pressed && !key.down && !input.repeat;
        key.down = pressed;
        let composed = key.composing || input.text.as_deref() != Some(" ");
        if pressed {
            key.composing = false;
        }
        let field = focus.get().is_some_and(|it| fields.contains(it));
        let composing = fields.iter().any(EditableText::is_composing);
        let at_the_table = !table.frozen() && !field && !composing;
        if fresh && !made_up && !composed && !modified && at_the_table && talk.waits() {
            let seen = talk.seen();
            talk.read(seen);
        }
    }
}

/// Help, a pause, a look back, the question before the end, or an amount field that is put away
/// take the keyboard from any field. The way to the sheet is a press elsewhere, which does so too.
pub fn keep_focus(
    table: Res<Table>,
    amount: Single<Entity, With<Amount>>,
    mut focus: ResMut<InputFocus>,
) {
    if !table.is_changed() || focus.get().is_none() {
        return;
    }
    let on_amount = focus.get() == Some(*amount);
    if table.frozen() || (on_amount && table.wager().is_none()) {
        focus.clear();
    }
}
