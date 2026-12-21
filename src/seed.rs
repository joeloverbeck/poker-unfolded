use std::collections::BTreeMap;
use std::fmt;
use std::io;

use unfolded_random::{SeededRandom, fresh_seed};

use crate::cards::{Card, deck};
use crate::staging::StagedDeal;
use crate::table::Seat;

/// The number that picks the first button of a live evening, or that shuffles the deck of one
/// live hand.
///
/// Whoever starts the evening or the hand draws the seed and is the only one to have it.
/// [`Evening`](crate::Evening) uses it up. It keeps neither the seed nor the burn cards nor the
/// rest of the deck. So no [`View`](crate::View), [`Help`](crate::Help) or refusal can hold any of
/// them, and a client that is built from a view cannot reach them.
///
/// **To replay an evening,** write down the [`number`](Self::number) of each seed before using
/// it. Start again from the [`recorded`](Self::recorded) seeds, and submit the same actions and
/// the same choices between hands. Every hand comes out the same.
///
/// **Use a seed once.** That is why it cannot be copied. The evening's seed picks the first
/// button and nothing else, and every hand has a seed of its own. So neither the button nor the
/// cards of one hand say anything about the cards of another. If one number did both jobs, the
/// button would tell everyone the suit of the bottom card.
///
/// # What it does not protect against
///
/// The generator behind the shuffle is not cryptographic. Whoever has the seed of a hand knows
/// its whole deck, also the cards that were folded. Keep it from every member for good.
///
/// A member cannot work the seed out during the hand. Before a showdown they have seen at most
/// seven cards. Those can lie in the deck in about 6.7 × 10^11 ways, and there are 2^64 seeds, so
/// some 27 million seeds fit what they have seen. Even a search through all seeds would not
/// single out the rest of the deck. After a showdown such a search gets further. It could then
/// come close to the cards that were folded in that one hand, and to nothing else.
///
/// That is an estimate and no proof. The owner accepted this risk for The Side Pot on
/// 21 December 2026, in
/// [a waiver](https://github.com/joeloverbeck/poker-unfolded/issues/19#issuecomment-7898593724)
/// that covers the shared generator. A finding that cards can be predicted goes back to the
/// owner.
///
/// # The deck
///
/// Before the shuffle the cards lie from the aces down to the twos, and of each rank clubs,
/// diamonds, hearts and spades. After it they are dealt from the top. A recorded seed gives the
/// same deal for as long as neither changes.
#[derive(Debug, PartialEq, Eq)]
pub struct Seed(u64);

impl Seed {
    /// A new seed from the operating system.
    pub fn fresh() -> Result<Self, NoFreshSeed> {
        fresh_seed().map(Seed).map_err(NoFreshSeed)
    }

    /// The seed with this number, to replay what was started from it.
    pub const fn recorded(number: u64) -> Self {
        Seed(number)
    }

    /// The number to write down for a replay.
    pub const fn number(&self) -> u64 {
        self.0
    }

    /// One of the four seats, each equally likely.
    pub(crate) fn first_button(self) -> Seat {
        Seat::ALL[SeededRandom::new(self.0).index(Seat::ALL.len())]
    }

    /// Shuffles a deck and deals one hand to the members at `seats`.
    ///
    /// The cards come back as if somebody had staged them, so nothing that follows can depend on
    /// whether a hand is live. The burn cards and the rest of the deck are gone.
    pub(crate) fn deal(self, button: Seat, seats: &[Seat]) -> StagedDeal {
        let mut deck: Vec<Card> = deck().collect();
        SeededRandom::new(self.0).shuffle(&mut deck);
        let mut deck = deck.into_iter();
        let mut next = || deck.next().expect("four members need 16 of the 52 cards");

        let clockwise = button.clockwise().into_iter();
        let clockwise = clockwise.filter(|seat| seats.contains(seat));
        let first: BTreeMap<Seat, Card> = clockwise.clone().map(|seat| (seat, next())).collect();
        let private_cards = clockwise.map(|seat| (seat, [first[&seat], next()]));
        let private_cards = private_cards.collect();

        let _burned = next();
        let flop = [next(), next(), next()];
        let _burned = next();
        let turn = next();
        let _burned = next();
        let river = next();
        StagedDeal {
            private_cards,
            board: [flop[0], flop[1], flop[2], turn, river],
        }
    }
}

/// The operating system gave no fresh seed. Nothing has started and nothing has changed.
#[derive(Debug)]
pub struct NoFreshSeed(io::Error);

impl fmt::Display for NoFreshSeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the operating system gave no fresh seed")
    }
}

impl std::error::Error for NoFreshSeed {
    /// What went wrong when the seed was read.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}
