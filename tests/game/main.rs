//! The game, tested only through its public interface: start a hand, read a member's view,
//! check and submit actions, and read the settlement.
//!
//! An expected value cites a section of the answer key, `docs/rules/worked-answers.md`, or is
//! labelled "author-derived" with the rule of `docs/rules/house-rules.md` it follows from. These
//! tests are the exceptions:
//!
//! - Two agreement checks in [`help_possibilities`] compare what help lists with the game's own
//!   showdowns and best fives. They show that two parts of the game agree, and not that either
//!   is right.
//! - [`random_play`] checks invariants: what the rules keep true whatever happens. So do the
//!   tests that play a hand twice, such as with other concealed cards, and compare the two.
//! - Only the shared generator can say how it shuffles a deck, so [`live_evenings`] asks the
//!   pinned package itself.

mod across_hands;
mod button_and_blinds;
mod buy_ins_and_departures;
mod cards;
mod decisions_to_come;
mod detector;
mod evenings;
mod help;
mod help_between_hands;
mod help_costs_and_awards;
mod help_from_a_view;
mod help_next_card;
mod help_outcome;
mod help_possibilities;
mod help_rows;
mod help_text;
mod help_threats;
mod key_hands;
mod live_deal;
mod live_evenings;
mod live_views;
mod order_of_hands;
mod own_view;
mod random_evenings;
mod random_play;
mod short_cases;
mod staged_after_a_hand;
mod staged_hand;
mod support;
mod unmatched_chips;
