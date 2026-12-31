//! The owner's count of evenings together. Only the wall reads it. One complete line per
//! member, with tabs between their name, the count and the time of the last evening.

use std::collections::BTreeMap;
use std::fmt::Write;

use evening_record::DateTime;
use poker_files::Folder;
use poker_members::Club;
use poker_window::PLACES;

#[derive(Clone, Copy)]
struct Visits {
    count: u32,
    last: DateTime,
}

fn read(folder: &Folder, club: Club) -> BTreeMap<&'static str, Visits> {
    let mut visits = BTreeMap::new();
    let Ok(Some(text)) = folder.evenings_together() else {
        return visits;
    };
    for line in text.split_inclusive('\n') {
        let Some(line) = line.strip_suffix('\n') else {
            continue;
        };
        let Some((name, rest)) = line.split_once('\t') else {
            continue;
        };
        let Some((count, when)) = rest.split_once('\t') else {
            continue;
        };
        if let Some(member) = club.seats.into_iter().flatten().find(|it| it.name == name)
            && let Ok(count @ 1..) = count.parse()
            && let Ok(last) = when.parse::<DateTime>()
            && last.to_string() == when
        {
            visits.insert(member.name, Visits { count, last });
        }
    }
    visits
}

/// The list for a seat is in joining order. Keep each member's place in that list even as
/// their portrait moves, so their page, client and place at the table all name the same person.
pub fn rows(folder: &Folder, club: Club) -> [Vec<(usize, u32)>; 3] {
    let visits = read(folder, club);
    club.seats.map(|members| {
        let mut row: Vec<_> = (0..members.len()).rev().collect();
        row.sort_by_key(|&i| visits.get(members[i].name).map(|it| it.last));
        row.into_iter()
            .take(PLACES)
            .map(|i| {
                let count = visits.get(members[i].name).map_or(0, |it| it.count);
                (i, count)
            })
            .collect()
    })
}

pub fn count(folder: &Folder, club: Club, played: &[&str]) {
    let mut visits = read(folder, club);
    let last = evening_record::now();
    for &name in played {
        let count = visits.get(name).map_or(1, |it| it.count.saturating_add(1));
        visits.insert(name, Visits { count, last });
    }
    let mut text = String::new();
    for (name, Visits { count, last }) in visits {
        writeln!(text, "{name}\t{count}\t{last}").expect("writing to a string");
    }
    let _ = folder.keep_evenings_together(&text);
}
