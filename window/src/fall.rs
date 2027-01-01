//! How chips fall into the pot or into the pan of a side pot, by the physics library Rapier. A fall is worked
//! out before any of it is seen, in steps of a fixed length, until everything is still or the time for it is up.
//! It tells where each chip is at any time on the way, and so how they lie in the end. It never knows a card.
//!
//! It counts as [`chip`](crate::chip) does, from the middle of the rim. What is said of the pot here holds for a
//! pan too.
//!
//! Some chips miss the pot, or jump over the rim onto the table. Some come to rest on the rim, where only the
//! unseen ring over it holds them, or so high that they would cover the number of the member across. They are
//! picked up and tossed in once more, as anybody at the table would. None is left on the table.
//!
//! A pot shows no more than so many chips. Where more fall in, some that lie hidden under the others are taken
//! away as they land, and the pile sinks a little.

use std::f32::consts::{PI, TAU};

use bevy::math::{Quat, Rect, Vec2, Vec3};
use bevy::prelude::Component;
use rapier3d::prelude::*;
use unfolded_random::SeededRandom;

use crate::chip::{Chip, HALF_THICK, RADIUS, Seen};

/// How far the inside of a pot reaches at its rim and on its floor, and how deep that lies.
pub struct Inside {
    pub rim: f32,
    pub floor: f32,
    pub depth: f32,
}

impl Inside {
    /// Whether a chip with its middle here has left the pot, over its rim or, once in many falls, through its
    /// floor.
    fn has_left(&self, at: Vector) -> bool {
        at.x.hypot(at.z) > self.rim + 0.9 || at.y < -self.depth
    }

    /// As far from the middle as a whole chip is still over the pot. Everything is aimed nearer than that.
    fn over(&self) -> f32 {
        self.rim - RADIUS
    }

    /// This share of the way from the middle to there.
    fn part(&self, share: f32) -> f32 {
        share * self.over()
    }
}

/// The height of the table under the pot.
pub const TABLE: f32 = -6.5;

/// So long is a step, and so strong gravity.
const STEP: f32 = 1.0 / 90.0;
const GRAVITY: f32 = 270.0;
const FRICTION: f32 = 0.45;
const BOUNCE: f32 = 0.28;

/// How much of its speed across a chip keeps when it comes into the pot.
const KEPT: f32 = 0.62;

/// A chip is still when it is slower than this. Once everything has been still for so long, or so long after
/// the last chip has left, the fall is over.
const STILL: f32 = 1.6;
const STILL_FOR: f32 = 0.12;
const AT_THE_LATEST: f32 = 3.5;

/// A chip with another over it is held where it is once it has been still for so long, and any other one for
/// that long after the last chip has left.
const HELD_AFTER: f32 = 0.04;
const HELD_AT_LAST: f32 = 0.25;

/// How many walls stand around the pot, how thick each is, and how high the unseen ring over the rim is, which
/// keeps most of the chips in.
const WALLS: usize = 28;
const THICK: f32 = 1.0;
const RING: f32 = 3.0;

/// So many that lie wrong in the pot are picked up, and so many outside it. Any after that stay where they are,
/// so that every fall is over at some time.
const PICKED_UP: usize = 12;
const PICKED_UP_OUTSIDE: usize = 500;

const POT: Group = Group::GROUP_1;
const CHIP: Group = Group::GROUP_2;
const FELT: Group = Group::GROUP_3;

/// Chips that are thrown into a pot.
#[derive(Clone)]
pub struct Throw {
    pub into: &'static Inside,
    /// How it is seen on the still, where it stands.
    pub seen: Seen,
    /// The chips in the order in which they leave.
    pub tosses: Vec<Toss>,
    /// So many chips are taken away from under the others, one as each of the last of these lands.
    pub sink: usize,
    /// The same number gives the same fall.
    pub number: u64,
    /// What comes to rest above this height on the still is tossed in once more.
    pub highest: f32,
}

/// One chip that leaves so many seconds after the fall has begun.
#[derive(Clone, Copy)]
pub struct Toss {
    pub leaves: f32,
    pub from: From,
}

#[derive(Clone, Copy)]
pub enum From {
    /// From about here on the still, a little over the table.
    Hand(Vec2),
    /// From where it lay in another pot, as it is seen around this one.
    Pot(Chip),
}

/// Where a chip is, which says what it passes in front of.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where {
    /// Thrown, and not yet among the chips in the pot.
    InTheAir,
    InThePot,
    /// Beside the pot, or on its way back from there.
    OnTheTable,
}

/// Where one chip is from when it leaves on.
#[derive(Clone)]
pub struct Track {
    /// When it leaves and when it first lies in the pot, in seconds since the fall has begun. One that lay there
    /// before has always been there.
    pub leaves: f32,
    pub lands: f32,
    /// When it is taken away from under the others, or is back in a hand.
    pub gone: Option<f32>,
    /// By the step. While it stays as it is there are none.
    steps: Vec<(usize, Chip, Where)>,
}

/// A fall that is worked out: a track for each chip that lay there, in their order, and then for each that was
/// thrown.
pub struct Fallen {
    pub tracks: Vec<Track>,
    /// When everything is still.
    pub ends: f32,
}

impl Fallen {
    /// How the chips lie in the end.
    pub fn pile(&self) -> Vec<Chip> {
        let lie = self.tracks.iter().filter(|it| it.gone.is_none());
        lie.map(Track::end).collect()
    }
}

impl Track {
    /// Where it is so long after the fall has begun, if it is anywhere.
    pub fn at(&self, time: f32) -> Option<(Chip, Where)> {
        if time < self.leaves || self.gone.is_some_and(|gone| time >= gone) {
            return None;
        }
        let steps = time / STEP;
        let after = self.steps.partition_point(|it| it.0 as f32 <= steps);
        let (step, chip, is) = self.steps[after.saturating_sub(1)];
        match self.steps.get(after) {
            // Between two steps it is between two places.
            Some((next, then, _)) if *next == step + 1 && steps > step as f32 => {
                let part = steps - step as f32;
                let chip = Chip {
                    at: chip.at.lerp(then.at, part),
                    turn: chip.turn.slerp(then.turn, part),
                };
                Some((chip, is))
            }
            _ => Some((chip, is)),
        }
    }

    /// When it is first among the chips in the pot.
    pub fn comes_in(&self) -> f32 {
        let comes_in = self.steps.iter().find(|it| it.2 == Where::InThePot);
        comes_in.map_or(self.lands, |it| it.0 as f32 * STEP)
    }

    /// How it lies in the end.
    pub fn end(&self) -> Chip {
        self.steps.last().expect("where it is").1
    }

    fn goes_on(&mut self, step: usize, chip: Chip, is: Where) {
        if self
            .steps
            .last()
            .is_none_or(|it| (it.1, it.2) != (chip, is))
        {
            self.steps.push((step, chip, is));
        }
    }

    /// Has its emblem lie nearly upright in the end. Both faces of a chip are round, so a thrown one can leave
    /// turned by as much as that takes. One that has lain there is turned only while it moves anyway.
    fn end_upright(&mut self, askew: f32, was_thrown: bool) {
        let leans = self.end().leans();
        let turn_by = match was_thrown {
            true => askew - leans,
            false => leans.clamp(-ASKEW, ASKEW) - leans,
        };
        let end = self.end();
        // The side that is up in the end is the one that counts.
        let turn_by = if end.shows_its_back() {
            -turn_by
        } else {
            turn_by
        };
        let turns = self
            .steps
            .windows(2)
            .map(|it| it[0].1.turn.angle_between(it[1].1.turn));
        let turns: Vec<f32> = std::iter::once(0.0).chain(turns).collect();
        let all: f32 = turns.iter().sum();
        if turn_by == 0.0 || (!was_thrown && all == 0.0) {
            return;
        }
        let mut so_far = 0.0;
        for ((_, chip, _), turn) in self.steps.iter_mut().zip(turns) {
            so_far += turn;
            let part = if was_thrown { 1.0 } else { so_far / all };
            chip.turn *= Quat::from_rotation_y(-turn_by * part);
        }
    }
}

/// How far an emblem is turned from upright at most, in radians.
pub const ASKEW: f32 = 0.42;

/// The way of a chip from where it lay in a pot back to a place on the still, and how long after the throw it
/// gets there. `number` gives its turns.
pub fn thrown_back(chip: &Chip, seen: &Seen, to: Vec2, leaves: f32, number: u64) -> Track {
    let mut random = SeededRandom::new(number);
    let mut about = |width: f32| (random.index(1 << 16) as f32 / 65536.0 - 0.5) * width;
    let takes = 0.6 + about(0.08);
    let to = on_the_table(seen, to) + Vector::new(about(2.0), 0.0, about(1.0));
    let from = vector(chip.at);
    let speed = speed(from, to, takes);
    let spins = Vec3::new(about(22.0), about(8.0), about(22.0));
    let first = (leaves / STEP).ceil() as usize;
    let steps = (0..=(takes / STEP).ceil() as usize).map(|step| {
        let passed = (step as f32 * STEP).min(takes);
        let falls = Vector::new(0.0, 0.5 * GRAVITY * passed * passed, 0.0);
        let at = from + speed * passed - falls;
        let chip = Chip {
            at: Vec3::new(at.x, at.y, at.z),
            turn: Quat::from_scaled_axis(spins * passed) * chip.turn,
        };
        (first + step, chip, Where::InTheAir)
    });
    Track {
        leaves,
        lands: leaves + takes,
        gone: Some(leaves + takes),
        steps: steps.collect(),
    }
}

/// The place a little over the table that is seen here on the still.
fn on_the_table(seen: &Seen, place: Vec2) -> Vector {
    let height = TABLE + 0.6;
    let Seen { up, toward, .. } = *seen;
    let away = (place - seen.middle) / seen.scale;
    Vector::new(away.x, height, (away.y + up * height) / toward)
}

#[derive(Clone, Copy, PartialEq)]
enum Is {
    /// It meets nothing on its way until then, and until it is over the pot or has missed it.
    Flying {
        until: f32,
        /// It was picked up beside the pot or in it.
        again: bool,
    },
    InThePot,
    OnTheTable,
    /// It was taken away from under the others.
    Gone,
}

struct Falling {
    body: RigidBodyHandle,
    collider: ColliderHandle,
    is: Is,
    /// When it first touched something low, since it was thrown, tossed or jumped out.
    landed: Option<f32>,
    still_for: f32,
    held: bool,
    /// It was thrown, and still passes in front of everything.
    is_in_front: bool,
    track: Track,
}

impl Falling {
    /// Whether it has lain in the pot by now.
    fn has_landed(&self) -> bool {
        self.track.lands < f32::INFINITY
    }
}

/// How these chips fall on those that lay there.
pub fn after(lying: &[Chip], throw: &Throw) -> Fallen {
    let mut fall = Fall::onto(lying, throw);
    let mut coming = throw.tosses.iter().peekable();
    let mut still_for = 0.0;
    let last = throw.tosses.last().map_or(0.0, |it| it.leaves);
    let mut ends = last + AT_THE_LATEST;
    loop {
        while let Some(toss) = coming.next_if(|it| fall.time >= it.leaves) {
            fall.throw(toss);
        }
        fall.is_last_thrown = coming.peek().is_none();
        let is_still = fall.step();
        still_for = match fall.is_last_thrown && is_still {
            true => still_for + STEP,
            false => 0.0,
        };
        let is_over = still_for > STILL_FOR || fall.time > ends;
        let to_land = match is_over {
            true => 0,
            false => coming.len() + fall.chips.iter().filter(|it| !it.has_landed()).count(),
        };
        let sinks = fall.sunk + to_land < throw.sink;
        if sinks {
            fall.sink_one();
        }
        if fall.pick_up(is_over, throw.highest) || sinks {
            still_for = 0.0;
            ends = ends.max(fall.time + AT_THE_LATEST);
        } else if is_over {
            return fall.worked_out(lying.len(), throw);
        }
    }
}

struct Fall {
    inside: &'static Inside,
    seen: Seen,
    world: PhysicsWorld,
    /// The unseen ring over the rim.
    ring: Vec<ColliderHandle>,
    chips: Vec<Falling>,
    random: SeededRandom,
    time: f32,
    steps: usize,
    picked_up: usize,
    picked_up_outside: usize,
    is_last_thrown: bool,
    /// Whether any chip has come over those that lay there.
    is_reached: bool,
    /// What has been taken away from under the others.
    sunk: usize,
}

impl Fall {
    fn onto(lying: &[Chip], throw: &Throw) -> Fall {
        let inside = throw.into;
        let mut world = PhysicsWorld::new();
        world.gravity = Vector::new(0.0, -GRAVITY, 0.0);
        world.integration_parameters.dt = STEP;
        let around = world.bodies.insert(RigidBodyBuilder::fixed());
        let mut add = |collider: ColliderBuilder| {
            let bodies = &mut world.bodies;
            world.colliders.insert_with_parent(collider, around, bodies)
        };
        add(the_table());
        add(the_floor(inside));
        let ring = (0..WALLS).map(|wall| {
            let (lower, upper) = the_walls(inside, wall);
            add(lower);
            add(upper)
        });
        let ring = ring.collect();
        let mut fall = Fall {
            inside,
            seen: throw.seen,
            world,
            ring,
            chips: Vec::new(),
            random: SeededRandom::new(throw.number),
            time: 0.0,
            steps: 0,
            picked_up: 0,
            picked_up_outside: 0,
            is_last_thrown: false,
            is_reached: false,
            sunk: 0,
        };
        for chip in lying {
            fall.add(
                RigidBodyBuilder::dynamic().pose(self::lying(chip)),
                Is::InThePot,
            );
        }
        for (chip, lies) in fall.chips.iter_mut().zip(lying) {
            // It has lain there for long.
            chip.track.steps = vec![(0, *lies, Where::InThePot)];
            chip.landed = Some(-9.0);
            chip.still_for = 9.0;
            (chip.track.leaves, chip.track.lands) = (0.0, 0.0);
            // It lies still until something falls on it.
            chip.held = true;
            fall.world.bodies[chip.body].set_body_type(RigidBodyType::Fixed, false);
        }
        fall
    }

    fn add(&mut self, body: RigidBodyBuilder, is: Is) {
        let body = body.angular_damping(0.25).can_sleep(false);
        let body = self.world.bodies.insert(body);
        let edge = 0.08;
        let shape = ColliderBuilder::round_cylinder(HALF_THICK - edge, RADIUS - edge, edge)
            .friction(FRICTION)
            .restitution(BOUNCE)
            .collision_groups(meets(is));
        let bodies = &mut self.world.bodies;
        let collider = self.world.colliders.insert_with_parent(shape, body, bodies);
        self.chips.push(Falling {
            body,
            collider,
            is,
            landed: None,
            still_for: 0.0,
            held: false,
            is_in_front: matches!(is, Is::Flying { .. }),
            track: Track {
                leaves: self.time,
                lands: f32::INFINITY,
                gone: None,
                steps: Vec::new(),
            },
        });
        self.note(self.chips.len() - 1);
    }

    /// Notes where this chip is now.
    fn note(&mut self, index: usize) {
        let chip = &self.chips[index];
        let lies = self.lies(chip);
        let is = match chip.is {
            Is::Flying { again: false, .. } => Where::InTheAir,
            Is::InThePot if chip.is_in_front => Where::InTheAir,
            Is::InThePot => Where::InThePot,
            Is::Flying { again: true, .. } | Is::OnTheTable => Where::OnTheTable,
            Is::Gone => return,
        };
        self.chips[index].track.goes_on(self.steps, lies, is);
    }

    /// A number from 0 to 1.
    fn some(&mut self) -> f32 {
        const PARTS: usize = 1 << 24;
        self.random.index(PARTS) as f32 / PARTS as f32
    }

    /// A number as far from 0 as half of this, on either side.
    fn about(&mut self, width: f32) -> f32 {
        (self.some() - 0.5) * width
    }

    /// A place over what lies in the pot, at most so far from this middle.
    fn over_the_pot(&mut self, middle: f32, reach: f32) -> Vector {
        let (angle, away) = (self.some() * TAU, reach * self.some().sqrt());
        let height = self.top() + 0.5;
        Vector::new(away * angle.cos(), height, away * angle.sin() + middle)
    }

    /// The height of the highest chip that lies near the middle, or of the floor.
    fn top(&self) -> f32 {
        let inside = self.chips.iter().filter(|chip| chip.is == Is::InThePot);
        let inside = inside.filter(|chip| chip.landed.is_some());
        let places = inside.map(|chip| self.world.bodies[chip.body].translation());
        let near = places.filter(|at| at.x.hypot(at.z) < self.inside.part(0.71));
        near.map(|at| at.y).fold(-self.inside.depth, f32::max)
    }

    /// One more chip leaves.
    fn throw(&mut self, toss: &Toss) {
        let takes = 0.56 + 0.09 * self.some();
        // The floor is seen best at the back. A heap has to be lower there than at the front, so that it
        // stays clear of the number of the member across.
        let inside = self.inside;
        let middle = (0.5 * self.top()).clamp(-inside.part(0.21), inside.part(0.17));
        let to = self.over_the_pot(middle, inside.part(0.74));
        let from = match toss.from {
            From::Hand(place) => {
                let off = Vector::new(self.about(3.0), 0.0, self.about(2.0));
                Pose::from_translation(on_the_table(&self.seen, place) + off)
            }
            From::Pot(chip) => lying(&chip),
        };
        let turns = Vector::new(self.about(22.0), self.about(8.0), self.about(22.0));
        let body = RigidBodyBuilder::dynamic()
            .pose(from)
            .linvel(speed(from.translation, to, takes))
            .angvel(turns)
            .ccd_enabled(true);
        let until = self.time + 0.6 * takes;
        self.add(
            body,
            Is::Flying {
                until,
                again: false,
            },
        );
        self.chips.last_mut().expect("the new one").track.leaves = toss.leaves;
    }

    /// Goes on by one step, and says whether everything is still.
    fn step(&mut self) -> bool {
        self.come_down();
        // This need not follow every step.
        if self.steps.is_multiple_of(4) {
            self.hold_what_rests();
        }
        self.world.step();
        self.time += STEP;
        self.steps += 1;
        let mut all_still = true;
        for chip in self.chips.iter_mut().filter(|chip| !chip.held) {
            let body = &self.world.bodies[chip.body];
            let speed = body.linvel().length().max(1.2 * body.angvel().length());
            let is_still = speed < STILL;
            chip.still_for = if is_still { chip.still_for + STEP } else { 0.0 };
            all_still &= is_still;
        }
        for index in 0..self.chips.len() {
            if !self.chips[index].held {
                self.chips[index].is_in_front &= self.passes_in_front(index);
                self.note(index);
            }
        }
        all_still
    }

    /// Whether a chip that was thrown can still pass in front of everything: until it lands, comes lower than the
    /// rim, or has one over it that lies in the pot.
    fn passes_in_front(&self, index: usize) -> bool {
        let chip = &self.chips[index];
        match chip.is {
            Is::Flying { again, .. } => !again,
            Is::InThePot if chip.landed.is_none() => {
                let (it, mut others) = (self.lies(chip), self.chips.iter());
                let covers = |other: &Falling| {
                    let lies = other.is == Is::InThePot && other.landed.is_some();
                    lies && self.lies(other).is_drawn_over(&it)
                };
                it.is_over_the_rim() && !others.any(covers)
            }
            _ => false,
        }
    }

    /// Lets the chips that come over the pot meet the others, finds those that jump out and those that land,
    /// and slows what has landed.
    fn come_down(&mut self) {
        let mut is_reached = self.is_reached;
        let top = self.top();
        let time = self.time;
        let inside = self.inside;
        let world = &mut self.world;
        for chip in self.chips.iter_mut().filter(|chip| !chip.held) {
            let body = &mut world.bodies[chip.body];
            let at = body.translation();
            let away = at.x.hypot(at.z);
            let was = chip.is;
            match chip.is {
                Is::Flying { until, .. } if away < inside.over() && time >= until => {
                    chip.is = Is::InThePot;
                    is_reached = true;
                    let speed = body.linvel();
                    let slower = Vector::new(KEPT * speed.x, speed.y, KEPT * speed.z);
                    body.set_linvel(slower, false);
                }
                // It has missed the pot, and lands beside it.
                Is::Flying { until, .. } if at.y < -inside.depth && time >= until => {
                    chip.is = Is::OnTheTable;
                }
                Is::InThePot if inside.has_left(at) => {
                    chip.is = Is::OnTheTable;
                    chip.landed = None;
                    chip.still_for = 0.0;
                }
                _ => {}
            }
            if chip.is != was {
                world.colliders[chip.collider].set_collision_groups(meets(chip.is));
            }
            let is_low = match chip.is {
                Is::Flying { .. } | Is::Gone => continue,
                Is::InThePot => at.y < top + 2.5,
                Is::OnTheTable => true,
            };
            let mut pairs = world.narrow_phase.contact_pairs_with(chip.collider);
            if chip.landed.is_none() && is_low && pairs.any(|it| it.has_any_active_contact()) {
                chip.landed = Some(time);
                if chip.is == Is::InThePot {
                    chip.track.lands = chip.track.lands.min(time);
                }
            }
            let Some(landed) = chip.landed else {
                continue;
            };
            // A little at first, and strongly after half a second.
            let slowed = STEP
                * match time - landed {
                    ..0.35 => 1.8,
                    ..0.5 => 5.0,
                    _ => 30.0,
                };
            let (speed, turns) = (body.linvel(), body.angvel());
            let across = 1.0 - slowed;
            let slower = Vector::new(across * speed.x, speed.y, across * speed.z);
            body.set_linvel(slower, false);
            body.set_angvel(turns * (1.0 - 1.25 * slowed), false);
        }
        if is_reached && !self.is_reached {
            self.is_reached = true;
            self.let_go(HELD_AFTER);
        }
    }

    /// A chip that has come to rest moves no more in this fall, unless it is tossed. Without that a full pot would
    /// take too long to work out.
    fn hold_what_rests(&mut self) {
        let world = &mut self.world;
        let inside = self.chips.iter().filter(|chip| chip.is == Is::InThePot);
        let places: Vec<Vector> = inside
            .map(|chip| world.bodies[chip.body].translation())
            .collect();
        for chip in &mut self.chips {
            if chip.held || chip.is != Is::InThePot || chip.still_for < HELD_AFTER {
                continue;
            }
            let at = world.bodies[chip.body].translation();
            let lies_over =
                |it: &Vector| it.y > at.y + 0.4 && (it.x - at.x).hypot(it.z - at.z) < 1.5 * RADIUS;
            let rests = self.is_last_thrown && chip.still_for > HELD_AT_LAST;
            if rests || places.iter().any(lies_over) {
                chip.held = true;
                world.bodies[chip.body].set_body_type(RigidBodyType::Fixed, true);
            }
        }
    }

    /// Tosses in once more what has come to rest on the table and, once the fall is over, whatever lies wrong.
    /// Says whether there was any.
    fn pick_up(&mut self, is_over: bool, highest: f32) -> bool {
        let mut found = false;
        for index in 0..self.chips.len() {
            let chip = &self.chips[index];
            let is_wrong = match chip.is {
                // None is left in the air.
                Is::Flying { .. } => is_over,
                Is::OnTheTable => is_over || (chip.landed.is_some() && chip.still_for > STILL_FOR),
                Is::InThePot => is_over && self.lies_wrong(chip, highest),
                Is::Gone => false,
            };
            let (picked_up, most) = match chip.is {
                Is::InThePot => (&mut self.picked_up, PICKED_UP),
                _ => (&mut self.picked_up_outside, PICKED_UP_OUTSIDE),
            };
            if is_wrong && *picked_up < most {
                *picked_up += 1;
                self.toss(index);
                found = true;
            }
        }
        found
    }

    /// Whether this chip has just left the pot, lies too high, or stands on the rim against the unseen ring.
    fn lies_wrong(&self, chip: &Falling, highest: f32) -> bool {
        let lies = self.lies(chip);
        self.inside.has_left(vector(lies.at))
            || lies.reach(&self.seen).min.y < highest
            || self.leans_on_the_ring(chip)
    }

    fn leans_on_the_ring(&self, chip: &Falling) -> bool {
        let lies = self.lies(chip);
        // One that lies flatter is held by those under it.
        let stands = lies.at.y > 1.0 && (lies.turn * Vec3::Y).y.abs() < 0.7;
        let pairs = self.world.narrow_phase.contact_pairs_with(chip.collider);
        let mut touching = pairs.filter(|it| it.has_any_active_contact());
        let ring = |it: &ContactPair| {
            self.ring.contains(&it.collider1) || self.ring.contains(&it.collider2)
        };
        stands && touching.any(ring)
    }

    /// Tosses this chip from where it lies into the front of the pot, where the heap is seen lower.
    fn toss(&mut self, index: usize) {
        let takes = 0.5 + 0.08 * self.some();
        let to = self.over_the_pot(self.inside.part(0.36), self.inside.part(0.43));
        let turns = Vector::new(self.about(16.0), self.about(6.0), self.about(16.0));
        let is = Is::Flying {
            until: self.time + 0.6 * takes,
            again: true,
        };
        let chip = &mut self.chips[index];
        let body = &mut self.world.bodies[chip.body];
        body.set_body_type(RigidBodyType::Dynamic, true);
        body.set_linvel(speed(body.translation(), to, takes), true);
        body.set_angvel(turns, true);
        body.enable_ccd(true);
        self.world.colliders[chip.collider].set_collision_groups(meets(is));
        (chip.is, chip.landed) = (is, None);
        (chip.still_for, chip.held) = (0.0, false);
    }

    fn lies(&self, chip: &Falling) -> Chip {
        let body = &self.world.bodies[chip.body];
        let (at, turn) = (body.translation(), body.rotation());
        Chip {
            at: Vec3::new(at.x, at.y, at.z),
            turn: Quat::from_xyzw(turn.x, turn.y, turn.z, turn.w),
        }
    }

    /// Takes the chip away that the others and the front of the pot hide best. Whatever lay on it comes down.
    fn sink_one(&mut self) {
        let inside = self.chips.iter().enumerate();
        let inside = inside.filter(|(_, chip)| chip.is == Is::InThePot && chip.has_landed());
        let inside: Vec<(usize, Chip)> = inside.map(|(it, chip)| (it, self.lies(chip))).collect();
        let hidden = inside
            .iter()
            .map(|(index, chip)| (*index, self.hidden(chip, &inside)));
        let best = hidden.max_by(|one, other| one.1.total_cmp(&other.1));
        let Some((index, _)) = best else {
            return;
        };
        self.sunk += 1;
        let chip = &mut self.chips[index];
        (chip.is, chip.held) = (Is::Gone, true);
        chip.track.gone = Some(self.time);
        self.world.remove_body(chip.body);
        self.let_go(0.0);
    }

    /// Lets the chips that are held move again. They have been still for so long then.
    fn let_go(&mut self, still_for: f32) {
        let held = self.chips.iter_mut().filter(|it| it.held);
        for chip in held.filter(|it| it.is == Is::InThePot) {
            (chip.held, chip.still_for) = (false, still_for);
            self.world.bodies[chip.body].set_body_type(RigidBodyType::Dynamic, true);
        }
    }

    /// How much of this chip cannot be seen, and a little more for one that lies deeper.
    fn hidden(&self, chip: &Chip, inside: &[(usize, Chip)]) -> f32 {
        const LOOKS: usize = 16;
        let reach = chip.reach(&self.seen);
        let over = inside.iter().filter(|(_, it)| it.is_drawn_over(chip));
        let over: Vec<Rect> = over.map(|(_, it)| it.reach(&self.seen)).collect();
        let rim = self.inside.rim * self.seen.scale * Vec2::new(1.0, self.seen.toward);
        let is_hidden = |look: &usize| {
            let (sin, cos) = (*look as f32 / LOOKS as f32 * TAU).sin_cos();
            let place = reach.center() + 0.9 * reach.half_size() * Vec2::new(cos, sin);
            let from_the_rim = (place - self.seen.middle) / rim;
            let is_behind_the_front = from_the_rim.y > 0.0 && from_the_rim.length() > 1.0;
            let covers = |it: &Rect| ((place - it.center()) / it.half_size()).length() < 0.95;
            is_behind_the_front || over.iter().any(covers)
        };
        let hidden = (0..LOOKS).filter(is_hidden).count();
        hidden as f32 - 0.01 * chip.at.y
    }

    /// The tracks of all chips. So many lay there before.
    fn worked_out(self, lay: usize, throw: &Throw) -> Fallen {
        let ends = self.time;
        let tracks = self.chips.into_iter().enumerate().map(|(index, chip)| {
            let mut track = chip.track;
            track.lands = track.lands.min(ends);
            // No two emblems beside each other stand alike.
            let askew = ((index * 37 % 41) as f32 - 20.0) / 20.0 * ASKEW;
            let toss = index.checked_sub(lay).map(|it| throw.tosses[it].from);
            track.end_upright(askew, matches!(toss, Some(From::Hand(_))));
            track
        });
        Fallen {
            tracks: tracks.collect(),
            ends,
        }
    }
}

/// How a chip lies there, for the library.
fn lying(chip: &Chip) -> Pose {
    let [x, y, z, w] = chip.turn.to_array();
    Pose::from_parts(vector(chip.at), Rotation::from_xyzw(x, y, z, w))
}

/// How fast something has to leave there to be here after so long.
fn speed(from: Vector, to: Vector, takes: f32) -> Vector {
    let falls = Vector::new(0.0, 0.5 * GRAVITY * takes, 0.0);
    (to - from) / takes + falls
}

fn vector(at: Vec3) -> Vector {
    Vector::new(at.x, at.y, at.z)
}

/// What a chip meets where it is.
fn meets(is: Is) -> InteractionGroups {
    let others = match is {
        Is::Flying { .. } | Is::Gone => Group::NONE,
        Is::InThePot => POT | CHIP,
        Is::OnTheTable => FELT,
    };
    InteractionGroups::new(CHIP, others, InteractionTestMode::And)
}

fn solid(shape: ColliderBuilder, is: Group) -> ColliderBuilder {
    shape
        .friction(FRICTION)
        .restitution(BOUNCE)
        .collision_groups(InteractionGroups::new(is, CHIP, InteractionTestMode::And))
}

/// The table, on which lies what has jumped out of the pot.
fn the_table() -> ColliderBuilder {
    let half = 1.5;
    let table = ColliderBuilder::cuboid(90.0, half, 90.0);
    solid(table.translation(Vector::new(0.0, TABLE - half, 0.0)), FELT)
}

/// The floor of the pot.
fn the_floor(inside: &Inside) -> ColliderBuilder {
    let half = 1.5;
    let floor = ColliderBuilder::cylinder(half, inside.floor + 2.0);
    let under = Vector::new(0.0, -inside.depth - half, 0.0);
    solid(floor.translation(under), POT)
}

/// One of the leaning walls around the pot, and the part of the unseen ring over it.
fn the_walls(inside: &Inside, wall: usize) -> (ColliderBuilder, ColliderBuilder) {
    let Inside { rim, floor, depth } = *inside;
    let angle = wall as f32 / WALLS as f32 * TAU;
    let around = Rotation::from_rotation_y(-angle);
    let out = Vector::new(angle.cos(), 0.0, angle.sin());
    let up = Vector::new(0.0, 1.0, 0.0);
    let wide = (PI / WALLS as f32).tan() * (rim + 1.2);
    let leaning = (rim - floor).atan2(depth);
    let high = 0.5 * (rim - floor).hypot(depth) + 0.05;
    let half = 0.5 * THICK;
    let middle = 0.5 * (rim + floor) + half * leaning.cos();
    let place = Pose::from_parts(
        out * middle - up * (0.5 * depth + half * leaning.sin()),
        around * Rotation::from_rotation_z(-leaning),
    );
    let lower = ColliderBuilder::cuboid(half, high, wide).position(place);
    let place = Pose::from_parts(out * (rim + 1.0) + up * (0.5 * RING), around);
    let upper = ColliderBuilder::cuboid(0.8, 0.5 * RING, wide + 0.3).position(place);
    (solid(lower, POT), solid(upper, POT))
}
