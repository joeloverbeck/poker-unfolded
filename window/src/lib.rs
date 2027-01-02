//! The painted card room, cards and chips of `art/rounds/05-overhaul` as a native window, with everything at
//! the table on the painted boards of that round, and in its places or in those of
//! `art/rounds/08-pot-and-movement`, from which the pot, the pans of the side pots and the chips in them come. The
//! hall and the sheet between hands are on the same boards. The hall is the wall of `art/rounds/06-wall`, and
//! the sheet keeps the arrangement of `art/rounds/02-evening`, direction M.
//!
//! The window draws what the game says the owner at seat A may know, in the words of the package
//! [`poker_words`], and sends their presses back to the game. It decides nothing by the rules of
//! poker. It plays an evening, whose events come on show by themselves. Before it comes the hall,
//! where the owner introduces themselves while the members arrive.
//!
//! The modules follow what is on screen: [`hall`] for the hall, [`wall`] for the portraits that hang
//! in it, [`arriving`] for the light on the frame of whoever arrives and [`writing`] for its two fields, [`going`] for
//! the ways between the hall, the table and the sheet, [`table`] for the room, the members and the board, [`pot`] for
//! the main pot and the side pots, with [`vessel`] for what they are painted as, [`piles`] for what lies in them,
//! [`fall`] for how chips fall into them and [`chip`] for how one is drawn, [`deck`] for the dealer's deck,
//! [`cards`] for every card on the table and the sheets, [`gold`] for which of them have a gold edge, [`lying`]
//! for what lies on the table from one picture to the next and [`moving`] for what moves there, with [`tossing`]
//! for the chips of one event on their way and [`tossed`] to draw them, [`softly`] for labels, numbers and the
//! headline as they come and go, with [`fading`] for what is seen only in part, [`later`] for what takes longer to work
//! out than a picture may, [`buttons`] for how every button answers the pointer, [`controls`] for the action
//! area, with [`rolling`] for the amount on its way to another, [`talk`] for a line beside its speaker,
//! [`reacting`] for how that grows out of them and how a new face bounces, [`deciding`] for the gold edge around
//! whoever decides, [`so_far`] for everything done and said this evening, at the table and on the sheet, [`pause`]
//! for Pause, [`look_back`] for earlier moments, [`leave`] for leaving and the question before it,
//! [`between_hands`] for the sheet with everyone's chips, [`sheet`] for Help, [`outcome`] for its page once a hand
//! has come out, [`opening`] for how Help and the other sheets open and close, [`warning`] for why something was
//! not done, [`growing`] for what gives way to the field for words, and [`scrolling`] for the columns that can hold
//! more than shows, with [`gliding`] for how they get to their place. On Help's sheet [`plates`] has the panels,
//! whose places and outlines [`panels`] works out. [`rows`] has the places in the order of hands, and [`climb`]
//! what rises there to the owner's next hand and what tears it open for a rival's. [`outlined`] draws such
//! outlines, and [`pieces`] a painted board of any size.
//!
//! [`portraits`] says whose picture stands at each place, and with which face, and [`brought`] unpacks those that the
//! members brought along. [`play`] holds what the owner has set, and what each press does, and [`tonight`] the same
//! for the hall. [`recording`] keeps the evening's private record, and shows why play waits while it cannot be
//! written. [`by_itself`] lets an evening run on, also while the window sleeps. [`arrivals`] gives
//! each frame its presses, and [`keys`] holds Space, the reply field and the keyboard's focus.
//!
//! The tests open no window. `played` runs the window's own app for them without drawing it, and
//! `undrawn` lends that to the tests of a program that brings its own members.

#[cfg(test)]
mod answers;
mod arrivals;
mod arriving;
mod art;
mod between_hands;
mod brought;
mod buttons;
mod by_itself;
mod cards;
mod chip;
mod chips;
mod climb;
mod controls;
mod deciding;
mod deck;
#[cfg(test)]
mod evenings;
mod fading;
mod fall;
mod gliding;
mod going;
mod gold;
mod growing;
mod hall;
mod holdings;
mod horn;
mod keys;
mod later;
mod leave;
mod look_back;
mod lying;
mod marks;
mod moving;
mod named;
mod opening;
#[cfg(any(test, feature = "undrawn"))]
mod orders;
mod outcome;
mod outlined;
mod paint;
mod panels;
mod pause;
mod pieces;
mod piles;
mod plates;
mod play;
#[cfg(any(test, feature = "undrawn"))]
#[cfg_attr(not(test), allow(dead_code))]
mod played;
mod portraits;
mod pot;
mod reacting;
mod recording;
mod rolling;
mod room;
mod rows;
mod scrolling;
mod sheet;
mod so_far;
mod softly;
mod table;
mod talk;
mod tonight;
mod tossed;
mod tossing;
#[cfg(feature = "undrawn")]
pub mod undrawn;
mod vessel;
mod wall;
mod warning;
mod writing;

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

use arriving::Arriving;
use art::{Art, NAVY};
use buttons::{Area, Buttons};
use by_itself::Clock;
use deciding::Deciding;
use going::{Going, Part, Place};
use growing::Growing;
use lying::{Laid, Lies};
use moving::Moving;
use opening::{Gone, Sheet, Sheets};
use paint::{STILL, at, set};
pub use play::Label;
use play::{AmountSet, Press, Scene, Table};
pub use portraits::{Portrait, Portraits, Reach};
use reacting::Reacting;
use rolling::Roll;
use talk::Talk;
use tonight::Page;
pub use tonight::{Expected, Lineup, Notice, PLACES, Tonight, Wall, WallMember};
use warning::Warnings;

const KEYS: &str = "F11 changes between the full screen and a window with a title bar.";

/// Refuses whatever a program was started with, because the window has no options. The error tells
/// the program's usage, which says what it `opens`.
pub fn no_options(
    program: &str,
    opens: &str,
    mut arguments: impl Iterator<Item = String>,
) -> Result<(), String> {
    match arguments.next() {
        None => Ok(()),
        Some(_) => Err(format!("usage: {program}\n\n{opens}\n{KEYS}")),
    }
}

/// Opens the window in the club's hall, before the owner sits down, and plays the evening hand
/// after hand until they leave or close the window.
pub fn run_evening(tonight: Tonight) -> AppExit {
    window(Table::in_the_hall(tonight)).run()
}

fn window(table: Table) -> App {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(own_window()));
    set_up(&mut app, table);
    room::open(&mut app);
    by_itself::wake(&mut app);
    by_itself::hang_the_bell(&mut app);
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
    outlined::add(app);
    cards::add(app);
    chip::add(app);
    pieces::add(app);
    room::add(app);
    horn::add(app, table.hall().and_then(|hall| hall.folder()));
    app.insert_resource(table);
    app.init_resource::<Clock>();
    app.init_resource::<Moving>();
    app.init_resource::<Buttons>();
    app.init_resource::<Roll>();
    app.init_resource::<Reacting>();
    app.init_resource::<Deciding>();
    app.init_resource::<Arriving>();
    app.init_resource::<Warnings>();
    app.init_resource::<Growing>();
    app.init_resource::<Going>();
    app.init_resource::<Pressing>();
    // An action can clear the reply field. Let Bevy finish handling composition first.
    let press = pressed.after(bevy::ui_widgets::ImeSystems::HandleEvents);
    let press = press.after(PickingSystems::Hover);
    app.add_systems(PreUpdate, (press, buttons::look_under).chain());
    app.add_systems(Startup, open);
    app.add_systems(
        Update,
        (
            (full_screen, fit).chain(),
            redrawn,
            (
                tonight::look_again,
                leave::asked_to_close,
                moving::finish_at_a_press,
                // First for what the owner has just done, then for what follows by itself.
                going::note,
                by_itself::go_on,
                going::note,
                moving::go_on,
                (
                    portraits::unpack,
                    cards::unpack,
                    chips::unpack,
                    pot::fill,
                    opening::note,
                    keys::put_the_field,
                    draw,
                    moving::put.after(redrawn),
                    (
                        tossed::put_the_pots,
                        tossed::put_the_chips,
                        tossed::put_the_shadows,
                        tossed::put_the_numbers,
                        softly::put,
                        reacting::put,
                        (deciding::put, arriving::put).chain(),
                        (opening::put, going::put).chain(),
                        warning::put,
                        growing::put,
                        fading::fade,
                        buttons::put,
                    )
                        .chain(),
                    writing::put_the_fields,
                    writing::ask_for_a_name,
                    note_the_scene,
                    horn::put.after(fit),
                )
                    .chain(),
                set_the_field,
                rolling::put,
                keys::keep_focus,
                writing::moved_by_the_bar,
            )
                .chain(),
            go_away
                .after(moving::go_on)
                .before(writing::put_the_fields)
                .before(TerminalCtrlCHandlerPlugin::exit_on_flag),
        ),
    );
    arrivals::add(app);
    talk::add(app);
    keys::add(app);
    writing::add(app);
    opening::add(app);
    // Once the edits of the frame are in the field, and before Bevy lays out what stands in it.
    let typed = typed.after(EditableTextSystems);
    app.add_systems(PostUpdate, typed.before(UiSystems::PostLayout));
    scrolling::add(app);
}

/// What is redrawn whenever the table changes, but for what lies on the table as it did: under the fields the sheet
/// between hands and the table with "So far", and over them the hall, which has fields of its own, and the other sheets.
#[derive(Component)]
enum Layer {
    BetweenHands,
    /// What lies on the table, and what stands around that.
    Table,
    AroundTheTable,
    /// What lies on the table where it becomes the small picture on the sheet, or comes out of that.
    OnThePicture,
    Hall,
    Sheet(Sheet),
}

impl Layer {
    /// The place that it is a picture of.
    fn place(&self) -> Option<Place> {
        match self {
            Layer::BetweenHands => Some(Place::Sheet),
            Layer::Table | Layer::AroundTheTable => Some(Place::Table),
            Layer::Hall => Some(Place::Hall),
            Layer::OnThePicture | Layer::Sheet(_) => None,
        }
    }

    /// Whether the fields for words and for an amount lie on it.
    fn is_behind_the_fields(&self) -> bool {
        matches!(self, Layer::BetweenHands | Layer::AroundTheTable)
    }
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
                    still.spawn((whole(), Layer::BetweenHands));
                    let mut table = still.spawn((whole(), Part::Table, ZIndex(0)));
                    table.with_children(|table| {
                        let cuts = Node {
                            overflow: Overflow::clip(),
                            ..at(0.0, 0.0, STILL.x, STILL.y)
                        };
                        let mut cut = table.spawn((cuts, Part::Cut, Pickable::IGNORE));
                        cut.with_children(|cut| {
                            let mut holds = cut.spawn((whole(), Part::Uncut));
                            holds.with_children(|holds| {
                                holds.spawn((whole(), Layer::Table));
                                holds.spawn((whole(), Layer::AroundTheTable, Part::Around));
                                holds.spawn((whole(), Layer::Sheet(Sheet::SoFar)));
                            });
                        });
                        table.spawn((whole(), Layer::OnThePicture, Part::OnThePicture));
                    });
                    let mut fields = still.spawn((whole(), Part::Fields));
                    fields.with_children(|fields| {
                        amount_field(fields);
                        keys::reply_field(fields);
                    });
                    let mut hall = still.spawn((whole(), Part::Hall));
                    hall.with_children(|hall| {
                        hall.spawn((whole(), Layer::Hall));
                        writing::fields(hall);
                    });
                    for sheet in Sheet::OVER_THE_FIELDS {
                        // The table that becomes the small picture passes in front of the fields only.
                        still.spawn((whole(), Layer::Sheet(sheet), ZIndex(2)));
                    }
                    still.spawn((whole(), horn::Wall, ZIndex(3)));
                });
        });
}

fn amount_field(parent: &mut paint::Parent) {
    let (x, y, width, height) = controls::FIELD;
    let dark = set(38.0, 800, NAVY).line(44.0);
    let place = at(x + 20.0, y + 7.0, width - 40.0, height - 14.0);
    parent.spawn((
        place.clone(),
        Amount,
        named::Control("amount"),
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
            color: NAVY,
            selection_color: art::WHITE,
            ..default()
        },
        dark.font(),
        TextLayout::justify(Justify::Center),
    ));
    rolling::number(parent, place, dark.font());
}

/// What each pointer pressed its primary button on, by what those controls do.
#[derive(Resource, Default)]
struct Pressing {
    down: HashMap<PointerId, Vec<Press>>,
    /// Space can share a frame with the click that came before it.
    space: Option<play::Shown>,
    /// What the window last showed as a whole, and when it changed from something else to that.
    scene: Option<Scene>,
    changed: Option<Duration>,
    /// The page of the hall that is open, and when it was opened.
    page: Option<Page>,
    turned: Option<Duration>,
    /// Who was called again last, by that press, and when.
    called: Option<(Press, Duration)>,
    /// Whether the hand on show is over, and since when.
    is_over: bool,
    over: Option<Duration>,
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

    /// Whether the last pot of the hand has just begun to go to whoever won it.
    fn is_just_over(&self, now: Duration) -> bool {
        self.over.is_some_and(|at| now < at + JUST_NOW)
    }

    /// Whether this same press has just called somebody again or tried to wake them. Whoever is
    /// refused at once has the button back in its place at once.
    fn just_called(&self, press: Press, now: Duration) -> bool {
        self.called
            .is_some_and(|(it, at)| it == press && now < at + JUST_NOW)
    }
}

/// For so long after such a change the button of the mouse can still go down for what was there
/// before: the second time of a double click, or by a hand that was already on its way.
const JUST_NOW: Duration = Duration::from_millis(400);

/// Everything that lies under a pointer.
fn under<'a>(hovered: &'a HoverMap, pointer: &PointerId) -> impl Iterator<Item = Entity> + use<'a> {
    let hits = hovered.get(pointer).into_iter();
    hits.flat_map(|hits| hits.keys().copied())
}

/// Does what the pressed control does. The pointer has to press and let go on the same one.
///
/// A control counts as the same while it does the same, and not as the same entity: all controls
/// are drawn anew after every change, so one can be replaced while the button is held down
/// on it, as when Space reads a balloon. Bevy's own click knows controls by entity, and would
/// lose that one. A frame is given one click at most, and no move after it, so the pointer is where
/// the button went down or up.
fn pressed(
    (mut inputs, hovered): (MessageReader<PointerInput>, Res<HoverMap>),
    (mut horn, window): (ResMut<horn::Horn>, Single<&Window, With<PrimaryWindow>>),
    (controls, areas): (Query<&Press>, Query<(&Area, Option<&Press>)>),
    (mut pressing, mut buttons, clock): (ResMut<Pressing>, ResMut<Buttons>, Res<Clock>),
    (mut sheets, mut table): (ResMut<Sheets>, ResMut<Table>),
    (mut talk, mut on_its_way): (ResMut<Talk>, ResMut<keys::ReplyOnItsWay>),
    (mut writing, mut reply): (
        ResMut<keys::Writing>,
        Single<&mut EditableText, With<keys::Reply>>,
    ),
) {
    let now = clock.now();
    let (too_soon, turned) = (pressing.just_changed(now), pressing.just_turned(now));
    let presses = |pointer: &PointerId| -> Vec<Press> {
        let there = under(&hovered, pointer);
        there
            .filter_map(|it| controls.get(it).ok().copied())
            .collect()
    };
    for input in inputs.read() {
        let pointer = &input.pointer_id;
        if horn.takes(input, &window, now) {
            pressing.down.remove(pointer);
            continue;
        }
        match input.action {
            PointerAction::Press(PointerButton::Primary) if too_soon => {
                pressing.down.remove(pointer);
            }
            PointerAction::Press(PointerButton::Primary) => {
                // One made on an earlier balloon is no press on the Next that is there now, and
                // one made on another page none on what this page alone has at its foot.
                let mut pressed = presses(pointer);
                pressed.retain(|it| match it {
                    Press::Next(shown) => *shown == talk.seen(),
                    Press::CallAgain(_) => !turned && !pressing.just_called(*it, now),
                    Press::Wake(_) => !pressing.just_called(*it, now),
                    Press::AskInstead(..) => !turned,
                    Press::ToTheSheet { .. } => !pressing.is_just_over(now),
                    _ => true,
                });
                for (area, press) in under(&hovered, pointer).filter_map(|it| areas.get(it).ok()) {
                    if press.is_none_or(|it| pressed.contains(it)) {
                        buttons.press(area, now);
                    }
                }
                pressing.down.insert(*pointer, pressed);
            }
            PointerAction::Release(PointerButton::Primary) => {
                let pressed = pressing.down.remove(pointer).unwrap_or_default();
                let there = presses(pointer);
                let mut done = Vec::new();
                for press in pressed {
                    if there.contains(&press) && !done.contains(&press) {
                        done.push(press);
                        match press {
                            Press::Next(shown) if !table.frozen() => table.read(shown),
                            Press::Next(_) => {}
                            Press::Say => *on_its_way = keys::ReplyOnItsWay::WithSay,
                            Press::Place {
                                decision, button, ..
                            } if talk.typed.has_words => {
                                writing.act(decision, button, &mut table, &mut talk, &mut reply);
                            }
                            press => {
                                if matches!(press, Press::CallAgain(_) | Press::Wake(_)) {
                                    pressing.called = Some((press, now));
                                }
                                let mut there = under(&hovered, pointer);
                                let area = there.find_map(|it| {
                                    let (area, does) = areas.get(it).ok()?;
                                    (does == Some(&press)).then_some(area)
                                });
                                if let Some(area) = area {
                                    sheets.press(press, area.which());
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
    // The click must face the line that was waiting when it came. Space reads
    // that same balloon afterwards, if the click has not answered it already.
    if let Some(shown) = pressing.space.take() {
        table.read(shown);
    }
}

/// Notes when another scene comes up, a hand is over, or another page of the hall is opened.
fn note_the_scene(table: Res<Table>, clock: Res<Clock>, mut pressing: ResMut<Pressing>) {
    if !table.is_changed() {
        return;
    }
    let scene = table.scene();
    if pressing.scene.replace(scene).is_some_and(|it| it != scene) {
        pressing.changed = Some(clock.now());
    }
    let is_over = table.hand_is_over();
    if is_over && !pressing.is_over {
        pressing.over = Some(clock.now());
    }
    pressing.is_over = is_over;
    let page = table.hall().map(|it| it.page);
    if pressing.page != page {
        (pressing.page, pressing.turned) = (page, Some(clock.now()));
    }
}

/// Draws the table again after every change to it, and when more or less is seen of what moves there. What lies on
/// it stays where that hasn't changed.
fn draw(
    mut commands: Commands,
    (table, moving, going): (Res<Table>, Res<Moving>, Res<Going>),
    art: Res<Art>,
    layers: Query<(Entity, &Layer, Option<&Children>)>,
    lie: Query<&Lies, Without<Gone>>,
    talk: Res<Talk>,
    mut field: Single<&mut Node, With<Amount>>,
) {
    if !table.is_changed() && !talk.is_changed() && !moving.is_changed() {
        return;
    }
    let place = Place::of(&table);
    for (layer, which, children) in &layers {
        let keeps_its_last_picture = match which {
            // The table goes to the sheet as the small picture of it is drawn there.
            Layer::Table if place == Place::Sheet => !going.leaves(Place::Table),
            Layer::Sheet(it) => !it.is_open(&table),
            Layer::OnThePicture => !going.passes_the_picture(),
            _ => which.place() != Some(place),
        };
        // `opening` and `going` take it away once nothing is seen of it any more.
        if keeps_its_last_picture {
            continue;
        }
        let mut laid = Laid::moving(moving.movement());
        for &child in children.into_iter().flatten() {
            match lie.get(child) {
                Ok(lies) => laid.lay_before(child, lies),
                Err(_) => commands.entity(child).despawn(),
            }
        }
        commands.entity(layer).with_children(|parent| match which {
            Layer::Table => table::felt(parent, &art, &table, &mut laid),
            Layer::AroundTheTable => {
                table::title(parent, &table);
                sheet::help_button(parent);
                controls::controls(parent, &table, &talk);
                so_far::place_to_write(parent, &table, talk.reply_field(&table));
                talk::balloon(parent, &table);
                look_back::panel(parent, &table);
                so_far::at_the_table(parent, &table, talk.reply_field(&table));
                look_back::button(parent, &table);
                pause::at_the_table(parent);
                leave::buttons(parent, &table);
            }
            Layer::OnThePicture => {
                between_hands::on_the_picture(parent, &table, going.opens_the_table());
            }
            Layer::BetweenHands => between_hands::sheet(parent, &art, &table, &talk),
            Layer::Hall => {
                hall::hall(parent, &art, &table, table.hall().expect("the hall"));
            }
            Layer::Sheet(Sheet::SoFar) => {
                so_far::panel(parent, &table, talk.reply_field(&table));
            }
            Layer::Sheet(Sheet::Help) => sheet::sheet(parent, &art, &table),
            Layer::Sheet(Sheet::Paused) => pause::sheet(parent, &table),
            Layer::Sheet(Sheet::NoRecord) => {
                let why = table.record_trouble().expect("why it waits");
                recording::sheet(parent, why);
            }
            Layer::Sheet(Sheet::Question) => leave::question(parent, &table),
        });
        for thing in laid.gone() {
            commands.entity(thing).despawn();
        }
    }
    let there = !table.at_the_sheet() && table.hall().is_none();
    let open = there && table.looking_back().is_none() && table.wager().is_some();
    field.display = if open { Display::Flex } else { Display::None };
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
        if table.amount_set.is_none() && table.amount != amount {
            table.typed(amount);
            redraw.write(RequestRedraw);
        }
    }
}

/// Puts an amount that a control or a new decision has set into the field. Only the first rolls.
fn set_the_field(
    mut table: ResMut<Table>,
    mut field: Single<&mut EditableText, With<Amount>>,
    (mut roll, clock): (ResMut<Roll>, Res<Clock>),
) {
    let Some(set) = table.bypass_change_detection().amount_set.take() else {
        return;
    };
    let before = field.value().to_string();
    if before != table.amount {
        match set {
            AmountSet::ByAButton => roll.begin(&before, &table.amount, clock.now()),
            AmountSet::Afresh => roll.finish(),
        }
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
