//! Listen to the movement on show. Time here is the picture's, even while
//! the window waits to find out how the chips fall.
use poker_unfolded::{Action, Event, Moment, Seat};

use crate::{
    paint::STILL,
    piles::leaves,
    play::Table,
    tossing::{Destination, Tossing},
};

use super::{Cue, Signal};

#[derive(Default)]
pub(super) struct Hand {
    pub moment: Option<Moment>,
    through: f32,
    pub slide: Option<f32>,
    last_line: Option<u32>,
    last_decision: Option<Moment>,
}

fn at_seat(seat: Seat) -> f32 {
    match seat {
        Seat::B => -0.26,
        Seat::D => 0.26,
        Seat::A | Seat::C => 0.,
    }
}

pub(super) fn pan(x: f32) -> f32 {
    (2. * x / STILL.x - 1.) * 0.32
}

impl Hand {
    /// A line can span several balloons and both places. Only acknowledgment
    /// exposes the decision, and an action with words can use it up altogether.
    fn signal(&mut self, table: &Table) -> Option<Signal> {
        if table.frozen() || table.has_ended() {
            return None;
        }
        if let Some(line) = table.unread() {
            return (self.last_line.replace(line.number) != Some(line.number))
                .then(|| Signal::Line(at_seat(line.by)));
        }
        table.choices()?;
        let moment = table.view().decision?.moment;
        (self.last_decision.replace(moment) != Some(moment)).then_some(Signal::Decision)
    }

    pub fn shown(
        &mut self,
        table: &Table,
        motion: Option<(&Tossing, f32)>,
        landed: Option<&Tossing>,
    ) -> Vec<Cue> {
        let mut cues = Vec::new();
        self.slide = None;
        if table.hall().is_some() {
            return cues;
        }
        let view = table.live_view();
        let last = self.moment.replace(view.moment);
        if last != self.moment {
            self.through = -1.;
            // Buying chips can put another member's pending rebuy on the
            // sheet in the same picture. Hear only what just came on show.
            if let Some(last) = last.filter(|it| it.hand == view.moment.hand && !table.frozen()) {
                for event in &view.history[last.position..] {
                    match event {
                        Event::Acted {
                            seat,
                            action: Action::Check,
                            ..
                        } => {
                            cues.push(Cue::Check(at_seat(*seat)));
                        }
                        Event::ToppedUp { seat, .. } | Event::Rebought { seat, .. } => {
                            cues.push(Cue::Stack(pan(leaves(*seat).x)));
                        }
                        _ => {}
                    }
                }
            }
        }
        // Take an existing line or decision in the first picture as already seen.
        if let Some(signal) = self.signal(table)
            && last.is_some()
        {
            cues.push(Cue::Signal(signal));
        }
        if let Some((tossing, time)) = motion {
            self.slide = tossing.to_winner(time).map(pan);
            if self.through < 0. && self.slide.is_some() {
                cues.push(Cue::Slide);
            }
        }
        if let Some((tossing, time)) = motion.or_else(|| landed.map(|it| (it, f32::INFINITY))) {
            for &(at, destination) in tossing.handfuls() {
                if self.through < at && at <= time {
                    cues.push(match destination {
                        Destination::Pot(x) => Cue::Pot(pan(x)),
                        Destination::Stack(seat) => Cue::Stack(pan(leaves(seat).x)),
                    });
                }
            }
            self.through = time;
        }
        cues
    }
}
