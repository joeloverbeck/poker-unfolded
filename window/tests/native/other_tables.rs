//! The window on tables that the owner never sits at. The native test opens it with the name of one
//! and then the window's own options.
//!
//! Some are staged hands: other cards that A cannot see, prepared responses that are missing or
//! illegal, and two short cases of `docs/rules/worked-answers.md`. It also opens on the owner's own
//! hand, already played to a moment of the talk. The playable program has the worked hand alone,
//! from its start. Others begin in the club's hall. The rest are evenings, whose members answer as
//! the test needs them to. On all but two of these, and in every hall, time stands still until the
//! test lets it pass.

mod answers;

use std::io::{BufRead, BufReader};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use answers::{Answers, Comes, Means, Says, Sends, calls, most, reply};
use poker_files::Folder;
use poker_unfolded::{
    Action, BettingRound, Card, Choice, Evening, Rank, Seat, Seed, StagedDeal, StagedTable, Suit,
    View,
};
use poker_window::{
    Expected, Label, Opens, Options, Tonight, Underway, run, run_evening, run_evening_by,
};
use running_evening::{
    Afterwards, Asks, Expression, Introduction, Line, Question, Reply, RunningEvening, To,
    TurnedAway,
};
use staged_hand::{Next, Responses, StagedHand, cards, prepared, table};

use Rank::*;
use Suit::*;

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    let name = arguments.next().unwrap_or_default();
    let options = Options::parse(
        "other-tables TABLE",
        "Opens a table of the native test.",
        arguments,
    );
    let options = options.expect("the window's own options");
    let exit = if let Some(tonight) = tonight(&name) {
        run_evening_by(told(), options, Opens::InTheHall(Box::new(tonight)))
    } else if let Some(evening) = evening(&name) {
        let evening = Box::new(evening);
        match name.as_str() {
            // How the window sleeps and wakes by itself shows only on the machine's own clock.
            "worked-evening" | "dozing-evening" => run_evening(options, Opens::AtTheTable(evening)),
            _ => run_evening_by(told(), options, Opens::AtTheTable(evening)),
        }
    } else if hand(&name).is_some() {
        run(options, move || hand(&name).expect("a staged hand"))
    } else {
        eprintln!("the first argument names no table");
        return ExitCode::from(2);
    };
    match exit {
        bevy::app::AppExit::Success => ExitCode::SUCCESS,
        bevy::app::AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

/// What the test writes to this program: one time on each line, in milliseconds.
fn told() -> impl Iterator<Item = Duration> + Send {
    let lines = BufReader::new(std::io::stdin()).lines();
    let time = |line: String| Duration::from_millis(line.parse().expect("milliseconds"));
    lines.map_while(Result::ok).map(time)
}

// ---- The hall ----

/// The club's hall, where three members are expected. The evening after it has cards of its own at
/// each opening, from the seeds 1, 2, 3 and so on.
fn tonight(name: &str) -> Option<Tonight> {
    let comes: Comes = match name {
        "hall" => dorn_is_late,
        "hall-that-turns-dorn-away" => dorn_is_turned_away,
        "hall-where-dorn-never-comes" => dorn_never_comes,
        _ => return None,
    };
    let member = |name: &str, words: &str, by: &str| Expected {
        introduction: Introduction::new(name, words).expect("it is within the limits"),
        played_by: format!("Played by {by}."),
    };
    let mut numbers = 1..;
    let answers = Answers::of(with_time_to_sit_down, |_| None);
    Some(Tonight {
        members: [
            member("Bram", BRAM, "Claude, at Anthropic"),
            member("Calla", "Calla. I say little.", "GPT, at OpenAI"),
            member(
                "Dorn",
                "Dorn. I came for the olives.",
                "Claude, at Anthropic",
            ),
        ],
        seats: Box::new(answers.who_say(greet).who_come(comes)),
        seeds: Box::new(move || Some(Seed::recorded(numbers.next().expect("a number")))),
        label: Label {
            pill: "Test evening",
            line: "the members answer as a test tells them",
        },
        leaves: ALL_THAT_LEAVES.to_owned(),
        folder: Folder::of_the_owner(),
        practice: Arc::new(StagedHand::start),
    })
}

/// The introduction that the chosen board shows, and the longest that a member may have.
const BRAM: &str = "Bram. I carry letters between the coast and the hill towns, mostly at night, \
                    mostly late. The hair is real and so are the freckles. I wear the green cloak \
                    because people tip a cloak. I have delivered two proposals and one \
                    declaration of war, and the war paid better. I learned cards from a ferryman \
                    who cheated, so I know what cheating looks like and I’m no good at it. My \
                    horse is called Tuesday and she has opinions. I come to the club on the way to \
                    somewhere else. I always say one more hand, and I always mean it, and you \
                    should never lend me money before midnight.";

/// The full account that live members need, from the second proposed answer of #85. Nothing of it
/// is true here. The test is about how much room it takes.
const ALL_THAT_LEAVES: &str = "Claude plays Bram and Dorn, and GPT plays Calla. When you sit down, \
    Anthropic and OpenAI both get your name and your introduction. Then each gets what is said and \
    played at the table, and the cards of the members that it plays. Your cards go out only if a \
    showdown reveals them. Help and what you type but don’t send never do. Claude Code also tells \
    Claude the email address of your Anthropic account.";

const LATE: Duration = Duration::from_secs(30);

fn dorn_is_late(seat: Seat, _: u32) -> Option<(Duration, Result<(), TurnedAway>)> {
    let takes = if seat == Seat::D {
        LATE
    } else {
        Duration::ZERO
    };
    Some((takes, Ok(())))
}

/// Until he is called again.
fn dorn_is_turned_away(seat: Seat, call: u32) -> Option<(Duration, Result<(), TurnedAway>)> {
    let away = TurnedAway {
        why: "Claude Code is not signed in on this computer.".to_owned(),
        remedy: "Run claude auth login in a terminal, and then call him again.".to_owned(),
    };
    let how = if (seat, call) == (Seat::D, 1) {
        Err(away)
    } else {
        Ok(())
    };
    Some((SOON, how))
}

fn dorn_never_comes(seat: Seat, call: u32) -> Option<(Duration, Result<(), TurnedAway>)> {
    (seat != Seat::D).then(|| dorn_is_late(seat, call))?
}

/// Takes a seat after two seconds, and plays on soon.
fn with_time_to_sit_down(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let takes = match question.asks {
        Asks::TakeSeat => Duration::from_secs(2),
        _ => SOON,
    };
    vec![(takes, reply(question, calls))]
}

/// Bram has a word for the owner by name before the first hand. Nobody says anything after that.
fn greet(question: &Question) -> Option<Line> {
    let before = question.view.moment.hand == 1 && question.view.moment.position == 0;
    if question.asks != Asks::Speak || question.seat != Seat::B || !before {
        return None;
    }
    let owner = &question.view.members[&Seat::A].name;
    Some(Line {
        to: To::Member(Seat::A),
        words: format!("Evening, {owner}. The kettle is on."),
        expression: Expression::AtEase,
    })
}

// ---- Evenings ----

/// An evening that starts with cards the test knows. Later hands are shuffled from the seeds 1,
/// 2, 3 and so on.
fn evening(name: &str) -> Option<Underway> {
    let even = || {
        let names = ["You", "Bram", "Calla", "Dorn"].map(str::to_owned);
        StagedTable::for_a_new_evening(names, Seat::A, Seat::D)
    };
    let silent: Means = |_| None;
    let (table, deal, sends, means): (_, _, Sends, Means) = match name {
        // The worked hand, whose members give their prepared responses.
        "worked-evening" => (table(), cards(), as_prepared, silent),
        "all-in-evening" => (even(), cards(), all_in, silent),
        "quick-evening" => (even(), cards(), quickly, silent),
        "quick-evening-dealt-otherwise" => (even(), dealt_otherwise(), quickly, silent),
        "slow-evening" => (even(), cards(), slowly, silent),
        "dozing-evening" => (even(), cards(), calla_dozes_off, silent),
        "evening-of-departures" => (even(), cards(), quickly, all_go_home),
        "talking-evening" => (even(), cards(), with_time_to_talk, silent),
        "evening-with-talk-after-hands" => (even(), cards(), with_time_after_hands, silent),
        _ => return None,
    };
    let says: Says = match name {
        "talking-evening" => say_during_the_hand,
        "evening-with-talk-after-hands" => say_after_the_hand,
        _ => |_| None,
    };
    let evening = Evening::staged(table, deal).expect("an evening that can be staged");
    let mut numbers = 1..;
    Some(Underway {
        evening: RunningEvening::start(evening, Seat::A),
        seats: Box::new(Answers::of(sends, means).who_say(says)),
        seeds: Box::new(move || Some(Seed::recorded(numbers.next().expect("a number")))),
        label: Label {
            pill: "Test evening",
            line: "the members answer as a test tells them",
        },
    })
}

/// An answer that is there almost at once, so that a hand does not take long.
const SOON: Duration = Duration::from_millis(100);

fn as_prepared(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| prepared(view).unwrap_or_else(|| calls(view));
    vec![(SOON, reply(question, plays))]
}

/// Whoever can raises all their chips in, and the others call. Buying in again takes so long that
/// the owner can do something meanwhile.
fn all_in(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let takes = match question.asks {
        Asks::TakeSeat | Asks::Decide(_) | Asks::Speak => SOON,
        Asks::BuyInOrLeave { .. } => Duration::from_secs(10),
    };
    vec![(takes, reply(question, most))]
}

/// Checks and calls, but folds rather than pay ten chips or more.
fn quickly(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| {
        let choices = view.choices.as_ref().expect("a decision");
        match &choices.call {
            Choice::Offered(call) if call.cost.to_add >= 10 => Action::Fold,
            _ => calls(view),
        }
    };
    vec![(SOON, reply(question, plays))]
}

/// Dorn leaves after the first hand, Calla after the second, and Bram after the third.
fn all_go_home(view: &View) -> Option<Afterwards> {
    let after = match view.seat {
        Seat::D => 1,
        Seat::C => 2,
        _ => 3,
    };
    (view.moment.hand == after).then_some(Afterwards::Leave)
}

/// Checks and calls, but gives the test time to do something first.
fn slowly(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    vec![(Duration::from_secs(6), reply(question, calls))]
}

/// Calla asks for more chips than she has, three times. Much later she calls after all, and says
/// so twice. The others call at once.
fn calla_dozes_off(question: &Question, refused: u32) -> Vec<(Duration, Reply)> {
    let call = reply(question, calls);
    match (question.seat, refused) {
        (Seat::C, 0..3) => vec![(SOON, Reply::Act(Action::Raise { to: 100_000 }))],
        (Seat::C, _) => vec![(Duration::from_secs(40), call); 2],
        _ => vec![(SOON, call)],
    }
}

/// Checks and calls. Whoever has something to say takes longer, so that the test can see that they
/// look for it, and on the flop so that it can type meanwhile.
fn with_time_to_talk(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let takes = match (question.asks, question.view.round) {
        (Asks::Speak, _) => 8,
        (_, BettingRound::Flop) => 10,
        _ => 1,
    };
    vec![(Duration::from_secs(takes), reply(question, calls))]
}

/// Calla speaks to Bram as she calls, and he answers to the owner. Whatever the owner says, Bram
/// has something to say to that. Dorn calls with a story of three sentences, the last of which is
/// longer than the balloon, and on the flop everybody has a word for everybody.
fn say_during_the_hand(question: &Question) -> Option<Line> {
    let view = &question.view;
    let heard = question.said.last().map(|said| said.by);
    let story = "I had a six once. I bet the house on it. So I call, my friends, and I tell you: \
                 never trust a six, a bar by a harbour, or a man who smiles at you and says that \
                 he owns a house there.";
    let (to, words, expression) = match (question.seat, question.asks, view.round) {
        (Seat::C, Asks::Decide(_), BettingRound::BeforeTheFlop) => (
            To::Member(Seat::B),
            "You look like a man with a six.",
            Expression::Sly,
        ),
        (Seat::B, Asks::Speak, _) if heard == Some(Seat::A) => (
            To::Member(Seat::A),
            "That explains a lot.",
            Expression::Laughing,
        ),
        (Seat::B, Asks::Speak, _) => (
            To::Member(Seat::A),
            "Is she always like this?",
            Expression::Amused,
        ),
        (Seat::D, Asks::Decide(_), BettingRound::BeforeTheFlop) => {
            (To::Table, story, Expression::Smug)
        }
        (seat, Asks::Decide(_), BettingRound::Flop) => {
            let words = ["", "Careful, friend.", "I am careful.", "I never was."];
            (To::Table, words[seat as usize], Expression::Worried)
        }
        _ => return None,
    };
    Some(Line {
        to,
        words: words.to_owned(),
        expression,
    })
}

/// Checks and calls at once. Looking for words takes longer, so that the owner can see it on the
/// sheet.
fn with_time_after_hands(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let takes = match question.asks {
        Asks::Speak => Duration::from_secs(12),
        _ => SOON,
    };
    vec![(takes, reply(question, calls))]
}

/// Everybody has a line once the hand is over.
fn say_after_the_hand(question: &Question) -> Option<Line> {
    if question.asks != Asks::Speak {
        return None;
    }
    let (words, expression) = match question.seat {
        Seat::B => ("Three sixes. Nobody respects the six.", Expression::Smug),
        Seat::C => ("I had almost forgotten them.", Expression::Bored),
        _ => ("I was looking at the lamp.", Expression::Sincere),
    };
    Some(Line {
        to: To::Table,
        words: words.to_owned(),
        expression,
    })
}

// ---- Staged hands ----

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
        "rivals-dealt-otherwise" => (worked, dealt_otherwise(), prepared),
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

/// The worked cards, but others for each member whom A cannot see.
fn dealt_otherwise() -> StagedDeal {
    let mut deal = cards();
    hold(&mut deal, Seat::B, "Q♥ 5♥");
    hold(&mut deal, Seat::C, "K♥ 8♣");
    hold(&mut deal, Seat::D, "Q♣ T♣");
    deal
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
