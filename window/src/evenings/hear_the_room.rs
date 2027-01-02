//! #274 and #289. The output of the window, with the same samples as the speakers receive.
use bevy::prelude::Vec2;

use super::in_the_hall::{a_folder, at_once, hall};
use super::*;
use crate::room::Start;

#[test]
fn the_two_sounds_keep_their_own_time_while_the_hall_rests() {
    let place = a_folder();
    let mut hall = hall(place.path(), at_once);
    hall.later(SECOND);
    assert!(!hall.draws_on());
    let mut room = hall.speakers();
    // Signed 16-bit samples from the selected takes, with the study's stereo and level 50.
    // The stove starts over at 43 while the wind continues, then the wind at 53.
    let mut passed = 0;
    for (second, expected) in [(1, [310, 102]), (43, [-223, -81]), (53, [33, -22])] {
        let mut output = vec![0.0; (second * 48000 + 1 - passed) * 2];
        room.play(&mut output);
        let last = &output[output.len() - 2..];
        for (sample, want) in last.iter().zip(expected) {
            assert!(
                (sample * 32768.0 - want as f32).abs() < 1.,
                "{second}s: {last:?}"
            );
        }
        passed = second * 48000 + 1;
    }
    assert!(!hall.draws_on());
}

const HALL: Vec2 = Vec2::new(1986., 1550.);
const TABLE: Vec2 = Vec2::new(1734., 92.);

fn heard(hand: &Played) -> f32 {
    let mut output = vec![0.; 96002];
    hand.speakers().play(&mut output);
    output[96000] * 32768.
}

#[test]
fn the_sock_and_the_last_audible_level_survive_a_restart() {
    let place = a_folder();
    let enter = || hall(place.path(), at_once);
    let mut first = enter();
    first.move_to(HALL);
    first.turns_the_wheel(-2.);
    assert!((heard(&first) - 386.).abs() < 1.);
    first.click_at(HALL);
    first.next();
    assert_eq!(first.has_the_keyboard(), Some("your name"));
    drop(first);

    let mut second = enter();
    let mut first_sound = [1.; 4096];
    second.speakers().play(&mut first_sound);
    assert_eq!(first_sound, [0.; 4096]);
    second.move_to(HALL);
    second.turns_the_wheel(1.);
    assert_eq!(heard(&second), 0.);
    second.turns_the_wheel(-1.);
    assert!((heard(&second) - 386.).abs() < 1.);
    second.writes("your name", "Nia");
    second.chooses("sit down");
    assert!(second.table().hall().is_none());
    second.click_at(TABLE);
    second.next();
    assert_eq!(heard(&second), 0.);
    second.click_at(TABLE);
    second.next();
    assert!((heard(&second) - 386.).abs() < 1.);
    drop(second);

    assert!((heard(&enter()) - 386.).abs() < 1.);
    for damaged in ["5 on", "101 muted", "80 unknown", "7", "60 muted extra"] {
        std::fs::write(place.path().join("volume.txt"), damaged).unwrap();
        assert!((heard(&enter()) - 310.).abs() < 1.);
    }
    // As with the note about evenings together, the setting must be an ordinary file.
    let other = a_folder();
    let note = place.path().join("volume.txt");
    std::fs::write(&note, "80 muted").unwrap();
    std::os::unix::fs::symlink(note, other.path().join("volume.txt")).unwrap();
    assert!((heard(&hall(other.path(), at_once)) - 310.).abs() < 1.);
}

#[test]
fn the_room_continues_through_a_hand_but_pause_focus_and_the_sock_take_precedence() {
    let place = a_folder();
    let mut hand = hall(place.path(), at_once);
    let mut room = hand.speakers();
    let mut reference = hand.speakers();
    let mut playing = || {
        let mut out = [0.; 1024];
        room.play(&mut out);
        out
    };
    hand.writes("your name", "Nia");
    hand.chooses("sit down");
    hand.watch();
    for press in [Press::OpenHelp, Press::CloseHelp] {
        hand.presses(press);
        let mut uninterrupted = [0.; 1024];
        reference.play(&mut uninterrupted);
        assert_eq!(playing(), uninterrupted);
    }
    hand.presses(Press::Pause);
    let fades = playing();
    assert!(fades.iter().any(|&v| v != 0.));
    for _ in 0..24 {
        playing();
    }
    assert_eq!(playing(), [0.; 1024]);
    hand.focus(false);
    hand.focus(true);
    assert_eq!(playing(), [0.; 1024]);
    hand.presses(Press::Resume);
    assert_ne!(playing(), [0.; 1024]);
    hand.focus(false);
    assert_eq!(playing(), [0.; 1024]);
    hand.focus(true);
    assert_ne!(playing(), [0.; 1024]);
    hand.click_at(TABLE);
    hand.next();
    assert_eq!(playing(), [0.; 1024]);
    hand.focus(false);
    hand.focus(true);
    assert_eq!(playing(), [0.; 1024]);
    hand.click_at(TABLE);
    hand.next();
    assert_ne!(playing(), [0.; 1024]);
    hand.play_to_the_end(calls);
    hand.later(SECOND);
    hand.presses(Press::ToTheSheet { after: 1 });
    assert!(hand.table().at_the_sheet());
    assert_ne!(playing(), [0.; 1024]);
    assert!(!hand.on_show("horn"));
}

#[test]
fn the_horn_leaves_the_waiting_line_and_both_fields_alone_even_during_a_drag() {
    use super::talking::{dorn_tells, who_say};
    let mut hand = who_say(dorn_tells);
    hand.listen();
    hand.writes("amount", "40");
    let before = hand.table().view().clone();
    hand.move_to(TABLE);
    hand.next();
    hand.later(SECOND);
    assert!((hand.area_of("large wave").min.x - 1940.).abs() < 1.);
    hand.click_at(Vec2::new(1796., 92.)); // The gap
    hand.next();
    assert!((heard(&hand) - 310.).abs() < 1.);
    hand.move_to(Vec2::new(1991., 92.));
    hand.mouse(ButtonState::Pressed);
    assert!((heard(&hand) - 932.).abs() < 1.);
    hand.move_to(Vec2::new(1500., 92.));
    hand.next();
    hand.later(SECOND);
    assert!((heard(&hand) - 117.).abs() < 1.);
    assert!((hand.area_of("large wave").min.x - 1940.).abs() < 1.);
    hand.mouse(ButtonState::Released);
    hand.later(SECOND);
    assert!((hand.area_of("large wave").min.x - 1820.).abs() < 1.);
    hand.move_to(TABLE);
    hand.turns_the_wheel(30.);
    assert!((heard(&hand) - 117.).abs() < 1.);
    assert_eq!(hand.has_the_keyboard(), Some("amount"));
    assert_eq!(hand.typed_in("amount"), "40");
    hand.writes("reply", "Not yet");
    hand.click_at(TABLE);
    hand.next();
    assert_eq!(heard(&hand), 0.);
    hand.click_at(Vec2::new(1812., 92.));
    hand.next();
    assert!((heard(&hand) - 117.).abs() < 1.);
    hand.turns_the_wheel(-1.);
    assert!((heard(&hand) - 131.).abs() < 1.);
    hand.move_to(Vec2::new(2006., 92.)); // One beyond the open control
    hand.turns_the_wheel(1.);
    assert!((heard(&hand) - 131.).abs() < 1.);
    hand.keys(".");
    hand.next();
    assert_eq!(hand.typed_in("reply"), "Not yet.");
    hand.has_come_to(0);
    assert_eq!(hand.table().view(), &before);
}

#[test]
fn a_waiting_window_hears_nothing_and_takes_the_setting_when_the_door_opens() {
    let place = a_folder();
    let mut first = hall(place.path(), at_once);
    let mut waiting = hall(place.path(), at_once);
    assert!(waiting.says("An evening is already on"));
    assert!(!waiting.on_show("horn"));
    assert_eq!(heard(&waiting), 0.);
    first.move_to(HALL);
    first.turns_the_wheel(-2.);
    first.click_at(HALL);
    first.next();
    drop(first);
    waiting.gets_the_keyboard_back();
    assert!(waiting.on_show("sock"));
    assert_eq!(heard(&waiting), 0.);
    waiting.click_at(HALL);
    waiting.next();
    assert!((heard(&waiting) - 386.).abs() < 1.);
}

#[test]
fn help_covers_the_horn_and_keeps_all_five_cards_clear() {
    let mut hand = known(slowly);
    while hand.table().view().board.is_empty() || hand.table().choices().is_none() {
        hand.goes_on(calls);
    }
    hand.chooses("help");
    assert!(hand.on_show("help sheet"));
    assert!(!hand.on_show("horn"));
    hand.click_at(TABLE);
    hand.next();
    assert!((heard(&hand) - 310.).abs() < 1.);
    hand.chooses("close help");
    assert!(hand.on_show("horn"));
}

#[test]
fn the_wheel_goes_only_where_it_turned_even_when_the_pointer_moves_in_the_same_frame() {
    use bevy::input::mouse::MouseScrollUnit;
    let place = a_folder();
    let mut hall = hall(place.path(), at_once);
    hall.move_to(HALL);
    hall.next();
    hall.wheel(MouseScrollUnit::Line, 2.);
    hall.point("what leaves");
    hall.next();
    hall.later(SECOND);
    assert_eq!(hall.scrolled("what leaves"), 0.);
    assert!(heard(&hall) < 310.);
    hall.wheel(MouseScrollUnit::Line, 2.);
    hall.move_to(HALL);
    hall.next();
    hall.later(SECOND);
    assert!(hall.scrolled("what leaves") > 0.);
}

#[test]
fn closing_while_holding_the_waves_keeps_the_level_and_leaves_the_reading_in_place() {
    let place = a_folder();
    let mut first = hall(place.path(), at_once);
    first.later(SECOND);
    first.turn_the_wheel("what leaves", 2.);
    first.later(SECOND);
    let read = first.scrolled("what leaves");
    assert!(read > 0.);
    first.move_to(HALL);
    first.turns_the_wheel(1.);
    first.later(SECOND);
    assert_eq!(first.scrolled("what leaves"), read);
    first.move_to(Vec2::new(2212., 1550.));
    first.mouse(ButtonState::Pressed);
    first.point("what leaves");
    first.next();
    first.turns_the_wheel(1.);
    first.later(SECOND);
    assert_eq!(first.scrolled("what leaves"), read);
    assert!((heard(&first) - 117.).abs() < 1.);
    first.asks_to_close();
    drop(first);
    assert!((heard(&hall(place.path(), at_once)) - 117.).abs() < 1.);
}

#[test]
fn a_wheel_step_changes_the_sound_while_the_gold_is_still_on_its_way_back() {
    use crate::moving::ms;
    let place = a_folder();
    let mut hall = hall(place.path(), at_once);
    hall.click_at(HALL);
    hall.next();
    hall.later(SECOND);
    hall.click_at(HALL);
    hall.next();
    hall.later(ms(60));
    let coming = hall.areas_of("gold on a wave");
    assert_eq!(coming.len(), 1);
    hall.turns_the_wheel(-1.);
    assert!(heard(&hall) > 310.);
    assert_eq!(hall.areas_of("gold on a wave"), coming);
    hall.later(SECOND);
    let gold = hall.areas_of("gold on a wave");
    assert_eq!(gold.len(), 2);
    // At 55 the middle wave is 65% full. Each tip rounds to a display pixel.
    let half = 56. * 1.45 * 0.65 / 2.;
    assert!((gold[1].min.y - (HALL.y - half)).abs() <= 0.5, "{gold:?}");
    assert!((gold[1].max.y - (HALL.y + half)).abs() <= 0.5, "{gold:?}");
}

#[test]
fn the_hall_waves_and_sock_reverse_in_flight_and_come_to_rest() {
    use crate::moving::ms;
    let place = a_folder();
    let mut hall = hall(place.path(), at_once);
    hall.later(SECOND);
    let wave = |hall: &mut Played| hall.area_of("large wave");
    let still = wave(&mut hall);
    assert_eq!(still.min.x, 2072.);
    assert_eq!(hall.area_of("horn").center(), HALL);
    hall.move_to(HALL);
    hall.next();
    hall.later(ms(180));
    let opening = wave(&mut hall);
    assert!(opening.min.x > still.min.x && opening.min.x < 2168.);
    hall.move_to(Vec2::ONE);
    hall.next();
    assert_eq!(wave(&mut hall), opening);
    hall.later(ms(80));
    assert!(wave(&mut hall).min.x < opening.min.x);
    hall.move_to(HALL);
    hall.next();
    hall.later(ms(560));
    assert_eq!(wave(&mut hall).min.x, 2168.);
    assert!((wave(&mut hall).height() - 113.1).abs() <= 1.);
    assert!(!hall.draws_on());
    hall.click_at(HALL);
    hall.next();
    hall.later(ms(140));
    let sock = hall.area_of("sock").center();
    assert!(sock.x > HALL.x && sock.y > HALL.y);
    hall.turns_the_wheel(-1.);
    assert_eq!(hall.area_of("sock").center(), sock);
    hall.later(ms(60));
    hall.click_at(HALL);
    hall.next();
    hall.later(ms(690));
    assert!(hall.on_show("sock"));
    assert_eq!(hall.area_of("sock"), hall.area_of("horn"));
    assert!(!hall.on_show("gold on a wave"));
    assert_eq!(heard(&hall), 0.);
    hall.click_at(Vec2::new(2060., 1550.));
    hall.next();
    hall.turns_the_wheel(-1.);
    hall.later(ms(65));
    hall.turns_the_wheel(1.);
    hall.later(ms(690));
    assert!(!hall.on_show("sock"));
    let gold = hall.areas_of("gold on a wave");
    assert_eq!(gold.len(), 1);
    let small = hall.area_of("small wave");
    assert!((gold[0].height() - small.height() * 0.45).abs() < 1.);
    assert!(gold[0].center().distance(small.center()) <= 1.);
    assert!((heard(&hall) - 117.).abs() < 1.);
    hall.leaves_the_window();
    hall.later(ms(270));
    assert_eq!(wave(&mut hall), still);
    assert!(!hall.draws_on());
}

/// #289. With the window asleep, the next room goes on in the device's time.
#[test]
fn the_house_can_be_heard_at_long_intervals_without_another_picture() {
    let place = a_folder();
    let mut hall = hall(place.path(), at_once);
    hall.later(SECOND);
    assert!(!hall.draws_on());
    let mut room = hall.speakers();
    let mut second = vec![0.; 96000];
    let mut heard = Vec::new();
    for time in 0..1200 {
        room.play(&mut second);
        for Start {
            sound,
            take,
            gain,
            pan,
        } in room.starts()
        {
            assert!(second.iter().all(|v| v.abs() < 1.));
            match sound {
                "kitchen" => assert_eq!((gain, pan), (0.61, 0.21)),
                "floor" => assert_eq!((gain, pan), (0.44, 0.08)),
                _ => panic!("unexpected {sound}"),
            }
            heard.push((time, sound, take));
        }
    }
    assert!(
        heard
            .windows(2)
            .all(|pair| (60..=100).contains(&(pair[1].0 - pair[0].0)))
    );
    let count = |sound| {
        let takes: Vec<_> = heard.iter().filter(|s| s.1 == sound).map(|s| s.2).collect();
        assert!(takes.windows(2).all(|pair| pair[0] != pair[1]));
        for take in 1..=3 {
            assert!(takes.contains(&take), "{sound} {take} missing in {heard:?}");
        }
        takes.len()
    };
    assert!(count("kitchen") > count("floor"));
    assert!(!hall.draws_on());
}

pub fn starts(room: &mut crate::room::Mixer) -> Vec<Start> {
    room.play(&mut [0.; 1024]);
    room.starts()
}

#[test]
fn one_knock_for_a_group_in_the_hall_then_chairs_and_the_door_for_a_late_arrival() {
    let place = a_folder();
    let mut hand = hall(place.path(), |seat, _| {
        let when = if seat == Seat::D { 30 } else { 5 };
        Some((when * SECOND, Ok(())))
    });
    let mut room = hand.speakers();
    hand.writes("your name", "Nia");
    hand.pass(5 * SECOND);
    hand.frame(); // When the two frames light up, before their glow settles.
    assert_eq!(hand.times("HERE"), 2);
    let knock = starts(&mut room);
    assert_eq!(knock.len(), 1);
    assert_eq!(knock[0].sound, "knocker");
    assert_eq!((knock[0].gain, knock[0].pan), (0.78, 0.29));
    hand.next();
    hand.chooses("sit down");
    assert!(hand.says("Taking a seat"));
    assert!(starts(&mut room).is_empty());
    hand.later(SECOND);
    assert!(hand.says("On the way"));
    let chairs = starts(&mut room);
    assert_eq!(chairs.len(), 2);
    assert!(chairs.iter().all(|start| start.sound == "chair"));
    assert!(chairs[0].pan < 0.);
    assert_eq!(chairs[1].pan, 0.);
    hand.later(30 * SECOND);
    assert!(hand.says("Taking a seat"));
    let alone = starts(&mut room);
    assert_eq!(alone.len(), 1);
    assert_eq!(alone[0].sound, "door");
    assert_eq!((alone[0].gain, alone[0].pan), (0.78, 0.29));
    hand.later(SECOND);
    let last = starts(&mut room);
    assert_eq!(last.len(), 1);
    assert_eq!((last[0].sound, last[0].gain), ("chair", 0.70));
    assert!(last[0].pan > 0.);
    let mut takes = [chairs[0].take, chairs[1].take, last[0].take];
    takes.sort();
    assert_eq!(takes, [1, 2, 3]);
    hand.next();
    assert!(starts(&mut room).is_empty());
}

#[test]
fn three_separate_arrivals_in_the_hall_use_all_three_knocks() {
    let place = a_folder();
    let mut hand = hall(place.path(), |seat, _| {
        let when = match seat {
            Seat::B => 5,
            Seat::C => 10,
            Seat::D => 15,
            Seat::A => unreachable!(),
        };
        Some((when * SECOND, Ok(())))
    });
    let mut room = hand.speakers();
    let mut takes = [0; 3];
    for take in &mut takes {
        hand.pass(5 * SECOND);
        hand.frame();
        let sounds = starts(&mut room);
        assert_eq!(sounds.len(), 1);
        assert_eq!(sounds[0].sound, "knocker");
        *take = sounds[0].take;
        hand.next();
    }
    takes.sort();
    assert_eq!(takes, [1, 2, 3]);
}

#[test]
fn the_door_and_chairs_wait_for_the_departure_after_the_goodbyes() {
    use super::at_the_sheet::known_who_mean;
    let leaving = || known_who_mean(|view| (view.seat != Seat::B).then_some(Afterwards::Leave));
    let together = |loud: bool| {
        let mut hand = leaving();
        let mut room = hand.speakers();
        if loud {
            hand.move_to(TABLE);
            hand.turns_the_wheel(-10.);
        }
        hand.plays_up_to_the_sheet(calls);
        hand.until_it_says("GOING HOME");
        assert!(starts(&mut room).is_empty());
        // Deal sends both away at once, before the talk would have ended.
        hand.click("deal");
        hand.frame();
        assert!(hand.table().has_left(Seat::C) && hand.table().has_left(Seat::D));
        let mut sound = vec![0.; 2 * 96000];
        room.play(&mut sound);
        let sounds = room.starts();
        assert!(
            sounds
                .iter()
                .map(|start| start.sound)
                .eq(["paper", "door", "chair", "chair"])
        );
        hand.next();
        assert!(starts(&mut room).is_empty());
        sound
    };
    // Both chairs, the door and the continuous room share one horn.
    let (ordinary, loud) = (together(false), together(true));
    assert!(loud.iter().all(|v| v.abs() < 1.));
    let at_fifty = 10_f32.powf(-9.57447 / 20.);
    assert!(
        ordinary
            .iter()
            .zip(loud)
            .all(|(a, b)| (a - b * at_fifty).abs() < 0.00001)
    );

    // Without Deal the same two leave separately, each in their own picture.
    let mut hand = leaving();
    let mut room = hand.speakers();
    hand.plays_up_to_the_sheet(calls);
    let mut last_door = None;
    for seat in [Seat::C, Seat::D] {
        while !hand.table().has_left(seat) {
            assert!(starts(&mut room).is_empty());
            let due = hand.table().due().unwrap();
            hand.pass(due.saturating_sub(hand.now()));
            hand.frame();
            if !hand.table().has_left(seat) {
                hand.next();
            }
        }
        let sounds = starts(&mut room);
        assert_eq!(sounds.len(), 2, "{seat:?} {sounds:?}");
        assert_eq!(sounds[0].sound, "door");
        assert_ne!(last_door, Some(sounds[0].take));
        last_door = Some(sounds[0].take);
        assert_eq!(sounds[1].sound, "chair");
        hand.next();
    }
}

#[test]
fn browsing_changing_the_lineup_and_reconnecting_are_quiet() {
    use super::another_member::three_at_the_left;
    use super::waking::{calla_ends_deciding, only_by_a_fresh_session};
    let place = a_folder();
    let mut hall = Played::in_the_hall(three_at_the_left(place.path(), at_once, |_| None).0);
    let mut room = hall.speakers();
    for button in ["left 2", "ask tonight", "right 1"] {
        hall.click(button);
        hall.frame();
        assert!(starts(&mut room).is_empty());
        hall.later(crate::JUST_NOW);
    }
    assert!(hall.says("Everybody is here"));

    let members =
        Answers::of(slowly, |_| None).who_doze(calla_ends_deciding, only_by_a_fresh_session);
    let mut hand = first_dealt(staged_hand::cards(), members);
    let mut room = hand.speakers();
    assert!(starts(&mut room).is_empty());
    hand.until_it_says("Calla has dozed off.");
    for _ in 0..2 {
        hand.clicks(Press::Wake(Seat::C), 1);
        assert!(starts(&mut room).is_empty());
        hand.later(3 * SECOND);
        assert!(starts(&mut room).is_empty());
    }
    hand.until_it_says("Deciding");
    assert!(starts(&mut room).is_empty());
}

const TWO_THEN_DORN: crate::answers::Comes = |seat, _| {
    let when = if seat == Seat::D { 8 } else { 5 };
    Some((when * SECOND, Ok(())))
};

#[test]
fn finishing_a_light_before_the_device_plays_it_discards_only_that_arrival() {
    let place = a_folder();
    let mut hand = hall(place.path(), TWO_THEN_DORN);
    let mut room = hand.speakers();
    hand.pass(5 * SECOND);
    hand.frame();
    hand.click("left 1");
    hand.frame();
    assert!(starts(&mut room).is_empty());
    hand.pass(3 * SECOND);
    hand.frame();
    assert_eq!(starts(&mut room).len(), 1);
    hand.next();
    assert!(starts(&mut room).is_empty());
}

#[test]
fn a_new_light_does_not_keep_a_finished_one_alive() {
    let place = a_folder();
    let mut hand = hall(place.path(), |seat, _| {
        let later = if seat == Seat::D { 40 } else { 0 };
        Some((5 * SECOND + Duration::from_millis(later), Ok(())))
    });
    let mut room = hand.speakers();
    hand.pass(5 * SECOND);
    hand.frame();
    assert_eq!(hand.times("HERE"), 2);
    hand.pass(Duration::from_millis(40));
    hand.click("left 1");
    hand.frame();
    assert!(hand.says("Everybody is here"));
    assert_eq!(starts(&mut room).len(), 1);
}

#[test]
fn even_a_brief_loss_of_focus_cuts_off_the_knocker() {
    let place = a_folder();
    let mut hand = hall(place.path(), |_, _| Some((5 * SECOND, Ok(()))));
    let mut room = hand.speakers();
    let mut loops = hand.speakers();
    hand.pass(5 * SECOND);
    hand.frame();
    let mut sound = vec![0.; 16000];
    let mut reference = sound.clone();
    room.play(&mut sound);
    loops.play(&mut reference);
    assert!(sound != reference);
    hand.gets_the_keyboard_back();
    room.play(&mut sound);
    loops.play(&mut reference);
    assert!(sound == reference);
}

#[test]
fn a_new_arrival_in_the_picture_that_regains_focus_still_sounds() {
    let place = a_folder();
    let mut hand = hall(place.path(), |_, _| Some((5 * SECOND, Ok(()))));
    let mut room = hand.speakers();
    hand.pass(5 * SECOND);
    hand.stop_within(Duration::ZERO);
    hand.gets_the_keyboard_back();
    assert!(hand.says("Everybody is here"));
    assert!(matches!(
        starts(&mut room).as_slice(),
        [Start {
            sound: "knocker",
            ..
        }]
    ));
}

#[test]
fn an_arrival_behind_the_hall_waits_until_the_table_shows() {
    use crate::going::Place;
    for finish_early in [false, true] {
        let place = a_folder();
        let mut hand = hall(place.path(), |_, _| Some((5 * SECOND, Ok(()))));
        let mut room = hand.speakers();
        hand.writes("your name", "Nia");
        hand.pass(Duration::from_millis(4900) - hand.now());
        hand.click("sit down");
        hand.frame();
        hand.pass(Duration::from_millis(150));
        hand.frame();
        assert_eq!(hand.on_its_way(Place::Hall).unwrap().there, 1.);
        assert!(starts(&mut room).is_empty());
        if finish_early {
            hand.keys("x");
        } else {
            hand.pass(Duration::from_millis(300));
        }
        hand.frame();
        assert!(
            hand.on_its_way(Place::Hall)
                .is_none_or(|hall| hall.there < 1.)
        );
        assert!(hand.says("Taking a seat"));
        assert!(matches!(
            starts(&mut room).as_slice(),
            [Start { sound: "door", .. }]
        ));
        hand.next();
        assert!(starts(&mut room).is_empty());
    }
}

#[test]
fn the_door_and_chairs_never_catch_up_after_silence() {
    for pause in [false, true] {
        let place = a_folder();
        let mut hand = hall(place.path(), TWO_THEN_DORN);
        let mut room = hand.speakers();
        hand.writes("your name", "Nia");
        hand.chooses("sit down");
        hand.later(5 * SECOND);
        assert!(matches!(
            starts(&mut room).as_slice(),
            [Start { sound: "door", .. }]
        ));
        room.play(&mut vec![0.; 9600]);
        if pause {
            hand.presses(Press::Pause);
        } else {
            hand.focus(false);
        }
        let mut sound = vec![1.; 18000];
        room.play(&mut sound);
        assert!(sound[14400..].iter().all(|&s| s == 0.));
        assert_eq!(sound[..14400].iter().any(|&s| s != 0.), pause);
        hand.later(10 * SECOND);
        assert!(starts(&mut room).is_empty());
        if pause {
            hand.click("resume");
            hand.frame();
        } else {
            hand.focus(true);
        }
        assert!(starts(&mut room).is_empty(), "pause: {pause}");
    }
}

#[test]
fn the_sock_cuts_off_a_chair_and_a_missed_entrance_stays_quiet() {
    let place = a_folder();
    let mut hand = hall(place.path(), |seat, _| {
        let when = if seat == Seat::D { 8 } else { 0 };
        Some((when * SECOND, Ok(())))
    });
    let mut room = hand.speakers();
    let mut loops = hand.speakers();
    hand.writes("your name", "Nia");
    hand.chooses("sit down");
    hand.later(SECOND);
    let mut sound = vec![0.; 32000];
    let mut reference = sound.clone();
    room.play(&mut sound);
    loops.play(&mut reference);
    assert!(sound != reference);
    assert_eq!(room.starts().len(), 2);
    hand.click_at(TABLE);
    hand.next();
    hand.later(10 * SECOND);
    room.play(&mut sound);
    loops.play(&mut reference);
    assert!(sound.iter().all(|&sample| sample == 0.));
    hand.click_at(TABLE);
    hand.next();
    room.play(&mut sound);
    loops.play(&mut reference);
    assert!(sound == reference);
    assert!(room.starts().is_empty());
}

#[test]
fn a_cup_missed_while_away_does_not_wait_for_focus() {
    let place = a_folder();
    let mut hand = hall(place.path(), at_once);
    let mut uninterrupted = hand.speakers();
    let mut second = vec![0.; 96000];
    let first = (1..=120)
        .find(|_| {
            uninterrupted.play(&mut second);
            !uninterrupted.starts().is_empty()
        })
        .expect("a cup in the first two minutes");
    let mut away = hand.speakers();
    for _ in 0..first - 1 {
        away.play(&mut second);
    }
    hand.focus(false);
    away.play(&mut second);
    assert!(second.iter().all(|&sample| sample == 0.));
    hand.focus(true);
    away.play(&mut second);
    assert!(away.starts().is_empty());
}
