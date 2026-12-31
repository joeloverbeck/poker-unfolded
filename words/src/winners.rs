//! The result of a hand in one look: who won what, with which hand or by which card. How the
//! hands compare is for [`between`](super::between) to say.

use std::collections::BTreeMap;

use poker_unfolded::{
    AwardReason, AwardedPot, BestFive, Category, Chips, Difference, Event, Rank, Seat, Settlement,
    View,
};

use super::{all_of, capital, doing, kind, plural, singular, who, with_article};

/// One win: the members who took the same pots together, all they took, and those pots.
struct Win<'a> {
    seats: Vec<Seat>,
    amount: Chips,
    pots: Vec<&'a AwardedPot>,
}

/// The result of the hand once every pot has gone to whoever won it, a line for each win, from the main pot
/// up: "You win 401", "Casimir wins 240 with a flush", "Hedvig wins 190: queen beats jack". Nothing before
/// that. All of it is in one colour, so no number has asterisks. Those who share a pot stand in the order of
/// their seats, from the owner on.
pub fn headline(view: &View) -> Vec<String> {
    let Some(settlement) = &view.settlement else {
        return Vec::new();
    };
    let wins = wins(pots(view).rev());
    if wins.is_empty() {
        return went_back(view, settlement, false).into_iter().collect();
    }
    let lines = wins.iter().map(|win| {
        let [only] = win.seats[..] else {
            let mut seats = win.seats.clone();
            seats.sort();
            return format!("{} split {}", all_of(&names(view, &seats)), win.amount);
        };
        let wins = format!("{} {}", doing(view, only, "win"), win.amount);
        match (win.decided(), win.best_five()) {
            (Some(decided), _) => format!("{wins}: {decided}"),
            (None, Some(five)) if only != view.seat => {
                format!("{wins} with {}", kind(five.category))
            }
            _ => wins,
        }
    });
    lines.map(|line| capital(&line)).collect()
}

/// Who won what, one line for each win, in the order the pots were awarded: "Calla won *214* with a flush".
pub fn result(view: &View) -> Vec<String> {
    let wins = wins(pots(view));
    if let (true, Some(settlement)) = (wins.is_empty(), &view.settlement) {
        return went_back(view, settlement, true).into_iter().collect();
    }
    wins.iter().map(|win| said(view, win)).collect()
}

/// Each winner of the pot awarded last with their own best five. Where they share the pot, the cards can differ
/// and the strength does not. There is nobody where no hands were compared, and nothing before the first award.
pub fn winning_fives(view: &View) -> Option<BTreeMap<Seat, BestFive>> {
    let awards = &pots(view).next_back()?.awards;
    let winners = awards.iter().filter_map(|award| match award.reason {
        AwardReason::StrongestBestFive { best_five, .. } => Some((award.seat, best_five)),
        AwardReason::EveryoneElseFolded | AwardReason::NoOtherEligible => None,
    });
    Some(winners.collect())
}

fn pots(view: &View) -> impl DoubleEndedIterator<Item = &AwardedPot> {
    view.history.iter().filter_map(|event| match event {
        Event::PotAwarded(pot) => Some(pot),
        _ => None,
    })
}

fn wins<'a>(pots: impl Iterator<Item = &'a AwardedPot>) -> Vec<Win<'a>> {
    let mut wins: Vec<Win> = Vec::new();
    for pot in pots {
        let seats: Vec<Seat> = pot.awards.iter().map(|award| award.seat).collect();
        match wins.iter_mut().find(|win| win.seats == seats) {
            Some(win) => {
                win.amount += pot.pot.amount;
                win.pots.push(pot);
            }
            None => wins.push(Win {
                seats,
                amount: pot.pot.amount,
                pots: vec![pot],
            }),
        }
    }
    wins
}

impl Win<'_> {
    fn reasons(&self) -> impl Iterator<Item = &AwardReason> {
        let first = self.pots.iter().filter_map(|pot| pot.awards.first());
        first.map(|award| &award.reason)
    }

    fn best_five(&self) -> Option<&BestFive> {
        self.reasons().find_map(|reason| match reason {
            AwardReason::StrongestBestFive { best_five, .. } => Some(best_five),
            AwardReason::EveryoneElseFolded | AwardReason::NoOtherEligible => None,
        })
    }

    /// What decided against the best rival who could win these pots, if they had the same kind of hand:
    /// "queen beats jack", "kings beat eights".
    fn decided(&self) -> Option<String> {
        let rivals = self.reasons().flat_map(|reason| match reason {
            AwardReason::StrongestBestFive { against, .. } => &against[..],
            AwardReason::EveryoneElseFolded | AwardReason::NoOtherEligible => &[],
        });
        let of_the_same_kind = rivals.filter_map(|rival| match rival.first_difference? {
            Difference::Rank {
                position,
                stronger,
                weaker,
            } => Some((position, weaker, stronger)),
            Difference::Category { .. } => None,
        });
        // The better a rival is, the later the first difference to the hand that beat them all.
        let (_, weaker, stronger) = of_the_same_kind.max()?;
        Some(beats(self.best_five()?, stronger, weaker, ""))
    }
}

/// "queen beats jack", or "kings beat eights" where the better hand has several of that rank.
pub(super) fn beats(
    stronger_five: &BestFive,
    stronger: Rank,
    weaker: Rank,
    article: &str,
) -> String {
    let of_the_rank = stronger_five
        .cards
        .iter()
        .filter(|card| card.rank == stronger);
    match of_the_rank.count() {
        1 => format!(
            "{article}{} beats {article}{}",
            singular(stronger),
            singular(weaker)
        ),
        _ => format!("{} beat {}", plural(stronger), plural(weaker)),
    }
}

fn names(view: &View, seats: &[Seat]) -> Vec<String> {
    seats.iter().map(|seat| who(view, *seat)).collect()
}

fn said(view: &View, win: &Win) -> String {
    let won = match &win.seats[..] {
        [only] => format!("{} won *{}*", who(view, *only), win.amount),
        _ => format!(
            "{} split *{}*",
            all_of(&names(view, &win.seats)),
            win.amount
        ),
    };
    let by_folds = |reason| matches!(reason, &AwardReason::EveryoneElseFolded);
    let with = match win.best_five() {
        Some(five) if five.category == Category::HighCard => {
            format!(" with {}", with_article(&five.name()))
        }
        Some(five) => format!(" with {}", kind(five.category)),
        None if win.reasons().any(by_folds) => ": everyone else folded".to_owned(),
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
