//! A column that scrolls when it holds more than shows, with a scrollbar beside it only then. The
//! wheel and the scrollbar move it, and it keeps its place while the table is drawn again. The row
//! of faces in the hall does all of that sideways, with its scrollbar under it.

use bevy::camera::visibility::VisibilitySystems;
use bevy::picking::events::PointerScroll;
use bevy::prelude::*;
use bevy::ui::UiSystems;
use bevy::ui_widgets::{ControlOrientation, Scrollbar, ScrollbarThumb};
use bevy::window::RequestRedraw;
use poker_unfolded::Seat;

use crate::art::{self, GOLD, GREY_LILAC, LILAC, NAVY, WHITE};
use crate::named::Control;
use crate::paint::{self, Parent, at};
use crate::play::{Shown, THE_END, Table};

/// The colours of a scrollbar on light paper: what lies still, and what moves.
pub const ON_PAPER: [Color; 2] = [Color::srgb_u8(0xe4, 0xdf, 0xf0), GREY_LILAC];
/// The same on a painted sheet.
const ON_A_SHEET: [Color; 2] = [Color::srgb_u8(0x48, 0x4b, 0x5c), GOLD];

/// What can be longer than its place, all of it text but for the faces. The table keeps how far each
/// is scrolled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LongText {
    /// A part of the Help sheet.
    Help(InHelp),
    /// Why a pot went where it did, in the action area. Before the first hand it is why somebody is
    /// unable to come, or that they have dozed off.
    Settled,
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
    /// The faces of everybody who takes a seat, in a row on its page in the hall.
    Faces,
    /// What leaves this computer, in the hall.
    Leaves,
    /// Why a member is unable to come, on their page in the hall.
    Absence,
    /// Why this member could not be woken, at their place or in their row.
    NotWoken(Seat),
}

/// The parts of the Help sheet that scroll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InHelp {
    /// The sentence beside the owner's five cards.
    YourHand,
    /// What stands on either side of the order of hands.
    Left,
    Right,
}

impl LongText {
    /// The height of a line, or the way from one face to the next. It is also how far one notch of
    /// the wheel moves it.
    pub const fn line(self) -> f32 {
        match self {
            LongText::Help(InHelp::YourHand) => 38.0,
            LongText::Help(_) => 42.0,
            LongText::Settled => 34.0,
            LongText::Result => 68.0,
            LongText::SoFar => 40.0,
            LongText::SoFarOnTheSheet => 60.0,
            LongText::Line(_) => 46.0,
            LongText::Introduction => 58.0,
            LongText::Faces => 184.0,
            LongText::Leaves => 40.0,
            LongText::Absence => 44.0,
            LongText::NotWoken(_) => 30.0,
        }
    }

    /// Which way it scrolls.
    const fn way(self) -> ControlOrientation {
        match self {
            LongText::Faces => ControlOrientation::Horizontal,
            _ => ControlOrientation::Vertical,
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
            LongText::Line(_) => ON_PAPER,
            LongText::Help(_) | LongText::Settled | LongText::NotWoken(_) => {
                [art::over(NAVY, WHITE, 0.12), LILAC]
            }
            _ => ON_A_SHEET,
        }
    }

    /// What a test calls the column and its scrollbar.
    pub fn names(self) -> [&'static str; 2] {
        match self {
            LongText::Help(InHelp::YourHand) => ["your hand in help", "your hand scrollbar"],
            LongText::Help(InHelp::Left) => ["left side of help", "left side scrollbar"],
            LongText::Help(InHelp::Right) => ["right side of help", "right side scrollbar"],
            LongText::Settled => ["settled", "settled scrollbar"],
            LongText::Result => ["result", "result scrollbar"],
            LongText::SoFar | LongText::SoFarOnTheSheet => ["so far", "so far scrollbar"],
            LongText::Line(_) => ["line", "line scrollbar"],
            LongText::Introduction => ["introduction", "introduction scrollbar"],
            LongText::Faces => ["faces", "faces scrollbar"],
            LongText::Leaves => ["what leaves", "what leaves scrollbar"],
            LongText::Absence => ["absence", "absence scrollbar"],
            LongText::NotWoken(_) => ["not woken", "not woken scrollbar"],
        }
    }
}

/// A column, and where its last layout left it scrolled to.
#[derive(Component)]
pub struct Column {
    which: LongText,
    laid: Option<f32>,
}

/// The part of a place or a size that lies this way.
fn along(way: ControlOrientation, of: Vec2) -> f32 {
    match way {
        ControlOrientation::Horizontal => of.x,
        ControlOrientation::Vertical => of.y,
    }
}

fn along_mut(way: ControlOrientation, of: &mut Vec2) -> &mut f32 {
    match way {
        ControlOrientation::Horizontal => &mut of.x,
        ControlOrientation::Vertical => &mut of.y,
    }
}

/// The scrollbar beside a column.
#[derive(Component)]
pub struct Bar {
    column: Entity,
    way: ControlOrientation,
}

pub type Area = (f32, f32, f32, f32);

/// What stands in a column keeps its height, and is not squeezed into what shows of it.
pub fn whole() -> Node {
    Node {
        flex_shrink: 0.0,
        ..default()
    }
}

/// Draws a column of what `fill` puts in it, and its scrollbar.
pub fn column(
    parent: &mut Parent,
    table: &Table,
    which: LongText,
    (x, y, width, height): Area,
    bar: Area,
    fill: impl FnOnce(&mut Parent),
) {
    let way = which.way();
    let (flex_direction, overflow) = match way {
        ControlOrientation::Horizontal => (FlexDirection::Row, Overflow::scroll_x()),
        ControlOrientation::Vertical => (FlexDirection::Column, Overflow::scroll_y()),
    };
    let shows = Node {
        flex_direction,
        overflow,
        ..at(x, y, width, height)
    };
    let mut place = Vec2::ZERO;
    *along_mut(which.way(), &mut place) = table.reading.place(which);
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
    self::bar(
        parent,
        (column, way),
        bar,
        which.thumb(),
        which.bar(),
        Control(bar_name),
    );
}

/// Draws the scrollbar of a column that goes this way: where it stands, the least length of the part
/// that moves, the colours of what lies still and of what moves, and what a test calls it.
pub fn bar(
    parent: &mut Parent,
    (column, way): (Entity, ControlOrientation),
    (x, y, width, height): Area,
    thumb: f32,
    [still, moves]: [Color; 2],
    name: Control,
) {
    let rounded = BorderRadius::all(px(width.min(height) / 2.0));
    let track = Node {
        border_radius: rounded,
        ..at(x, y, width, height)
    };
    parent
        .spawn((
            track,
            BackgroundColor(still),
            Scrollbar::new(column, way, thumb),
            name,
            Bar { column, way },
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
        });
}

pub fn add(app: &mut App) {
    app.add_observer(scroll);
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

/// Keeps where the owner has scrolled a column to, by the wheel or by the scrollbar, and puts a
/// column drawn again back there. Runs before the layout.
fn keep_the_place(
    mut columns: Query<(&mut ScrollPosition, &ComputedNode, &Column)>,
    mut table: ResMut<Table>,
) {
    for (mut place, node, column) in &mut columns {
        let which = column.which;
        let (now, kept) = (along(which.way(), place.0), table.reading.place(which));
        match column.laid {
            // Moved since it was laid out: the owner scrolled it.
            Some(laid) if laid != now => {
                let reading = &mut table.bypass_change_detection().reading;
                let at_the_end = which.grows() && now >= along(which.way(), paint::hidden(node));
                *reading.place_mut(which) = if at_the_end { THE_END } else { now };
            }
            _ if now != kept => *along_mut(which.way(), &mut place.0) = kept,
            _ => {}
        }
    }
}

/// Notes where the layout left each column. A column drawn anew is laid out before its words are
/// measured, which can bring it to its top. Once it can hold the kept place, it is drawn once
/// more to show it there.
fn laid_out(
    mut columns: Query<(&mut ScrollPosition, &ComputedNode, &mut Column)>,
    table: Res<Table>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    for (mut place, node, mut column) in &mut columns {
        let which = column.which;
        let kept = table.reading.place(which);
        let hidden = along(which.way(), paint::hidden(node));
        if which.grows() && kept > hidden {
            // It is laid out at its end, and the scrollbar takes hold of it there.
            *along_mut(which.way(), &mut place.0) = hidden;
        }
        let now = along(which.way(), place.0);
        column.laid = Some(now);
        if now != kept && kept <= hidden {
            redraw.write(RequestRedraw);
        }
    }
}

/// Scrolls a column by the wheel. It changes nothing else.
fn scroll(
    turned: On<PointerScroll>,
    mut columns: Query<(&mut ScrollPosition, &ComputedNode, &Column)>,
) {
    let Ok((mut position, node, column)) = columns.get_mut(turned.entity) else {
        return;
    };
    let which = column.which;
    let by = match which.way() {
        // A wheel that only turns up and down moves it too.
        ControlOrientation::Horizontal if turned.x != 0.0 => turned.x,
        _ => turned.y,
    };
    let hidden = along(which.way(), paint::hidden(node));
    let place = along_mut(which.way(), &mut position.0);
    *place = paint::scrolled(*place, hidden, turned.unit, by, which.line());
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
            .get(bar.column)
            .is_ok_and(|node| along(bar.way, node.content_size() - node.size()) > 1.0);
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
