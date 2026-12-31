//! How chips fall into the pot or into the pan of a side pot, by the physics library Rapier. A fall is worked
//! out at once, in steps of a fixed length, and it tells how the chips lie once everything is still or the time
//! for it is up. It never knows a card.
//!
//! It counts as [`chip`](crate::chip) does, from the middle of the rim. What is said of the pot here holds for a
//! pan too.
//!
//! Some chips miss the pot, or jump over the rim onto the table. Some come to rest on the rim, where only the
//! unseen ring over it holds them, or so high that they would cover the number of the member across. They are
//! picked up and tossed in once more, as anybody at the table would. None is left on the table.

use std::f32::consts::{PI, TAU};

use bevy::math::{Quat, Vec2, Vec3};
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
const TABLE: f32 = -6.5;

/// So long is a step, and so strong gravity.
const STEP: f32 = 1.0 / 90.0;
const GRAVITY: f32 = 270.0;
const FRICTION: f32 = 0.45;
const BOUNCE: f32 = 0.28;

/// The time from one chip to the next, and the most that a whole bet takes to leave. A bet of 200 still has 0.07
/// seconds from chip to chip.
const BETWEEN_CHIPS: f32 = 0.1;
const BET: f32 = 3.8;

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

/// Chips that somebody throws into a pot.
pub struct Throw {
    pub into: &'static Inside,
    /// How it is seen on the still, where it stands.
    pub seen: Seen,
    /// Where they leave, on the still.
    pub from: Vec2,
    pub chips: usize,
    /// The same number gives the same fall.
    pub number: u64,
    /// What comes to rest above this height on the still is tossed in once more.
    pub highest: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Is {
    /// It meets nothing on its way until then, and until it is over the pot or has missed it.
    Flying {
        until: f32,
    },
    InThePot,
    OnTheTable,
}

struct Falling {
    body: RigidBodyHandle,
    collider: ColliderHandle,
    is: Is,
    /// When it first touched something low, since it was thrown, tossed or jumped out.
    landed: Option<f32>,
    still_for: f32,
    held: bool,
}

/// The chips in the pot once these have fallen on those that lay there. Those that lay there come first, in
/// their order.
pub fn after(lying: &[Chip], throw: &Throw) -> Vec<Chip> {
    let mut fall = Fall::onto(lying, throw);
    let between = BETWEEN_CHIPS.min(BET / throw.chips.max(1) as f32);
    let mut thrown = 0;
    let mut still_for = 0.0;
    let mut ends = throw.chips as f32 * between + AT_THE_LATEST;
    loop {
        if thrown < throw.chips && fall.time >= thrown as f32 * between {
            fall.throw(throw.from);
            thrown += 1;
        }
        fall.is_last_thrown = thrown == throw.chips;
        let is_still = fall.step();
        still_for = match fall.is_last_thrown && is_still {
            true => still_for + STEP,
            false => 0.0,
        };
        let is_over = still_for > STILL_FOR || fall.time > ends;
        if fall.pick_up(is_over, throw.highest) {
            still_for = 0.0;
            ends = ends.max(fall.time + AT_THE_LATEST);
        } else if is_over {
            return fall.chips();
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
        };
        for chip in lying {
            let [x, y, z, w] = chip.turn.to_array();
            let turn = Rotation::from_xyzw(x, y, z, w);
            let place = Pose::from_parts(vector(chip.at), turn);
            fall.add(RigidBodyBuilder::dynamic().pose(place), Is::InThePot);
        }
        for chip in &mut fall.chips {
            // It has lain there for long.
            chip.landed = Some(-9.0);
            chip.still_for = 9.0;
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
        });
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

    /// The height of the highest chip near the middle, or of the floor.
    fn top(&self) -> f32 {
        let inside = self.chips.iter().filter(|chip| chip.is == Is::InThePot);
        let places = inside.map(|chip| self.world.bodies[chip.body].translation());
        let near = places.filter(|at| at.x.hypot(at.z) < self.inside.part(0.71));
        near.map(|at| at.y).fold(-self.inside.depth, f32::max)
    }

    /// One more chip leaves from here on the still, a little over the table.
    fn throw(&mut self, from: Vec2) {
        let height = TABLE + 0.6;
        let Seen { up, toward, .. } = self.seen;
        let away = (from - self.seen.middle) / self.seen.scale;
        let toward = (away.y + up * height) / toward;
        let takes = 0.56 + 0.09 * self.some();
        // The floor is seen best at the back. A heap has to be lower there than at the front, so that it
        // stays clear of the number of the member across.
        let inside = self.inside;
        let middle = (0.5 * self.top()).clamp(-inside.part(0.21), inside.part(0.17));
        let to = self.over_the_pot(middle, inside.part(0.74));
        let from = Vector::new(away.x + self.about(3.0), height, toward + self.about(2.0));
        let turns = Vector::new(self.about(22.0), self.about(8.0), self.about(22.0));
        let body = RigidBodyBuilder::dynamic()
            .translation(from)
            .linvel(speed(from, to, takes))
            .angvel(turns)
            .ccd_enabled(true);
        let until = self.time + 0.6 * takes;
        self.add(body, Is::Flying { until });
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
        all_still
    }

    /// Lets the chips that come over the pot meet the others, finds those that jump out and those that land,
    /// and slows what has landed.
    fn come_down(&mut self) {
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
                Is::Flying { until } if away < inside.over() && time >= until => {
                    chip.is = Is::InThePot;
                    let speed = body.linvel();
                    let slower = Vector::new(KEPT * speed.x, speed.y, KEPT * speed.z);
                    body.set_linvel(slower, false);
                }
                // It has missed the pot, and lands beside it.
                Is::Flying { until } if at.y < -inside.depth && time >= until => {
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
                Is::Flying { .. } => continue,
                Is::InThePot => at.y < top + 2.5,
                Is::OnTheTable => true,
            };
            let mut pairs = world.narrow_phase.contact_pairs_with(chip.collider);
            if chip.landed.is_none() && is_low && pairs.any(|it| it.has_any_active_contact()) {
                chip.landed = Some(time);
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

    fn chips(&self) -> Vec<Chip> {
        self.chips.iter().map(|chip| self.lies(chip)).collect()
    }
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
        Is::Flying { .. } => Group::NONE,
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
