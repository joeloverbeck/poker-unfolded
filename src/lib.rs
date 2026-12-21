//! The game at The Side Pot: the part of Poker Unfolded that knows the rules of
//! `docs/rules/house-rules.md` and has no screen.
//!
//! Everything goes through one [`Evening`]. Start it at a staged hand, read one member's
//! [`View`], and submit an [`Action`] for the pending [`Decision`]. The game does the rest:
//! it posts the blinds, deals the board, returns unmatched chips and settles the pots, and
//! stops at the next decision or at the end of the hand.
//!
//! [`Help::of`] works out from a view, and from nothing else, what its member can be told about
//! their cards, choices and costs.
//!
//! The words are those of `GLOSSARY.md`.

mod best_five;
mod cards;
mod decision;
mod evening;
mod facts;
mod hand;
mod help;
mod pots;
mod settlement;
mod staging;
mod table;
mod view;

pub use best_five::{BestFive, Category, Difference, HandName};
pub use cards::{Card, Rank, Suit};
pub use decision::{
    Action, Call, Choice, Choices, ClosedBy, Cost, Decision, Refusal, Sizes, Submission,
    WholeStackCall,
};
pub use evening::Evening;
pub use help::{
    Ahead, Change, Compared, Help, Holding, Improvement, MadeHand, MatchingRank, OrderOfHands,
    Part, PlaceOnBoard, PrivateCard, PrivateCards, RivalHand, ShownRival, Standing, Unseen,
};
pub use pots::{Pot, PotName, Return};
pub use settlement::{Award, AwardReason, AwardedPot, Comparison, Settlement};
pub use staging::{StagedDeal, StagedMember, StagedTable, StagingError};
pub use table::{BettingRound, Blind, Blinds, Chips, Moment, Seat};
pub use view::{Event, Member, PotTotal, Status, TargetSetter, View, Wager};
