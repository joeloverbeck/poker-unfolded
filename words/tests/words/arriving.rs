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
    let whole = "Dorn can\u{2019}t come. Two minutes have passed without a sign of them. Call \
                 again, and they get two more.";
    assert_eq!(said, whole);
    let why = TurnedAway {
        why: "Their client is signed out.".to_owned(),
        remedy: "Sign in and call again.".to_owned(),
    };
    let said = words::cannot_come("Dorn", &Absence::TurnedAway(why));
    let whole = "Dorn can\u{2019}t come. Their client is signed out. Sign in and call again.";
    assert_eq!(said, whole);
    let said = words::cannot_come("Dorn", &Absence::SessionEnded);
    let whole = "Dorn can\u{2019}t come. Their session ended before they had taken their seat. \
                 Call again, and a new one begins.";
    assert_eq!(said, whole);
    // Issue #97: "'Wake' stands by a member who has dozed off".
    let silent = "Dorn has dozed off and hasn\u{2019}t answered yet. You can wake them, or leave.";
    assert_eq!(words::dozes_on_the_way_in("Dorn"), silent);
    let asleep = "Dorn has dozed off. You can wake them, or leave.";
    assert_eq!(words::dozes_before_the_first_hand("Dorn"), asleep);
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
    let meanwhile = "Whoever comes takes their seat by themselves, and may have a word for you. \
                     You can talk meanwhile.";
    assert_eq!(words::WHILE_THEY_COME, meanwhile);
    let nothing_dealt = "No hand has been dealt yet. Everybody takes home the chips that they \
                         came with.";
    assert_eq!(words::BEFORE_THE_FIRST_HAND, nothing_dealt);
}

/// Issue #153: 'The seat reads "Sits at your left tonight." for whoever comes and "Would sit at your
/// left." for the others', and each row on the wall is headed by its place.
#[test]
fn a_seat_is_told_from_the_owners_side() {
    let seats = [Seat::B, Seat::C, Seat::D];
    let places = ["at your left", "across from you", "at your right"];
    assert_eq!(seats.map(words::place), places);
    let comes = [
        "Sits at your left tonight.",
        "Sits across from you tonight.",
        "Sits at your right tonight.",
    ];
    assert_eq!(seats.map(|seat| words::sits(seat, true)), comes);
    let does_not = [
        "Would sit at your left.",
        "Would sit across from you.",
        "Would sit at your right.",
    ];
    assert_eq!(seats.map(|seat| words::sits(seat, false)), does_not);
}

#[test]
fn asking_somebody_names_them_and_whoever_stays_away() {
    assert_eq!(words::ask_tonight("Calla"), "Ask Calla tonight");
    let instead = words::another_evening("Bram");
    assert_eq!(instead, "Bram comes another evening");
}

/// Issue #94: "Without a name they can't sit down, and the page says so."
#[test]
fn the_page_says_why_the_owner_cannot_sit_down() {
    use NotAnIntroduction::{EmailAddress, NameTooLong, NoName, NotInTheTypeface, TooLong};
    let says = |why: NotAnIntroduction, on_the_button: &str, on_the_page: &str| {
        assert_eq!(words::not_yet(&why), on_the_button);
        assert_eq!(words::cannot_sit_down(&why), on_the_page);
    };
    says(
        NoName,
        "you need a name first",
        "You need a name to sit down, so that the others can call you something.",
    );
    says(
        NameTooLong { characters: 25 },
        "your name is too long",
        "Your name has 25 characters. To sit down, bring it to 24 or fewer.",
    );
    says(
        TooLong { characters: 612 },
        "your introduction is too long",
        "Your introduction has 612 characters. To sit down, bring it to 600 or fewer.",
    );
    says(
        NotInTheTypeface('\u{263a}'),
        "a sign you wrote can\u{2019}t be drawn",
        "\u{201c}\u{263a}\u{201d} can\u{2019}t be drawn at the table. To sit down, take it out.",
    );
    says(
        EmailAddress,
        "your name can\u{2019}t be an email address",
        "An email address can\u{2019}t be your name here. To sit down, take another.",
    );
}

#[test]
fn a_length_stands_against_its_limit() {
    assert_eq!(words::length(535, 600), "535 of 600 characters");
    assert_eq!(words::length(0, 24), "0 of 24 characters");
}

#[test]
fn a_file_that_fails_is_told_with_what_to_do_then() {
    let read = words::not_read("this computer does not allow it");
    let whole = "The introduction that you kept last time can\u{2019}t be read: this computer \
                 does not allow it. You can write one here.";
    assert_eq!(read, whole);
    let kept = words::not_kept("there is no room left on the disk", "Press Sit down again");
    let whole = "Your introduction can\u{2019}t be kept: there is no room left on the disk. It \
                 still stands here. Press Sit down again to go on without keeping it for next \
                 time.";
    assert_eq!(kept, whole);
}

/// Issue #94: "A second window says that an evening is already on [...]. When the first ends, however
/// it ends, a new one can begin." Issue #173: it no longer says that something else can be played.
#[test]
fn a_window_without_an_evening_says_why() {
    let [title, why] = words::ALREADY_ON;
    assert_eq!(title, "An evening is already on");
    let whole = "It is on in another window of the club, and there is one at a time. When it has \
                 ended, a new one can begin.";
    assert_eq!(why, whole);
    let unknown = words::cannot_tell_if_one_is_on("this computer does not allow it");
    let whole = "It can\u{2019}t be told whether an evening is already on: this computer does not \
                 allow it.";
    assert_eq!(unknown, whole);
}
