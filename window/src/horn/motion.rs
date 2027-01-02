//! Interrupted movements start at the position on show, including when the
//! pointer turns back during the delay before the next wave would move.

use std::time::Duration;

use crate::moving::{in_and_out, ms, part};

use super::{Grip, Volume};

#[derive(Clone, Copy, Default)]
struct Slide {
    from: f32,
    to: f32,
    start: Duration,
    end: Duration,
    crest: Option<(Duration, f32)>,
}

impl Slide {
    fn still(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            ..Self::default()
        }
    }

    fn at(self, now: Duration) -> f32 {
        if now >= self.end {
            return self.to;
        }
        if now <= self.start {
            return self.from;
        }
        let along = |from: f32, to: f32, start, end| {
            from + (to - from) * in_and_out(part(now - start, end - start))
        };
        match self.crest {
            Some((top, high)) if now < top => along(self.from, high, self.start, top),
            Some((top, high)) => along(high, self.to, top, self.end),
            None => along(self.from, self.to, self.start, self.end),
        }
    }

    fn go(&mut self, now: Duration, delay: u64, length: u64, to: f32) {
        let start = now + ms(delay);
        *self = Self {
            from: self.at(now),
            to,
            start,
            end: start + ms(length),
            crest: None,
        };
    }

    /// A step while the sock is coming out changes where the gold will finish,
    /// keeping the delay of a wave that has not yet started to fill.
    fn turn(&mut self, now: Duration, to: f32) {
        self.from = self.at(now);
        self.start = self.start.max(now);
        self.to = to;
    }

    fn bounce(&mut self, now: Duration, delay: u64, length: u64, high: f32) {
        self.go(now, delay, length, 0.);
        self.crest = Some((self.start + ms(length / 3), high));
    }
}

#[derive(Default)]
pub(super) struct Wave {
    open: Slide,
    swell: Slide,
    ripple: Slide,
    gold: Slide,
}

impl Wave {
    pub fn shape(&self, now: Duration, width: f32, scale: f32) -> (f32, f32, f32) {
        let out = self.open.at(now);
        let x = width * out + self.ripple.at(now);
        let size = (1. + (scale - 1.) * out) * (1. + self.swell.at(now));
        (x, size, self.gold.at(now))
    }

    fn end(&self) -> Duration {
        self.open
            .end
            .max(self.swell.end)
            .max(self.ripple.end)
            .max(self.gold.end)
    }
}

#[derive(Default)]
pub(super) struct Motion {
    pub waves: [Wave; 3],
    lift: Slide,
    press: Slide,
    give: Slide,
    sock: Slide,
}

impl Motion {
    pub fn new(volume: Volume) -> Self {
        let mut motion = Self {
            sock: Slide::still(if volume.muted { 1. } else { 0. }),
            ..Self::default()
        };
        for (i, wave) in motion.waves.iter_mut().enumerate() {
            wave.gold = Slide::still(volume.gold(i));
        }
        motion
    }

    pub fn moving(&self, now: Duration) -> bool {
        let horn = self
            .lift
            .end
            .max(self.press.end)
            .max(self.give.end)
            .max(self.sock.end);
        horn > now || self.waves.iter().any(|wave| wave.end() > now)
    }

    pub fn body(&self, now: Duration) -> (f32, f32, f32, f32) {
        let up = self.lift.at(now);
        let down = self.press.at(now);
        (
            self.give.at(now),
            2.5 * down - 4. * up,
            1. + 0.03 * up - 0.05 * down,
            self.sock.at(now),
        )
    }

    pub fn point(&mut self, now: Duration, open: bool, over: Option<Grip>) {
        let up = if over == Some(Grip::Horn) { 1. } else { 0. };
        if self.lift.to != up {
            self.lift.go(now, 0, 300, up);
        }
        if open == (self.waves[0].open.to == 1.) {
            return;
        }
        for (i, wave) in self.waves.iter_mut().enumerate() {
            let i = i as u64;
            if open {
                wave.open.go(now, 20 * i, 320, 1.);
                wave.swell.bounce(now, 170 + 75 * i, 230, 0.05);
            } else {
                wave.open.go(now, 30 * (2 - i), 200, 0.);
                wave.swell.go(now, 0, 160, 0.);
            }
        }
    }

    pub fn press(&mut self, now: Duration) {
        self.press.bounce(now, 0, 300, 1.);
    }

    pub fn change(&mut self, now: Duration, before: Volume, volume: Volume, wheel: Option<i32>) {
        let toggled = before.muted != volume.muted;
        if toggled {
            if volume.muted {
                self.sock.go(now, 60, 260, 1.);
                self.give.bounce(now, 200, 480, -4.);
            } else {
                self.sock.go(now, 0, 200, 0.);
                self.give.go(now, 0, 200, 0.);
            }
        }
        let louder = wheel.map_or(volume.level > before.level, |steps| steps > 0);
        let end = matches!(volume.level, 6 | 100);
        let ripple = !volume.muted && (wheel.is_some() || (end && before.level != volume.level));
        if ripple && louder {
            self.give.bounce(now, 0, 360, -1.5);
        }
        for (i, wave) in self.waves.iter_mut().enumerate() {
            let gold = volume.gold(i);
            let order = i as u64;
            if toggled {
                if volume.muted {
                    wave.gold.go(now, 50 * (2 - order), 260, 0.);
                } else {
                    wave.gold.go(now, 70 * order, 440, gold);
                }
            } else if gold != before.gold(i) {
                if wheel.is_some() && now < wave.gold.end {
                    wave.gold.turn(now, gold);
                } else {
                    wave.gold = Slide::still(gold);
                }
                if gold == 0. {
                    wave.ripple.bounce(now, 0, 300, -5.);
                } else if before.gold(i) == 0. {
                    wave.ripple.bounce(now, 0, 300, 7.);
                    wave.swell.bounce(now, 0, 300, 0.04);
                }
            }
            if ripple && gold > 0. {
                let step = if louder { order } else { 2 - order };
                let distance = if end { 8. } else { 5. };
                wave.ripple.bounce(
                    now,
                    step * 55,
                    if end { 290 } else { 370 },
                    if louder { distance } else { -distance },
                );
            }
        }
    }
}
