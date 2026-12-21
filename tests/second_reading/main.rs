//! A second reading of the accepted rules, written apart from the game so that the two can
//! disagree. It plays random staged evenings through the game's public interface and compares
//! every decision, cost, pot, award and blind with its own.
//!
//! The reviewer of the first version of the game wrote it from `docs/rules/house-rules.md`. It
//! was then arranged into these files, and gave the same counts on the same evenings. It borrows
//! the game's types for cards, seats and actions, and works out every ruling itself in
//! [`rules`]. One part has another source: `Hand::can_still_add` follows what the game's
//! documentation promises of `WholeStackCall::can_still_add`, because the rules do not name it.
//!
//! When an accepted rule changes, change [`rules`] from the text of the rule and never from
//! `src/`, or the comparison shows nothing.
//!
//! Where the two agree, two readings of one text agree. That is no accepted answer: those are
//! in `docs/rules/worked-answers.md`, and `tests/game/` holds the game to them.
//!
//! Run it by hand after a change to betting, pots, showdowns, blinds or help, with
//! `cargo test --release --test second_reading -- --ignored --nocapture`.

mod chance;
mod evenings;
mod help;
mod rules;
