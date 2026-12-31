//! The game at The Side Pot: the part of Poker Unfolded that knows the rules of
//! `docs/rules/house-rules.md` and has no screen.
//!
//! Everything goes through one [`Evening`]. Start it live, from a [`Seed`] of your own, or at a
//! staged hand. Read one member's [`View`], and submit an [`Action`] for the pending
//! [`Decision`]. The game does the rest: it posts the blinds, deals the cards, returns unmatched
//! chips and settles the pots, and stops at the next decision or at the end of the hand.
//!
//! Between hands nobody has a decision. Submit what a member does there as [`BetweenHands`],
//! read their [`Account`], and start the next hand. The rules move the button and the blinds.
//!
//! [`Help::of`] works out from a view, and from nothing else, what its member can be told about
//! their cards, choices and costs, and about how the hand came out. Its facts are the interface. The text it prints is
//! provisional until there is a window to word them.
//!
//! The words for the game are those of `GLOSSARY.md`. For what it has no word for, such as a
//! [`Submission`] or a [`Refusal`], the code has names of its own.

mod account;
mod best_five;
mod between_hands;
mod cards;
mod decision;
mod evening;
mod facts;
mod hand;
mod help;
mod positions;
mod pots;
mod seed;
mod settlement;
mod staging;
mod table;
mod view;

pub use account::Account;
pub use best_five::{BestFive, Category, Difference, HandName};
pub use between_hands::{
    BetweenHands, ChoicesBetweenHands, ClosedBetweenHands, SubmissionBetweenHands,
};
pub use cards::{Card, NotACard, Rank, Suit};
pub use decision::{
    Action, Betting, Call, Choice, Choices, ClosedBy, Cost, Decision, Outstanding, Preview,
    Refusal, Sizes, Submission, WholeStackCall,
};
pub use evening::Evening;
pub use help::{
    Ahead, But, Change, Compared, Danger, FirstDifference, Folded, Help, Holding, HoldingsThatBeat,
    Improvement, InARivalsHand, MadeHand, MatchingRank, NextCard, NextCardHelps, NextExample,
    OrderOfHands, Outcome, Part, PlaceOnBoard, PrivateCard, PrivateCards, Reason, RivalHand,
    ShownHand, ShownRival, Standing, StillIn, ThreatKind, Unseen,
};
pub use pots::{Pot, PotName, Return, Unmatched};
pub use seed::{NoFreshSeed, Seed};
pub use settlement::{Award, AwardReason, AwardedPot, Comparison, Settlement};
pub use staging::{NoNextHand, StagedDeal, StagedMember, StagedTable, StagingError};
pub use table::{BettingRound, Blind, Blinds, Chips, Moment, Seat};
pub use view::{Event, Member, PotTotal, Status, TargetSetter, View, Wager};
