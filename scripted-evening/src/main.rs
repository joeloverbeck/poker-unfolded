//! An evening against three members who play by a script, from the club's hall on. Nothing of it
//! leaves the computer.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use bevy::app::AppExit;
use poker_files::Folder;
use poker_unfolded::{NoFreshSeed, Seat, Seed};
use poker_window::{Expected, Label, Notice, Tonight, no_options, run_evening};
use running_evening::Introduction;
use scripted_members::{Arrives, Dozes, ScriptedMembers};
use staged_hand::StagedHand;

const USAGE: &str = "scripted-evening [--bram HOW] [--calla HOW] [--dorn HOW]";

const OPENS: &str = "Opens an evening at The Side Pot against three scripted members. Nobody live \
                     plays, and what they say was written beforehand.

HOW says how a member comes to the club, how they doze off there, or each of them if the option
is given twice:
  now     at once, as Bram and Calla do unless told otherwise
  late    after twenty seconds, as Dorn does unless told otherwise
  again   only once you have called them again
  never   not at all, so that they can't come after two minutes
  dozes   their session ends over their second decision, and Wake brings them back
  fresh   the same, but the first Wake fails and says why, and the second brings a fresh session
  gone    their session ends after a hand, and nothing wakes them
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
                      say was written beforehand. Your name, your introduction and a record of \
                      the evening are kept in private files here, and nobody else gets them.";

fn main() -> AppExit {
    let (ways, others) = ways(std::env::args().skip(1));
    if let Err(usage) = no_options(USAGE, OPENS, others.into_iter()) {
        eprintln!("{usage}");
        return AppExit::from_code(2);
    }
    match tonight(ways) {
        Ok(tonight) => run_evening(tonight),
        Err(error) => {
            eprintln!("scripted-evening: {error}");
            AppExit::error()
        }
    }
}

/// How each member comes to the club, and how they doze off there.
struct Ways {
    arrives: BTreeMap<Seat, Arrives>,
    dozes: BTreeMap<Seat, Dozes>,
}

/// What the options say, and the arguments that are left, which are refused.
fn ways(mut arguments: impl Iterator<Item = String>) -> (Ways, Vec<String>) {
    let mut arrives = BTreeMap::from([(Seat::D, Arrives::After(LATE))]);
    let mut dozes = BTreeMap::new();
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
        match arguments.next().as_deref() {
            Some("now") => drop(arrives.insert(seat, Arrives::AtOnce)),
            Some("late") => drop(arrives.insert(seat, Arrives::After(LATE))),
            Some("again") => drop(arrives.insert(seat, Arrives::WhenCalledAgain)),
            Some("never") => drop(arrives.insert(seat, Arrives::Never)),
            Some("dozes") => drop(dozes.insert(seat, Dozes::UntilWoken)),
            Some("fresh") => drop(dozes.insert(seat, Dozes::UntilAFreshSession)),
            Some("gone") => drop(dozes.insert(seat, Dozes::ForGood)),
            _ => others.push(argument),
        }
    }
    (Ways { arrives, dozes }, others)
}

/// Every seed is drawn when it is needed, so no two evenings are the same.
fn tonight(ways: Ways) -> Result<Tonight, NoFreshSeed> {
    let members = INTRODUCTIONS.map(|(name, words)| {
        vec![Expected {
            introduction: Introduction::new(name, words).expect("it is within the limits"),
            played_by: "Played by a script.".to_owned(),
            portraits: None,
        }]
    });
    let members_by_script = ScriptedMembers::new(Seed::fresh()?.number());
    let members_by_script = members_by_script.arriving(ways.arrives).dozing(ways.dozes);
    Ok(Tonight {
        members,
        seats: Box::new(members_by_script),
        seeds: Box::new(|| Seed::fresh().ok()),
        // Each seat has one member, so there is one lineup.
        notice: Box::new(|_| Notice {
            leaves: LEAVES.to_owned(),
            label: Label {
                pill: "Scripted members",
                line: "Bram, Calla and Dorn play and talk by a script".into(),
            },
        }),
        folder: Folder::of_the_owner(),
        practice: Arc::new(StagedHand::start),
        draws: Box::new(|| [0; 3]),
        // Nothing is noted of an evening with scripted members.
        sits_down: Box::new(|_| ()),
    })
}
