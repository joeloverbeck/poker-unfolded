//! The talk of an evening: how a line was said, whom it waits for, and why words were not said.

use poker_unfolded::Seat;
use running_evening::{Expression, LONGEST_LINE, Said, To, Unsayable};
use staged_hand::YOU;

/// The face that goes with a line and whom it was said to, such as "sly, to Calla". It is empty for
/// what the owner said to nobody in particular.
pub fn manner(said: &Said, name_of: impl Fn(Seat) -> String) -> String {
    let to = match said.to {
        To::Table => None,
        To::Member(YOU) => Some("to you".to_owned()),
        To::Member(seat) => Some(format!("to {}", name_of(seat))),
    };
    let face = said.expression.map(|it| face(it).to_owned());
    let parts: Vec<String> = face.into_iter().chain(to).collect();
    parts.join(", ")
}

fn face(expression: Expression) -> &'static str {
    match expression {
        Expression::AtEase => "at ease",
        Expression::Amused => "amused",
        Expression::Laughing => "laughing",
        Expression::Smug => "smug",
        Expression::Sly => "sly",
        Expression::Surprised => "surprised",
        Expression::Worried => "worried",
        Expression::Annoyed => "annoyed",
        Expression::Furious => "furious",
        Expression::Sad => "sad",
        Expression::Flustered => "flustered",
        Expression::Bored => "bored",
        Expression::Sincere => "sincere",
    }
}

/// While somebody looks for something to say. They have an `answer` to find if they were spoken to.
pub fn looks_for_words(name: &str, answer: bool) -> String {
    let what = if answer {
        "an answer"
    } else {
        "something to say"
    };
    format!("{name} is thinking of {what}\u{2026}")
}

/// While the line of this member is on show and not read.
pub fn line_waits(name: &str) -> String {
    format!("{name} has said something.")
}

/// Why the owner's words were not said.
pub fn not_said(why: Unsayable) -> String {
    match why {
        Unsayable::NoWords => "Not said: it has no words".to_owned(),
        Unsayable::TooLong { characters } => {
            format!("Not said: {characters} characters, {LONGEST_LINE} at most")
        }
        Unsayable::NotInTheTypeface(_) => "Not said: a sign in it can\u{2019}t be drawn".to_owned(),
        Unsayable::EmailAddress => "Not said: it has an email address".to_owned(),
        Unsayable::ToNobody => "Not said: nobody is there to hear it".to_owned(),
    }
}
