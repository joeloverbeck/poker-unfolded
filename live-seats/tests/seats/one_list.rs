//! What a member reads: one list, hand by hand, in the order everything happened and was said.
//!
//! Issue #190: stories 65 and 67–69 of #177, and "What a member reads" there.

use poker_unfolded::{Action, Cost, Event, Moment, Seat, Seed};
use running_evening::{
    Arrival, Asks, Expression, Happened, Question, Said, Seats, To, TurnedAway, WaitsFor,
};
use serde_json::{Value, json};

use crate::stand_ins::{calls, number};
use crate::support::{MEMBERS, dealt, diagnostic_deal, seconds, sit_down, table, the_hall};

/// The lines of the "WHAT HAPPENED AND WAS SAID" section in a question.
pub fn list_lines(told: &str) -> Vec<&str> {
    let (_, after) = told
        .split_once("\nWHAT HAPPENED AND WAS SAID\n")
        .unwrap_or_else(|| panic!("no unified list in:\n{told}"));
    let (section, _) = after
        .split_once("\nTHE TABLE\n")
        .unwrap_or_else(|| panic!("no THE TABLE in:\n{told}"));
    section.lines().collect()
}

/// Issue #190: one list, hand by hand, takes the place of WHAT HAPPENED and WHAT WAS SAID. An
/// action and the words that came with it are one entry (with amount, listener and face), words
/// without an action stand in place, "spoken to" still fires, and a later question holds only what
/// has not been told yet.
#[test]
fn what_was_done_and_said_is_read_as_one_list_in_order() {
    fn plays(told: &str) -> Option<Value> {
        let is_lucian = told.contains("Hedvig Storm, at your left");
        let is_hedvig = told.contains("Casimir Roth, at your left");
        let is_casimir = told.contains("Ada, at your left");
        if is_hedvig && told.contains("It is your turn.") && told.contains("\n- raise:") {
            return Some(json!({
                "question": number(told),
                "action": "raise",
                "total": 60,
                "say": "With regards.",
                "to": "Lucian Vale",
                "face": "sly",
            }));
        }
        if is_lucian && told.contains("\u{201c}speak\u{201d}") && told.contains("With regards.") {
            return Some(json!({
                "question": number(told),
                "action": "speak",
                "say": "Keep them.",
                "to": "Hedvig Storm",
                "face": "at ease",
            }));
        }
        if is_casimir && told.contains("It is your turn.") {
            return Some(json!({
                "question": number(told),
                "action": "fold",
                "say": "Too rich for me.",
                "to": "everybody",
                "face": "at ease",
            }));
        }
        if is_hedvig
            && told.contains("\u{201c}speak\u{201d}")
            && told.contains("Steady, Hedvig Storm.")
        {
            return Some(json!({
                "question": number(told),
                "action": "speak",
                "say": "Quite steady.",
                "to": "Ada",
                "face": "at ease",
            }));
        }
        calls(told)
    }

    let mut table = table(plays);
    let mut evening = dealt(&mut table, diagnostic_deal());
    // Stop at Ada's decision after Casimir folded with words.
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    // Let Casimir's fold stay its full time, then Ada speaks standalone to Hedvig and calls.
    table.now += seconds(2.0);
    evening.pass(table.now, &mut table);
    evening
        .say("Steady, Hedvig Storm.", None)
        .expect("words may be said");
    table.until(&mut evening, |evening, _| evening.unread().is_some());
    let reply = evening.unread().expect("Hedvig replied").number;
    assert!(evening.read(reply));
    assert_eq!(evening.waits_for(), WaitsFor::YourDecision);
    let decision = evening.view().decision.expect("Ada decides").moment;
    evening
        .submit(decision, Action::Call)
        .expect("Ada calls 59");

    // Wait for Lucian to be asked to decide (after Ada calls 59).
    let lucian_before = table.clients.told("lucian-1").len();
    table.until(&mut evening, |_, table| {
        table.clients.told("lucian-1").len() > lucian_before
    });

    // 1. Lucian's Speak question after Hedvig's raise+words.
    let lucian_questions = table.clients.told("lucian-1");
    let lucian_speak = lucian_questions
        .iter()
        .find(|it| it.contains("\u{201c}speak\u{201d}"))
        .expect("Lucian was asked to speak");
    assert!(
        !lucian_speak.contains("\nWHAT HAPPENED\n"),
        "{lucian_speak}"
    );
    assert!(
        !lucian_speak.contains("\nWHAT WAS SAID\n"),
        "{lucian_speak}"
    );
    assert!(
        lucian_speak.contains("You have been spoken to, and can answer if you like."),
        "{lucian_speak}"
    );
    assert_eq!(
        list_lines(lucian_speak),
        [
            "Hand 1:",
            "- Ada posts the small blind, 1.",
            "- You post the big blind, 2. Then two cards each, face down, one at a time clockwise from Ada.",
            "- Hedvig Storm raises to 60, adding 60, and says, sly, to you: \u{201c}With regards.\u{201d}",
        ]
    );

    // 2. Casimir's Decide question: Hedvig's raise+words as one entry, then Lucian's standalone
    // reply right after it.
    let casimir_decide = table
        .clients
        .told("casimir-1")
        .into_iter()
        .find(|it| it.contains("It is your turn."))
        .expect("Casimir decided");
    assert!(
        !casimir_decide.contains("\nWHAT HAPPENED\n")
            && !casimir_decide.contains("\nWHAT WAS SAID\n"),
        "{casimir_decide}"
    );
    assert_eq!(
        list_lines(&casimir_decide),
        [
            "Hand 1:",
            "- Ada posts the small blind, 1.",
            "- Lucian Vale posts the big blind, 2. Then two cards each, face down, one at a time clockwise from Ada.",
            "- Hedvig Storm raises to 60, adding 60, and says, sly, to Lucian Vale: \u{201c}With regards.\u{201d}",
            "- Lucian Vale, at ease, to Hedvig Storm: \u{201c}Keep them.\u{201d}",
        ]
    );

    // 3. Lucian's Decide question holds ONLY what he has not been told yet, in order: his own
    // standalone line at moment 3, Casimir's fold+words at moment 4, Ada's and Hedvig's standalone
    // exchange at moment 4, and Ada's call at moment 5.
    let lucian_decide = lucian_questions.last().expect("Lucian decides");
    assert_eq!(
        list_lines(lucian_decide),
        [
            "Hand 1:",
            "- You, at ease, to Hedvig Storm: \u{201c}Keep them.\u{201d}",
            "- Casimir Roth folds, and says, at ease: \u{201c}Too rich for me.\u{201d}",
            "- Ada, to Hedvig Storm: \u{201c}Steady, Hedvig Storm.\u{201d}",
            "- Hedvig Storm, at ease, to Ada: \u{201c}Quite steady.\u{201d}",
            "- Ada calls 59.",
        ]
    );
}

/// Issue #190: "A question that was taken back leaves its part for the next one." Events, words
/// that came with them, standalone words, and being spoken to all carry forward in exact order.
#[test]
fn a_withdrawn_question_leaves_its_events_and_words_in_order_for_the_next() {
    let mut table = table(calls);
    for seat in MEMBERS {
        table.call(seat, 0, seconds(0.0));
    }
    while table.news.len() < 3 {
        table.wait();
        table.news(seconds(0.0));
    }

    let first = Question {
        number: 1,
        since: vec![Happened {
            at: Moment {
                hand: 1,
                position: 3,
            },
            event: Event::Acted {
                seat: Seat::C,
                action: Action::Raise { to: 60 },
                cost: Cost {
                    already_in: 0,
                    to_add: 60,
                    total: 60,
                    left: 140,
                },
            },
        }],
        said: vec![
            Said {
                number: 1,
                at: Moment {
                    hand: 1,
                    position: 3,
                },
                with_action: true,
                by: Seat::C,
                to: To::Member(Seat::B),
                words: "With regards.".to_owned(),
                expression: Some(Expression::Sly),
            },
            Said {
                number: 2,
                at: Moment {
                    hand: 1,
                    position: 3,
                },
                with_action: false,
                by: Seat::A,
                to: To::Table,
                words: "Bold move.".to_owned(),
                expression: None,
            },
        ],
        ..table.a_question(Seat::B, Asks::Speak)
    };
    let second = Question {
        number: 2,
        since: vec![Happened {
            at: Moment {
                hand: 1,
                position: 4,
            },
            event: Event::Acted {
                seat: Seat::D,
                action: Action::Fold,
                cost: Cost {
                    already_in: 0,
                    to_add: 0,
                    total: 0,
                    left: 200,
                },
            },
        }],
        said: vec![Said {
            number: 3,
            at: Moment {
                hand: 1,
                position: 4,
            },
            with_action: true,
            by: Seat::D,
            to: To::Table,
            words: "Out.".to_owned(),
            expression: Some(Expression::AtEase),
        }],
        ..table.a_question(Seat::B, Asks::Speak)
    };

    table.ask(&first, seconds(0.0));
    table.withdraw(1);
    table.ask(&second, seconds(0.0));
    table.waits_until(|table| !table.clients.told("lucian-1").is_empty());

    let told = &table.clients.told("lucian-1")[0];
    assert!(told.starts_with("QUESTION 2\n"), "{told}");
    assert!(
        told.contains("You have been spoken to, and can answer if you like."),
        "{told}"
    );
    assert_eq!(
        list_lines(told),
        [
            "Hand 1:",
            "- Hedvig Storm raises to 60, adding 60, and says, sly, to you: \u{201c}With regards.\u{201d}",
            "- Ada: \u{201c}Bold move.\u{201d}",
            "- Casimir Roth folds, and says, at ease: \u{201c}Out.\u{201d}",
        ]
    );
}

/// Issue #190: "A fresh session gets it from the time the member came to the table, and nothing
/// from before." Hedvig arrives late after Lucian and Ada spoke before the first hand, speaks on
/// arriving, plays Hand 1 with actions and words, and takes a fresh session in Hand 2.
#[test]
fn a_fresh_session_reads_one_list_from_when_the_member_came_to_the_table() {
    fn plays(told: &str) -> Option<Value> {
        let is_lucian = told.contains("Hedvig Storm, at your left");
        let is_hedvig = told.contains("Casimir Roth, at your left");
        if is_lucian
            && told.contains("\u{201c}speak\u{201d}")
            && told.contains("has not taken their seat yet")
            && !told.contains("Early bird.")
        {
            return Some(json!({
                "question": number(told),
                "action": "speak",
                "say": "Early bird.",
                "to": "Ada",
                "face": "at ease",
            }));
        }
        if is_hedvig
            && told.contains("\u{201c}speak\u{201d}")
            && told.contains("Hand 1. The blinds are 1 and 2.")
            && !told.contains("On the board:")
            && !told.contains("Sorry I\u{2019}m late.")
            && !told.contains("posts the small blind")
        {
            return Some(json!({
                "question": number(told),
                "action": "speak",
                "say": "Sorry I\u{2019}m late.",
                "to": "everybody",
                "face": "at ease",
            }));
        }
        if is_hedvig && told.contains("It is your turn.") && told.contains("Hand 1.") {
            let mut answer = calls(told)?;
            if !told.contains("On the board:") {
                answer["say"] = json!("First hand.");
                answer["to"] = json!("Casimir Roth");
                answer["face"] = json!("sly");
            }
            return Some(answer);
        }
        if is_lucian && told.contains("It is your turn.") && told.contains("Hand 2.") {
            let mut answer = calls(told)?;
            if !told.contains("On the board:") {
                answer["say"] = json!("Second hand.");
                answer["to"] = json!("everybody");
                answer["face"] = json!("sly");
            }
            return Some(answer);
        }
        calls(told)
    }

    let mut table = table(plays);
    table.clients.seen.lock().unwrap().refused.insert(
        "codex",
        TurnedAway {
            why: "Delayed.".to_owned(),
            remedy: "Call again.".to_owned(),
        },
    );
    let mut hall = the_hall();
    table.arrive(&mut hall);
    assert!(matches!(hall.arrival(Seat::C), Arrival::UnableToCome(_)));
    let mut evening = sit_down(hall);

    // Wait for Lucian's pre-hand line while Hedvig is still away, and let Ada speak before Hedvig
    // comes to the table.
    table.until(&mut evening, |evening, _| {
        evening.said().iter().any(|it| it.words == "Early bird.")
    });
    if let Some(line) = evening.unread().map(|it| it.number) {
        evening.read(line);
    }
    evening
        .say("Before Hedvig.", None)
        .expect("words before Hedvig arrives");
    table.until(&mut evening, |evening, _| {
        evening.looks_for_words().is_none()
    });

    // Now Hedvig arrives, takes her seat, and speaks before Hand 1 begins.
    table.clients.seen.lock().unwrap().refused.remove("codex");
    assert!(evening.call_again(Seat::C));
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::YourDecision
    });
    // Ada says one standalone line during Hand 1 before acting.
    table.now += seconds(2.0);
    evening.pass(table.now, &mut table);
    evening
        .say("Quiet first hand.", None)
        .expect("standalone line in Hand 1");
    table.until(&mut evening, |evening, _| {
        evening.waits_for() == WaitsFor::Deal
    });

    // Deal Hand 2, let Hedvig's client end over her decision, and wake her with a fresh session.
    let before_fresh = table.window(Seat::C);
    table.is_to_be_quiet(&before_fresh);
    assert!(evening.deal(1, Seed::recorded(77)));
    table.until(&mut evening, |_, table| table.is_quiet(Seat::C));
    table.takes_a_fresh_session(&mut evening, Seat::C);

    let fresh_window = table.window(Seat::C);
    assert_ne!(fresh_window, before_fresh);
    table.until(&mut evening, |_, table| {
        !table.clients.told(&fresh_window).is_empty()
    });
    let fresh = &table.clients.told(&fresh_window)[0];
    assert!(!fresh.contains("\nWHAT HAPPENED\n"), "{fresh}");
    assert!(!fresh.contains("\nWHAT WAS SAID\n"), "{fresh}");
    assert!(
        !fresh.contains("Early bird.") && !fresh.contains("Before Hedvig."),
        "nothing from before Hedvig came to the table:\n{fresh}"
    );

    let lines = list_lines(fresh);
    assert_eq!(lines[0], "Before the first hand:", "{lines:#?}");
    assert_eq!(
        lines[1], "- You, at ease: \u{201c}Sorry I\u{2019}m late.\u{201d}",
        "{lines:#?}"
    );
    assert_eq!(lines[2], "Hand 1:", "{lines:#?}");

    let hand2 = lines
        .iter()
        .position(|it| *it == "Hand 2:")
        .expect("Hand 2 section");
    let hand1_lines = &lines[3..hand2];
    let hand2_lines = &lines[hand2 + 1..];

    let big_blind = hand1_lines
        .iter()
        .position(|it| it.contains("posts the big blind"))
        .expect("Hand 1 big blind");
    let ada_line = hand1_lines
        .iter()
        .position(|it| *it == "- Ada: \u{201c}Quiet first hand.\u{201d}")
        .expect("Ada's standalone Hand 1 line");
    let ada_call = hand1_lines
        .iter()
        .position(|it| *it == "- Ada calls 2.")
        .expect("Ada's Hand 1 call");
    let own_action = hand1_lines
        .iter()
        .position(|it| {
            *it == "- You call 1, and say, sly, to Casimir Roth: \u{201c}First hand.\u{201d}"
        })
        .expect("Hedvig's own Hand 1 action and words as one entry");
    assert!(
        big_blind < ada_line && ada_line < ada_call && ada_call < own_action,
        "{hand1_lines:#?}"
    );

    assert!(
        hand2_lines.iter().any(|it| {
            it.starts_with("- Lucian Vale ")
                && it.ends_with(", and says, sly: \u{201c}Second hand.\u{201d}")
        }),
        "Lucian's Hand 2 action and words as one entry: {hand2_lines:#?}"
    );
}

/// #253: Casimir leaves after hand 1 and Hedvig after hand 2. Lucian has the
/// button in hand 3 and Ada in hand 4. Heads-up the big blind gets the first card.
#[test]
fn a_fresh_session_reads_who_got_the_first_card_in_each_hand() {
    fn plays(told: &str) -> Option<Value> {
        let mut answer = calls(told)?;
        let casimir = told.contains("Hand 1.") && told.contains("Ada, at your left");
        let hedvig = told.contains("Hand 2.") && told.contains("Ada, across from you");
        if (casimir || hedvig) && told.contains("It is your turn.") {
            answer["after_the_hand"] = json!("go home");
        }
        Some(answer)
    }

    let mut table = table(plays);
    let mut evening = dealt(&mut table, diagnostic_deal());
    for hand in 1..=3 {
        table.until(&mut evening, |evening, _| {
            evening.waits_for() == WaitsFor::Deal
        });
        if hand == 3 {
            table.is_to_be_quiet(&table.window(Seat::B));
        }
        assert!(evening.deal(hand, Seed::recorded(1001 + u64::from(hand))));
    }
    table.until(&mut evening, |_, table| table.is_quiet(Seat::B));
    table.takes_a_fresh_session(&mut evening, Seat::B);
    let window = table.window(Seat::B);
    table.until(&mut evening, |_, table| {
        !table.clients.told(&window).is_empty()
    });
    let told = table.clients.told(&window);
    let first: Vec<_> = list_lines(&told[0])
        .into_iter()
        .filter_map(|line| line.split_once("clockwise from ").map(|(_, who)| who))
        .collect();
    assert_eq!(first, ["Ada.", "you.", "Ada.", "you."]);
}

/// Issue #190 (and #177 "What a member reads"): an owner action with words (no face) formats
/// cleanly for a single listener, several listeners, and everybody, and triggers "spoken to".
#[test]
fn an_owner_action_with_words_reads_as_one_entry() {
    let cases = [
        (
            Seat::B,
            "lucian-1",
            To::Member(Seat::B),
            "- Ada raises to 60, adding 58, and says to you: \u{201c}Be bold this time.\u{201d}",
            true,
        ),
        (
            Seat::C,
            "hedvig-1",
            To::Member(Seat::B),
            "- Ada raises to 60, adding 58, and says to Lucian Vale: \u{201c}Be bold this time.\u{201d}",
            false,
        ),
        (
            Seat::C,
            "hedvig-1",
            To::Table,
            "- Ada raises to 60, adding 58, and says: \u{201c}Be bold this time.\u{201d}",
            false,
        ),
        (
            Seat::C,
            "hedvig-1",
            To::Members(vec![Seat::B, Seat::C]),
            "- Ada raises to 60, adding 58, and says to Lucian Vale and you: \u{201c}Be bold this time.\u{201d}",
            true,
        ),
    ];

    for (index, (seat, window, to, expected, spoken_to)) in cases.into_iter().enumerate() {
        let mut table = table(calls);
        table.call(seat, 0, seconds(0.0));
        while table.news.is_empty() {
            table.wait();
            table.news(seconds(0.0));
        }
        let question = Question {
            number: index as u32 + 1,
            since: vec![Happened {
                at: Moment {
                    hand: 1,
                    position: 3,
                },
                event: Event::Acted {
                    seat: Seat::A,
                    action: Action::Raise { to: 60 },
                    cost: Cost {
                        already_in: 2,
                        to_add: 58,
                        total: 60,
                        left: 140,
                    },
                },
            }],
            said: vec![Said {
                number: 1,
                at: Moment {
                    hand: 1,
                    position: 3,
                },
                with_action: true,
                by: Seat::A,
                to,
                words: "Be bold this time.".to_owned(),
                expression: None,
            }],
            ..table.a_question(seat, Asks::Speak)
        };
        table.ask(&question, seconds(0.0));
        table.waits_until(|table| !table.clients.told(window).is_empty());
        let told = &table.clients.told(window)[0];
        assert_eq!(list_lines(told), ["Hand 1:", expected], "{told}");
        assert_eq!(
            told.contains("You have been spoken to, and can answer if you like."),
            spoken_to,
            "{told}"
        );
    }
}

/// Issue #190: words that come with a rebuy stand with that rebuy in the member's one list too.
#[test]
fn a_rebuy_with_words_reads_as_one_entry() {
    let mut table = table(calls);
    table.call(Seat::B, 0, seconds(0.0));
    while table.news.is_empty() {
        table.wait();
        table.news(seconds(0.0));
    }
    let question = Question {
        number: 1,
        since: vec![Happened {
            at: Moment {
                hand: 1,
                position: 10,
            },
            event: Event::Rebought {
                seat: Seat::C,
                amount: 200,
            },
        }],
        said: vec![Said {
            number: 1,
            at: Moment {
                hand: 1,
                position: 10,
            },
            with_action: true,
            by: Seat::C,
            to: To::Table,
            words: "Once more.".to_owned(),
            expression: Some(Expression::Sly),
        }],
        ..table.a_question(Seat::B, Asks::Speak)
    };
    table.ask(&question, seconds(0.0));
    table.waits_until(|table| !table.clients.told("lucian-1").is_empty());
    let told = &table.clients.told("lucian-1")[0];
    assert_eq!(
        list_lines(told),
        [
            "Hand 1:",
            "- Hedvig Storm buys 200, and says, sly: \u{201c}Once more.\u{201d}",
        ],
        "{told}"
    );
}
