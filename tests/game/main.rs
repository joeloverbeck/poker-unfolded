//! The game, tested only through its public interface: start a hand, read a member's view,
//! check and submit actions, and read the settlement.
//!
//! Every expected value cites a section of the answer key, `docs/rules/worked-answers.md`,
//! or is labelled "author-derived" with the rule of `docs/rules/house-rules.md` it follows
//! from. None is taken from the game. Only the shared generator can say how it shuffles a deck, so
//! [`live_evenings`] asks the pinned package itself.

mod across_hands;
mod button_and_blinds;
mod buy_ins_and_departures;
mod detector;
mod evenings;
mod help;
mod help_between_hands;
mod help_costs_and_awards;
mod help_from_a_view;
mod help_possibilities;
mod help_text;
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
