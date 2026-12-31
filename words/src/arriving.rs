//! Before the first hand: who is here, why somebody is unable to come, and what the owner's own
//! page in the hall says of what they have written.

use poker_unfolded::Seat;
use running_evening::{
    Absence, Arrival, LONGEST_INTRODUCTION, LONGEST_NAME, NotAnIntroduction, State,
};

use super::{all_of, capital};

/// The line below a member's name on the wall.
pub fn evenings_together(count: u32) -> String {
    match count {
        0 => "not met yet".to_owned(),
        1 => "1 evening together".to_owned(),
        _ => format!("{count} evenings together"),
    }
}

/// The headline over the wall in the hall, such as "Two are here, one is on the way".
pub fn who_is_here(members: &[Arrival]) -> String {
    let count = |is: fn(&Arrival) -> bool| members.iter().filter(|it| is(it)).count();
    let on_the_way = count(|it| matches!(it, Arrival::OnTheWay));
    let absent = count(|it| matches!(it, Arrival::UnableToCome(_)));
    let here = members.len() - on_the_way - absent;
    match members.len() {
        all if here == all => return "Everybody is here".to_owned(),
        all if on_the_way == all => return "Everybody is on the way".to_owned(),
        all if absent == all => return "Nobody can come".to_owned(),
        _ => {}
    }
    let are = |count: usize| if count == 1 { "one is" } else { "two are" };
    let mut parts = Vec::new();
    if here > 0 {
        parts.push(format!("{} here", are(here)));
    }
    if on_the_way > 0 {
        parts.push(format!("{} on the way", are(on_the_way)));
    }
    if absent > 0 {
        let absent = if absent == 1 { "one" } else { "two" };
        parts.push(format!("{absent} can\u{2019}t come"));
    }
    capital(&parts.join(", "))
}

/// How far somebody has come, in a word or two for a label. Whoever sits at the table has none.
pub fn arrival(arrival: &Arrival) -> Option<&'static str> {
    Some(match arrival {
        Arrival::OnTheWay => "On the way",
        Arrival::Here => "Here",
        Arrival::TakingTheirSeat(State::Thinking) => "Taking a seat",
        Arrival::TakingTheirSeat(State::DozedOff) => "Dozed off",
        Arrival::Seated => return None,
        Arrival::UnableToCome(_) => "Can\u{2019}t come",
    })
}

/// Why this member is unable to come, and what the owner can do about it.
pub fn cannot_come(name: &str, absence: &Absence) -> String {
    match absence {
        Absence::NotInTime => format!(
            "{name} can\u{2019}t come. Two minutes have passed without a sign of them. Call again, \
             and they get two more."
        ),
        Absence::TurnedAway(it) => {
            format!("{name} can\u{2019}t come. {} {}", it.why, it.remedy)
        }
        Absence::SessionEnded => format!(
            "{name} can\u{2019}t come. Their session ended before they had taken their seat. Call \
             again, and a new one begins."
        ),
    }
}

/// This member was asked to take their seat, and has fallen silent.
pub fn dozes_on_the_way_in(name: &str) -> String {
    format!("{name} has dozed off and hasn\u{2019}t answered yet. You can wake them, or leave.")
}

/// The same of somebody who sits at the table already.
pub fn dozes_before_the_first_hand(name: &str) -> String {
    format!("{name} has dozed off. You can wake them, or leave.")
}

/// What the first hand waits for, under "Sit down".
pub fn first_hand_waits(names: &[String]) -> String {
    match names {
        [] => "everybody is here".to_owned(),
        [_, _, _] => "the first hand waits for all three".to_owned(),
        names => format!("the first hand waits for {}", all_of(names)),
    }
}

/// The same at the table, as a sentence. Once everybody sits there it follows by itself.
pub fn before_the_first_hand(names: &[String]) -> String {
    match names {
        [] => "The first hand is dealt in a moment.".to_owned(),
        names => format!("The first hand waits for {}.", all_of(names)),
    }
}

/// Under that, while everybody who is missing can still come.
pub const WHILE_THEY_COME: &str = "Whoever comes takes their seat by themselves, and may have a \
                                   word for you. You can talk meanwhile.";

/// Under the question whether the evening ends, before a hand has been dealt.
pub const BEFORE_THE_FIRST_HAND: &str =
    "No hand has been dealt yet. Everybody takes home the chips that they came with.";

/// Where a member sits, seen from the owner's place.
pub fn place(seat: Seat) -> &'static str {
    match seat {
        Seat::A => "here",
        Seat::B => "at your left",
        Seat::C => "across from you",
        Seat::D => "at your right",
    }
}

/// The same as a sentence about a member of that seat, who comes tonight or does not.
pub fn sits(seat: Seat, tonight: bool) -> String {
    match tonight {
        true => format!("Sits {} tonight.", place(seat)),
        false => format!("Would sit {}.", place(seat)),
    }
}

/// Asks a member to come tonight who was not coming.
pub fn ask_tonight(name: &str) -> String {
    format!("Ask {name} tonight")
}

/// What becomes of the member who would have come to that seat.
pub fn another_evening(name: &str) -> String {
    format!("{name} comes another evening")
}

/// How long something is, against the most it may be.
pub fn length(characters: usize, most: usize) -> String {
    format!("{characters} of {most} characters")
}

/// Why the owner cannot sit down with what they have written, under "Sit down".
pub fn not_yet(why: &NotAnIntroduction) -> &'static str {
    match why {
        NotAnIntroduction::NoName => "you need a name first",
        NotAnIntroduction::NameTooLong { .. } => "your name is too long",
        NotAnIntroduction::TooLong { .. } => "your introduction is too long",
        NotAnIntroduction::NotInTheTypeface(_) => "a sign you wrote can\u{2019}t be drawn",
        NotAnIntroduction::EmailAddress => "your name can\u{2019}t be an email address",
    }
}

/// The same on their page, with what they can do.
pub fn cannot_sit_down(why: &NotAnIntroduction) -> String {
    match why {
        NotAnIntroduction::NoName => {
            "You need a name to sit down, so that the others can call you something.".to_owned()
        }
        NotAnIntroduction::NameTooLong { characters } => format!(
            "Your name has {characters} characters. To sit down, bring it to {LONGEST_NAME} or \
             fewer."
        ),
        NotAnIntroduction::TooLong { characters } => format!(
            "Your introduction has {characters} characters. To sit down, bring it to \
             {LONGEST_INTRODUCTION} or fewer."
        ),
        NotAnIntroduction::NotInTheTypeface(sign) => format!(
            "\u{201c}{sign}\u{201d} can\u{2019}t be drawn at the table. To sit down, take it out."
        ),
        NotAnIntroduction::EmailAddress => {
            "An email address can\u{2019}t be your name here. To sit down, take another.".to_owned()
        }
    }
}

/// The introduction that the owner kept cannot be read.
pub fn not_read(why: &str) -> String {
    format!(
        "The introduction that you kept last time can\u{2019}t be read: {why}. You can write one \
         here."
    )
}

/// What the owner has written cannot be kept. `again` is what they do to go on all the same, such
/// as "Press Sit down again".
pub fn not_kept(why: &str, again: &str) -> String {
    format!(
        "Your introduction can\u{2019}t be kept: {why}. It still stands here. {again} to go on \
         without keeping it for next time."
    )
}

/// Where an evening is on in another window: the heading, and what stands under it.
pub const ALREADY_ON: [&str; 2] = [
    "An evening is already on",
    "It is on in another window of the club, and there is one at a time. When it has ended, a new \
     one can begin.",
];

/// No evening can begin, because of this.
pub fn cannot_tell_if_one_is_on(why: &str) -> String {
    format!("It can\u{2019}t be told whether an evening is already on: {why}.")
}
