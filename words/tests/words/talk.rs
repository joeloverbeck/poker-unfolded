//! How somebody said something, whom the talk waits for, and why the owner's words were not said.

use poker_unfolded::{Moment, Seat};
use poker_words as words;
use running_evening::{Expression, Said, To, Unsayable};

fn name_of(seat: Seat) -> String {
    ["You", "Bram", "Calla", "Dorn"][seat as usize].to_owned()
}

fn manner(by: Seat, to: To, expression: Option<Expression>) -> String {
    let said = Said {
        number: 1,
        at: Moment {
            hand: 1,
            position: 3,
        },
        with_action: false,
        by,
        to,
        words: "Really?".to_owned(),
        expression,
    };
    words::manner(&said, Seat::A, name_of)
}

/// Issue #88: a line "names whom it is said to and carries an expression that the member chose".
#[test]
fn a_line_has_a_face_and_a_listener() {
    let sly = Some(Expression::Sly);
    let to = To::Member;
    assert_eq!(manner(Seat::B, to(Seat::C), sly), "sly, to Calla");
    assert_eq!(manner(Seat::B, to(Seat::A), sly), "sly, to you");
    assert_eq!(manner(Seat::B, To::Table, sly), "sly");
    let at_ease = Some(Expression::AtEase);
    assert_eq!(manner(Seat::D, to(Seat::B), at_ease), "at ease, to Bram");
    // The owner's words carry no face.
    assert_eq!(manner(Seat::A, to(Seat::D), None), "to Dorn");
    assert_eq!(manner(Seat::A, To::Table, None), "");
    // Several listeners keep their order, with "you" for whichever one reads it.
    let two = To::Members(vec![Seat::D, Seat::B]);
    assert_eq!(manner(Seat::A, two.clone(), None), "to Dorn and Bram");
    let three = To::Members(vec![Seat::D, Seat::B, Seat::C]);
    assert_eq!(
        manner(Seat::A, three.clone(), None),
        "to Dorn, Bram and Calla"
    );
    let said = Said {
        number: 1,
        at: Moment {
            hand: 1,
            position: 3,
        },
        with_action: false,
        by: Seat::A,
        to: two,
        words: "Dorn, Bram, what do you think?".to_owned(),
        expression: None,
    };
    assert_eq!(words::manner(&said, Seat::D, name_of), "to you and Bram");
    assert_eq!(words::manner(&said, Seat::B, name_of), "to Dorn and you");
    assert_eq!(words::manner(&said, Seat::C, name_of), "to Dorn and Bram");
    let said = Said { to: three, ..said };
    assert_eq!(
        words::manner(&said, Seat::B, name_of),
        "to Dorn, you and Calla"
    );
}

/// Issue #190: an action and the words that came with it read as one sentence, with face, listener
/// and "say"/"says" for the reader.
#[test]
fn an_action_and_the_words_that_came_with_it_read_as_one_sentence() {
    let make = |by, to, expression, text: &str| Said {
        number: 1,
        at: Moment {
            hand: 1,
            position: 3,
        },
        with_action: true,
        by,
        to,
        words: text.to_owned(),
        expression,
    };
    let casimir = make(
        Seat::D,
        To::Member(Seat::B),
        Some(Expression::Sly),
        "With regards.",
    );
    let m = words::manner(&casimir, Seat::B, name_of);
    assert_eq!(
        words::with_words("Dorn raises to *60*, adding *58*.", &casimir, Seat::B, &m),
        "Dorn raises to 60, adding 58, and says, sly, to you: \u{201c}With regards.\u{201d}"
    );
    let m = words::manner(&casimir, Seat::D, name_of);
    assert_eq!(
        words::with_words("You raise to *60*, adding *58*.", &casimir, Seat::D, &m),
        "You raise to 60, adding 58, and say, sly, to Bram: \u{201c}With regards.\u{201d}"
    );
    let owner = make(Seat::A, To::Member(Seat::B), None, "Be bold this time.");
    let m = words::manner(&owner, Seat::C, name_of);
    assert_eq!(
        words::with_words("You raise to *60*, adding *58*.", &owner, Seat::A, &m),
        "You raise to 60, adding 58, and say to Bram: \u{201c}Be bold this time.\u{201d}"
    );
    let owner_all = make(Seat::A, To::Table, None, "Quiet tonight.");
    assert_eq!(
        words::with_words("Ada folds.", &owner_all, Seat::B, ""),
        "Ada folds, and says: \u{201c}Quiet tonight.\u{201d}"
    );
}

/// Spec #85: the expressions are "At ease, amused, laughing, smug, sly, surprised, worried,
/// annoyed, furious, sad, flustered, bored and sincere", and "Casimir has a salesman's regret and a
/// little bow. Hedvig has an examining look and a flat stare. Lucian can be mortally wounded or
/// struck by inspiration." Issue #152: "Petronella has taking aim and far away. Caldra has coveting
/// and outbid." Issue #208: Leopold has his eyes on the exits, counting, and both ears straight up,
/// not joking now. Issue #226: Gottlieb is licking the pencil, or in delighted outrage at being
/// defied. Issue #265: Gundula sizes somebody up over the rim of her mug, or has a sudden gentle no
/// for them. Spec #275: the six quiet ones are "a faint smile, touched, downcast, daring, impressed and
/// curious".
#[test]
fn every_face_has_its_own_word() {
    let faces = [
        (Expression::AtEase, "at ease"),
        (Expression::Amused, "amused"),
        (Expression::Laughing, "laughing"),
        (Expression::Smug, "smug"),
        (Expression::Sly, "sly"),
        (Expression::Surprised, "surprised"),
        (Expression::Worried, "worried"),
        (Expression::Annoyed, "annoyed"),
        (Expression::Furious, "furious"),
        (Expression::Sad, "sad"),
        (Expression::Flustered, "flustered"),
        (Expression::Bored, "bored"),
        (Expression::Sincere, "sincere"),
        (Expression::FaintSmile, "a faint smile"),
        (Expression::Touched, "touched"),
        (Expression::Downcast, "downcast"),
        (Expression::Daring, "daring"),
        (Expression::Impressed, "impressed"),
        (Expression::Curious, "curious"),
        (Expression::SalesmansRegret, "a salesman\u{2019}s regret"),
        (Expression::LittleBow, "a little bow"),
        (Expression::Examining, "an examining look"),
        (Expression::FlatStare, "a flat stare"),
        (Expression::MortallyWounded, "mortally wounded"),
        (Expression::StruckByInspiration, "struck by inspiration"),
        (Expression::TakingAim, "taking aim"),
        (Expression::FarAway, "far away"),
        (Expression::Coveting, "coveting"),
        (Expression::Outbid, "outbid"),
        (Expression::EyesOnTheExits, "eyes on the exits"),
        (Expression::BothEarsUp, "both ears up"),
        (Expression::LickingThePencil, "licking the pencil"),
        (Expression::DelightedOutrage, "delighted outrage"),
        (Expression::OverTheRimOfHerMug, "over the rim of her mug"),
        (Expression::GentleNo, "a gentle no"),
    ];
    for (face, word) in faces {
        assert_eq!(manner(Seat::B, To::Table, Some(face)), word);
    }
}

/// `art/rounds/01-table`, "Short sentences share a balloon": a line is divided into sentences first,
/// before the window joins short ones into balloons.
#[test]
fn a_line_is_parted_into_its_sentences() {
    let lines: [&[&str]; 9] = [
        &["Fine."],
        &["no stop at the end"],
        &["Not this one.", "I have a bad knee and a good memory."],
        &[
            "Really?!",
            "\u{201c}Never again.\u{201d}",
            "That\u{2019}s what you said\u{2026}",
        ],
        // What goes on small, a number and a title end nothing.
        &["\"No!\" said the bishop\u{2026} and 3.50 were gone, e.g. here."],
        &[
            "Mr. Dorn, isn't it?",
            "(It is.)",
            "\u{201a}So.\u{2019}",
            "7 more?",
        ],
        &["One.", "Two.", "\u{c9}t\u{e9}.", "Four."],
        // A title is one behind a mark that opens something, too.
        &["(Mr. Bean) sat down.", "He asked: \u{201c}Dr. Six?\u{201d}"],
        &["\u{ab}[St. Elmo] never lost.\u{bb}", "'Mrs. Six did.'"],
    ];
    for sentences in lines {
        assert_eq!(words::sentences(&sentences.join(" ")), sentences);
        let spaced = format!(" {}  ", sentences.join("   "));
        assert_eq!(words::sentences(&spaced), sentences);
    }
}

/// The picture of direction M: "Calla is thinking of an answer…"
#[test]
fn whoever_the_talk_waits_for_is_named() {
    let thinking = "Calla is thinking of an answer\u{2026}";
    assert_eq!(words::looks_for_words("Calla", true), thinking);
    // Nobody has asked them anything.
    let thinking = "Calla is thinking of something to say\u{2026}";
    assert_eq!(words::looks_for_words("Calla", false), thinking);
    assert!(words::line_waits("Calla").contains("Calla"));
}

/// Issue #118: the buttons are closed "and the reason names the speaker".
#[test]
fn whose_line_has_to_be_read_first_is_named() {
    let first = "Dorn\u{2019}s line waits. Read it first, then choose.";
    assert_eq!(words::read_first("Dorn"), first);
}

/// Issue #88: "Any other is refused with the reason".
#[test]
fn words_that_are_not_said_have_their_reason() {
    for (why, said) in [
        (Unsayable::NoWords, "it has no words"),
        (
            Unsayable::TooLong { characters: 214 },
            "214 characters, 200 at most",
        ),
        (
            Unsayable::NotInTheTypeface('\u{1f0a1}'),
            "a sign in it can\u{2019}t be drawn",
        ),
        (Unsayable::EmailAddress, "it has an email address"),
        (Unsayable::ToNobody, "nobody is there to hear it"),
        (
            Unsayable::NotTheirFace(Expression::LittleBow),
            "that face is somebody else\u{2019}s",
        ),
    ] {
        assert_eq!(words::not_said(why), format!("Not said: {said}"));
    }
}
