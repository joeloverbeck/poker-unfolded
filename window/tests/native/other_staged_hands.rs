//! The window on staged hands that the owner is never dealt: other cards that A cannot see,
//! prepared responses that are missing or illegal, and two short cases of
//! `docs/rules/worked-answers.md`. The native test opens it with the name of a hand and then
//! the window's own options. The playable program has the worked hand alone.

use std::process::ExitCode;

use poker_unfolded::{Action, BettingRound, Card, Choice, Rank, Seat, StagedDeal, Suit, View};
use poker_window::{Options, run};
use staged_hand::{Responses, StagedHand, cards, prepared, table};

use Rank::*;
use Suit::*;

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    let name = arguments.next().unwrap_or_default();
    if hand(&name).is_none() {
        eprintln!("the first argument names no staged hand");
        return ExitCode::from(2);
    }
    let options = Options::parse(arguments).expect("the window's own options");
    let deal = move || hand(&name).expect("a staged hand");
    match run(options, deal) {
        bevy::app::AppExit::Success => ExitCode::SUCCESS,
        bevy::app::AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

fn hand(name: &str) -> Option<StagedHand> {
    let worked = [200, 32, 100, 200];
    let (stacks, deal, responses): (_, _, Responses) = match name {
        // Key, "Complete diagnostic deal": its two variants, and Calla with other cards too.
        "rivals-dealt-otherwise" => {
            let mut deal = cards();
            hold(&mut deal, Seat::B, [(Queen, Hearts), (Five, Hearts)]);
            hold(&mut deal, Seat::C, [(King, Hearts), (Eight, Clubs)]);
            hold(&mut deal, Seat::D, [(Queen, Clubs), (Ten, Clubs)]);
            (worked, deal, prepared)
        }
        "bram-dealt-otherwise" => {
            let mut deal = cards();
            hold(&mut deal, Seat::B, [(Queen, Hearts), (Five, Hearts)]);
            (worked, deal, prepared)
        }
        "dorn-dealt-otherwise" => {
            let mut deal = cards();
            hold(&mut deal, Seat::D, [(Queen, Clubs), (Ten, Clubs)]);
            (worked, deal, prepared)
        }
        "another-turn-and-river" => {
            let mut deal = cards();
            deal.board[3] = card((Four, Spades));
            deal.board[4] = card((Ten, Hearts));
            (worked, deal, prepared)
        }
        // Spec #36, "Dangers": A's cards and the board of each row, with a river that changes
        // nothing before it comes. The others hold cards that take no part.
        "danger-leaves-your-five" => (
            worked,
            dealt(
                [(Ace, Clubs), (King, Diamonds)],
                ["A♥", "8♠", "7♦", "Q♣", "2♥"],
            ),
            prepared,
        ),
        "danger-breaks-a-tie" => (
            worked,
            dealt(
                [(Ace, Clubs), (Queen, Diamonds)],
                ["A♥", "K♠", "7♠", "2♦", "9♣"],
            ),
            prepared,
        ),
        "danger-on-the-board" => (
            worked,
            dealt(
                [(Ten, Clubs), (Two, Hearts)],
                ["9♣", "8♥", "7♦", "6♠", "K♦"],
            ),
            prepared,
        ),
        "no-danger" => (
            worked,
            dealt(
                [(Ace, Spades), (King, Spades)],
                ["Q♠", "J♠", "T♠", "3♦", "2♣"],
            ),
            prepared,
        ),
        "no-response" => (worked, cards(), silent_on_the_flop),
        "illegal-response" => (worked, cards(), checks_against_a_bet),
        // Key, "Short cases", "Incomplete opening": 50, 1, 50 and 50 on the flop.
        "short-opening-called" => ([52, 3, 52, 52], cards(), calls_a_short_opening),
        "short-opening-raised" => ([52, 3, 52, 52], cards(), raises_a_short_opening),
        // Key, "Short cases", "Short big blind".
        "short-big-blind" => ([20, 1, 20, 20], cards(), prepared),
        _ => return None,
    };
    let mut table = table();
    for (member, stack) in table.members.values_mut().zip(stacks) {
        member.stack = stack;
    }
    Some(StagedHand::with(table, deal, responses).expect("a hand that can be staged"))
}

fn card((rank, suit): (Rank, Suit)) -> Card {
    Card { rank, suit }
}

/// A deal with these cards for A and this board. Bram, Calla and Dorn hold the lowest pairs
/// that neither names.
fn dealt(yours: [(Rank, Suit); 2], board: [&str; 5]) -> StagedDeal {
    let board = board.map(|text| {
        let mut chars = text.chars();
        let rank = match chars.next() {
            Some('A') => Ace,
            Some('K') => King,
            Some('Q') => Queen,
            Some('J') => Jack,
            Some('T') => Ten,
            Some(digit) => [Two, Three, Four, Five, Six, Seven, Eight, Nine]
                [digit.to_digit(10).expect("a rank") as usize - 2],
            None => panic!("a card"),
        };
        let suit = match chars.next() {
            Some('♣') => Clubs,
            Some('♦') => Diamonds,
            Some('♥') => Hearts,
            _ => Spades,
        };
        Card { rank, suit }
    });
    let yours = yours.map(card);
    let taken = |card: &Card| yours.contains(card) || board.contains(card);
    let mut free = [Two, Three, Four, Five, Six, Seven, Eight, Nine, Ten, Jack]
        .into_iter()
        .flat_map(|rank| [Clubs, Diamonds, Hearts, Spades].map(|suit| Card { rank, suit }))
        .filter(|card| !taken(card));
    let mut two = || [free.next().unwrap(), free.next().unwrap()];
    let mut deal = cards();
    deal.private_cards.insert(Seat::A, yours);
    for seat in [Seat::B, Seat::C, Seat::D] {
        deal.private_cards.insert(seat, two());
    }
    deal.board = board;
    deal
}

fn hold(deal: &mut StagedDeal, seat: Seat, cards: [(Rank, Suit); 2]) {
    deal.private_cards.insert(seat, cards.map(card));
}

fn silent_on_the_flop(view: &View) -> Option<Action> {
    (view.round == BettingRound::BeforeTheFlop)
        .then(|| prepared(view))
        .flatten()
}

fn checks_against_a_bet(view: &View) -> Option<Action> {
    match view.round {
        BettingRound::BeforeTheFlop => prepared(view),
        _ => Some(Action::Check),
    }
}

/// Bram opens the flop all-in with his last chip, and the others call it.
fn calls_a_short_opening(view: &View) -> Option<Action> {
    let choices = view.choices.as_ref()?;
    match (&choices.check, &choices.bet) {
        (Choice::Offered(_), Choice::Offered(sizes)) if view.seat == Seat::B => Some(Action::Bet {
            to: sizes.most.total,
        }),
        (Choice::Offered(_), _) => Some(Action::Check),
        _ => Some(Action::Call),
    }
}

/// The same, but Calla raises it to 3.
fn raises_a_short_opening(view: &View) -> Option<Action> {
    match view.choices.as_ref()?.raise {
        Choice::Offered(_) if view.seat == Seat::C && view.target == 1 => {
            Some(Action::Raise { to: 3 })
        }
        _ => calls_a_short_opening(view),
    }
}
