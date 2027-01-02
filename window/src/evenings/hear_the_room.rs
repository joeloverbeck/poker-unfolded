//! #274. The output of the window, with the same samples as the speakers receive.
use bevy::prelude::Vec2;

use super::in_the_hall::{a_folder, at_once, hall};
use super::*;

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
