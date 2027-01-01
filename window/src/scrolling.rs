//! A column that scrolls when it holds more than shows, with a scrollbar beside it only then. The
//! wheel and the scrollbar move it, and it keeps its place while the table is drawn again. It glides to where the
//! wheel leads (see [`crate::gliding`]), and follows the hand that drags the scrollbar.

use bevy::camera::visibility::VisibilitySystems;
use bevy::ecs::system::SystemParam;
use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::events::{PointerDrag, PointerScroll};
use bevy::prelude::*;
use bevy::ui::UiSystems;
use bevy::ui_widgets::{ControlOrientation, Scrollbar, ScrollbarThumb};
use bevy::window::RequestRedraw;
use poker_unfolded::Seat;

use crate::art::{self, GOLD, GREY_LILAC, LILAC, NAVY, WHITE};
use crate::by_itself::Clock;
use crate::gliding::{Gliding, Laid};
use crate::growing::GivesWay;
use crate::named::Control;
use crate::paint::{self, Parent, at};
use crate::play::{Shown, THE_END, Table};

/// The colours of a scrollbar on light paper: what lies still, and what moves.
pub const BAR_ON_PAPER: [Color; 2] = [Color::srgb_u8(0xe4, 0xdf, 0xf0), GREY_LILAC];
/// The same on a dark painted board.
const BAR_ON_A_BOARD: [Color; 2] = [Color::srgb_u8(0x48, 0x4b, 0x5c), GOLD];

/// What can be longer than its place. The table keeps how far each is scrolled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LongText {
    /// The sentence beside the owner's five cards on the Help sheet.
    YourHand,
    /// Why somebody is unable to come, or that they have dozed off, in the action area before the first hand.
    NotReady,
    /// How a hand or the evening came out, on the sheet.
    Result,
    /// Everything done and said so far, at the table.
    SoFar,
    /// The same on the sheet, where it has more room.
    SoFarOnTheSheet,
    /// What stands on show of a spoken line, while it waits to be read.
    Line(Shown),
    /// A member's introduction, on their page in the hall.
    Introduction,
    /// What leaves this computer, in the hall.
    Leaves,
    /// Why a member is unable to come, on their page in the hall.
    Absence,
    /// Why this member could not be woken, at their place or in their row.
    NotWoken(Seat),
}

impl LongText {
    /// The height of a line, which is also how far one notch of the wheel moves it.
    pub const fn line(self) -> f32 {
        match self {
            LongText::YourHand => 35.0,
            LongText::NotReady => 34.0,
            LongText::Result => 68.0,
            LongText::SoFar => 40.0,
            LongText::SoFarOnTheSheet => 60.0,
            LongText::Line(_) => 46.0,
            LongText::Introduction => 52.0,
            LongText::Leaves => 42.0,
            LongText::Absence => 44.0,
            LongText::NotWoken(_) => 30.0,
        }
    }

    /// Whether whoever reads its end goes on reading the end when more is added.
    const fn grows(self) -> bool {
        matches!(self, LongText::SoFar | LongText::SoFarOnTheSheet)
    }

    /// The least height of the part of its scrollbar that moves.
    const fn thumb(self) -> f32 {
        match self {
            // Three or four lines show.
            LongText::NotWoken(_) => 32.0,
            _ => 64.0,
        }
    }

    /// The colours of its scrollbar: what lies still, and what moves.
    fn bar(self) -> [Color; 2] {
        match self {
            LongText::Line(_) => BAR_ON_PAPER,
            LongText::NotReady => [art::over(NAVY, WHITE, 0.12), LILAC],
            _ => BAR_ON_A_BOARD,
        }
    }

    /// What a test calls the column and its scrollbar.
    pub fn names(self) -> [&'static str; 2] {
        match self {
            LongText::YourHand => ["your hand in help", "your hand scrollbar"],
            LongText::NotReady => ["not ready", "not ready scrollbar"],
            LongText::Result => ["result", "result scrollbar"],
            LongText::SoFar | LongText::SoFarOnTheSheet => ["so far", "so far scrollbar"],
            LongText::Line(_) => ["line", "line scrollbar"],
            LongText::Introduction => ["introduction", "introduction scrollbar"],
            LongText::Leaves => ["what leaves", "what leaves scrollbar"],
            LongText::Absence => ["absence", "absence scrollbar"],
            LongText::NotWoken(_) => ["not woken", "not woken scrollbar"],
        }
    }
}

/// Whether a column was dragged by its scrollbar in this frame.
#[derive(Component, Default)]
pub struct Dragged(pub bool);

/// A column, and where its last layout left it scrolled to.
#[derive(Component)]
#[require(Dragged)]
pub struct Column {
    which: LongText,
    laid: Option<f32>,
}

/// The scrollbar beside a column.
#[derive(Component)]
pub struct Bar(Entity);

pub type Area = (f32, f32, f32, f32);

/// What stands in a column keeps its height, and is not squeezed into what shows of it.
pub fn whole() -> Node {
    Node {
        flex_shrink: 0.0,
        ..default()
    }
}

/// Draws a column of what `fill` puts in it, and its scrollbar. It gives both.
pub fn column(
    parent: &mut Parent,
    table: &Table,
    which: LongText,
    (x, y, width, height): Area,
    bar: Area,
    fill: impl FnOnce(&mut Parent),
) -> [Entity; 2] {
    let shows = Node {
        flex_direction: FlexDirection::Column,
        overflow: Overflow::scroll_y(),
        ..at(x, y, width, height)
    };
    let place = Vec2::new(0.0, table.reading.place(which));
    let [name, bar_name] = which.names();
    let column = parent
        .spawn((
            shows,
            ScrollPosition(place),
            Pickable::default(),
            Control(name),
            Column { which, laid: None },
        ))
        .with_children(fill)
        .id();
    let bar = self::bar(
        parent,
        column,
        bar,
        which.thumb(),
        which.bar(),
        Control(bar_name),
    );
    [column, bar]
}

/// The same with a height that gives way to the field for words.
pub fn column_over_the_field(
    parent: &mut Parent,
    table: &Table,
    which: LongText,
    shows: Area,
    bar: Area,
    fill: impl FnOnce(&mut Parent),
) {
    let both = column(parent, table, which, shows, bar, fill);
    for (it, height) in both.into_iter().zip([shows.3, bar.3]) {
        let gives_way = GivesWay::shortens(height);
        parent.commands_mut().entity(it).insert(gives_way);
    }
}

/// Draws the scrollbar of a column: where it stands, the least height of the part that moves, the
/// colours of what lies still and of what moves, and what a test calls it.
pub fn bar(
    parent: &mut Parent,
    column: Entity,
    (x, y, width, height): Area,
    thumb: f32,
    [still, moves]: [Color; 2],
    name: Control,
) -> Entity {
    let rounded = BorderRadius::all(px(width / 2.0));
    let track = Node {
        border_radius: rounded,
        ..at(x, y, width, height)
    };
    parent
        .spawn((
            track,
            BackgroundColor(still),
            Scrollbar::new(column, ControlOrientation::Vertical, thumb),
            name,
            Bar(column),
            Visibility::Hidden,
        ))
        .with_children(|track| {
            track.spawn((
                ScrollbarThumb {
                    border_radius: rounded,
                    ..default()
                },
                BackgroundColor(moves),
            ));
        })
        .id()
}

pub fn add(app: &mut App) {
    app.init_resource::<Gliding>();
    app.add_observer(scroll);
    app.add_observer(note_the_hand);
    app.add_systems(
        PostUpdate,
        (
            keep_the_place.before(UiSystems::Layout),
            (
                laid_out,
                show_the_scrollbar.after(VisibilitySystems::VisibilityPropagate),
            )
                .chain()
                .after(UiSystems::Layout),
        ),
    );
}

/// What is dragged follows the hand. A press on a scrollbar beside the part that moves goes on by a page instead, and
/// that glides.
fn note_the_hand(
    drag: On<PointerDrag>,
    thumbs: Query<&ChildOf, With<ScrollbarThumb>>,
    bars: Query<&Bar>,
    mut columns: Query<&mut Dragged>,
) {
    if let Ok(track) = thumbs.get(drag.entity)
        && let Ok(bar) = bars.get(track.parent())
        && let Ok(mut dragged) = columns.get_mut(bar.0)
    {
        dragged.0 = true;
    }
}

/// Where the owner reads, and how every column glides there.
#[derive(SystemParam)]
struct Reads<'w> {
    table: ResMut<'w, Table>,
    gliding: ResMut<'w, Gliding>,
    clock: Res<'w, Clock>,
}

impl Reads<'_> {
    /// Where this column is read, as far as it reaches.
    fn place(&self, which: LongText, node: &ComputedNode) -> f32 {
        self.table.reading.place(which).min(paint::hidden(node))
    }

    /// The owner reads this column here from now on.
    fn on_to(&mut self, which: LongText, to: f32, node: &ComputedNode, glides: bool) {
        let hidden = paint::hidden(node);
        let to = to.clamp(0.0, hidden);
        let by = to - self.place(which, node);
        let at_the_end = which.grows() && to >= hidden;
        let place = if at_the_end { THE_END } else { to };
        *self
            .table
            .bypass_change_detection()
            .reading
            .place_mut(which) = place;
        let glides = glides.then(|| self.clock.now());
        self.gliding.read_on(which, place, by, glides);
    }

    /// Where it is to be shown by now.
    fn shown(&self, which: LongText, node: &Node) -> f32 {
        let place = self.table.reading.place(which);
        self.gliding
            .shown(which, place, made(node), self.clock.now())
    }
}

/// How high a column is made.
fn made(node: &Node) -> f32 {
    match node.height {
        Val::Px(height) => height,
        _ => unreachable!("every column has its height in pixels"),
    }
}

/// Keeps where the owner has scrolled a column to by its scrollbar, and puts every column where it is to be shown by
/// now. Runs before the layout.
fn keep_the_place(
    mut columns: Query<(
        &mut ScrollPosition,
        &Node,
        &ComputedNode,
        &Column,
        &mut Dragged,
    )>,
    mut reads: Reads,
) {
    for (mut place, node, laid, column, mut dragged) in &mut columns {
        let which = column.which;
        let glides = !std::mem::take(&mut dragged.0);
        // Moved since it was laid out: the owner scrolled it.
        if let Some(before) = column.laid.filter(|it| *it != place.y) {
            let to = match glides {
                true => reads.place(which, laid) + place.y - before,
                false => place.y,
            };
            reads.on_to(which, to, laid, glides);
        }
        let shown = reads.shown(which, node);
        if place.y != shown {
            place.y = shown;
        }
    }
}

/// Notes where the layout left each column, and what it holds now. It is drawn once more while it glides on from
/// there. A column drawn anew is laid out before its words are measured, which can bring it to its top, and is
/// drawn once more to show the place where it is read.
fn laid_out(
    mut columns: Query<(&mut ScrollPosition, &Node, &ComputedNode, &mut Column)>,
    mut reads: Reads,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let (looking_back, now) = (reads.table.looking_back().is_some(), reads.clock.now());
    let Reads { table, gliding, .. } = &mut reads;
    let on_show = columns.iter().map(|(_, node, laid, column)| {
        let scale = laid.inverse_scale_factor();
        let [shows, holds] = [laid.size().y, laid.content_size().y].map(|it| it * scale);
        let made = made(node);
        let laid = Laid { made, shows, holds };
        (column.which, table.reading.place(column.which), laid)
    });
    gliding.laid_out(on_show, looking_back, now);
    for (mut place, node, laid, mut column) in &mut columns {
        let hidden = paint::hidden(laid);
        if place.y > hidden {
            // It is laid out at its end, and the scrollbar takes hold of it there.
            place.y = hidden;
        }
        column.laid = Some(place.y);
        if reads.shown(column.which, node).min(hidden) != place.y {
            redraw.write(RequestRedraw);
        }
    }
    if reads.gliding.moves(now).next().is_some() {
        redraw.write(RequestRedraw);
    }
}

/// Scrolls a column by the wheel. It changes nothing else. A notch glides, and what counts in pixels, as a touchpad
/// does, follows the hand.
fn scroll(turned: On<PointerScroll>, columns: Query<(&ComputedNode, &Column)>, mut reads: Reads) {
    let Ok((node, column)) = columns.get(turned.entity) else {
        return;
    };
    let which = column.which;
    let to = paint::scrolled(reads.place(which, node), node, &turned, which.line());
    let glides = turned.unit == MouseScrollUnit::Line;
    reads.on_to(which, to, node, glides);
}

/// Shows a scrollbar only while its column holds more than shows. It is known once the column
/// is laid out, so the window is drawn once more when it changes.
pub fn show_the_scrollbar(
    columns: Query<&ComputedNode>,
    mut bars: Query<(&mut Visibility, &Bar)>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    for (mut seen, bar) in &mut bars {
        let more = columns
            .get(bar.0)
            .is_ok_and(|node| node.content_size().y - node.size().y > 1.0);
        let wanted = match more {
            true => Visibility::Inherited,
            false => Visibility::Hidden,
        };
        if *seen != wanted {
            *seen = wanted;
            redraw.write(RequestRedraw);
        }
    }
}
