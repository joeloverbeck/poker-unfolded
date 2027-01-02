//! The talk of an evening: how a line was said, whom it waits for, and why words were not said.

use poker_unfolded::Seat;
use running_evening::{Expression, LONGEST_LINE, Said, Unsayable};

use super::{all_of, plain};

/// The face that goes with a line and whom it was said to, such as "sly, to Calla", for whoever sits
/// at `reader`. It is empty for what the owner said to nobody in particular.
pub fn manner(said: &Said, reader: Seat, name_of: impl Fn(Seat) -> String) -> String {
    let person = |seat: Seat| {
        if seat == reader {
            "you".to_owned()
        } else {
            name_of(seat)
        }
    };
    let to = match said.to.seats() {
        [] => None,
        seats => {
            let names: Vec<String> = seats.iter().copied().map(person).collect();
            Some(format!("to {}", all_of(&names)))
        }
    };
    let face = said.expression.map(|it| face(it).to_owned());
    let parts: Vec<String> = face.into_iter().chain(to).collect();
    parts.join(", ")
}

/// An action (or other public event) and the words that came with it, as one sentence. `manner` is
/// how the line was said (as from [`manner`]), empty when neither a face nor a listener is named.
pub fn with_words(done: &str, said: &Said, reader: Seat, manner: &str) -> String {
    let done = plain(done);
    let done = done.trim_end_matches('.');
    let verb = if said.by == reader { "say" } else { "says" };
    let manner = match (said.expression.is_some(), manner.is_empty()) {
        (_, true) => String::new(),
        (true, false) => format!(", {manner}"),
        (false, false) => format!(" {manner}"),
    };
    let words = said.words.replace('\n', " ");
    format!("{done}, and {verb}{manner}: \u{201c}{words}\u{201d}")
}

/// An expression as the table names it.
pub fn face(expression: Expression) -> &'static str {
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
        Expression::FaintSmile => "a faint smile",
        Expression::Touched => "touched",
        Expression::Downcast => "downcast",
        Expression::Daring => "daring",
        Expression::Impressed => "impressed",
        Expression::Curious => "curious",
        Expression::MortallyWounded => "mortally wounded",
        Expression::StruckByInspiration => "struck by inspiration",
        Expression::Examining => "an examining look",
        Expression::FlatStare => "a flat stare",
        Expression::SalesmansRegret => "a salesman\u{2019}s regret",
        Expression::LittleBow => "a little bow",
        Expression::TakingAim => "taking aim",
        Expression::FarAway => "far away",
        Expression::Coveting => "coveting",
        Expression::Outbid => "outbid",
        Expression::EyesOnTheExits => "eyes on the exits",
        Expression::BothEarsUp => "both ears up",
        Expression::LickingThePencil => "licking the pencil",
        Expression::DelightedOutrage => "delighted outrage",
        Expression::OverTheRimOfHerMug => "over the rim of her mug",
        Expression::GentleNo => "a gentle no",
    }
}

/// What can stand before the first letter of a sentence.
const OPENS: [char; 9] = [
    '"', '\'', '\u{201c}', '\u{2018}', '\u{201e}', '\u{201a}', '\u{ab}', '(', '[',
];

/// What closes after the mark that ends a sentence.
const CLOSES: [char; 7] = ['"', '\'', '\u{201d}', '\u{2019}', '\u{bb}', ')', ']'];

/// The short forms that a name follows. Any other, such as an initial, "No." or "Prof.", ends a
/// sentence if a capital or a number comes next.
const TITLES: [&str; 5] = ["Mr.", "Mrs.", "Ms.", "Dr.", "St."];

/// The sentences of a line, which the window divides into balloons. Only the spaces between them
/// are left out.
///
/// A sentence ends with its mark, and with the quotation or the bracket that closes after it. A
/// small letter goes on with the same sentence, and so does what follows one of `TITLES`.
pub fn sentences(line: &str) -> Vec<&str> {
    let mut sentences = Vec::new();
    let mut rest = line.trim();
    while let Some(end) = first_ends(rest) {
        let (sentence, more) = rest.split_at(end);
        sentences.push(sentence);
        rest = more.trim_start();
    }
    if !rest.is_empty() {
        sentences.push(rest);
    }
    sentences
}

/// Where the first of these sentences ends, if another follows it.
fn first_ends(words: &str) -> Option<usize> {
    let mut spaces = words.match_indices(char::is_whitespace).map(|(at, _)| at);
    spaces.find(|at| {
        let (before, after) = words.split_at(*at);
        let ends = before.trim_end_matches(CLOSES);
        let ends = ends.ends_with(['.', '!', '?', '\u{2026}']);
        let last = before.rsplit(char::is_whitespace).next();
        let title = last.is_some_and(|it| TITLES.contains(&it.trim_start_matches(OPENS)));
        let goes_on = after.chars().find(|letter| letter.is_alphanumeric());
        ends && !title && !goes_on.is_some_and(char::is_lowercase)
    })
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

/// Why the owner cannot act yet, while the line of this member is still to be read.
pub fn read_first(name: &str) -> String {
    format!("{name}\u{2019}s line waits. Read it first, then choose.")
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
        Unsayable::NotTheirFace(_) => "Not said: that face is somebody else\u{2019}s".to_owned(),
    }
}
