//! How the chips of one event get where they belong: a bet from beside the number of whoever puts it in into the
//! pots, chips that no longer belong to a pot from there into the new pan, and chips that nobody matched back to
//! whoever bet them. [`tossed`](crate::tossed) shows it.
//!
//! What goes where follows from what everybody has put in before and after the event. A pot holds the chips of
//! each member from one contribution up to another, so the chips that an all-in divides from it are known too.
//! [`piles`](crate::piles) makes the plan. How they fly and fall is worked out [beside the drawing](Later), before
//! any of it is seen. From then on it depends on the time alone, and it ends with the piles that lie there at rest.
//!
//! A pot shows fewer chips than its amount, so each chip stands for a part of what goes that way. The parts make
//! up the whole amount, and a number changes by one of them as its chip leaves or lands.

use std::f32::consts::PI;
use std::thread;

use bevy::prelude::{Vec2, default};
use poker_unfolded::{Chips, Seat};

use crate::chip::{Chip, Seen};
use crate::fall::{self, Fallen, From, Throw, Toss, Track, Where};
use crate::later::Later;
use crate::moving::in_and_out;
use crate::pot::highest;
use crate::vessel::{Place, Vessel};

/// A pot that stands in the middle before the event or after it, from the main pot up.
#[derive(Clone)]
pub struct Stand {
    /// Which one it is at the table, counted from the main pot: after the event, or before if it is gone then.
    pub index: usize,
    /// Which one it was before.
    pub was: Option<usize>,
    pub vessel: &'static Vessel,
    /// A new one comes from behind the one before it. One whose chips have all gone back goes there again.
    pub before: Option<Place>,
    pub after: Option<Place>,
    /// What it holds before, and how its chips lie.
    pub held: Chips,
    pub lay: Vec<Chip>,
}

/// So many chips, which stand for this amount.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    pub pot: usize,
    pub chips: usize,
    pub amount: Chips,
    /// So many of those in the pot are taken away from under the others meanwhile.
    pub sink: usize,
}

/// What goes where at one event, and everything as it was before.
#[derive(Clone)]
pub struct Plan {
    /// Who puts chips in or gets them back, and beside which place on the still.
    pub whose: Seat,
    pub from: Vec2,
    /// Their stack and their commitment before.
    pub stack: Chips,
    pub commitment: Chips,
    pub stands: Vec<Stand>,
    /// What they put into each pot.
    pub bets: Vec<Share>,
    /// What goes from a pan that is no longer needed into another pot, before the pan goes away.
    pub gathered: Vec<(usize, Share)>,
    /// What goes from a pot into a new pan once the bet lies there.
    pub divided: Vec<(usize, Share)>,
    /// What goes back from a pot.
    pub back: Option<Share>,
    /// It makes the falls of one event differ from those of the next.
    pub number: u64,
}

/// What a number on the table counts: the chips of whoever the event is about, or those in a pot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counted {
    Stack,
    Commitment,
    Pot(usize),
}

/// A number changes by so much from this time on.
struct Count {
    at: f32,
    what: Counted,
    by: f32,
}

/// Where a chip is for a part of its way: around which pot, as it is seen where that stands.
struct Part {
    begins: f32,
    pot: usize,
    seen: Seen,
    track: Track,
}

/// All of it from when the first chip leaves until everything lies still.
struct WorkedOut {
    /// For each chip one part after the other: those that lay in the pots, from the main pot up, and then those of
    /// the bet.
    ways: Vec<Vec<Part>>,
    /// When the pots begin to go to their new places, and how long they take.
    slides: f32,
    slides_for: f32,
    counts: Vec<Count>,
    /// When a chip lands in which pot.
    lands: Vec<(f32, usize)>,
    ends: f32,
}

/// Where a chip is now.
pub struct Now {
    pub chip: Chip,
    pub is: Where,
    pub pot: usize,
    /// How the lengths around it are seen on the still.
    pub seen: Seen,
}

/// What a number says now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub chips: Chips,
    /// How far it is on the way to the next one, from −0.5 to 0.5. A fast count is never between two.
    pub between: f32,
    /// How many times as large it is.
    pub swells: f32,
    /// How far to the right it is shaken, in pixels of the still.
    pub shakes: f32,
}

/// The time from one chip of a bet to the next. The more there are, the faster they come.
pub fn apart(chips: usize) -> f32 {
    (0.17 - 0.005 * chips as f32).clamp(FAST, 0.16)
}
const FAST: f32 = 0.07;

/// The same for chips that go from one pot to another. They are all on their way after so long.
fn apart_between_pots(chips: usize) -> f32 {
    FAST.min(3.0 / chips as f32)
}

/// How long a pot takes to its new place, unless a chip comes into it earlier.
const SLIDES: f32 = 0.5;
/// How long after the last chip has left a pot to go back the pots go to their new places.
const AFTER_THE_LAST: f32 = 0.3;

/// How long a number takes from one chip to the next, and a stack that is empty to stand still again.
const COUNTS: f32 = 0.16;
const SHAKES: f32 = 0.6;

/// How long a pot trembles under a chip.
const TREMBLES: f32 = 0.4;

fn smooth(part: f32) -> f32 {
    in_and_out(part.clamp(0.0, 1.0))
}

impl Share {
    /// How much each of its chips stands for.
    fn parts(&self) -> impl Iterator<Item = f32> + use<> {
        let (chips, amount) = (self.chips.max(1) as u64, u64::from(self.amount));
        let up_to = move |chip: u64| (amount * chip + chips / 2) / chips;
        (0..chips).map(move |chip| (up_to(chip + 1) - up_to(chip)) as f32)
    }
}

/// The chips of these shares in the order in which they leave, as evenly mixed as they can be: of which share each
/// is, and how much it stands for.
fn mixed(shares: &[Share]) -> Vec<(usize, f32)> {
    let chips = shares.iter().enumerate().flat_map(|(index, share)| {
        let when = move |chip: usize| (chip as f32 + 0.5) / share.chips as f32;
        let parts = share.parts().enumerate();
        parts.map(move |(chip, part)| (when(chip), index, part))
    });
    let mut chips: Vec<(f32, usize, f32)> = chips.collect();
    chips.sort_by(|one, other| one.0.total_cmp(&other.0));
    chips.into_iter().map(|it| (it.1, it.2)).collect()
}

/// So many of these chips from the top, the highest first.
fn from_the_top(lie: &[(usize, Chip)], chips: usize) -> Vec<(usize, Chip)> {
    let mut from_the_top = lie.to_vec();
    from_the_top.sort_by(|(_, one), (_, other)| other.at.y.total_cmp(&one.at.y));
    from_the_top.truncate(chips);
    from_the_top
}

impl Plan {
    /// Whether chips that lie in a pot belong to another one afterwards.
    fn divides(&self) -> bool {
        !self.divided.is_empty() || !self.gathered.is_empty()
    }

    fn stands_still(&self) -> bool {
        self.stands.iter().all(|it| it.before == it.after)
    }

    fn lay(&self) -> usize {
        self.stands.iter().map(|it| it.lay.len()).sum()
    }

    /// How many chips there are in all of it.
    fn chips(&self) -> usize {
        self.lay() + self.bets.iter().map(|it| it.chips).sum::<usize>()
    }

    /// Lets these chips fall into a pot where it stands.
    fn throw(&self, share: &Share, place: &Place, tosses: Vec<Toss>, is_divided: bool) -> Throw {
        let Share { pot, amount, .. } = *share;
        let index = self.stands[pot].index;
        let which = (index as u64) << 44 ^ u64::from(is_divided) << 43;
        Throw {
            into: &self.stands[pot].vessel.inside,
            seen: self.stands[pot].vessel.seen(place),
            tosses,
            sink: share.sink,
            number: self.number ^ which ^ u64::from(amount),
            highest: highest(index, place),
        }
    }

    fn work_out(&self) -> WorkedOut {
        let mut all = WorkedOut {
            ways: (0..self.chips()).map(|_| Vec::new()).collect(),
            slides: 0.0,
            slides_for: SLIDES,
            counts: Vec::new(),
            lands: Vec::new(),
            ends: 0.0,
        };
        let mut lie = Vec::new();
        let mut first = 0;
        for stand in &self.stands {
            let chips = stand.lay.iter().enumerate();
            lie.push(chips.map(|(it, chip)| (first + it, *chip)).collect());
            first += stand.lay.len();
        }
        self.bet(&mut all, &mut lie);
        if !self.gathered.is_empty() {
            let begins = all.ends;
            self.go_over(&mut all, &mut lie, &self.gathered, begins, |it| it.before);
        }
        if self.divides() {
            all.slides = all.ends;
        } else {
            // The chips of a bet fly to where the pots stand afterwards.
            let bet = all.ways[self.lay()..].iter().flatten();
            let comes_in = bet.map(|it| it.track.comes_in());
            all.slides_for = comes_in.fold(SLIDES, f32::min);
        }
        if !self.divided.is_empty() {
            let begins = all.slides + SLIDES;
            self.go_over(&mut all, &mut lie, &self.divided, begins, |it| it.after);
        }
        self.go_back(&mut all, &lie);
        let slid = match self.stands_still() {
            true => 0.0,
            false => all.slides + all.slides_for + APPEARS,
        };
        let counted = all.counts.iter().map(|it| it.at + COUNTS);
        all.ends = counted.fold(all.ends.max(slid), f32::max);
        if let Some(empty) = all.is_empty_from(self) {
            all.ends = all.ends.max(empty + SHAKES);
        }
        all
    }

    /// Whoever bets throws their chips, and they fall on what lies in each pot.
    fn bet(&self, all: &mut WorkedOut, lie: &mut [Vec<(usize, Chip)>]) {
        let mixed = mixed(&self.bets);
        let apart = apart(mixed.len());
        let mut falls: Vec<(Vec<usize>, Vec<Toss>)> = vec![default(); self.bets.len()];
        for (index, (share, part)) in mixed.into_iter().enumerate() {
            let leaves = apart * index as f32;
            falls[share].0.push(self.lay() + index);
            falls[share].1.push(Toss {
                leaves,
                from: From::Hand(self.from),
            });
            all.counts.extend([
                Count::new(leaves, Counted::Stack, -part),
                Count::new(leaves, Counted::Commitment, part),
            ]);
        }
        let falls = self
            .bets
            .iter()
            .zip(falls)
            .map(|(share, (thrown, tosses))| {
                let stand = &self.stands[share.pot];
                // Where it is divided afterwards, the bet still falls into the pots as they were.
                let place = match self.divides() {
                    true => stand.before,
                    false => stand.after,
                };
                let place = place.expect("a pot for the bet");
                let chips = lie[share.pot].iter().map(|it| it.0).chain(thrown);
                let lay = lie[share.pot].iter().map(|it| it.1).collect();
                let throw = self.throw(share, &place, tosses, false);
                (*share, chips.collect(), lay, throw)
            });
        let falls: Vec<_> = falls.collect();
        for (share, chips, throw, fallen) in fallen(falls) {
            lie[share.pot] = all.falls(0.0, &share, chips, &throw, fallen);
        }
    }

    /// Chips that no longer belong to a pot fly from the top of it into another one, while both stand here.
    fn go_over(
        &self,
        all: &mut WorkedOut,
        lie: &mut [Vec<(usize, Chip)>],
        moved: &[(usize, Share)],
        begins: f32,
        stands: fn(&Stand) -> Option<Place>,
    ) {
        let seen = |pot: usize| {
            let place = stands(&self.stands[pot]).expect("where it stands");
            (place, self.stands[pot].vessel.seen(&place))
        };
        let falls = moved.iter().map(|(from, share)| {
            let (_, was_seen) = seen(*from);
            let (place, seen) = seen(share.pot);
            let apart = apart_between_pots(share.chips);
            let leave = from_the_top(&lie[*from], share.chips);
            lie[*from].retain(|it| !leave.iter().any(|gone| gone.0 == it.0));
            let tosses = leave.iter().enumerate().map(|(index, (_, chip))| Toss {
                leaves: apart * index as f32,
                from: From::Pot(chip.seen_around(&was_seen, &seen)),
            });
            let throw = self.throw(share, &place, tosses.collect(), true);
            for (index, part) in share.parts().enumerate() {
                let leaves = begins + apart * index as f32;
                all.counts
                    .push(Count::new(leaves, Counted::Pot(*from), -part));
            }
            let (there, lay): (Vec<usize>, Vec<Chip>) = lie[share.pot].iter().copied().unzip();
            let chips = there.into_iter().chain(leave.into_iter().map(|it| it.0));
            (*share, chips.collect(), lay, throw)
        });
        let falls: Vec<_> = falls.collect();
        for (share, chips, throw, fallen) in fallen(falls) {
            lie[share.pot] = all.falls(begins, &share, chips, &throw, fallen);
        }
    }

    /// Chips that nobody matched are taken from the top, and fly back.
    fn go_back(&self, all: &mut WorkedOut, lie: &[Vec<(usize, Chip)>]) {
        let Some(share) = self.back else {
            return;
        };
        let stand = &self.stands[share.pot];
        let seen = stand.vessel.seen(&stand.before.expect("where they lay"));
        let leave = from_the_top(&lie[share.pot], share.chips);
        let apart = apart(leave.len());
        for (index, ((chip, lies), part)) in leave.into_iter().zip(share.parts()).enumerate() {
            let leaves = apart * index as f32;
            let number = self.number ^ (index as u64) << 20;
            let track = fall::thrown_back(&lies, &seen, self.from, leaves, number);
            let arrives = track.lands;
            all.counts.extend([
                Count::new(leaves, Counted::Pot(share.pot), -part),
                Count::new(arrives, Counted::Commitment, -part),
                Count::new(arrives, Counted::Stack, part),
            ]);
            all.ends = all.ends.max(arrives);
            all.slides = leaves + AFTER_THE_LAST;
            all.ways[chip].push(Part {
                begins: 0.0,
                pot: share.pot,
                seen,
                track,
            });
        }
    }
}

type Falls = (Share, Vec<usize>, Vec<Chip>, Throw);

/// Lets chips fall into several pots at once. None knows of the others.
fn fallen(falls: Vec<Falls>) -> Vec<(Share, Vec<usize>, Throw, Fallen)> {
    thread::scope(|scope| {
        let falls = falls.into_iter().map(|(share, chips, lay, throw)| {
            scope.spawn(move || {
                let fallen = fall::after(&lay, &throw);
                (share, chips, throw, fallen)
            })
        });
        let falls: Vec<_> = falls.collect();
        let falls = falls.into_iter();
        falls.map(|it| it.join().expect("a fall")).collect()
    })
}

/// How long the faces beside a new pan take to come.
pub const APPEARS: f32 = 0.25;

impl Count {
    fn new(at: f32, what: Counted, by: f32) -> Self {
        Count { at, what, by }
    }
}

impl WorkedOut {
    /// Takes in a fall that begins then, and says how these chips lie afterwards. Of its tracks the first are of
    /// those that lay in the pot.
    fn falls(
        &mut self,
        begins: f32,
        share: &Share,
        chips: Vec<usize>,
        throw: &Throw,
        fallen: Fallen,
    ) -> Vec<(usize, Chip)> {
        let lay = chips.len() - throw.tosses.len();
        let thrown = fallen.tracks[lay..].iter();
        for (track, part) in thrown.zip(share.parts()) {
            let lands = begins + track.lands;
            self.counts
                .push(Count::new(lands, Counted::Pot(share.pot), part));
            self.lands.push((lands, share.pot));
        }
        self.ends = self.ends.max(begins + fallen.ends);
        let mut lie = Vec::new();
        for (chip, track) in chips.into_iter().zip(fallen.tracks) {
            if track.gone.is_none() {
                lie.push((chip, track.end()));
            }
            self.ways[chip].push(Part {
                begins,
                pot: share.pot,
                seen: throw.seen,
                track,
            });
        }
        lie
    }

    /// When the last chip of a stack leaves, if none is left.
    fn is_empty_from(&self, plan: &Plan) -> Option<f32> {
        let all: Chips = plan.bets.iter().map(|it| it.amount).sum();
        let leaves = self.counts.iter().filter(|it| it.what == Counted::Stack);
        let last = leaves.map(|it| it.at).reduce(f32::max);
        last.filter(|_| all > 0 && all == plan.stack)
    }
}

/// The chips of one event on their way.
pub struct Tossing {
    plan: Plan,
    worked_out: Later<WorkedOut>,
}

impl PartialEq for Tossing {
    /// There is only one for each event.
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Tossing {
    /// Works it out on a thread of its own. Until that is done everything is as it was before.
    pub fn begin(plan: Plan) -> Self {
        let its = plan.clone();
        let worked_out = Later::begin(move || its.work_out());
        Tossing { plan, worked_out }
    }

    /// How long all of it takes, in seconds, once it is worked out.
    pub fn takes(&self) -> Option<f32> {
        self.worked_out.if_here().map(|it| it.ends)
    }

    /// Waits until it is worked out.
    #[cfg(any(test, feature = "undrawn"))]
    pub fn wait(&self) {
        self.worked_out.get();
    }

    fn here(&self) -> Option<&WorkedOut> {
        self.worked_out.if_here()
    }

    /// How the chips lie in the end in each pot that stands there then.
    pub fn rest(&self) -> Vec<Vec<Chip>> {
        let ends = self.worked_out.get().ends;
        let lie = (0..self.chips()).filter_map(|chip| self.chip(chip, ends + 1.0));
        let lie: Vec<Now> = lie.collect();
        let stands = self.plan.stands.iter().enumerate();
        let stands = stands.filter(|(_, stand)| stand.after.is_some());
        let piles = stands.map(|(pot, _)| {
            let its = lie.iter().filter(|it| it.pot == pot);
            its.map(|it| it.chip).collect()
        });
        piles.collect()
    }

    pub fn whose(&self) -> Seat {
        self.plan.whose
    }

    pub fn stands(&self) -> &[Stand] {
        &self.plan.stands
    }

    /// How many chips there are. Each keeps its number for all of it.
    pub fn chips(&self) -> usize {
        self.plan.chips()
    }

    /// How a chip lay before anything moved, if it lay there.
    fn lay(&self, chip: usize) -> Option<Now> {
        let mut first = 0;
        for (pot, stand) in self.plan.stands.iter().enumerate() {
            if let Some(lay) = stand.lay.get(chip - first) {
                let place = stand.before.expect("where it lay");
                return Some(Now {
                    chip: *lay,
                    is: Where::InThePot,
                    pot,
                    seen: stand.vessel.seen(&place),
                });
            }
            first += stand.lay.len();
        }
        None
    }

    /// Where a chip is so many seconds after the first one has left, if it is to be seen.
    pub fn chip(&self, chip: usize, time: f32) -> Option<Now> {
        let parts = self.here().into_iter().flat_map(|it| &it.ways[chip]);
        let begun = parts.take_while(|it| time >= it.begins + it.track.leaves);
        let Some(part) = begun.last() else {
            return self.lay(chip);
        };
        let (chip, is) = part.track.at(time - part.begins)?;
        Some(Now {
            chip,
            is,
            pot: part.pot,
            seen: part.seen,
        })
    }

    /// How far the pots have come to their new places, from 0 to 1.
    pub fn slid(&self, time: f32) -> f32 {
        let slid = self.here().map(|it| (time - it.slides) / it.slides_for);
        smooth(slid.unwrap_or(0.0))
    }

    /// How far whatever comes with a new pan has come, from 0 to 1.
    pub fn appeared(&self, time: f32) -> f32 {
        let appeared = self
            .here()
            .map(|it| (time - it.slides - it.slides_for) / APPEARS);
        smooth(appeared.unwrap_or(0.0))
    }

    /// Where a pot stands now.
    pub fn place(&self, pot: usize, time: f32) -> Place {
        let stand = &self.plan.stands[pot];
        let behind = |width: f32, place_of: fn(&Stand) -> Option<Place>| {
            let nearer = self.plan.stands[..pot].iter().rev();
            let place = nearer.filter_map(place_of).next()?;
            Some(Place {
                left: place.left + 0.5 * (place.width - width),
                foot: place.foot - 4.0,
                width,
            })
        };
        let (before, after) = (stand.before, stand.after);
        let its = before.or(after).expect("a place before or after");
        let from = before.or_else(|| behind(its.width, |it| it.before));
        let to = after.or_else(|| behind(its.width, |it| it.after));
        let (from, to) = (from.unwrap_or(its), to.unwrap_or(its));
        let far = self.slid(time);
        let between = |one: f32, other: f32| one + (other - one) * far;
        Place {
            left: between(from.left, to.left),
            foot: between(from.foot, to.foot),
            width: between(from.width, to.width),
        }
    }

    /// How far down a pot is shaken by the chips that land in it, in pixels of the still, and how far it is turned
    /// clockwise, in radians.
    pub fn trembles(&self, pot: usize, time: f32) -> (f32, f32) {
        let lands = self.here().into_iter().flat_map(|it| &it.lands).enumerate();
        let lands = lands.filter(|(_, it)| it.1 == pot && time > it.0 && time < it.0 + TREMBLES);
        let trembles = lands.map(|(index, (at, _))| {
            let passed = time - at;
            let by = (-13.0 * passed).exp() * (48.0 * passed).sin();
            (1.5 * by, if index % 2 == 0 { -by } else { by } * 0.0032)
        });
        trembles.fold((0.0, 0.0), |all, one| (all.0 + one.0, all.1 + one.1))
    }

    /// What a number was before.
    fn was(&self, what: Counted) -> Chips {
        match what {
            Counted::Stack => self.plan.stack,
            Counted::Commitment => self.plan.commitment,
            Counted::Pot(pot) => self.plan.stands[pot].held,
        }
    }

    /// The most that a number says meanwhile, which has to have room.
    pub fn most(&self, what: Counted) -> Chips {
        let sum = |shares: &mut dyn Iterator<Item = &Share>| shares.map(|it| it.amount).sum();
        let plan = &self.plan;
        let comes: Chips = match what {
            Counted::Stack => sum(&mut plan.back.iter()),
            Counted::Commitment => sum(&mut plan.bets.iter()),
            Counted::Pot(pot) => {
                let moved = plan.gathered.iter().chain(&plan.divided).map(|it| &it.1);
                sum(&mut plan.bets.iter().chain(moved).filter(|it| it.pot == pot))
            }
        };
        self.was(what) + comes
    }

    /// What a number says now.
    pub fn reads(&self, what: Counted, time: f32) -> Reading {
        let counts = self.here().into_iter().flat_map(|it| &it.counts);
        let counts = counts.filter(|it| it.what == what);
        let (mut moved, mut moved_before, mut swells) = (0.0, 0.0, 0.0);
        for count in counts.filter(|it| time >= it.at) {
            let passed = time - count.at;
            moved += count.by * smooth(passed / COUNTS);
            moved_before += count.by * smooth((passed - 0.05) / COUNTS);
            let strength = match what {
                Counted::Stack => (count.by.abs() / 16.0).clamp(0.12, 0.8),
                Counted::Commitment => 0.4,
                Counted::Pot(_) if count.by > 0.0 => 0.42,
                Counted::Pot(_) => 0.1,
            };
            swells += strength * (-8.0 * passed).exp();
        }
        // Both numbers of whoever bets go by the same whole chips, so that none is lost between them.
        let whole = moved.round();
        let calm = (1.15 - 0.8 * (moved - moved_before).abs()).clamp(0.0, 1.0);
        let empty = self.here().and_then(|it| it.is_empty_from(&self.plan));
        let empty = empty.filter(|at| what == Counted::Stack && time > *at);
        let shakes = empty.map_or(0.0, |at| {
            let passed = time - at;
            5.0 * (20.0 * PI * passed).sin() * (-7.0 * passed).exp()
        });
        Reading {
            chips: (i64::from(self.was(what)) + whole as i64).max(0) as Chips,
            between: (moved - whole) * calm,
            swells: 1.0 + 0.16 * (1.0 - (-1.1 * swells).exp()),
            shakes,
        }
    }
}
