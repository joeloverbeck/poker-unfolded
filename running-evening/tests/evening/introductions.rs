//! Issue #94: a name of at most 24 characters, and at most 600 of introduction, which may stay
//! empty.

use running_evening::{Introduction, NotAnIntroduction};

#[test]
fn an_introduction_has_a_name_and_may_have_no_words() {
    let introduction = Introduction::new("Jo", "").expect("a name is enough");
    assert_eq!((introduction.name(), introduction.words()), ("Jo", ""));
    for nameless in ["", "   ", "\t"] {
        let refused = Introduction::new(nameless, "I play on Thursdays.");
        assert_eq!(refused, Err(NotAnIntroduction::NoName), "{nameless:?}");
    }
}

#[test]
fn the_words_are_shared_as_they_were_written() {
    let words = "  Tall, and late.\n\nI know Bram from the tram \u{2014} he owes me 5.  ";
    let introduction = Introduction::new("  Jo B.  ", words).expect("an introduction");
    assert_eq!(introduction.words(), words);
    assert_eq!(introduction.name(), "Jo B.", "nobody is called by a space");
}

#[test]
fn both_limits_count_characters() {
    let name = "\u{e9}".repeat(24);
    let words = "\u{e9}".repeat(600);
    assert!(Introduction::new(&name, &words).is_ok());
    let long = Introduction::new(&format!("{name}x"), &words);
    assert_eq!(long, Err(NotAnIntroduction::NameTooLong { characters: 25 }));
    let long = Introduction::new(&name, &format!("{words}x"));
    assert_eq!(long, Err(NotAnIntroduction::TooLong { characters: 601 }));
}

/// The owner reads the exact words that will be shared, so the window has to be able to draw them.
#[test]
fn a_letter_that_the_window_cannot_draw_is_refused() {
    let refused = Introduction::new("Jo\u{1f600}", "");
    assert_eq!(
        refused,
        Err(NotAnIntroduction::NotInTheTypeface('\u{1f600}'))
    );
    let refused = Introduction::new("Jo", "\u{4e00}");
    assert_eq!(
        refused,
        Err(NotAnIntroduction::NotInTheTypeface('\u{4e00}'))
    );
    let refused = Introduction::new("Jo\nBram", "");
    assert_eq!(
        refused,
        Err(NotAnIntroduction::NotInTheTypeface('\n')),
        "a name is one line"
    );
}

/// A line that calls the owner by such a name would be refused, whoever says it.
#[test]
fn a_name_that_reads_as_an_email_address_is_refused() {
    let refused = Introduction::new("jo@home", "");
    assert_eq!(refused, Err(NotAnIntroduction::EmailAddress));
    assert!(Introduction::new("Jo @ home", "").is_ok());
}
