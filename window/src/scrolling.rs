//! A column that scrolls when it holds more than shows, with a scrollbar beside it only then. The
//! wheel and the scrollbar move it, and it keeps its place while the table is drawn again.

use bevy::camera::visibility::VisibilitySystems;
use bevy::picking::events::PointerScroll;
use bevy::prelude::*;
use bevy::ui::UiSystems;
use bevy::ui_widgets::{ControlOrientation, Scrollbar, ScrollbarThumb};
use bevy::window::RequestRedraw;

use crate::art::{self, LILAC, NAVY, WHITE};
use crate::paint::{self, Parent, at};
use crate::play::Table;
use crate::report::Control;

/// The texts that can be longer than their place. The table keeps how far each is scrolled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LongText {
    /// Help's left column.
    Help,
    /// Why a pot went where it did, in the action area.
    Settled,
    /// How a hand or the evening came out, on the sheet.
    Result,
}

impl LongText {
    /// The height of a line, which is also how far one notch of the wheel moves it.
    pub const fn line(self) -> f32 {
        match self {
            LongText::Help => 42.0,
            LongText::Settled => 34.0,
            LongText::Result => 68.0,
        }
    }

    /// What a test calls the column and its scrollbar.
    fn names(self) -> [&'static str; 2] {
        match self {
            LongText::Help => ["your hand in help", "help scrollbar"],
            LongText::Settled => ["settled", "settled scrollbar"],
            LongText::Result => ["result", "result scrollbar"],
        }
    }
}

/// A column, and where its last layout left it scrolled to.
#[derive(Component)]
pub struct Column {
    which: LongText,
    laid: Option<f32>,
}

/// The scrollbar beside a column.
#[derive(Component)]
pub struct Bar(LongText);

type Area = (f32, f32, f32, f32);

/// Draws a column of what `fill` puts in it, and its scrollbar.
pub fn column(
    parent: &mut Parent,
    table: &Table,
    which: LongText,
    (x, y, width, height): Area,
    bar: Area,
    fill: impl FnOnce(&mut Parent),
) {
    let shows = Node {
        flex_direction: FlexDirection::Column,
        overflow: Overflow::scroll_y(),
        ..at(x, y, width, height)
    };
    let [name, bar_name] = which.names();
    let column = parent
        .spawn((
            shows,
            ScrollPosition(Vec2::new(0.0, table.reading.place(which))),
            Pickable::default(),
            Control(name),
            Column { which, laid: None },
        ))
        .with_children(fill)
        .id();
    let (x, y, width, height) = bar;
    let rounded = BorderRadius::all(px(width / 2.0));
    let track = Node {
        border_radius: rounded,
        ..at(x, y, width, height)
    };
    parent
        .spawn((
            track,
            BackgroundColor(art::over(NAVY, WHITE, 0.12)),
            Scrollbar::new(column, ControlOrientation::Vertical, 64.0),
            Control(bar_name),
            Bar(which),
            Visibility::Hidden,
        ))
        .with_children(|track| {
            track.spawn((
                ScrollbarThumb {
                    border_radius: rounded,
                    ..default()
                },
                BackgroundColor(LILAC),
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
fn keep_the_place(mut columns: Query<(&mut ScrollPosition, &Column)>, mut table: ResMut<Table>) {
    for (mut place, column) in &mut columns {
        let kept = table.reading.place(column.which);
        match column.laid {
            // Moved since it was laid out: the owner scrolled it.
            Some(laid) if laid != place.y => {
                let reading = &mut table.bypass_change_detection().reading;
                *reading.place_mut(column.which) = place.y;
            }
            _ if place.y != kept => place.y = kept,
            _ => {}
        }
    }
}

/// Notes where the layout left each column. A column drawn anew is laid out before its words are
/// measured, which can bring it to its top. Once it can hold the kept place, it is drawn once
/// more to show it there.
fn laid_out(
    mut columns: Query<(&ScrollPosition, &ComputedNode, &mut Column)>,
    table: Res<Table>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    for (place, node, mut column) in &mut columns {
        column.laid = Some(place.y);
        let kept = table.reading.place(column.which);
        if place.y != kept && kept <= paint::hidden(node) {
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
    position.y = paint::scrolled(position.y, node, &turned, column.which.line());
}

/// Shows a scrollbar only while its column holds more than shows. It is known once the column
/// is laid out, so the window is drawn once more when it changes.
pub fn show_the_scrollbar(
    columns: Query<(&ComputedNode, &Column)>,
    mut bars: Query<(&mut Visibility, &Bar)>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    for (mut seen, bar) in &mut bars {
        let column = columns.iter().find(|(_, column)| column.which == bar.0);
        let more = column.is_some_and(|(node, _)| node.content_size().y > node.size().y + 1.0);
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
