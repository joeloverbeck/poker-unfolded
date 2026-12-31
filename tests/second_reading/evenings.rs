//! Random staged evenings, played in the game and in the second reading at once.

use std::collections::BTreeMap;

use poker_unfolded::{
    Action, AwardReason, BestFive, BettingRound, BetweenHands, Choice, Choices, Difference,
    Evening, Help, Seat, Settlement, Sizes, StagedDeal, StagedMember, StagedTable, Submission,
    SubmissionBetweenHands, View, WholeStackCall,
};

use crate::chance::Chance;
use crate::rules::{Hand, Positions, SEATS, Strength, Totals, category, rank, strength};

/// How often each case came up.
type Tally = BTreeMap<String, u64>;

fn count(tally: &mut Tally, case: &str) {
    *tally.entry(case.to_owned()).or_insert(0) += 1;
}

#[test]
#[ignore = "plays 100,000 evenings, in seconds in a release build"]
fn the_game_and_a_second_reading_of_the_rules_agree_on_random_evenings() {
    let mut tally = Tally::new();
    for number in 0..100_000 {
        let mut playing = Playing::start(number);
        for _ in 0..8 {
            playing.play_the_hand(&mut tally);
            if playing.pass_between_hands() {
                break;
            }
            playing.start_the_next_hand();
        }
    }
    println!("{tally:#?}");
}

/// One evening in the game, beside what the second reading knows of it.
struct Playing {
    chance: Chance,
    game: Evening,
    deal: StagedDeal,
    human: Seat,
    /// The stacks of everyone still at the table.
    stacks: BTreeMap<Seat, u32>,
    bought: BTreeMap<Seat, u32>,
    positions: Positions,
}

impl Playing {
    fn start(number: u64) -> Self {
        let mut chance = Chance::new(number);
        let mut seats = SEATS.to_vec();
        for _ in 0..chance.one_of(&[0, 0, 0, 1, 2]) {
            let empty = chance.one_of(&seats);
            seats.retain(|seat| *seat != empty);
        }
        let most = chance.one_of(&[4, 12, 40, 250]);
        let stacks = seats.iter().map(|seat| (*seat, 1 + chance.below(most)));
        let stacks: BTreeMap<Seat, u32> = stacks.collect();
        let button = chance.one_of(&seats);
        let human = chance.one_of(&seats);
        let deal = chance.deal(&seats);
        let member = |stack: &u32| StagedMember {
            name: "Somebody".to_owned(),
            stack: *stack,
        };
        let table = StagedTable {
            members: stacks
                .iter()
                .map(|(s, stack)| (*s, member(stack)))
                .collect(),
            human,
            button,
            previous_big_blind: None,
        };
        Playing {
            chance,
            game: Evening::staged(table, deal.clone()).expect("a table and a deal of the rules"),
            deal,
            human,
            bought: stacks.clone(),
            stacks,
            positions: Positions::first(button, &seats),
        }
    }

    fn seats(&self) -> Vec<Seat> {
        self.stacks.keys().copied().collect()
    }

    fn anyones_view(&self) -> View {
        let seat = self.seats()[0];
        self.game.view(seat).expect("a member has a view")
    }

    fn play_the_hand(&mut self, tally: &mut Tally) {
        count(tally, "hands");
        let mut hand = Hand::start(&self.stacks, &self.positions);
        let view = self.anyones_view();
        assert_eq!(view.button, self.positions.button);
        assert_eq!(view.small_blind, self.positions.small_blind(&self.seats()));
        assert_eq!(view.big_blind, Some(self.positions.big_blind));
        let mut returned = Vec::new();
        let mut folds = Vec::new();
        for board in [0, 3, 4, 5] {
            if board > 0 {
                hand.start_the_next_round();
            }
            while let Some(seat) = hand.to_act() {
                count(tally, "decisions");
                if self.decide(&mut hand, seat, board) == Action::Fold {
                    folds.push((seat, board));
                }
            }
            returned.extend(hand.give_back());
            if hand.contesting().len() == 1 {
                break;
            }
        }
        self.settle(&mut hand, &returned, &folds, tally);
        let members = hand.members.iter();
        self.stacks = members.map(|(seat, m)| (*seat, m.stack)).collect();
    }

    /// Compares the pending decision and takes a random legal action in both.
    fn decide(&mut self, hand: &mut Hand, seat: Seat, board: usize) -> Action {
        let view = self.game.view(seat).expect("a member has a view");
        let decision = view.decision.expect("the game waits for somebody");
        assert_eq!(decision.seat, seat);
        assert_eq!(view.board.len(), board);
        assert_eq!(view.target, hand.target_for(seat));
        for (seat, member) in &hand.members {
            let shown = &view.members[seat];
            let shown = (shown.stack, shown.commitment, shown.contribution);
            let expected = (member.stack, member.commitment, member.contribution);
            assert_eq!(shown, expected);
        }
        let unmatched = view.unmatched.map(|it| (it.seat, it.amount, it.eligible));
        let excess = hand.pots().1;
        let excess = excess.map(|(seat, chips)| (seat, chips, hand.can_still_play(seat)));
        assert_eq!(unmatched, excess);
        let choices = view.choices.expect("the deciding member has choices");
        compare_choices(&choices, hand, seat);
        let action = self.choose(&choices);
        let submission = Submission {
            decision: decision.moment,
            seat,
            action,
        };
        assert_eq!(self.game.submit(submission), Ok(hand.act(seat, action)));
        action
    }

    /// Two times in five a bet or a raise where there is one, and seldom a fold.
    fn choose(&mut self, choices: &Choices) -> Action {
        let sizes = match (&choices.bet, &choices.raise) {
            (Choice::Offered(sizes), _) => Some((true, sizes)),
            (_, Choice::Offered(sizes)) => Some((false, sizes)),
            _ => None,
        };
        if let Some((opens, sizes)) = sizes
            && self.chance.below(5) < 2
        {
            let (least, most) = (sizes.least.total, sizes.most.total);
            let to = match self.chance.below(5) {
                0 | 1 => least,
                2 => most,
                _ => least + self.chance.below(most - least + 1),
            };
            return if opens {
                Action::Bet { to }
            } else {
                Action::Raise { to }
            };
        }
        if self.chance.below(7) == 0 {
            Action::Fold
        } else if matches!(choices.check, Choice::Offered(_)) {
            Action::Check
        } else {
            Action::Call
        }
    }

    fn settle(
        &self,
        hand: &mut Hand,
        returned: &[(Seat, u32)],
        folds: &[(Seat, usize)],
        tally: &mut Tally,
    ) {
        let view = self.anyones_view();
        assert_eq!(view.decision, None);
        let contesting = hand.contesting();
        let mut shown = BTreeMap::new();
        if contesting.len() > 1 {
            count(tally, "showdowns");
            assert_eq!(view.board, self.deal.board);
            for seat in &contesting {
                let cards = [&self.deal.private_cards[seat][..], &self.deal.board].concat();
                shown.insert(*seat, strength(&cards));
            }
        }
        for (seat, member) in &view.members {
            let cards = shown.get(seat).map(|_| self.deal.private_cards[seat]);
            assert_eq!(member.revealed_cards, cards);
        }
        let settlement = view.settlement.clone().expect("the hand is over");
        let returns = settlement.returns.iter();
        let returns: Vec<_> = returns.map(|back| (back.seat, back.amount)).collect();
        assert_eq!(returns, returned);
        compare_and_pay_pots(&settlement, hand, &shown, tally);
        self.compare_outcome(view, hand, &shown, folds);
    }

    /// What help says of the hand once it is over: how the shown hands rank, who folded when, and what
    /// everybody gained or lost, which is their stack now less the one they began with. That whoever folded last
    /// comes first follows the game's documentation.
    fn compare_outcome(
        &self,
        mut view: View,
        hand: &Hand,
        shown: &BTreeMap<Seat, Strength>,
        folds: &[(Seat, usize)],
    ) {
        // Nobody's own cards have a part in this, and what others could hold beside them takes help long.
        view.private_cards = None;
        let outcome = Help::of(&view).outcome.expect("the hand is over");
        let nets = outcome.still_in.iter();
        let nets = nets.map(|it| (it.seat, it.net.expect("every pot has gone")));
        let nets: BTreeMap<Seat, i64> = nets
            .chain(outcome.folded.iter().map(|it| (it.seat, it.net)))
            .collect();
        let stacks = hand.members.iter().map(|(seat, member)| {
            let net = i64::from(member.stack) - i64::from(self.stacks[seat]);
            (*seat, net)
        });
        assert!(nets.clone().into_iter().eq(stacks));
        assert_eq!(nets.values().sum::<i64>(), 0);

        let folded = outcome.folded.iter().rev();
        let folded: Vec<_> = folded.map(|it| (it.seat, cards_out(it.round))).collect();
        assert_eq!(folded, folds);

        assert_eq!(outcome.still_in.len(), hand.contesting().len());
        let ranked = outcome
            .still_in
            .iter()
            .filter_map(|it| Some((it, it.hand?)));
        let ranked: Vec<_> = ranked.map(|(it, hand)| (&shown[&it.seat], hand)).collect();
        assert_eq!(ranked.len(), shown.len());
        for (strength_here, hand) in &ranked {
            assert_eq!(category(hand.best_five.category), strength_here.0);
            let board_alone = strength(&self.deal.board) == **strength_here;
            assert_eq!(hand.board_alone, board_alone);
        }
        for pair in ranked.windows(2) {
            let [(better, hand), (worse, next)] = pair else {
                unreachable!()
            };
            assert!(better >= worse);
            assert_eq!(hand.over_the_next.is_none(), better == worse);
            if let Some(difference) = hand.over_the_next {
                compare_difference(&hand.best_five, &next.best_five, difference);
            }
        }
        assert!(
            ranked
                .last()
                .is_none_or(|(_, hand)| hand.over_the_next.is_none())
        );
    }

    /// Lets members leave, rebuy or top up at random. Says whether that ended the evening.
    fn pass_between_hands(&mut self) -> bool {
        let after_hand = self.anyones_view().moment.hand;
        for seat in self.seats() {
            let stack = self.stacks[&seat];
            let choice = if stack == 0 {
                self.chance
                    .one_of(&[BetweenHands::Leave, BetweenHands::Rebuy])
            } else if self.chance.below(9) == 0 {
                BetweenHands::Leave
            } else if stack < 200 && self.chance.below(12) == 0 {
                BetweenHands::TopUp
            } else {
                continue;
            };
            let submission = SubmissionBetweenHands {
                after_hand,
                seat,
                choice,
            };
            let chips = self.game.submit_between_hands(submission);
            let mut over = false;
            if choice == BetweenHands::Leave {
                assert_eq!(chips, Ok(stack));
                self.stacks.remove(&seat);
                let account = self.game.account(seat).expect("they sat down");
                let net = i64::from(stack) - i64::from(self.bought[&seat]);
                assert_eq!(account.net(), Some(net));
                over = seat == self.human || self.stacks.len() < 2;
            } else {
                assert_eq!(chips, Ok(200 - stack));
                self.stacks.insert(seat, 200);
                *self.bought.get_mut(&seat).expect("they sat down") += 200 - stack;
            }
            assert_eq!(self.game.is_over(), over);
            if over {
                return true;
            }
        }
        false
    }

    fn start_the_next_hand(&mut self) {
        let seats = self.seats();
        self.positions.move_on(&seats);
        self.deal = self.chance.deal(&seats);
        let started = self.game.next_staged_hand(self.deal.clone());
        started.expect("everyone at the table has chips");
    }
}

fn compare_choices(choices: &Choices, hand: &Hand, seat: Seat) {
    let member = &hand.members[&seat];
    let target = hand.target_for(seat);
    let nothing = member.cost_of(member.commitment);
    assert_eq!(choices.fold, nothing);
    match &choices.check {
        Choice::Offered(cost) => assert_eq!((member.commitment >= target, *cost), (true, nothing)),
        Choice::Closed(_) => assert!(member.commitment < target),
    }
    match &choices.call {
        Choice::Offered(call) => {
            assert!(member.commitment < target);
            let whole_stack = member.whole_stack();
            assert_eq!(call.cost, member.cost_of(target.min(whole_stack)));
            assert_eq!(call.whole_stack.is_some(), target >= whole_stack);
            if let Some(call) = &call.whole_stack {
                compare_whole_stack_call(call, hand, seat);
            }
        }
        Choice::Closed(_) => assert!(member.commitment >= target),
    }
    let totals = |sizes: &Choice<Sizes>| -> Totals {
        let Choice::Offered(sizes) = sizes else {
            return None;
        };
        let (least, most) = (sizes.least.total, sizes.most.total);
        assert_eq!(sizes.least, member.cost_of(least));
        assert_eq!(sizes.most, member.cost_of(most));
        Some((least, most))
    };
    assert_eq!(totals(&choices.bet), hand.bet(seat));
    assert_eq!(totals(&choices.raise), hand.raise(seat));
}

/// What a call for the whole stack would leave to win. The pots are compared only when nobody has
/// to act after the call, because the rules say how to work them out at the end of the betting.
fn compare_whole_stack_call(call: &WholeStackCall, hand: &Hand, seat: Seat) {
    let mut called = hand.clone();
    called.act(seat, Action::Call);
    assert_eq!(call.can_still_add, called.can_still_add(seat));
    if called.to_act().is_some() {
        assert_eq!(call.returned, None);
        return;
    }
    let (pots, excess) = called.pots();
    let mine = pots.into_iter().filter(|pot| pot.eligible.contains(&seat));
    let mine: Vec<_> = mine.map(|pot| (pot.amount, pot.eligible)).collect();
    let offered = call.can_win.iter();
    let offered: Vec<_> = offered
        .map(|pot| (pot.amount, pot.eligible.clone()))
        .collect();
    assert_eq!(offered, mine);
    let returned = call.returned.as_ref();
    assert_eq!(returned.map(|back| (back.seat, back.amount)), excess);
}

fn compare_and_pay_pots(
    settlement: &Settlement,
    hand: &mut Hand,
    shown: &BTreeMap<Seat, Strength>,
    tally: &mut Tally,
) {
    let (pots, excess) = hand.pots();
    assert_eq!(excess, None);
    count(tally, &format!("hands with {} pots", pots.len()));
    assert_eq!(settlement.pots.len(), pots.len());
    // The highest side pot is settled first.
    for (settled, pot) in settlement.pots.iter().zip(pots.iter().rev()) {
        assert_eq!(settled.pot.amount, pot.amount);
        assert!(settled.pot.contributions.iter().eq(&pot.contributions));
        assert!(settled.pot.eligible.iter().eq(&pot.eligible));
        let awards = settled.awards.iter();
        let awards: Vec<_> = awards.map(|award| (award.seat, award.amount)).collect();
        assert_eq!(awards, hand.awards(pot, shown));
        for award in &settled.awards {
            hand.award(award.seat, award.amount);
            match &award.reason {
                AwardReason::EveryoneElseFolded => assert!(shown.is_empty()),
                AwardReason::NoOtherEligible => {
                    assert!(!shown.is_empty() && pot.eligible.len() == 1);
                }
                AwardReason::StrongestBestFive { best_five, against } => {
                    let own = &shown[&award.seat];
                    assert_eq!(category(best_five.category), own.0);
                    assert_eq!(against.len(), pot.eligible.len() - 1);
                    for comparison in against {
                        let rival = &comparison.best_five;
                        let theirs = &shown[&comparison.rival];
                        assert_eq!(category(rival.category), theirs.0);
                        assert_eq!(comparison.first_difference.is_none(), own == theirs);
                        let decided = match (own.0 == theirs.0, own == theirs) {
                            (false, _) => "beat another category",
                            (true, false) => "beat its own category",
                            (true, true) => "tied",
                        };
                        count(tally, &format!("{:?} {decided}", best_five.category));
                        if let Some(difference) = comparison.first_difference {
                            compare_difference(best_five, rival, difference);
                        }
                    }
                }
            }
        }
    }
    let closing = hand
        .members
        .iter()
        .map(|(seat, member)| (seat, &member.stack));
    assert!(settlement.closing_stacks.iter().eq(closing));
}

/// The cards of two hands are alike up to where the comparison stops, and there the first has the higher one.
fn compare_difference(stronger_five: &BestFive, weaker_five: &BestFive, difference: Difference) {
    match difference {
        Difference::Category { stronger, weaker } => {
            let categories = [stronger_five.category, weaker_five.category];
            assert_eq!(categories, [stronger, weaker]);
            assert!(category(stronger) > category(weaker));
        }
        Difference::Rank {
            position,
            stronger,
            weaker,
        } => {
            let ours = stronger_five.cards.map(|card| rank(card.rank));
            let theirs = weaker_five.cards.map(|card| rank(card.rank));
            assert_eq!(stronger_five.category, weaker_five.category);
            assert_eq!(ours[..position], theirs[..position]);
            assert_eq!(ours[position], rank(stronger));
            assert_eq!(theirs[position], rank(weaker));
            assert!(ours[position] > theirs[position]);
        }
    }
}

/// How many cards of the board lie there in a betting round.
fn cards_out(round: BettingRound) -> usize {
    match round {
        BettingRound::BeforeTheFlop => 0,
        BettingRound::Flop => 3,
        BettingRound::Turn => 4,
        BettingRound::River => 5,
    }
}
