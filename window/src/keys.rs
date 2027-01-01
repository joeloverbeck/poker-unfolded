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
//! Enter and "Say" say the words alone. An action takes them along. The field grows upwards
//! with its words, so that none is out of sight.
//!
//! What Space is doing is read from [`Keyed`]. It has the press that winit makes up for a key that
//! is already down when the window gets the keyboard back, which Bevy leaves out. Without it a
//! held key's first repeat would look like a fresh press.

use std::time::Duration;

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::input_focus::{FocusCause, FocusedInput, InputFocus, InputFocusSystems};
use bevy::picking::PickingSystems;
use bevy::prelude::*;
use bevy::text::{EditableText, EditableTextSystems, FontCx, LayoutCx, LineBreak, TextCursorStyle};
use bevy::ui::UiSystems;
use bevy::ui_widgets::TextInput;
use bevy::window::RequestRedraw;
use poker_unfolded::Moment;
use running_evening::{Draft, LONGEST_LINE};

use crate::Amount;
use crate::arrivals::Keyed;
use crate::art::{self, LILAC, NAVY, WHITE};
use crate::growing::{self, Opening};
use crate::named::Control;
use crate::paint::{Parent, Type, at, set};
use crate::play::{ActionButton, Table};
use crate::scrolling;
use crate::so_far;
use crate::talk::{NotSaid, ReplyField, Talk};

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

    /// The left edge, top and width of a row there.
    fn row(self) -> (f32, f32, f32) {
        let (x, y, width, height) = match self {
            Place::Sheet => so_far::FIELD_ON_THE_SHEET,
            Place::Table | Place::Nowhere => so_far::FIELD,
        };
        (x + 44.0, y + (height - TYPED.line) / 2.0, width - 88.0)
    }

    /// The box of what is typed there. The lowest row stays where it is.
    fn node(self, field: ReplyField) -> Node {
        let ((x, y, width), grown) = (self.row(), field.grown());
        at(x, y - grown, width, TYPED.line + grown)
    }

    /// What is typed, within the [`Opening`] that stands there.
    fn words(self, field: ReplyField) -> Node {
        let (.., width) = self.row();
        at(0.0, 0.0, width, TYPED.line + field.grown())
    }

    /// Whether the words that an empty field shows stand there.
    fn invites(self, empty: bool) -> Display {
        match empty && self != Place::Nowhere {
            true => Display::Flex,
            false => Display::None,
        }
    }
}

/// The type of what the owner writes on a dark board. On light paper it is dark.
pub const TYPED: Type = set(32.0, 600, WHITE).line(ReplyField::ROW);

/// What the reply field says while it is empty.
#[derive(Component)]
pub struct Placeholder;

type IsPlaceholder = (With<Placeholder>, Without<Reply>);

type IsOpening = (With<Opening>, Without<Placeholder>, Without<Reply>);

/// What asked to say the words in the reply field and is not handled yet: this frame still puts the
/// last keys typed into it.
#[derive(Resource, Default, PartialEq)]
pub enum ReplyOnItsWay {
    #[default]
    No,
    WithEnter,
    WithSay,
}

/// What Space is doing.
#[derive(Default)]
struct SpaceKey {
    down: bool,
    /// A dead key began a character that is not finished yet.
    composing: bool,
}

pub fn add(app: &mut App) {
    app.init_resource::<ReplyOnItsWay>();
    app.init_resource::<Writing>();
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
    let empty = ReplyField::default();
    parent.spawn((
        place.node(empty),
        Text::new("Say something to the table\u{2026}"),
        TextLayout::no_wrap(),
        Type {
            colour: LILAC,
            ..TYPED
        }
        .font(),
        Pickable::IGNORE,
        Placeholder,
    ));
    let mut opening = parent.spawn((growing::opening(place.node(empty)), Pickable::IGNORE));
    opening.with_children(|opening| typed_words(opening, place, empty));
}

fn typed_words(opening: &mut Parent, place: Place, empty: ReplyField) {
    opening
        .spawn((
            place.words(empty),
            Reply {
                place,
                rows: empty.rows,
            },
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
            TYPED.font(),
            // A word that is wider than the field goes on in the next row.
            TextLayout::linebreak(LineBreak::WordOrCharacter),
        ))
        .observe(enter);
}

/// Puts the field where the owner now is, with all that it holds and as tall as that is. It comes
/// before the table is drawn, which has to know how many rows the words take there.
pub fn put_the_field(
    table: Res<Table>,
    mut talk: ResMut<Talk>,
    field: Single<
        (
            &mut EditableText,
            &ComputedNode,
            &mut Node,
            &mut Visibility,
            &mut Reply,
        ),
        Without<Placeholder>,
    >,
    inks: Single<(&mut TextColor, &mut TextCursorStyle), With<Reply>>,
    invitation: Single<(&mut Node, &mut Text, &mut TextFont), IsPlaceholder>,
    mut opening: Single<&mut Node, IsOpening>,
    (mut fonts, mut layouts): (ResMut<FontCx>, ResMut<LayoutCx>),
) {
    let place = Place::at(&table);
    let (mut invitation, mut prompt, mut font) = invitation.into_inner();
    if table.is_changed() && place == Place::Table {
        let ask = crate::talk::waiting_speaker(&table).map_or_else(
            || "Say something to the table…".to_owned(),
            |name| format!("Answer {name}"),
        );
        if prompt.0 != ask {
            font.font_size = FontSize::Px(TYPED.fitted_to(place.row().2, &ask).size);
            prompt.0 = ask;
        }
    }
    let (mut text, laid, mut node, mut visibility, mut reply) = field.into_inner();
    let (mut ink, mut caret) = inks.into_inner();
    let on_paper = place != Place::Nowhere && talk.typed.has_words;
    let (wanted, selected) = match on_paper {
        true => (NAVY, art::SELECTED_ON_PAPER),
        false => (WHITE, art::FOLDED),
    };
    if ink.0 != wanted {
        ink.0 = wanted;
        (caret.color, caret.selection_color) = (wanted, selected);
    }
    if reply.place != place {
        *invitation = Node {
            display: place.invites(text.value().to_string().is_empty()),
            ..place.node(ReplyField::default())
        };
        // Out of sight it keeps its width, and with that the rows of its words.
        *visibility = match place {
            Place::Nowhere => Visibility::Hidden,
            Place::Table | Place::Sheet => Visibility::Inherited,
        };
        if place == Place::Nowhere {
            reply.place = place;
            return;
        }
        let (.., width) = place.row();
        let editor = text.bypass_change_detection().editor_mut();
        editor.set_width(Some(width / laid.inverse_scale_factor()));
        let rows = editor.layout(&mut fonts, &mut layouts.0).len().max(1);
        if talk.typed.rows != rows {
            talk.typed.rows = rows;
        }
    }
    let rows = talk.typed.rows;
    if reply.place != place || reply.rows != rows {
        *reply = Reply { place, rows };
        *node = place.words(talk.typed);
        **opening = growing::opening(place.node(talk.typed)).0;
    }
}

fn enter(pressed: On<FocusedInput<KeyboardInput>>, mut on_its_way: ResMut<ReplyOnItsWay>) {
    let input = &pressed.input;
    if input.logical_key == Key::Enter && input.state == ButtonState::Pressed && !input.repeat {
        *on_its_way = ReplyOnItsWay::WithEnter;
    }
}

/// What the owner is writing.
#[derive(Resource, Default)]
pub struct Writing {
    words: String,
    /// The line that was on show when they began. One that comes later is not answered by it.
    began_at: Option<u32>,
}

impl Writing {
    fn draft(&self) -> Draft<'_> {
        Draft {
            words: self.words.trim(),
            began_at: self.began_at,
        }
    }

    /// Clicks follow the edits that were made before them (see `arrivals`). Place the action
    /// before the evening moves on, just as when the owner acts in silence.
    pub fn act(
        &mut self,
        decision: Moment,
        button: ActionButton,
        table: &mut Table,
        talk: &mut Talk,
        field: &mut EditableText,
    ) {
        if field.is_composing() {
            return;
        }
        match table.place(decision, button, self.draft()) {
            None => {}
            Some(Ok(())) => {
                field.editor_mut().set_text("");
                self.words.clear();
                talk.typed = ReplyField::default();
                talk.not_said = None;
            }
            Some(Err(why)) => self.refused(why, table, talk),
        }
    }

    fn refused(&self, why: String, table: &mut Table, talk: &mut Talk) {
        table.refusal = None;
        talk.not_said = Some(NotSaid {
            words: self.words.clone(),
            why,
            then: table.latest(),
        });
    }
}

/// Says what the reply field holds, once its edits are in, for Enter or "Say". It also
/// shows the field's placeholder while the field is empty, and notes whether there is anything to
/// say.
fn send(
    mut on_its_way: ResMut<ReplyOnItsWay>,
    mut table: ResMut<Table>,
    mut talk: ResMut<Talk>,
    mut writing: ResMut<Writing>,
    reply: Single<(&mut EditableText, &Reply)>,
    mut placeholder: Single<&mut Node, With<Placeholder>>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let (mut field, reply) = reply.into_inner();
    if field.is_changed() {
        let words = field.value().to_string();
        if writing.words.trim().is_empty() {
            let line = talk.seen().line;
            writing.began_at = (line != 0).then_some(line);
        }
        // Why something was not said is no longer on show once it reads otherwise.
        if talk.not_said.as_ref().is_some_and(|it| it.words != words) {
            talk.not_said = None;
            redraw.write(RequestRedraw);
        }
        writing.words = words;
    }
    if *on_its_way != ReplyOnItsWay::No {
        *on_its_way = ReplyOnItsWay::No;
        redraw.write(RequestRedraw);
        let draft = writing.draft();
        let sends = !table.frozen() && reply.place != Place::Nowhere;
        if sends && !field.is_composing() && !draft.words.is_empty() {
            match table.say(draft) {
                Ok(()) => {
                    field.editor_mut().set_text("");
                    writing.words.clear();
                    talk.not_said = None;
                }
                Err(why) => writing.refused(poker_words::not_said(why), &mut table, &mut talk),
            }
        }
    }
    let has_words = !writing.words.trim().is_empty();
    if talk.typed.has_words != has_words {
        talk.typed.has_words = has_words;
        redraw.write(RequestRedraw);
    }
    let display = reply.place.invites(writing.words.is_empty());
    if placeholder.display != display {
        placeholder.display = display;
        redraw.write(RequestRedraw);
    }
}

/// Counts the rows that the words in the field take, once they are laid out. Where that changes, the
/// next frame makes the field as tall.
pub fn count_the_rows(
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

/// Notes the waiting line on a fresh press of Space. A press counts for the
/// balloon that was on show when it came, as one on Next does. A slow frame can hold two presses,
/// and the second then reads nothing.
fn space(
    mut keys: MessageReader<Keyed>,
    mut key: Local<SpaceKey>,
    (table, talk): (Res<Table>, Res<Talk>),
    mut pressing: ResMut<crate::Pressing>,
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
            pressing.space = Some(talk.seen());
        }
    }
}

/// Help, a pause, a look back, the question before the end, the end itself, or an amount field that
/// is put away take the keyboard from any field. The way to the sheet is a press elsewhere, which
/// does so too. A press on "Say" gives it back to the reply field, where Enter leaves it.
pub fn keep_focus(
    table: Res<Table>,
    on_its_way: Res<ReplyOnItsWay>,
    reply: Single<Entity, With<Reply>>,
    amount: Single<Entity, With<Amount>>,
    mut focus: ResMut<InputFocus>,
) {
    if *on_its_way == ReplyOnItsWay::WithSay {
        focus.set(*reply, FocusCause::Pressed);
        return;
    }
    // In the hall `writing` sees to it.
    if !table.is_changed() || focus.get().is_none() || table.hall().is_some() {
        return;
    }
    let on_amount = focus.get() == Some(*amount);
    if table.frozen() || table.has_ended() || (on_amount && table.wager().is_none()) {
        focus.clear();
    }
}
