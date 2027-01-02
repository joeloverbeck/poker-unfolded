//! A quiet house keeps its own time in stereo frames. Nothing at the table
//! can bring the next cup or groan any nearer, even by drawing another take.

use unfolded_random::SeededRandom;

use super::{Sound, company::Movement};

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

struct Takes {
    #[cfg(test)]
    name: &'static str,
    wav: [&'static [u8]; 3],
    gain: f32,
    pan: f32,
}

/// Hear all three before shuffling again, without repeating across the join.
struct Order {
    random: SeededRandom,
    takes: [usize; 3],
    next: usize,
}

impl Order {
    fn new(mut random: SeededRandom) -> Self {
        let mut takes = [0, 1, 2];
        random.shuffle(&mut takes);
        Self {
            random,
            takes,
            next: 0,
        }
    }

    fn draw(&mut self) -> usize {
        if self.next == 3 {
            let last = self.takes[2];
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
    door: Order,
    chair: Order,
    playing: Vec<Sound>,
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
            playing: Vec::with_capacity(12),
            #[cfg(test)]
            starts: Vec::new(),
        };
        house.wait();
        house
    }

    fn wait(&mut self) {
        self.quiet_frames_left = 48_000 * (60 + self.time.index(41));
    }

    fn start(&mut self, takes: &Takes, take: usize) {
        self.playing
            .push(Sound::new(takes.wav[take], takes.gain, takes.pan));
        #[cfg(test)]
        self.starts.push(super::Start {
            sound: takes.name,
            take: take + 1,
            gain: takes.gain,
            pan: takes.pan,
        });
    }

    pub fn silence(&mut self) {
        self.playing.clear();
    }

    pub(super) fn movement(&mut self, movement: Movement) {
        if movement.door {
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
        let mut pair = [0., 0.];
        self.playing.retain_mut(|sound| {
            let [l, r] = sound.next();
            pair[0] += l;
            pair[1] += r;
            sound.at != 0
        });
        pair
    }
}
