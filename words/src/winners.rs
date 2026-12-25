//! The result of a hand in one look: who won what, and the hand that won it. How it came about
//! is for [`awarded`](super::awarded) to explain.

use std::collections::BTreeMap;

use poker_unfolded::{
    AwardReason, AwardedPot, BestFive, Category, Chips, Event, Seat, Settlement, View,
};

use super::{all_of, called, capital, category, doing, kind, who, whose, with_article};

/// The best five that won the pot awarded last, with its name and one line about it.
pub struct WinningHand {
    pub name: String,
    pub line: String,
    pub best_five: BestFive,
    /// Each winner with their own best five. Where they share the pot, the cards can differ and the
    /// strength does not.
    pub winners: BTreeMap<Seat, BestFive>,
}

/// One win: the members who took the same pots together, all they took, and with which best five.
struct Win {
    seats: Vec<Seat>,
    amount: Chips,
    best_five: Option<BestFive>,
    by_folds: bool,
}

/// Who has won what so far, one line for each win, in the order the pots were awarded: "Calla
/// wins *214* with a flush". Nothing before the first pot is awarded.
pub fn winners(view: &View) -> Vec<String> {
    lines(view, false)
}

/// The same once the hand is over: "Calla won *214* with a flush".
pub fn result(view: &View) -> Vec<String> {
    lines(view, true)
}

fn lines(view: &View, over: bool) -> Vec<String> {
    let mut wins: Vec<Win> = Vec::new();
    for pot in pots(view) {
        let seats: Vec<Seat> = pot.awards.iter().map(|award| award.seat).collect();
        let best_five = best_five(pot);
        match wins.iter_mut().find(|win| win.seats == seats) {
            Some(win) => {
                win.amount += pot.pot.amount;
                win.best_five = win.best_five.or(best_five);
            }
            None => wins.push(Win {
                seats,
                amount: pot.pot.amount,
                best_five,
                by_folds: matches!(
                    pot.awards.first().map(|award| &award.reason),
                    Some(AwardReason::EveryoneElseFolded)
                ),
            }),
        }
    }
    if let (true, Some(settlement)) = (wins.is_empty(), &view.settlement) {
        return went_back(view, settlement, over).into_iter().collect();
    }
    wins.iter().map(|win| said(view, win, over)).collect()
}

/// The chips that each winner has from the pots awarded so far.
pub fn won(view: &View) -> BTreeMap<Seat, Chips> {
    let mut won = BTreeMap::new();
    for award in pots(view).flat_map(|pot| &pot.awards) {
        *won.entry(award.seat).or_default() += award.amount;
    }
    won
}

/// The hand that won the pot awarded last. There is none where no hands were compared.
pub fn winning_hand(view: &View) -> Option<WinningHand> {
    let pot = pots(view).last()?;
    let best_five = best_five(pot)?;
    let title = capital(&category(best_five.category).0.to_lowercase());
    let called = called(&best_five.name());
    let (name, line) = match &pot.awards[..] {
        [only] => {
            let whose = capital(&whose(view, only.seat));
            (format!("{whose} {}", title.to_lowercase()), called)
        }
        shared => {
            let seats: Vec<String> = shared.iter().map(|it| who(view, it.seat)).collect();
            (
                format!("{title}, shared"),
                format!("{}: {called}", all_of(&seats)),
            )
        }
    };
    let winners = pot.awards.iter().filter_map(|award| match award.reason {
        AwardReason::StrongestBestFive { best_five, .. } => Some((award.seat, best_five)),
        _ => None,
    });
    Some(WinningHand {
        name,
        line,
        best_five,
        winners: winners.collect(),
    })
}

fn pots(view: &View) -> impl Iterator<Item = &AwardedPot> {
    view.history.iter().filter_map(|event| match event {
        Event::PotAwarded(pot) => Some(pot),
        _ => None,
    })
}

fn best_five(pot: &AwardedPot) -> Option<BestFive> {
    match pot.awards.first()?.reason {
        AwardReason::StrongestBestFive { best_five, .. } => Some(best_five),
        AwardReason::EveryoneElseFolded | AwardReason::NoOtherEligible => None,
    }
}

fn said(view: &View, win: &Win, over: bool) -> String {
    let won = match &win.seats[..] {
        [only] if over => format!("{} won *{}*", who(view, *only), win.amount),
        [only] => format!("{} *{}*", doing(view, *only, "win"), win.amount),
        shared => {
            let seats: Vec<String> = shared.iter().map(|seat| who(view, *seat)).collect();
            format!("{} split *{}*", all_of(&seats), win.amount)
        }
    };
    let with = match &win.best_five {
        Some(five) if five.category == Category::HighCard => {
            format!(" with {}", with_article(&five.name()))
        }
        Some(five) => format!(" with {}", kind(five.category)),
        None if win.by_folds => ": everyone else folded".to_owned(),
        None => String::new(),
    };
    capital(&format!("{won}{with}"))
}

/// A hand without a pot: nobody called the big blind, and there was no small blind to win.
fn went_back(view: &View, settlement: &Settlement, over: bool) -> Option<String> {
    let back = settlement.returns.first()?;
    let gets = match over {
        true => format!("{} got", who(view, back.seat)),
        false => doing(view, back.seat, "get"),
    };
    Some(format!("Nobody called, so {gets} the big blind back"))
}
