//! A second reading of the accepted rules, written apart from the game so that the two can
//! disagree. It plays random staged evenings through the game's public interface and works out
//! for itself:
//!
//! - who has the button and the blinds, who acts, what each action costs and which sizes are open;
//! - the pots, their awards, what goes back, who can still play for chips that nobody has matched, and which
//!   cards are shown;
//! - how the shown hands rank and what decides between each and the next, who folded in which betting round, and
//!   what everybody gained or lost over the hand;
//! - what members buy or take away between hands, and when the evening ends;
//! - which holdings beat a made hand and what they beat it with, which kinds of hand help shows of
//!   them, also after a fold, what every row of the order of hands and every pair would be in a rival's
//!   hand, and which private cards play;
//! - which next cards improve a made hand, which rivals each would let win who do not beat it now, and
//!   so whether help lists every such danger, names its cards as widely as it is true, and shows the one
//!   that hurts most, the one that helps most and what that one could do for a rival.
//!
//! It leaves everything else to `tests/game/`. That includes the pots offered for a whole-stack
//! call while somebody still has to act, the reasons for closed actions, refused submissions,
//! what a view conceals, live deals, and a staged previous big blind. Of each card that
//! improves a made hand it compares the category alone.
//!
//! The reviewer of the first version of the game wrote it from `docs/rules/house-rules.md`. It
//! was then arranged into these files without a change to its rulings. `Hand::can_still_play` in
//! [`rules`] was added later, from the text of the same rules. Where the rules are
//! silent, four parts follow the game's documentation, and each says so in its place:
//! `Hand::can_still_add` in [`rules`], which was added later, how help names a holding or a card
//! in [`help`], there too what a made hand is called and what a reason holds, and in [`evenings`] the
//! order of those who folded. Which
//! next cards and which kinds of hand help shows is said in issues #133, #134 and #216.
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
