//! The window on staged hands that the owner is never dealt: other cards that A cannot see,
//! prepared responses that are missing or illegal, and two short cases of
//! `docs/rules/worked-answers.md`. It also opens on the owner's own hand, already played to a
//! moment of the talk. The native test opens it with the name of a hand and then the window's own
//! options. The playable program has the worked hand alone, from its start.

use std::process::ExitCode;

use poker_unfolded::{Action, BettingRound, Card, Choice, Rank, Seat, StagedDeal, Suit, View};
use poker_window::{Options, run};
use staged_hand::{Next, Responses, StagedHand, cards, prepared, table};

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
    // The worked hand at A's decision on the flop, or once A has bet 20 there, and so many public
    // events after that.
    let bet = [Action::Call, Action::Bet { to: 20 }];
    match name {
        "the-flop" => return Some(played(&bet[..1], 2)),
        "bet-20" => return Some(played(&bet, 0)),
        "calla-held-behind-bram" => return Some(played(&bet, 2)),
        "dorn-held-behind-bram" => return Some(played(&bet, 3)),
        _ => {}
    }
    let worked = [200, 32, 100, 200];
    let (stacks, deal, responses): (_, _, Responses) = match name {
        // Key, "Complete diagnostic deal": its two variants, and Calla with other cards too.
        "rivals-dealt-otherwise" => {
            let mut deal = cards();
            hold(&mut deal, Seat::B, "Q♥ 5♥");
            hold(&mut deal, Seat::C, "K♥ 8♣");
            hold(&mut deal, Seat::D, "Q♣ T♣");
            (worked, deal, prepared)
        }
        "bram-dealt-otherwise" => {
            let mut deal = cards();
            hold(&mut deal, Seat::B, "Q♥ 5♥");
            (worked, deal, prepared)
        }
        "dorn-dealt-otherwise" => {
            let mut deal = cards();
            hold(&mut deal, Seat::D, "Q♣ T♣");
            (worked, deal, prepared)
        }
        "another-turn-and-river" => {
            let mut deal = cards();
            deal.board[3] = card("4♠");
            deal.board[4] = card("T♥");
            (worked, deal, prepared)
        }
        // Spec #36, "Dangers": A's cards and the board of each row, with a river that changes
        // nothing before it comes. The others hold cards that take no part.
        "danger-leaves-your-five" => (worked, dealt("A♣ K♦", "A♥ 8♠ 7♦ Q♣ 2♥"), prepared),
        "danger-breaks-a-tie" => (worked, dealt("A♣ Q♦", "A♥ K♠ 7♠ 2♦ 9♣"), prepared),
        "danger-on-the-board" => (worked, dealt("T♣ 2♥", "9♣ 8♥ 7♦ 6♠ K♦"), prepared),
        "no-danger" => (worked, dealt("A♠ K♠", "Q♠ J♠ T♠ 3♦ 2♣"), prepared),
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

/// The worked hand as the owner plays it with these `actions`, and `events` further. After a call
/// Bram checks and the flop comes. After a bet of 20 there Bram raises all-in and speaks, Calla
/// calls and speaks, and Dorn folds and speaks.
fn played(actions: &[Action], events: usize) -> StagedHand {
    let mut hand = StagedHand::start();
    for action in actions {
        while hand.next() == Next::Continue {
            hand.go_on();
        }
        let decision = hand.view().decision.expect("A decides").moment;
        hand.submit(decision, *action).expect("a legal action");
    }
    for _ in 0..events {
        hand.go_on();
    }
    hand
}

/// A card as the key writes it, such as "A♣".
fn card(written: &str) -> Card {
    written.parse().expect("a card")
}

/// Cards as the key writes them, such as "A♣ 9♦".
fn written<const N: usize>(written: &str) -> [Card; N] {
    let cards: Vec<Card> = written.split_whitespace().map(card).collect();
    cards.try_into().expect("as many cards as asked")
}

/// A deal with these cards for A and this board. Bram, Calla and Dorn hold the lowest pairs
/// that neither names.
fn dealt(yours: &str, board: &str) -> StagedDeal {
    let (yours, board): ([Card; 2], [Card; 5]) = (written(yours), written(board));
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

fn hold(deal: &mut StagedDeal, seat: Seat, cards: &str) {
    deal.private_cards.insert(seat, written(cards));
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
