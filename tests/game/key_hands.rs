//! The answer key's staged hand and fold branch, each with the three deals the key compares,
//! played to the end and kept so that a test can play them again.

use poker_unfolded::{Action, Evening, Event, Moment, Seat, StagedDeal, Submission};

use crate::support::{act, answer, cards, key_deal, key_table, view};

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
