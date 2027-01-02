//! #292. Sheets and the two sounds that reach the owner in another window.
use super::hear_the_hand::{HORN, check_levels};
use super::hear_the_room::starts as listen;
use super::*;
use crate::room::{Mixer, Start};

fn first_picture_of_line(hand: &mut Played) {
    while !hand.waits_to_be_read() {
        hand.stop_within(Duration::ZERO);
        hand.until_due();
    }
}

#[test]
fn each_sheet_turns_once_in_the_centre_except_for_pause() {
    let mut hand = known(slowly);
    hand.watch();
    let mut room = hand.speakers();
    listen(&mut room); // The last call.
    let mut takes = Vec::new();
    for button in ["help", "close help", "open so far", "close so far"] {
        hand.click(button);
        hand.frame();
        let heard = listen(&mut room);
        let [paper] = &heard[..] else {
            panic!("{button}: {heard:?}")
        };
        assert_eq!((paper.sound, paper.gain, paper.pan), ("paper", 0.72, 0.));
        takes.push(paper.take);
        hand.next();
        assert!(listen(&mut room).is_empty());
    }
    assert!(takes.windows(2).all(|pair| pair[0] != pair[1]));
    takes[..3].sort();
    assert_eq!(takes[..3], [1, 2, 3]);
    for button in ["pause", "resume"] {
        hand.click(button);
        hand.frame();
        assert!(listen(&mut room).is_empty());
        hand.next();
    }
}

#[test]
fn continuing_closes_so_far_and_opens_the_sheet_between_hands() {
    let mut hand = known(slowly);
    hand.play_to_the_end(calls);
    hand.click("open so far");
    hand.frame();
    let mut room = hand.speakers();
    assert!(matches!(
        listen(&mut room).as_slice(),
        [Start { sound: "paper", .. }]
    ));
    hand.next();
    hand.click("continue");
    hand.frame();
    assert!(hand.table().at_the_sheet());
    let heard = listen(&mut room);
    let [close, open] = &heard[..] else {
        panic!("{heard:?}")
    };
    assert_eq!((close.sound, open.sound), ("paper", "paper"));
    assert_ne!(close.take, open.take);
    hand.next();
    assert!(listen(&mut room).is_empty());
}

fn dorn_calls_with_a_story() -> (Played, Mixer) {
    let mut hand = talking::who_say(talking::dorn_tells);
    let mut room = hand.speakers();
    first_picture_of_line(&mut hand);
    assert!(hand.says(talking::STORY[0]));
    assert!(hand.moves() && hand.table().choices().is_some());
    let heard = listen(&mut room);
    let [line] = &heard[..] else {
        panic!("{heard:?}")
    };
    assert_eq!((line.sound, line.gain, line.pan), ("line", 0.98, 0.26));
    (hand, room)
}

#[test]
fn returning_to_an_evening_does_not_repeat_a_line_or_a_decision() {
    for with_line in [false, true] {
        let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
        let mut members = Answers::of(slowly, |_| None);
        if with_line {
            members = members.who_say(talking::dorn_tells);
        }
        let mut state = underway(table, staged_hand::cards(), members);
        while state.evening.view().choices.is_none() {
            let due = state
                .evening
                .due(&*state.seats)
                .expect("up to the decision");
            state.evening.pass(due, &mut *state.seats);
        }
        let mut hand = Played::evening(state);
        let mut room = hand.speakers();
        assert_eq!(hand.waits_to_be_read(), with_line);
        assert!(hand.table().choices().is_some());
        assert!(listen(&mut room).is_empty());
        for button in ["look back", "back to now"] {
            hand.click(button);
            hand.frame();
            assert!(listen(&mut room).is_empty());
            hand.next();
        }
    }
}

#[test]
fn three_balloons_then_the_decision_after_the_last_space() {
    let (mut hand, mut room) = dorn_calls_with_a_story();
    hand.next();
    assert!(
        listen(&mut room)
            .iter()
            .all(|start| start.sound == "pot-in")
    );
    hand.writes("amount", "40");
    for sentence in talking::STORY {
        assert!(hand.says(sentence));
        assert!(listen(&mut room).is_empty());
        hand.keys(" ");
        hand.frame();
    }
    assert_eq!(hand.typed_in("amount"), "40");
    assert!(!hand.waits_to_be_read());
    let heard = listen(&mut room);
    let [tick] = &heard[..] else {
        panic!("{heard:?}")
    };
    assert_eq!((tick.sound, tick.gain, tick.pan), ("decision", 0.85, 0.));
    hand.later(3600 * SECOND);
    assert!(listen(&mut room).is_empty());
    assert!(hand.table().choices().is_some());
}

#[test]
fn away_from_the_table_only_the_two_signals_are_audible() {
    let mut hand = talking::who_say(talking::dorn_tells);
    let mut room = hand.speakers();
    hand.focus(false);
    first_picture_of_line(&mut hand);
    let mut out = vec![0.; 96000];
    room.play(&mut out);
    assert!(matches!(
        room.starts().as_slice(),
        [Start { sound: "line", .. }]
    ));
    assert!(out.iter().any(|&v| v != 0.));
    hand.next();
    hand.click("open so far");
    hand.frame();
    room.play(&mut out);
    assert!(room.starts().is_empty() && out.iter().all(|&v| v == 0.));
    hand.next();
    hand.writes("reply", "Good story.");
    hand.click("say");
    hand.frame();
    assert!(hand.on_show("balloon"));
    assert!(listen(&mut room).is_empty());
    hand.frame();
    assert!(!hand.on_show("balloon"));
    room.play(&mut out);
    assert!(matches!(
        room.starts().as_slice(),
        [Start {
            sound: "decision",
            ..
        }]
    ));
    assert!(out.iter().any(|&v| v != 0.));
    assert!(hand.table().choices().is_some() && !hand.waits_to_be_read());
    hand.focus(true);
    assert!(listen(&mut room).is_empty());
}

#[test]
fn acting_with_words_answers_the_story_without_a_tick() {
    let (mut hand, mut room) = dorn_calls_with_a_story();
    hand.writes("reply", "Not this time, Dorn.");
    assert!(listen(&mut room).iter().all(|s| s.sound == "pot-in"));
    hand.click("call");
    hand.frame();
    assert!(!hand.waits_to_be_read() && hand.table().choices().is_none());
    assert!(listen(&mut room).is_empty());
    hand.next();
    assert!(listen(&mut room).iter().all(|s| s.sound == "pot-in"));
}

#[test]
fn the_same_words_sound_again_but_the_interrupted_decision_stays_quiet() {
    use running_evening::{Asks, Expression, Line, To};
    let mut hand = talking::who_say(|question| {
        let to = match (question.seat, question.asks) {
            (Seat::D, Asks::Decide(_)) => To::Member(Seat::B),
            (Seat::B, Asks::Speak) => To::Table,
            _ => return None,
        };
        Some(Line {
            to,
            words: "Really?".into(),
            expression: Expression::Sly,
        })
    });
    let mut room = hand.speakers();
    let mut takes = Vec::new();
    for pan in [0.26, -0.26] {
        first_picture_of_line(&mut hand);
        let heard = listen(&mut room);
        let [line] = &heard[..] else {
            panic!("{heard:?}")
        };
        assert_eq!((line.sound, line.pan), ("line", pan));
        takes.push(line.take);
        hand.next();
        let landed = listen(&mut room);
        assert!(landed.iter().all(|start| start.sound == "pot-in"));
        for button in ["look back", "back to now", "next"] {
            hand.click(button);
            hand.frame();
            let starts = listen(&mut room);
            if button == "next" && pan > 0. {
                assert!(matches!(
                    starts.as_slice(),
                    [Start {
                        sound: "decision",
                        ..
                    }]
                ));
            } else {
                assert!(starts.is_empty(), "{button}: {starts:?}");
            }
            hand.next();
        }
    }
    assert_ne!(takes[0], takes[1]);
    assert!(hand.table().choices().is_some() && !hand.waits_to_be_read());
}

#[test]
fn a_line_first_heard_between_hands_stays_quiet_back_at_the_table() {
    use running_evening::{Asks, Expression, Line, To};
    let mut hand = talking::who_say(|question| {
        (question.asks == Asks::Speak).then(|| Line {
            to: To::Table,
            words: "Sixes!".into(),
            expression: Expression::Sly,
        })
    });
    hand.goes_to_the_sheet();
    let mut room = hand.speakers();
    first_picture_of_line(&mut hand);
    assert!(hand.says("Sixes!"));
    let heard = listen(&mut room);
    assert!(matches!(
        heard.as_slice(),
        [Start {
            sound: "line",
            pan: -0.26,
            ..
        }]
    ));
    hand.next();
    for button in ["see the table", "back"] {
        hand.click(button);
        hand.frame();
        let heard = listen(&mut room);
        assert!(
            matches!(heard.as_slice(), [Start { sound: "paper", .. }]),
            "{heard:?}"
        );
        hand.next();
        assert!(hand.says("Sixes!") && listen(&mut room).is_empty());
    }
}

#[test]
fn the_sock_discards_both_signals_and_pause_preserves_the_sock() {
    let mut hand = talking::who_say(talking::dorn_tells);
    let mut room = hand.speakers();
    hand.click_at(HORN);
    hand.next();
    hand.focus(false);
    first_picture_of_line(&mut hand);
    for button in ["next", "next", "next", "pause", "resume"] {
        let mut out = [1.; 4096];
        room.play(&mut out);
        assert!(room.starts().is_empty() && out == [0.; 4096]);
        hand.click(button);
        hand.frame();
    }
    hand.focus(true);
    assert!(hand.on_show("sock"));
    hand.click_at(HORN);
    hand.frame();
    assert!(listen(&mut room).is_empty());
    assert!(hand.table().choices().is_some() && !hand.waits_to_be_read());
}

#[test]
fn a_rustle_in_progress_survives_losing_focus_but_paper_does_not() {
    // The same samples without the sheet. Only the line should survive.
    let (mut reference, mut line) = dorn_calls_with_a_story();
    listen(&mut line);
    reference.focus(false);
    let mut alone = [0.; 2048];
    line.play(&mut alone);
    for pause in [true, false] {
        let (mut hand, mut room) = dorn_calls_with_a_story();
        hand.click("open so far");
        hand.frame();
        assert!(matches!(
            listen(&mut room).as_slice(),
            [Start { sound: "paper", .. }]
        ));
        hand.focus(false);
        let mut out = [0.; 2048];
        room.play(&mut out);
        assert_eq!(out, alone);
        assert!(out.iter().any(|&v| v != 0.));
        assert!(room.starts().is_empty());
        if pause {
            hand.click("pause");
        } else {
            hand.click_at(HORN);
        }
        hand.frame();
        let mut tail = vec![1.; 19200];
        room.play(&mut tail);
        assert_eq!(tail[..14400].iter().any(|&v| v != 0.), pause);
        assert!(tail[14400..].iter().all(|&v| v == 0.));
        if pause {
            hand.click("resume");
        } else {
            hand.click_at(HORN);
        }
        hand.frame();
        room.play(&mut out);
        assert!(out.iter().all(|&v| v == 0.));
        hand.focus(true);
        assert!(listen(&mut room).is_empty() && hand.waits_to_be_read());
    }
}

#[test]
fn the_horn_changes_a_line_sheet_and_tick_while_they_overlap() {
    let play = |loud: bool| {
        let mut hand = talking::who_say(talking::dorn_tells);
        if loud {
            hand.move_to(HORN);
            hand.turns_the_wheel(-10.);
        }
        let mut room = hand.speakers();
        first_picture_of_line(&mut hand);
        let mut out = vec![0.; 96000];
        room.play(&mut out[..1024]);
        hand.click("open so far");
        hand.frame();
        room.play(&mut out[1024..2048]);
        hand.writes("reply", "Good story.");
        hand.click("say");
        hand.frame();
        hand.frame(); // Say is accepted after layout. The board closes in this picture.
        room.play(&mut out[2048..6144]);
        let starts = room.starts();
        assert_eq!(
            starts.iter().map(|s| s.sound).collect::<Vec<_>>(),
            ["line", "paper", "decision", "paper"]
        );
        hand.move_to(HORN);
        hand.turns_the_wheel(if loud { 10. } else { -10. });
        room.play(&mut out[6144..]);
        assert!(room.starts().is_empty() && out.iter().all(|v| v.abs() < 1.));
        out
    };
    check_levels(play, 6144);
}
