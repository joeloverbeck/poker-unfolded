//! A second reading of the accepted rules, written apart from the game so that the two can
//! disagree. It plays random staged evenings through the game's public interface and works out
//! for itself:
//!
//! - who has the button and the blinds, who acts, what each action costs and which sizes are open;
//! - the pots, their awards, what goes back, and which cards are shown;
//! - what members buy or take away between hands, and when the evening ends;
//! - which holdings beat a made hand and what they beat it with, which kinds of hand help shows of
//!   them, also after a fold, and which private cards play;
//! - which next cards improve a made hand and which rivals each would let win or tie, and so whether
//!   help says that truly, in no more words than it needs, and of every such card.
//!
//! It leaves everything else to `tests/game/`. That includes the pots offered for a whole-stack
//! call while somebody still has to act, the reasons for closed actions, refused submissions,
//! what a view conceals, live deals, and a staged previous big blind. Of each card that
//! improves a made hand it compares the category alone.
//!
//! The reviewer of the first version of the game wrote it from `docs/rules/house-rules.md`. It
//! was then arranged into these files without a change to its rulings. Where the rules are
//! silent, three parts follow the game's documentation, and each says so in its place:
//! `Hand::can_still_add` in [`rules`], which was added later, how help names a holding or a card
//! in [`help`], and there too what a made hand is called and what a reason holds. That an
//! example of a next card has one kind of rival, and which example comes first, is issue #124's, and
//! which kinds of hand help shows is issue #133's.
//!
//! When an accepted rule changes, change this reading from the text of the rule and never from
//! `src/`, or the comparison shows nothing. Where the two agree, two readings of one text agree.
//! That is no accepted answer: those are in `docs/rules/worked-answers.md`, and `tests/game/`
//! holds the game to them.
//!
//! Run it by hand after a change to betting, pots, showdowns, blinds or help, with
//! `cargo test --release --test second_reading -- --ignored --nocapture`.

mod chance;
mod evenings;
mod help;
mod rules;
