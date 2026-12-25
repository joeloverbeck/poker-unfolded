//! What has happened, what the hand waits for, and what is in the middle.

use poker_unfolded::{
    Action, AwardReason, AwardedPot, Betting, BettingRound, Blind, Chips, Choice, Cost, Event,
    PotName, Seat, View, Wager,
};
use staged_hand::{Next, Stopped, Why, YOU};

use super::{
    all_of, capital, does, judged, listed, name, pot_name, round_name, who, whose, with_article,
};

/// One entry of the public history.
pub fn happened(view: &View, event: &Event) -> String {
    match event {
        Event::BlindPosted {
            seat,
            blind: Blind::Small,
            amount,
        } => format!("{} the small blind, *{amount}*.", does(view, *seat, "post")),
        Event::BlindPosted {
            seat,
            blind: Blind::Big,
            amount,
        } => {
            // The cards are dealt with the second blind. The game says so in the views alone.
            let dealt = match view.small_blind {
                Some(first) => format!(
                    " Then two cards each, face down, one at a time clockwise from {}.",
                    who(view, first)
                ),
                None => String::new(),
            };
            let posts = does(view, *seat, "post");
            format!("{posts} the big blind, *{amount}*.{dealt}")
        }
        Event::Acted { seat, action, cost } => acted(view, *seat, *action, *cost),
        Event::BoardDealt { round, cards } => {
            format!(
                "One card is burned unseen. {}: {}.",
                capital(round_name(*round)),
                listed(cards)
            )
        }
        Event::Returned(back) => {
            let (goes, them) = match back.amount {
                1 => ("goes", "it"),
                _ => ("go", "them"),
            };
            format!(
                "*{}* {goes} back to {}, because nobody matched {them}.",
                back.amount,
                who(view, back.seat)
            )
        }
        Event::Showdown { private_cards } => {
            let shown = private_cards.iter();
            let shown: Vec<String> = shown
                .map(|(seat, cards)| format!("{} {}", does(view, *seat, "show"), listed(cards)))
                .collect();
            format!("{}.", shown.join(". "))
        }
        Event::PotAwarded(awarded) => won(view, awarded),
        Event::ToppedUp { seat, amount } | Event::Rebought { seat, amount } => {
            format!("{} *{amount}*.", does(view, *seat, "buy"))
        }
        Event::Left { taken_away } => {
            let left = taken_away.keys();
            let left: Vec<String> = left.map(|seat| does(view, *seat, "leave")).collect();
            format!("{}.", capital(&all_of(&left)))
        }
    }
}

fn acted(view: &View, seat: Seat, action: Action, cost: Cost) -> String {
    let did = match action {
        Action::Check => does(view, seat, "check"),
        Action::Call => format!("{} *{}*", does(view, seat, "call"), cost.to_add),
        Action::Bet { to } => format!("{} *{to}*", does(view, seat, "bet")),
        Action::Raise { to } => {
            let raises = does(view, seat, "raise");
            format!("{raises} to *{to}*, adding *{}*", cost.to_add)
        }
        Action::Fold => does(view, seat, "fold"),
    };
    let all_in = if cost.left == 0 && cost.to_add > 0 {
        ", all-in"
    } else {
        ""
    };
    format!("{did}{all_in}.")
}

/// Which pot went to whom, and the one thing that decided it.
fn won(view: &View, awarded: &AwardedPot) -> String {
    let before = view.history.iter().filter_map(|event| match event {
        Event::PotAwarded(awarded) => Some(awarded.pot.name),
        _ => None,
    });
    let every = before.chain(view.pots.iter().map(|pot| pot.name));
    let pot = capital(&pot_name(awarded.pot.name, every));
    let pot = format!("{pot}, *{}*,", awarded.pot.amount);
    match &awarded.awards[..] {
        [only] => {
            let to = who(view, only.seat);
            match &only.reason {
                AwardReason::EveryoneElseFolded => {
                    format!("{pot} goes to {to}, because everyone else folded. No cards are shown.")
                }
                AwardReason::NoOtherEligible => {
                    format!("{pot} goes to {to}, because nobody else can win it.")
                }
                AwardReason::StrongestBestFive { best_five, .. } => {
                    let hand = with_article(&best_five.name());
                    format!("{pot} goes to {to}, with {hand}.")
                }
            }
        }
        shared => {
            let shares = shared.iter();
            let shares: Vec<String> = shares
                .map(|award| format!("*{}* to {}", award.amount, who(view, award.seat)))
                .collect();
            format!("{pot} is split between equal hands: {}.", all_of(&shares))
        }
    }
}

/// Whose decision it is and what it answers, or what the hand waits for instead.
pub fn situation(view: &View, next: Next) -> String {
    let Some(decision) = view.decision else {
        return between(view, next).to_owned();
    };
    let seat = decision.seat;
    if seat != YOU {
        let decides = does(view, seat, "decide");
        let first = !view
            .history
            .iter()
            .any(|event| matches!(event, Event::Acted { .. }));
        // The game says whether the deciding member may check, against a target someone set.
        let may_check = match &view.betting {
            Some(Betting::Decisions(outstanding)) => outstanding.first().is_some_and(|it| {
                it.seat == seat && matches!(it.choices.check, Choice::Offered(_))
            }),
            _ => false,
        };
        let nothing_to_add = may_check && view.target_set_by.is_some();
        return if first {
            format!("{decides} first, being next after the big blind.")
        } else if nothing_to_add {
            format!("{decides}, with nothing to add.")
        } else {
            format!("{decides}. {}", to_match(view, seat))
        };
    }
    to_match(view, seat)
}

/// A member who has stopped answering, at their decision or between hands.
pub fn dozed_off(view: &View, seat: Seat) -> String {
    let name = who(view, seat);
    format!(
        "{} has dozed off. The answer stays with {name}.",
        capital(&name)
    )
}

/// What follows from that.
pub fn play_waits(view: &View, seat: Seat) -> String {
    format!(
        "Play waits for {}, and nobody answers for them.",
        who(view, seat)
    )
}

/// A member without a chip, who is asked whether they stay.
pub fn may_buy_in(view: &View, seat: Seat) -> String {
    format!(
        "{} no chips left, and is thinking about buying in again.",
        does(view, seat, "have")
    )
}

/// What the hand waits for when it waits for nobody's decision.
fn between(view: &View, next: Next) -> &'static str {
    let over = matches!(view.betting, Some(Betting::Over));
    match view.history.last() {
        _ if next == Next::HandOver => "The hand is over.",
        None => "The two blinds come first.",
        _ if view.big_blind.is_none() => "The big blind comes next.",
        Some(Event::PotAwarded(_)) => "The next pot is awarded next.",
        Some(Event::Showdown { .. }) if view.pots.len() > 1 => {
            "The pots are awarded next, the side pot first."
        }
        Some(Event::Showdown { .. }) => "The pot is awarded next.",
        _ if matches!(view.betting, Some(Betting::Uncontested { .. })) => {
            "Everyone else has folded, so the hand ends here."
        }
        _ if view.unmatched.is_some() && over => {
            "Nobody has a wager left. The unmatched chips go back."
        }
        _ if view.round == BettingRound::River => {
            "The board is complete. The cards are shown next."
        }
        _ if over => "Nobody has a wager left. The rest of the board comes.",
        _ => "Betting in this round is over. The next cards come.",
    }
}

/// Whether the game says that nobody can bet any more in this hand: nobody could answer a bet,
/// or everyone else has folded.
pub fn betting_is_over(view: &View) -> bool {
    matches!(
        view.betting,
        Some(Betting::Over | Betting::Uncontested { .. })
    )
}

/// The action that set the target, and what the member at `seat` has in against it.
fn to_match(view: &View, seat: Seat) -> String {
    let has = does(view, seat, "have");
    let own = view.members[&seat].commitment;
    let Some(setter) = view.target_set_by else {
        return "Nobody has bet in this round.".to_owned();
    };
    let target = view.target;
    let set = match (setter.by, setter.all_in) {
        (Wager::BigBlind, _) => format!(
            "{} big blind asks for *{target}*.",
            whose(view, setter.seat)
        ),
        (_, true) => format!("{} all-in to *{target}*.", does(view, setter.seat, "be")),
        (Wager::Bet, false) => format!("{} *{target}*.", does(view, setter.seat, "bet")),
        (Wager::Raise, false) => format!("{} to *{target}*.", does(view, setter.seat, "raise")),
    };
    format!("{} {has} *{own}* in.", capital(&set))
}

/// Why play cannot go on, and what has not happened because of it.
pub fn stopped(view: &View, stopped: Stopped) -> String {
    let name = who(view, stopped.seat);
    let why = match stopped.why {
        Why::NoResponse => format!("No response is prepared for {name} at this decision."),
        Why::Refused(action, refusal) => format!(
            "The response prepared for {name}, to {}, is not legal here: {}",
            match action {
                Action::Check => "check".to_owned(),
                Action::Call => "call".to_owned(),
                Action::Bet { to } => format!("bet *{to}*"),
                Action::Raise { to } => format!("raise to *{to}*"),
                Action::Fold => "fold".to_owned(),
            },
            judged(view, stopped.seat, refusal)
        ),
    };
    format!(
        "Play stops here. {why} The decision stays with {name}. Nobody has acted for them, and \
         no chips have moved."
    )
}

/// What the pot is made of, by when the chips came in.
pub fn pot_sources(view: &View) -> String {
    let (earlier, now) = (view.pot.earlier_rounds, view.pot.this_round);
    let when = if view.round <= BettingRound::Flop {
        "before the flop"
    } else {
        "from earlier rounds"
    };
    match (earlier, now) {
        (0, 0) if view.settlement.is_some() => "all of it awarded".to_owned(),
        (0, 0) => "nothing in yet".to_owned(),
        (0, now) => format!("{now} this round"),
        (earlier, 0) => format!("{earlier} {when}"),
        // The still's words, and shorter ones where they would run into the history.
        (earlier, now) if view.round <= BettingRound::Flop => {
            format!("{earlier} {when} + {now} now")
        }
        (earlier, now) => format!("{earlier} earlier + {now} now"),
    }
}

/// The matched chips pot by pot, once a short all-in has split them.
pub fn pots(view: &View) -> Option<String> {
    if view.pots.len() < 2 {
        return None;
    }
    let pots = view.pots.iter().map(|pot| match pot.name {
        PotName::Main => format!("main {}", pot.amount),
        PotName::Side(_) => format!("side {}", pot.amount),
    });
    Some(pots.collect::<Vec<_>>().join(" \u{b7} "))
}

/// The part of the pot that no rival has matched, which can still go back.
pub fn unmatched(view: &View) -> Option<String> {
    let unmatched = view.unmatched?;
    let whose = match unmatched.seat {
        YOU => "yours".to_owned(),
        seat => whose(view, seat),
    };
    Some(format!("{} of it {whose}, unmatched", unmatched.amount))
}

/// A member's chips from the whole hand, when that is more than what lies before them.
pub fn this_hand(commitment: Chips, contribution: Chips) -> Option<String> {
    (contribution > commitment).then(|| format!("{contribution} this hand"))
}

/// Everyone's stack once the last pot is awarded.
pub fn closing_stacks(view: &View) -> Option<String> {
    let stacks = view.settlement.as_ref()?.closing_stacks.iter();
    let stacks: Vec<String> = stacks
        .map(|(seat, stack)| match *seat {
            YOU => format!("You end with *{stack}*"),
            seat => format!("{} with *{stack}*", name(view, seat)),
        })
        .collect();
    Some(format!("{}.", all_of(&stacks)))
}
