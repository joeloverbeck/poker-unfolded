//! What lies in the pots after every event of a hand, and how it came there. The game says which pots there are,
//! who can win each, and who can still play for the chips that nobody has matched. All that is decided here is
//! where those chips lie, how many of them are drawn, and [which go where](crate::tossing) at an event.
//!
//! A pot holds the chips of every member from one contribution up to another. So each chip that somebody puts in
//! belongs to one pot, and when an all-in divides a pot it is known how much of what lies there goes.

use std::cmp::Reverse;
use std::ops::Range;
use std::sync::Arc;

use bevy::prelude::*;
use poker_unfolded::{Award, Chips, Event, Moment, Seat, View};

use crate::chip::Chip;
use crate::fall::{self, From, Throw, Toss};
use crate::later::Later;
use crate::pot::{Places, at_the_winners, highest, vessel_of};
use crate::table::lines_of_the_headline;
use crate::tossing::{Fate, Paid, Plan, Share, Stand, Theirs, Tossing, apart};

/// Where the chips of each member leave, beside their number.
pub fn leaves(seat: Seat) -> Vec2 {
    match seat {
        Seat::A => Vec2::new(455.0, 1322.0),
        Seat::B => Vec2::new(392.0, 1222.0),
        Seat::C => Vec2::new(1300.0, 1170.0),
        Seat::D => Vec2::new(2462.0, 1222.0),
    }
}

/// How many chips show the amount of this pot, counted from the main pot. A side pot has half as many as a main
/// pot of its size.
fn shown(index: usize, amount: Chips) -> usize {
    const MOST: f64 = 90.0;
    let half = if index == 0 { 1.0 } else { 0.5 };
    let chips = 3.0 * f64::from(amount).powf(0.55);
    (half * chips.min(MOST).min(f64::from(amount))).round() as usize
}

/// What lies in the pot or in a pan, and who can win it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    pub amount: Chips,
    pub eligible: Vec<Seat>,
    /// It holds the chips of every member from this contribution up to where the next one begins.
    from: Chips,
}

/// What the main pot and each side pot hold, and how many unmatched chips have a pan of their own after them.
/// `had_a_pan` says that of the moment before.
fn held(view: &View, had_a_pan: Option<Chips>) -> (Vec<Held>, Option<Chips>) {
    let mut from = 0;
    let pots = view.pots.iter().map(|pot| {
        let held = Held {
            amount: pot.amount,
            eligible: pot.eligible.clone(),
            from,
        };
        from += pot.contributions.values().max().expect("whoever paid in");
        held
    });
    let mut held: Vec<Held> = pots.collect();
    let Some(unmatched) = &view.unmatched else {
        return (held, None);
    };
    let can_play = |seat: &Seat| unmatched.eligible.contains(seat);
    let have_a_pan = match held.last() {
        None => false,
        // Nobody else can play for them any more, so they stay where they are. When some of them have just been
        // matched, the pan that they had is the last pot now.
        Some(_) if unmatched.eligible == [unmatched.seat] => had_a_pan == Some(unmatched.amount),
        Some(last) => !last.eligible.iter().all(can_play),
    };
    match held.last_mut() {
        Some(last) if !have_a_pan => last.amount += unmatched.amount,
        _ => held.push(Held {
            amount: unmatched.amount,
            eligible: unmatched.eligible.clone(),
            from,
        }),
    }
    (held, have_a_pan.then_some(unmatched.amount))
}

/// Of which contributions this pot holds the chips.
fn holds(pots: &[Held], index: usize) -> Range<Chips> {
    let to = pots.get(index + 1).map_or(Chips::MAX, |next| next.from);
    pots.get(index).map_or(0, |it| it.from)..to
}

/// How many are in all of these.
fn common(ranges: [Range<Chips>; 3]) -> Chips {
    let from = ranges.iter().map(|it| it.start).max().unwrap_or(0);
    let to = ranges.iter().map(|it| it.end).min().unwrap_or(0);
    to.saturating_sub(from)
}

/// A pot that somebody has won, counted from the main pot, or their share of one, and how its chips lie.
#[derive(Clone)]
pub struct Won {
    pub by: Seat,
    pub index: usize,
    /// So much of it is theirs.
    pub holds: Held,
    /// Others have won it too. A share stands in Help alone, and has chips of its own.
    pub is_shared: bool,
    pile: Arc<Later<Vec<Chip>>>,
}

impl Won {
    pub fn pile(&self) -> &[Chip] {
        self.pile.get()
    }
}

/// The pots after an event of the hand, from the main pot up, and how their chips lie then.
pub struct After {
    pub event: Event,
    pub held: Vec<Held>,
    /// So many unmatched chips lie in the last pan and have it to themselves.
    have_a_pan: Option<Chips>,
    /// They stand in the places of so many pots. While one after the other goes to its winner, those that are
    /// left keep their places.
    pub places: usize,
    /// How the chips of each lie, as soon as that [is known](Self::settle).
    piles: Vec<Vec<Chip>>,
    /// Those that have gone to whoever won them, in that order.
    pub won: Vec<Won>,
    /// How the chips of this event come there.
    tossing: Option<Arc<Tossing>>,
}

/// Whose chips move at an event, and how many go in or come back.
enum Goes {
    In(Chips),
    Back(Chips),
}

impl After {
    /// What follows from this event, after which the table is as in `view`.
    pub fn new(event: &Event, view: &View, before: Option<&After>) -> After {
        let (held, have_a_pan) = held(view, before.and_then(|it| it.have_a_pan));
        let places = match (event, before) {
            (Event::PotAwarded(_), Some(before)) => before.places,
            _ => held.len(),
        };
        let mut after = After {
            event: event.clone(),
            held,
            have_a_pan,
            places,
            piles: Vec::new(),
            won: before.map_or(Vec::new(), |it| it.won.clone()),
            tossing: None,
        };
        // Nothing else may make a difference to a fall, least of all the cards or how they were shuffled.
        let Moment { hand, position } = view.moment;
        let number = u64::from(hand) << 48 ^ (position as u64) << 32;
        let goes = match event {
            Event::BlindPosted { seat, amount, .. } => Some((*seat, Goes::In(*amount))),
            Event::Acted { seat, cost, .. } => Some((*seat, Goes::In(cost.to_add))),
            Event::Returned(it) => Some((it.seat, Goes::Back(it.amount))),
            _ => None,
        };
        let plan = goes.and_then(|(seat, goes)| after.plan(view, before, seat, goes, number));
        match (plan, before) {
            (Some(plan), _) => after.tossing = Some(Arc::new(Tossing::begin(plan))),
            (None, Some(before)) => after.piles = before.piles.clone(),
            (None, None) => {}
        }
        after.piles.truncate(after.held.len());
        if let (Event::PotAwarded(pot), Some(before)) = (event, before)
            // The highest goes first.
            && let Some(index) = before.piles.len().checked_sub(1)
        {
            let won = pot.awards.iter().map(|award| Won {
                by: award.seat,
                index,
                holds: Held {
                    amount: award.amount,
                    eligible: pot.pot.eligible.clone(),
                    from: 0,
                },
                is_shared: pot.awards.len() > 1,
                pile: before.goes_to(index, award, pot.awards.len() > 1, number),
            });
            after.won.extend(won);
            let plan = after.award(view, before, index, &pot.awards, number);
            after.tossing = Some(Arc::new(Tossing::begin(plan)));
        }
        if let Event::Rebought { seat, amount } | Event::ToppedUp { seat, amount } = event {
            let stack = view.members[seat].stack - amount;
            let plan = Plan {
                whose: vec![Theirs::after_the_hand(*seat, stack)],
                paid: vec![Paid {
                    to: 0,
                    amount: *amount,
                    takes: BOUGHT,
                }],
                number,
                ..Plan::default()
            };
            after.tossing = Some(Arc::new(Tossing::begin(plan)));
        }
        after
    }

    /// How the pots come back to the middle for the next hand from whoever has won them in this one. Their chips
    /// go meanwhile, and the pans go behind the main pot. If nobody has that one, it comes out of nothing.
    pub fn back_to_the_middle(&self, view: &View) -> Tossing {
        let (vessel, place) = Places::of(1).stands(0);
        let main = Stand {
            index: 0,
            was: None,
            vessel,
            before: None,
            after: Some(*place),
            fate: Fate::Stays,
            held: 0,
            lay: Vec::new(),
        };
        let mut stands = vec![main];
        let won: Vec<_> = at_the_winners(&self.won, lines_of_the_headline(view)).collect();
        for (won, place) in won {
            let stand = Stand {
                before: Some(place),
                fate: Fate::ComesBack,
                ..Stand::at_a_winner(won)
            };
            match won.index {
                0 => {
                    stands[0] = Stand {
                        after: stands[0].after,
                        ..stand
                    }
                }
                _ => stands.push(stand),
            }
        }
        stands[1..].sort_by_key(|it| it.index);
        Tossing::begin(Plan {
            stands,
            empties: true,
            ..Plan::default()
        })
    }

    /// The chips of this pot for whoever wins it. A share of one has some of its own.
    fn goes_to(
        &self,
        index: usize,
        award: &Award,
        is_shared: bool,
        number: u64,
    ) -> Arc<Later<Vec<Chip>>> {
        if !is_shared {
            return Arc::new(Later::known(self.piles[index].clone()));
        }
        let (seat, amount) = (award.seat, award.amount);
        let (vessel, place) = Places::of(self.places).stands(index);
        let chips = shown(index, amount);
        let tosses = (0..chips).map(|chip| Toss {
            leaves: apart(chips) * chip as f32,
            from: From::Hand(leaves(seat)),
        });
        let share = Throw {
            into: &vessel.inside,
            seen: vessel.seen(place),
            tosses: tosses.collect(),
            sink: 0,
            number: number ^ (index as u64) << 44 ^ (seat as u64) << 40 ^ u64::from(amount),
            highest: highest(index, place),
        };
        Arc::new(Later::begin(move || fall::after(&[], &share).pile()))
    }

    /// How the pot with this number goes to whoever won it. What they have won before makes room, and the chips of
    /// one that is split fly to whoever shares it.
    fn award(
        &self,
        view: &View,
        before: &After,
        index: usize,
        awards: &[Award],
        number: u64,
    ) -> Plan {
        // What stands at the winners by now, and where each stood before.
        let stood: Vec<_> = at_the_winners(&before.won, 0).collect();
        let at_the_winners = at_the_winners(&self.won, lines_of_the_headline(view));
        let (new, old): (Vec<_>, Vec<_>) = at_the_winners.partition(|it| it.0.index == index);
        let goes_to = new.first().map(|it| it.1);
        let places = Places::of(self.places);
        let in_the_middle = before.held.iter().zip(&before.piles).enumerate();
        let in_the_middle = in_the_middle.map(|(pot, (held, pile))| {
            let (vessel, place) = places.stands(pot);
            let goes = pot == index;
            Stand {
                index: pot,
                was: Some(pot),
                vessel,
                before: Some(*place),
                after: if goes { goes_to } else { Some(*place) },
                fate: match goes_to {
                    _ if !goes => Fate::Stays,
                    Some(_) => Fate::IsWon,
                    None => Fate::PaysOut,
                },
                held: held.amount,
                lay: pile.clone(),
            }
        });
        let won = old.into_iter().map(|(won, place)| {
            let stood = stood.iter().find(|it| it.0.index == won.index);
            Stand {
                before: stood.map(|it| it.1),
                after: Some(place),
                ..Stand::at_a_winner(won)
            }
        });
        let stands: Vec<Stand> = in_the_middle.chain(won).collect();

        let whose = awards.iter().map(|award| {
            let stack = view.members[&award.seat].stack - award.amount;
            Theirs::after_the_hand(award.seat, stack)
        });
        let each = awards.iter().enumerate();
        let (mut back, mut paid) = (Vec::new(), Vec::new());
        let mut pay = |to: usize, amount: Chips| {
            paid.push(Paid {
                to,
                amount,
                takes: COUNTS_UP,
            });
        };
        if goes_to.is_some() {
            each.for_each(|(to, award)| pay(to, award.amount));
        } else {
            let all: Chips = awards.iter().map(|it| it.amount).sum();
            let chips = stands[index].lay.len();
            let (mut so_far, mut flown) = (0, 0);
            for (to, award) in each {
                so_far += award.amount;
                let up_to = (chips as u64 * u64::from(so_far)).div_ceil(u64::from(all)) as usize;
                let share = Share {
                    pot: index,
                    chips: up_to - flown,
                    amount: award.amount,
                    sink: 0,
                };
                flown = up_to;
                // A pan can show fewer chips than there are winners.
                match share.chips {
                    0 => pay(to, award.amount),
                    _ => back.push((to, share)),
                }
            }
        }
        Plan {
            whose: whose.collect(),
            stands,
            back,
            paid,
            number,
            ..Plan::default()
        }
    }

    /// How the chips of this event get there, until everything lies still.
    pub fn tossing(&self) -> Option<&Arc<Tossing>> {
        self.tossing.as_ref()
    }

    /// Waits until it is known how the chips lie.
    pub fn settle(&mut self) {
        if let Some(tossing) = self.tossing.take()
            && !tossing.stands().is_empty()
        {
            self.piles = tossing.rest();
        }
    }

    /// How the chips in this pot lie, once that is known.
    pub fn pile(&self, index: usize) -> &[Chip] {
        self.piles.get(index).map_or(&[], |it| it)
    }

    /// What goes where when somebody puts chips in or gets them back, if anything does.
    fn plan(
        &self,
        view: &View,
        before: Option<&After>,
        whose: Seat,
        goes: Goes,
        number: u64,
    ) -> Option<Plan> {
        let member = &view.members[&whose];
        let (then, now) = (before.map_or(&[][..], |it| &it.held), &self.held[..]);
        // Of every member the contributions that lay there and still do, and those that come.
        let (stack, commitment, lay, come) = match goes {
            Goes::In(0) => (member.stack, member.commitment, member.contribution, 0),
            Goes::In(come) => {
                let lay = member.contribution - come;
                (member.stack + come, member.commitment - come, lay, come)
            }
            Goes::Back(go) => (
                member.stack - go,
                member.commitment + go,
                member.contribution,
                0,
            ),
        };
        let lie = view.members.iter().map(|(seat, member)| match *seat {
            seat if seat == whose => 0..lay,
            _ => 0..member.contribution,
        });
        let lie: Vec<Range<Chips>> = lie.collect();
        let stays = |old: usize, new: usize| -> Chips {
            let (then, now) = (holds(then, old), holds(now, new));
            let common = lie
                .iter()
                .map(|it| common([it.clone(), then.clone(), now.clone()]));
            common.sum()
        };
        let pots = the_same(then.len(), now.len(), stays);

        let (then_at, now_at) = (before.map_or(1, |it| it.places), self.places);
        let stands = pots.iter().map(|&(old, new)| {
            let index = new.or(old).expect("one of them");
            let place = |places: usize, index: usize| *Places::of(places).stands(index).1;
            Stand {
                index,
                was: old,
                vessel: vessel_of(index),
                before: old.map(|old| place(then_at, old)),
                after: new.map(|new| place(now_at, new)),
                // At the end of a hand nobody gets a pot that is empty then.
                fate: match view.settlement {
                    Some(_) => Fate::PaysOut,
                    None => Fate::Stays,
                },
                held: old.and_then(|old| then.get(old)).map_or(0, |it| it.amount),
                lay: before
                    .zip(old)
                    .map_or(Vec::new(), |(it, old)| it.pile(old).to_vec()),
            }
        });
        let stands: Vec<Stand> = stands.collect();

        // What lay in one pot and belongs to another now.
        let mut moved = Vec::new();
        for (from, (old, _)) in pots.iter().enumerate() {
            for (to, (_, new)) in pots.iter().enumerate() {
                if let (Some(old), Some(new), true) = (old, new, from != to)
                    && then.len() > *old
                {
                    let amount = stays(*old, *new);
                    moved.extend((amount > 0).then_some((from, to, amount)));
                }
            }
        }
        // A bet flies straight to where it belongs, unless chips that lie there have to go to a new pan first.
        let mut bets = vec![0; pots.len()];
        let divides = !moved.is_empty();
        for (to, (_, new)) in pots.iter().enumerate() {
            let Some(new) = new else { continue };
            for (from, (old, _)) in pots.iter().enumerate() {
                let Some(old) = old else { continue };
                let amount = common([lay..lay + come, holds(then, *old), holds(now, *new)]);
                if stands[to].before.is_some() || !divides {
                    bets[to] += amount;
                } else if amount > 0 {
                    bets[from] += amount;
                    let more = moved.iter_mut().find(|it| (it.0, it.1) == (from, to));
                    match more {
                        Some(more) => more.2 += amount,
                        None => moved.push((from, to, amount)),
                    }
                }
            }
        }

        let back = match goes {
            Goes::Back(go) => {
                let last = member.contribution + go - 1;
                let lay_in =
                    |old: &Option<usize>| old.is_some_and(|it| holds(then, it).contains(&last));
                let pot = pots.iter().position(|(old, _)| lay_in(old));
                pot.map(|pot| (pot, go))
            }
            Goes::In(_) => None,
        };
        if come == 0 && moved.is_empty() && back.is_none() {
            return None;
        }
        let mut plan = Plan {
            whose: vec![Theirs {
                seat: whose,
                beside: leaves(whose),
                stack,
                commitment,
            }],
            stands,
            number,
            ..Plan::default()
        };
        let ends = pots.iter().map(|(_, new)| {
            let pot = new.and_then(|new| now.get(new));
            pot.map_or(0, |it| it.amount)
        });
        let ends: Vec<Chips> = ends.collect();
        plan.count_out(&ends, &bets, &moved, back);
        // Before the first blind of an evening no pot was there.
        plan.comes = before.is_none() && view.moment.hand == 1;
        debug_assert!(
            (0..ends.len()).all(|pot| plan.holds_in_the_end(pot) == ends[pot]),
            "every chip is where the game has it"
        );
        Some(plan)
    }
}

/// How long a stack counts up for a pot that has come to it, and for chips that somebody has bought.
const COUNTS_UP: f32 = 1.1;
const BOUGHT: f32 = 0.6;

impl Stand {
    /// What somebody has won already, without where it stands.
    fn at_a_winner(won: &Won) -> Self {
        Stand {
            index: won.index,
            was: None,
            vessel: vessel_of(won.index),
            before: None,
            after: None,
            fate: Fate::WasWon,
            held: 0,
            lay: won.pile().to_vec(),
        }
    }
}

impl Theirs {
    /// Somebody who has so many chips once the cards are shown. No number of a betting round stands there.
    fn after_the_hand(seat: Seat, stack: Chips) -> Self {
        Theirs {
            seat,
            beside: leaves(seat),
            stack,
            commitment: 0,
        }
    }
}

/// Which of the pots before is which of those now, from the main pot up. The main pot is always the same. A pan
/// is the same as the one in which most of its chips still are, and a new one comes from behind what stands below
/// it.
fn the_same(
    then: usize,
    now: usize,
    stays: impl Fn(usize, usize) -> Chips,
) -> Vec<(Option<usize>, Option<usize>)> {
    // The main pot stands there with nothing in it too.
    let (then, now) = (then.max(1), now.max(1));
    let mut was = vec![None; now];
    was[0] = Some(0);
    let pairs = (1..then).flat_map(|old| (1..now).map(move |new| (old, new)));
    let mut pairs: Vec<_> = pairs.filter(|(old, new)| stays(*old, *new) > 0).collect();
    pairs.sort_by_key(|(old, new)| Reverse(stays(*old, *new)));
    for (old, new) in pairs {
        if was[new].is_none() && !was.contains(&Some(old)) {
            was[new] = Some(old);
        }
    }
    let mut pots: Vec<_> = (0..now).map(|new| (was[new], Some(new))).collect();
    for old in (1..then).filter(|old| !was.contains(&Some(*old))) {
        let below = |it: &(Option<usize>, Option<usize>)| it.0.is_some_and(|it| it < old);
        let after = pots.iter().rposition(below).map_or(0, |it| it + 1);
        pots.insert(after, (Some(old), None));
    }
    pots
}

impl Plan {
    /// How many chips go which way, if each pot shall hold so much at the end. At least one goes wherever an amount
    /// does, and never more than the amount. A bet into a pot that shows few more has at least a tenth of the chips
    /// that would show it alone. Where more come than a pot shall show, one that lies under the others makes room
    /// for each of them that lands.
    ///
    /// Two small piles show fewer chips than a large one. So when a pot is divided, those that are too many for it
    /// go along into the new pan, and make room there.
    fn count_out(
        &mut self,
        ends: &[Chips],
        bets: &[Chips],
        moved: &[(usize, usize, Chips)],
        back: Option<(usize, Chips)>,
    ) {
        let at_most = |chips: usize, amount: Chips| chips.clamp(1, (amount as usize).max(1));
        let is_going: Vec<bool> = self.stands.iter().map(|it| it.after.is_none()).collect();
        let pots = self.stands.iter().zip(ends);
        let show: Vec<usize> = pots.map(|(it, end)| shown(it.index, *end)).collect();
        let pots = self.stands.iter().zip(bets);
        let least = pots.map(|(it, amount)| match amount {
            0 => 0,
            _ => at_most(shown(it.index, *amount).div_ceil(10), *amount),
        });
        let least: Vec<usize> = least.collect();
        let mut lie: Vec<usize> = self.stands.iter().map(|it| it.lay.len()).collect();
        // What goes from one pot to another follows from how many shall lie in the other. All that lies in a pan
        // that goes away leaves it.
        let goes = moved.iter().map(|&(from, to, amount)| {
            let chips = if is_going[from] {
                lie[from]
            } else if self.stands[to].before.is_none() {
                let all: Chips = moved.iter().filter(|it| it.1 == to).map(|it| it.2).sum();
                let part = f64::from(amount) / f64::from(all);
                (part * show[to] as f64).round() as usize
            } else {
                show[to].saturating_sub(lie[to])
            };
            at_most(chips, amount)
        });
        let mut goes: Vec<usize> = goes.collect();
        let going = |goes: &[usize], pot: usize| -> usize {
            let its = moved.iter().zip(goes).filter(|(it, _)| it.0 == pot);
            its.map(|it| it.1).sum()
        };
        for (it, &(from, _, amount)) in moved.iter().enumerate() {
            if !is_going[from] {
                let stays = show[from] + going(&goes, from);
                let too_many = (lie[from] + least[from]).saturating_sub(stays);
                goes[it] = at_most(goes[it] + too_many, amount);
            }
        }
        // So many come into a pot where some lie, and so many of them shall be there then.
        let share = |lie: &mut usize, pot: usize, chips: usize, amount: Chips, show: usize| {
            let sink = (*lie + chips).saturating_sub(show).min(chips);
            *lie = *lie + chips - sink;
            Share {
                pot,
                chips,
                amount,
                sink,
            }
        };
        for (pot, &amount) in bets.iter().enumerate().filter(|it| *it.1 > 0) {
            let show = show[pot] + going(&goes, pot);
            let chips = at_most(show.saturating_sub(lie[pot]).max(least[pot]), amount);
            self.bets
                .push(share(&mut lie[pot], pot, chips, amount, show));
        }
        for (&(from, pot, amount), chips) in moved.iter().zip(goes) {
            let leaves_one = usize::from(!is_going[from]);
            let chips = chips.min(lie[from].saturating_sub(leaves_one));
            lie[from] -= chips;
            let share = share(&mut lie[pot], pot, chips, amount, show[pot]);
            match is_going[from] {
                true => self.gathered.push((from, share)),
                false => self.divided.push((from, share)),
            }
        }
        self.back = back
            .into_iter()
            .map(|(pot, amount)| {
                let chips = at_most(lie[pot].saturating_sub(show[pot]), amount);
                let share = Share {
                    pot,
                    chips: chips.min(lie[pot]),
                    amount,
                    sink: 0,
                };
                (0, share)
            })
            .collect();
    }

    /// The amount in this pot once everything has come to rest.
    fn holds_in_the_end(&self, pot: usize) -> Chips {
        let moved = || self.gathered.iter().chain(&self.divided);
        let come = self.bets.iter().chain(moved().map(|it| &it.1));
        let come: Chips = come.filter(|it| it.pot == pot).map(|it| it.amount).sum();
        let gone = moved().filter(|it| it.0 == pot).map(|it| &it.1);
        let back = self.back.iter().map(|it| &it.1);
        let gone = gone.chain(back.filter(|it| it.pot == pot));
        self.stands[pot].held + come - gone.map(|it| it.amount).sum::<Chips>()
    }
}
