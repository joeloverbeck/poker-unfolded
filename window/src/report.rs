//! A plain account of what the window has on show, for the native test: every line of words and
//! every control, with its rectangle in the window's own pixels. The window writes it to the
//! file that `--report` names, after each change of its layout, and never without that option. A
//! line also counts the input that the window has handled, so input that changes nothing on show
//! changes the report too.
//!
//! The report comes before its picture. Once that is drawn, and the window has not asked to draw
//! again, the same words are in a file beside it, whose name ends in `.drawn`: while the two
//! differ, a picture is still to come.
//!
//! It is read from the laid-out nodes, so it says what was laid out and where. That the words
//! are really drawn there is for the pixels to show.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::{MouseButtonInput, MouseWheel};
use bevy::prelude::*;
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};
use bevy::text::{EditableText, TextElement};
use bevy::ui::{CalculatedClip, ComputedStackIndex, UiGlobalTransform};
use bevy::window::RequestRedraw;

/// A part of the window that a test names.
#[derive(Component, Clone, Copy)]
pub struct Control(pub &'static str);

/// A sheet that hides what lies under it.
#[derive(Component)]
pub struct Covers;

#[derive(Resource)]
struct Report {
    file: PathBuf,
    written: String,
    /// The input that the window has handled since it opened: each press and each release of a
    /// key or a button of the mouse, without the repeats of a held key, and each message of the
    /// wheel. A press of a key that is composed into a letter in a field never arrives here.
    inputs: usize,
    /// Whether the window has asked to draw again after the layout at hand.
    again: bool,
}

pub fn add(app: &mut App, file: PathBuf) {
    app.insert_resource(Report {
        file,
        written: String::new(),
        inputs: 0,
        again: false,
    });
    // After all that can ask to draw again.
    app.add_systems(Last, (count_input, write).chain());
    let drawing = app.sub_app_mut(RenderApp);
    drawing.init_resource::<Picture>();
    drawing.add_systems(ExtractSchedule, take_along);
    drawing.add_systems(Render, drawn.in_set(RenderSystems::Cleanup));
}

/// In the world that draws, the report of the picture being drawn, and the file that is to say so
/// once it is.
#[derive(Resource, Default)]
struct Picture {
    report: String,
    file: Option<PathBuf>,
}

type Laid<'a> = (
    &'a ComputedNode,
    &'a UiGlobalTransform,
    &'a InheritedVisibility,
    Option<&'a CalculatedClip>,
    &'a ComputedStackIndex,
);

/// Counts the input that the window has now handled, and notes whether it draws again.
fn count_input(
    mut report: ResMut<Report>,
    mut keys: MessageReader<KeyboardInput>,
    mut buttons: MessageReader<MouseButtonInput>,
    mut wheel: MessageReader<MouseWheel>,
    mut again: MessageReader<RequestRedraw>,
) {
    let keys = keys.read().filter(|key| !key.repeat).count();
    report.inputs += keys + buttons.read().count() + wheel.read().count();
    report.again = again.read().count() > 0;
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
    let mut found = format!(
        "window\t0\t0\t{}\t{}\t{}\ninputs\t0\t0\t0\t0\t{}\n",
        window.physical_width(),
        window.physical_height(),
        window.scale_factor(),
        report.inputs
    );
    let mut shown = Vec::new();
    let mut line = |kind: &str, (node, place, visible, clip, order): Laid, words: &str| {
        let size = node.size();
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
    if found == report.written {
        return;
    }
    keep(&report.file, &found);
    report.written = found;
}

/// Takes the report along with the layout that is about to be drawn, unless another picture
/// follows it at once.
fn take_along(report: Extract<Res<Report>>, mut picture: ResMut<Picture>) {
    if !report.again && picture.report != report.written {
        picture.report.clone_from(&report.written);
        picture.file = Some(report.file.with_added_extension("drawn"));
    }
}

/// Writes the report again, beside itself, once its picture is drawn.
fn drawn(mut picture: ResMut<Picture>) {
    if let Some(file) = picture.file.take() {
        keep(&file, &picture.report);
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
