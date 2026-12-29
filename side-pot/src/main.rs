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
use poker_window::{Expected, Label, Portraits, Tonight, run_evening};
use running_evening::{Expression, Introduction};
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

/// Where each of the members sits, and the client that plays them all evening.
const PLAYED: [(Seat, Client); 3] = [
    (Seat::B, Client::ClaudeCode),
    (Seat::C, Client::Codex),
    (Seat::D, Client::ClaudeCode),
];

/// All that leaves this computer. `live-seats/tests/clients.rs` keeps what a model was really told,
/// and this was compared with it on 29 December 2026 for the two pinned versions.
const LEAVES: &str = "\
    Claude plays Lucian and Casimir, and GPT plays Hedvig. When you sit down, Anthropic and OpenAI \
    both get your name and your introduction. Then each gets what is said and played at the table, \
    the cards and the character of the members that it plays, and what these know of the other \
    members. Your cards go out only if a showdown reveals them. Help and what you type but \
    don\u{2019}t send never do. Claude Code also tells Claude the email address of your Anthropic \
    account. Both programs tell their model the date, some facts about this computer such as its \
    system or time zone, and the folder they run in, whose path has your user name here.";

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
    match run_evening(tonight(folder, Arc::new(clients), chance)) {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

/// An evening whose members are played by these clients. `chance` draws what stands open between them.
fn tonight(folder: Folder, clients: Arc<dyn Clients>, chance: u64) -> Tonight {
    let rooms = Rooms {
        data: folder.path().to_owned(),
        evening: evening_record::now()
            .strftime("%Y-%m-%d-%H%M%S")
            .to_string(),
    };
    let seated = [0, 1, 2].map(|at| (PLAYED[at], &AT_THE_FIRST_TABLE[at]));
    let members = seated.map(|((seat, client), it)| (seat, member(it, client)));
    let expected = seated.map(|((_, client), it)| Expected {
        introduction: Introduction::new(it.name, it.introduction.trim())
            .expect("the members\u{2019} own tests hold it to the limits"),
        played_by: played_by(client).to_owned(),
        portraits: Some(portraits(it)),
    });
    let matters = Arc::new(Matters::new(folder.clone(), chance));
    let there = seated.map(|((seat, _), it)| (seat, it));
    let company = company(there.into(), Arc::clone(&matters));
    Tonight {
        members: expected,
        seats: Box::new(LiveSeats::new(rooms, members.into(), company, clients)),
        seeds: Box::new(|| Seed::fresh().ok()),
        label: Label {
            pill: "Live members",
            line: "Claude plays Lucian and Casimir, and GPT plays Hedvig",
        },
        leaves: LEAVES.to_owned(),
        folder: Some(folder),
        practice: Arc::new(StagedHand::start),
        sits_down: Box::new(move || matters.draw()),
    }
}

/// What each of these members is told of whoever sits there with them.
fn company(there: BTreeMap<Seat, &'static Character>, matters: Arc<Matters>) -> Company {
    Arc::new(move |seat, others| {
        let others = others.iter().filter_map(|it| there.get(it).copied());
        let others: Vec<&Character> = others.collect();
        let member = there.get(&seat);
        member.map_or_else(String::new, |it| it.company(&others, matters.tonight()))
    })
}

fn member(it: &Character, client: Client) -> Member {
    let others = pictures(it).others.iter().map(|(face, _)| *face);
    Member {
        name: it.name.to_owned(),
        client,
        brief: it.brief(),
        faces: std::iter::once(Expression::AtEase).chain(others).collect(),
    }
}

/// The portraits of somebody who comes.
fn pictures(it: &Character) -> &poker_members::Portraits {
    let portraits = it.portraits.as_ref();
    portraits.expect("nobody comes before all their faces are drawn")
}

fn portraits(of: &Character) -> Portraits {
    let theirs = pictures(of);
    Portraits {
        at_ease: theirs.at_ease,
        thinking: theirs.thinking,
        dozed_off: theirs.dozed_off,
        others: theirs.others.into(),
    }
}
