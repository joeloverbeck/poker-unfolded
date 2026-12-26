//! Who is here before the first hand, what somebody who is unable to come can do about it, and what
//! the owner's page says of what they have written.

use poker_unfolded::Seat;
use poker_words as words;
use running_evening::{Absence, Arrival, NotAnIntroduction, State, TurnedAway};

fn late() -> Arrival {
    Arrival::UnableToCome(Absence::NotInTime)
}

#[test]
fn the_sheet_counts_who_is_here() {
    use Arrival::{Here, OnTheWay};
    let says = |members: [Arrival; 3]| words::who_is_here(&members);
    let on_the_way = || [OnTheWay, OnTheWay, OnTheWay];
    assert_eq!(says(on_the_way()), "Everybody is on the way");
    let two = "Two are here, one is on the way";
    assert_eq!(says([Here, OnTheWay, Here]), two);
    let one = "One is here, two are on the way";
    assert_eq!(says([Here, OnTheWay, OnTheWay]), one);
    assert_eq!(says([Here, Here, Here]), "Everybody is here");
    let each = "One is here, one is on the way, one can\u{2019}t come";
    assert_eq!(says([late(), OnTheWay, Here]), each);
    let none = "One is on the way, two can\u{2019}t come";
    assert_eq!(says([late(), OnTheWay, late()]), none);
    assert_eq!(says([late(), late(), late()]), "Nobody can come");
}

#[test]
fn each_state_has_a_word_of_its_own() {
    let thinking = Arrival::TakingTheirSeat(State::Thinking);
    let silent = Arrival::TakingTheirSeat(State::DozedOff);
    let on_the_way = Arrival::OnTheWay;
    let of = |arrival: &Arrival| words::arrival(arrival);
    assert_eq!(of(&on_the_way), Some("On the way"));
    assert_eq!(of(&Arrival::Here), Some("Here"));
    assert_eq!(of(&thinking), Some("Taking a seat"));
    assert_eq!(of(&silent), Some("Dozed off"));
    assert_eq!(of(&late()), Some("Can\u{2019}t come"));
    // Whoever sits at the table needs no word for it.
    assert_eq!(of(&Arrival::Seated), None);
}

/// Issue #94: "unable to come, with the reason and what the owner can do about it in plain words".
#[test]
fn whoever_cannot_come_has_a_reason_and_a_way_out() {
    let said = words::cannot_come("Dorn", &Absence::NotInTime);
    assert!(said.contains("Dorn") && said.contains("Two minutes"));
    assert!(said.contains("Call again"), "{said}");
    let why = TurnedAway {
        why: "Their client is signed out.".to_owned(),
        remedy: "Sign in and call again.".to_owned(),
    };
    let said = words::cannot_come("Dorn", &Absence::TurnedAway(why));
    let whole = "Dorn can\u{2019}t come. Their client is signed out. Sign in and call again.";
    assert_eq!(said, whole);
}

#[test]
fn the_first_hand_waits_for_whoever_is_not_there() {
    let names = |names: &[&str]| -> Vec<String> { names.iter().map(|&it| it.into()).collect() };
    let one = words::first_hand_waits(&names(&["Dorn"]));
    assert_eq!(one, "the first hand waits for Dorn");
    // Three names would not fit on the button.
    let all = names(&["Bram", "Calla", "Dorn"]);
    let three = words::first_hand_waits(&all);
    assert_eq!(three, "the first hand waits for all three");
    let at_the_table = words::before_the_first_hand(&all);
    assert_eq!(
        at_the_table,
        "The first hand waits for Bram, Calla and Dorn."
    );
    let nobody = words::before_the_first_hand(&[]);
    assert_eq!(nobody, "The first hand is dealt in a moment.");
    let everybody = words::first_hand_waits(&[]);
    assert_eq!(everybody, "everybody is here");
}

#[test]
fn a_seat_is_told_from_the_owners_side() {
    let sits = [Seat::B, Seat::C, Seat::D].map(words::sits);
    let left_to_right = [
        "Sits at your left.",
        "Sits across from you.",
        "Sits at your right.",
    ];
    assert_eq!(sits, left_to_right);
}

/// Issue #94: "Without a name they can't sit down, and the page says so."
#[test]
fn the_page_says_why_the_owner_cannot_sit_down() {
    use NotAnIntroduction::{EmailAddress, NameTooLong, NoName, NotInTheTypeface, TooLong};
    let says = |why: NotAnIntroduction| words::cannot_sit_down(&why);
    assert!(says(NoName).contains("need a name"));
    let name = says(NameTooLong { characters: 25 });
    assert!(name.contains("name") && name.contains("25") && name.contains("24"));
    let long = says(TooLong { characters: 612 });
    assert!(long.contains("introduction") && long.contains("612") && long.contains("600"));
    assert!(says(NotInTheTypeface('\u{263a}')).contains('\u{263a}'));
    assert!(says(EmailAddress).contains("email address"));
}

#[test]
fn a_length_stands_against_its_limit() {
    assert_eq!(words::length(535, 600), "535 of 600 characters");
    assert_eq!(words::length(0, 24), "0 of 24 characters");
}

#[test]
fn a_file_that_fails_is_told_with_what_to_do_then() {
    let read = words::not_read("this computer does not allow it");
    assert!(read.contains("can\u{2019}t be read: this computer does not allow it."));
    let kept = words::not_kept("there is no room left on the disk", "Press Sit down again");
    assert!(kept.contains("can\u{2019}t be kept: there is no room left on the disk."));
    assert!(kept.contains("Press Sit down again to go on without"));
    let evening = words::cannot_tell_if_one_is_on("this computer does not allow it");
    assert!(evening.contains("whether an evening is already on"));
    assert!(evening.contains(": this computer does not allow it."));
}
