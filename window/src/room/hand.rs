//! Listen to the movement on show. Time here is the picture's, even while
//! the window waits to find out how the chips fall.
use poker_unfolded::{Action, Event, Moment, Seat};

use crate::{
    paint::STILL,
    piles::leaves,
    play::Table,
    tossing::{Destination, Tossing},
};

pub(super) enum Cue {
    Pot(f32),
    Stack(f32),
    Check(f32),
    Slide,
}

#[derive(Default)]
pub(super) struct Hand {
    pub moment: Option<Moment>,
    through: f32,
    pub slide: Option<f32>,
}

fn pan(x: f32) -> f32 {
    (2. * x / STILL.x - 1.) * 0.32
}

impl Hand {
    pub fn shown(&mut self, table: &Table, motion: Option<(&Tossing, f32)>) -> Vec<Cue> {
        let mut cues = Vec::new();
        self.slide = None;
        if table.hall().is_some() {
            return cues;
        }
        let view = table.live_view();
        let last = self.moment.replace(view.moment);
        if last != self.moment {
            self.through = -1.;
            // Checks have no chips in flight. A buy-in may come on the sheet,
            // where the stack changes at once. Neither is a chip fall.
            if last.is_some() && !table.frozen() {
                match view.history.last() {
                    Some(Event::Acted {
                        seat,
                        action: Action::Check,
                        ..
                    }) => {
                        cues.push(Cue::Check(match seat {
                            Seat::B => -0.26,
                            Seat::D => 0.26,
                            Seat::A | Seat::C => 0.,
                        }));
                    }
                    Some(Event::ToppedUp { seat, .. } | Event::Rebought { seat, .. }) => {
                        cues.push(Cue::Stack(pan(leaves(*seat).x)));
                    }
                    _ => {}
                }
            }
        }
        if let Some((tossing, time)) = motion {
            self.slide = tossing.to_winner(time).map(pan);
            if self.through < 0. && self.slide.is_some() {
                cues.push(Cue::Slide);
            }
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
