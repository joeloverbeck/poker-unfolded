//! A quiet house keeps its own time in stereo frames. Nothing at the table
//! can bring the next cup or groan any nearer, even by drawing another take.

use unfolded_random::SeededRandom;

use super::{CardMove, Cue, Signal, Sound, company::Movement, hand::pan};

const KNOCKER: Takes = Takes {
    #[cfg(test)]
    name: "knocker",
    wav: [
        include_bytes!("../../sounds/20-knocker-D-1.wav"),
        include_bytes!("../../sounds/20-knocker-D-2.wav"),
        include_bytes!("../../sounds/20-knocker-D-3.wav"),
    ],
    gain: 0.78,
    pan: 0.29,
};

const DOOR: Takes = Takes {
    #[cfg(test)]
    name: "door",
    wav: [
        include_bytes!("../../sounds/05-door-A-1.wav"),
        include_bytes!("../../sounds/05-door-A-2.wav"),
        include_bytes!("../../sounds/05-door-A-3.wav"),
    ],
    gain: 0.78,
    pan: 0.29,
};

const CHAIR: Takes = Takes {
    #[cfg(test)]
    name: "chair",
    wav: [
        include_bytes!("../../sounds/06-chair-A-1.wav"),
        include_bytes!("../../sounds/06-chair-A-2.wav"),
        include_bytes!("../../sounds/06-chair-A-3.wav"),
    ],
    gain: 0.70,
    pan: -0.10,
};

const KITCHEN: Takes = Takes {
    #[cfg(test)]
    name: "kitchen",
    wav: [
        include_bytes!("../../sounds/03-kitchen-A-1.wav"),
        include_bytes!("../../sounds/03-kitchen-A-2.wav"),
        include_bytes!("../../sounds/03-kitchen-A-3.wav"),
    ],
    gain: 0.61,
    pan: 0.21,
};

const FLOOR: Takes = Takes {
    #[cfg(test)]
    name: "floor",
    wav: [
        include_bytes!("../../sounds/04-floor-B-1.wav"),
        include_bytes!("../../sounds/04-floor-B-2.wav"),
        include_bytes!("../../sounds/04-floor-B-3.wav"),
    ],
    gain: 0.44,
    pan: 0.08,
};

const DEAL: Takes<5> = Takes {
    #[cfg(test)]
    name: "deal",
    wav: [
        include_bytes!("../../sounds/07-deal-B-1.wav"),
        include_bytes!("../../sounds/07-deal-B-2.wav"),
        include_bytes!("../../sounds/07-deal-B-3.wav"),
        include_bytes!("../../sounds/07-deal-B-4.wav"),
        include_bytes!("../../sounds/07-deal-B-5.wav"),
    ],
    gain: 1.00,
    pan: 0.,
};

const UNDER: Takes<4> = Takes {
    #[cfg(test)]
    name: "under",
    wav: [
        include_bytes!("../../sounds/08-under-D-1.wav"),
        include_bytes!("../../sounds/08-under-D-2.wav"),
        include_bytes!("../../sounds/08-under-D-3.wav"),
        include_bytes!("../../sounds/08-under-D-4.wav"),
    ],
    gain: 0.87,
    pan: 0.,
};

const DECK: Takes<4> = Takes {
    #[cfg(test)]
    name: "deck",
    wav: [
        include_bytes!("../../sounds/09-deck-B-1.wav"),
        include_bytes!("../../sounds/09-deck-B-2.wav"),
        include_bytes!("../../sounds/09-deck-B-3.wav"),
        include_bytes!("../../sounds/09-deck-B-4.wav"),
    ],
    gain: 0.66,
    pan: 0.,
};

const TURN: Takes<5> = Takes {
    #[cfg(test)]
    name: "turn",
    wav: [
        include_bytes!("../../sounds/10-turn-B-1.wav"),
        include_bytes!("../../sounds/10-turn-B-2.wav"),
        include_bytes!("../../sounds/10-turn-B-3.wav"),
        include_bytes!("../../sounds/10-turn-B-4.wav"),
        include_bytes!("../../sounds/10-turn-B-5.wav"),
    ],
    gain: 0.94,
    pan: 0.,
};

const SPREAD: Takes = Takes {
    #[cfg(test)]
    name: "spread",
    wav: [
        include_bytes!("../../sounds/11-spread-B-1.wav"),
        include_bytes!("../../sounds/11-spread-B-2.wav"),
        include_bytes!("../../sounds/11-spread-B-3.wav"),
    ],
    gain: 1.00,
    pan: 0.,
};

const GATHER: Takes = Takes {
    #[cfg(test)]
    name: "gather",
    wav: [
        include_bytes!("../../sounds/12-gather-B-1.wav"),
        include_bytes!("../../sounds/12-gather-B-2.wav"),
        include_bytes!("../../sounds/12-gather-B-3.wav"),
    ],
    gain: 0.84,
    pan: 0.,
};

const POT: Takes<7> = Takes {
    #[cfg(test)]
    name: "pot-in",
    wav: [
        include_bytes!("../../sounds/13-pot-in-A-1.wav"),
        include_bytes!("../../sounds/13-pot-in-A-2.wav"),
        include_bytes!("../../sounds/13-pot-in-A-3.wav"),
        include_bytes!("../../sounds/13-pot-in-A-4.wav"),
        include_bytes!("../../sounds/13-pot-in-A-5.wav"),
        include_bytes!("../../sounds/13-pot-in-A-6.wav"),
        include_bytes!("../../sounds/13-pot-in-A-7.wav"),
    ],
    gain: 0.87,
    pan: 0.,
};

const STACK: Takes<5> = Takes {
    #[cfg(test)]
    name: "stack",
    wav: [
        include_bytes!("../../sounds/14-stack-B-1.wav"),
        include_bytes!("../../sounds/14-stack-B-2.wav"),
        include_bytes!("../../sounds/14-stack-B-3.wav"),
        include_bytes!("../../sounds/14-stack-B-4.wav"),
        include_bytes!("../../sounds/14-stack-B-5.wav"),
    ],
    gain: 0.82,
    pan: 0.,
};

const SLIDE: Takes = Takes {
    #[cfg(test)]
    name: "pot-move",
    wav: [
        include_bytes!("../../sounds/15-pot-move-A-1.wav"),
        include_bytes!("../../sounds/15-pot-move-A-2.wav"),
        include_bytes!("../../sounds/15-pot-move-A-3.wav"),
    ],
    gain: 0.88,
    pan: 0.,
};

const CHECK: Takes<5> = Takes {
    #[cfg(test)]
    name: "check",
    wav: [
        include_bytes!("../../sounds/16-check-B-1.wav"),
        include_bytes!("../../sounds/16-check-B-2.wav"),
        include_bytes!("../../sounds/16-check-B-3.wav"),
        include_bytes!("../../sounds/16-check-B-4.wav"),
        include_bytes!("../../sounds/16-check-B-5.wav"),
    ],
    gain: 0.74,
    pan: 0.,
};

const PAPER: Takes = Takes {
    #[cfg(test)]
    name: "paper",
    wav: [
        include_bytes!("../../sounds/17-paper-B-1.wav"),
        include_bytes!("../../sounds/17-paper-B-2.wav"),
        include_bytes!("../../sounds/17-paper-B-3.wav"),
    ],
    gain: 0.72,
    pan: 0.,
};

const LINE: Takes = Takes {
    #[cfg(test)]
    name: "line",
    wav: [
        include_bytes!("../../sounds/18-line-C-1.wav"),
        include_bytes!("../../sounds/18-line-C-2.wav"),
        include_bytes!("../../sounds/18-line-C-3.wav"),
    ],
    gain: 0.98,
    pan: 0.,
};

const DECISION: Takes = Takes {
    #[cfg(test)]
    name: "decision",
    wav: [
        include_bytes!("../../sounds/19-decision-B-1.wav"),
        include_bytes!("../../sounds/19-decision-B-2.wav"),
        include_bytes!("../../sounds/19-decision-B-3.wav"),
    ],
    gain: 0.85,
    pan: 0.,
};

struct Takes<const N: usize = 3> {
    #[cfg(test)]
    name: &'static str,
    wav: [&'static [u8]; N],
    gain: f32,
    pan: f32,
}

impl<const N: usize> Takes<N> {
    fn at(self, x: f32) -> Self {
        Self {
            pan: pan(x),
            ..self
        }
    }
}

/// Hear every take before shuffling again, without repeating across the join.
struct Order<const N: usize = 3> {
    random: SeededRandom,
    takes: [usize; N],
    next: usize,
}

impl<const N: usize> Order<N> {
    fn new(mut random: SeededRandom) -> Self {
        let mut takes = std::array::from_fn(|i| i);
        random.shuffle(&mut takes);
        Self {
            random,
            takes,
            next: 0,
        }
    }

    fn draw(&mut self) -> usize {
        if self.next == N {
            let last = self.takes[N - 1];
            self.random.shuffle(&mut self.takes);
            if self.takes[0] == last {
                self.takes.swap(0, 1);
            }
            self.next = 0;
        }
        let take = self.takes[self.next];
        self.next += 1;
        take
    }
}

pub(super) struct House {
    time: SeededRandom,
    quiet_frames_left: usize,
    cups_since_floorboards: usize,
    kitchen: Order,
    floor: Order,
    knocker: Order,
    door: Order,
    chair: Order,
    pot: Order<7>,
    stack: Order<5>,
    slide_order: Order,
    sliding: Option<Sound>,
    check: Order<5>,
    paper: Order,
    line: Order,
    decision: Order,
    gather: Order,
    under: Order<4>,
    deck: Order<4>,
    turn: Order<5>,
    spread: Order,
    deal: Order<5>,
    playing: Vec<Sound>,
    cards: Vec<Sound>,
    signals: Vec<Sound>,
    #[cfg(test)]
    pub starts: Vec<super::Start>,
}

impl House {
    pub fn new(seed: u64) -> Self {
        let mut seeds = SeededRandom::new(seed);
        let mut random = || SeededRandom::new(seeds.index(usize::MAX) as u64);
        let mut house = Self {
            time: random(),
            quiet_frames_left: 0,
            cups_since_floorboards: 0,
            kitchen: Order::new(random()),
            floor: Order::new(random()),
            door: Order::new(random()),
            chair: Order::new(random()),
            pot: Order::new(random()),
            stack: Order::new(random()),
            slide_order: Order::new(random()),
            sliding: None,
            check: Order::new(random()),
            paper: Order::new(random()),
            line: Order::new(random()),
            decision: Order::new(random()),
            gather: Order::new(random()),
            under: Order::new(random()),
            deck: Order::new(random()),
            turn: Order::new(random()),
            spread: Order::new(random()),
            deal: Order::new(random()),
            knocker: Order::new(random()),
            playing: Vec::with_capacity(12),
            cards: Vec::with_capacity(6),
            signals: Vec::with_capacity(2),
            #[cfg(test)]
            starts: Vec::new(),
        };
        house.wait();
        house
    }

    fn wait(&mut self) {
        self.quiet_frames_left = 48_000 * (60 + self.time.index(41));
    }

    fn sound<const N: usize>(&mut self, takes: &Takes<N>, take: usize) -> Sound {
        #[cfg(test)]
        self.starts.push(super::Start {
            sound: takes.name,
            take: take + 1,
            gain: takes.gain,
            pan: takes.pan,
        });
        Sound::new(takes.wav[take], takes.gain, takes.pan)
    }

    fn start<const N: usize>(&mut self, takes: &Takes<N>, take: usize) {
        let sound = self.sound(takes, take);
        self.playing.push(sound);
    }

    pub fn silence(&mut self) {
        self.signals.clear();
        self.silence_room();
    }

    pub fn silence_room(&mut self) {
        self.cards.clear();
        self.playing.clear();
        self.sliding = None;
    }

    pub fn finish_cards(&mut self) {
        self.cards.clear();
    }

    /// Follow the painted pot, including an early finish. Keep the delay
    /// fixed so a change of position never skips or repeats a sample.
    pub(super) fn follow(&mut self, pan: Option<f32>) {
        if let Some(pan) = pan {
            if let Some(sound) = &mut self.sliding {
                sound.gain = Sound::gains(SLIDE.gain, pan);
            }
        } else {
            self.sliding = None;
        }
    }

    pub(super) fn play(&mut self, cue: Cue, slide: Option<f32>) {
        match cue {
            Cue::Card(card) => {
                let sound = match card {
                    CardMove::Deal(x) => {
                        let take = self.deal.draw();
                        self.sound(&DEAL.at(x), take)
                    }
                    CardMove::Under(x) => {
                        let take = self.under.draw();
                        self.sound(&UNDER.at(x), take)
                    }
                    CardMove::Settle(x) => {
                        let take = self.deck.draw();
                        self.sound(&DECK.at(x), take)
                    }
                    CardMove::Turn(x) => {
                        let take = self.turn.draw();
                        self.sound(&TURN.at(x), take)
                    }
                    CardMove::Spread => {
                        let take = self.spread.draw();
                        self.sound(&SPREAD, take)
                    }
                    CardMove::Gather(x) => {
                        let take = self.gather.draw();
                        self.sound(&GATHER.at(x), take)
                    }
                };
                self.cards.push(sound);
            }
            Cue::Signal(signal) => {
                let (takes, take) = match signal {
                    Signal::Line(pan) => (Takes { pan, ..LINE }, self.line.draw()),
                    Signal::Decision => (DECISION, self.decision.draw()),
                };
                let sound = self.sound(&takes, take);
                self.signals.push(sound);
            }
            Cue::Paper => {
                let take = self.paper.draw();
                self.start(&PAPER, take);
            }
            Cue::Slide => {
                let Some(pan) = slide else { return };
                let take = self.slide_order.draw();
                self.sliding = Some(self.sound(&Takes { pan, ..SLIDE }, take));
            }
            Cue::Pot(pan) => {
                let take = self.pot.draw();
                self.start(&Takes { pan, ..POT }, take);
            }
            Cue::Stack(pan) => {
                let take = self.stack.draw();
                self.start(&Takes { pan, ..STACK }, take);
            }
            Cue::Check(pan) => {
                let take = self.check.draw();
                self.start(&Takes { pan, ..CHECK }, take);
            }
        }
    }

    pub(super) fn movement(&mut self, movement: Movement) {
        if movement.hall_arrival.is_some() {
            let take = self.knocker.draw();
            self.start(&KNOCKER, take);
        } else if movement.door {
            let take = self.door.draw();
            self.start(&DOOR, take);
        }
        let together = movement.chairs.iter().filter(|&&moves| moves).count();
        for (moves, pan) in movement.chairs.into_iter().zip([-0.26, 0., 0.26]) {
            if moves {
                let take = self.chair.draw();
                let gain = CHAIR.gain / (together as f32).sqrt();
                self.start(&Takes { gain, pan, ..CHAIR }, take);
            }
        }
    }

    /// Keep time through a silent buffer, skipping what would have sounded.
    pub fn pass(&mut self, mut frames: usize, audible: bool) {
        while frames >= self.quiet_frames_left {
            frames -= self.quiet_frames_left;
            self.wait();
            if self.cups_since_floorboards == 2 {
                self.cups_since_floorboards = 0;
                if audible {
                    let take = self.floor.draw();
                    self.start(&FLOOR, take);
                }
            } else {
                self.cups_since_floorboards += 1;
                if audible {
                    let take = self.kitchen.draw();
                    self.start(&KITCHEN, take);
                }
            }
        }
        self.quiet_frames_left -= frames;
    }

    pub fn next(&mut self, audible: bool) -> [f32; 2] {
        self.pass(1, audible);
        let mut pair = self.sliding.as_mut().map_or([0., 0.], Sound::next);
        self.sliding.take_if(|sound| sound.at == 0);
        for sounds in [&mut self.playing, &mut self.cards, &mut self.signals] {
            sounds.retain_mut(|sound| {
                let [l, r] = sound.next();
                pair[0] += l;
                pair[1] += r;
                sound.at != 0
            });
        }
        pair
    }
}
