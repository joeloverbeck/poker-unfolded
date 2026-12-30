//! The keyboard at the table and on the sheet between hands: Space, the reply field, and which
//! field has the keyboard.
//!
//! One fresh, unmodified press of Space reads the waiting line, as a click on Next does. It
//! does so while no field has the keyboard, or the amount field does, which takes only digits. In a
//! field for words it is a letter. It reads nothing while something is being composed, nor under
//! Help or a pause. A press counts once. Holding the key, its repeats and a
//! key still held when the window gets the keyboard back read nothing until Space is let go.
//! Space reaches nothing else at the table: it never goes on with play, sends or places anything.
//!
//! What stands in the reply field is said by Enter there or by "Say", in the same way. Nothing else
//! says it or takes it out. The field grows upwards with its words, so that none is out of sight.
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
use bevy::text::{EditableText, EditableTextSystems, LineBreak, TextCursorStyle};
use bevy::ui::UiSystems;
use bevy::ui_widgets::TextInput;
use bevy::window::RequestRedraw;
use running_evening::LONGEST_LINE;

use crate::Amount;
use crate::arrivals::Keyed;
use crate::art::{self, GREY_LILAC, WHITE};
use crate::named::Control;
use crate::paint::{Parent, Type, at, set};
use crate::play::Table;
use crate::scrolling;
use crate::so_far;
use crate::talk::{Field, NotSaid, Talk};

/// The reply field, where it stands, and with how many rows.
#[derive(Component)]
pub struct Reply {
    place: Place,
    rows: usize,
}

/// Where the owner can say something.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// At the right of the strip of cards, over the buttons.
    Table,
    /// Under the talk between two hands.
    Sheet,
    /// In the hall, while they look back, and once nobody is there to hear it. What the field holds
    /// waits out of sight.
    Nowhere,
}

impl Place {
    fn at(table: &Table) -> Self {
        match table.at_the_sheet() {
            _ if !table.takes_words() => Place::Nowhere,
            true => Place::Sheet,
            false => Place::Table,
        }
    }

    /// Its left edge, top and width, and the type of what is typed there.
    fn looks(self) -> (f32, f32, f32, Type) {
        match self {
            Place::Sheet => (1872.0, 1247.0, 1078.0, TYPED),
            Place::Table | Place::Nowhere => {
                let (x, y, width, height) = so_far::FIELD;
                let typed = TYPED;
                let top = y + (height - typed.line) / 2.0;
                (x + 44.0, top, width - 88.0, typed)
            }
        }
    }

    /// Its box with so many rows, which has no size while it is nowhere. The lowest row stays where
    /// it is.
    fn node(self, shows: bool, rows: usize) -> Node {
        let (x, y, width, set) = self.looks();
        let above = (rows - 1) as f32 * set.line;
        Node {
            display: match shows && self != Place::Nowhere {
                true => Display::Flex,
                false => Display::None,
            },
            ..at(x, y - above, width, above + set.line)
        }
    }
}

/// How what the owner writes is set.
const TYPED: Type = set(32.0, 600, WHITE).line(Field::ROW);

/// What the reply field says while it is empty.
#[derive(Component)]
pub struct Placeholder;

/// Enter was pressed in the reply field, or "Say", and what it holds is not handled yet: this frame
/// still puts the last keys typed into it.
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
    // balloon. Space is also looked at before Bevy hands the frame's keys to the field that has
    // the keyboard. An Escape among them takes the keyboard from it, and a Space before that would
    // be typed there and also read a balloon.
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
    app.add_systems(PostUpdate, count_the_rows.after(UiSystems::PostLayout));
}

/// The reply field and the words it shows while it is empty. They outlive every redrawing of the
/// table, so that typing is never cut off.
pub fn reply_field(parent: &mut Parent) {
    let place = Place::Table;
    let (.., typed) = place.looks();
    parent.spawn((
        place.node(true, 1),
        Text::new("Say something to the table\u{2026}"),
        TextLayout::no_wrap(),
        quiet(typed).font(),
        Pickable::IGNORE,
        Placeholder,
    ));
    parent
        .spawn((
            place.node(true, 1),
            Reply { place, rows: 1 },
            Control("reply"),
            TextInput,
            // With this a press on the field gives it the keyboard. A press elsewhere takes it
            // away.
            TabIndex(0),
            EditableText {
                max_characters: Some(LONGEST_LINE),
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
            // A word that is wider than the field goes on in the next row.
            TextLayout::linebreak(LineBreak::WordOrCharacter),
        ))
        .observe(enter);
}

fn quiet(typed: Type) -> Type {
    Type {
        colour: GREY_LILAC,
        ..typed
    }
}

/// Puts the field where the owner now is, with all that it holds and as tall as that is.
pub fn put_the_field(
    table: Res<Table>,
    talk: Res<Talk>,
    field: Single<(Entity, &EditableText, &mut Node, &mut Reply), Without<Placeholder>>,
    placeholder: Single<(Entity, &mut Node), With<Placeholder>>,
    mut commands: Commands,
) {
    let place = Place::at(&table);
    let (field, text, mut node, mut reply) = field.into_inner();
    let rows = talk.typed.rows;
    if reply.place == place && reply.rows == rows {
        return;
    }
    *reply = Reply { place, rows };
    *node = place.node(true, rows);
    let (.., typed) = place.looks();
    commands.entity(field).insert(typed.font());
    let (placeholder, mut node) = placeholder.into_inner();
    *node = place.node(text.value().to_string().is_empty(), 1);
    commands.entity(placeholder).insert(quiet(typed).font());
}

fn enter(pressed: On<FocusedInput<KeyboardInput>>, mut on_its_way: ResMut<ReplyOnItsWay>) {
    let input = &pressed.input;
    if input.logical_key == Key::Enter && input.state == ButtonState::Pressed && !input.repeat {
        on_its_way.0 = true;
    }
}

/// What the owner is writing.
#[derive(Default)]
pub struct Writing {
    words: String,
    /// The line that was on show when they began. One that comes later is not answered by it.
    began_at: u32,
}

/// Says what the reply field holds, once its edits are in: only as words at the table. It also
/// shows the field's placeholder while the field is empty.
fn send(
    mut on_its_way: ResMut<ReplyOnItsWay>,
    mut table: ResMut<Table>,
    mut talk: ResMut<Talk>,
    mut writing: Local<Writing>,
    reply: Single<(&mut EditableText, &Reply)>,
    mut placeholder: Single<&mut Node, With<Placeholder>>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let (mut field, reply) = reply.into_inner();
    if field.is_changed() {
        let words = field.value().to_string();
        if writing.words.is_empty() {
            writing.began_at = talk.seen().line;
        }
        // Why something was not said is no longer on show once it reads otherwise.
        if talk.not_said.as_ref().is_some_and(|it| it.words != words) {
            talk.not_said = None;
            redraw.write(RequestRedraw);
        }
        writing.words = words;
    }
    if on_its_way.0 {
        on_its_way.0 = false;
        redraw.write(RequestRedraw);
        let words = writing.words.trim();
        let sends = !table.frozen() && reply.place != Place::Nowhere;
        if sends && !field.is_composing() && !words.is_empty() {
            match table.say(words, Some(writing.began_at)) {
                Ok(()) => {
                    field.editor_mut().set_text("");
                    writing.words.clear();
                }
                Err(why) => {
                    // The later of the two is on show.
                    table.refusal = None;
                    talk.not_said = Some(NotSaid {
                        words: writing.words.clone(),
                        why: poker_words::not_said(why),
                        then: table.latest(),
                    });
                }
            }
        }
    }
    let has_words = !writing.words.trim().is_empty();
    if talk.typed.has_words != has_words {
        talk.typed.has_words = has_words;
        redraw.write(RequestRedraw);
    }
    let display = reply.place.node(writing.words.is_empty(), 1).display;
    if placeholder.display != display {
        placeholder.display = display;
        redraw.write(RequestRedraw);
    }
}

/// Counts the rows that the words in the field take, once they are laid out. Where that changes, the
/// next frame makes the field as tall.
fn count_the_rows(
    field: Single<&EditableText, With<Reply>>,
    mut talk: ResMut<Talk>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let Some(layout) = field.editor().try_layout() else {
        return;
    };
    let rows = layout.len().max(1);
    if talk.typed.rows != rows {
        talk.typed.rows = rows;
        redraw.write(RequestRedraw);
    }
}

/// Reads the waiting line on a fresh press of Space. A press counts for the
/// balloon that was on show when it came, as one on Next does. A slow frame can hold two presses,
/// and the second then reads nothing.
fn space(
    mut keys: MessageReader<Keyed>,
    mut key: Local<SpaceKey>,
    mut table: ResMut<Table>,
    talk: Res<Talk>,
    focus: Res<InputFocus>,
    fields: Query<&EditableText>,
    for_words: Query<(), (With<EditableText>, Without<Amount>)>,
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
        let is_a_letter = focus.get().is_some_and(|it| for_words.contains(it));
        let composing = fields.iter().any(EditableText::is_composing);
        let in_reach = !table.frozen() && !is_a_letter && !composing;
        let waits = in_reach && table.unread().is_some();
        if fresh && !made_up && !composed && !modified && waits {
            table.read(talk.seen());
        }
    }
}

/// Help, a pause, a look back, the question before the end, the end itself, or an amount field that
/// is put away take the keyboard from any field. The way to the sheet is a press elsewhere, which
/// does so too.
pub fn keep_focus(
    table: Res<Table>,
    amount: Single<Entity, With<Amount>>,
    mut focus: ResMut<InputFocus>,
) {
    // In the hall `writing` sees to it.
    if !table.is_changed() || focus.get().is_none() || table.hall().is_some() {
        return;
    }
    let on_amount = focus.get() == Some(*amount);
    if table.frozen() || table.has_ended() || (on_amount && table.wager().is_none()) {
        focus.clear();
    }
}
