//! The illustrated table of `art/rounds/01-table`, direction G, as a native window, with the club's
//! hall of `art/rounds/02-evening`, direction M, before it.
//!
//! The window draws what the game says the owner at seat A may know, in the words of the package
//! [`poker_words`], and sends their presses back to the game. It decides nothing by the rules of
//! poker. It plays either the staged hand, where the owner continues from one public event to the
//! next, or an evening, whose events come on show by themselves. Before an evening comes
//! the hall, where the owner introduces themselves while the members arrive.
//!
//! The modules follow what is on screen: [`hall`] for the hall and [`writing`] for the two fields
//! in it, [`table`] for the room, the members, the board and the public history, [`controls`] for
//! the action area, [`talk`] for a line beside its speaker, [`table_talk`] for everything said so
//! far, at the table and on the sheet, [`pause`] for Pause, [`look_back`] for earlier moments,
//! [`leave`] for leaving and the question before it, [`between_hands`] for the sheet with
//! everyone's chips, [`sheet`] for Help, and [`scrolling`] for the columns that can hold more than
//! shows.
//!
//! [`play`] holds what the owner has set, and what each press does, and [`tonight`] the same for
//! the hall. [`by_itself`] lets an evening run on, also while the window sleeps. [`arrivals`] gives
//! each frame its presses, and [`keys`] holds Space, the reply field and the keyboard's focus. The
//! native test has two of its own: [`report`] for what is on show, and [`orders`] for how the
//! systems run.

#[cfg(test)]
#[path = "../tests/native/answers.rs"]
mod answers;
mod arrivals;
mod art;
mod between_hands;
mod by_itself;
mod controls;
#[cfg(test)]
mod evenings;
mod hall;
mod keys;
mod leave;
mod look_back;
mod orders;
mod paint;
#[cfg(test)]
mod pairs;
mod pause;
mod play;
#[cfg(test)]
mod played;
mod report;
mod scrolling;
mod sheet;
mod table;
mod table_talk;
mod talk;
mod tonight;
mod writing;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use bevy::app::TerminalCtrlCHandlerPlugin;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::PickingSystems;
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::{PointerAction, PointerButton, PointerId, PointerInput};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::text::{
    EditableText, EditableTextFilter, EditableTextSystems, TextCursorStyle, TextEdit,
};
use bevy::ui::UiSystems;
use bevy::ui_widgets::TextInput;
use bevy::window::{MonitorSelection, PrimaryWindow, RequestRedraw, WindowMode, WindowResolution};

use arrivals::Arrivals;
use art::{Art, GOLD};
use by_itself::Clock;
use paint::{STILL, at, set};
pub use play::{Deal, Label, Underway};
use play::{Press, Scene, Table};
use staged_hand::StagedHand;
use talk::Talk;
use tonight::Page;
pub use tonight::{Expected, Tonight};

const OPTIONS: &str = "F11 changes between the full screen and a window with a title bar.
--report writes what is on show to FILE after each change, and again to FILE.drawn once
it is drawn, for the native test. It also ends the program if two systems use the same thing and
nothing states their order.";

/// How the window was started.
#[derive(Default)]
pub struct Options {
    report: Option<PathBuf>,
}

impl Options {
    /// Reads what `program` was started with. The error tells its usage, which says what it
    /// `opens`.
    pub fn parse(
        program: &str,
        opens: &str,
        mut arguments: impl Iterator<Item = String>,
    ) -> Result<Self, String> {
        let usage = || format!("usage: {program} [--report FILE]\n\n{opens}\n{OPTIONS}");
        let mut options = Options::default();
        while let Some(argument) = arguments.next() {
            match (argument.as_str(), &options.report) {
                ("--report", None) => {
                    let file = arguments.next().ok_or_else(usage)?;
                    options.report = Some(file.into());
                }
                _ => return Err(usage()),
            }
        }
        Ok(options)
    }
}

/// Opens the window on the hand that `deal` deals, and plays it until the owner leaves or
/// closes the window. Playing again deals it afresh.
pub fn run(options: Options, deal: impl Fn() -> StagedHand + Send + Sync + 'static) -> AppExit {
    window(options, Table::with(Arc::new(deal))).run()
}

/// Where an evening is when its window opens.
pub enum Opens {
    /// In the club's hall, before the owner sits down.
    InTheHall(Box<Tonight>),
    /// At the table, once all the members have sat down. Only tests of the window begin here.
    AtTheTable(Box<Underway>),
}

impl Opens {
    fn table(self) -> Table {
        match self {
            Opens::InTheHall(tonight) => Table::in_the_hall(*tonight),
            Opens::AtTheTable(underway) => Table::at(*underway),
        }
    }
}

/// Opens the window on an evening, and plays it hand after hand until the owner leaves or closes
/// the window.
pub fn run_evening(options: Options, opens: Opens) -> AppExit {
    window(options, opens.table()).run()
}

/// The same for the native test, on a clock that stands still. Each of `times` moves it on once it
/// comes, and says how long the window has been open by then. No program that is played calls this.
pub fn run_evening_by(
    times: impl Iterator<Item = Duration> + Send + 'static,
    options: Options,
    opens: Opens,
) -> AppExit {
    let mut app = window(options, opens.table());
    by_itself::go_by(&mut app, times);
    app.run()
}

fn window(options: Options, table: Table) -> App {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(own_window()));
    set_up(&mut app, table);
    by_itself::wake(&mut app);
    if let Some(file) = options.report {
        report::add(&mut app, file);
        app.add_plugins(orders::StatedOrders);
    }
    app
}

fn own_window() -> WindowPlugin {
    WindowPlugin {
        primary_window: Some(Window {
            title: "The Side Pot".to_owned(),
            name: Some("poker-unfolded".to_owned()),
            mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
            // The size of the chosen still, for a window that is given no other.
            resolution: WindowResolution::new(STILL.x as u32, STILL.y as u32),
            ..default()
        }),
        // The window asks before it ends an evening: see `leave`.
        close_when_requested: false,
        ..default()
    }
}

/// Everything of the window's own, for an app that has Bevy's plugins.
fn set_up(app: &mut App, table: Table) {
    app.insert_resource(ClearColor(art::GROUND));
    Art::add(app);
    app.insert_resource(table);
    app.init_resource::<Clock>();
    app.init_resource::<Pressing>();
    app.add_systems(PreUpdate, pressed.after(PickingSystems::Hover));
    app.add_observer(table::scroll);
    app.add_systems(Startup, open);
    app.add_systems(
        Update,
        (
            (full_screen, fit).chain(),
            redrawn,
            (
                afresh,
                tonight::look_again,
                leave::asked_to_close,
                by_itself::go_on,
                talk::hear,
                (
                    draw,
                    keys::put_the_field,
                    writing::put_the_fields,
                    writing::ask_for_a_name,
                    note_the_scene,
                )
                    .chain(),
                set_the_field,
                keys::keep_focus,
                writing::moved_by_the_bar,
            )
                .chain(),
            go_away
                .after(by_itself::go_on)
                .before(writing::put_the_fields)
                .before(TerminalCtrlCHandlerPlugin::exit_on_flag),
        ),
    );
    arrivals::add(app);
    talk::add(app);
    keys::add(app);
    writing::add(app);
    // Once the edits of the frame are in the field, and before Bevy lays out what stands in it.
    let typed = typed.after(EditableTextSystems);
    app.add_systems(PostUpdate, typed.before(UiSystems::PostLayout));
    scrolling::add(app);
}

/// What is redrawn whenever the table changes: under the fields the table, the sheet between hands
/// and the hall, and the rest over them.
#[derive(Component)]
enum Layer {
    Table,
    BetweenHands,
    Hall,
    Help,
    Pause,
    Question,
}

/// The amount field.
#[derive(Component)]
struct Amount;

fn open(mut commands: Commands) {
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
                    still.spawn((whole(), Layer::Table));
                    still.spawn((whole(), Layer::BetweenHands));
                    still.spawn((whole(), Layer::Hall));
                    amount_field(still);
                    keys::reply_field(still);
                    writing::fields(still);
                    still.spawn((whole(), Layer::Help));
                    still.spawn((whole(), Layer::Pause));
                    still.spawn((whole(), Layer::Question));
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
struct Pressing {
    down: HashMap<PointerId, Vec<Press>>,
    /// What the window last showed as a whole, and when it changed from something else to that.
    scene: Option<Scene>,
    changed: Option<Duration>,
    /// The page of the hall that is open, and when it was opened.
    page: Option<Page>,
    turned: Option<Duration>,
    /// Who was called again last, by that press, and when.
    called: Option<(Press, Duration)>,
}

impl Pressing {
    /// Whether the window has just come to show something else as a whole.
    fn just_changed(&self, now: Duration) -> bool {
        self.changed.is_some_and(|at| now < at + JUST_NOW)
    }

    /// Whether another page of the hall has just been opened.
    fn just_turned(&self, now: Duration) -> bool {
        self.turned.is_some_and(|at| now < at + JUST_NOW)
    }

    /// Whether this same press has just called somebody again. Whoever is refused at once has the
    /// button back in its place at once.
    fn just_called(&self, press: Press, now: Duration) -> bool {
        self.called
            .is_some_and(|(it, at)| it == press && now < at + JUST_NOW)
    }
}

/// For so long after such a change the button of the mouse can still go down for what was there
/// before: the second time of a double click, or by a hand that was already on its way.
const JUST_NOW: Duration = Duration::from_millis(400);

/// Does what the pressed control does. The pointer has to press and let go on the same one.
///
/// A control counts as the same while it does the same, and not as the same entity: the table
/// is drawn anew after every change, so a control can be replaced while the button is held down
/// on it, as when Space reads a sentence. Bevy's own click knows controls by entity, and would
/// lose that one. A frame is given one click at most, and no move after it, so the pointer is where
/// the button went down or up.
fn pressed(
    mut inputs: MessageReader<PointerInput>,
    hovered: Res<HoverMap>,
    controls: Query<&Press>,
    mut pressing: ResMut<Pressing>,
    clock: Res<Clock>,
    mut table: ResMut<Table>,
    mut talk: ResMut<Talk>,
) {
    let now = clock.now();
    let (too_soon, turned) = (pressing.just_changed(now), pressing.just_turned(now));
    let under = |pointer: &PointerId| {
        let hits = hovered
            .get(pointer)
            .into_iter()
            .flat_map(|hits| hits.keys());
        hits.filter_map(|entity| controls.get(*entity).ok().copied())
            .collect::<Vec<Press>>()
    };
    for input in inputs.read() {
        let pointer = &input.pointer_id;
        match input.action {
            PointerAction::Press(PointerButton::Primary) if too_soon => {
                pressing.down.remove(pointer);
            }
            PointerAction::Press(PointerButton::Primary) => {
                // One made on an earlier sentence is no press on the Next that is there now, and
                // one made on another page none on what this page alone has.
                let mut pressed = under(pointer);
                pressed.retain(|it| match it {
                    Press::Next(shown) => *shown == talk.seen(),
                    Press::CallAgain(_) => !turned && !pressing.just_called(*it, now),
                    _ => true,
                });
                pressing.down.insert(*pointer, pressed);
            }
            PointerAction::Release(PointerButton::Primary) => {
                let pressed = pressing.down.remove(pointer).unwrap_or_default();
                let there = under(pointer);
                let mut done = Vec::new();
                for press in pressed {
                    if there.contains(&press) && !done.contains(&press) {
                        done.push(press);
                        match press {
                            Press::Next(shown) if !table.frozen() => {
                                talk::read(&mut table, &mut talk, shown);
                            }
                            Press::Next(_) => {}
                            press => {
                                if matches!(press, Press::CallAgain(_)) {
                                    pressing.called = Some((press, now));
                                }
                                table.press(press);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// Notes when another scene comes up, or another page in the hall.
fn note_the_scene(table: Res<Table>, clock: Res<Clock>, mut pressing: ResMut<Pressing>) {
    if !table.is_changed() {
        return;
    }
    let scene = table.scene();
    if pressing.scene.replace(scene).is_some_and(|it| it != scene) {
        pressing.changed = Some(clock.now());
    }
    let page = table.hall().map(|it| it.page);
    if pressing.page != page {
        (pressing.page, pressing.turned) = (page, Some(clock.now()));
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
            Layer::Table if table.at_the_sheet() || table.hall().is_some() => {}
            Layer::Table => {
                table::table(parent, &art, &table);
                sheet::help_button(parent);
                table_talk::panel(parent, &table, &talk);
                controls::controls(parent, &table);
                talk::balloon(parent, &art, &table, &talk);
                look_back::pill(parent, &table);
                pause::pill(parent, &table);
                leave::pills(parent, &table);
            }
            Layer::Help if table.help_open => sheet::sheet(parent, &art, &table),
            Layer::Help => {}
            Layer::BetweenHands if table.at_the_sheet() => {
                between_hands::sheet(parent, &art, &table, &talk);
            }
            Layer::BetweenHands => {}
            Layer::Hall => {
                if let Some(it) = table.hall() {
                    hall::hall(parent, &art, &table, it);
                }
            }
            Layer::Pause if table.paused => pause::veil(parent, &table),
            Layer::Pause => {}
            Layer::Question if table.asks_to_end() => leave::question(parent, &table),
            Layer::Question => {}
        });
    }
    let there = !table.at_the_sheet() && table.hall().is_none();
    let open = there && table.looking_back().is_none() && table.wager().is_some();
    field.display = if open { Display::Flex } else { Display::None };
}

/// The fields of the table, and not the two in the hall.
type AtTheTableOnly = Or<(With<Amount>, With<keys::Reply>)>;

/// A fresh try at the hand starts with nothing said, typed or held over from the last one, nor
/// any press that was made there and still waits. What the owner has written of themselves stays.
fn afresh(
    table: Res<Table>,
    mut arrivals: ResMut<Arrivals>,
    mut tries: Local<u32>,
    mut talk: ResMut<Talk>,
    mut fields: Query<&mut EditableText, AtTheTableOnly>,
    mut focus: ResMut<bevy::input_focus::InputFocus>,
) {
    if table.tries == *tries {
        return;
    }
    *tries = table.tries;
    *talk = Talk::default();
    arrivals.forget_presses();
    // Through the field's own edits, in order with any key still on its way: text set
    // directly would leave the caret past the end for a key that comes in the same frame.
    for mut field in &mut fields {
        field.queue_edit(TextEdit::SelectAll);
        field.queue_edit(TextEdit::Delete);
    }
    focus.clear();
}

/// Closes the window once the owner leaves.
fn go_away(table: Res<Table>, mut exit: MessageWriter<AppExit>) {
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
