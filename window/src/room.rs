//! The two sounds heard from the hall on. The sound device keeps its own time, even
//! while the window sleeps. All it takes from the window is how loud to play.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

#[derive(Resource, Default)]
pub struct Room(Arc<AtomicU8>);

pub fn add(app: &mut App) {
    // Send even a last click on the horn before the setting is written to disk.
    app.init_resource::<Room>()
        .add_systems(Last, (send, crate::horn::keep).chain());
}

// Neither value is on the 6–100 scale. A single atomic read gives the sound
// callback the whole decision, even if mute and the level change together.
const SILENT: u8 = 0;
const FADE: u8 = 1;

fn send(
    room: Res<Room>,
    horn: Res<crate::horn::Horn>,
    table: Res<crate::Table>,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    let level = match horn.audible_level() {
        None => SILENT,
        Some(_) if !window.focused => SILENT,
        Some(_) if table.paused => FADE,
        Some(level) => level,
    };
    room.0.store(level, Ordering::Relaxed);
}

impl Room {
    pub fn mixer(&self) -> Mixer {
        Mixer {
            level: self.0.clone(),
            gain: 0.,
            last: SILENT,
            step: 0.,
            left: 0,
            stove: Sound::new(include_bytes!("../sounds/01-stove-B-1.wav"), 0.62, -0.24),
            wind: Sound::new(include_bytes!("../sounds/02-wind-C-1.wav"), 0.54, -0.32),
        }
    }
}

/// The lifetime of the window. Closing a slow or broken device must never hold up exit.
#[derive(Resource)]
struct Listening {
    _until_closed: mpsc::Sender<()>,
}

/// Only the native program opens a device. Losing it, or having none, leaves play alone.
pub fn open(app: &mut App) {
    let mut room = app.world().resource::<Room>().mixer();
    let (until_closed, closed) = mpsc::channel();
    app.insert_resource(Listening {
        _until_closed: until_closed,
    });
    let _ = std::thread::Builder::new()
        .name("card room".into())
        .spawn(move || {
            let Some(device) = cpal::default_host().default_output_device() else {
                return;
            };
            let config = cpal::StreamConfig {
                sample_rate: 48000,
                channels: 2,
                buffer_size: cpal::BufferSize::Fixed(512),
            };
            let stream = device.build_output_stream(
                config,
                move |out: &mut [f32], _| room.play(out),
                |_| {},
                None,
            );
            if let Ok(stream) = stream
                && stream.play().is_ok()
            {
                let _ = closed.recv();
            }
        });
}

/// The study used these two fixed mono 48 kHz signed 16-bit WAVs. The right ear
/// hears a little less and a few samples later, including across the join.
struct Sound {
    pcm: &'static [u8],
    at: usize,
    gain: [f32; 2],
    delay: usize,
}

impl Sound {
    fn new(wav: &'static [u8], gain: f32, pan: f32) -> Self {
        Self {
            pcm: &wav[44..],
            at: 0,
            gain: [(1.0 - pan).sqrt(), (1.0 + pan).sqrt()].map(|g| g * gain / 32768.0),
            delay: 2 * (48000.0 * 0.00031 * pan.abs()).round() as usize,
        }
    }

    fn next(&mut self) -> [f32; 2] {
        let sample = |i: usize| i16::from_le_bytes([self.pcm[i], self.pcm[i + 1]]) as f32;
        let right = (self.at + self.pcm.len() - self.delay) % self.pcm.len();
        let pair = [sample(self.at) * self.gain[0], sample(right) * self.gain[1]];
        self.at = (self.at + 2) % self.pcm.len();
        pair
    }
}

pub struct Mixer {
    level: Arc<AtomicU8>,
    gain: f32,
    last: u8,
    step: f32,
    left: usize,
    stove: Sound,
    wind: Sound,
}

impl Mixer {
    pub fn play(&mut self, output: &mut [f32]) {
        let level = self.level.load(Ordering::Relaxed);
        if level == SILENT {
            self.last = SILENT;
            self.gain = 0.;
            output.fill(0.);
            return;
        }
        if level != self.last {
            // Straight in dB from -18 at 6 to unity at 100. Fade for 150 ms
            // on Pause. Smooth an ordinary change over just 4 ms to avoid a click.
            let target = if level == FADE {
                0.
            } else {
                10_f32.powf((level as f32 - 100.) * 18. / (94. * 20.))
            };
            self.left = if level == FADE { 7200 } else { 192 };
            self.step = (target - self.gain) / self.left as f32;
            self.last = level;
        }
        for [left, right] in output.as_chunks_mut::<2>().0 {
            if self.left > 0 {
                self.gain += self.step;
                self.left -= 1;
            } else if level == FADE {
                self.gain = 0.;
            }
            let [a, b] = self.stove.next();
            let [c, d] = self.wind.next();
            *left = (a + c) * self.gain;
            *right = (b + d) * self.gain;
        }
    }
}
