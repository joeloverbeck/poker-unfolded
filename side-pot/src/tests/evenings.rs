//! Issue #207. What the owner finds after playing, and who hangs on the wall next time.

use super::*;

// Each guest borrows a picture for this evening. Nobody shares a past.
const fn guest(name: &'static str) -> Character {
    Character::new(
        name,
        name,
        "",
        "A guest.",
        "",
        CLUB.seats[0][0].portraits,
        1,
    )
}

static NINE: Club = Club {
    seats: [
        &[
            guest("Ada"),
            guest("Bea"),
            guest("Cam"),
            guest("Dan"),
            guest("Ed"),
            guest("Flo"),
            guest("Gina"),
            guest("Hal"),
            guest("Ida"),
        ],
        &[guest("Jo")],
        &[guest("Kim")],
    ],
    pairs: &[],
};

#[test]
fn a_ninth_guest_has_a_place_only_after_one_of_the_eight_has_played() {
    let club = a_club_after(["Bea", "Jo", "Kim"]);
    let drawn = || {
        (1..=100)
            .map(|seed| {
                let draw = Draw::new(Folder::at(club.path()), NINE, seed);
                let (lineup, _) = draw.draws_lineup();
                who_comes(NINE, lineup)[0].name
            })
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(
        drawn(),
        BTreeSet::from(["Cam", "Dan", "Ed", "Flo", "Gina", "Hal", "Ida"])
    );
    let mut owner = opens_with(an_evening(&club, 1), NINE);
    assert!(!owner.says("Ada"));
    assert_eq!(owner.window.under_frame("left 8")[0], "Bea");
    owner.window.click("left 8");
    owner.window.click("ask tonight");
    assert_eq!(
        owner.window.comes_tonight(),
        ["left 8", "across 1", "right 1"]
    );
    owner.sits_down();
    owner.plays_until(|it| it.window.on_show("continue"));
    drop(owner);
    assert_eq!(
        drawn(),
        BTreeSet::from(["Ada", "Cam", "Dan", "Ed", "Flo", "Gina", "Hal", "Ida"])
    );
    let mut again = opens_with(an_evening(&club, 2), NINE);
    assert_eq!(again.window.under_frame("left 8")[0], "Ada");
    assert!(!again.says("Bea"));
}

#[test]
fn newest_first_then_longest_away_even_on_the_same_date() {
    let club = a_club();
    let mut owner = opens(an_evening(&club, 1));
    for (row, there) in ["left", "across", "right"].into_iter().zip(CLUB.seats) {
        for (i, member) in there.iter().rev().enumerate() {
            let place = format!("{row} {}", i + 1);
            assert_eq!(
                owner.window.under_frame(&place),
                [member.name, "not met yet"]
            );
        }
    }
    owner.window.click("not tonight");
    drop(owner);
    let file = club.path().join("together.txt");
    assert!(!file.exists());
    fs::write(
        &file,
        // The clocks went back between these first two meetings. Lucian was here earlier.
        "Petronella\t1\t2026-10-25T02:10:00+01:00\nLucian\t6\t2026-10-25T02:50:00+02:00\n\
        Stranger\t3\t2026-12-01T22:00:00Z\nCaldra\t7\t2026-12-01T20:30:00Z\n\
        Casimir\t4\t2026-12-01T20:30:00Z",
    )
    .unwrap();
    let mut owner = opens(an_evening(&club, 2));
    let mut known = Vec::new();
    for i in 1..=CLUB.seats[0].len() {
        let under = owner.window.under_frame(&format!("left {i}"));
        if under[1] != "not met yet" {
            known.push(under);
        }
    }
    assert_eq!(
        known,
        [
            ["Lucian", "6 evenings together"],
            ["Petronella", "1 evening together"]
        ]
    );
    owner.says_each(&["7 evenings together"]);
    assert!(!owner.says("4 evenings together") && !owner.says("Stranger"));
}

#[test]
fn the_first_finished_hand_counts_once_for_whoever_played_it() {
    use std::os::unix::fs::PermissionsExt;

    let club = a_club();
    let file = club.path().join("together.txt");
    let drawn = ["Petronella", "Hedvig", "Caldra"];
    let mut owner = opens(an_evening(&club, chance_of(&club, drawn)));
    owner.asks("Lucian");
    owner.sits_down();
    owner.plays_until(|it| it.says("Hand 1"));
    assert!(!file.exists());
    owner.plays_until(|it| it.window.on_show("continue"));
    let kept = fs::read_to_string(&file).expect("one evening together");
    let mut lines = kept.lines().map(|line| line.split('\t'));
    let last = kept
        .lines()
        .next()
        .unwrap()
        .split('\t')
        .next_back()
        .unwrap();
    assert!(last.ends_with('Z') && last.parse::<jiff::Timestamp>().is_ok());
    for who in ["Caldra", "Hedvig", "Lucian"] {
        assert_eq!(lines.next().unwrap().collect::<Vec<_>>(), [who, "1", last]);
    }
    assert!(lines.next().is_none());
    owner.window.click("continue");
    owner.plays_until(|it| it.window.on_show("continue"));
    owner.says_each(&["Hand 2"]);
    assert_eq!(fs::read_to_string(&file).unwrap(), kept);
    drop(owner);

    let mut again = opens(an_evening(&club, 3));
    let together = again
        .window
        .words()
        .into_iter()
        .filter(|it| it == "1 evening together");
    assert_eq!(together.count(), 3);
    let names = again.who_comes();
    again.sits_down();
    again.plays_until(|it| it.says("Hand 2"));
    let now = fs::read_to_string(&file).unwrap();
    for who in names {
        let count = if ["Lucian", "Caldra", "Hedvig"].contains(&who) {
            2
        } else {
            1
        };
        assert!(now.contains(&format!("{who}\t{count}\t")));
        assert!(
            !again
                .sent_to(who)
                .iter()
                .any(|it| it.contains(last) || it.contains("evening together"))
        );
    }
    let previous = club.path().join("together.txt.previous");
    assert_eq!(fs::read_to_string(&previous).unwrap(), kept);
    for path in [file, previous] {
        assert_eq!(
            fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}

#[test]
fn sitting_down_and_breaking_off_changes_only_the_last_lineup() {
    let club = a_club();
    let file = club.path().join("together.txt");
    let before = "Hedvig\t3\t2026-11-30T21:40:00Z\n";
    fs::write(&file, before).unwrap();
    let mut owner = opens(an_evening(&club, 1));
    let names = owner.who_comes();
    owner.sits_down();
    owner.plays_until(|it| it.window.on_show("fold") || it.window.on_show("check"));
    drop(owner);
    assert_eq!(fs::read_to_string(file).unwrap(), before);
    assert_eq!(how_often(&club, 100)[&names], 0);
}

#[test]
fn a_damaged_or_unwritable_count_never_holds_up_play() {
    for bytes in [Some(&[0xff][..]), Some(&b"Some other note.\n"[..]), None] {
        let club = a_club();
        let file = club.path().join("together.txt");
        match bytes {
            Some(bytes) => fs::write(&file, bytes).unwrap(),
            None => fs::create_dir(&file).unwrap(),
        }
        let mut owner = opens(an_evening(&club, 1));
        let strangers = owner
            .window
            .words()
            .into_iter()
            .filter(|it| it == "not met yet");
        assert_eq!(strangers.count(), everybody().count());
        owner.sits_down();
        owner.plays_until(|it| it.says("Hand 2"));
        assert_eq!(file.is_dir(), bytes.is_none());
    }
}

#[test]
fn draw_again_is_offered_only_when_another_lineup_can_come() {
    static TWO: Club = Club {
        seats: [
            &[guest("Ada"), guest("Bea")],
            &[guest("Jo")],
            &[guest("Kim")],
        ],
        pairs: &[],
    };
    let club = a_club_after(["Ada", "Jo", "Kim"]);
    let mut owner = opens_with(an_evening(&club, 1), TWO);
    assert!(!owner.window.on_show("draw again"));
    owner.window.click("left 2");
    owner.window.click("ask tonight");
    assert!(owner.window.on_show("draw again"));
    owner.window.click("draw again");
    assert_eq!(
        owner.window.comes_tonight(),
        ["left 1", "across 1", "right 1"]
    );
    assert!(!owner.window.on_show("draw again"));
}
