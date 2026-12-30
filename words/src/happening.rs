//! What has happened, what the hand waits for, and what is in the middle.

use poker_unfolded::{
    Action, AwardReason, AwardedPot, Betting, BettingRound, Blind, Chips, Choice, Cost, Event,
    PotName, Seat, View,
};

use super::{all_of, capital, does, listed, name, pot_name, round_name, who, whose, with_article};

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

/// A pot that has been awarded and its chips, such as "The side pot, *136*,".
fn its_pot(view: &View, awarded: &AwardedPot) -> String {
    let before = view.history.iter().filter_map(|event| match event {
        Event::PotAwarded(awarded) => Some(awarded.pot.name),
        _ => None,
    });
    let every = before.chain(view.pots.iter().map(|pot| pot.name));
    let pot = capital(&pot_name(awarded.pot.name, every));
    format!("{pot}, *{}*,", awarded.pot.amount)
}

/// Which pot went to whom, and the one thing that decided it.
fn won(view: &View, awarded: &AwardedPot) -> String {
    let pot = its_pot(view, awarded);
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

/// The last thing that was done, and then whose decision it is or what the hand waits for. At their
/// own decision whoever reads it is told what they have in.
pub fn situation(view: &View) -> String {
    let Some(decision) = view.decision else {
        return after_the_latest(view, between(view));
    };
    let seat = decision.seat;
    if seat == view.seat {
        let own = match view.target_set_by {
            Some(_) => format!("You have *{}* in.", view.members[&seat].commitment),
            None => "Nobody has bet in this round.".to_owned(),
        };
        return after_the_latest(view, &own);
    }
    let decides = does(view, seat, "decide");
    let first = !view
        .history
        .iter()
        .any(|event| matches!(event, Event::Acted { .. }));
    // The game says whether the deciding member may check, against a target someone set.
    let may_check = match &view.betting {
        Some(Betting::Decisions(outstanding)) => outstanding
            .first()
            .is_some_and(|it| it.seat == seat && matches!(it.choices.check, Choice::Offered(_))),
        _ => false,
    };
    let decides = if first {
        format!("{decides} first.")
    } else if may_check && view.target_set_by.is_some() {
        format!("{decides}, with nothing to add.")
    } else {
        format!("{decides}.")
    };
    after_the_latest(view, &decides)
}

/// This sentence after one that says the last thing that was done in the hand, while it is played.
pub fn after_the_latest(view: &View, sentence: &str) -> String {
    let latest = view.history.last().filter(|_| view.settlement.is_none());
    match latest {
        Some(event) => format!("{} {sentence}", in_short(view, event)),
        None => sentence.to_owned(),
    }
}

/// An event in as few words as tell what was done. The cards themselves lie on the table, and why a
/// pot went where it did stands below.
fn in_short(view: &View, event: &Event) -> String {
    match event {
        Event::BlindPosted {
            seat,
            blind: Blind::Big,
            amount,
        } => format!("{} the big blind, *{amount}*.", does(view, *seat, "post")),
        Event::BoardDealt { round, .. } => format!("{} is dealt.", capital(round_name(*round))),
        Event::Returned(back) => {
            let goes = if back.amount == 1 { "goes" } else { "go" };
            format!("*{}* {goes} back to {}.", back.amount, who(view, back.seat))
        }
        Event::Showdown { .. } => "The cards are shown.".to_owned(),
        Event::PotAwarded(awarded) => {
            let pot = its_pot(view, awarded);
            match &awarded.awards[..] {
                [only] => format!("{pot} goes to {}.", who(view, only.seat)),
                _ => format!("{pot} is split."),
            }
        }
        _ => happened(view, event),
    }
}

/// What the hand waits for when it waits for nobody's decision.
fn between(view: &View) -> &'static str {
    let over = matches!(view.betting, Some(Betting::Over));
    match view.history.last() {
        _ if view.settlement.is_some() => "The hand is over.",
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

/// The matched chips pot by pot, once a short all-in has split them. A line has room for two, and a
/// dot at its end says that another line follows.
pub fn pots(view: &View) -> Option<String> {
    if view.pots.len() < 2 {
        return None;
    }
    let pots = view.pots.iter().map(|pot| match pot.name {
        PotName::Main => format!("main {}", pot.amount),
        PotName::Side(_) => format!("side {}", pot.amount),
    });
    let pots: Vec<_> = pots.collect();
    let lines = pots.chunks(2).map(|two| two.join(" \u{b7} "));
    Some(lines.collect::<Vec<_>>().join(" \u{b7}\n"))
}

/// The part of the pot that no rival has matched, which can still go back.
pub fn unmatched(view: &View) -> Option<String> {
    let unmatched = view.unmatched?;
    let whose = match unmatched.seat == view.seat {
        true => "yours".to_owned(),
        false => whose(view, unmatched.seat),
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
        .map(|(&seat, stack)| match seat == view.seat {
            true => format!("You end with *{stack}*"),
            false => format!("{} with *{stack}*", name(view, seat)),
        })
        .collect();
    Some(format!("{}.", all_of(&stacks)))
}
