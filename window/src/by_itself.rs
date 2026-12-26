//! What moves by itself: an evening goes on while the owner only watches, and the window sleeps in
//! between. It wakes when the next event is due, and draws nothing while none is.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, RequestRedraw};
use bevy::winit::{EventLoopProxyWrapper, UpdateMode, WinitSettings, WinitUserEvent};

use crate::play::Table;
use crate::writing::put_the_fields;

/// The time since the window opened, read when it is asked for.
///
/// Bevy's own real time is when the last picture was drawn. In a window that has slept since
/// then, that is as long ago as it slept.
#[derive(Resource)]
pub struct Clock {
    now: Box<dyn Fn() -> Duration + Send + Sync>,
    /// Whether it stands still until somebody moves it. No waiting makes anything due by it.
    pub stands: bool,
}

impl Default for Clock {
    fn default() -> Self {
        let opened = Instant::now();
        Clock {
            now: Box::new(move || opened.elapsed()),
            stands: false,
        }
    }
}

impl Clock {
    /// A clock that a test sets.
    #[cfg(test)]
    pub fn at(now: Duration) -> Self {
        Clock {
            now: Box::new(move || now),
            stands: true,
        }
    }

    pub fn now(&self) -> Duration {
        (self.now)()
    }
}

/// Has the window go by a clock that stands still until the next of `times` comes, and then shows
/// that one, to the millisecond. This wakes the window, as an event does that is due.
pub fn go_by(app: &mut App, times: impl Iterator<Item = Duration> + Send + 'static) {
    let shown = Arc::new(AtomicU64::new(0));
    let clock = shown.clone();
    app.insert_resource(Clock {
        now: Box::new(move || Duration::from_millis(clock.load(Ordering::SeqCst))),
        stands: true,
    });
    let window = app.world().resource::<EventLoopProxyWrapper>();
    let window = (**window).clone();
    std::thread::spawn(move || {
        for time in times {
            shown.store(time.as_millis() as u64, Ordering::SeqCst);
            if window.send_event(WinitUserEvent::WakeUp).is_err() {
                return; // The window has closed.
            }
        }
    });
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
            .after(go_on)
            .after(crate::redrawn)
            .after(crate::full_screen)
            .before(put_the_fields),
    );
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
    let mut left = due.map_or(Duration::MAX, |due| due.saturating_sub(clock.now()));
    if clock.stands && !left.is_zero() {
        left = Duration::MAX;
    }
    if left < SOON {
        redraw.write(RequestRedraw);
    }
    if *set_for != (due, window.focused) {
        *set_for = (due, window.focused);
        *settings = sleeping(left);
    }
}
