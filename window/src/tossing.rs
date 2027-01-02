//! How the chips of one event get where they belong: a bet from beside the number of whoever puts it in into the
//! pots, chips that no longer belong to a pot from there into the new pan, and chips that nobody matched back to
//! whoever bet them. A pot goes to whoever won it with its chips in it, and comes back empty for the next hand. The
//! chips of one that is split fly to whoever shares it. Where none fly, because somebody has bought chips, their
//! stack only counts up. [`tossed`](crate::tossed) shows it.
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

/// A pot that stands on the table before the event or after it: those in the middle from the main pot up, and then
/// those that somebody has won already.
#[derive(Clone)]
pub struct Stand {
    /// Which one it is at the table, counted from the main pot: after the event, or before if it is gone then.
    pub index: usize,
    /// Which one in the middle it was before.
    pub was: Option<usize>,
    pub vessel: &'static Vessel,
    /// A new one comes from behind the one before it. One whose chips have all gone back goes there again.
    pub before: Option<Place>,
    pub after: Option<Place>,
    pub fate: Fate,
    /// What it holds before, and how its chips lie.
    pub held: Chips,
    pub lay: Vec<Chip>,
}

/// What becomes of a pot at the event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// It stays in the middle, though others can come and go there.
    Stays,
    /// It goes to whoever wins it.
    IsWon,
    /// It stands at whoever has won it already.
    WasWon,
    /// It comes back from there to the middle.
    ComesBack,
    /// Its chips fly to everybody who gets some of them, and then it goes away where it stands.
    PaysOut,
}

impl Fate {
    /// Whether it goes to whoever wins it, or comes back from there.
    fn is_carried(self) -> bool {
        matches!(self, Fate::IsWon | Fate::ComesBack)
    }

    /// Whether it has the gold light of one that is won, before the event or after it.
    pub fn shines(self) -> bool {
        matches!(self, Fate::IsWon | Fate::WasWon | Fate::ComesBack)
    }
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

/// Somebody whose numbers an event changes.
#[derive(Clone)]
pub struct Theirs {
    pub seat: Seat,
    /// Their chips leave beside this place on the still, and come back there.
    pub beside: Vec2,
    /// Their stack and their commitment before.
    pub stack: Chips,
    pub commitment: Chips,
}

/// So many chips by which a stack counts up without any in the air, and in how many seconds.
#[derive(Clone)]
pub struct Paid {
    /// Which one of [those](Plan::whose) gets them.
    pub to: usize,
    pub amount: Chips,
    pub takes: f32,
}

/// What goes where at one event, and everything as it was before.
#[derive(Clone, Default)]
pub struct Plan {
    /// Whoever puts chips in or gets some. Only one puts some in, who is the first.
    pub whose: Vec<Theirs>,
    pub stands: Vec<Stand>,
    /// What they put into each pot.
    pub bets: Vec<Share>,
    /// What goes from a pan that is no longer needed into another pot, before the pan goes away.
    pub gathered: Vec<(usize, Share)>,
    /// What goes from a pot into a new pan once the bet lies there.
    pub divided: Vec<(usize, Share)>,
    /// What goes from a pot to whom of these.
    pub back: Vec<(usize, Share)>,
    /// What comes to their stacks once the pots stand where they belong.
    pub paid: Vec<Paid>,
    /// The chips in the pots go, as the next hand begins.
    pub empties: bool,
    /// The pot was not there before.
    pub comes: bool,
    /// It makes the falls of one event differ from those of the next.
    pub number: u64,
}

/// What a number on the table counts: the chips of somebody at the table, or those in a pot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counted {
    Stack(Seat),
    Commitment(Seat),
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

/// A separate handful for each throw into a pot or to a receiving stack.
#[derive(Clone, Copy)]
pub enum Destination {
    Pot(f32),
    Stack(Seat),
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
    /// First contact of each handful, including a separate throw between pots.
    handfuls: Vec<(f32, Destination)>,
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

/// How much can be seen of a pot, of the gold light around it and of its number, each from 0 to 1.
pub struct ThereOfAPot {
    pub pot: f32,
    pub light: f32,
    pub number: f32,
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

/// How long a pot is on its way to whoever won it, how high it is lifted in pixels of the still, and how far it
/// sways, in radians. And how long it takes to come back, while its chips go faster.
const TO_THE_WINNER: f32 = 0.95;
const LIFTED: f32 = 26.0;
const SWAYS: f32 = 0.045;
const COMES_BACK: f32 = 0.9;
const EMPTIES: f32 = 0.35;

/// How long the first pot of an evening takes to come.
pub const COMES: f32 = 0.5;

/// How long after the pot is awarded the first chip of one that is split leaves, how long the next ones follow, and
/// when the pot goes: so long before the last chip arrives, and in so many seconds.
const SPLIT: f32 = 0.15;
const SPLIT_APART: f32 = 0.021;
const SPLIT_GOES: (f32, f32) = (0.25, 0.35);

/// A stack that counts up does so in so many steps at most.
const STEPS: usize = 26;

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

    /// How long a pot takes to whoever won it, or from there back to the middle, if one goes.
    fn carries(&self) -> Option<f32> {
        self.stands.iter().find_map(|it| match it.fate {
            Fate::IsWon => Some(TO_THE_WINNER),
            Fate::ComesBack => Some(COMES_BACK),
            Fate::Stays | Fate::WasWon | Fate::PaysOut => None,
        })
    }

    /// The pot whose chips all fly away, if there is one.
    fn pays_out(&self) -> Option<usize> {
        self.stands.iter().position(|it| it.fate == Fate::PaysOut)
    }

    /// What new faces beside a pan take to come.
    fn new_faces(&self) -> f32 {
        let comes_or_goes = |it: &Stand| it.fate != Fate::PaysOut && it.before != it.after;
        match self.carries().is_none() && self.stands.iter().any(comes_or_goes) {
            true => APPEARS,
            false => 0.0,
        }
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
            handfuls: Vec::new(),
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
        if let Some(takes) = self.carries() {
            all.slides_for = takes;
        } else if self.divides() {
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
        if self.stands.iter().any(|it| it.before != it.after) {
            all.ends = all.ends.max(all.slides + all.slides_for + self.new_faces());
        }
        self.pay(&mut all);
        all.handfuls.sort_by(|a, b| a.0.total_cmp(&b.0));
        let counted = all.counts.iter().map(|it| it.at + COUNTS);
        all.ends = counted.fold(all.ends, f32::max);
        if let Some(empty) = all.is_empty_from(self) {
            all.ends = all.ends.max(empty + SHAKES);
        }
        all
    }

    /// Whoever bets throws their chips, and they fall on what lies in each pot.
    fn bet(&self, all: &mut WorkedOut, lie: &mut [Vec<(usize, Chip)>]) {
        let mixed = mixed(&self.bets);
        let apart = apart(mixed.len());
        let Some(whose) = self.whose.first() else {
            return;
        };
        let mut falls: Vec<(Vec<usize>, Vec<Toss>)> = vec![default(); self.bets.len()];
        for (index, (share, part)) in mixed.into_iter().enumerate() {
            let leaves = apart * index as f32;
            falls[share].0.push(self.lay() + index);
            falls[share].1.push(Toss {
                leaves,
                from: From::Hand(whose.beside),
            });
            all.counts.extend([
                Count::new(leaves, Counted::Stack(whose.seat), -part),
                Count::new(leaves, Counted::Commitment(whose.seat), part),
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

    /// Chips that nobody matched are taken from the top, and fly back. So do those of a pot that is split, to one
    /// after the other.
    fn go_back(&self, all: &mut WorkedOut, lie: &[Vec<(usize, Chip)>]) {
        let Some((_, Share { pot, .. })) = self.back.first() else {
            return;
        };
        let stand = &self.stands[*pot];
        let seen = stand.vessel.seen(&stand.before.expect("where they lay"));
        let shares: Vec<Share> = self.back.iter().map(|it| it.1).collect();
        let mixed = mixed(&shares);
        let leave = from_the_top(&lie[*pot], mixed.len());
        let (begins, apart) = match stand.fate {
            Fate::PaysOut => (SPLIT, SPLIT_APART),
            _ => (0.0, apart(leave.len())),
        };
        let mut first = vec![f32::INFINITY; shares.len()];
        for (index, ((chip, lies), (share, part))) in leave.into_iter().zip(mixed).enumerate() {
            let whose = &self.whose[self.back[share].0];
            let leaves = begins + apart * index as f32;
            let number = self.number ^ (index as u64) << 20;
            let track = fall::thrown_back(&lies, &seen, whose.beside, leaves, number);
            let arrives = track.lands;
            first[share] = first[share].min(arrives);
            all.counts.extend([
                Count::new(leaves, Counted::Pot(*pot), -part),
                Count::new(arrives, Counted::Stack(whose.seat), part),
            ]);
            if whose.commitment > 0 {
                let commitment = Counted::Commitment(whose.seat);
                all.counts.push(Count::new(arrives, commitment, -part));
            }
            all.ends = all.ends.max(arrives);
            all.slides = leaves + AFTER_THE_LAST;
            all.ways[chip].push(Part {
                begins: 0.0,
                pot: *pot,
                seen,
                track,
            });
        }
        for (at, &(to, _)) in first.into_iter().zip(&self.back) {
            all.handfuls
                .push((at, Destination::Stack(self.whose[to].seat)));
        }
        if stand.fate == Fate::PaysOut {
            let (before_the_last, takes) = SPLIT_GOES;
            (all.slides, all.slides_for) = (all.ends - before_the_last, takes);
        }
    }

    /// Stacks count up once what they get has arrived. Whoever shares a pot with fewer chips than winners and gets
    /// none of them waits for those that fly.
    fn pay(&self, all: &mut WorkedOut) {
        let pays_out = self.pays_out();
        let begins = match pays_out {
            Some(_) => all.ends,
            None => self.carries().unwrap_or(0.0),
        };
        for Paid { to, amount, takes } in &self.paid {
            // A very small split can show fewer chips than winners.
            if pays_out.is_some() {
                all.handfuls
                    .push((begins, Destination::Stack(self.whose[*to].seat)));
            }
            let gone = pays_out.map(|pot| Count::new(SPLIT, Counted::Pot(pot), -(*amount as f32)));
            all.counts.extend(gone);
            let steps = Share {
                pot: 0,
                chips: STEPS.min(*amount as usize),
                amount: *amount,
                sink: 0,
            };
            let apart = takes / steps.chips.max(1) as f32;
            let stack = Counted::Stack(self.whose[*to].seat);
            let counts = steps.parts().enumerate();
            let counts = counts.map(|(it, by)| Count::new(begins + apart * it as f32, stack, by));
            all.counts.extend(counts);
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
        if let Some(first) = thrown.clone().map(|track| track.lands).reduce(f32::min) {
            self.handfuls
                .push((begins + first, Destination::Pot(throw.seen.middle.x)));
        }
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
        let whose = plan.whose.first()?;
        let stack = Counted::Stack(whose.seat);
        let leaves = self.counts.iter().filter(|it| it.what == stack);
        let last = leaves.map(|it| it.at).reduce(f32::max);
        last.filter(|_| all > 0 && all == whose.stack)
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
    /// Where the whole pot travelling to a winner is in this picture.
    pub fn to_winner(&self, time: f32) -> Option<f32> {
        let pot = self
            .plan
            .stands
            .iter()
            .position(|it| it.fate == Fate::IsWon)?;
        let here = self.place(pot, time);
        Some(here.left + 0.5 * here.width)
    }

    /// When and where each handful arrives.
    pub fn handfuls(&self) -> &[(f32, Destination)] {
        self.here().map_or(&[], |all| &all.handfuls)
    }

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

    /// How the chips lie in the end in each pot that stands in the middle then.
    pub fn rest(&self) -> Vec<Vec<Chip>> {
        let ends = self.worked_out.get().ends;
        let lie = (0..self.chips()).filter_map(|chip| self.chip(chip, ends + 1.0));
        let lie: Vec<Now> = lie.collect();
        let stands = self.plan.stands.iter().enumerate();
        let lies_there = |stand: &Stand| matches!(stand.fate, Fate::Stays | Fate::ComesBack);
        let stands = stands.filter(|(_, stand)| stand.after.is_some() && lies_there(stand));
        let piles = stands.map(|(pot, _)| {
            let its = lie.iter().filter(|it| it.pot == pot);
            its.map(|it| it.chip).collect()
        });
        piles.collect()
    }

    /// The numbers of whoever sits here before, if the event changes them.
    fn of(&self, seat: Seat) -> Option<&Theirs> {
        self.plan.whose.iter().find(|it| it.seat == seat)
    }

    /// Whether this is a number that it changes.
    pub fn counts(&self, what: Counted) -> bool {
        match what {
            Counted::Stack(seat) | Counted::Commitment(seat) => self.of(seat).is_some(),
            Counted::Pot(pot) => pot < self.plan.stands.len(),
        }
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

    /// How much can be seen of the chips that lie in the pots, from 0 to 1. Before the next hand they go.
    pub fn chips_there(&self, time: f32) -> f32 {
        match self.plan.empties && self.here().is_some() {
            true => 1.0 - smooth(time / EMPTIES),
            false => 1.0,
        }
    }

    /// Where a chip is so many seconds after the first one has left, if it is to be seen.
    pub fn chip(&self, chip: usize, time: f32) -> Option<Now> {
        if self.chips_there(time) == 0.0 {
            return None;
        }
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
        in_and_out(self.carried(time))
    }

    /// How far whatever comes with a new pan has come, from 0 to 1.
    pub fn appeared(&self, time: f32) -> f32 {
        let appeared = self
            .here()
            .map(|it| (time - it.slides - it.slides_for) / APPEARS);
        smooth(appeared.unwrap_or(0.0))
    }

    /// When the pot of this event has come to whoever won it, or is gone from the middle.
    pub fn has_gone(&self) -> Option<f32> {
        self.here().map(|it| it.slides + it.slides_for)
    }

    /// When this number says more than 0 for the first time, if it said 0 before.
    pub fn counts_from(&self, what: Counted) -> Option<f32> {
        let counts = self.here().into_iter().flat_map(|it| &it.counts);
        let its = counts.filter(|it| it.what == what).map(|it| it.at);
        its.reduce(f32::min).map(|first| first + 0.5 * COUNTS)
    }

    /// When this number changes for the last time, if it does.
    pub fn changes_last(&self, what: Counted) -> Option<f32> {
        let counts = self.here().into_iter().flat_map(|it| &it.counts);
        let its = counts.filter(|it| it.what == what).map(|it| it.at);
        its.reduce(f32::max)
    }

    /// Whether this pot goes to whoever won it or comes back from there. Then it passes in front of everything.
    pub fn is_carried(&self, pot: usize, time: f32) -> bool {
        let stand = &self.plan.stands[pot];
        stand.fate.is_carried() && self.slid(time) < 1.0
    }

    /// How much can be seen of a pot and of what belongs to it.
    pub fn there(&self, pot: usize, time: f32) -> ThereOfAPot {
        let stand = &self.plan.stands[pot];
        let slid = self.slid(time);
        ThereOfAPot {
            pot: match stand.fate {
                _ if self.plan.comes && self.here().is_none() => 0.0,
                _ if self.plan.comes => smooth(time / COMES),
                Fate::PaysOut => 1.0 - slid,
                // The main pot has nothing to come from behind.
                _ if stand.before.is_none() && stand.index == 0 => slid,
                _ => 1.0,
            },
            light: match stand.fate {
                Fate::WasWon => 1.0,
                Fate::IsWon => slid,
                Fate::ComesBack => 1.0 - slid,
                Fate::Stays | Fate::PaysOut => 0.0,
            },
            number: match stand.fate {
                Fate::IsWon | Fate::WasWon => 1.0 - smooth(1.6 * self.carried(time)),
                Fate::Stays | Fate::ComesBack | Fate::PaysOut => 1.0,
            },
        }
    }

    /// Which part of its time the way of the pots has taken.
    fn carried(&self, time: f32) -> f32 {
        let passed = self.here().map(|it| (time - it.slides) / it.slides_for);
        passed.unwrap_or(0.0).clamp(0.0, 1.0)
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
        let (before, after) = match stand.fate {
            Fate::PaysOut => (stand.before, stand.before),
            _ => (stand.before, stand.after),
        };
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

    /// How far down a pot is moved on its way to whoever won it, in pixels of the still, and how far it is turned
    /// clockwise, in radians.
    fn sways(&self, pot: usize, time: f32) -> (f32, f32) {
        let stand = &self.plan.stands[pot];
        if stand.fate != Fate::IsWon {
            return (0.0, 0.0);
        }
        let part = self.carried(time);
        let turned = SWAYS * (8.0 * part).sin() * (1.0 - part);
        (-LIFTED * (PI * part).sin(), turned)
    }

    /// The same, and how the chips that land in it shake it.
    pub fn trembles(&self, pot: usize, time: f32) -> (f32, f32) {
        let lands = self.here().into_iter().flat_map(|it| &it.lands).enumerate();
        let lands = lands.filter(|(_, it)| it.1 == pot && time > it.0 && time < it.0 + TREMBLES);
        let trembles = lands.map(|(index, (at, _))| {
            let passed = time - at;
            let by = (-13.0 * passed).exp() * (48.0 * passed).sin();
            (1.5 * by, if index % 2 == 0 { -by } else { by } * 0.0032)
        });
        trembles.fold(self.sways(pot, time), |all, one| {
            (all.0 + one.0, all.1 + one.1)
        })
    }

    /// What a number was before.
    fn was(&self, what: Counted) -> Chips {
        match what {
            Counted::Stack(seat) => self.of(seat).map_or(0, |it| it.stack),
            Counted::Commitment(seat) => self.of(seat).map_or(0, |it| it.commitment),
            Counted::Pot(pot) => self.plan.stands[pot].held,
        }
    }

    /// The most that a number says meanwhile, which has to have room.
    pub fn most(&self, what: Counted) -> Chips {
        let sum = |shares: &mut dyn Iterator<Item = &Share>| shares.map(|it| it.amount).sum();
        let plan = &self.plan;
        let is_theirs = |to: &usize, seat: Seat| plan.whose[*to].seat == seat;
        let comes: Chips = match what {
            Counted::Stack(seat) => {
                let back = plan.back.iter().filter(|it| is_theirs(&it.0, seat));
                let paid = plan.paid.iter().filter(|it| is_theirs(&it.to, seat));
                let paid: Chips = paid.map(|it| it.amount).sum();
                sum(&mut back.map(|it| &it.1)) + paid
            }
            Counted::Commitment(seat) => match plan.whose.first() {
                Some(it) if it.seat == seat => sum(&mut plan.bets.iter()),
                _ => 0,
            },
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
                Counted::Stack(_) => (count.by.abs() / 16.0).clamp(0.12, 0.8),
                Counted::Commitment(_) => 0.4,
                Counted::Pot(_) if count.by > 0.0 => 0.42,
                Counted::Pot(_) => 0.1,
            };
            swells += strength * (-8.0 * passed).exp();
        }
        // Both numbers of whoever bets go by the same whole chips, so that none is lost between them.
        let whole = moved.round();
        let calm = (1.15 - 0.8 * (moved - moved_before).abs()).clamp(0.0, 1.0);
        let empty = self.here().and_then(|it| it.is_empty_from(&self.plan));
        let whose = self.plan.whose.first().map(|it| Counted::Stack(it.seat));
        let empty = empty.filter(|at| whose == Some(what) && time > *at);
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
