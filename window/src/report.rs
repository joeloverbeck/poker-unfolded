//! A plain account of what the window has on show, for the native test: every line of words and
//! every control, with its rectangle in the window's own pixels. The window writes it to the
//! file that `--report` names, after each change of its layout, and never otherwise.
//!
//! It is read from the laid-out nodes, so it says what was laid out and where. That the words
//! are really drawn there is for the pixels to show.

use std::fmt::Write;
use std::path::PathBuf;

use bevy::prelude::*;
use bevy::text::{EditableText, TextElement};
use bevy::ui::{CalculatedClip, ComputedStackIndex, UiGlobalTransform, UiSystems};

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
}

pub fn add(app: &mut App, file: PathBuf) {
    let written = String::new();
    app.insert_resource(Report { file, written });
    app.add_systems(PostUpdate, write.after(UiSystems::PostLayout));
}

type Laid<'a> = (
    &'a ComputedNode,
    &'a UiGlobalTransform,
    &'a InheritedVisibility,
    Option<&'a CalculatedClip>,
    &'a ComputedStackIndex,
);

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
        "window\t0\t0\t{}\t{}\t{}\n",
        window.physical_width(),
        window.physical_height(),
        window.scale_factor()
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
    // Written beside the file and moved into its place, so that a reader never sees half of it.
    let half = report.file.with_extension("half");
    let kept = std::fs::write(&half, &found).and_then(|()| std::fs::rename(&half, &report.file));
    if let Err(error) = kept {
        error!("the report cannot be written: {error}");
    }
    report.written = found;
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
