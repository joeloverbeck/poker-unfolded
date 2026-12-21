//! Prints what help tells seat A in the staged hand of `docs/rules/first-hand.md`, stage by
//! stage. Run it with `cargo run --example staged_hand`.

use std::collections::BTreeMap;

use poker_unfolded::{
    Action, BettingRound, Card, Evening, Event, Help, Moment, Rank, Seat, StagedDeal, StagedMember,
    StagedTable, Submission, Suit, View,
};

fn main() {
    let mut evening = Evening::staged(table(), deal()).expect("the staged hand is legal");
    println!("The staged hand at The Side Pot, as help tells it to the member at seat A.");

    stage("1. Before the flop", &now(&evening));
    play(&mut evening, Seat::C, Action::Call);
    play(&mut evening, Seat::D, Action::Call);
    stage("2. Completing the first round", &now(&evening));
    play(&mut evening, Seat::A, Action::Call);
    play(&mut evening, Seat::B, Action::Check);
    stage("3. The flop", &now(&evening));
    play(&mut evening, Seat::A, Action::Bet { to: 20 });
    play(&mut evening, Seat::B, Action::Raise { to: 30 });
    play(&mut evening, Seat::C, Action::Call);
    play(&mut evening, Seat::D, Action::Fold);
    stage("4. Back to you", &now(&evening));
    play(&mut evening, Seat::A, Action::Call);
    stage("5. The turn", &now(&evening));
    play(&mut evening, Seat::A, Action::Bet { to: 80 });
    play(&mut evening, Seat::C, Action::Call);
    // Nobody can bet any more, so the hand has run to its end. The river is an earlier moment.
    stage("6. The river, before the reveal", &on_the_river(&evening));
    stage("7. The showdown", &now(&evening));
}

fn stage(title: &str, view: &View) {
    print!("\n{title}\n\n{}", Help::of(view));
}

/// Submits an action and says so, because help speaks only of the moment it is asked at.
fn play(evening: &mut Evening, seat: Seat, action: Action) {
    let view = now(evening);
    let decision = view.decision.expect("a decision is pending").moment;
    let submission = Submission {
        decision,
        seat,
        action,
    };
    let cost = evening.submit(submission).expect("the action is legal");
    let all_in = if cost.left == 0 { ", all-in" } else { "" };
    let (did, you_did) = match action {
        Action::Check => ("checks".to_owned(), "check".to_owned()),
        Action::Call => ("calls".to_owned(), "call".to_owned()),
        Action::Bet { to } => (format!("bets {to}"), format!("bet {to}")),
        Action::Raise { to } => (format!("raises to {to}"), format!("raise to {to}")),
        Action::Fold => ("folds".to_owned(), "fold".to_owned()),
    };
    match seat {
        Seat::A => println!("\n> You {you_did}{all_in}."),
        _ => println!("\n> {} {did}{all_in}.", view.members[&seat].name),
    }
}

fn now(evening: &Evening) -> View {
    evening.view(Seat::A).expect("seat A is taken")
}

fn on_the_river(evening: &Evening) -> View {
    let now = now(evening);
    let river = |event: &Event| match event {
        Event::BoardDealt { round, .. } => *round == BettingRound::River,
        _ => false,
    };
    let dealt = now.history.iter().position(river);
    let moment = Moment {
        position: dealt.expect("the river was dealt") + 1,
        ..now.moment
    };
    evening.view_at(Seat::A, moment).expect("a past moment")
}

fn table() -> StagedTable {
    let member = |name: &str, stack| StagedMember {
        name: name.to_owned(),
        stack,
    };
    StagedTable {
        members: BTreeMap::from([
            (Seat::A, member("Member A", 200)),
            (Seat::B, member("Member B", 32)),
            (Seat::C, member("Member C", 100)),
            (Seat::D, member("Member D", 200)),
        ]),
        human: Seat::A,
        button: Seat::D,
        previous_big_blind: None,
    }
}

fn deal() -> StagedDeal {
    use Rank::*;
    use Suit::*;
    let card = |rank, suit| Card { rank, suit };
    StagedDeal {
        private_cards: BTreeMap::from([
            (Seat::A, [card(Ace, Clubs), card(Nine, Diamonds)]),
            (Seat::B, [card(Six, Hearts), card(Five, Hearts)]),
            (Seat::C, [card(Ace, Diamonds), card(Eight, Clubs)]),
            (Seat::D, [card(Seven, Clubs), card(Two, Spades)]),
        ]),
        board: [
            card(Ace, Hearts),
            card(Jack, Spades),
            card(Six, Clubs),
            card(King, Diamonds),
            card(Six, Spades),
        ],
    }
}
