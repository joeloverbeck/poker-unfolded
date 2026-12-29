//! Who comes, and what stands open between them. Issue #154: "never the lineup of the owner's last
//! evening", and "each with the same chance". Issue #149: a note on that evening remembers the matters.

use super::*;

/// How often each lineup comes in this club, in the order of [`LINEUPS`], over so many numbers.
fn how_often(club: &TempDir, chances: u64) -> [u32; 4] {
    let mut often = [0; 4];
    for chance in 1..=chances {
        let drawn = Draw::new(Folder::at(club.path()), CLUB, chance).lineup();
        let which = LINEUPS.iter().position(|it| places(*it) == drawn);
        often[which.expect("one of the four")] += 1;
    }
    often
}

/// What was noted before the note said who came: the matters of Lucian, Hedvig and Casimir.
fn a_note_of_old() -> String {
    let matters = [
        ("Lucian", "Hedvig"),
        ("Lucian", "Casimir"),
        ("Hedvig", "Casimir"),
    ];
    let lines = matters.map(|(one, other)| {
        let matter = past(one, other).expect("a past").matters()[0].name;
        format!("{one} and {other}: {matter}\n")
    });
    lines.concat()
}

/// The matters in the note of this club, by their pairs.
fn noted(club: &TempDir) -> BTreeMap<String, String> {
    let note = Folder::at(club.path()).last_evening_note();
    let note = note.expect("it can be read").expect("a note");
    let lines = note.lines().filter_map(|it| it.split_once(": "));
    let matters = lines.filter(|(of, _)| *of != "Last evening");
    let matters = matters.map(|(of, matter)| (of.to_owned(), matter.to_owned()));
    matters.collect()
}

fn writes(club: &TempDir, note: &[u8]) {
    fs::write(Folder::at(club.path()).last_evening_note_file(), note).expect("a note");
}

/// "The club draws among all lineups but the last one, each with the same chance." "Over many seeds
/// the last lineup never comes and each of the others does."
#[test]
fn every_lineup_but_the_last_has_the_same_chance() {
    for (index, last) in LINEUPS.into_iter().enumerate() {
        let often = how_often(&a_club_after(last), 3_000);
        for (other, times) in often.into_iter().enumerate() {
            // Each of the three is due a thousand times. By chance alone hardly any is off by a
            // tenth, which would be four times its spread of 26.
            let due = if other == index { 0..1 } else { 900..1_100 };
            assert!(due.contains(&times), "after {last:?}: {often:?}");
        }
    }
}

/// "Until it names a lineup, the last one is Lucian, Hedvig and Casimir. So the first evening brings
/// at least one of the two. A note from before this ticket counts as one without a lineup and keeps
/// its matters."
#[test]
fn the_first_evening_brings_somebody_new() {
    let of_old = a_club();
    writes(&of_old, a_note_of_old().as_bytes());
    for club in [&a_club(), &of_old] {
        let [the_three, others @ ..] = how_often(club, 100);
        assert_eq!(the_three, 0);
        assert!(others.iter().all(|it| *it > 0), "{others:?}");
    }
    let before = noted(&of_old);
    assert_eq!(before.len(), 3);
    let draw = Draw::new(Folder::at(of_old.path()), CLUB, 1);
    draw.sits_down(places(["Petronella", "Hedvig", "Casimir"]));
    let after = noted(&of_old);
    assert_eq!(after.len(), 5, "two pairs met for the first time");
    for (pair, matter) in &before {
        let met = pair == "Hedvig and Casimir";
        assert_eq!(after[pair] == *matter, !met, "{pair}");
    }
}

/// "If the note is cut short, holds something else or names somebody whom the club doesn't know, the
/// club draws from all lineups".
#[test]
fn after_a_damaged_note_every_lineup_can_come() {
    let club = a_club_after(LINEUPS[0]);
    Draw::new(Folder::at(club.path()), CLUB, 1).sits_down(places(LINEUPS[3]));
    let whole = Folder::at(club.path()).last_evening_note();
    let whole = whole.unwrap().unwrap();
    assert_eq!(how_often(&club, 100)[3], 0, "this one is whole");
    let mut damaged: Vec<(String, Vec<u8>)> = (0..whole.len())
        .map(|cut| (format!("cut at {cut}"), whole.as_bytes()[..cut].to_vec()))
        .collect();
    let old = a_note_of_old();
    let one_line = old.split_inclusive('\n').next().expect("a line");
    for (what, note) in [
        ("something else", "To buy: olives, ink.\n".to_owned()),
        ("a line too many", format!("{whole}To buy: olives, ink.\n")),
        (
            "two evenings",
            format!("{whole}{}\n", whole.lines().last().unwrap()),
        ),
        (
            "a stranger",
            whole.replace("Last evening: Petronella", "Last evening: Theodora"),
        ),
        (
            "a stranger's past",
            whole.replacen("Petronella", "Theodora", 1),
        ),
        (
            "two who share a seat",
            "Last evening: Lucian, Petronella and Caldra\n".to_owned(),
        ),
        ("one of old, cut short", one_line.to_owned()),
        ("one of old, in its last line", old.trim_end().to_owned()),
    ] {
        damaged.push((what.to_owned(), note.into_bytes()));
    }
    damaged.push(("no text".to_owned(), vec![0xff, 0xfe, 0x00]));
    for (what, note) in damaged {
        writes(&club, &note);
        let often = how_often(&club, 40);
        assert!(often.iter().all(|it| *it > 0), "{what}: {often:?}");
    }
    let file = Folder::at(club.path()).last_evening_note_file();
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    assert!(how_often(&club, 40).iter().all(|it| *it > 0));
}

/// "One matter is drawn for each pair, by the source of chance that the deck uses. It is never the
/// one that this pair had when they last sat together", also where others came in between.
#[test]
fn whoever_meets_again_has_another_matter_however_long_ago_it_was() {
    let club = a_club();
    let mut last: BTreeMap<[&str; 2], &str> = BTreeMap::new();
    // Who had which matter last, and which came next.
    let mut came: BTreeSet<([&str; 2], &str, &str)> = BTreeSet::new();
    let mut before = places(LINEUPS[0]);
    for chance in 1..=200 {
        let draw = Draw::new(Folder::at(club.path()), CLUB, chance);
        let lineup = draw.lineup();
        assert_ne!(lineup, before, "evening {chance}");
        before = lineup;
        assert!(draw.matters().is_empty(), "nothing is drawn yet");
        draw.sits_down(lineup);
        assert_eq!(draw.matters().len(), 3);
        for matter in draw.matters() {
            if let Some(of_old) = last.insert(matter.between, matter.name) {
                came.insert((matter.between, of_old, matter.name));
            }
        }
    }
    assert_eq!(last.len(), 8, "everybody has met whom they can meet");
    for [one, other] in last.into_keys() {
        let all = past(one, other).expect("a past").matters();
        for (last, now) in all
            .iter()
            .flat_map(|it| all.iter().map(move |now| (it, now)))
        {
            let can = came.contains(&([one, other], last.name, now.name));
            assert_eq!(can, last.name != now.name, "{now:?} after {last:?}");
        }
    }
}

/// Neither draw says anything of the other: whoever comes, each matter of theirs can.
#[test]
fn who_comes_says_nothing_of_the_matters() {
    let mut came = BTreeSet::new();
    for chance in 1..=200 {
        let club = a_club();
        let draw = Draw::new(Folder::at(club.path()), CLUB, chance);
        let lineup = draw.lineup();
        draw.sits_down(lineup);
        came.extend(
            draw.matters()
                .iter()
                .map(|it| (lineup, it.between, it.name)),
        );
    }
    for names in &LINEUPS[1..] {
        for (one, other) in [(0, 1), (0, 2), (1, 2)] {
            let between = [names[one], names[other]];
            for matter in past(between[0], between[1]).expect("a past").matters() {
                let it = (places(*names), between, matter.name);
                assert!(came.contains(&it), "{names:?}: {matter:?}");
            }
        }
    }
}

/// "The last lineup is the one that the owner last sat down with, whether it was drawn or arranged.
/// The owner can arrange it again on purpose." "The private note now also holds who sat down."
#[test]
fn the_last_lineup_is_the_one_that_the_owner_sat_down_with() {
    let last = ["Petronella", "Hedvig", "Caldra"];
    let club = a_club_after(last);
    let drawn = ["Lucian", "Hedvig", "Casimir"];
    let mut owner = opens(an_evening(&club, chance_of(&club, drawn)));
    owner.waits_until_it_says("Everybody is here");
    assert_eq!(owner.on_the_list(), drawn);
    for page in ["first page", "third page"] {
        owner.window.click(page);
        owner.window.click("second face");
        owner.window.click("ask tonight");
    }
    owner.window.click("your page");
    assert_eq!(owner.on_the_list(), last, "the owner may have them again");
    owner.sits_down();
    let note = owner.note().expect("a note");
    assert!(note.ends_with("\nLast evening: Petronella, Hedvig and Caldra\n"));
    drop(owner);
    assert_eq!(how_often(&club, 100)[3], 0);

    // The next one is as it was drawn.
    let mut owner = opens(an_evening(&club, chance_of(&club, drawn)));
    owner.sits_down();
    let note = owner.note().expect("a note");
    assert!(note.ends_with("\nLast evening: Lucian, Hedvig and Casimir\n"));
    drop(owner);
    let often = how_often(&club, 100);
    assert!(often[0] == 0 && often[3] > 0, "{often:?}");
}

/// The matters that the note holds are those that the sessions were told of, as soon as the owner sits
/// down. "It holds no line, no card and no result".
#[test]
fn the_note_holds_what_the_members_were_told_and_nothing_else() {
    let club = a_club();
    let mut matters: BTreeMap<[&str; 2], &str> = BTreeMap::new();
    for chance in 1..=3 {
        let mut owner = opens(an_evening(&club, chance));
        let note = owner.note();
        owner.waits_until_it_says("Everybody is here");
        let names = owner.on_the_list();
        assert_eq!(owner.note(), note, "looking in changes nothing");
        owner.sits_down();
        let kept = owner.note().expect("a note");
        owner.plays_until(|owner| owner.has_told(names));
        for matter in owner.matters(names) {
            let last = matters.insert(matter.between, matter.name);
            assert_ne!(last, Some(matter.name), "evening {chance}");
        }
        let mut lines: Vec<String> = matters
            .iter()
            .map(|([one, other], name)| format!("{one} and {other}: {name}"))
            .collect();
        let [left, across, right] = names;
        lines.push(format!("Last evening: {left}, {across} and {right}"));
        lines.sort();
        let mut there: Vec<&str> = kept.lines().collect();
        there.sort_unstable();
        assert_eq!(there, lines);
    }
}

/// "'Not tonight', closing the hall, the practice hand [...] leave it as it is." The window's own tests
/// have the title bar, and an evening with scripted members keeps no note.
#[test]
fn whoever_does_not_sit_down_leaves_the_note_as_it_is() {
    for (there, door) in [
        (None, "not tonight"),
        (Some(a_note_of_old()), "practice hand"),
        (Some(a_note_of_old()), "not tonight"),
    ] {
        let club = a_club();
        if let Some(note) = &there {
            writes(&club, note.as_bytes());
        }
        let mut owner = opens(an_evening(&club, 1));
        owner.waits_until_it_says("Everybody is here");
        owner.window.fill("your name", "Robin");
        owner.window.click("first page");
        // Somebody was asked instead, which counts for as little.
        for face in ["first face", "second face"] {
            owner.window.click(face);
            if owner.window.on_show("ask tonight") {
                owner.window.click("ask tonight");
                break;
            }
        }
        owner.window.click(door);
        assert_eq!(owner.note(), there, "{door}");
    }
}

/// "If it is missing, cut short, holds something else or can't be kept, the evening goes on and the
/// hall doesn't mention it."
#[test]
fn a_damaged_note_keeps_nobody_from_playing() {
    let names = ["Lucian", "Hedvig", "Caldra"];
    let note = a_note_of_old();
    let mut hall = None;
    for (what, bytes) in [
        ("missing", None),
        ("cut short", Some(&note.as_bytes()[..45])),
        ("something else", Some(&[0xff, 0xfe, 0x00][..])),
        ("a folder", None),
    ] {
        let club = a_club();
        if let Some(bytes) = bytes {
            writes(&club, bytes);
        }
        if what == "a folder" {
            fs::create_dir(Folder::at(club.path()).last_evening_note_file()).unwrap();
        }
        let mut owner = opens(an_evening(&club, chance_of(&club, names)));
        owner.waits_until_it_says("Everybody is here");
        let words = owner.window.words();
        assert_eq!(*hall.get_or_insert(words.clone()), words, "{what}");
        owner.sits_down();
        owner.plays_until(|owner| owner.says("Hand 1") && owner.has_told(names));
        assert_eq!(owner.matters(names).len(), 3, "{what}");
        assert_eq!(owner.note().is_some(), what != "a folder", "{what}");
    }
}
