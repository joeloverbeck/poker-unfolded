//! The answer key's staged hand and fold branch, each with the three deals the key compares,
//! played to the end and kept so that a test can play them again. Help on them is read here too.

use std::collections::BTreeMap;

use poker_unfolded::{
    Action, BettingRound, Category, Evening, Event, HandName, Help, MadeHand, Moment, Pot, PotName,
    Rank, Return, Seat, StagedDeal, Submission,
};

use crate::support::{act, answer, cards, deck, key_deal, key_table, view};

/// The position at which the private cards are dealt: right after the two blinds.
pub const CARDS_DEALT: usize = 2;

/// One staged hand at the key's table, played to the end.
pub struct PlayedHand {
    pub deal: StagedDeal,
    pub submissions: Vec<Submission>,
    pub evening: Evening,
}

impl PlayedHand {
    pub fn new(deal: StagedDeal, actions: &[(Seat, Action)]) -> Self {
        let mut evening = start(&deal);
        let submissions = actions
            .iter()
            .map(|&(seat, action)| {
                let submission = answer(&evening, seat, action);
                act(&mut evening, seat, action);
                submission
            })
            .collect();
        PlayedHand {
            deal,
            submissions,
            evening,
        }
    }

    /// The same public actions over other cards.
    pub fn replayed_with(&self, deal: &StagedDeal) -> Evening {
        let mut evening = start(deal);
        for submission in &self.submissions {
            evening
                .submit(*submission)
                .expect("no card decides whether an action is legal");
        }
        evening
    }

    /// Everything that has happened in public.
    pub fn history(&self) -> Vec<Event> {
        view(&self.evening, Seat::A).history
    }

    /// Every moment of the hand, from before the blinds to after the last award.
    pub fn moments(&self) -> impl Iterator<Item = Moment> + use<> {
        let last = view(&self.evening, Seat::A).moment;
        (0..=last.position).map(move |position| Moment { position, ..last })
    }

    /// The moment just before the private cards become public, when every card of the board is
    /// out.
    pub fn before_the_reveal(&self) -> Moment {
        let shown = |event: &Event| matches!(event, Event::Showdown { .. });
        let position = self.history().iter().position(shown);
        Moment {
            position: position.expect("the hand reached a showdown"),
            ..view(&self.evening, Seat::A).moment
        }
    }
}

/// The key's table and `deal`, with the blinds posted and the first decision pending.
pub fn start(deal: &StagedDeal) -> Evening {
    Evening::staged(key_table(), deal.clone()).expect("the deal is a legal staged hand")
}

/// Key, "Complete diagnostic deal": "In one variant replace B's cards with Q♥ 5♥".
pub fn deal_with_b_changed() -> StagedDeal {
    let mut deal = key_deal();
    deal.private_cards.insert(Seat::B, cards("Q♥ 5♥"));
    deal
}

/// Key, "Complete diagnostic deal": "in the other replace D's with Q♣ T♣".
pub fn deal_with_d_changed() -> StagedDeal {
    let mut deal = key_deal();
    deal.private_cards.insert(Seat::D, cards("Q♣ T♣"));
    deal
}

/// The place in [`PlayedHand::submissions`] of A's answer at stage 4, a call or a fold.
pub const STAGE_4: usize = TO_STAGE_4.len();

/// The place of C's all-in call on the turn, when A has called at stage 4 and then bet.
pub const CS_ALL_IN_CALL: usize = STAGE_4 + 2;

/// Key, "Turn order and amounts": the public actions up to stage 4, where A faces 10 more.
const TO_STAGE_4: [(Seat, Action); 8] = [
    (Seat::C, Action::Call),
    (Seat::D, Action::Call),
    (Seat::A, Action::Call),
    (Seat::B, Action::Check),
    (Seat::A, Action::Bet { to: 20 }),
    (Seat::B, Action::Raise { to: 30 }),
    (Seat::C, Action::Call),
    (Seat::D, Action::Fold),
];

/// Key, "Turn order and amounts": the whole hand, in which A calls at stage 4.
pub fn a_calls(deal: StagedDeal) -> PlayedHand {
    let after = [
        (Seat::A, Action::Call),
        (Seat::A, Action::Bet { to: 80 }),
        (Seat::C, Action::Call),
    ];
    PlayedHand::new(deal, &[&TO_STAGE_4[..], &after].concat())
}

/// Key, "If A folds instead": the same hand, in which A folds at stage 4.
pub fn a_folds(deal: StagedDeal) -> PlayedHand {
    PlayedHand::new(
        deal,
        &[&TO_STAGE_4[..], &[(Seat::A, Action::Fold)]].concat(),
    )
}

/// The key's three deals: the original, B's cards changed and D's cards changed.
pub fn key_deals() -> [StagedDeal; 3] {
    [key_deal(), deal_with_b_changed(), deal_with_d_changed()]
}

/// The key's hand in its three deals, and then the fold branch in the same three.
pub fn key_hands() -> Vec<PlayedHand> {
    let calls = key_deals().map(a_calls);
    let folds = key_deals().map(a_folds);
    calls.into_iter().chain(folds).collect()
}

/// The key's deal, in which everybody folds to B before the flop. Author-derived from "an
/// uncontested winner's cards stay private" in the rules: it shows nobody's cards.
pub fn everyone_folds_to_b() -> PlayedHand {
    let folds = [Seat::C, Seat::D, Seat::A].map(|seat| (seat, Action::Fold));
    PlayedHand::new(key_deal(), &folds)
}

/// Key, "Settlement": the main pot, 32 each from A, B and C with D's folded 2.
pub fn key_main_pot() -> Pot {
    Pot {
        name: PotName::Main,
        amount: 98,
        contributions: BTreeMap::from([(Seat::A, 32), (Seat::B, 32), (Seat::C, 32), (Seat::D, 2)]),
        eligible: vec![Seat::A, Seat::B, Seat::C],
    }
}

/// Key, "Settlement": the side pot, 68 each from A and C.
pub fn key_side_pot() -> Pot {
    Pot {
        name: PotName::Side(1),
        amount: 136,
        contributions: BTreeMap::from([(Seat::A, 68), (Seat::C, 68)]),
        eligible: vec![Seat::A, Seat::C],
    }
}

/// Key, "Turn order and amounts": the 12 of A's turn bet that go unmatched.
pub const KEY_RETURN: Return = Return {
    seat: Seat::A,
    amount: 12,
};

/// A holds `own` on `board`, with the key's betting. Everyone else's cards are of no account, so
/// they are the lowest ones left.
pub fn a_holding(own: &str, board: &str) -> PlayedHand {
    let own = cards::<2>(own);
    let board = cards::<5>(board);
    let mut others = deck().filter(|card| !own.contains(card) && !board.contains(card));
    let mut two = || [others.next().unwrap(), others.next().unwrap()];
    let private_cards = BTreeMap::from([
        (Seat::A, own),
        (Seat::B, two()),
        (Seat::C, two()),
        (Seat::D, two()),
    ]);
    a_calls(StagedDeal {
        private_cards,
        board,
    })
}

/// The help for the member at `seat` on the betting round `round`, just after its cards came.
pub fn help_on(hand: &PlayedHand, seat: Seat, round: BettingRound) -> Help {
    let opens = |event: &Event| match event {
        Event::BoardDealt { round: dealt, .. } => *dealt == round,
        _ => false,
    };
    let now = view(&hand.evening, seat);
    let position = match round {
        BettingRound::BeforeTheFlop => CARDS_DEALT,
        _ => 1 + now.history.iter().position(opens).expect("a dealt round"),
    };
    let moment = Moment {
        position,
        ..now.moment
    };
    Help::of(&hand.evening.view_at(seat, moment).unwrap())
}

/// The facts about the best five, which exist from the flop on.
pub fn made(help: &Help) -> &MadeHand {
    help.made_hand.as_ref().expect("a board of three or more")
}

/// What a best five of this category is called, by the ranks that match or the highest rank.
pub fn name(category: Category, ranks: &[Rank]) -> HandName {
    HandName {
        category,
        ranks: ranks.to_vec(),
    }
}
