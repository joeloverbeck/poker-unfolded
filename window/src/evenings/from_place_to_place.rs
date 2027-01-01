//! How the window goes from the hall to the table, and between the table and the sheet.
//!
//! The quotes are from issue #242, and the numbers from
//! `art/rounds/08-pot-and-movement/movement-around-it.mp4` and the page it was filmed from.

use bevy::input::keyboard::Key;
use bevy::prelude::{KeyCode, Rect, Vec2};

use super::at_the_sheet::{buys_in_slowly, known_who_mean, you_win_all};
use super::in_the_hall::{a_folder, at_once, hall};
use super::moving::{near, seconds};
use super::painted::dorn_speaks_after_the_hand;
use super::reacting::with_pictures;
use super::*;
use crate::going::Place;

/// How long it takes from the table to the sheet, or back.
const TO_THE_SHEET: f32 = 0.82;

/// How long it takes from the hall to the table.
const TO_THE_TABLE: f32 = 0.9;

const STILL: Rect = Rect {
    min: Vec2::ZERO,
    max: Vec2::new(3072.0, 1728.0),
};

/// Where the small picture of the table lies on the sheet.
const PICTURE: Rect = Rect {
    min: Vec2::new(86.0, 78.0),
    max: Vec2::new(1730.0, 982.0),
};

/// The worked cards once the hand is over and nothing moves any more.
fn over() -> Played {
    let mut hand = known(slowly);
    hand.play_to_the_end(calls);
    hand.next();
    hand.later(crate::JUST_NOW);
    hand
}

impl Played {
    /// Clicks what does this, and stays at the first moment of the way that it begins.
    fn sets_out(&mut self, press: Press) {
        self.stop_on_the_way(Duration::ZERO);
        self.clicks(press, 1);
    }

    /// Goes on to so long after the way has begun.
    fn on_the_way(&mut self, time: f32) {
        self.stop_on_the_way(seconds(time));
        self.next();
    }

    /// Where the table is drawn on its way, and how much is seen of what stands around it.
    fn table_on_its_way(&mut self) -> (Rect, f32) {
        let table = self.on_its_way(Place::Table).expect("the table on its way");
        (table.area, table.around)
    }
}

/// This place of the window once everything is drawn so large around that point.
fn drawn_around(point: Vec2, large: f32) -> Rect {
    Rect {
        min: point + large * (STILL.min - point),
        max: point + large * (STILL.max - point),
    }
}

fn is_at(one: Rect, other: Rect) -> bool {
    near(one.min, other.min) && near(one.max, other.max)
}

/// "After 'Continue' the table draws back in 0.82 seconds until it is exactly the small picture on the sheet, and
/// the rest of the sheet appears around it."
#[test]
fn the_table_draws_back_into_the_picture_on_the_sheet() {
    let mut hand = over();
    hand.sets_out(Press::ToTheSheet { after: 1 });
    assert_eq!(hand.table_on_its_way(), (STILL, 1.0));
    assert!(hand.on_show("sheet"), "it lies behind the table");

    hand.on_the_way(0.5 * TO_THE_SHEET);
    let (halfway, around) = hand.table_on_its_way();
    let middle = |one: Vec2, other: Vec2| one.lerp(other, 0.5);
    let there = Rect {
        min: middle(STILL.min, PICTURE.min),
        max: middle(STILL.max, PICTURE.max),
    };
    assert!(halfway.min.distance(there.min) < 6.0, "{halfway:?}");
    assert!(halfway.max.distance(there.max) < 6.0, "{halfway:?}");
    assert_eq!(around, 0.0, "only the table itself is on the sheet");

    hand.on_the_way(TO_THE_SHEET - 0.001);
    let (last, _) = hand.table_on_its_way();
    assert!(is_at(last, PICTURE), "{last:?}");
    let [on_its_way, on_the_sheet] = hand.cards_of_both_tables();
    assert!(on_its_way.len() > 10);
    assert_eq!(on_its_way.len(), on_the_sheet.len());
    for (one, other) in on_its_way.iter().zip(&on_the_sheet) {
        assert!(is_at(*one, *other), "{one:?} for {other:?}");
    }

    hand.next();
    assert_eq!(hand.on_its_way(Place::Table), None, "it has come to rest");
    assert!(hand.on_show("sheet"));
}

/// "For the next hand, and for a look at the table from the sheet, it comes nearer again the same way."
#[test]
fn the_table_comes_nearer_again_the_same_way() {
    for press in [Press::ToTheTable { after: 1 }, Press::Deal { after: 1 }] {
        let mut hand = over();
        let times = [0.001, 0.2, 0.41, 0.6, 0.819];
        hand.sets_out(Press::ToTheSheet { after: 1 });
        let there = times.map(|time| {
            hand.on_the_way(time);
            hand.table_on_its_way()
        });
        hand.next();
        hand.later(crate::JUST_NOW);

        hand.sets_out(press);
        assert!(!hand.table().at_the_sheet() && !hand.on_show("sheet"));
        for (time, (table, around)) in times.iter().zip(there).rev() {
            hand.on_the_way(TO_THE_SHEET - time);
            let (back, around_it) = hand.table_on_its_way();
            assert!(is_at(back, table), "{press:?} at {time}: {back:?}");
            assert!((around_it - around).abs() < 0.01, "{around_it} at {time}");
        }
        hand.next();
        assert_eq!(hand.on_its_way(Place::Table), None);
        assert_eq!(hand.unreadable(), Vec::<String>::new());
    }
}

/// "The cards go to the new dealer after that."
#[test]
fn the_cards_wait_until_the_table_has_come_near() {
    let mut hand = over();
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.sets_out(Press::Deal { after: 1 });
    hand.on_the_way(TO_THE_SHEET - 0.001);
    let lie = hand.areas_of("gathered card");
    assert!(lie.len() > 10 && hand.moves());
    // The first leaves 0.2 seconds after the deck has begun to rise.
    let all_move = 1.2 + 0.1 * (lie.len() - 1) as f32;
    let arrived = hand.now() + seconds(0.001);

    hand.on_to(seconds(0.25));
    assert_eq!(hand.now(), arrived + seconds(0.25));
    let moved = |hand: &mut Played| {
        let now = hand.areas_of("gathered card");
        let moved = now
            .iter()
            .filter(|it| !lie.iter().any(|lay| is_at(**it, *lay)));
        moved.count()
    };
    assert_eq!(moved(&mut hand), 1, "the first one leaves");
    hand.on_to(seconds(0.55));
    assert_eq!(moved(&mut hand), 4);
    // The first blind comes once the last card is in the deck.
    hand.next();
    assert_eq!(hand.now(), arrived + seconds(all_move));
    assert_eq!(hand.position(), 0);
    assert!(hand.table().due().expect("the first blind") >= hand.now());
}

/// "Buttons work from the first moment, and a press that was meant for the place before does nothing in the new one, as
/// today." A button is where it will be at rest, and not where it is drawn on its way.
#[test]
fn what_can_be_pressed_is_there_from_the_first_moment() {
    let mut hand = over();
    let help = hand.area_of("help");
    hand.presses(Press::ToTheSheet { after: 1 });
    let deal = hand.area_of("deal");
    let see_it = hand.area_of("see the table");
    hand.presses(Press::ToTheTable { after: 1 });

    // The second click of two finishes the way, and does nothing else.
    hand.sets_out(Press::ToTheSheet { after: 1 });
    hand.on_the_way(0.2);
    hand.click_at(deal.center());
    hand.next();
    assert_eq!(hand.on_its_way(Place::Table), None);
    assert!(hand.table().at_the_sheet() && !hand.on_show("take back"));
    hand.later(crate::JUST_NOW);
    hand.presses(Press::ToTheTable { after: 1 });

    // The table still passes in front of the sheet, and the click goes to the sheet.
    hand.sets_out(Press::ToTheSheet { after: 1 });
    hand.on_the_way(0.45);
    assert!(hand.table_on_its_way().0.contains(see_it.center()));
    hand.stop_on_the_way(Duration::ZERO);
    hand.click_at(see_it.center());
    hand.next();
    assert!(hand.table().back_at_the_table());

    // And the same at the table, which is still small.
    hand.on_the_way(0.45);
    let drawn = hand.area_of("help");
    assert!(!drawn.contains(help.center()), "{drawn:?} is on its way");
    hand.click_at(help.center());
    hand.next();
    assert!(hand.table().help_open);
    assert_eq!(hand.on_its_way(Place::Table), None);
}

/// Whatever is pressed, the window is where it goes at once, and the picture is the same as after the whole way.
#[test]
fn any_press_finishes_the_way() {
    let words = |presses: bool, press: Press| {
        let mut hand = over();
        if press != (Press::ToTheSheet { after: 1 }) {
            hand.presses(Press::ToTheSheet { after: 1 });
        }
        hand.sets_out(press);
        let arrives = hand.now() + seconds(TO_THE_SHEET);
        hand.on_the_way(0.3);
        assert!(hand.frame(), "it asks for the next picture");
        if presses {
            let left = hand.now();
            hand.key(KeyCode::ShiftLeft, Key::Shift, ButtonState::Pressed);
            hand.next();
            assert_eq!(hand.now(), left, "nothing is left to move");
        }
        hand.next();
        // What the members say meanwhile comes at its own time.
        hand.later(arrives.saturating_sub(hand.now()));
        assert_eq!(hand.on_its_way(Place::Table), None);
        assert!(!hand.frame());
        (hand.words(), hand.offered())
    };
    for press in [
        Press::ToTheSheet { after: 1 },
        Press::ToTheTable { after: 1 },
        Press::Deal { after: 1 },
    ] {
        assert_eq!(words(true, press), words(false, press), "{press:?}");
    }
}

/// "The last sheet of the evening opens in the same way", also out of the middle of a hand.
#[test]
fn the_last_sheet_opens_in_the_same_way() {
    let mut hand = known(slowly);
    hand.watch();
    hand.next();
    hand.asks_to_close();
    hand.sets_out(Press::EndIt);
    assert!(hand.table().has_ended() && hand.on_show("sheet"));
    assert_eq!(hand.table_on_its_way(), (STILL, 1.0));
    hand.on_the_way(TO_THE_SHEET - 0.001);
    assert!(is_at(hand.table_on_its_way().0, PICTURE));
    let [on_its_way, on_the_sheet] = hand.cards_of_both_tables();
    assert_eq!(on_its_way.len(), on_the_sheet.len());
    hand.next();
    assert!(hand.says("THE EVENING IS OVER"));

    // From the sheet itself there is no way to go.
    let mut hand = over();
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.presses(Press::AskToEnd);
    hand.sets_out(Press::EndIt);
    assert!(hand.table().has_ended());
    assert_eq!(hand.on_its_way(Place::Table), None);
}

/// What opens over the new place by itself has nothing move behind it.
#[test]
fn nothing_goes_on_behind_what_opens_by_itself() {
    let mut hand = over();
    hand.sets_out(Press::ToTheSheet { after: 1 });
    hand.on_the_way(0.3);
    hand.stop_within(Duration::ZERO);
    hand.presses_the_title_bar();
    assert!(hand.on_show("end it"));
    assert_eq!(hand.on_its_way(Place::Table), None);
}

/// "After 'Sit down' the hall comes nearer and fades, and the table appears behind it, in 0.9 seconds."
#[test]
fn the_hall_comes_nearer_and_fades_over_the_table() {
    let place = a_folder();
    let mut hall = hall(place.path(), at_once);
    hall.writes("your name", "Robin");
    // It comes nearer around a place on the board, above the button.
    let (towards, middle) = (Vec2::new(2519.0, 1071.4), STILL.center());
    hall.sets_out(Press::SitDown);
    assert!(hall.table().hall().is_none());
    // A quarter, half and three quarters of the time: how large the hall is, how much is seen of it, and how large
    // the table is behind it.
    let looks = [
        (0.0, 1.0, 1.0, 0.9),
        (0.25, 1.078, 1.0, 0.9156),
        (0.5, 1.25, 0.865, 0.95),
        (0.75, 1.422, 0.329, 0.9844),
        (0.999, 1.5, 0.0, 1.0),
    ];
    for (part, large, there, table) in looks {
        hall.on_the_way(part * TO_THE_TABLE);
        let seen = hall.on_its_way(Place::Hall).expect("the hall");
        let wanted = drawn_around(towards, large);
        assert!(seen.area.min.distance(wanted.min) < 2.0, "{part}: {seen:?}");
        assert!(seen.area.max.distance(wanted.max) < 2.0, "{part}: {seen:?}");
        assert!((seen.there - there).abs() < 0.01, "{part}: {seen:?}");
        let (behind, around) = hall.table_on_its_way();
        let wanted = drawn_around(middle, table);
        assert!(behind.min.distance(wanted.min) < 1.0, "{part}: {behind:?}");
        assert_eq!(around, 1.0, "all of it is there");
        assert_eq!(hall.fields_of_the_hall(), ["", "Robin"], "{part}");
    }
    hall.next();
    assert_eq!(hall.on_its_way(Place::Hall), None);
    assert_eq!(hall.fields_of_the_hall(), Vec::<String>::new());
    assert!(!hall.says("Sit down"));
}

/// The table is where its buttons are found from the first moment, and the hall in front of it takes neither clicks
/// nor keys any more.
#[test]
fn the_hall_that_fades_is_out_of_reach() {
    let place = a_folder();
    let mut hall = hall(place.path(), at_once);
    hall.writes("your name", "Robin");
    let help = Vec2::new(459.0, 1407.0);
    hall.sets_out(Press::SitDown);
    hall.keys("x");
    hall.stop_on_the_way(Duration::ZERO);
    hall.next();
    assert_eq!(hall.on_its_way(Place::Hall), None, "the key finishes it");
    assert_ne!(hall.has_the_keyboard(), Some("your name"));

    let place = a_folder();
    let mut hall = super::in_the_hall::hall(place.path(), at_once);
    hall.writes("your name", "Robin");
    let name = hall.area_of("your name").center();
    hall.sets_out(Press::SitDown);
    hall.on_the_way(0.45);
    hall.move_to(name);
    hall.stop_on_the_way(Duration::ZERO);
    hall.next();
    assert!(!hall.offered().contains(&"your name"));
    hall.click_at(help);
    hall.next();
    assert!(hall.table().help_open);
    assert_eq!(hall.on_its_way(Place::Hall), None);
}

/// "What comes next waits until every chip and card has come to rest and the numbers stand." Calla tops up after the
/// hand, and the owner goes on before its end has had its time.
#[test]
fn what_follows_the_hand_waits_until_the_sheet_is_there() {
    let mut hand = known_who_mean(|view| (view.seat == Seat::C).then_some(Afterwards::TopUp));
    while !hand.table().hand_is_over() {
        hand.next();
        hand.stop_within(crate::JUST_NOW);
        hand.goes_on(calls);
    }
    assert_eq!(hand.stack(Seat::C), 198);
    hand.sets_out(Press::ToTheSheet { after: 1 });
    assert_eq!(
        hand.stack(Seat::C),
        198,
        "the picture that draws back stays"
    );
    hand.on_the_way(TO_THE_SHEET - 0.001);
    assert_eq!(hand.stack(Seat::C), 198);
    hand.next();
    hand.until_due();
    assert_eq!(hand.stack(Seat::C), 200);
}

/// The next hand can begin by itself just as the owner goes back to the sheet. It waits until that is there, so that
/// the table doesn't jump.
#[test]
fn a_deal_that_waits_lets_the_sheet_come_first() {
    let mut hand = you_win_all(buys_in_slowly, |_| None);
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.presses(Press::Deal { after: 1 });
    hand.presses(Press::ToTheTable { after: 1 });
    while hand.stack(Seat::D) == 0 {
        hand.until_due();
    }
    let deals = hand.table().due().expect("the deal") - hand.now();
    assert!(deals < seconds(0.5), "before the sheet is there");
    hand.sets_out(Press::ToTheSheet { after: 1 });
    hand.on_the_way(TO_THE_SHEET - 0.001);
    assert_eq!(hand.hand(), 1);
    assert!(is_at(hand.table_on_its_way().0, PICTURE));
    hand.next();
    hand.stop_on_the_way(Duration::ZERO);
    hand.until_due();
    assert_eq!(hand.hand(), 2);
    assert!(is_at(hand.table_on_its_way().0, PICTURE));
}

/// Whoever said the last thing on the sheet wears the face for it there, and another one as the next hand begins. That
/// is no new face at the table, so it doesn't bounce.
#[test]
fn no_face_bounces_as_the_table_comes_nearer() {
    let mut hand = with_pictures(dorn_speaks_after_the_hand);
    hand.play_to_the_end(calls);
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.listen();
    hand.sets_out(Press::Deal { after: 1 });
    assert_eq!(hand.hand(), 2);
    // A face that bounces is wider and lower at first.
    let shape = |it: &Rect| it.width() / it.height();
    let at_first = hand.miniature_portrait_areas(Seat::D);
    assert_eq!(at_first.len(), 2, "on the sheet and at the table");
    hand.next();
    let at_rest = shape(&hand.portrait(Seat::D));
    for shape in at_first.iter().map(shape) {
        assert!((shape / at_rest - 1.0).abs() < 0.005, "{shape}, {at_rest}");
    }
}

/// "It fits a window of another shape too, full screen or not."
#[test]
fn it_fits_a_window_of_another_shape() {
    for (width, height) in [(1280.0, 1024.0), (2560.0, 1080.0)] {
        let mut hand = over();
        hand.resize(width, height, 1.0);
        let scale = (width / STILL.width()).min(height / STILL.height());
        // The bars at the sides or above and below, in pixels of the still.
        let bars = 0.5 * (Vec2::new(width, height) / scale - STILL.size());
        let lies = |it: Rect| Rect {
            min: bars + it.min,
            max: bars + it.max,
        };
        hand.sets_out(Press::ToTheSheet { after: 1 });
        let (first, _) = hand.table_on_its_way();
        assert!(is_at(first, lies(STILL)), "{first:?}");
        hand.on_the_way(TO_THE_SHEET - 0.001);
        let (last, _) = hand.table_on_its_way();
        assert!(is_at(last, lies(PICTURE)), "{last:?}");
        let [on_its_way, on_the_sheet] = hand.cards_of_both_tables();
        for (one, other) in on_its_way.iter().zip(&on_the_sheet) {
            assert!(is_at(*one, *other), "{one:?} for {other:?}");
        }
        hand.next();
        hand.later(crate::JUST_NOW);

        hand.sets_out(Press::ToTheTable { after: 1 });
        let (first, _) = hand.table_on_its_way();
        assert!(is_at(first, lies(PICTURE)), "{first:?}");
        hand.on_the_way(TO_THE_SHEET - 0.001);
        let (last, _) = hand.table_on_its_way();
        assert!(is_at(last, lies(STILL)), "{last:?}");

        let place = a_folder();
        let mut hall = hall(place.path(), at_once);
        hall.writes("your name", "Robin");
        hall.resize(width, height, 1.0);
        hall.sets_out(Press::SitDown);
        let first = hall.on_its_way(Place::Hall).expect("the hall");
        assert!(is_at(first.area, lies(STILL)), "{first:?}");
        hall.on_the_way(TO_THE_TABLE - 0.001);
        let (last, _) = hall.table_on_its_way();
        assert!(is_at(last, lies(STILL)), "{last:?}");
    }
}

/// The words in the field stay in the picture that goes, where they stood, and the field itself is at the new place.
#[test]
fn what_stands_in_the_field_goes_with_the_place_that_is_left() {
    let empty = "Say something to the table\u{2026}";
    for typed in ["", "I knew it"] {
        let stands = if typed.is_empty() { empty } else { typed };
        let mut hand = over();
        hand.writes("reply", typed);
        let field = hand.area_of("reply");
        hand.sets_out(Press::ToTheSheet { after: 1 });
        let left = |hand: &mut Played| {
            let all = hand.all_places_of(stands);
            all.iter().any(|it| near(it.min, field.min))
        };
        assert!(left(&mut hand), "{stands:?} stays where it was");
        assert!(!near(hand.area_of("reply").min, field.min));
        assert_eq!(hand.typed_in("reply"), typed);
        hand.next();
        assert!(!left(&mut hand));

        let field = hand.area_of("reply");
        hand.later(crate::JUST_NOW);
        hand.sets_out(Press::ToTheTable { after: 1 });
        let left = hand.all_places_of(stands);
        assert!(left.iter().any(|it| near(it.min, field.min)), "{left:?}");
        hand.next();
        assert_eq!(hand.times(stands), usize::from(typed.is_empty()));
    }
}

/// Dorn needs half a minute, and the others are there when the owner comes.
fn dorn_arrives(seat: Seat, _: u32) -> Option<(Duration, Result<(), running_evening::TurnedAway>)> {
    let after = if seat == Seat::D {
        30 * SECOND
    } else {
        Duration::ZERO
    };
    Some((after, Ok(())))
}

/// "In the hall a member's frame lights up when they arrive." It gets light quickly and settles softly to how every
/// frame looks whose member comes tonight.
#[test]
fn a_frame_lights_up_as_its_member_arrives() {
    let place = a_folder();
    let mut hall = hall(place.path(), dorn_arrives);
    assert!(hall.says("HERE"), "Bram and Calla are");
    assert_eq!(hall.seen_by_name("light"), []);

    let arrives = |hall: &mut Played, time: f32| {
        hall.stop_within(seconds(time));
        hall.until_due();
        assert!(hall.says("Everybody is here"));
    };
    arrives(&mut hall, 0.0);
    assert_eq!(
        hall.seen_by_name("light"),
        [],
        "it begins with the next picture"
    );
    // So much is seen of it after so long.
    let frame = hall.area_of("right 1");
    for (time, there) in [(0.125, 0.5), (0.25, 1.0), (0.725, 0.5), (1.1, 0.03)] {
        hall.on_to(seconds(time));
        let light = hall.seen_by_name("light");
        assert!(!light.is_empty(), "at {time}");
        for (area, seen) in light {
            assert!((seen - there).abs() < 0.01, "{seen} at {time}");
            assert!(frame.contains(area.center()), "only around Dorn");
        }
    }
    hall.next();
    assert_eq!(hall.seen_by_name("light"), []);
    assert!(!hall.frame());
}

/// Nothing waits for the light. What the owner types meanwhile doesn't put it out, as they write while the members
/// come. A click does, and does what it would do anyway.
#[test]
fn the_light_disturbs_nothing() {
    for clicks in [false, true] {
        let place = a_folder();
        let mut hall = hall(place.path(), dorn_arrives);
        hall.writes("your name", "Robi");
        hall.stop_within(seconds(0.25));
        hall.until_due();
        assert_ne!(hall.seen_by_name("light"), []);
        if clicks {
            hall.click("across 1");
            hall.next();
            assert!(hall.says("Calla. I say little."));
        } else {
            hall.keys("n");
            hall.stop_within(Duration::ZERO);
            hall.next();
            assert_eq!(hall.typed_in("your name"), "Robin");
        }
        assert_eq!(hall.seen_by_name("light").is_empty(), clicks);
    }
}
