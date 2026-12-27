//! What the owner can do at a decision, what each action costs, and why one is closed or was
//! refused.

use poker_unfolded::{
    Action, Betting, BettingRound, Call, Choice, Choices, ClosedBy, Cost, Event, Help, Moment,
    Outstanding, Pot, Preview, Refusal, Seat, Sizes, Standing, View, Wager, WholeStackCall,
};
use staged_hand::{Next, YOU};

use super::{all_of, capital, does, doing, pot_name, round_name, situation, stopped, who, whose};

/// A sentence about one action, which opens with the action's name.
pub struct Said {
    pub action: &'static str,
    pub text: String,
}

/// The situation and who still has a decision in this round, and then every action with its cost
/// or the reason it is closed, and who would decide after it. `sizing` is the total that the
/// owner has on show for a bet or a raise, and `then` is the game's preview of an action: what it
/// would cost and where the betting would stand after it.
pub fn choices(
    view: &View,
    help: &Help,
    next: Next,
    sizing: Option<u32>,
    then: &dyn Fn(Action) -> Option<Preview>,
) -> (String, Vec<Said>) {
    let still_to_decide = || view.betting.as_ref().map(|now| betting(view, now));
    let Standing::InTheHand { choices } = &help.standing else {
        let text = [Some(folded(view)), still_to_decide()];
        return (
            text.into_iter().flatten().collect::<Vec<_>>().join(" "),
            Vec::new(),
        );
    };
    match choices {
        Some(choices) => {
            // The list starts with the owner, whose decision it is.
            let text = [Some(situation(view, next)), still_to_decide()];
            let text = text.into_iter().flatten().collect::<Vec<_>>().join(" ");
            (text, each_choice(view, choices, sizing, then))
        }
        None => {
            let text = match next {
                Next::Stopped(why) => stopped(view, why),
                _ => {
                    let waiting = format!(
                        "{} There is nothing for you to decide now.",
                        situation(view, next)
                    );
                    [Some(waiting), still_to_decide()]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join(" ")
                }
            };
            (text, Vec::new())
        }
    }
}

/// Where the betting stands, as things stand: who still has a decision in this round and what
/// each of them could do, or what comes once nobody has.
pub fn betting(view: &View, betting: &Betting) -> String {
    match betting {
        Betting::Decisions(outstanding) => {
            format!(
                "Still to decide in this round, in order: {}.",
                in_order(view, outstanding)
            )
        }
        _ => capital(&ending(view, betting)),
    }
}

/// Where the betting would stand after one of the owner's actions.
fn then(view: &View, betting: &Betting) -> String {
    match betting {
        Betting::Decisions(outstanding) => format!("Then {}.", in_order(view, outstanding)),
        _ => format!("Then {}", ending(view, betting)),
    }
}

/// Each member with a decision to come and what they could do, in the order they decide.
fn in_order(view: &View, outstanding: &[Outstanding]) -> String {
    let each: Vec<String> = outstanding.iter().map(|it| rights(view, it)).collect();
    each.join("; then ")
}

/// What comes once nobody has a decision left.
fn ending(view: &View, betting: &Betting) -> String {
    match betting {
        Betting::Decisions(_) => String::new(),
        Betting::RoundOver { next } => {
            format!(
                "nobody else has a decision in this round, and {} comes.",
                round_name(*next)
            )
        }
        Betting::Over => {
            let rest = if view.round < BettingRound::River {
                "the rest of the board comes, and "
            } else {
                ""
            };
            format!("nobody can bet any more in this hand: {rest}the hands still in are shown.")
        }
        Betting::Uncontested { seat } => format!(
            "everyone else has folded, so {} the chips without a showdown.",
            doing(view, *seat, "take")
        ),
    }
}

/// What one member with a decision to come could do, as things stand: open, raise, or only
/// call or check, with the reason a raise is closed.
fn rights(view: &View, outstanding: &Outstanding) -> String {
    let seat = outstanding.seat;
    let choices = &outstanding.choices;
    let can = format!("{} can", who(view, seat));
    let range = |sizes: &Sizes| {
        if sizes.least.total == sizes.most.total {
            format!("*{}*", sizes.most.total)
        } else {
            format!("*{}* to *{}*", sizes.least.total, sizes.most.total)
        }
    };
    let staying = match (&choices.check, &choices.call) {
        (Choice::Offered(_), _) => "check".to_owned(),
        (_, Choice::Offered(call)) if call.whole_stack.is_some() => {
            format!("call all-in for *{}*", call.cost.to_add)
        }
        (_, Choice::Offered(call)) => format!("call *{}*", call.cost.to_add),
        _ => "fold".to_owned(),
    };
    match (&choices.bet, &choices.raise) {
        (Choice::Offered(sizes), _) => format!("{can} {staying} or bet {}", range(sizes)),
        (_, Choice::Offered(sizes)) => format!("{can} {staying} or raise to {}", range(sizes)),
        (_, Choice::Closed(rule)) => {
            let why = match rule {
                ClosedBy::NotReopened {
                    risen_by,
                    full_increment,
                } => format!(
                    ", as the bet rose by only *{risen_by}* since {} acted, less than a full \
                     raise of *{full_increment}*",
                    who(view, seat)
                ),
                ClosedBy::NoRivalCanRespond => ", as nobody could answer a raise".to_owned(),
                ClosedBy::StackWithinTarget {
                    whole_stack_to,
                    target,
                } => format!(
                    ", as {} only *{whole_stack_to}* in all, not more than the *{target}* to match",
                    doing(view, seat, "have")
                ),
                _ => String::new(),
            };
            format!("{} only {staying} or fold{why}", can)
        }
    }
}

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

fn each_choice(
    view: &View,
    choices: &Choices,
    sizing: Option<u32>,
    after: &dyn Fn(Action) -> Option<Preview>,
) -> Vec<Said> {
    let and_then = |text: String, preview: Option<Preview>| match preview {
        Some(preview) => format!("{text} {}", then(view, &preview.betting)),
        None => text,
    };
    let said = |action, text| Said { action, text };
    let not_open = |rule: &ClosedBy| format!("not open. {}", why_closed(view, YOU, *rule));
    let left_behind = match view.members[&YOU].contribution {
        0 => "You can then win no pot.".to_owned(),
        put_in => format!("The *{put_in}* you put in stays in, and you can win no pot."),
    };
    let sizes = |offer: &Sizes| {
        let Sizes { least, most } = offer;
        let range = if least == most {
            format!("only to *{}*, your whole stack.", most.total)
        } else {
            format!(
                "to any total from *{}*, adding *{}*, up to *{}*, adding *{}*.",
                least.total, least.to_add, most.total, most.to_add
            )
        };
        // What the game says of the total on show, when it is one that the game takes.
        let on_show = sizing.and_then(|total| {
            let action = match choices.bet {
                Choice::Offered(_) => Action::Bet { to: total },
                Choice::Closed(_) => Action::Raise { to: total },
            };
            after(action).map(|preview| (total, preview))
        });
        match on_show {
            Some((total, preview)) => {
                let cost = preview.cost;
                let text = format!(
                    "{range} At *{total}* you {} and keep *{}*.",
                    adds(&cost),
                    cost.left
                );
                and_then(text, Some(preview))
            }
            None => range,
        }
    };
    let fold = format!("keep *{}*. {left_behind}", choices.fold.left);
    let fold = and_then(fold, after(Action::Fold));
    let mut every = vec![said("Fold", fold)];
    let check = match &choices.check {
        Choice::Offered(cost) => and_then(
            format!("free. You add nothing and keep *{}*.", cost.left),
            after(Action::Check),
        ),
        Choice::Closed(rule) => not_open(rule),
    };
    every.push(said("Check", check));
    let bet = match &choices.bet {
        Choice::Offered(offer) => sizes(offer),
        Choice::Closed(rule) => not_open(rule),
    };
    match (&choices.call, &choices.raise) {
        // Before anyone bets, one sentence says why both are closed.
        (Choice::Closed(ClosedBy::NothingToCall { target: 0 }), Choice::Closed(rule)) => {
            every.push(said("Bet", bet));
            every.push(said("Call, Raise", not_open(rule)));
        }
        (call, raise) => {
            let call = match call {
                Choice::Offered(call) => and_then(called(view, call), after(Action::Call)),
                Choice::Closed(rule) => not_open(rule),
            };
            every.push(said("Call", call));
            every.push(said("Bet", bet));
            let raise = match raise {
                Choice::Offered(offer) => sizes(offer),
                Choice::Closed(rule) => not_open(rule),
            };
            every.push(said("Raise", raise));
        }
    }
    every
}

/// "add 10 to your 20".
fn adds(cost: &Cost) -> String {
    match cost.already_in {
        0 => format!("add *{}*", cost.to_add),
        already_in => format!("add *{}* to your *{already_in}*", cost.to_add),
    }
}

fn called(view: &View, call: &Call) -> String {
    let cost = &call.cost;
    let paid = format!("{}, for *{}* in this round.", adds(cost), cost.total);
    match &call.whole_stack {
        Some(all_in) => {
            format!(
                "{paid} That is your whole stack. {}",
                all_in_for(view, all_in)
            )
        }
        None => format!("{paid} You keep *{}*.", cost.left),
    }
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
