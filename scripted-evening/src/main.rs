//! An evening against three members who play by a script, from the club's hall on. Nothing of it
//! leaves the computer.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use bevy::app::AppExit;
use poker_files::Folder;
use poker_unfolded::{NoFreshSeed, Seat, Seed};
use poker_window::{Expected, Label, Opens, Options, Tonight, run_evening};
use running_evening::Introduction;
use scripted_members::{Arrives, ScriptedMembers};
use staged_hand::StagedHand;

const USAGE: &str = "scripted-evening [--bram HOW] [--calla HOW] [--dorn HOW]";

const OPENS: &str = "Opens an evening at The Side Pot against three scripted members. Nobody live \
                     plays, and what they say was written beforehand.

HOW says how a member comes to the club:
  now     at once, as Bram and Calla do unless told otherwise
  late    after twenty seconds, as Dorn does unless told otherwise
  again   only once you have called them again
  never   not at all, so that they can't come after two minutes
";

/// How long the others wait for somebody who is late.
const LATE: Duration = Duration::from_secs(20);

/// What they tell of themselves. Bram's is the one that the chosen board shows. The others were
/// written for this evening and are nobody's voice.
const INTRODUCTIONS: [(&str, &str); 3] = [
    (
        "Bram",
        "Bram. I carry letters between the coast and the hill towns, mostly at night, mostly \
         late. The hair is real and so are the freckles. I wear the green cloak because people tip \
         a cloak. I have delivered two proposals and one declaration of war, and the war paid \
         better. I learned cards from a ferryman who cheated, so I know what cheating looks like \
         and I’m no good at it. My horse is called Tuesday and she has opinions. I come to the \
         club on the way to somewhere else. I always say one more hand, and I always mean it, and \
         you should never lend me money before midnight.",
    ),
    (
        "Calla",
        "Calla. I write letters for people who can’t find the words, and I keep the best ones for \
         myself. Black hair, one gold earring. The other is with somebody who still owes me an \
         answer. The teal scarf was a present, and no, I won’t say from whom. I play cards because \
         it’s the only conversation where everybody admits they’re lying. I’m told that I look \
         half asleep. Please go on thinking so.",
    ),
    (
        "Dorn",
        "Dorn. I kept a lighthouse for eleven years, and then I came ashore to find out what I \
         had been warning everybody about. Fair hair, a beard to match, a wine-red coat with a \
         collar that was in fashion once. The chain is brass. I laugh easily and I count \
         everything. I come for the olives and stay for the company, in that order.",
    ),
];

const LEAVES: &str = "Nothing. A script on this computer plays Bram, Calla and Dorn, and what they \
                      say was written beforehand. Your name and your introduction are kept in a \
                      private file here, and nobody else gets them.";

fn main() -> AppExit {
    let (arrives, others) = arrivals(std::env::args().skip(1));
    let options = match Options::parse(USAGE, OPENS, others.into_iter()) {
        Ok(options) => options,
        Err(usage) => {
            eprintln!("{usage}");
            return AppExit::from_code(2);
        }
    };
    match tonight(arrives) {
        Ok(tonight) => run_evening(options, Opens::InTheHall(Box::new(tonight))),
        Err(error) => {
            eprintln!("scripted-evening: {error}");
            AppExit::error()
        }
    }
}

/// How each member comes, and the arguments that are left. The window's own options refuse those
/// that they don't know.
fn arrivals(mut arguments: impl Iterator<Item = String>) -> (BTreeMap<Seat, Arrives>, Vec<String>) {
    let mut arrives = BTreeMap::from([(Seat::D, Arrives::After(LATE))]);
    let mut others = Vec::new();
    while let Some(argument) = arguments.next() {
        let seat = match argument.as_str() {
            "--bram" => Seat::B,
            "--calla" => Seat::C,
            "--dorn" => Seat::D,
            _ => {
                others.push(argument);
                continue;
            }
        };
        let how = match arguments.next().as_deref() {
            Some("now") => Arrives::AtOnce,
            Some("late") => Arrives::After(LATE),
            Some("again") => Arrives::WhenCalledAgain,
            Some("never") => Arrives::Never,
            _ => {
                others.push(argument);
                continue;
            }
        };
        arrives.insert(seat, how);
    }
    (arrives, others)
}

/// Every seed is drawn when it is needed, so no two evenings are the same.
fn tonight(arrives: BTreeMap<Seat, Arrives>) -> Result<Tonight, NoFreshSeed> {
    let members = INTRODUCTIONS.map(|(name, words)| Expected {
        introduction: Introduction::new(name, words).expect("it is within the limits"),
        played_by: "Played by a script.".to_owned(),
    });
    let members_by_script = ScriptedMembers::new(Seed::fresh()?.number()).arriving(arrives);
    Ok(Tonight {
        members,
        seats: Box::new(members_by_script),
        seeds: Box::new(|| Seed::fresh().ok()),
        label: Label {
            pill: "Scripted members",
            line: "Bram, Calla and Dorn play and talk by a script",
        },
        leaves: LEAVES.to_owned(),
        folder: Folder::of_the_owner(),
        practice: Arc::new(StagedHand::start),
    })
}
