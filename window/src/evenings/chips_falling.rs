//! Chips on their way: from a member into the pot, from a pot into the pan of a side pot, and back to whoever bet
//! them. How the chips lie at rest is in `at_the_table`, and what is true of everything that moves in `moving`.
//!
//! The quotes are from issue #237 unless otherwise marked.

use std::collections::BTreeSet;

use bevy::prelude::{Rect, Vec2};

use super::at_the_table::{numbers, plates, table_with, with_stacks};
use super::moving::seconds;
use super::*;
use crate::chip::Chip;
use crate::fall::Where;
use crate::played::LaidChip;
use crate::tossing::Counted;

/// Beside the number of each member, from yours on around the table: where their chips leave on the film.
pub const LEAVES: [Vec2; 4] = [
    Vec2::new(455.0, 1322.0),
    Vec2::new(392.0, 1222.0),
    Vec2::new(1300.0, 1170.0),
    Vec2::new(2462.0, 1222.0),
];

/// What can be read at one time: a member's stack and their number for the round, and all pots.
#[derive(Clone, Debug, PartialEq)]
pub struct Read {
    pub stack: u32,
    pub bet: u32,
    pub pots: Vec<u32>,
}

impl Played {
    /// What the numbers say of this member, counted from you, and of the pots.
    pub fn reads(&mut self, whose: usize) -> Read {
        let name = match [Seat::A, Seat::B, Seat::C, Seat::D][whose] {
            Seat::A => "You".to_owned(),
            rival => self.table().view().members[&rival].name.clone(),
        };
        let stack = self.stack_beside(&name);
        let stack = self.lines_on(stack.inflate(1.0))[0].1.parse();
        let bet = self.commitments(plates(self.you_deal()));
        let bet = bet[whose].as_ref().map_or(0, |it| it.0.parse().unwrap());
        let pots = numbers(self).into_iter();
        // One with nothing in it says nothing.
        let pots = pots.map(|it| it.parse().unwrap_or(0)).collect();
        Read {
            stack: stack.expect("a stack"),
            bet,
            pots,
        }
    }

    fn you_deal(&self) -> bool {
        self.table().view().button == Seat::A
    }

    pub fn in_the_air(&mut self) -> Vec<LaidChip> {
        let chips = self.moving_chips().into_iter();
        chips.filter(|it| it.is == Where::InTheAir).collect()
    }

    /// How every chip lies, pot for pot.
    fn piles(&mut self) -> Vec<Vec<Chip>> {
        let pots = self.pot().into_iter().chain(self.pans());
        let piles = pots.map(|pot| pot.chips.into_iter().map(|it| it.1).collect());
        piles.collect()
    }

    /// Acts, and stays at the first moment of what follows.
    fn begins(&mut self, action: Action) {
        self.stop_within(Duration::ZERO);
        self.act(action);
    }

    /// Lets the evening go on until this has happened, and stays at the first moment of what follows from it.
    fn until_it_begins(&mut self, event: impl Fn(&Event) -> bool) {
        loop {
            self.stop_within(Duration::ZERO);
            self.until_due();
            if self.table().view().history.last().is_some_and(&event) {
                return;
            }
            self.next();
        }
    }
}

/// Whether nobody could tell these piles from each other. A chip is 4 wide.
fn alike(some: &[Vec<Chip>], others: &[Vec<Chip>]) -> bool {
    let alike = |(one, other): (&Chip, &Chip)| {
        one.at.distance(other.at) < 0.03 && one.turn.angle_between(other.turn) < 0.03
    };
    let mut piles = some.iter().zip(others);
    some.len() == others.len()
        && piles.all(|(one, other)| one.len() == other.len() && one.iter().zip(other).all(alike))
}

/// Everybody calls up to you, and you are about to decide before the flop. You have 1 of the 7 in the pot.
fn you_decide() -> Played {
    let mut hand = known(slowly);
    hand.watch();
    hand
}

/// "Chips leave from beside the member's number, one every 0.07 to 0.16 seconds, and fly for about 0.6." And "The
/// stack goes down and the member's number up as each chip leaves, and the pot goes up as each one lands. No chip is
/// counted twice or lost on the way, and every number ends at the game's."
#[test]
fn a_bet_flies_into_the_pot_chip_by_chip() {
    let mut hand = you_decide();
    let before = hand.reads(0);
    assert_eq!(
        (before.stack, before.bet, &*before.pots),
        (199, 1, &[7][..])
    );
    hand.begins(Action::Raise { to: 12 });
    assert_eq!(hand.reads(0), before, "no chip has left yet");

    let (mut flights, mut last) = (Vec::<(usize, f32, f32)>::new(), before);
    let mut time = 0.0;
    while hand.moves() {
        for chip in hand.in_the_air() {
            match flights.iter_mut().find(|it| it.0 == chip.number) {
                Some(flight) => flight.2 = time,
                None => {
                    let away = chip.middle.distance(LEAVES[0]);
                    assert!(away < 90.0, "it leaves at {:?}", chip.middle);
                    flights.push((chip.number, time, time));
                }
            }
        }
        let now = hand.reads(0);
        assert_eq!(now.stack + now.bet, 200, "after {time} s");
        assert!(now.bet >= last.bet && now.pots[0] >= last.pots[0]);
        // What is in the pot has left the stack before.
        let (landed, left) = (now.pots[0] - 7, now.bet - 1);
        assert!(landed <= left, "{now:?} after {time} s");
        last = now;
        time += 0.02;
        hand.on_to(seconds(time));
    }
    // 15 show the 18 in the pot, and 7 lay there.
    assert_eq!(flights.len(), 8);
    for two in flights.windows(2) {
        let apart = two[1].1 - two[0].1;
        assert!((0.05..=0.18).contains(&apart), "{apart} s apart");
    }
    for (_, left, landed) in flights {
        let takes = landed - left;
        assert!((0.3..0.75).contains(&takes), "{takes} s in the air");
    }
    let ends = Read {
        stack: 188,
        bet: 12,
        pots: vec![18],
    };
    assert_eq!((last, hand.reads(0)), (ends.clone(), ends));
}

/// "The blinds, bets, calls and raises all do this". The cards come once the chips of the big blind lie there.
#[test]
fn the_blinds_come_before_the_cards() {
    let mut hand = known(never);
    let mut whose = [(0, 1), (1, 2)].into_iter();
    while hand.table().view().private_cards.is_none() {
        hand.stop_within(Duration::ZERO);
        hand.until_due();
        let (seat, blind) = whose.next().expect("two blinds");
        let before = hand.reads(seat);
        assert_eq!((before.stack, before.bet), (200, 0));
        let mut flew = 0;
        let mut time = 0.0;
        while hand.moves() && seconds(time) < hand.cards_wait() {
            flew = flew.max(hand.in_the_air().len());
            assert_eq!(hand.how_many("covered card"), 0, "after {time} s");
            time += 0.05;
            hand.on_to(seconds(time));
        }
        assert!(flew > 0, "{blind} chips");
        let after = hand.reads(seat);
        assert_eq!((after.stack, after.bet), (200 - blind, blind));
        hand.next();
    }
    assert_eq!(whose.next(), None);
    assert_eq!(numbers(&mut hand), ["3"]);
}

/// "They pile up on what lay there. The pile never changes into another picture, and it ends as the table at rest has
/// it." And "A fall that is finished early ends as if it had been watched".
#[test]
fn a_fall_ends_with_the_pile_at_rest_however_it_ends() {
    let mut hand = you_decide();
    let lay = hand.piles();
    hand.begins(Action::Raise { to: 60 });
    assert_eq!(hand.piles(), lay, "they lie there as they lay");
    hand.on_to(seconds(0.3));
    assert_eq!(hand.piles(), lay, "none has landed yet");
    let (mut last, mut time) = (Vec::new(), 0.3);
    while hand.moves() {
        last = hand.piles();
        time += 0.02;
        hand.on_to(seconds(time));
    }
    let rest = hand.piles();
    assert!(alike(&last, &rest), "nothing jumps at the end");

    for time in [0.0, 0.3, 1.4, 2.5] {
        let mut hand = you_decide();
        hand.begins(Action::Raise { to: 60 });
        hand.on_to(seconds(time));
        let now = hand.now();
        hand.click_at(Vec2::new(1536.0, 700.0));
        hand.next();
        assert_eq!(hand.now(), now, "it ends at once after {time} s");
        assert_eq!(hand.piles(), rest, "after {time} s");
        assert_eq!(hand.reads(0).stack, 140);
    }
}

/// Issue #229: "I press \"Call\" while her chips are still in the air. They are in the pot at once, and mine follow."
#[test]
fn your_chips_follow_those_that_are_still_in_the_air() {
    let raises = |question: &Question, _: u32| {
        let plays = |view: &View| match (view.seat, view.target) {
            (Seat::D, 2) => Action::Raise { to: 30 },
            _ => calls(view),
        };
        vec![(SECOND, reply(question, plays))]
    };
    let mut hand = known(raises);
    while hand.table().choices().is_none() {
        hand.stop_within(seconds(0.9));
        hand.until_due();
    }
    assert!(!hand.in_the_air().is_empty() && hand.reads(3).stack > 170);
    hand.begins(Action::Call);
    let (dorn, you) = (hand.reads(3), hand.reads(0));
    assert_eq!((dorn.stack, dorn.bet, &*dorn.pots), (170, 30, &[35][..]));
    assert_eq!((you.stack, you.bet), (199, 1));
    hand.on_to(seconds(0.3));
    let chips = hand.in_the_air();
    assert!(chips.iter().all(|it| it.middle.x < 1536.0), "{chips:?}");
    hand.next();
    let you = hand.reads(0);
    assert_eq!((you.stack, you.bet, &*you.pots), (170, 30, &[64][..]));
}

/// Dorn is all-in with 40 before the flop, and Bram has raised to 100.
pub(super) fn two_pots(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match (view.seat, view.target) {
        (Seat::B, 2) => Action::Raise { to: 100 },
        (Seat::C, _) => Action::Fold,
        _ => calls(view),
    };
    vec![(SECOND, reply(question, plays))]
}

/// "A call that pays into two pots sends its chips to both."
#[test]
fn a_call_can_go_to_two_pots() {
    let mut hand = with_stacks(Seat::C, [200, 200, 200, 40], two_pots);
    hand.watch();
    let before = hand.reads(0);
    let bram = before.pots.clone();
    assert_eq!(bram.len(), 2, "{bram:?}");
    hand.begins(Action::Call);
    assert_eq!(hand.reads(0), before);
    let (pot, pan) = (hand.pot().unwrap().area, hand.pans()[0].area);
    let over = |area: Rect, chip: &LaidChip| area.inflate(20.0).contains(chip.middle);
    let mut come = [0, 0];
    let lay = hand.moving_chips().len();
    let mut time = 0.0;
    while hand.moves() {
        let chips = hand.moving_chips();
        let lie = chips.iter().filter(|it| it.number >= lay);
        let lie = lie.filter(|it| it.is == Where::InThePot);
        come = [0, 0];
        for chip in lie {
            come[0] += usize::from(over(pot, chip));
            come[1] += usize::from(over(pan, chip));
        }
        let now = hand.reads(0);
        assert_eq!(now.stack + now.bet, before.stack + before.bet);
        time += 0.1;
        hand.on_to(seconds(time));
    }
    assert!(come.iter().all(|it| *it > 2), "{come:?}");
    let after = hand.reads(0);
    let call = before.stack - after.stack;
    assert_eq!(
        after.pots.iter().sum::<u32>(),
        bram.iter().sum::<u32>() + call
    );
    assert!(after.pots[0] > bram[0] && after.pots[1] > bram[1]);
}

/// Bram goes all-in with 200, Calla folds, and Dorn goes all-in with less.
fn divides(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match (view.seat, view.target) {
        (Seat::B, 2) => most(view),
        (Seat::C, _) => Action::Fold,
        _ => calls(view),
    };
    vec![(SECOND, reply(question, plays))]
}

/// "When an all-in divides the pot, it moves aside and the chips that no longer belong to it fly into the pan." And
/// of #229: "The pot divides, and no chip is counted twice while the chips move." Two small piles show fewer chips
/// than a large one, but none of them goes before another one lands.
#[test]
fn an_all_in_divides_the_pot() {
    // By the formulas of #229, the pots at the end show so many chips.
    for (stack, shows) in [(40, [34, 24]), (10, [16, 27])] {
        // Calla deals, so Dorn and you post the blinds and Bram is the first to decide.
        let mut hand = with_stacks(Seat::C, [200, 200, 200, stack], divides);
        hand.until_it_begins(|it| matches!(it, Event::Acted { seat: Seat::D, .. }));
        let before = hand.reads(3);
        assert_eq!((before.stack, before.bet), (stack - 1, 1));
        assert_eq!(hand.pans(), [], "one pot to begin with");
        let stood = hand.pot().unwrap().area;
        let all = before.pots[0];
        let (mut all_chips, mut flew, mut time) = (BTreeSet::new(), BTreeSet::new(), 0.0);
        while hand.moves() {
            let now = hand.reads(3);
            let middle: u32 = now.pots.iter().sum();
            assert!(middle <= all + now.bet - before.bet, "{now:?} at {time} s");
            let chips = hand.moving_chips();
            let in_the_air = chips.iter().filter(|it| it.is == Where::InTheAir);
            let in_the_air: BTreeSet<usize> = in_the_air.map(|it| it.number).collect();
            all_chips.extend(chips.iter().map(|it| it.number));
            flew.extend(&in_the_air);
            let (gone, landed) = (all_chips.len() - chips.len(), flew.difference(&in_the_air));
            assert!(gone <= landed.count(), "{gone} are gone at {time} s");
            if let [pan] = &hand.pans()[..] {
                assert!(pan.area.min.x > stood.min.x, "{pan:?}");
            }
            time += 0.05;
            hand.on_to(seconds(time));
        }
        assert!(flew.len() > shows[1], "{} chips fly", flew.len());
        let piles = hand.piles();
        assert_eq!([piles[0].len(), piles[1].len()], shows);
        let after = hand.reads(3);
        assert_eq!((after.stack, after.bet), (0, stack));
        let middle = hand.table().view().pot.total();
        let pots = (after.pots.len(), after.pots.iter().sum::<u32>());
        assert_eq!(pots, (2, middle));
        let stands = hand.pot().unwrap().area;
        assert!(stands.min.x < stood.min.x, "it went aside");
    }
}

/// Dorn is all-in before the flop. On it you bet, Bram raises to more than Calla has, and Calla folds. So nobody is
/// left who could win one pan and not the other, and the chips of one join those of the other.
#[test]
fn of_two_pans_that_become_one_the_fuller_stays() {
    let plays = |question: &Question, _: u32| {
        let plays = |view: &View| match (view.seat, view.board.len(), view.target) {
            (Seat::B, 0, 2) => Action::Raise { to: 60 },
            (Seat::B, 3, 50) => Action::Raise { to: 100 },
            (Seat::C, 3, 1..) => Action::Fold,
            _ => calls(view),
        };
        vec![(SECOND, reply(question, plays))]
    };
    let mut hand = with_stacks(Seat::D, [200, 200, 90, 20], plays);
    while hand.table().view().board.is_empty() {
        hand.goes_on(calls);
    }
    while hand.table().choices().is_none() {
        hand.until_due();
    }
    hand.act(Action::Bet { to: 50 });
    hand.until_it_begins(|it| matches!(it, Event::Acted { seat: Seat::C, .. }));
    let stood: Vec<u32> = hand.reads(0).pots;
    assert_eq!(stood.len(), 3, "{stood:?}");
    assert!(stood[1] > stood[2], "{stood:?}");
    let mut time = 0.0;
    while hand.moves() {
        let pots = hand.reads(0).pots;
        assert!(pots[1] >= stood[1], "{pots:?} at {time} s");
        time += 0.05;
        hand.on_to(seconds(time));
    }
    assert_eq!(hand.reads(0).pots, [stood[0], stood[1] + stood[2]]);
}

/// "Chips that nobody matched are taken from the top and fly back to whoever bet them, and their stack counts up
/// again."
#[test]
fn chips_that_nobody_matched_fly_back() {
    let plays = |question: &Question, _: u32| vec![(SECOND, reply(question, |_| Action::Fold))];
    let mut hand = at_the_table(
        table_with(Seat::A, [200; 4]),
        staged_hand::cards(),
        Answers::of(plays, |_| None),
    );
    hand.watch();
    hand.act(Action::Raise { to: 60 });
    hand.until_it_begins(|it| matches!(it, Event::Returned(_)));
    let before = hand.reads(0);
    assert_eq!(
        (before.stack, before.bet, &*before.pots),
        (140, 60, &[63][..])
    );
    let lay: Vec<Chip> = hand.piles().concat();
    let mut time = 0.0;
    let mut last_seen = BTreeMap::new();
    while hand.moves() {
        for chip in hand.in_the_air() {
            last_seen.insert(chip.number, chip.middle);
        }
        let now = hand.reads(0);
        assert_eq!(now.stack + now.bet, 200, "after {time} s");
        // What has come back has left the pot.
        assert!(now.pots[0] + now.stack <= 203, "{now:?} after {time} s");
        time += 0.02;
        hand.on_to(seconds(time));
    }
    assert!(last_seen.len() > 5);
    for place in last_seen.values() {
        assert!(place.distance(LEAVES[0]) < 120.0, "it ends at {place:?}");
    }
    let after = hand.reads(0);
    assert_eq!((after.stack, after.bet, &*after.pots), (198, 2, &[5][..]));
    let lies = hand.piles().concat();
    assert!(lies.iter().all(|it| lay.contains(it)), "the others stay");
}

impl Played {
    /// From the back to the front of the window where the cards, the deck, what each member has put in, the name
    /// plates, the field and the buttons lie.
    fn depths_around(&mut self) -> Vec<u32> {
        let things = ["card face up", "deck", "commitment", "reply", "help"];
        let things = things.map(|it| (it, self.depths_of(it)));
        let plates = ["You", "Bram", "Calla", "Dorn"].map(|it| (it, self.depths_of_line(it)));
        let all = things.into_iter().chain(plates);
        let all = all.inspect(|(name, depths)| assert!(!depths.is_empty(), "{name}"));
        let mut depths: Vec<u32> = all.flat_map(|it| it.1).collect();
        depths.extend(self.depths_of("covered card"));
        depths.extend(self.depths_of("card under the deck"));
        depths.sort_unstable();
        depths
    }
}

/// "Chips in the air pass in front of cards, name plates, the deck and folded cards at every seat." They do until
/// they lie in the pot, also over the number of the member across.
#[test]
fn chips_in_the_air_pass_in_front_of_everything() {
    let calla_folds = |question: &Question, _: u32| {
        let plays = |view: &View| match view.seat {
            Seat::C => Action::Fold,
            _ => most(view),
        };
        vec![(SECOND, reply(question, plays))]
    };
    let hands: [(Sends, &[Seat]); 2] = [
        (all_in, &[Seat::C, Seat::D, Seat::A, Seat::B]),
        (calla_folds, &[Seat::D, Seat::A, Seat::B]),
    ];
    for (sends, seats) in hands {
        let mut hand = with_stacks(Seat::D, [200; 4], sends);
        let mut bets = Vec::new();
        while bets != seats {
            hand.stop_within(Duration::ZERO);
            hand.goes_on(most);
            let event = hand.table().view().history.last().cloned();
            if let Some(Event::Acted { seat, cost, .. }) = event
                && cost.to_add > 0
            {
                bets.push(seat);
                let folded = hand.how_many("card under the deck");
                assert_eq!(folded, 2 * (4 - seats.len()), "{seat:?}");
                let (mut time, mut flew) = (0.0, 0);
                let mut jumped_out = BTreeSet::new();
                while hand.moves() {
                    let chips = hand.in_the_air();
                    flew += chips.len();
                    let farthest = chips.iter().map(|it| it.depth).min();
                    let nearest = hand.depths_around().pop();
                    assert!(farthest.is_none_or(|it| Some(it) > nearest), "{seat:?}");
                    let numbers = hand.commitments(plates(false));
                    for chip in hand.moving_chips() {
                        if chip.is == Where::OnTheTable {
                            jumped_out.insert(chip.number);
                        }
                        // Calla has no number on the second table.
                        let covered = numbers[2].iter().any(|it| it.1.contains(chip.middle));
                        let may_be =
                            chip.is == Where::InTheAir || jumped_out.contains(&chip.number);
                        assert!(may_be || !covered, "{chip:?} at {time} s of {seat:?}");
                    }
                    time += 0.02;
                    hand.on_to(seconds(time));
                }
                assert!(flew > 0, "{seat:?}");
            }
            hand.next();
        }
    }
}

/// The owner's wish on #237: a chip that has jumped over the rim is "behind" numbers, name plates, cards and buttons,
/// "on the table and on its way back".
#[test]
fn a_chip_that_jumped_out_stays_on_the_table() {
    for number in 0..12 {
        // Some fall differently in each hand.
        let mut hand = Played::evening(shuffled(number, all_in));
        let mut beside = 0;
        while !hand.table().hand_is_over() {
            hand.stop_within(Duration::ZERO);
            hand.goes_on(most);
            let mut time = 0.5;
            while hand.moves() {
                let chips = hand.moving_chips().into_iter();
                let nearest = chips.filter(|it| it.is == Where::OnTheTable);
                if let Some(nearest) = nearest.map(|it| it.depth).max() {
                    beside += 1;
                    assert!(hand.depths_around()[0] > nearest, "after {time} s");
                }
                time += 0.1;
                hand.on_to(seconds(time));
            }
            hand.next();
        }
        if beside > 0 {
            return;
        }
    }
    panic!("none jumps out");
}

/// Issue #229: "The same evening with other concealed cards. Everything on my screen is the same at the same time".
#[test]
fn chips_fly_the_same_way_with_other_cards() {
    let [one, other] = [
        ["A♣ 9♦", "2♥ 3♦", "7♣ T♦", "5♥ 9♣"],
        ["A♣ 9♦", "A♠ Q♠", "J♥ J♦", "K♣ K♥"],
    ]
    .map(|dealt_to| {
        let mut hand = dealt(cards(dealt_to, "J♠ 8♠ 6♣ K♦ 4♠"), slowly);
        hand.watch();
        hand.begins(Action::Raise { to: 30 });
        let mut seen = Vec::new();
        for time in [0.0, 0.4, 0.9, 1.5] {
            hand.on_to(seconds(time));
            let chips = hand.moving_chips().into_iter();
            seen.push((hand.reads(0), chips.map(|it| it.middle).collect::<Vec<_>>()));
        }
        hand.next();
        (seen, hand.now(), hand.piles())
    });
    assert_eq!(one, other);
}

/// "A stack that reaches 0 shakes for a moment", "A large bet makes the number swell by up to a sixth", and "the pot
/// trembles a little under each chip".
#[test]
fn a_number_swells_shakes_and_the_pot_trembles() {
    let mut hand = with_stacks(Seat::D, [60, 200, 200, 200], slowly);
    hand.watch();
    let stands = hand.pot().unwrap().area.center().y;
    hand.begins(most(hand.table().view()));
    let (_, _, rests) = hand.counting(Counted::Stack(Seat::A)).expect("it counts");
    let (mut swells, mut trembles, mut shakes) = (1.0_f32, 0.0_f32, 0.0_f32);
    let mut time = 0.0;
    while hand.moves() {
        let (says, large, middle) = hand.counting(Counted::Stack(Seat::A)).expect("it counts");
        swells = swells.max(large);
        // The digits end at one place, so that alone moves it once there is no more to count.
        if says == "0" {
            shakes = shakes.max((middle.x - rests.x).abs());
        }
        trembles = trembles.max((hand.pot().unwrap().area.center().y - stands).abs());
        time += 0.015;
        hand.on_to(seconds(time));
    }
    assert!((1.03..1.0 + 1.0 / 6.0).contains(&swells), "{swells}");
    assert!((0.2..6.0).contains(&trembles), "{trembles}");
    assert!(shakes > 1.0, "{shakes}");
}
