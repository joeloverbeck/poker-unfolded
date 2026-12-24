//! The illustrated table of `art/rounds/01-table`, direction G, as a native window.
//!
//! The window draws what the game says the owner at seat A may know, in the words of the package
//! [`poker_words`], and sends their presses back to the game. It decides nothing by the rules of
//! poker. The modules follow what is on screen: [`table`] for the room, the members, the board
//! and the public history, [`controls`] for the action area, [`talk`] for what is said and
//! Table Talk, [`pause`] for Pause, [`look_back`] for earlier moments, [`leave`] for leaving or
//! playing again, and [`sheet`] for Help. [`play`] holds what the owner has set, and what each
//! press does. [`keys`] holds Space, the reply field and the keyboard's focus. The native test has
//! two of its own: [`report`] for what is on show, and [`orders`] for how the systems run.

mod art;
mod controls;
mod keys;
mod leave;
mod look_back;
mod orders;
mod paint;
mod pause;
mod play;
mod report;
mod sheet;
mod table;
mod talk;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use bevy::app::TerminalCtrlCHandlerPlugin;
use bevy::camera::visibility::VisibilitySystems;
use bevy::ecs::entity::EntityHashMap;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::PickingSystems;
use bevy::picking::backend::HitData;
use bevy::picking::hover::{HoverMap, PreviousHoverMap};
use bevy::picking::pointer::{PointerAction, PointerButton, PointerId, PointerInput};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::text::{
    EditableText, EditableTextFilter, EditableTextSystems, TextCursorStyle, TextEdit,
};
use bevy::ui::UiSystems;
use bevy::ui_widgets::TextInput;
use bevy::window::{MonitorSelection, PrimaryWindow, RequestRedraw, WindowMode, WindowResolution};
use bevy::winit::{UpdateMode, WinitSettings};

use art::{Art, GOLD};
use paint::{STILL, at, set};
pub use play::Deal;
use play::{Press, Table};
use staged_hand::StagedHand;
use talk::Talk;

const USAGE: &str = "usage: poker-window [--report FILE]

Opens the staged hand at The Side Pot. F11 changes between the full screen and a window with a
title bar. --report writes what is on show to FILE after each change, and again to FILE.drawn once
it is drawn, for the native test. It also ends the program if two systems use the same thing and
nothing states their order.";

/// How the window was started.
#[derive(Default)]
pub struct Options {
    report: Option<PathBuf>,
}

impl Options {
    pub fn parse(mut arguments: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut options = Options::default();
        while let Some(argument) = arguments.next() {
            match (argument.as_str(), &options.report) {
                ("--report", None) => {
                    let file = arguments.next().ok_or(USAGE)?;
                    options.report = Some(file.into());
                }
                _ => return Err(USAGE.to_owned()),
            }
        }
        Ok(options)
    }
}

/// Opens the window on the hand that `deal` deals, and plays it until the owner leaves or
/// closes the window. Playing again deals it afresh.
pub fn run(options: Options, deal: impl Fn() -> StagedHand + Send + Sync + 'static) -> AppExit {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "The Side Pot".to_owned(),
            name: Some("poker-unfolded".to_owned()),
            mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
            // The size of the chosen still, for a window that is given no other.
            resolution: WindowResolution::new(STILL.x as u32, STILL.y as u32),
            ..default()
        }),
        ..default()
    }));
    // Nothing moves by itself, so nothing is drawn until something happens to the window.
    app.insert_resource(WinitSettings {
        focused_mode: UpdateMode::reactive(Duration::MAX),
        unfocused_mode: UpdateMode::reactive_low_power(Duration::MAX),
    });
    app.insert_resource(ClearColor(art::GROUND));
    Art::add(&mut app);
    app.insert_resource(Table::with(Arc::new(deal)));
    app.init_resource::<Pressing>();
    app.add_systems(PreUpdate, pressed.after(PickingSystems::Hover));
    app.add_observer(table::scroll);
    app.add_systems(Startup, open);
    app.add_systems(
        Update,
        (
            (full_screen, fit).chain(),
            redrawn,
            (afresh, talk::hear, draw, set_the_field, keys::keep_focus).chain(),
            leave
                .before(set_the_field)
                .before(TerminalCtrlCHandlerPlugin::exit_on_flag),
        ),
    );
    talk::add(&mut app);
    keys::add(&mut app);
    // Once the edits of the frame are in the field, and before Bevy lays out what stands in it.
    let typed = typed.after(EditableTextSystems);
    app.add_systems(PostUpdate, typed.before(UiSystems::PostLayout));
    // Help's left column scrolls, and keeps its place while Help is drawn again.
    app.add_observer(sheet::scroll);
    app.add_systems(
        PostUpdate,
        (
            sheet::keep_the_place.before(UiSystems::Layout),
            (
                sheet::laid_out,
                sheet::show_the_scrollbar.after(VisibilitySystems::VisibilityPropagate),
            )
                .chain()
                .after(UiSystems::Layout),
        ),
    );
    if let Some(file) = options.report {
        report::add(&mut app, file);
        app.add_plugins(orders::StatedOrders);
    }
    app.run()
}

/// What is redrawn whenever the table changes, under the amount field and over it.
#[derive(Component)]
enum Layer {
    Table,
    Sheet,
    Pause,
}

/// The amount field.
#[derive(Component)]
struct Amount;

fn open(mut commands: Commands, art: Res<Art>) {
    commands.spawn(Camera2d);
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|window| {
            window
                .spawn((
                    Node {
                        width: px(STILL.x),
                        height: px(STILL.y),
                        flex_shrink: 0.0,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|still| {
                    let whole = || (at(0.0, 0.0, STILL.x, STILL.y), Pickable::IGNORE);
                    still
                        .spawn(whole())
                        .with_children(|room| table::room(room, &art));
                    still.spawn((whole(), Layer::Table));
                    amount_field(still);
                    keys::reply_field(still);
                    still.spawn((whole(), Layer::Sheet));
                    still.spawn((whole(), Layer::Pause));
                });
        });
}

fn amount_field(parent: &mut paint::Parent) {
    let (x, y, width, height) = controls::FIELD;
    let gold = set(40.0, 900, GOLD).line(44.0);
    parent.spawn((
        at(x + 14.0, y + 7.0, width - 28.0, height - 14.0),
        Amount,
        report::Control("amount"),
        TextInput,
        // With this a press on the field gives it the keyboard. A press elsewhere takes it away.
        TabIndex(0),
        EditableText {
            max_characters: Some(9),
            // The window sleeps between events, so a caret that blinks would stop anywhere.
            cursor_blink_period: Duration::MAX,
            ..default()
        },
        EditableTextFilter::new(|typed| typed.is_ascii_digit()),
        TextCursorStyle {
            color: art::WHITE,
            selection_color: art::FOLDED,
            ..default()
        },
        gold.font(),
    ));
}

/// What each pointer pressed its primary button on, by what those controls do.
#[derive(Resource, Default)]
struct Pressing(HashMap<PointerId, Vec<Press>>);

/// Does what the pressed control does. The pointer has to press and let go on the same one.
///
/// A control counts as the same while it does the same, and not as the same entity: the table
/// is drawn anew after every change, so a press can land on a control that the next frame
/// replaces. When a frame is slow, a double click on Call can come as the first click and the
/// second press in one frame, and the second release in the next, over the "placed" button that
/// took Call's place. Both submit the same action for the same decision, which then counts
/// once. Bevy's own click knows controls by entity, so it lost that second click. A release
/// counts over what was under the pointer in this frame or the one before, which is where
/// Bevy's click looks.
fn pressed(
    mut inputs: MessageReader<PointerInput>,
    hovered: Res<HoverMap>,
    hovered_before: Res<PreviousHoverMap>,
    controls: Query<&Press>,
    mut pressing: ResMut<Pressing>,
    mut table: ResMut<Table>,
    mut talk: ResMut<Talk>,
) {
    let under = |map: &HashMap<PointerId, EntityHashMap<HitData>>, pointer: &PointerId| {
        let hits = map.get(pointer).into_iter().flat_map(|hits| hits.keys());
        hits.filter_map(|entity| controls.get(*entity).ok().copied())
            .collect::<Vec<Press>>()
    };
    let tries = table.tries;
    for input in inputs.read() {
        // Playing again discards what came with it from the try before.
        if table.tries != tries {
            pressing.0.clear();
            continue;
        }
        let pointer = &input.pointer_id;
        match input.action {
            PointerAction::Press(PointerButton::Primary) => {
                pressing.0.insert(*pointer, under(&hovered, pointer));
            }
            PointerAction::Release(PointerButton::Primary) => {
                let pressed = pressing.0.remove(pointer).unwrap_or_default();
                let mut there = under(&hovered, pointer);
                there.extend(under(&hovered_before, pointer));
                let mut done = Vec::new();
                for press in pressed {
                    if there.contains(&press) && !done.contains(&press) {
                        done.push(press);
                        match press {
                            Press::Next(shown) if !table.frozen() => talk.read(shown),
                            Press::Next(_) => {}
                            press => table.press(press),
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if table.tries != tries {
        pressing.0.clear();
    }
}

/// Draws the table again after every change to it.
fn draw(
    mut commands: Commands,
    table: Res<Table>,
    art: Res<Art>,
    layers: Query<(Entity, &Layer)>,
    talk: Res<Talk>,
    mut field: Single<&mut Node, With<Amount>>,
) {
    if !table.is_changed() && !talk.is_changed() {
        return;
    }
    for (layer, which) in &layers {
        commands.entity(layer).despawn_children();
        commands.entity(layer).with_children(|parent| match which {
            Layer::Table => {
                table::table(parent, &art, &table);
                sheet::help_button(parent);
                talk::panel(parent, &table, &talk);
                controls::controls(parent, &table);
                talk::balloon(parent, &art, &table, &talk);
                look_back::pill(parent, &table);
                pause::pill(parent);
                leave::pills(parent, &table);
            }
            Layer::Sheet if table.help_open => sheet::sheet(parent, &art, &table),
            Layer::Sheet => {}
            Layer::Pause if table.paused => pause::veil(parent),
            Layer::Pause => {}
        });
    }
    let open = table.wager().is_some() && table.looking_back().is_none();
    field.display = if open { Display::Flex } else { Display::None };
}

/// A fresh try at the hand starts with nothing said, typed or held over from the last one.
fn afresh(
    table: Res<Table>,
    mut tries: Local<u32>,
    mut talk: ResMut<Talk>,
    mut fields: Query<&mut EditableText>,
    mut focus: ResMut<bevy::input_focus::InputFocus>,
) {
    if table.tries == *tries {
        return;
    }
    *tries = table.tries;
    *talk = Talk::default();
    // Through the field's own edits, in order with any key still on its way: text set
    // directly would leave the caret past the end for a key that comes in the same frame.
    for mut field in &mut fields {
        field.queue_edit(TextEdit::SelectAll);
        field.queue_edit(TextEdit::Delete);
    }
    focus.clear();
}

/// Closes the window once the owner leaves.
fn leave(table: Res<Table>, mut exit: MessageWriter<AppExit>) {
    if table.is_changed() && table.left {
        exit.write(AppExit::Success);
    }
}

/// Takes what the owner has typed. It only changes what is on show, in a frame of its own: this
/// one has laid out the rest already.
fn typed(
    fields: Query<&EditableText, (With<Amount>, Changed<EditableText>)>,
    mut table: ResMut<Table>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    for field in &fields {
        let amount = field.value().to_string();
        if !table.amount_set && table.amount != amount {
            table.typed(amount);
            redraw.write(RequestRedraw);
        }
    }
}

/// Puts an amount that a control has set into the field.
fn set_the_field(mut table: ResMut<Table>, mut field: Single<&mut EditableText, With<Amount>>) {
    if !table.amount_set {
        return;
    }
    table.bypass_change_detection().amount_set = false;
    if field.value().to_string() != table.amount {
        field.editor_mut().set_text(&table.amount);
        field.queue_edit(TextEdit::TextEnd(false));
    }
}

/// Scales the still to the window, whole and in the middle.
fn fit(window: Single<&Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>) {
    let fits = (window.width() / STILL.x).min(window.height() / STILL.y);
    if fits > 0.0 && scale.0 != fits {
        scale.0 = fits;
    }
}

/// F11 changes between the full screen and a window with a title bar.
fn full_screen(
    keys: Res<ButtonInput<KeyCode>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
) {
    if keys.just_pressed(KeyCode::F11) {
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
    }
}

/// How long the window goes on drawing after its size, focus or cover changes.
const REDRAWN: Duration = Duration::from_millis(500);

/// A window that sleeps can lose the one frame it draws on coming back to the front, and would
/// then stay black until the next input. So it draws for a moment longer.
fn redrawn(
    mut resized: MessageReader<bevy::window::WindowResized>,
    mut focused: MessageReader<bevy::window::WindowFocused>,
    mut occluded: MessageReader<bevy::window::WindowOccluded>,
    time: Res<Time<Real>>,
    mut until: Local<Duration>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    if resized.read().count() + focused.read().count() + occluded.read().count() > 0 {
        *until = time.elapsed() + REDRAWN;
    }
    if time.elapsed() < *until {
        redraw.write(RequestRedraw);
    }
}
