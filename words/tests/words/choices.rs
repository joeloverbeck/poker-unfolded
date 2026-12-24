//! What each action costs, what it could win, and why one is closed or was not placed.

use poker_unfolded::{Action, Evening, Help, Refusal, Seat, Submission, View};
use poker_words as words;
use staged_hand::{Next, StagedHand};

use super::support::{
    BOARD, DEAL, TO_88, TO_THE_FLOP, expect, plain, play, table_of, view_after_your_fold, view_of,
    with_the_button_at,
};

/// What Help says at A's decision: where the betting stands, and then each action.
fn at_your_decision(evening: &Evening, sizing: Option<u32>) -> (String, Vec<words::Said>) {
    let view = view_of(evening);
    let then = |action| evening.preview(submission(&view, action)).ok();
    words::choices(&view, &Help::of(&view), Next::YourDecision, sizing, &then)
}

/// What Help says of one action at A's decision.
fn said(evening: &Evening, action: &str, sizing: Option<u32>) -> String {
    let (_, choices) = at_your_decision(evening, sizing);
    let mut found = choices.iter().filter(|it| it.action.contains(action));
    let choice = found.next().expect("every action is named");
    plain(&choice.text)
}

/// A's own action at A's decision.
fn submission(view: &View, action: Action) -> Submission {
    let decision = view.decision.expect("A decides");
    Submission {
        decision: decision.moment,
        seat: decision.seat,
        action,
    }
}

/// What Help says, when it is not A's decision, of where the betting stands.
fn waiting(evening: &Evening) -> String {
    let view = view_of(evening);
    let none = |_| None;
    let (text, choices) = words::choices(&view, &Help::of(&view), Next::Continue, None, &none);
    assert!(choices.is_empty());
    plain(&text)
}

/// Key, "Turn order and amounts": after A bets 20 on the flop and Bram goes all-in for 30, "C
/// may fold, call 30 (68 left), or raise to 50–98". Dorn "can fold, call 30 or raise to 50–198".
/// Then "A may call 10 more, leaving 168, or fold", and "A cannot raise".
#[test]
fn while_others_decide_help_names_each_decision_still_to_come() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(
        &mut evening,
        &[Action::Bet { to: 20 }, Action::Raise { to: 30 }],
    );
    expect(
        &waiting(&evening),
        &[
            "Still to decide in this round, in order: Calla can call 30 or raise to 50 to 98; \
             then Dorn can call 30 or raise to 50 to 198; then you can only call 10 or fold, as \
             the bet rose by only 10 since you acted, less than a full raise of 20.",
            "There is nothing for you to decide now",
        ],
    );
    play(&mut evening, &[Action::Call, Action::Fold]);
    let call = said(&evening, "Call", None);
    expect(
        &call,
        &["Then nobody else has a decision in this round, and the turn comes."],
    );
    // Key, "If A folds instead": "no further betting decision is needed".
    expect(
        &said(&evening, "Fold", None),
        &["Then nobody can bet any more in this hand: the rest of the board comes"],
    );
}

/// Key, "Turn order and amounts": on the turn "C has only 68 and may call all-in for 68 or fold,
/// with no raise available" against 80. Against 20 the full increment is 20 (author-derived,
/// "Bet": the first bet sets it), so she could raise to 40 up to her 68.
#[test]
fn each_size_of_a_bet_names_what_calla_could_do_after_it() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &TO_88);
    play(&mut evening, &[Action::Call]);
    expect(
        &said(&evening, "Bet", Some(20)),
        &["Then Calla can call 20 or raise to 40 to 68."],
    );
    let eighty = said(&evening, "Bet", Some(80));
    expect(
        &eighty,
        &["Then Calla can only call all-in for 68 or fold, as Calla has only 68"],
    );
    assert!(!eighty.contains("raise"), "{eighty}");
    expect(
        &said(&evening, "Check", None),
        &["Then Calla can check or bet 2 to 68."],
    );
}

/// Key, "Turn order and amounts": "On the flop A acts first and can check, fold or bet 2–198",
/// and Bram's 30 are all he has. Spec #36, story 14: "everyone who still has a decision this round
/// in order, starting with the current member".
#[test]
fn at_your_own_decision_help_names_everyone_still_to_decide_starting_with_you() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    let (situation, _) = at_your_decision(&evening, None);
    expect(
        &plain(&situation),
        &[
            "Still to decide in this round, in order: you can check or bet 2 to 198; then Bram \
             can check or bet 2 to 30; then Calla",
            "then Dorn",
        ],
    );
}

/// Everyone but one folds: the betting ends with nobody to answer.
#[test]
fn a_fold_that_leaves_one_member_says_who_takes_the_chips() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &[Action::Fold, Action::Fold]);
    expect(
        &said(&evening, "Fold", None),
        &["Then everyone else has folded, so Bram takes the chips without a showdown."],
    );
}

/// `house-rules.md`, "Raise": "with a target of 30 and 10 already committed, raising by 20 means
/// raising to 50 and adding 40 chips."
#[test]
fn a_raise_names_what_is_in_what_it_adds_and_what_is_left() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    let flop = [
        Action::Check,
        Action::Check,
        Action::Bet { to: 10 },
        Action::Fold,
        Action::Call,
        Action::Raise { to: 30 },
        Action::Call,
    ];
    play(&mut evening, &flop);
    expect(
        &said(&evening, "Raise", Some(50)),
        &[
            "from 50, adding 40",
            "At 50",
            "add 40 to your 10",
            "keep 148",
        ],
    );
    let call = said(&evening, "Call", None);
    expect(&call, &["add 20 to your 10", "for 30", "keep 168"]);
    // Author-derived: 2 before the flop and 10 on it.
    expect(&said(&evening, "Fold", None), &["keep 188", "12", "no pot"]);
}

/// `house-rules.md`: "If calling costs the entire remaining stack, identify the resulting pots
/// the caller can win." Author-derived: Calla raises to 60 and Dorn calls. A's 50 make the main
/// pot 50 from each of three and Bram's 2, which is 152, and Bram can still add to it.
#[test]
fn an_all_in_call_names_the_pot_and_who_can_still_add_to_it() {
    let mut evening = table_of([50, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &[Action::Raise { to: 60 }, Action::Call]);
    let call = said(&evening, "Call", None);
    expect(&call, &["add 49 to your 1", "for 50", "whole stack"]);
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
    let call = said(&evening, "Call", None);
    expect(&call, &["add 18 to your 2", "whole stack", "a pot of 41"]);
    expect(&call, &["Nobody can add", "10 go back to Bram at once"]);
    expect(
        &said(&evening, "Raise", None),
        &["not open", "Your chips in all make 20, not more than 30"],
    );
}

/// `house-rules.md`: "If only one funded contestant remains with all other contestants all-in,
/// settle any outstanding call or fold [...] (no further raise or bet)". Author-derived: A has 2
/// of the 32 in.
#[test]
fn no_raise_is_open_when_every_rival_is_all_in() {
    let mut evening = with_the_button_at(Seat::C, [200, 32, 100, 200], DEAL, BOARD);
    let raised = [Action::Raise { to: 32 }, Action::Fold, Action::Fold];
    play(&mut evening, &raised);
    expect(&said(&evening, "Raise", None), &["not open", "all-in"]);
    let (situation, _) = at_your_decision(&evening, None);
    expect(
        &plain(&situation),
        &["you can only call 30 or fold, as nobody could answer a raise"],
    );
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
    expect(&said(&evening, "Raise", None), &["not open", "only 1", "2"]);
    expect(&said(&evening, "Call", None), &["add 1", "keep 49"]);
}

/// Key, "Turn order and amounts": "After A bets 20, B has 30 and can fold, call 20 (10 left), or
/// raise all-in to 30." Here A sits in Bram's place with his 32 chips, and Dorn bets the 20.
/// Author-derived from `house-rules.md`, "Betting decisions": "A raise **to** a total sets the
/// resulting round target." With 3 chips, of which the small blind of 1 is in, the only raise is
/// to 3 and adds 2.
#[test]
fn a_raise_that_only_the_whole_stack_makes_names_that_one_total() {
    let mut evening = with_the_button_at(Seat::C, [32, 100, 200, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Bet { to: 20 }]);
    let raise = said(&evening, "Raise", None);
    expect(&raise, &["only to 30, your whole stack"]);
    expect(&said(&evening, "Call", None), &["add 20", "keep 10"]);

    let mut evening = table_of([3, 200, 200, 200], DEAL, BOARD);
    play(&mut evening, &[Action::Call, Action::Call]);
    let raise = said(&evening, "Raise", Some(3));
    expect(&raise, &["only to 3, your whole stack", "add 2 to your 1"]);
}

/// `house-rules.md`: a bet "opens a round with a positive wager" and a raise "increases the
/// price", and "The target before the first preflop action is 2". Key, "Turn order and amounts":
/// at 88 "A faces a total of 30", which Bram's raise made.
#[test]
fn once_there_is_a_price_the_bet_is_closed_with_what_set_it() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &[Action::Call, Action::Call]);
    expect(
        &said(&evening, "Bet", None),
        &[
            "not open",
            "big blind already asks for 2",
            "more is a raise",
        ],
    );
    play(&mut evening, &[Action::Call, Action::Check]);
    play(&mut evening, &TO_88);
    expect(
        &said(&evening, "Bet", None),
        &["not open", "already a bet of 30", "more is a raise"],
    );
}

/// `house-rules.md`, "Check": "A big blind whose wager still matches the preflop price has this
/// option". Author-derived: its price is the 2 that is in already.
#[test]
fn the_big_blind_that_nobody_raised_has_nothing_to_call() {
    let mut evening = with_the_button_at(Seat::C, [200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Call; 3]);
    expect(
        &said(&evening, "Call", None),
        &["not open", "You have matched the 2"],
    );
}

/// `house-rules.md`: a fold "gives up eligibility for every pot". Author-derived: with the button
/// at Bram, A decides first and has put nothing in.
#[test]
fn a_fold_before_you_have_put_anything_in_leaves_your_whole_stack() {
    let evening = with_the_button_at(Seat::B, [200; 4], DEAL, BOARD);
    let fold = said(&evening, "Fold", None);
    expect(&fold, &["keep 200", "You can then win no pot"]);
    assert!(!fold.contains("you put in"), "{fold}");
}

/// Key, "If A folds instead": A "retains 178, and gives up all pot eligibility", with 22
/// under "Committed in hand". "A has folded, has no wagering choices or eligibility".
#[test]
fn after_your_fold_help_says_what_it_left_you() {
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

/// Key, "Turn order and amounts": "after a valid call, repeating it cannot subtract 10 again",
/// and `house-rules.md`, "House action boundary", refuses every "duplicate" alike. Before the
/// flop A may "raise to 4–200", and that leaves enough for a bet of 20 on it.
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
