//! Issue #206: the members hang on the wall of art round 6, in a row for each seat. A press on a
//! face opens that member's page on the board, and the mirror opens the owner's own. The people are
//! made up for these tests.

use bevy::math::{Rect, Vec2};

use super::another_member::{eight_at_the_left, three_at_the_left};
use super::in_the_hall::{a_folder, at_once, in_frame, nobody_at_first};
use super::*;
use crate::paint::STILL;
use crate::{Wall, WallMember};

#[test]
fn counts_fit_below_every_name_even_for_whoever_comes_tonight() {
    let place = a_folder();
    let (mut tonight, _) = eight_at_the_left(place.path(), at_once);
    tonight.draws = Box::new(|| {
        let guest = |member, evenings| WallMember { member, evenings };
        let rows = [
            vec![
                guest(3, 0),
                guest(4, 1),
                guest(7, 6),
                guest(0, 3),
                guest(6, 12),
                guest(1, 21),
                guest(2, 87),
                guest(5, 542),
            ],
            vec![guest(0, 2)],
            vec![guest(0, 3)],
        ];
        let again = Box::new(|_| Some([4, 0, 0]));
        ([3, 0, 0], Some(Wall { rows, again }))
    });
    let mut hall = Played::in_the_hall(tonight);
    assert_eq!(
        hall.area_of("draw again"),
        measured(1530.0, 30.0, 364.0, 82.0)
    );
    for (words, rgb) in [
        ("not met yet", [0xff, 0xb9, 0xa8]),
        ("1 evening together", [0xc9, 0xd2, 0xf0]),
        ("6 evenings together", [0xc9, 0xd2, 0xf0]),
    ] {
        let [r, g, b] = rgb;
        assert_eq!(
            hall.colour_of(words),
            bevy::prelude::Color::srgb_u8(r, g, b)
        );
    }
    hall.chooses("left 1");
    for control in ["left 2", "draw again", "left 1", "ask tonight"] {
        hall.chooses(control);
        assert_eq!(hall.unreadable(), Vec::<String>::new());
    }
}

/// A place as `art/rounds/06-wall/README.md#places` writes it down: left, top, width and height.
const fn measured(left: f32, top: f32, width: f32, height: f32) -> Rect {
    Rect {
        min: Vec2::new(left, top),
        max: Vec2::new(left + width, top + height),
    }
}

/// "The rows, the frames, the headings, the board, the mirror, the sign and the buttons stand at the
/// measured places." "Two members make two portraits, and no empty frame hangs beside them."
#[test]
fn everything_stands_where_round_6_measured_it() {
    let place = a_folder();
    let (tonight, _) = three_at_the_left(place.path(), at_once, |_| None);
    let mut hall = Played::in_the_hall(tonight);
    assert_eq!(hall.hall_area(), measured(0.0, 0.0, 3072.0, 1728.0));
    // Three at the left, and one at each of the other seats.
    let frames = [
        (70.0, 202.0),
        (302.0, 202.0),
        (534.0, 202.0),
        (70.0, 618.0),
        (70.0, 1034.0),
    ];
    let frame = |(left, top)| measured(left, top, 200.0, 250.0);
    assert_eq!(hall.areas_of("frame"), frames.map(frame));
    let behind = |(left, top)| measured(left + 18.0, top + 18.0, 164.0, 214.0);
    assert_eq!(hall.areas_of("face tile"), frames.map(behind));
    for (name, there) in [
        ("board", measured(1968.0, 226.0, 1050.0, 1162.0)),
        ("notice", measured(660.0, 1412.0, 1244.0, 268.0)),
        ("not tonight", measured(2794.0, 46.0, 232.0, 68.0)),
        ("sit down", measured(2260.0, 1430.0, 758.0, 230.0)),
    ] {
        assert_eq!(hall.area_of(name), there, "{name}");
    }
    let mirror = measured(70.0, 1424.0, 190.0, 238.0);
    let pressed = hall.area_of("your page");
    assert!(pressed.contains(mirror.min) && pressed.contains(mirror.max));
    let sign = measured(2118.0, 44.0, 600.0, 170.0);
    let name = hall.place_of("The Side Pot").expect("the club's name");
    assert!(name.center().abs_diff_eq(sign.center(), 2.0), "{name:?}");
    assert!(
        sign.contains(name.min) && sign.contains(name.max),
        "{name:?}"
    );
    // The headline is 66 high and the headings are 32, on lines a little higher than that.
    for (words, top, high) in [
        ("Everybody is here", 34.0, 69.0),
        ("AT YOUR LEFT", 136.0, 42.0),
        ("ACROSS FROM YOU", 552.0, 42.0),
        ("AT YOUR RIGHT", 968.0, 42.0),
    ] {
        let there = hall.place_of(words);
        let there = there.unwrap_or_else(|| panic!("no {words:?}"));
        let lies = Vec2::new(there.min.x, there.center().y);
        let measured = Vec2::new(70.0, top + 0.5 * high);
        assert!(lies.abs_diff_eq(measured, 1.0), "{words}: {there:?}");
    }
    assert_eq!(hall.unreadable(), Vec::<String>::new());
}

/// "Each member keeps the same one of the eight frames from evening to evening", whoever comes and
/// wherever they hang.
#[test]
fn each_member_keeps_their_own_frame() {
    let place = a_folder();
    let hangs = |order: [usize; 3], drawn: usize| {
        let (mut evening, _) = three_at_the_left(place.path(), at_once, |_| None);
        let of_theirs = [("Bram", 6), ("Edda", 1), ("Fitch", 8)];
        let there = order.map(|at| of_theirs[at]);
        evening.members[0] = there
            .map(|(name, frame)| in_frame(frame, name, name))
            .into();
        evening.draws = Box::new(move || ([drawn, 0, 0], None));
        let mut hall = Played::in_the_hall(evening);
        ["left 1", "left 2", "left 3"].map(|it| hall.frame_of(it))
    };
    assert_eq!(hangs([0, 1, 2], 0), [6, 1, 8]);
    assert_eq!(hangs([0, 1, 2], 2), [6, 1, 8]);
    assert_eq!(hangs([2, 0, 1], 1), [8, 6, 1]);
}

/// "The mirror opens the owner's own page." The pale line goes around whatever has its page open, and
/// around nothing else.
#[test]
fn a_pale_line_goes_around_whatever_has_its_page_open() {
    let place = a_folder();
    let (evening, _) = three_at_the_left(place.path(), at_once, |_| None);
    let mut hall = Played::in_the_hall(evening);
    assert_eq!(hall.lined("open"), ["your page"], "it opens there");
    for open in ["left 2", "left 1", "across 1", "right 1", "your page"] {
        hall.chooses(open);
        assert_eq!(hall.lined("open"), [open]);
        assert_eq!(hall.on_show("your introduction"), open == "your page");
        assert_eq!(hall.unreadable(), Vec::<String>::new());
    }
}

/// "What leaves this computer, 'Sit down' and 'Not tonight' stay in sight on every page and name
/// whoever comes at that moment."
#[test]
fn what_leaves_and_both_ways_on_stand_on_every_page() {
    let place = a_folder();
    let nobody_new = |seat, call| match seat {
        Seat::B => nobody_at_first(seat, call),
        _ => at_once(seat, call),
    };
    let (evening, _) = three_at_the_left(place.path(), nobody_new, |_| None);
    let mut hall = Played::in_the_hall(evening);
    hall.writes("your name", "Robin");
    let pages = [
        "your page",
        "left 1",
        "left 2",
        "left 3",
        "across 1",
        "right 1",
    ];
    for (asked, comes) in [(None, "[0, 0, 0]"), (Some("left 3"), "[2, 0, 0]")] {
        if let Some(asked) = asked {
            hall.chooses(asked);
            hall.chooses("ask tonight");
        }
        for page in pages {
            hall.chooses(page);
            hall.says_each(&[&format!("Who comes is known by {comes}.")]);
            for way in ["what leaves", "sit down", "not tonight"] {
                assert!(hall.on_show(way), "{way} on {page}");
            }
        }
    }
}

/// "It holds at the other window sizes and shapes that the window's tests use."
#[test]
fn the_wall_keeps_its_places_at_other_window_sizes_and_shapes() {
    const EVERYWHERE: [&str; 6] = [
        "frame",
        "board",
        "notice",
        "your page",
        "sit down",
        "not tonight",
    ];
    let place = a_folder();
    let mut hall = Played::in_the_hall(eight_at_the_left(place.path(), at_once).0);
    for (page, on_the_page) in [
        ("left 8", ["portrait", "introduction", "ask tonight"]),
        ("your page", ["your name", "your introduction", "open"]),
    ] {
        hall.resize(STILL.x, STILL.y, 1.0);
        hall.chooses(page);
        let named = EVERYWHERE.into_iter().chain(on_the_page);
        let places: Vec<_> = named.map(|name| (name, hall.areas_of(name))).collect();
        assert!(places.iter().all(|(_, areas)| !areas.is_empty()));
        for (width, height, scale_factor) in [
            (1920.0, 1080.0, 1.0),
            (1280.0, 720.0, 1.0),
            (2560.0, 1080.0, 1.0),
            (3440.0, 1440.0, 1.0),
            (1600.0, 1200.0, 1.0),
            (1024.0, 1024.0, 1.0),
            (900.0, 1600.0, 1.0),
            (1920.0, 1080.0, 2.0),
            (1280.0, 800.0, 1.5),
        ] {
            hall.resize(width, height, scale_factor);
            let fits = scale_factor * (width / STILL.x).min(height / STILL.y);
            let wall = hall.hall_area();
            let around = 0.5 * (scale_factor * Vec2::new(width, height) - fits * STILL);
            assert!(wall.min.abs_diff_eq(around, 1.0), "{wall:?}");
            // Each box is rounded to a pixel of this window, and so is the one that it lies in.
            let near = |one: Vec2, other: Vec2| (fits * one).abs_diff_eq(fits * other, 2.0);
            for (name, places) in &places {
                for (there, place) in hall.areas_of(name).into_iter().zip(places) {
                    let from = wall.min / fits;
                    assert!(
                        near(there.min - from, place.min) && near(there.max - from, place.max),
                        "{name} at {width} by {height}: {there:?} and not {place:?}"
                    );
                }
            }
            if around.abs_diff_eq(Vec2::ZERO, 0.5) {
                assert_eq!(
                    hall.unreadable(),
                    Vec::<String>::new(),
                    "{width} by {height}"
                );
            }
        }
    }
}
