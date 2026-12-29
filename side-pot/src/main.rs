//! The Side Pot, from the club's hall on. Lucian sits at the owner's left, Hedvig across from them
//! and Casimir at their right, each played by an official client of their own.
//!
//! The owner starts it without anything after its name. Two commands beside that sign the club in and
//! confirm that no charges are allowed. The clients start this program too, as `launch` and `seat`.

mod matters;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use bevy::app::AppExit;
use live_seats::{
    Client, Clients, Company, Launch, LiveSeats, Member, Official, Rooms, Step, played_by,
};
use poker_files::Folder;
use poker_members::{AT_THE_FIRST_TABLE, Character};
use poker_unfolded::{Seat, Seed};
use poker_window::{Expected, Label, Lineup, Notice, Portraits, Tonight, run_evening};
use running_evening::{Expression, Introduction, Who};
use staged_hand::StagedHand;

use crate::matters::Matters;

const USAGE: &str = "\
usage: the-side-pot
       the-side-pot sign-in claude|codex
       the-side-pot confirm-no-charges claude|codex

Opens an evening at The Side Pot with Lucian, Hedvig and Casimir. Claude Code plays Lucian and
Casimir, and Codex plays Hedvig, on your own subscriptions.

Do both of these once for each client before your first evening:
  sign-in             signs the club in with your subscription
  confirm-no-charges  notes that your account allows no charges past your plan

F11 changes between the full screen and a window with a title bar.";

/// The seats clockwise from the owner's left, and the client that plays whoever takes each of them.
const PLAYED: [(Seat, Client); 3] = [
    (Seat::B, Client::ClaudeCode),
    (Seat::C, Client::Codex),
    (Seat::D, Client::ClaudeCode),
];

/// All that leaves this computer, after the sentence on who plays whom. `live-seats/tests/clients.rs`
/// keeps what a model was really told, and this was compared with it on 29 December 2026 for the two
/// pinned versions.
const LEAVES: &str = "\
    When you sit down, Anthropic and OpenAI \
    both get your name and your introduction. Then each gets what is said and played at the table, \
    the cards and the character of the members that it plays, and what these know of the other \
    members. Your cards go out only if a showdown reveals them. Help and what you type but \
    don\u{2019}t send never do. Claude Code also tells Claude the email address of your Anthropic \
    account. Both programs tell their model the date, some facts about this computer such as its \
    system or time zone, and the folder they run in, whose path has your user name here.";

/// Everybody who takes a seat, by that seat and their place among those who take it.
type Cast = BTreeMap<Who, &'static Character>;

/// Seats everybody of the club, given clockwise from the owner's left. The first of each seat comes
/// tonight, until the owner asks somebody else.
fn cast(club: [&[&'static Character]; 3]) -> Cast {
    let seats = PLAYED.iter().zip(club);
    let everybody = seats.flat_map(|((seat, _), there)| {
        let there = there.iter().enumerate();
        there.map(|(place, it)| ((*seat, place), *it))
    });
    everybody.collect()
}

/// Whoever comes in this lineup, clockwise from the owner's left.
fn who_comes(cast: &Cast, lineup: Lineup) -> [&'static Character; 3] {
    [0, 1, 2].map(|at| cast[&(PLAYED[at].0, lineup[at])])
}

fn main() -> ExitCode {
    let mut arguments = std::env::args();
    let called = arguments
        .next()
        .unwrap_or_else(|| "the-side-pot".to_owned());
    let arguments: Vec<String> = arguments.collect();
    let Some(folder) = Folder::of_the_owner() else {
        return refuses("this computer names no home folder for the club to keep things in");
    };
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let done = match words[..] {
        [] => return opens(folder, called),
        ["launch", how, file] => match Launch::start_named(how) {
            Some(start) => program().and_then(|program| {
                live_seats::launch(Path::new(file), start, &program, folder.path())
            }),
            None => Err(USAGE.to_owned()),
        },
        ["seat", file] => live_seats::serve(Path::new(file)),
        [step, client] => match (Step::named(step), Client::named(client)) {
            (Some(step), Some(client)) => match step.take(client, folder.path(), &called) {
                Ok(said) => {
                    println!("{said}");
                    Ok(())
                }
                Err(why) => Err(format!("{} {}", why.why, why.remedy)),
            },
            _ => Err(USAGE.to_owned()),
        },
        _ => Err(USAGE.to_owned()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::from(2)
        }
    }
}

fn refuses(why: &str) -> ExitCode {
    eprintln!("the-side-pot: {why}");
    ExitCode::FAILURE
}

fn program() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|error| format!("this program cannot be found: {error}"))
}

/// Opens the window in the hall, and plays until the owner leaves.
fn opens(folder: Folder, called: String) -> ExitCode {
    let program = match program() {
        Ok(program) => program,
        Err(why) => return refuses(&why),
    };
    let chance = match Seed::fresh() {
        Ok(seed) => seed.number(),
        Err(why) => return refuses(&why.to_string()),
    };
    let clients = Official::new(folder.path(), program, called);
    let [left, across, right] = &AT_THE_FIRST_TABLE;
    let club = cast([&[left], &[across], &[right]]);
    match run_evening(tonight(folder, Arc::new(clients), club, chance)) {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

/// An evening with members of this cast, played by these clients. `chance` draws what stands open
/// between those who come.
fn tonight(folder: Folder, clients: Arc<dyn Clients>, cast: Cast, chance: u64) -> Tonight {
    let rooms = Rooms {
        data: folder.path().to_owned(),
        evening: evening_record::now()
            .strftime("%Y-%m-%d-%H%M%S")
            .to_string(),
    };
    let there = |seat: Seat| {
        let there = cast.range((seat, 0)..=(seat, usize::MAX));
        there.map(|(_, it)| *it)
    };
    let members = PLAYED.map(|(seat, client)| {
        let members = there(seat).map(|it| member(it, client));
        (seat, members.collect())
    });
    let expected = PLAYED.map(|(seat, client)| {
        let expected = there(seat).map(|it| Expected {
            introduction: Introduction::new(it.name, it.introduction.trim())
                .expect("the members\u{2019} own tests hold it to the limits"),
            played_by: played_by(client).to_owned(),
            portraits: Some(portraits(it)),
        });
        expected.collect()
    });
    let matters = Arc::new(Matters::new(folder.clone(), chance));
    let company = company(cast.clone(), Arc::clone(&matters));
    let comes = cast.clone();
    Tonight {
        members: expected,
        seats: Box::new(LiveSeats::new(rooms, members.into(), company, clients)),
        seeds: Box::new(|| Seed::fresh().ok()),
        notice: Box::new(move |lineup| notice(who_comes(&cast, lineup))),
        folder: Some(folder),
        practice: Arc::new(StagedHand::start),
        sits_down: Box::new(move |lineup| matters.draw(&who_comes(&comes, lineup))),
    }
}

/// What the window says of an evening with these three, who are played as [`PLAYED`] tells.
fn notice(there: [&Character; 3]) -> Notice {
    let played_by = |client: Client| {
        let theirs = PLAYED.iter().zip(there);
        let theirs = theirs.filter(|((_, by), _)| *by == client);
        let names: Vec<&str> = theirs.map(|(_, it)| it.name).collect();
        names.join(" and ")
    };
    let (claude, gpt) = (played_by(Client::ClaudeCode), played_by(Client::Codex));
    let who_plays = format!("Claude plays {claude}, and GPT plays {gpt}");
    Notice {
        leaves: format!("{who_plays}. {LEAVES}"),
        label: Label {
            pill: "Live members",
            line: who_plays.into(),
        },
    }
}

/// What each member of this cast is told of whoever sits there with them.
fn company(cast: Cast, matters: Arc<Matters>) -> Company {
    Arc::new(move |who, others| {
        let others = others.iter().filter_map(|it| cast.get(it).copied());
        let others: Vec<&Character> = others.collect();
        let member = cast.get(&who);
        member.map_or_else(String::new, |it| it.company(&others, matters.tonight()))
    })
}

fn member(it: &Character, client: Client) -> Member {
    let others = it.portraits.others.iter().map(|(face, _)| *face);
    Member {
        name: it.name.to_owned(),
        client,
        brief: it.brief(),
        faces: std::iter::once(Expression::AtEase).chain(others).collect(),
    }
}

fn portraits(of: &Character) -> Portraits {
    let theirs = &of.portraits;
    Portraits {
        at_ease: theirs.at_ease,
        thinking: theirs.thinking,
        dozed_off: theirs.dozed_off,
        others: theirs.others.into(),
    }
}
