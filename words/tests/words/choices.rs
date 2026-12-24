//! What each action costs, what it could win, and why one is closed.

use poker_unfolded::{Action, Evening, Help, Seat, Submission, View};
use poker_words as words;
use staged_hand::Next;

use super::support::{expect, plain, play, table_of, view_of, with_the_button_at};

const DEAL: [&str; 4] = ["A♣ 9♦", "6♥ 5♥", "A♦ 8♣", "7♣ 2♠"];
const BOARD: &str = "A♥ J♠ 6♣ K♦ 6♠";

/// What Help says of one action at A's decision.
fn said(evening: &Evening, action: &str, sizing: Option<u32>) -> String {
    let view = view_of(evening);
    let help = Help::of(&view);
    let then = |action| evening.preview(submission(&view, action)).ok();
    let (_, choices) = words::choices(&view, &help, Next::YourDecision, sizing, &then);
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
    let before_the_flop = [Action::Call, Action::Call, Action::Call, Action::Check];
    play(&mut evening, &before_the_flop);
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
    let before_the_flop = [Action::Call, Action::Call, Action::Call, Action::Check];
    play(&mut evening, &before_the_flop);
    let flop = [
        Action::Bet { to: 20 },
        Action::Raise { to: 30 },
        Action::Call,
        Action::Fold,
        Action::Call,
    ];
    play(&mut evening, &flop);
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
    let before_the_flop = [Action::Call, Action::Call, Action::Call, Action::Check];
    play(&mut evening, &before_the_flop);
    let view = view_of(&evening);
    let none = |_| None;
    let help = Help::of(&view);
    let (situation, _) = words::choices(&view, &help, Next::YourDecision, None, &none);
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
    let before_the_flop = [Action::Call, Action::Call, Action::Call, Action::Check];
    play(&mut evening, &before_the_flop);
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
    expect(&call, &["152", "Bram can still add"]);
    assert!(!call.contains("go back"), "{call}");
}

/// Author-derived: Bram raises to 30 and everyone else folds. A has the big blind and 20 in all.
/// The pot is 20 from each and Calla's nothing and Dorn's small blind of 1, which is 41, and 10
/// of Bram's have nobody to match them.
#[test]
fn an_all_in_call_names_the_chips_that_would_go_back_at_once() {
    let mut evening = with_the_button_at(Seat::C, [20, 32, 100, 200], DEAL, BOARD);
    let raised = [Action::Raise { to: 30 }, Action::Fold, Action::Fold];
    play(&mut evening, &raised);
    let call = said(&evening, "Call", None);
    expect(&call, &["add 18 to your 2", "whole stack", "41"]);
    expect(&call, &["Nobody can add", "10 go back to Bram at once"]);
    expect(&said(&evening, "Raise", None), &["not open", "20", "30"]);
}

/// `house-rules.md`: "If only one funded contestant remains with all other contestants all-in,
/// settle any outstanding call or fold [...] (no further raise or bet)".
#[test]
fn no_raise_is_open_when_every_rival_is_all_in() {
    let mut evening = with_the_button_at(Seat::C, [200, 32, 100, 200], DEAL, BOARD);
    let raised = [Action::Raise { to: 32 }, Action::Fold, Action::Fold];
    play(&mut evening, &raised);
    expect(&said(&evening, "Raise", None), &["not open", "all-in"]);
}

/// Key, "Short cases", "Incomplete opening": "A cannot complete the short opener to 2", and
/// after two calls "A may call 1 or fold, with no raise".
#[test]
fn a_short_opening_bet_of_1_leaves_the_raise_closed_with_its_numbers() {
    let mut evening = table_of([52, 3, 52, 52], DEAL, BOARD);
    let before_the_flop = [Action::Call, Action::Call, Action::Call, Action::Check];
    play(&mut evening, &before_the_flop);
    let one = Action::Bet { to: 1 };
    play(
        &mut evening,
        &[Action::Check, one, Action::Call, Action::Call],
    );
    expect(&said(&evening, "Raise", None), &["not open", "only 1", "2"]);
    expect(&said(&evening, "Call", None), &["add 1", "keep 49"]);
}
