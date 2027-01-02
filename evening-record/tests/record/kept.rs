//! What the two files hold of an evening that was played to its end.

use poker_unfolded::{Action, BetweenHands, Seat, View};
use running_evening::{
    Asks, Expression, Line, News, Noted, Reply, Said, Seen, To, TurnedAway, WaitsFor,
};

use super::playing::*;
use super::support::*;

/// "The version to read has the date, who sat where and who played them, the introductions, each
/// hand as the table saw it, [...] how long each member took to answer, and the totals."
#[test]
fn one_hand_is_written_as_the_table_saw_it() {
    let mut it = Playing::from_the_hall(Scripted::new(4.2, folds));
    it.until_you();
    it.later(2.0);
    let decision = it.evening.view().decision.unwrap().moment;
    it.does(|evening| evening.submit(decision, Action::Fold))
        .unwrap();
    it.until_you();
    it.does(|evening| evening.end());
    assert_eq!(it.to_read(), ONE_HAND);
}

/// Everybody answers after 4.2 seconds, and all three find nothing to say once they sit, one after
/// the other. An action stays for one second and the cards for two.
const ONE_HAND: &str = "\
AN EVENING AT THE SIDE POT
Sunday 27 December 2026, 21:30

This is what the table saw. A card that was not turned up for everybody is not in it.

AT THE TABLE
Seat A: You, the owner of this record.
Seat B: Bram. Played by a script.
Seat C: Calla. Played by a script.
Seat D: Dorn. Played by a script.

WHAT EVERYBODY KNOWS OF THE OTHERS
You:
    You plays here on most evenings,
    and brings their own chalk.
Bram:
    Bram plays here on most evenings,
    and brings their own chalk.
Calla:
    Calla plays here on most evenings,
    and brings their own chalk.
Dorn:
    Dorn plays here on most evenings,
    and brings their own chalk.

21:30:00  You sit down.
21:30:04  Bram takes their seat (after 4.2 s).
21:30:04  Calla takes their seat (after 4.2 s).
21:30:04  Dorn takes their seat (after 4.2 s).
21:30:08  Bram has nothing to say (after 4.2 s).
21:30:12  Calla has nothing to say (after 4.2 s).
21:30:16  Dorn has nothing to say (after 4.2 s).

HAND 1
The button is with Dorn. Chips: you 200, Bram 200, Calla 200, Dorn 200.
21:30:16  You post the small blind, 1.
21:30:17  Bram posts the big blind, 2. Then two cards each, face down, one at a time clockwise from you.
21:30:22  Calla folds (after 4.2 s).
21:30:26  Dorn folds (after 4.2 s).
21:30:28  You fold.
21:30:29  1 goes back to Bram, because nobody matched it.
21:30:30  The pot, 2, goes to Bram, because everyone else folded. No cards are shown.
          You end with 199, Bram with 201, Calla with 200 and Dorn with 200.

THE EVENING IS OVER
21:30:32
You: bought in 200, took away 199, net \u{2212}1.
Bram: bought in 200, took away 201, net +1.
Calla: bought in 200, took away 200, net 0.
Dorn: bought in 200, took away 200, net 0.
All together: bought in 800, took away 800, net 0.
";

/// "Every line with its speaker, listener and expression", and what the owner says too.
#[test]
fn every_line_is_there_with_who_said_it_to_whom_and_how() {
    let mut seats = Scripted::new(2.0, folds);
    seats.says = |question| match question.asks {
        Asks::Decide(_) if question.seat == Seat::C => Some(Line {
            to: To::Member(Seat::D),
            words: "Would you?".to_owned(),
            expression: Expression::Sly,
        }),
        Asks::Speak if question.said.last()?.words != "Good." => Some(Line {
            to: To::Member(YOU),
            words: "Never in winter.".to_owned(),
            expression: Expression::Amused,
        }),
        Asks::Decide(_) if question.seat == Seat::D => Some(Line {
            to: To::Table,
            words: "I would.".to_owned(),
            expression: Expression::Bored,
        }),
        _ => None,
    };
    let mut it = Playing::new(evening(Seat::D, 0), seats);
    for words in ["Calla, do you ever call?", "Good."] {
        it.until(|evening| evening.unread().is_some());
        let line = it.evening.unread().map(|line| line.number);
        it.does(|evening| evening.say(words, line)).unwrap();
    }
    it.until(|evening| evening.unread().is_some());
    let written = it.to_read();
    let expected = [
        "21:30:04  Calla folds, and says, sly, to Dorn: \u{201c}Would you?\u{201d} (after 2.0 s)",
        "21:30:04  You, to Calla: \u{201c}Calla, do you ever call?\u{201d}",
        "21:30:04  Calla\u{2019}s face now: sly, after their line.",
        "21:30:06  Calla, amused, to you: \u{201c}Never in winter.\u{201d} (after 2.0 s)",
        "21:30:06  You, to everybody: \u{201c}Good.\u{201d}",
        "21:30:06  Calla\u{2019}s face now: amused, after their line.",
        "21:30:08  Calla has nothing to say (after 2.0 s).",
        "21:30:10  Dorn folds, and says, bored, to everybody: \u{201c}I would.\u{201d} (after 2.0 s)",
        "",
    ];
    assert_eq!(lines(&written, "Would you?", "BROKE OFF"), expected);
    let full = it.with_every_card();
    for entry in [expected[0], expected[7]] {
        assert!(full.contains(entry), "{entry:?} missing from:\n{full}");
    }
}

/// Issue #276: "The private record says of every change when it happened and what it came with",
/// and nothing of an answer that changes none. Dorn's fold leaves him as he was.
#[test]
fn every_face_that_changes_without_a_word_is_there_with_what_it_came_with() {
    let mut seats = Scripted::new(4.2, folds);
    seats.wears = |question| match (question.asks, question.seat) {
        (Asks::TakeSeat, Seat::D) => Some(Expression::Smug),
        (Asks::Speak, Seat::B) => Some(Expression::Amused),
        (Asks::Decide(_), Seat::C) => Some(Expression::Sad),
        _ => None,
    };
    let mut it = Playing::from_the_hall(seats);
    it.until_you();
    let written = it.to_read();
    let faces: Vec<&str> = written
        .lines()
        .filter(|it| it.contains("face now"))
        .collect();
    assert_eq!(
        faces,
        [
            "21:30:04  Dorn\u{2019}s face now: smug, as they took their seat.",
            "21:30:08  Bram\u{2019}s face now: amused, with nothing to say.",
            "21:30:22  Calla\u{2019}s face now: sad, with what they did.",
        ]
    );
    let calla = lines(&written, "Calla folds", "Dorn folds");
    assert_eq!(calla, ["21:30:22  Calla folds (after 4.2 s).", faces[2]]);
}

/// Issue #190: words that come with a rebuy or an owner action stand with it in both files of the
/// private record.
#[test]
fn words_with_a_rebuy_or_owner_action_stand_with_it_in_both_files() {
    let mut seats = Scripted::new(2.0, all_in);
    seats.says = |question| match question.asks {
        Asks::BuyInOrLeave { .. } if question.seat == Seat::C => Some(Line {
            to: To::Table,
            words: "Once more.".to_owned(),
            expression: Expression::Amused,
        }),
        _ => None,
    };
    let mut it = Playing::new(dealt(diagnostic_deal()), seats);
    it.until_you();
    let decision = it.evening.view().decision.unwrap().moment;
    it.does(|evening| evening.submit(decision, Action::Fold))
        .unwrap();
    it.until(|evening| evening.unread().is_some());
    let rebuy = "Calla buys in again for 200, and says, amused, to everybody: \u{201c}Once more.\u{201d} (after 2.0 s)";
    assert!(it.to_read().contains(rebuy), "{}", it.to_read());
    assert!(
        it.with_every_card().contains(rebuy),
        "{}",
        it.with_every_card()
    );

    // An owner action with words (no face) on a real pre-flop raise view: both to a member and to
    // everybody.
    let mut raised = Playing::new(dealt(diagnostic_deal()), Scripted::new(2.0, calls));
    raised.until_you();
    let decision = raised.evening.view().decision.unwrap().moment;
    raised
        .evening
        .submit(decision, Action::Raise { to: 60 })
        .expect("legal raise to 60");
    let view = raised.evening.view().clone();
    let at = view.moment;
    let notes = [
        (To::Member(Seat::C), "Be bold this time."),
        (To::Table, "Quiet tonight."),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (to, words))| {
        Noted::Seen(Seen::Happened {
            view: Box::new(view.clone()),
            took: None,
            said: Some(Said {
                number: index as u32 + 100,
                at,
                with_action: true,
                by: YOU,
                to,
                words: words.to_owned(),
                expression: None,
            }),
        })
    })
    .collect();
    raised
        .record
        .keep(notes, half_past_nine().saturating_add(raised.now))
        .expect("record writes");
    for expected in [
        "You raise to 60, adding 59, and say to Calla: \u{201c}Be bold this time.\u{201d}",
        "You raise to 60, adding 59, and say to everybody: \u{201c}Quiet tonight.\u{201d}",
    ] {
        assert!(raised.to_read().contains(expected), "{}", raised.to_read());
        assert!(
            raised.with_every_card().contains(expected),
            "{}",
            raised.with_every_card()
        );
    }
}

/// "An unfinished hand is shown as far as it went and marked as counting for nobody. The totals use
/// the stacks from before it."
#[test]
fn a_hand_that_is_cut_short_counts_for_nobody() {
    let mut it = Playing::new(evening(Seat::D, 0), Scripted::new(2.0, all_in));
    it.until_you();
    it.does(|evening| evening.end());
    let written = it.to_read();
    let from = written.find("HAND 1").expect("the hand");
    let everyone = ["You", "Bram", "Calla", "Dorn"]
        .map(|name| format!("{name}: bought in 200, took away 200, net 0.\n"));
    let expected = format!(
        "\
HAND 1
The button is with Dorn. Chips: you 200, Bram 200, Calla 200, Dorn 200.
21:30:01  You post the small blind, 1.
21:30:02  Bram posts the big blind, 2. Then two cards each, face down, one at a time clockwise from you.
21:30:04  Calla raises to 200, adding 200, all-in (after 2.0 s).
21:30:06  Dorn calls 200, all-in (after 2.0 s).
          Hand 1 was not finished. It counts for nobody, so everybody takes home what they had before it.

THE EVENING IS OVER
21:30:06
{}All together: bought in 800, took away 800, net 0.
",
        everyone.concat()
    );
    assert_eq!(written[from..], expected);
}

/// "Top-ups, rebuys and departures, how long each member took to answer". Bram wins the complete
/// diagnostic deal with three sixes, so Calla and Dorn have nothing left. Calla is asked first, and
/// answers while the owner is asked whether to end the evening, which holds what comes on show.
#[test]
fn what_was_still_to_come_on_show_when_the_evening_ended_is_there() {
    fn calla_goes(view: &View) -> Reply {
        match view.choices {
            None => Reply::BetweenHands(BetweenHands::Leave),
            _ => all_in(view),
        }
    }
    let stays = (
        "Calla buys in again for 200 (after 9.0 s).",
        "Calla: bought in 400, took away 200, net \u{2212}200.\n",
    );
    let goes = (
        "Calla goes home with nothing (after 9.0 s).",
        "Calla: bought in 200, took away 0, net \u{2212}200.",
    );
    for (plays, (what, account)) in [(all_in as Plays, stays), (calla_goes, goes)] {
        let mut it = Playing::new(dealt(diagnostic_deal()), Scripted::new(9.0, plays));
        it.until_you();
        let decision = it.evening.view().decision.unwrap().moment;
        it.does(|evening| evening.submit(decision, Action::Fold))
            .unwrap();
        it.until(|evening| evening.between_hands());
        it.does(|evening| evening.hold(true));
        for _ in 0..90 {
            it.later(0.1);
        }
        assert!(!it.to_read().contains(what));
        it.does(|evening| evening.end());
        let written = it.to_read();
        let (before, totals) = written.split_once("\nTHE EVENING IS OVER\n").unwrap();
        assert!(before.ends_with(&format!("{what}\n")), "{before}");
        assert!(totals.contains(account), "{totals}");
    }
}

/// "A woken member appears in both files: when they dozed off, how they came back, and in the full
/// file what a fresh session was told."
#[test]
fn a_woken_member_is_in_both_files() {
    let mut seats = Scripted::new(2.0, folds);
    let not_awake = TurnedAway {
        why: "Nobody opens.".to_owned(),
        remedy: "Try again.".to_owned(),
    };
    let wakings = [News::TurnedAway(not_awake), News::Here];
    seats.wakings = wakings.map(|news| Some((3.0, news))).into();
    let mut it = Playing::new(evening(Seat::D, 0), seats);
    it.until(|evening| matches!(evening.waits_for(), WaitsFor::Answer(Seat::C, _)));
    it.now += seconds(1.0);
    it.seats.ends(Seat::C, 1, it.now);
    it.pass();
    // The owner takes ten seconds before each attempt.
    for _ in 0..2 {
        it.later(10.0);
        assert!(it.does(|evening| evening.wake(Seat::C)));
        it.pass();
        it.later(3.0);
    }
    it.until_you();
    let written = it.to_read();
    assert_eq!(
        lines(&written, "Calla dozes", "Dorn"),
        [
            "21:30:03  Calla dozes off: their session has ended.",
            "21:30:13  You wake Calla. Their own session is to go on.",
            "21:30:16  Calla can\u{2019}t be woken. Nobody opens. Try again.",
            "21:30:26  You wake Calla. A fresh session is to take the place of theirs.",
            "21:30:31  Calla comes back to their seat, in a fresh session (after 2.0 s).",
            "21:30:33  Calla folds (after 2.0 s).",
        ]
    );
    let fresh = it.seats.asked_of(Seat::C)[1];
    assert_eq!((fresh.session, fresh.asks), (2, Asks::ComeBack));
    let recalls = fresh.recalls.as_ref().expect("their own cards");
    assert!(recalls.cards.contains_key(&1) && fresh.since.len() == 2);
    let full = it.with_every_card();
    let told = "asks Calla to come back to their seat. It is a fresh session, which is told the \
                whole evening so far. As it was put: ";
    assert!(full.contains(&format!("{told}{fresh:?}")));
}

/// Issue #117: the record names the same listener(s) as "So far", and records goodbyes before a
/// departing member goes home.
#[test]
fn the_record_names_called_out_listeners_and_goodbyes_before_departure() {
    let mut seats = Scripted::new(2.0, folds);
    seats.says = |question| match (question.seat, question.asks) {
        (Seat::B, Asks::Speak) if question.said.is_empty() => Some(Line {
            to: To::Table,
            words: "I\u{2019}ll be off.".to_owned(),
            expression: Expression::Sincere,
        }),
        (Seat::B, Asks::Speak) => Some(Line {
            to: To::Member(YOU),
            words: "See you soon.".to_owned(),
            expression: Expression::Amused,
        }),
        (Seat::C, Asks::Speak) => Some(Line {
            to: To::Member(Seat::B),
            words: "Safe home, Bram.".to_owned(),
            expression: Expression::Sincere,
        }),
        _ => None,
    };
    seats.means = |view| {
        (view.seat == Seat::B && view.settlement.is_some())
            .then_some(running_evening::Afterwards::Leave)
    };
    let mut it = Playing::new(evening(Seat::D, 0), seats);
    it.until_you();
    it.does(|evening| {
        evening
            .say("Calla frightens me, Bram. Tell me something kind", None)
            .unwrap();
    });
    it.until(|evening| evening.unread().is_some());
    let number = it.evening.unread().unwrap().number;
    it.does(|evening| {
        evening
            .say("Dorn, Bram, what do you think?", Some(number))
            .unwrap();
    });
    it.until(|evening| evening.unread().is_some());
    let number = it.evening.unread().unwrap().number;
    it.does(|evening| evening.read(number));
    let decision = it.evening.view().decision.unwrap().moment;
    it.does(|evening| evening.submit(decision, Action::Fold))
        .unwrap();
    // After the hand, Bram says "I'll be off." and goes home; Calla says goodbye before Bram leaves.
    it.until(|evening| evening.unread().is_some());
    let farewell = it.evening.unread().unwrap().number;
    it.does(|evening| evening.say("Good night, Bram.", Some(farewell)))
        .unwrap();
    for _ in 0..500 {
        it.pass();
        if let Some(line) = it.evening.unread().map(|it| it.number) {
            it.does(|evening| evening.read(line));
        }
        if !it.evening.view().members.contains_key(&Seat::B) {
            break;
        }
        it.now += seconds(0.1);
    }
    let written = it.to_read();
    assert!(
        written.contains(
            "You, to Bram: \u{201c}Calla frightens me, Bram. Tell me something kind\u{201d}"
        ),
        "{written}"
    );
    assert!(
        written.contains("You, to Dorn and Bram: \u{201c}Dorn, Bram, what do you think?\u{201d}"),
        "{written}"
    );
    let goodbye = written
        .find("Calla, sincere, to Bram: \u{201c}Safe home, Bram.\u{201d}")
        .expect("Calla's goodbye");
    let goes_home = written
        .find("Bram goes home with 201.")
        .expect("Bram goes home");
    assert!(goodbye < goes_home, "{written}");
}

/// Issue #123: after reading a member's line to the owner, an unnamed line from the owner asks
/// that member, and the record still has the owner's line as said to everybody.
#[test]
fn unnamed_line_after_reading_asks_the_last_speaker_and_is_recorded_to_everybody() {
    let mut seats = Scripted::new(2.0, folds);
    seats.says = |question| match (question.seat, question.asks) {
        (Seat::C, Asks::Decide(_)) => Some(Line {
            to: To::Member(YOU),
            words: "Easy fold.".to_owned(),
            expression: Expression::Sly,
        }),
        _ => None,
    };
    let mut it = Playing::new(evening(Seat::D, 0), seats);
    it.until(|evening| evening.unread().is_some());
    let number = it.evening.unread().unwrap().number;
    it.does(|evening| evening.read(number));
    it.does(|evening| evening.say("You\u{2019}re very sure of yourself.", None))
        .unwrap();
    it.until(|evening| evening.looks_for_words().is_none() && evening.view().moment.position > 0);
    // Let the hand advance through Dorn's fold so the excerpt below finds its end marker.
    for _ in 0..30 {
        it.later(0.2);
    }
    let written = it.to_read();
    assert_eq!(
        lines(&written, "Easy fold.", "Dorn folds"),
        [
            "21:30:04  Calla folds, and says, sly, to you: \u{201c}Easy fold.\u{201d} (after 2.0 s)",
            "21:30:04  Calla\u{2019}s face now: sly, after their line.",
            "21:30:04  You, to everybody: \u{201c}You\u{2019}re very sure of yourself.\u{201d}",
            "21:30:06  Calla has nothing to say (after 2.0 s).",
        ]
    );
}
