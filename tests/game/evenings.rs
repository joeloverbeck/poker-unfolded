//! Steps for playing an evening of several hands, and the evenings that several tests share.

use poker_unfolded::{
    Action, BettingRound, BetweenHands, Blind, Evening, Event, NoNextHand, Seat, StagedDeal,
    StagedTable, Submission, SubmissionBetweenHands,
};

use crate::support::{
    SEATS, act, answer, by_seat, check_or_call, deal_of, deciding, table_of, view, views,
};

/// Four members with these opening stacks and D on the button, so that A posts the first small
/// blind and B the first big blind, as in the key's "Button movement".
pub fn four_members(human: Seat, opening_stacks: [u32; 4]) -> Evening {
    let table = table_for_four(human, opening_stacks);
    Evening::staged(table, deal_to(SEATS)).expect("a legal staged evening")
}

/// The table of [`four_members`], before anything is dealt.
pub fn table_for_four(human: Seat, opening_stacks: [u32; 4]) -> StagedTable {
    StagedTable {
        human,
        ..table_of(&by_seat(opening_stacks), Seat::D)
    }
}

/// Cards for a hand between the members at these seats. At a showdown B's three kings beat D's
/// three nines, which beat the high cards of A and C.
pub fn deal_to(seats: impl IntoIterator<Item = Seat>) -> StagedDeal {
    let private_cards = |seat| match seat {
        Seat::A => "A♣ Q♦",
        Seat::B => "K♥ K♦",
        Seat::C => "J♥ T♦",
        Seat::D => "9♣ 9♠",
    };
    let dealt = seats.into_iter().map(|seat| (seat, private_cards(seat)));
    deal_of(&dealt.collect::<Vec<_>>(), "K♠ 9♥ 7♦ 4♣ 2♠")
}

/// The seats where somebody sits now.
pub fn occupied(evening: &Evening) -> Vec<Seat> {
    views(evening)[0].members.keys().copied().collect()
}

/// Every stack at the table now, by seat.
pub fn stacks(evening: &Evening) -> Vec<(Seat, u32)> {
    let members = &views(evening)[0].members;
    members.iter().map(|(seat, m)| (*seat, m.stack)).collect()
}

/// Starts the next hand for everyone still at the table.
pub fn next_hand(evening: &mut Evening) {
    let deal = deal_to(occupied(evening));
    evening
        .next_staged_hand(deal)
        .expect("nothing keeps the next hand from starting");
}

/// Everyone folds in turn until one member is left.
pub fn everyone_folds(evening: &mut Evening) {
    while let Some(seat) = deciding(evening) {
        act(evening, seat, Action::Fold);
    }
}

/// Everyone puts in 2 before the flop. There A checks and B bets 100, so C can only call with
/// the 30 they have left, and D and A have yet to answer.
pub fn c_faces_an_all_in_call() -> Evening {
    let mut evening = four_members(Seat::A, [200, 200, 32, 200]);
    act(&mut evening, Seat::C, Action::Call);
    act(&mut evening, Seat::D, Action::Call);
    act(&mut evening, Seat::A, Action::Call);
    act(&mut evening, Seat::B, Action::Check);
    act(&mut evening, Seat::A, Action::Check);
    act(&mut evening, Seat::B, Action::Bet { to: 100 });
    evening
}

/// The first hand, in which A goes all-in for 200, B calls and wins, and C and D fold.
pub fn a_loses_everything(human: Seat) -> Evening {
    let mut evening = four_members(human, [200; 4]);
    act(&mut evening, Seat::C, Action::Fold);
    act(&mut evening, Seat::D, Action::Fold);
    act(&mut evening, Seat::A, Action::Raise { to: 200 });
    act(&mut evening, Seat::B, Action::Call);
    assert_eq!(stacks(&evening), by_seat([0, 400, 200, 200]));
    evening
}

/// The first hand with these opening stacks, in which everyone folds to B, who wins 1 from A.
/// Then the members at `leaving` leave.
pub fn after_a_first_hand_with(opening_stacks: [u32; 4], leaving: &[Seat]) -> Evening {
    let human = SEATS.into_iter().find(|seat| !leaving.contains(seat));
    let mut evening = four_members(human.expect("somebody stays"), opening_stacks);
    everyone_folds(&mut evening);
    for seat in leaving {
        leave(&mut evening, *seat);
    }
    evening
}

/// Who has the button, who posted the small blind if anyone did, and who posted the big blind.
pub type Posts = (Seat, Option<Seat>, Seat);

/// The button and the blinds of the hand now being played, on which every view agrees with the
/// public history.
pub fn posts(evening: &Evening) -> Posts {
    let views = views(evening);
    let posted = |wanted: Blind| {
        views[0].history.iter().find_map(|event| match event {
            Event::BlindPosted { seat, blind, .. } if *blind == wanted => Some(*seat),
            _ => None,
        })
    };
    let (small, big) = (posted(Blind::Small), posted(Blind::Big));
    for view in &views {
        assert_eq!((view.small_blind, view.big_blind), (small, big));
        assert_eq!(view.button, views[0].button);
    }
    let big = big.expect("somebody always posts the big blind");
    (views[0].button, small, big)
}

/// Finishes the hand being played, plays so many more and says who posts in each of them.
pub fn next_posts(evening: &mut Evening, hands: usize) -> Vec<Posts> {
    let next = |_| {
        everyone_folds(evening);
        next_hand(evening);
        posts(evening)
    };
    (0..hands).map(next).collect()
}

/// Who decides before the flop and on the flop, in order, while nobody bets or folds.
pub fn order_of_play(evening: &mut Evening) -> [Vec<Seat>; 2] {
    let mut order = [vec![], vec![]];
    while let Some(seat) = deciding(evening) {
        match view(evening, seat).round {
            BettingRound::BeforeTheFlop => order[0].push(seat),
            BettingRound::Flop => order[1].push(seat),
            BettingRound::Turn | BettingRound::River => {}
        }
        check_or_call(evening, seat);
    }
    order
}

/// This choice of the member at `seat`, after the hand that has just been played.
pub fn choose(evening: &Evening, seat: Seat, choice: BetweenHands) -> SubmissionBetweenHands {
    SubmissionBetweenHands {
        after_hand: views(evening)[0].moment.hand,
        seat,
        choice,
    }
}

/// The member at `seat` makes this choice before the next hand.
pub fn between_hands(evening: &mut Evening, seat: Seat, choice: BetweenHands) {
    let submission = choose(evening, seat, choice);
    evening
        .submit_between_hands(submission)
        .expect("the choice is legal");
}

/// The member at `seat` leaves between hands.
pub fn leave(evening: &mut Evening, seat: Seat) {
    between_hands(evening, seat, BetweenHands::Leave);
}

/// Something that a member submitted, or the start of the next hand. The accepted steps of an
/// evening are enough to play it again.
#[derive(Clone, Copy, Debug)]
pub enum Step {
    Acted(Submission),
    BetweenHands(SubmissionBetweenHands),
    /// The start of the hand with this number.
    NextHand(u32),
}

/// Takes a step that the rules allow. `next_hand` starts the hand with the number it is given.
pub fn take_step(
    evening: &mut Evening,
    step: Step,
    next_hand: impl FnOnce(&mut Evening, u32) -> Result<(), NoNextHand>,
) {
    match step {
        Step::Acted(submission) => {
            evening.submit(submission).expect("a legal action");
        }
        Step::BetweenHands(submission) => {
            let submitted = evening.submit_between_hands(submission);
            submitted.expect("a legal choice");
        }
        Step::NextHand(hand) => {
            let started = next_hand(evening, hand);
            started.expect("nothing keeps the next hand from starting");
        }
    }
}

/// An evening that keeps its cards and its steps, so that a test can play it again.
pub struct PlayedEvening {
    /// The cards of each hand.
    pub deals: Vec<StagedDeal>,
    pub steps: Vec<Step>,
    pub evening: Evening,
}

impl PlayedEvening {
    fn act(&mut self, actions: &[(Seat, Action)]) {
        for (seat, action) in actions {
            let submission = answer(&self.evening, *seat, *action);
            self.take(Step::Acted(submission));
        }
    }

    fn between_hands(&mut self, seat: Seat, choice: BetweenHands) {
        let submission = choose(&self.evening, seat, choice);
        self.take(Step::BetweenHands(submission));
    }

    fn take(&mut self, step: Step) {
        take(&mut self.evening, step, &self.deals);
        self.steps.push(step);
    }

    /// The same steps over other cards.
    pub fn replayed_with(&self, deals: &[StagedDeal]) -> Evening {
        let mut evening = start(Seat::A, deals);
        for step in &self.steps {
            take(&mut evening, *step, deals);
        }
        evening
    }
}

/// The first of these hands, between four members with 200 each and D on the button.
pub fn start(human: Seat, deals: &[StagedDeal]) -> Evening {
    let table = table_for_four(human, [200; 4]);
    Evening::staged(table, deals[0].clone()).expect("a legal staged evening")
}

/// Takes a step that the rules allow, in an evening with these cards.
pub fn take(evening: &mut Evening, step: Step, deals: &[StagedDeal]) {
    take_step(evening, step, |evening, hand| {
        evening.next_staged_hand(deals[hand as usize - 1].clone())
    });
}

/// One evening of five hands. It has two showdowns, an all-in, wins by folds, a top-up, a
/// rebuy, departures, a missing small blind, a dead button and the switch to two members. Its
/// cards and actions are author-chosen.
pub fn an_evening(human: Seat) -> PlayedEvening {
    use Action::{Bet, Call, Check, Fold, Raise};
    use Seat::{A, B, C, D};
    let deals = vec![
        deal_of(
            &[(A, "A♣ Q♦"), (B, "K♥ K♦"), (C, "J♥ T♦"), (D, "8♣ 8♠")],
            "K♠ 9♥ 7♦ 4♣ 2♠",
        ),
        deal_of(
            &[(A, "A♥ 5♦"), (B, "Q♥ Q♠"), (C, "3♣ 3♦"), (D, "J♠ T♠")],
            "Q♣ 9♦ 6♣ 4♠ 2♥",
        ),
        deal_of(
            &[(A, "7♣ 7♥"), (B, "K♣ J♦"), (D, "T♥ 5♠")],
            "7♠ 8♦ 2♣ A♦ 3♥",
        ),
        deal_of(
            &[(A, "6♥ 6♦"), (B, "9♠ 4♥"), (D, "A♠ 5♣")],
            "J♣ T♣ 3♠ 2♦ 8♥",
        ),
        deal_of(&[(A, "9♣ 4♦"), (B, "K♥ 7♦")], "9♥ Q♦ 5♥ 6♠ 2♠"),
    ];
    let mut played = PlayedEvening {
        evening: start(human, &deals),
        deals,
        steps: Vec::new(),
    };

    // D has the button. A loses 163 to B at the showdown and tops up.
    played.act(&[(C, Fold), (D, Fold), (A, Raise { to: 163 }), (B, Call)]);
    played.act(&[(A, Check), (B, Check)].repeat(3));
    played.between_hands(A, BetweenHands::TopUp);
    played.take(Step::NextHand(2));

    // A has the button, goes all-in and loses 200 to B. C folds the big blind of 2 and leaves.
    played.act(&[(D, Fold), (A, Raise { to: 200 }), (B, Call), (C, Fold)]);
    played.between_hands(C, BetweenHands::Leave);
    played.between_hands(A, BetweenHands::Rebuy);
    played.take(Step::NextHand(3));

    // B has the button, nobody posts the small blind and D posts 2, which A wins on the flop.
    played.act(&[(A, Call), (B, Fold), (D, Check)]);
    played.act(&[(D, Check), (A, Bet { to: 10 }), (D, Fold)]);
    played.take(Step::NextHand(4));

    // The button stands at C's empty seat. D posts 1, which A wins with the big blind.
    played.act(&[(B, Fold), (D, Fold)]);
    played.between_hands(D, BetweenHands::Leave);
    played.take(Step::NextHand(5));

    // A has the button and wins 2 from B at the showdown. That ends with A's departure.
    played.act(&[(A, Call), (B, Check)]);
    played.act(&[(B, Check), (A, Check)].repeat(3));
    played.between_hands(A, BetweenHands::Leave);
    assert!(played.evening.is_over());
    played
}
