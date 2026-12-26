//! A plain account of what the window has on show, for the native test: every line of words and
//! every control, with its rectangle in the window's own pixels. The window writes it to the
//! file that `--report` names, after each change of its layout, and never without that option. Its
//! first lines number the change, and say how much input the window has handled, where the pointer
//! is and whether the window has the keyboard. So input that changes nothing on show changes the
//! report too, and no report comes twice. Where the clock stands still until the test moves it,
//! they also say which time it shows and when the evening goes on by itself next, in milliseconds
//! since the window opened.
//!
//! The report comes before its picture. Once that is drawn, and no other follows it at once, the
//! same report is in a file beside it, whose name ends in `.drawn`. While the two differ, a picture
//! is still to come. The file beside it begins with a line such as `3 to 5`: the
//! first and the last picture so far that show the report, numbered since the window was last
//! resized. A held key has the same picture drawn again and again. Whoever reads the pixels needs
//! the numbers, because a picture that the window has handed over can still be on its way to the
//! screen.
//!
//! It is read from the laid-out nodes, so it says what was laid out and where. That the words
//! are really drawn there is for the pixels to show.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::{MouseButtonInput, MouseWheel};
use bevy::prelude::*;
use bevy::render::view::ExtractedWindow;
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};
use bevy::text::{EditableText, TextElement};
use bevy::ui::{CalculatedClip, ComputedStackIndex, UiGlobalTransform};
use bevy::window::{ExitSystems, RequestRedraw, WindowCloseRequested};
use bevy::winit::WinitSettings;

use crate::by_itself::Clock;
use crate::play::Table;

/// A part of the window that a test names.
#[derive(Component, Clone, Copy)]
pub struct Control(pub &'static str);

/// A sheet that hides what lies under it.
#[derive(Component)]
pub struct Covers;

#[derive(Resource)]
struct Report {
    file: PathBuf,
    /// The last report, under the number of its change.
    written: String,
    changes: usize,
    /// The input that the window has handled since it opened: each press and each release of a
    /// button of the mouse, each message of the wheel, and each release of a key. The press of a
    /// key is left out, because one that is composed into a letter in a field never arrives here.
    /// Whoever counts the release knows that the press before it was handled too.
    inputs: usize,
    /// Whether another picture follows that of the layout at hand at once.
    again: bool,
    /// The two lines of a clock that stands still, or nothing.
    clock: String,
}

/// The schedule after `Last`, which is the last of Bevy's own before the frame is drawn.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct Reporting;

pub fn add(app: &mut App, file: PathBuf) {
    app.insert_resource(Report {
        file,
        written: String::new(),
        changes: 0,
        inputs: 0,
        again: false,
        clock: String::new(),
    });
    // After all that can ask to draw again. When the window loses the keyboard, Bevy lets go of the
    // keys that were held. It does that after `ExitSystems`, so those count in the next frame.
    app.add_systems(Last, count_input.before(ExitSystems));
    // Bevy hands the window's settings on to winit in `Last` as well, by a system that it does not
    // make public. So the report is written in a schedule of its own, after that one.
    app.init_schedule(Reporting);
    let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
    order.insert_after(Last, Reporting);
    app.add_systems(Reporting, (note_a_new_wait, read_the_clock, write).chain());
    let drawing = app.sub_app_mut(RenderApp);
    drawing.init_resource::<Picture>();
    drawing.add_systems(ExtractSchedule, take_along);
    drawing.add_systems(Render, drawn.in_set(RenderSystems::Cleanup));
}

/// In the world that draws, the report of the picture being drawn, and the pictures that the window
/// has handed over since it was last resized.
#[derive(Resource, Default)]
struct Picture {
    report: String,
    /// The file that is to say so once the report is drawn.
    file: Option<PathBuf>,
    /// The size of the last picture that was handed over.
    size: UVec2,
    /// How many of that size have been handed over.
    handed_over: usize,
    /// The number of the first one that shows the report, or none while that is still to come.
    first: Option<usize>,
}

type Laid<'a> = (
    &'a ComputedNode,
    &'a UiGlobalTransform,
    &'a InheritedVisibility,
    Option<&'a CalculatedClip>,
    &'a ComputedStackIndex,
);

/// Counts the input that the window has now handled, and notes whether it draws again. Bevy goes on
/// drawing for as long as it keeps a request to draw or to close, which is more than one frame.
fn count_input(
    mut report: ResMut<Report>,
    mut keys: MessageReader<KeyboardInput>,
    mut buttons: MessageReader<MouseButtonInput>,
    mut wheel: MessageReader<MouseWheel>,
    to_draw: Res<Messages<RequestRedraw>>,
    to_close: Res<Messages<WindowCloseRequested>>,
) {
    let keys = keys.read().filter(|key| !key.state.is_pressed()).count();
    report.inputs += keys + buttons.read().count() + wheel.read().count();
    report.again = !(to_draw.is_empty() && to_close.is_empty());
}

/// When a frame has changed how long the window may sleep, Bevy draws once more, and nobody asks
/// for that. The keyboard that comes or goes changes it too. A window that sleeps has taken that up
/// before the frame, and one that draws goes on drawing then anyway, by `redrawn`.
fn note_a_new_wait(
    mut report: ResMut<Report>,
    settings: Res<WinitSettings>,
    window: Single<&Window>,
    mut before: Local<Option<WinitSettings>>,
) {
    let wait = |settings: &WinitSettings| settings.update_mode(window.focused);
    report.again |= before.as_ref().map(wait) != Some(wait(&settings));
    *before = Some(settings.clone());
}

fn read_the_clock(mut report: ResMut<Report>, clock: Res<Clock>, table: Res<Table>) {
    if clock.stands {
        let next = table.due().map(|due| due.as_millis().to_string());
        let next = next.unwrap_or_else(|| "never".to_owned());
        let now = clock.now().as_millis();
        report.clock = format!("clock\t0\t0\t0\t0\t{now}\nnext\t0\t0\t0\t0\t{next}\n");
    }
}

fn write(
    mut report: ResMut<Report>,
    window: Single<&Window>,
    controls: Query<(&Control, Laid<'static>)>,
    texts: Query<(Entity, Laid<'static>), With<Text>>,
    fields: Query<(&EditableText, Laid<'static>)>,
    sheets: Query<(&ComputedStackIndex, &ComputedNode, &UiGlobalTransform), With<Covers>>,
    mut spans: TextUiReader,
) {
    let pointer = window.physical_cursor_position().unwrap_or(Vec2::NEG_ONE);
    let mut found = format!(
        "window\t0\t0\t{}\t{}\t{}\ninputs\t0\t0\t0\t0\t{}\npointer\t{:.0}\t{:.0}\t0\t0\t\n\
         keyboard\t0\t0\t0\t0\t{}\n",
        window.physical_width(),
        window.physical_height(),
        window.scale_factor(),
        report.inputs,
        pointer.x,
        pointer.y,
        if window.focused { "here" } else { "elsewhere" },
    );
    found += &report.clock;
    let mut shown = Vec::new();
    let mut line = |kind: &str, (node, place, visible, clip, order): Laid, words: &str| {
        // The picture between hands is drawn smaller than it is laid out.
        let size = node.size() * place.to_scale_angle_translation().0;
        // What has scrolled out of its panel, or lies under a sheet, is laid out and not seen.
        let middle = place.translation;
        let cut = clip.is_some_and(|panels| !panels.contains_point(middle));
        let under = sheets
            .iter()
            .any(|(sheet, area, there)| order.0 < sheet.0 && area.contains_point(*there, middle));
        if !visible.get() || cut || under || size.x == 0.0 || size.y == 0.0 {
            return;
        }
        // A panel that scrolls cuts what lies across its edge, and only the part inside is seen.
        let seen = clip.map_or(Rect::from_center_size(middle, size), |panels| {
            seen(Rect::from_center_size(middle, size), panels)
        });
        let (corner, size) = (seen.min, seen.size());
        let words = words.replace(['\n', '\t'], " ");
        let written = format!(
            "{kind}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{words}",
            corner.x, corner.y, size.x, size.y
        );
        shown.push((corner.y.round() as i32, corner.x.round() as i32, written));
    };
    for (control, laid) in &controls {
        line("control", laid, control.0);
    }
    for (entity, laid) in &texts {
        let words = spans.iter(entity).map(|(_, _, part)| match part {
            TextElement::Text { text, .. } => text,
            _ => "",
        });
        let words: String = words.collect();
        line("text", laid, &words);
    }
    // An empty field shows no words, and what stands in it while it is empty is a line of its own.
    for (field, laid) in &fields {
        let value = field.value().to_string();
        if !value.is_empty() {
            line("field", laid, &value);
        }
    }
    // The order in which entities are found can differ from one run to the next. The report's
    // is the order of reading, from the top and from the left, so that the same screen gives the
    // same report.
    shown.sort();
    for (_, _, shown) in shown {
        let _ = writeln!(found, "{shown}");
    }
    let last = report.written.split_once('\n');
    if last.is_some_and(|(_, last)| last == found) {
        return;
    }
    // Focus that goes and comes back would otherwise give the same report again, and the picture
    // from before it left would pass for the one still to come.
    report.changes += 1;
    report.written = format!("change\t0\t0\t0\t0\t{}\n{found}", report.changes);
    keep(&report.file, &report.written);
}

/// Takes the report along with the layout that is about to be drawn, unless another picture
/// follows it at once.
fn take_along(report: Extract<Res<Report>>, mut picture: ResMut<Picture>) {
    if report.again {
        (picture.file, picture.first) = (None, None);
        return;
    }
    if picture.report != report.written {
        picture.report.clone_from(&report.written);
        picture.first = None;
    }
    picture.file = Some(report.file.with_added_extension("drawn"));
}

/// Counts the picture that was just handed over, and writes the report again, beside itself, under
/// the pictures that show it.
fn drawn(mut picture: ResMut<Picture>, windows: Query<&ExtractedWindow>) {
    // Handing a picture over takes it from the window, and leaves the view that it was drawn in.
    let was_handed_over = |window: &&ExtractedWindow| {
        window.swap_chain_texture_view.is_some() && window.swap_chain_texture.is_none()
    };
    let Some(window) = windows.iter().find(was_handed_over) else {
        return;
    };
    let size = UVec2::new(window.physical_width, window.physical_height);
    if picture.size != size {
        (picture.size, picture.handed_over, picture.first) = (size, 0, None);
    }
    picture.handed_over += 1;
    if let Some(file) = picture.file.take() {
        let last = picture.handed_over;
        let first = *picture.first.get_or_insert(last);
        let pictures = format!("pictures\t0\t0\t0\t0\t{first} to {last}\n");
        keep(&file, &(pictures + &picture.report));
    }
}

/// Written beside the file and moved into its place, so that a reader never sees half of it.
fn keep(file: &Path, report: &str) {
    let half = file.with_added_extension("half");
    let kept = std::fs::write(&half, report).and_then(|()| std::fs::rename(&half, file));
    if let Err(error) = kept {
        error!("the report cannot be written: {error}");
    }
}

/// The part of `area` inside every panel that clips it.
fn seen(area: Rect, clip: &CalculatedClip) -> Rect {
    let panels = clip.rects().unwrap_or_default();
    panels.iter().fold(area, |area, panel| {
        let inward = panel.world_to_clip_local;
        let local = Rect::from_corners(
            inward.transform_point2(area.min),
            inward.transform_point2(area.max),
        );
        let local = local.intersect(panel.rect);
        let outward = inward.inverse();
        Rect::from_corners(
            outward.transform_point2(local.min),
            outward.transform_point2(local.max),
        )
    })
}
