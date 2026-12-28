//! What stands beside the owner's choices: what a fold left them, what a call for the whole stack
//! could win, and why an action is closed or was refused.

use poker_unfolded::{
    Action, ClosedBy, Event, Moment, Pot, Refusal, Seat, View, Wager, WholeStackCall,
};
use staged_hand::YOU;

use super::{all_of, capital, does, doing, pot_name, who, whose};

/// What a fold has cost and what it leaves.
pub fn folded(view: &View) -> String {
    let you = &view.members[&view.seat];
    let left_behind = match you.contribution {
        0 => String::new(),
        put_in => format!(", and the *{put_in}* you put in stays in the pot"),
    };
    format!(
        "You have folded. You keep *{}*{left_behind}. You have no more choices in this hand and \
         can win no pot.",
        you.stack
    )
}

/// What a call for the whole stack could win, who can still add to it, and what goes back at
/// once.
pub fn all_in_for(view: &View, call: &WholeStackCall) -> String {
    let every = || call.can_win.iter().map(|pot| pot.name);
    let pot = |pot: &Pot| match call.can_win.len() {
        // The callers above this stake can have another pot, which this member cannot win.
        1 => format!("a pot of *{}*", pot.amount),
        _ => format!("{} of *{}*", pot_name(pot.name, every()), pot.amount),
    };
    let pots: Vec<String> = call.can_win.iter().map(pot).collect();
    let mut text = format!("You could win {}.", all_of(&pots));
    let adding = call.can_still_add.iter();
    let adding: Vec<String> = adding.map(|seat| who(view, *seat)).collect();
    text += &if adding.is_empty() {
        " Nobody can add to that.".to_owned()
    } else {
        format!(" {} can still add to that.", all_of(&adding))
    };
    if let Some(back) = call.returned {
        text += &format!(
            " *{}* go back to {} at once, unmatched.",
            back.amount,
            who(view, back.seat)
        );
    }
    text
}

/// The rule that closes an action to the member at `seat`, with its numbers.
pub fn why_closed(view: &View, seat: Seat, rule: ClosedBy) -> String {
    match rule {
        ClosedBy::TargetToMatch { target, already_in } => {
            let has = doing(view, seat, "have");
            format!("There are *{target}* to match, and {has} *{already_in}* in.")
        }
        ClosedBy::RoundAlreadyOpen { target } => match view.target_set_by {
            Some(setter) if setter.by == Wager::BigBlind => {
                format!("The big blind already asks for *{target}*, so more is a raise.")
            }
            _ => format!("There is already a bet of *{target}*, so more is a raise."),
        },
        ClosedBy::NothingToCall { target: 0 } | ClosedBy::NothingToRaise => {
            "Nobody has bet in this round.".to_owned()
        }
        ClosedBy::NothingToCall { target } => {
            format!("{} matched the *{target}*.", does(view, seat, "have"))
        }
        ClosedBy::StackWithinTarget {
            whole_stack_to,
            target,
        } => {
            let whose = capital(&whose(view, seat));
            format!("{whose} chips in all make *{whole_stack_to}*, not more than *{target}*.")
        }
        ClosedBy::NoRivalCanRespond => {
            "Every rival still in the hand is all-in, so nobody could answer.".to_owned()
        }
        ClosedBy::NotReopened {
            risen_by,
            full_increment,
        } => format!(
            "The bet rose by only *{risen_by}* since {} acted. A full raise adds at least \
             *{full_increment}*.",
            who(view, seat)
        ),
    }
}

/// Why the game does not take an action from the member at `seat`.
pub fn judged(view: &View, seat: Seat, refusal: Refusal) -> String {
    match refusal {
        Refusal::NotThePendingDecision => "Nobody has a decision now.".to_owned(),
        Refusal::NotThisMembersDecision { deciding } => {
            format!("{} now.", does(view, deciding, "decide"))
        }
        Refusal::ClosedAction(rule) => why_closed(view, seat, rule),
        Refusal::BelowTheLeast { least } => format!("The least here is *{least}*."),
        Refusal::AboveTheStack { most } if seat == view.seat => {
            format!("All your chips make *{most}*.")
        }
        Refusal::AboveTheStack { most } => format!("The most here is *{most}*."),
        Refusal::BetweenHands
        | Refusal::ClosedBetweenHands(_)
        | Refusal::HandBeingPlayed
        | Refusal::NotTheLastHand { .. }
        | Refusal::NotAtTheTable
        | Refusal::EveningOver => "The hand is not waiting for that.".to_owned(),
    }
}

/// What the owner is told when the amount field holds no number.
pub const NO_AMOUNT: &str = "Not placed. Type a whole number of chips. Nothing changed.";

/// What the owner is told when the system gives no random number to shuffle with.
pub const NOT_SHUFFLED: &str =
    "Not dealt. This computer gave no random number to shuffle with. Try again.";

/// What the owner is told when the game does not take `action` for the decision at `decision`,
/// in one line. The table on show is as it was.
pub fn not_placed(view: &View, decision: Moment, action: Action, refusal: Refusal) -> String {
    match (refusal, answered(view, decision)) {
        // A second press on what was placed a moment ago.
        (Refusal::NotThePendingDecision, Some(placed)) => {
            format!("Already placed. {placed} counts once.")
        }
        // Why it is closed stands under the buttons.
        (Refusal::ClosedAction(_), _) => {
            let what = match action {
                Action::Check => "check",
                Action::Bet { .. } => "bet",
                Action::Call => "call",
                Action::Raise { .. } => "raise",
                Action::Fold => "fold",
            };
            format!("Not placed. A {what} is not open here. Nothing changed.")
        }
        _ => {
            let why = judged(view, YOU, refusal);
            format!("Not placed. {why} Nothing changed.")
        }
    }
}

/// The owner's action at a decision they have made already.
fn answered(view: &View, decision: Moment) -> Option<String> {
    match view.history.get(decision.position)? {
        Event::Acted {
            seat: YOU,
            action,
            cost,
        } => Some(match action {
            Action::Check => "Your check".to_owned(),
            Action::Call => format!("Your call of *{}*", cost.to_add),
            Action::Bet { to } => format!("Your bet of *{to}*"),
            Action::Raise { to } => format!("Your raise to *{to}*"),
            Action::Fold => "Your fold".to_owned(),
        }),
        _ => None,
    }
}
