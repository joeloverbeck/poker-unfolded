//! What stands beside the owner's choices: what a call for the whole stack could win, why an action
//! is closed or was not placed, and what a fold left.

use poker_unfolded::{Action, Choice, Choices, Evening, Refusal, Seat, Submission, View};
use poker_words as words;
use staged_hand::StagedHand;

use super::support::{
    BOARD, DEAL, TO_88, TO_THE_FLOP, expect, plain, play, table_of, view_after_your_fold, view_of,
    with_the_button_at,
};

/// A's own action at A's decision.
fn submission(view: &View, action: Action) -> Submission {
    let decision = view.decision.expect("A decides");
    Submission {
        decision: decision.moment,
        seat: decision.seat,
        action,
    }
}

fn choices(view: &View) -> &Choices {
    view.choices.as_ref().expect("A decides")
}

/// Why the game closes this action to A now.
fn closed<Offer>(evening: &Evening, choice: impl Fn(&Choices) -> &Choice<Offer>) -> String {
    let view = view_of(evening);
    let rule = match choice(choices(&view)) {
        Choice::Closed(rule) => *rule,
        Choice::Offered(_) => panic!("it is open"),
    };
    plain(&words::why_closed(&view, Seat::A, rule))
}

/// What A's call for the whole stack could win.
fn all_in(evening: &Evening) -> String {
    let view = view_of(evening);
    let Choice::Offered(call) = &choices(&view).call else {
        panic!("no call is open");
    };
    let whole_stack = call.whole_stack.as_ref().expect("it takes the whole stack");
    plain(&words::all_in_for(&view, whole_stack))
}

/// Key, "Turn order and amounts": at 88 "A cannot raise": Bram's 30 are 10 more than A's 20, and
/// the full increment is 20.
#[test]
fn a_raise_that_is_not_reopened_is_closed_with_its_numbers() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &TO_88);
    let raise = closed(&evening, |it| &it.raise);
    expect(&raise, &["rose by only 10 since you acted"]);
    expect(&raise, &["A full raise adds at least 20"]);
}

/// `house-rules.md`: "If calling costs the entire remaining stack, identify the resulting pots
/// the caller can win." Author-derived: Calla raises to 60 and Dorn calls. A's 50 make the main
/// pot 50 from each of three and Bram's 2, which is 152, and Bram can still add to it.
#[test]
fn an_all_in_call_names_the_pot_and_who_can_still_add_to_it() {
    let mut evening = table_of([50, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &[Action::Raise { to: 60 }, Action::Call]);
    let call = all_in(&evening);
    expect(&call, &["You could win a pot of 152", "Bram can still add"]);
    assert!(!call.contains("go back"), "{call}");
}

/// Author-derived: Bram raises to 30 and everyone else folds. A has the big blind and 20 in all.
/// The pot is 20 from each and Calla's nothing and Dorn's small blind of 1, which is 41, and 10
/// of Bram's have nobody to match them. `house-rules.md`, "Betting decisions": a raise "increases
/// the price", and A's 20 do not reach the 30.
#[test]
fn an_all_in_call_names_the_chips_that_would_go_back_at_once() {
    let mut evening = with_the_button_at(Seat::C, [20, 32, 100, 200], DEAL, BOARD);
    let raised = [Action::Raise { to: 30 }, Action::Fold, Action::Fold];
    play(&mut evening, &raised);
    let call = all_in(&evening);
    expect(&call, &["You could win a pot of 41"]);
    expect(&call, &["Nobody can add", "10 go back to Bram at once"]);
    expect(
        &closed(&evening, |it| &it.raise),
        &["Your chips in all make 20, not more than 30"],
    );
}

/// `house-rules.md`: "If only one funded contestant remains with all other contestants all-in,
/// settle any outstanding call or fold [...] (no further raise or bet)".
#[test]
fn no_raise_is_open_when_every_rival_is_all_in() {
    let mut evening = with_the_button_at(Seat::C, [200, 32, 100, 200], DEAL, BOARD);
    let raised = [Action::Raise { to: 32 }, Action::Fold, Action::Fold];
    play(&mut evening, &raised);
    let raise = closed(&evening, |it| &it.raise);
    expect(&raise, &["Every rival still in the hand is all-in"]);
}

/// Key, "Short cases", "Incomplete opening": "A cannot complete the short opener to 2", and
/// after two calls "A may call 1 or fold, with no raise".
#[test]
fn a_short_opening_bet_of_1_leaves_the_raise_closed_with_its_numbers() {
    let mut evening = table_of([52, 3, 52, 52], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    let one = Action::Bet { to: 1 };
    play(
        &mut evening,
        &[Action::Check, one, Action::Call, Action::Call],
    );
    let raise = closed(&evening, |it| &it.raise);
    expect(&raise, &["rose by only 1 since", "at least 2."]);
}

/// `house-rules.md`: a bet "opens a round with a positive wager" and a raise "increases the
/// price", and "The target before the first preflop action is 2". Key, "Turn order and amounts":
/// at 88 "A faces a total of 30", which Bram's raise made.
#[test]
fn once_there_is_a_price_the_bet_is_closed_with_what_set_it() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &[Action::Call, Action::Call]);
    expect(
        &closed(&evening, |it| &it.bet),
        &["big blind already asks for 2", "more is a raise"],
    );
    play(&mut evening, &[Action::Call, Action::Check]);
    play(&mut evening, &TO_88);
    expect(
        &closed(&evening, |it| &it.bet),
        &["already a bet of 30", "more is a raise"],
    );
}

/// `house-rules.md`, "Check": "A big blind whose wager still matches the preflop price has this
/// option". Author-derived: its price is the 2 that is in already.
#[test]
fn the_big_blind_that_nobody_raised_has_nothing_to_call() {
    let mut evening = with_the_button_at(Seat::C, [200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Call; 3]);
    expect(
        &closed(&evening, |it| &it.call),
        &["You have matched the 2"],
    );
}

/// Key, "If A folds instead": A "retains 178, and gives up all pot eligibility", with 22
/// under "Committed in hand". "A has folded, has no wagering choices or eligibility".
#[test]
fn after_your_fold_you_are_told_what_it_left_you() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &TO_88);
    play(&mut evening, &[Action::Fold]);
    let said = plain(&words::folded(&view_after_your_fold(&evening)));
    expect(&said, &["You have folded", "You keep 178"]);
    expect(&said, &["the 22 you put in stays in the pot"]);
    expect(&said, &["no more choices in this hand", "can win no pot"]);
}

/// What the owner is told of an action that the game refused.
fn not_placed(view: &View, submission: Submission, refusal: Refusal) -> String {
    let Submission {
        decision, action, ..
    } = submission;
    plain(&words::not_placed(view, decision, action, refusal))
}

/// What the owner is told of a second press on an action that the game has just taken.
fn pressed_twice(evening: &mut Evening, action: Action) -> String {
    let submission = submission(&view_of(evening), action);
    evening.submit(submission).expect("a legal action");
    let refusal = evening.submit(submission).expect_err("it is answered");
    not_placed(&view_of(evening), submission, refusal)
}

/// Key, "Turn order and amounts": "after a valid call, repeating it cannot subtract 10 again".
/// Before the flop A may "raise to 4–200", and that leaves enough for a bet of 20 on it.
/// `house-rules.md`, "House action boundary", refuses every "duplicate" alike.
#[test]
fn a_second_press_on_a_raise_or_a_bet_is_said_to_count_once() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &[Action::Call, Action::Call]);
    let raise = pressed_twice(&mut evening, Action::Raise { to: 4 });
    expect(&raise, &["Already placed", "Your raise to 4 counts once"]);
    play(&mut evening, &[Action::Call; 3]);
    let bet = pressed_twice(&mut evening, Action::Bet { to: 20 });
    expect(&bet, &["Already placed", "Your bet of 20 counts once"]);
}

/// Author-derived from `house-rules.md`, "House action boundary": "Only a legal commitment at the
/// current decision changes chips". Before the blinds are posted nobody has one.
#[test]
fn an_action_before_the_blinds_is_said_to_change_nothing() {
    let mut hand = StagedHand::start();
    let early = Submission {
        decision: hand.view().moment,
        seat: Seat::A,
        action: Action::Call,
    };
    let refusal = hand.submit(early.decision, early.action);
    let said = not_placed(hand.view(), early, refusal.expect_err("no blind yet"));
    expect(&said, &["Not placed", "Nobody has a decision now"]);
    expect(&said, &["Nothing changed"]);
}

/// Author-derived from the same place: no decision is left once the pot is awarded.
#[test]
fn an_action_after_the_hand_is_said_to_change_nothing() {
    let mut evening = table_of([200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Fold, Action::Fold]);
    let fold = submission(&view_of(&evening), Action::Fold);
    evening.submit(fold).expect("a legal action");
    let call = Submission {
        action: Action::Call,
        ..fold
    };
    let refusal = evening.submit(call).expect_err("the hand is over");
    let said = not_placed(&view_of(&evening), call, refusal);
    expect(&said, &["Not placed", "The hand is not waiting for that"]);
    expect(&said, &["Nothing changed"]);
}
