//! What moves by itself: an evening goes on while the owner only watches, and the window sleeps in
//! between. It wakes when the next event is due, and draws nothing while none is and nothing moves.

use std::time::{Duration, Instant};

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, RequestRedraw};
use bevy::winit::{UpdateMode, WinitSettings};

use unfolded_tabletop::agent_transport::window_waker;

use crate::moving;
use crate::play::Table;
use crate::writing::put_the_fields;

/// The time since the window opened, read when it is asked for.
///
/// Bevy's own real time is when the last picture was drawn. In a window that has slept since
/// then, that is as long ago as it slept.
#[derive(Resource, Clone, Copy)]
pub enum Clock {
    Since(Instant),
    #[cfg(any(test, feature = "undrawn"))]
    At(Duration),
}

impl Default for Clock {
    fn default() -> Self {
        Self::Since(Instant::now())
    }
}

impl Clock {
    /// A clock that a test sets.
    #[cfg(any(test, feature = "undrawn"))]
    pub fn at(now: Duration) -> Self {
        Self::At(now)
    }

    pub fn now(&self) -> Duration {
        match self {
            Self::Since(opened) => opened.elapsed(),
            #[cfg(any(test, feature = "undrawn"))]
            Self::At(now) => *now,
        }
    }
}

/// Lets the evening run on to now. The table counts as changed only when something on show did.
pub fn go_on(mut table: ResMut<Table>, clock: Res<Clock>) {
    if table.bypass_change_detection().pass(clock.now()) {
        table.set_changed();
    }
}

/// Has the window sleep while nothing is due.
pub fn wake(app: &mut App) {
    app.insert_resource(sleeping(Duration::MAX));
    app.add_systems(
        Update,
        wake_when_due
            .after(moving::put)
            .after(crate::full_screen)
            .before(put_the_fields),
    );
}

/// Lets whoever plays the members wake the window when there is something to hear of them. Nobody
/// knows beforehand when an answer comes from a live member.
pub fn hang_the_bell(app: &mut App) {
    let bell = window_waker(app.world());
    if let Some(bell) = bell {
        app.world_mut().resource_mut::<Table>().rings(bell);
    }
}

fn sleeping(at_most: Duration) -> WinitSettings {
    WinitSettings {
        focused_mode: UpdateMode::reactive(at_most),
        unfocused_mode: UpdateMode::reactive_low_power(at_most),
    }
}

/// So near to an event the window draws frame after frame until the event has come. A wake can be
/// early by the time that a frame took before the wait was worked out.
const SOON: Duration = Duration::from_millis(50);

/// Sets how long the window sleeps when that changes: with the time of the next event, and with
/// the keyboard's coming or going, for which winit starts the wait again from its beginning. Every
/// other frame leaves the wait as it is. A new one would have the window draw once more, and then
/// again.
fn wake_when_due(
    table: Res<Table>,
    clock: Res<Clock>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut settings: ResMut<WinitSettings>,
    mut set_for: Local<(Option<Duration>, bool)>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let due = table.due();
    let left = due.map_or(Duration::MAX, |due| due.saturating_sub(clock.now()));
    if left < SOON {
        redraw.write(RequestRedraw);
    }
    if *set_for != (due, window.focused) {
        *set_for = (due, window.focused);
        *settings = sleeping(left);
    }
}
