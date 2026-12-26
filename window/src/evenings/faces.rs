//! The pictures that a member brings along, one for each of their faces, and where each is on show.
//!
//! Issue #96 says when a face is worn. `running-evening` decides that and tests it for every case.
//! Here it is the picture that counts. These pictures are taken from the boards and show no faces,
//! but each has a size of its own.

use bevy::prelude::UVec2;
use running_evening::{Asks, Expression, Line, To};

use super::in_the_hall::{a_folder, at_once, tonight};
use super::*;
use crate::answers::Says;
use crate::portraits::Portraits;

const AT_EASE: UVec2 = UVec2::new(200, 200);
const SLY: UVec2 = UVec2::new(510, 138);
const THINKING: UVec2 = UVec2::new(640, 480);
const DOZED_OFF: UVec2 = UVec2::new(600, 480);

macro_rules! from_the_boards {
    ($picture:literal) => {
        include_bytes!(concat!("../../../art/rounds/", $picture, ".png"))
    };
}

fn pictures() -> Portraits {
    Portraits {
        at_ease: from_the_boards!("01-table/elements/a-button"),
        thinking: from_the_boards!("02-evening/elements/thinking"),
        dozed_off: from_the_boards!("02-evening/elements/asleep"),
        others: [(
            Expression::Sly,
            &from_the_boards!("01-table/elements/hand-flush")[..],
        )]
        .into(),
    }
}

/// The worked cards, where C brings pictures along and the others do not.
fn calla_brings_pictures(sends: Sends, says: Says) -> Played {
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let evening = Evening::staged(table, staged_hand::cards()).expect("a legal deal");
    Played::evening(Underway {
        evening: RunningEvening::start(evening, Seat::A),
        seats: Box::new(Answers::of(sends, |_| None).who_say(says)),
        portraits: [(Seat::C, pictures())].into(),
        ..shuffled(0, slowly)
    })
}

/// With their call before the flop, and once the hand is over.
fn calla_is_sly(question: &Question) -> Option<Line> {
    let first = question.view.moment.position == 2;
    let says = question.seat == Seat::C && (first || question.asks == Asks::Speak);
    says.then(|| Line {
        to: To::Table,
        words: "Quiet tonight. And cold.".to_owned(),
        expression: Expression::Sly,
    })
}

/// "The right picture stands with a line, while somebody thinks", at the table and on the sheet,
/// where the row and the picture of the table each have one.
#[test]
fn the_picture_of_a_face_stands_with_its_line() {
    let mut hand = calla_brings_pictures(slowly, calla_is_sly);
    assert_eq!(hand.wears(Seat::C), [AT_EASE]);
    while hand.table().waits_for().is_none() {
        hand.until_due();
    }
    assert_eq!(hand.wears(Seat::C), [THINKING]);
    while !hand.on_show("balloon") {
        hand.until_due();
    }
    // Through both sentences, and not a moment longer.
    assert_eq!(hand.wears(Seat::C), [SLY]);
    hand.read();
    assert_eq!(
        (hand.on_show("balloon"), hand.wears(Seat::C)),
        (true, vec![SLY])
    );
    hand.read();
    assert_eq!(
        (hand.on_show("balloon"), hand.wears(Seat::C)),
        (false, vec![AT_EASE])
    );

    hand.plays_up_to_the_sheet(calls);
    while hand.table().unread().is_none() {
        hand.until_due();
    }
    assert_eq!(hand.wears(Seat::C), [SLY, SLY]);
    hand.read();
    assert_eq!(hand.wears(Seat::C), [AT_EASE, AT_EASE]);
    // Whoever brings none has the one that is drawn for their place.
    assert_eq!((hand.faces(Seat::B), hand.faces(Seat::D)), (2, 2));
    assert_eq!(hand.faces(Seat::C), 0);
}

/// "And once they doze off", which nothing but the time brings about.
#[test]
fn whoever_dozes_off_is_drawn_asleep() {
    let mut hand = calla_brings_pictures(never, |_| None);
    while hand.wears(Seat::C) != [DOZED_OFF] {
        assert!(!hand.says("dozed off"), "{:?}", hand.wears(Seat::C));
        hand.until_due();
    }
    assert!(hand.says("dozed off"));
}

/// What was said and asked came later than the moment that the owner looks back at.
#[test]
fn everybody_is_at_ease_at_an_earlier_moment() {
    let mut hand = calla_brings_pictures(slowly, calla_is_sly);
    while !hand.on_show("balloon") {
        hand.until_due();
    }
    hand.presses(Press::Earlier);
    assert_eq!(hand.wears(Seat::C), [AT_EASE]);
    hand.presses(Press::BackToNow);
    assert_eq!(hand.wears(Seat::C), [SLY]);
}

/// In the hall the row and the page have the face at ease, and nobody but the evening's members has
/// a picture that they brought: the practice hand keeps its own.
#[test]
fn pictures_go_from_the_hall_to_the_table_and_not_to_the_practice_hand() {
    let place = a_folder();
    let (mut tonight, _) = tonight(place.path(), at_once, |_| None);
    tonight.members[1].portraits = Some(pictures());
    let mut table = Played::in_the_hall(tonight);
    assert_eq!(
        (table.wears(Seat::C), table.shows_in_the_hall(Seat::C)),
        (vec![AT_EASE], vec![])
    );
    table.presses(Press::Open(crate::tonight::Page::Of(Seat::C)));
    assert_eq!(table.wears(Seat::C), [AT_EASE, AT_EASE]);

    table.presses(Press::PracticeHand);
    assert_eq!((table.wears(Seat::C), table.faces(Seat::C)), (vec![], 1));
    table.presses(Press::ToTheHall);

    table.writes("your name", "Robin");
    table.presses(Press::SitDown);
    while table.table().is_arriving() {
        table.until_due();
    }
    assert_eq!(table.wears(Seat::C).len(), 1);
    assert_eq!(table.faces(Seat::C), 0);
}
