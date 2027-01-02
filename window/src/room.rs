//! The room heard from the hall on. The sound device keeps its own time, even
//! while the window sleeps.

mod company;
mod hand;
mod house;

use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use crate::by_itself::Clock;
use crate::moving::CardMove;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

#[derive(Resource, Default)]
pub struct Room(Arc<Mutex<Output>>);

enum Cue {
    Card(CardMove),
    Pot(f32),
    Stack(f32),
    Check(f32),
    Slide,
    Paper,
    Signal(Signal),
}

/// Only these reach the owner in another window.
enum Signal {
    Line(f32),
    Decision,
}

#[derive(Default)]
struct Output {
    level: u8,
    interrupted: bool,
    cards_cut_short: bool,
    focused: bool,
    went_away: bool,
    clock: Clock,
    movements: Vec<(Duration, company::Movement)>,
    play: Vec<(Duration, Cue)>,
    moving: Option<poker_unfolded::Moment>,
    slide: Option<f32>,
}

pub fn add(app: &mut App) {
    // Follow this picture, including the horn and action controls. A reply
    // accepted after layout clears the balloon in the next picture.
    app.init_resource::<Room>()
        .add_systems(Update, send.after(crate::set_the_field))
        .add_systems(Last, crate::horn::keep);
}

// Neither value is on the 6–100 scale.
const SILENT: u8 = 0;
const FADE: u8 = 1;
const FRESH: Duration = Duration::from_millis(100);

fn send(
    room: Res<Room>,
    horn: Res<crate::horn::Horn>,
    (table, moving, sheets): (
        Res<crate::Table>,
        Res<crate::moving::Moving>,
        Res<crate::opening::Sheets>,
    ),
    (window, mut focus): (
        Single<&Window, With<PrimaryWindow>>,
        MessageReader<bevy::window::WindowFocused>,
    ),
    (mut company, mut hand): (Local<company::Company>, Local<hand::Hand>),
    clock: Res<Clock>,
    (arriving, going): (Res<crate::arriving::Arriving>, Res<crate::going::Going>),
) {
    let level = match horn.audible_level() {
        None => SILENT,
        Some(_) if table.paused => FADE,
        Some(level) => level,
    };
    // See the change even in silence. Coming back cannot repeat it.
    // Arrivals can come behind Pause, or while the last picture of the hall
    // still hides the table. Watch until the first hand is dealt.
    let movement = if !going.hall_covers_table && (table.is_changed() || table.is_arriving()) {
        company.shown(&table)
    } else {
        None
    };
    // Both events can arrive together, with the window already focused again.
    let went_away = focus.read().filter(|event| !event.focused).count() > 0;
    let now = clock.now();
    let motion = moving.underway(now);
    let mut play = hand.shown(&table, motion, moving.just_landed());
    for &(at, card) in &moving.card_moves {
        // A landing is a single contact. Do not play it long after the
        // pack came to rest if the whole board has already arrived.
        if !matches!(card, CardMove::Settle(_)) || now.saturating_sub(at) < FRESH {
            play.push(Cue::Card(card));
        }
    }
    for _ in 0..sheets.turns {
        play.push(Cue::Paper);
    }
    let mut output = room.0.lock().unwrap();
    output.clock = *clock;
    output.level = level;
    output.slide = hand.slide;
    output.focused = window.focused;
    if went_away || !window.focused {
        output.went_away = true;
        output.movements.clear();
        output.play.retain(|(_, cue)| matches!(cue, Cue::Signal(_)));
    }
    if level <= FADE {
        output.interrupted = true;
        output.movements.clear();
        output.play.clear();
    } else {
        // A press can finish a shower before the speakers have taken its
        // first contact. The following action can already be on show.
        let in_flight = motion.and(hand.moment);
        let cut_short =
            output.moving.is_some() && in_flight != output.moving && moving.just_landed().is_none();
        output.moving = in_flight;
        output.cards_cut_short |= moving.cards_cut_short;
        output.play.retain(|(at, cue)| {
            now.saturating_sub(*at) < FRESH
                && !(moving.cards_cut_short && matches!(cue, Cue::Card(_)))
                && !(cut_short && matches!(cue, Cue::Pot(_) | Cue::Stack(_) | Cue::Slide))
        });
        output.play.extend(
            play.into_iter()
                .filter(|cue| window.focused || matches!(cue, Cue::Signal(_)))
                .map(|cue| (now, cue)),
        );
        // A click can finish the light on a frame before the device has
        // asked for a single sample. Keep the next movement independent.
        output.movements.retain(|(at, movement)| {
            now.saturating_sub(*at) < FRESH
                && movement
                    .hall_arrival
                    .is_none_or(|seat| arriving.still_lit(seat, now))
        });
        if window.focused
            && let Some(movement) = movement
        {
            output.movements.push((now, movement));
        }
    }
}

impl Room {
    pub fn mixer(&self, seed: u64) -> Mixer {
        Mixer {
            house: house::House::new(seed),
            output: self.0.clone(),
            gain: 0.,
            last: SILENT,
            hear_room: false,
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
    // The sound of the house never draws from the deal or the members.
    let seed = unfolded_random::fresh_seed().unwrap_or_default();
    let mut room = app.world().resource::<Room>().mixer(seed);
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

/// The selected mono 48 kHz signed 16-bit WAVs. The farther ear hears a little
/// less and a few samples later, including across the join of each loop.
struct Sound {
    pcm: &'static [u8],
    at: usize,
    gain: [f32; 2],
    delay: [usize; 2],
}

impl Sound {
    fn gains(gain: f32, pan: f32) -> [f32; 2] {
        [(1.0 - pan).sqrt(), (1.0 + pan).sqrt()].map(|g| g * gain / 32768.0)
    }

    fn new(wav: &'static [u8], gain: f32, pan: f32) -> Self {
        let delay = 2 * (48000.0 * 0.00031 * pan.abs()).round() as usize;
        Self {
            pcm: &wav[44..],
            at: 0,
            gain: Self::gains(gain, pan),
            delay: if pan > 0. { [delay, 0] } else { [0, delay] },
        }
    }

    fn next(&mut self) -> [f32; 2] {
        let sample = |i: usize| i16::from_le_bytes([self.pcm[i], self.pcm[i + 1]]) as f32;
        let [left, right] = self.delay.map(|delay| {
            self.at
                .checked_sub(delay)
                .unwrap_or_else(|| self.pcm.len() + self.at - delay)
        });
        let pair = [sample(left) * self.gain[0], sample(right) * self.gain[1]];
        self.at = (self.at + 2) % self.pcm.len();
        pair
    }
}

pub struct Mixer {
    house: house::House,
    output: Arc<Mutex<Output>>,
    gain: f32,
    last: u8,
    hear_room: bool,
    step: f32,
    left: usize,
    stove: Sound,
    wind: Sound,
}

#[cfg(test)]
#[derive(Debug, PartialEq)]
pub struct Start {
    pub sound: &'static str,
    pub take: usize,
    pub gain: f32,
    pub pan: f32,
}

impl Mixer {
    /// What started in the samples sent to this listening destination.
    #[cfg(test)]
    pub fn starts(&mut self) -> Vec<Start> {
        std::mem::take(&mut self.house.starts)
    }

    pub fn play(&mut self, output: &mut [f32]) {
        // Never wait on the window in the sound callback. A device that has
        // stalled must not play an old entrance as it comes back.
        let mut level = self.last;
        if let Ok(mut sent) = self.output.try_lock() {
            level = sent.level;
            if sent.went_away {
                self.house.silence_room();
                self.hear_room = false;
                sent.went_away = false;
            }
            if sent.interrupted && level != FADE {
                self.house.silence();
                sent.interrupted = false;
            }
            let now = sent.clock.now();
            let slide = sent.slide;
            if level != FADE {
                self.hear_room = sent.focused;
                self.house.follow(slide);
                if std::mem::take(&mut sent.cards_cut_short) {
                    self.house.finish_cards();
                }
            }
            for (at, cue) in sent.play.drain(..) {
                if now.saturating_sub(at) < FRESH {
                    self.house.play(cue, slide);
                }
            }
            for (at, movement) in sent.movements.drain(..) {
                if now.saturating_sub(at) < FRESH {
                    self.house.movement(movement);
                }
            }
        }
        if level == SILENT {
            self.house.silence();
            self.house.pass(output.len() / 2, false);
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
                if self.left == 0 && level == FADE {
                    self.gain = 0.;
                    self.house.silence();
                }
            }
            let [mut l, mut r] = self.house.next(self.hear_room && level != FADE);
            if self.hear_room {
                let [a, b] = self.stove.next();
                let [c, d] = self.wind.next();
                l += a + c;
                r += b + d;
            }
            *left = l * self.gain;
            *right = r * self.gain;
        }
    }
}
