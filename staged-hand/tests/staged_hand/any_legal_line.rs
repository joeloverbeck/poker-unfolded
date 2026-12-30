//! Any legal line of A's, played to the river or to an earlier finish.

use std::collections::BTreeMap;

use poker_unfolded::{
    Action, AwardReason, BettingRound, Card, Choice, Choices, ClosedBy, Event, Moment, Rank::*,
    Refusal, Return, Seat, Sizes, StagedDeal, Status, Suit::*, View,
};
use staged_hand::{Next, StagedHand};

use super::support::{BOARD, acted, after, card, cost, go_on, last, stacks, submit};

fn sizes(choice: &Choice<Sizes>) -> Sizes {
    match choice {
        Choice::Offered(sizes) => *sizes,
        Choice::Closed(rule) => panic!("closed by {rule:?}"),
    }
}

fn choices(hand: &StagedHand) -> &Choices {
    hand.view().choices.as_ref().expect("the decision is A's")
}

/// Chips in the middle and in all stacks.
fn all_chips(view: &View) -> u32 {
    stacks(view).iter().sum::<u32>() + view.pot.total()
}

/// What each member won, pot by pot in the order they were settled.
fn awards(view: &View) -> Vec<(u32, Vec<(Seat, u32)>)> {
    let settlement = view.settlement.as_ref().expect("the hand is settled");
    let pots = settlement.pots.iter();
    pots.map(|awarded| {
        let awards = awarded.awards.iter().map(|it| (it.seat, it.amount));
        (awarded.pot.amount, awards.collect())
    })
    .collect()
}

fn reveals(events: &[Event]) -> Vec<Vec<Seat>> {
    let events = events.iter();
    events
        .filter_map(|event| match event {
            Event::Showdown { private_cards } => Some(private_cards.keys().copied().collect()),
            _ => None,
        })
        .collect()
}

/// To the flop, with the key's pot of 8 and 198, 30, 98 and 198 behind.
const CALL: Action = Action::Call;

/// Key, "Turn order and amounts", from A's bet of 20 to the decision at 88.
#[test]
fn the_worked_line_comes_back_to_you_at_88() {
    let mut hand = after(&[CALL]);
    let flop = Sizes {
        least: cost(0, 2, 2, 196),
        most: cost(0, 198, 198, 0),
    };
    assert_eq!(sizes(&choices(&hand).bet), flop, "\"bet 2–198\"");
    assert_eq!(choices(&hand).fold, cost(0, 0, 0, 198), "even for free");

    submit(&mut hand, Action::Bet { to: 20 }).expect("a legal bet");
    go_on(&mut hand);
    let answers = [
        (Seat::A, Action::Bet { to: 20 }),
        (Seat::B, Action::Raise { to: 30 }),
        (Seat::C, Action::Call),
        (Seat::D, Action::Fold),
    ];
    let view = hand.view();
    assert_eq!(acted(view)[4..], answers);
    assert_eq!(stacks(view), [178, 0, 68, 198]);
    assert_eq!((view.pot.earlier_rounds, view.pot.this_round), (8, 80));
    let not_reopened = ClosedBy::NotReopened {
        risen_by: 10,
        full_increment: 20,
    };
    assert_eq!(choices(&hand).raise, Choice::Closed(not_reopened));

    let waiting = view.clone();
    let refused = submit(&mut hand, Action::Raise { to: 50 });
    assert_eq!(refused, Err(Refusal::ClosedAction(not_reopened)));
    assert_eq!(*hand.view(), waiting);
    assert_eq!(submit(&mut hand, CALL), Ok(cost(20, 10, 30, 168)));
    assert_eq!(hand.view().pot.total(), 98);
}

/// Key, "Turn order and amounts" and "Settlement": the rest of the hand, one event at a time.
#[test]
fn the_worked_line_ends_with_two_awards_and_every_chip_accounted_for() {
    let mut hand = after(&[CALL, Action::Bet { to: 20 }, CALL]);
    assert_eq!(last(&hand), &dealt(BettingRound::Turn, BOARD[3]));
    let turn = Sizes {
        least: cost(0, 2, 2, 166),
        most: cost(0, 168, 168, 0),
    };
    assert_eq!(sizes(&choices(&hand).bet), turn, "\"open for 2–168\"");

    let bet = submit(&mut hand, Action::Bet { to: 80 });
    assert_eq!(bet, Ok(cost(0, 80, 80, 88)));
    hand.go_on();
    let called = hand.view().clone();
    let last_action = (Seat::C, Action::Call);
    assert_eq!(acted(&called).last(), Some(&last_action));
    assert_eq!(called.pot.total(), 246);
    assert_eq!(called.members[&Seat::C].status, Status::AllIn);

    hand.go_on();
    let returned = Return {
        seat: Seat::A,
        amount: 12,
    };
    assert_eq!(last(&hand), &Event::Returned(returned));
    assert_eq!(stacks(hand.view()), [100, 0, 0, 198]);
    assert_eq!(hand.view().pot.total(), 234);

    // "The board is complete and the award is still unknown."
    hand.go_on();
    assert_eq!(last(&hand), &dealt(BettingRound::River, BOARD[4]));
    let river = hand.view();
    let mut rivals = river.members.iter().filter(|(seat, _)| **seat != Seat::A);
    assert!(rivals.all(|(_, rival)| rival.revealed_cards.is_none()));
    assert_eq!(river.settlement, None);
    assert_eq!(hand.next(), Next::Continue, "no check is asked for");

    let rest = go_on(&mut hand);
    assert_eq!(reveals(&rest[..1]), [[Seat::A, Seat::B, Seat::C]]);
    assert_eq!(rest.len(), 3, "the showdown and two awards");
    assert_eq!(hand.next(), Next::HandOver);
    let view = hand.view();
    let side = (136, vec![(Seat::A, 68), (Seat::C, 68)]);
    let main = (98, vec![(Seat::B, 98)]);
    assert_eq!(awards(view), [side, main]);
    assert_eq!(stacks(view), [168, 98, 68, 198]);
    assert_eq!(view.members[&Seat::D].revealed_cards, None);
}

fn dealt(round: BettingRound, card: Card) -> Event {
    Event::BoardDealt {
        round,
        cards: vec![card],
    }
}

/// Key, "If A folds instead".
#[test]
fn your_fold_at_88_leaves_you_178_and_the_board_to_watch() {
    let mut hand = after(&[CALL, Action::Bet { to: 20 }]);
    assert_eq!(
        submit(&mut hand, Action::Fold),
        Ok(cost(20, 0, 20, 178)),
        "the 20 stay in"
    );
    let rest = go_on(&mut hand);
    assert_eq!(rest.len(), 4, "turn, river, showdown and one award");
    assert_eq!(rest[0], dealt(BettingRound::Turn, BOARD[3]));
    assert_eq!(rest[1], dealt(BettingRound::River, BOARD[4]));
    assert_eq!(reveals(&rest), [[Seat::B, Seat::C]]);
    assert_eq!(hand.next(), Next::HandOver);
    assert_eq!(awards(hand.view()), [(88, vec![(Seat::B, 88)])]);
    assert_eq!(stacks(hand.view()), [178, 88, 68, 198]);
    assert!(hand.view().private_cards.is_some());
}

/// Key, "Turn order and amounts": at 88 "A may call 10 more, leaving 168, or fold. [...] A
/// cannot raise". Once the hand is over nothing can be asked of that decision.
#[test]
fn an_answered_decision_is_past() {
    let mut hand = after(&[CALL, Action::Bet { to: 20 }]);
    let at_88 = hand.view().decision.expect("A decides at 88").moment;
    let call = hand.preview(at_88, CALL).expect("a call");
    assert_eq!(call.cost, cost(20, 10, 30, 168));
    submit(&mut hand, Action::Fold).expect("a fold");
    go_on(&mut hand);
    assert_eq!(hand.next(), Next::HandOver);
    assert_eq!(hand.preview(at_88, CALL), Err(Refusal::BetweenHands));
}

/// Spec #36, "One playable hand": "if A bets 40 instead of 20, Bram can call all-in for 30."
#[test]
fn bram_calls_a_bet_of_40_with_his_last_30() {
    let mut hand = after(&[CALL]);
    submit(&mut hand, Action::Bet { to: 40 }).expect("a legal bet");
    hand.go_on();
    let all_in = Event::Acted {
        seat: Seat::B,
        action: CALL,
        cost: cost(0, 30, 30, 0),
    };
    assert_eq!(last(&hand), &all_in);
}

/// `house-rules.md`: "with a target of 30 and 10 already committed, raising by 20 means
/// raising to 50 and adding 40 chips." A checks, Calla opens for 10, A calls, and Bram, who had
/// checked, raises all-in to 30. That is 20 more since A called: a full increment of 10 and
/// then of 20, so A may raise again.
#[test]
fn with_10_in_against_30_a_raise_to_50_adds_40() {
    let hand = after(&[CALL, Action::Check, CALL]);
    let view = hand.view();
    assert_eq!((view.target, view.members[&Seat::A].commitment), (30, 10));
    let raise = Sizes {
        least: cost(10, 40, 50, 148),
        most: cost(10, 188, 198, 0),
    };
    assert_eq!(sizes(&choices(&hand).raise), raise);
    let decision = view.decision.expect("A's decision").moment;
    let to_50 = hand.check(decision, Action::Raise { to: 50 });
    assert_eq!(to_50, Ok(cost(10, 40, 50, 148)));
}

/// `house-rules.md`, "Ending the hand": "If all rivals folded, no board completion or showdown
/// is needed, and the winner takes the contested chips because of the folds." Author-derived:
/// the 198 come back, and the pot is the 8 from before the flop.
#[test]
fn a_bet_that_everyone_folds_to_ends_the_hand_at_once() {
    let mut hand = after(&[CALL]);
    submit(&mut hand, Action::Bet { to: 198 }).expect("a legal bet");
    let passed = go_on(&mut hand);
    assert_eq!(hand.next(), Next::HandOver);
    assert_eq!(hand.view().board, BOARD[..3], "no more cards");
    assert!(reveals(&passed).is_empty());
    assert_eq!(awards(hand.view()), [(8, vec![(Seat::A, 8)])]);
    let settlement = hand.view().settlement.as_ref().expect("settled");
    let reason = &settlement.pots[0].awards[0].reason;
    assert_eq!(reason, &AwardReason::EveryoneElseFolded);
    assert_eq!(stacks(hand.view()), [206, 30, 98, 198]);
}

/// The same rule when a rival wins. Calla's bet of 10 comes back to her, and her cards stay
/// hers.
#[test]
fn calla_wins_without_showing_when_everyone_folds_to_her() {
    let hand = after(&[CALL, Action::Check, Action::Fold]);
    assert_eq!(hand.next(), Next::HandOver);
    assert_eq!(awards(hand.view()), [(8, vec![(Seat::C, 8)])]);
    assert_eq!(stacks(hand.view()), [198, 30, 106, 198]);
    let calla = &hand.view().members[&Seat::C];
    assert!(calla.holds_concealed_cards && calla.revealed_cards.is_none());
}

/// `house-rules.md`: "If calling costs the entire remaining stack, identify the resulting pots
/// the caller can win." Dorn goes all-in to 200 over a raise to 150. Author-derived: Bram's 32
/// cap the main pot at 32 from each of three and Calla's 2, which is 98. A and Dorn have 168
/// more each above it, which is 336.
#[test]
fn calling_dorns_all_in_takes_your_whole_stack_for_two_pots() {
    let hand = after(&[Action::Raise { to: 150 }]);
    let Choice::Offered(call) = &choices(&hand).call else {
        panic!("a call is offered");
    };
    assert_eq!(call.cost, cost(150, 50, 200, 0));
    let whole_stack = call.whole_stack.as_ref().expect("the whole stack");
    let can_win: Vec<u32> = whole_stack.can_win.iter().map(|pot| pot.amount).collect();
    assert_eq!(can_win, [98, 336]);
    assert!(whole_stack.can_still_add.is_empty());
    assert_eq!(whole_stack.returned, None);

    // Key, "The hand as each member can see it": Dorn's pair of sixes loses to A's two pair,
    // and Bram's three sixes beat both.
    let hand = after(&[Action::Raise { to: 150 }, CALL]);
    let side = (336, vec![(Seat::A, 336)]);
    let main = (98, vec![(Seat::B, 98)]);
    assert_eq!(awards(hand.view()), [side, main]);
    assert_eq!(stacks(hand.view()), [336, 98, 98, 0]);
}

/// `house-rules.md`: "Each pot with one eligible member is awarded to that member". Calla calls
/// 20 on the turn and folds to A's last 148 on the river. Author-derived: the 148 come back,
/// the side pot of 40 is A's alone, and Bram's three sixes take the 98.
#[test]
fn a_side_pot_with_nobody_else_in_it_is_yours_whatever_bram_shows() {
    let line = [
        CALL,
        Action::Bet { to: 20 },
        CALL,
        Action::Bet { to: 20 },
        Action::Bet { to: 148 },
    ];
    let hand = after(&line);
    let side = (40, vec![(Seat::A, 40)]);
    let main = (98, vec![(Seat::B, 98)]);
    assert_eq!(awards(hand.view()), [side, main]);
    let settlement = hand.view().settlement.as_ref().expect("settled");
    let reason = &settlement.pots[0].awards[0].reason;
    assert_eq!(reason, &AwardReason::NoOtherEligible);
    assert_eq!(stacks(hand.view()), [188, 98, 48, 198]);
}

/// `house-rules.md`, "House action boundary". A's call at 88 ends the round, and the evening
/// goes on to A's decision on the turn before A has seen the card.
#[test]
fn no_action_goes_past_a_moment_that_is_not_shown_yet() {
    let mut hand = after(&[CALL, Action::Bet { to: 20 }]);
    let at_88 = hand.view().moment;
    submit(&mut hand, CALL).expect("the key's call");
    let shown = hand.view().clone();
    assert!(shown.board.len() == 3, "the king is not shown yet");
    let on_the_turn = Moment {
        position: at_88.position + 2,
        ..at_88
    };
    for decision in [at_88, shown.moment, on_the_turn] {
        for action in [CALL, Action::Check, Action::Bet { to: 2 }, Action::Fold] {
            let refused = Err(Refusal::NotThePendingDecision);
            assert_eq!(hand.check(decision, action), refused);
            assert_eq!(hand.submit(decision, action), refused);
            assert_eq!(*hand.view(), shown, "{action:?} at {decision:?}");
        }
    }
    hand.go_on();
    assert_eq!(hand.view().moment, on_the_turn);
    assert_eq!(hand.next(), Next::YourDecision);
    assert_eq!(hand.view().pot.total(), 98);
}

/// The same rule out of turn: Bram's decision is not A's to make.
#[test]
fn nobody_acts_for_bram() {
    let mut hand = after(&[CALL]);
    submit(&mut hand, Action::Bet { to: 20 }).expect("a legal bet");
    let shown = hand.view().clone();
    let decision = shown.decision.expect("Bram's decision").moment;
    let refused = Err(Refusal::NotThisMembersDecision { deciding: Seat::B });
    assert_eq!(hand.submit(decision, Action::Fold), refused);
    assert_eq!(*hand.view(), shown);
}

/// Totals worth trying between the least and the most: both ends and beside them, sizes
/// between, and each total that puts a rival all-in or stops one chip short of it.
fn worth_trying(view: &View, Sizes { least, most }: Sizes) -> Vec<u32> {
    let (least, most) = (least.total, most.total);
    let mut totals = vec![least, least + 1, most.saturating_sub(1), most];
    totals.extend((1..4).map(|quarter| least + (most - least) * quarter / 4));
    for (seat, member) in &view.members {
        if *seat != Seat::A && member.status == Status::In {
            let whole_stack_to = member.commitment + member.stack;
            totals.extend([whole_stack_to - 1, whole_stack_to, whole_stack_to + 1]);
        }
    }
    totals.retain(|total| (least..=most).contains(total));
    totals.sort_unstable();
    totals.dedup();
    totals
}

/// Every kind of action open to A, and [`worth_trying`]'s totals for a bet and a raise.
fn open_to_you(view: &View) -> Vec<Action> {
    let choices = view.choices.as_ref().expect("the decision is A's");
    let mut open = vec![Action::Fold];
    if let Choice::Offered(_) = choices.check {
        open.push(Action::Check);
    }
    if let Choice::Offered(_) = choices.call {
        open.push(Action::Call);
    }
    if let Choice::Offered(sizes) = choices.bet {
        let totals = worth_trying(view, sizes).into_iter();
        open.extend(totals.map(|to| Action::Bet { to }));
    }
    if let Choice::Offered(sizes) = choices.raise {
        let totals = worth_trying(view, sizes).into_iter();
        open.extend(totals.map(|to| Action::Raise { to }));
    }
    open
}

/// What a walk through A's choices came across.
#[derive(Default)]
struct Walked {
    lines: u32,
    /// A finish without a showdown, by who won it.
    uncontested: BTreeMap<Seat, u32>,
    showdowns: u32,
    longest: usize,
}

impl Walked {
    /// Plays every line that starts with `line`, each to the end of the hand.
    fn walk(&mut self, line: &mut Vec<Action>) {
        let hand = after(line);
        let view = hand.view();
        assert_eq!(all_chips(view), 532, "{line:?}");
        match hand.next() {
            Next::YourDecision => {
                for action in open_to_you(view) {
                    line.push(action);
                    self.walk(line);
                    line.pop();
                }
            }
            Next::HandOver => self.ended(line, view),
            other => panic!("{line:?} ends in {other:?}"),
        }
    }

    fn ended(&mut self, line: &[Action], view: &View) {
        self.lines += 1;
        self.longest = self.longest.max(line.len());
        assert_eq!(view.pot.total(), 0, "{line:?}");
        let still_in = view.members.iter();
        let still_in = still_in.filter(|(_, member)| member.status != Status::Folded);
        let still_in: Vec<Seat> = still_in.map(|(seat, _)| *seat).collect();
        match still_in[..] {
            [winner] => {
                assert!(reveals(&view.history).is_empty(), "{line:?}");
                *self.uncontested.entry(winner).or_default() += 1;
            }
            _ => {
                assert_eq!(reveals(&view.history), [still_in], "{line:?}");
                assert_eq!(view.board, BOARD, "{line:?}");
                self.showdowns += 1;
            }
        }
    }
}

/// Every decision that a rival reaches has a legal response, whatever A does. The game judges
/// each of them, and none is refused or missing.
#[test]
fn every_line_of_yours_is_answered_to_the_end_of_the_hand() {
    let mut walked = Walked::default();
    walked.walk(&mut Vec::new());
    println!(
        "{} lines, up to {} actions of A's: {} showdowns, won without one {:?}",
        walked.lines, walked.longest, walked.showdowns, walked.uncontested
    );
    assert!(walked.showdowns > 0 && walked.longest >= 5);
    // Dorn alone has nothing prepared that wins a hand without a showdown.
    let winners: Vec<Seat> = walked.uncontested.keys().copied().collect();
    assert_eq!(winners, [Seat::A, Seat::B, Seat::C]);
}

/// The totals that the walk leaves out: every bet on the flop, and every one on the turn after
/// the worked flop. The preview costs what the bet then costs.
#[test]
fn every_size_of_a_bet_is_answered() {
    let to_the_turn = [CALL, Action::Bet { to: 20 }, CALL];
    for (line, most) in [(&to_the_turn[..1], 198), (&to_the_turn[..], 168)] {
        for to in 2..=most {
            let mut hand = after(line);
            let decision = hand.view().decision.expect("A's decision").moment;
            let preview = hand.check(decision, Action::Bet { to });
            assert_eq!(submit(&mut hand, Action::Bet { to }), preview);
            assert_eq!(preview, Ok(cost(0, to, to, most - to)));
            // A matches whatever comes back, and checks when nothing does.
            go_on(&mut hand);
            while hand.next() == Next::YourDecision {
                let owes = matches!(choices(&hand).call, Choice::Offered(_));
                let action = if owes { CALL } else { Action::Check };
                submit(&mut hand, action).expect("one of the two is open");
                go_on(&mut hand);
            }
            assert_eq!(hand.next(), Next::HandOver, "a bet of {to}");
            assert_eq!(stacks(hand.view()).iter().sum::<u32>(), 532);
        }
    }
}

/// The worked deal with other cards for these seats, and another turn and river.
fn dealt_otherwise(private_cards: &[(Seat, [Card; 2])], turn_and_river: [Card; 2]) -> StagedDeal {
    let mut deal = staged_hand::cards();
    deal.private_cards.extend(private_cards.iter().copied());
    deal.board[3..].copy_from_slice(&turn_and_river);
    deal
}

/// A response knows nothing that its member does not. The deals differ from the worked one in
/// what a member cannot see: the cards of every other member, and the turn and river before
/// they come. The first two are the key's variants. Together they change everybody's cards.
#[test]
fn concealed_cards_change_no_response() {
    let lines: [&[Action]; 7] = [
        &[CALL, Action::Bet { to: 20 }, CALL, Action::Bet { to: 80 }],
        &[CALL, Action::Bet { to: 20 }, Action::Fold],
        &[CALL, Action::Bet { to: 40 }],
        &[CALL, Action::Check, CALL, Action::Raise { to: 50 }],
        &[CALL, Action::Check, Action::Fold],
        &[Action::Raise { to: 150 }, CALL],
        &[Action::Raise { to: 12 }, Action::Bet { to: 5 }, CALL],
    ];
    let as_worked = [BOARD[3], BOARD[4]];
    let bram = (Seat::B, [card(Queen, Hearts), card(Five, Hearts)]);
    let dorn = (Seat::D, [card(Queen, Clubs), card(Ten, Clubs)]);
    let calla = (Seat::C, [card(King, Spades), card(King, Clubs)]);
    let you = (Seat::A, [card(Three, Spades), card(Two, Hearts)]);
    let otherwise = [card(Two, Clubs), card(Two, Diamonds)];
    let deals = [
        dealt_otherwise(&[bram], as_worked),
        dealt_otherwise(&[dorn], as_worked),
        dealt_otherwise(&[], otherwise),
        dealt_otherwise(&[you, bram, calla], otherwise),
        dealt_otherwise(&[you, bram, dorn], as_worked),
        dealt_otherwise(&[you, calla, dorn], otherwise),
    ];
    for line in lines {
        let played = |deal: StagedDeal| {
            let hand = StagedHand::with(staged_hand::table(), deal);
            let mut hand = hand.expect("a legal deal");
            go_on(&mut hand);
            for action in line {
                submit(&mut hand, *action).expect("a legal line");
                go_on(&mut hand);
            }
            acted(hand.view())
        };
        let worked = played(staged_hand::cards());
        assert!(worked.len() > line.len());
        for deal in &deals {
            assert_eq!(played(deal.clone()), worked, "{line:?} in {deal:?}");
        }
    }
}
