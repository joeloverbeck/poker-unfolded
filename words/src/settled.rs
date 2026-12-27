//! The end of the hand: what went back, each pot with who paid into it, who could win it, what
//! was compared and who received what, the best fives side by side, and every chip.
//!
//! Every amount, eligible member, comparison and award is the game's. The words only say which
//! of them decided, and add up what the game gives to reconcile it.

use std::collections::BTreeMap;

use poker_unfolded::{
    AwardReason, AwardedPot, BestFive, Card, Chips, Difference, Event, Help, Rank, Return, Seat,
    Status, Suit, View,
};
use staged_hand::YOU;

use super::{
    all_of, called, capital, doing, kind, member, pot_name, round_name, singular, who, whose,
    with_article,
};

/// One pot as it was awarded: its chips by whom they came from, who could win it, and why it
/// went where it did.
pub fn awarded(view: &View, awarded: &AwardedPot) -> String {
    let pot = &awarded.pot;
    let names = view.history.iter().filter_map(|event| match event {
        Event::PotAwarded(awarded) => Some(awarded.pot.name),
        _ => None,
    });
    let every = names.chain(view.pots.iter().map(|pot| pot.name));
    let name = capital(&pot_name(pot.name, every));
    let could = match &pot.eligible[..] {
        [only] => format!("Only {} could win it.", who(view, *only)),
        many => {
            let many: Vec<String> = many.iter().map(|seat| who(view, *seat)).collect();
            format!("{} could win it.", capital(&all_of(&many)))
        }
    };
    let from = sources(view, &pot.contributions);
    let why = outcome(view, awarded);
    format!("{name}, *{}*: {from}. {could} {why}", pot.amount)
}

/// "*32* each from you, Bram and Calla, and *2* from Dorn, who folded".
fn sources(view: &View, contributions: &BTreeMap<Seat, Chips>) -> String {
    let folded =
        |seat: &Seat| member(view, *seat).is_some_and(|member| member.status == Status::Folded);
    let mut parts = Vec::new();
    // Members still in, by amount, largest first. Each folded member on their own.
    let mut amounts: Vec<Chips> = contributions
        .iter()
        .filter(|(seat, _)| !folded(seat))
        .map(|(_, amount)| *amount)
        .collect();
    amounts.sort_unstable_by(|a, b| b.cmp(a));
    amounts.dedup();
    for amount in amounts {
        let seats = contributions.iter();
        let seats = seats.filter(|(seat, put)| **put == amount && !folded(seat));
        let seats: Vec<String> = seats.map(|(seat, _)| who(view, *seat)).collect();
        let each = if seats.len() > 1 { " each" } else { "" };
        parts.push(format!("*{amount}*{each} from {}", all_of(&seats)));
    }
    let gave_up = contributions
        .iter()
        .filter(|(seat, put)| folded(seat) && **put > 0);
    for (seat, amount) in gave_up {
        parts.push(format!("*{amount}* from {}, who folded", who(view, *seat)));
    }
    parts.join("; ")
}

/// Why the pot went where it did, and how much each member received.
fn outcome(view: &View, awarded: &AwardedPot) -> String {
    let amount = awarded.pot.amount;
    let awards = &awarded.awards;
    let [first, ..] = &awards[..] else {
        return String::new();
    };
    let to = |seat| who(view, seat);
    match &first.reason {
        AwardReason::EveryoneElseFolded => format!(
            "It goes to {} because everyone else folded, with no cards shown: *{amount}* to {}.",
            to(first.seat),
            to(first.seat)
        ),
        AwardReason::NoOtherEligible => format!(
            "Nobody else could win it, so no hands are compared: *{amount}* to {}.",
            to(first.seat)
        ),
        AwardReason::StrongestBestFive { best_five, against } => {
            let mut said = Vec::new();
            let tied: Vec<Seat> = awards.iter().map(|award| award.seat).collect();
            if let [_, _, ..] = &tied[..] {
                said.push(capital(&tie(view, &tied, best_five)));
            }
            let beaten = against.iter().filter(|it| it.first_difference.is_some());
            for comparison in beaten {
                let difference = comparison.first_difference.expect("beaten");
                let (winner, loser) = (
                    (first.seat, best_five),
                    (comparison.rival, &comparison.best_five),
                );
                said.push(capital(&beats(view, winner, loser, difference)));
            }
            said.push(shares(view, awarded));
            said.join(" ")
        }
    }
}

/// Who received what: the whole pot, equal shares, or shares with the odd chips.
fn shares(view: &View, awarded: &AwardedPot) -> String {
    let amount = awarded.pot.amount;
    match &awarded.awards[..] {
        [only] => format!("*{amount}* to {}.", who(view, only.seat)),
        awards => {
            let least = awards.iter().map(|award| award.amount).min().unwrap_or(0);
            if awards.iter().all(|award| award.amount == least) {
                return format!("*{least}* each.");
            }
            let each: Vec<String> = awards
                .iter()
                .map(|award| format!("*{}* to {}", award.amount, who(view, award.seat)))
                .collect();
            // The awards come clockwise after the button, and the odd chips with the first.
            let odd: Vec<String> = awards
                .iter()
                .filter(|award| award.amount > least)
                .map(|award| who(view, award.seat))
                .collect();
            let goes = match odd.len() {
                1 => format!("The odd chip goes to {}, the first", odd[0]),
                _ => format!("The odd chips go one each to {}, the first", all_of(&odd)),
            };
            format!(
                "*{amount}* does not split evenly: {}. {goes} of the tied hands clockwise after \
                 the button.",
                all_of(&each)
            )
        }
    }
}

/// The winner's best five against the loser's, and the first difference that decided.
fn beats(
    view: &View,
    (winner, stronger): (Seat, &BestFive),
    (loser, weaker): (Seat, &BestFive),
    difference: Difference,
) -> String {
    let has = doing(view, winner, "have");
    let theirs = whose(view, loser);
    let why = match difference {
        Difference::Category { stronger, weaker } => {
            format!("{} ranks above {}", kind(stronger), kind(weaker))
        }
        Difference::Rank {
            position,
            stronger: high,
            weaker: low,
        } => {
            let decides = format!(
                "{} {} beats {} {}",
                whose(view, winner),
                singular(high),
                theirs,
                singular(low)
            );
            match position {
                0 => decides,
                _ => format!(
                    "both have {}, then {decides}",
                    ranks(&stronger.cards[..position])
                ),
            }
        }
    };
    format!(
        "{has} {} ({}) against {theirs} {} ({}): {why}.",
        with_article(&stronger.name()),
        ranks(&stronger.cards),
        called(&weaker.name()),
        ranks(&weaker.cards),
    )
}

/// Members whose best fives tie exactly, the kickers included.
fn tie(view: &View, seats: &[Seat], five: &BestFive) -> String {
    let all: Vec<String> = seats.iter().map(|seat| who(view, *seat)).collect();
    let named = |card: &Card| format!("the {}", singular(card.rank));
    let beside = match five.kickers() {
        [] => String::new(),
        // A kicker on the board is in every tied hand.
        [kicker] => {
            let shared = match view.board.contains(kicker) {
                true => ", and here it is shared",
                false => "",
            };
            format!(
                ", with {} as the kicker, the side card that could break a tie{shared}",
                named(kicker)
            )
        }
        kickers => {
            let kickers: Vec<String> = kickers.iter().map(named).collect();
            format!(
                ", with {} as the kickers, the side cards that could break a tie",
                all_of(&kickers)
            )
        }
    };
    let together = if all.len() > 2 { "all" } else { "both" };
    format!(
        "{} {together} have {} ({}){beside}: an exact tie. Suits never break a tie.",
        all_of(&all),
        with_article(&five.name()),
        ranks(&five.cards)
    )
}

/// Ranks as on the cards, in the order they are compared: "A A K J 9".
pub fn ranks(cards: &[Card]) -> String {
    let each = cards.iter().map(|card| rank_mark(card.rank));
    each.collect::<Vec<_>>().join(" ")
}

/// A card in two or three signs: "A\u{2660}", "10\u{2666}".
pub fn mark(card: Card) -> String {
    let suit = match card.suit {
        Suit::Clubs => '\u{2663}',
        Suit::Diamonds => '\u{2666}',
        Suit::Hearts => '\u{2665}',
        Suit::Spades => '\u{2660}',
    };
    format!("{}{suit}", rank_mark(card.rank))
}

/// A rank as its cards show it: "10", "J" or "A".
pub fn rank_mark(rank: Rank) -> &'static str {
    match rank {
        Rank::Two => "2",
        Rank::Three => "3",
        Rank::Four => "4",
        Rank::Five => "5",
        Rank::Six => "6",
        Rank::Seven => "7",
        Rank::Eight => "8",
        Rank::Nine => "9",
        Rank::Ten => "10",
        Rank::Jack => "J",
        Rank::Queen => "Q",
        Rank::King => "K",
        Rank::Ace => "A",
    }
}

/// Chips that went back because nobody matched them.
pub fn came_back(view: &View, back: &Return) -> String {
    let them = if back.amount == 1 { "it" } else { "them" };
    format!(
        "*{}* went back to {}, because nobody matched {them}. A return is not an award.",
        back.amount,
        who(view, back.seat)
    )
}

/// The owner's best five beside each rival's that a showdown revealed, on each board from the
/// flop on, with what decided between them.
pub fn compared(view: &View, help: &Help) -> Vec<String> {
    let each = help.shown.iter().map(|rival| {
        let boards = rival.boards.iter().map(|board| {
            let said = match board.ahead {
                None => tie(view, &[YOU, rival.seat], &board.own),
                Some(ahead) if ahead.seat == YOU => beats(
                    view,
                    (YOU, &board.own),
                    (rival.seat, &board.theirs),
                    ahead.by,
                ),
                Some(ahead) => beats(
                    view,
                    (ahead.seat, &board.theirs),
                    (YOU, &board.own),
                    ahead.by,
                ),
            };
            format!("On {}: {said}", round_name(board.round))
        });
        let each: Vec<String> = boards.map(|said| capital(&said)).collect();
        each.join(" ")
    });
    each.collect()
}

/// Every member's chips from the start of the hand to its end, once it is settled, and the
/// total, which is the same before and after.
pub fn every_chip(view: &View, opening: &BTreeMap<Seat, Chips>) -> Option<String> {
    let settlement = view.settlement.as_ref()?;
    let back = |seat: Seat| {
        let returns = settlement.returns.iter().filter(|it| it.seat == seat);
        returns.map(|it| it.amount).sum::<Chips>()
    };
    let won = |seat: Seat| {
        let awards = settlement.pots.iter().flat_map(|pot| &pot.awards);
        let awards = awards.filter(|award| award.seat == seat);
        awards.map(|award| award.amount).sum::<Chips>()
    };
    let mut said = Vec::new();
    for (seat, start) in opening {
        let Some((end, member)) = settlement.closing_stacks.get(seat).zip(member(view, *seat))
        else {
            continue;
        };
        let back = back(*seat);
        // What stays in after a return, and what was put in before it.
        let put_in = member.contribution + back;
        let begins = capital(&format!("{} began", who(view, *seat)));
        let returned = match back {
            0 => String::new(),
            back => format!(", of which *{back}* came back"),
        };
        let won = match won(*seat) {
            0 => format!("{} won nothing", who(view, *seat)),
            won => format!("{} won *{won}*", who(view, *seat)),
        };
        let ends = if *seat == view.seat { "end" } else { "ends" };
        said.push(format!(
            "{begins} with *{start}* and put in *{put_in}*{returned}; {won} and {ends} with *{end}*."
        ));
    }
    let before: Chips = opening.values().sum();
    let after: Chips = settlement.closing_stacks.values().sum();
    said.push(format!(
        "All chips: *{before}* before the hand and *{after}* after it."
    ));
    Some(said.join(" "))
}
