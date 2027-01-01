//! The Side Pot, from the club's hall on. The club draws who comes tonight, one member for each seat,
//! and the owner can ask somebody else until they sit down. An official client of their own plays
//! each of the three.
//!
//! The owner starts it without anything after its name. Two commands beside that sign the club in and
//! confirm that no charges are allowed. The clients start this program too, as `launch` and `seat`.

mod draw;
#[cfg(test)]
mod tests;
mod together;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use bevy::app::AppExit;
use live_seats::{
    Client, Clients, Company, Launch, LiveSeats, Member, Official, Rooms, Step, played_by,
};
use poker_files::Folder;
use poker_members::{CLUB, Character, Club};
use poker_unfolded::{Seat, Seed};
use poker_window::{Expected, Label, Notice, Portrait, Portraits, Reach, Tonight, run_evening};
use running_evening::{Expression, Introduction, Who};

use crate::draw::{Draw, who_comes};

const USAGE: &str = "\
usage: the-side-pot
       the-side-pot sign-in claude|codex
       the-side-pot confirm-no-charges claude|codex

Opens an evening at The Side Pot. The club has drawn three of its members, one for each seat, and
you can ask others to come instead until you sit down. Claude Code plays whoever sits beside you, and
Codex whoever sits across from you, on your own subscriptions.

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
    match run_evening(tonight(folder, Arc::new(clients), CLUB, chance)) {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

/// An evening with members of this club, played by these clients. `chance` draws who comes, and what
/// stands open between them.
fn tonight(folder: Folder, clients: Arc<dyn Clients>, club: Club, chance: u64) -> Tonight {
    let rooms = Rooms {
        data: folder.path().to_owned(),
        evening: evening_record::now()
            .strftime("%Y-%m-%d-%H%M%S")
            .to_string(),
    };
    let by_seat = [0, 1, 2].map(|at| (PLAYED[at], club.seats[at]));
    let members = by_seat.map(|((seat, client), there)| {
        let members = there.iter().map(|it| member(it, client));
        (seat, members.collect())
    });
    let expected = by_seat.map(|((_, client), there)| {
        let expected = there.iter().map(|it| Expected {
            introduction: Introduction::new(it.name, it.introduction.trim())
                .expect("the members\u{2019} own tests hold it to the limits"),
            played_by: played_by(client).to_owned(),
            portraits: Some(portraits(it)),
            frame: it.frame,
        });
        expected.collect()
    });
    let draw = Draw::new(folder.clone(), club, chance);
    let company = company(club, Arc::clone(&draw));
    let draws = Arc::clone(&draw);
    let counts = folder.clone();
    Tonight {
        members: expected,
        seats: Box::new(LiveSeats::new(rooms, members.into(), company, clients)),
        seeds: Box::new(|| Seed::fresh().ok()),
        notice: Box::new(move |lineup| notice(who_comes(club, lineup))),
        folder: Some(folder),
        draws: Box::new(move || {
            let (lineup, wall) = draws.draws_lineup();
            (lineup, Some(wall))
        }),
        sits_down: Box::new(move |lineup| draw.sits_down(lineup)),
        first_hand: Some(Box::new(move |played| {
            together::count(&counts, club, played)
        })),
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

/// What each member of this club is told of whoever sits there with them.
fn company(club: Club, draw: Arc<Draw>) -> Company {
    let of = move |(seat, place): Who| {
        let at = PLAYED.iter().position(|(it, _)| *it == seat)?;
        club.seats[at].get(place)
    };
    Arc::new(move |who, others| {
        let others: Vec<&Character> = others.iter().filter_map(|it| of(*it)).collect();
        of(who).map_or_else(String::new, |it| club.company(it, &others, draw.matters()))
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
    let convert = |it: poker_members::Portrait| {
        let reach = match it.reach {
            poker_members::Reach::Right => Reach::Right,
            poker_members::Reach::Left => Reach::Left,
        };
        Portrait::reaching(it.bytes, reach)
    };
    Portraits {
        at_ease: convert(theirs.at_ease),
        thinking: convert(theirs.thinking),
        dozed_off: convert(theirs.dozed_off),
        others: theirs
            .others
            .into_iter()
            .map(|(face, picture)| (face, convert(picture)))
            .collect(),
        sincere_toward_table: theirs.sincere_toward_table.map(convert),
        balloon_further: theirs.balloon_further,
    }
}
