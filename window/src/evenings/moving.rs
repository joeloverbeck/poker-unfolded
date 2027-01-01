//! What moves on the table, seen on its way and once it has come to rest.

use bevy::input::ButtonState;
use bevy::input::keyboard::Key;
use bevy::prelude::{KeyCode, MouseButton, Vec2};
use bevy::window::WindowEvent;
use running_evening::{Expression, Line, To};

use super::at_the_table::table_with;
use super::*;

/// Before the flop Calla calls, and Dorn folds at once before the owner decides.
fn dorn_folds(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match (view.board.len(), view.seat) {
        (0, Seat::D) => Action::Fold,
        _ => calls(view),
    };
    vec![(SECOND, reply(question, plays))]
}

pub fn seconds(seconds: f32) -> Duration {
    Duration::from_millis((1000.0 * seconds).round() as u64)
}

/// So long after Dorn's fold has come on show. The owner decides then.
fn dorn_folded(time: Duration) -> Played {
    after_dorns_fold(time, |_| None)
}

fn after_dorns_fold(time: Duration, says: fn(&Question) -> Option<Line>) -> Played {
    let members = Answers::of(dorn_folds, |_| None).who_say(says);
    let mut hand = first_dealt(cards(HANDS, BOARD), members);
    while hand.position() < 3 {
        hand.until_due();
    }
    hand.stop_within(time);
    hand.until_due();
    assert!(hand.table().choices().is_some(), "the owner decides");
    assert!(hand.moves());
    hand
}

pub const HANDS: [&str; 4] = ["A♣ 9♦", "2♥ 3♦", "7♣ T♦", "5♥ 9♣"];
pub const BOARD: &str = "J♠ 8♠ 6♣ K♦ 4♠";

impl Played {
    /// Goes on to so long after what moves has begun.
    pub fn on_to(&mut self, time: Duration) {
        self.stop_within(time);
        self.next();
    }

    /// The middles of all cards under the deck and of those on their way there, from the lowest up.
    fn under(&mut self) -> Vec<Vec2> {
        let cards = self.areas_of("card under the deck");
        cards.into_iter().map(|card| card.center()).collect()
    }

    /// All that lies face down, with where, and all that is written.
    fn picture(&mut self) -> impl PartialEq + std::fmt::Debug + use<> {
        let lie = ["card under the deck", "deck", "covered card", "folded card"];
        (lie.map(|name| self.areas_of(name)), self.words())
    }
}

/// Dorn's fold once it has come to rest.
fn at_rest() -> Played {
    let mut hand = dorn_folded(Duration::ZERO);
    hand.next();
    hand
}

pub fn near(one: Vec2, other: Vec2) -> bool {
    one.distance(other) < 0.5
}

/// Issue #235: "The two cards leave 0.12 seconds apart, take 0.8 seconds each and end under the deck". And
/// "Every button works from the first moment", as whoever folded is seen to have done from then on too.
#[test]
fn folded_cards_slide_under_the_deck_one_after_the_other() {
    let mut rest = at_rest();
    let (ends, words) = (rest.under(), rest.words());
    // Beside Dorn's name.
    let begins = [2377.6, 2422.4].map(|x| Vec2::new(x, 1147.0));
    let mut hand = dorn_folded(Duration::ZERO);
    // The labels come softly, and nothing is seen of them yet.
    let labels = ["FOLDED", "Your decision"];
    let others = words.iter().filter(|it| !labels.contains(&&***it));
    assert!(others.eq(&hand.words()));
    assert_eq!(hand.how_many("covered card"), 4, "those of the two others");
    let cards = hand.under();
    assert!(near(cards[0], begins[0]) && near(cards[1], begins[1]));

    let mut left = [f32::MAX; 2];
    for (time, on_the_way) in [
        (0.12, [true, false]),
        (0.3, [true, true]),
        (0.5, [true, true]),
        (0.75, [true, true]),
        (0.8, [false, true]),
    ] {
        hand.on_to(seconds(time));
        let cards = hand.under();
        for card in [0, 1] {
            let place = cards[card];
            let lies = near(place, begins[card]) || near(place, ends[card]);
            assert_eq!(!lies, on_the_way[card], "card {card} after {time} s");
            let goes = place.distance(ends[card]);
            assert!(goes <= left[card] + 0.5, "card {card} turns back");
            left[card] = goes;
        }
        assert_eq!(hand.words(), words, "after {time} s");
    }
    assert!(near(hand.under()[0], ends[0]), "the first has arrived");
    hand.on_to(seconds(0.92));
    assert_eq!(hand.under(), ends, "and the second");
}

/// Everybody else calls.
fn folds(question: &Question, folder: Seat) -> Vec<(Duration, Reply)> {
    vec![(SECOND, reply(question, |view| folds_or_calls(view, folder)))]
}

fn folds_or_calls(view: &View, folder: Seat) -> Action {
    match view.seat == folder {
        true => Action::Fold,
        false => calls(view),
    }
}

/// The first picture of a fold in this place, when this one has the deck.
fn folded_by(folder: Seat, button: Seat) -> Played {
    let sends: Sends = match folder {
        Seat::A => slowly,
        Seat::B => |question, _| folds(question, Seat::B),
        Seat::C => |question, _| folds(question, Seat::C),
        Seat::D => |question, _| folds(question, Seat::D),
    };
    let members = Answers::of(sends, |_| None);
    let mut hand = at_the_table(table_with(button, [200; 4]), cards(HANDS, BOARD), members);
    loop {
        hand.stop_within(Duration::ZERO);
        hand.goes_on(|view| folds_or_calls(view, folder));
        if hand.how_many("card under the deck") == 2 {
            return hand;
        }
        hand.next();
    }
}

/// Issue #262: "The deck is up when the first of the two cards reaches it, and comes down once both are below it.
/// The cards slide in flat on the table. It is so for every seat that folds and every seat that has the deck, also
/// for a dealer who folds." The times are those of the film of round 9: when the first card gets to the deck, when
/// the deck begins to come down, and when it lies there.
#[test]
fn the_deck_rises_for_the_cards_of_whoever_folds() {
    use Seat::{A, B, C, D};
    for (button, folder, gets_there, sinks, lies) in [
        (A, A, 0.595, 0.840, 1.140),
        (A, B, 0.608, 0.821, 1.121),
        (A, C, 0.694, 0.901, 1.201),
        (A, D, 0.707, 0.917, 1.217),
        (B, A, 0.598, 0.834, 1.134),
        (B, B, 0.579, 0.800, 1.100),
        (B, C, 0.685, 0.895, 1.195),
        (B, D, 0.701, 0.911, 1.211),
        (C, A, 0.659, 0.850, 1.150),
        (C, B, 0.666, 0.879, 1.179),
        (C, C, 0.579, 0.800, 1.100),
        (C, D, 0.656, 0.863, 1.163),
        (D, A, 0.701, 0.908, 1.208),
        (D, B, 0.704, 0.917, 1.217),
        (D, C, 0.662, 0.872, 1.172),
        (D, D, 0.598, 0.802, 1.102),
    ] {
        let which = format!("{folder:?} folds and {button:?} has the deck");
        let mut hand = folded_by(folder, button);
        let (began, rest) = (hand.now(), hand.area_of("deck"));
        let lying = 8.0;
        hand.on_to(seconds(0.2));
        assert_eq!(hand.area_of("deck"), rest, "{which}: it waits");
        assert!(hand.shadows_of("card under the deck")[0] > lying + 5.0);
        for time in [gets_there, sinks - 0.02] {
            hand.on_to(seconds(time));
            let up = rest.center() - Vec2::new(0.0, 26.0);
            let deck = hand.area_of("deck");
            assert!(near(deck.center(), up), "{which}: up after {time} s");
            assert!(deck.width() > 1.08 * rest.width());
            let first = hand.shadows_of("card under the deck")[0];
            assert!(first < lying + 0.1, "{which}: flat after {time} s");
        }
        assert!(hand.shadows_of("card under the deck")[1] < lying + 0.1);
        for card in hand.areas_of("card under the deck") {
            assert!(!card.intersect(rest).is_empty(), "{which}: both are there");
        }
        hand.on_to(seconds(lies - 0.05));
        assert!(hand.area_of("deck").min.y < rest.min.y, "{which}");
        hand.next();
        assert_eq!(hand.area_of("deck"), rest);
        let took = (hand.now() - began).as_secs_f32();
        assert!((took - lies).abs() < 0.015, "{which}: {took} s");
    }
}

/// Issue #235: "The two cards [...] end under the deck, the owner's included. Their faces don't show on the
/// way." And the story of #229: they stay dimmed in place, with two backs at the left.
#[test]
fn your_folded_cards_slide_there_face_down() {
    let mut hand = at_rest();
    let (dorns, yours) = (hand.under(), [hand.card("yours 1"), hand.card("yours 2")]);
    let pictures = yours.map(|card| hand.pictures_on(card).len());
    hand.stop_within(Duration::ZERO);
    hand.act(Action::Fold);
    let cards = hand.areas_of("card under the deck");
    for (back, card) in cards[2..].iter().zip(yours) {
        assert!(
            near(back.center(), card.center()),
            "{back:?} covers {card:?}"
        );
        assert!((back.width() - card.width()).abs() < 1.0);
    }
    assert_eq!(hand.how_many("folded card"), 2);

    hand.on_to(seconds(0.5));
    let cards = hand.under();
    assert_eq!(cards[..2], dorns, "they stay where they are");
    assert!(cards[2..].iter().all(|card| !dorns.contains(card)));
    hand.next();
    let deck = hand.area_of("deck");
    for card in hand.areas_of("card under the deck") {
        assert!(!card.intersect(deck).is_empty(), "{card:?} {deck:?}");
    }
    // Yours are still there, dimmed.
    assert_eq!(yours.map(|card| hand.pictures_on(card).len()), pictures);
}

fn dorn_says_so(question: &Question) -> Option<Line> {
    (question.view.seat == Seat::D).then(|| Line {
        to: To::Table,
        words: "Not with these.".to_owned(),
        expression: Expression::AtEase,
    })
}

/// Issue #235: "Any press of a button or key finishes what is moving and does what it does today."
#[test]
fn any_press_finishes_what_moves_and_does_its_work() {
    let rest = at_rest().picture();
    // A sheet that opens over the table takes its time.
    let finishes = |hand: &mut Played, press: &str| {
        hand.on_to(Duration::ZERO);
        assert!(!hand.moves(), "it still moves after {press}");
        hand.next();
    };
    for (press, away, back, open) in [
        ("help", Press::OpenHelp, Press::CloseHelp, "help sheet"),
        ("pause", Press::Pause, Press::Resume, "resume"),
        (
            "look back",
            Press::Earlier,
            Press::BackToNow,
            "looking back",
        ),
    ] {
        let mut hand = dorn_folded(seconds(0.3));
        hand.point_at(press, |_, it| it == Some(&away));
        hand.button(ButtonState::Pressed);
        hand.button(ButtonState::Released);
        finishes(&mut hand, press);
        assert!(hand.on_show(open), "{press}");
        hand.clicks(back, 1);
        assert_eq!(hand.picture(), rest, "back from {press}");
    }

    let mut hand = dorn_folded(seconds(0.3));
    hand.click_at(Vec2::new(1536.0, 700.0));
    finishes(&mut hand, "a press on nothing");
    assert_eq!(hand.picture(), rest);

    // One of those at the side of the mouse.
    let mut hand = dorn_folded(seconds(0.3));
    hand.button(ButtonState::Pressed);
    if let Some(WindowEvent::MouseButtonInput(input)) = hand.coming.last_mut() {
        input.button = MouseButton::Back;
    }
    finishes(&mut hand, "another button");
    assert_eq!(hand.picture(), rest);

    let mut hand = dorn_folded(seconds(0.3));
    hand.edits("reply", []);
    hand.keys("h");
    finishes(&mut hand, "a letter");
    assert_eq!(hand.typed_in("reply"), "h");

    let mut hand = dorn_folded(seconds(0.3));
    hand.edits("reply", []);
    hand.key(KeyCode::Escape, Key::Escape, ButtonState::Pressed);
    finishes(&mut hand, "Escape");
    assert_eq!(hand.has_the_keyboard(), None);
    assert_eq!(hand.picture(), rest);

    let mut hand = after_dorns_fold(seconds(0.3), dorn_says_so);
    assert!(hand.says("Not with these."), "with the fold");
    hand.click("next");
    finishes(&mut hand, "Next");
    assert!(hand.table().unread().is_none());
    assert_eq!(hand.under(), at_rest().under());
}

/// Issue #235: "When the owner acts while something moves, that ends first, and their own movement follows."
#[test]
fn your_own_cards_follow_once_the_others_lie_there() {
    let mut watched = at_rest();
    let dorns = watched.under();
    watched.act(Action::Fold);

    let mut hand = dorn_folded(seconds(0.3));
    hand.stop_within(Duration::ZERO);
    hand.act(Action::Fold);
    let cards = hand.under();
    assert_eq!(cards[..2], dorns);
    let yours = ["yours 1", "yours 2"].map(|it| hand.card(it).center());
    assert!(near(cards[2], yours[0]) && near(cards[3], yours[1]));
    hand.next();
    assert_eq!(hand.picture(), watched.picture());
}

/// Issue #235: "The picture at the end is the same as without movement, whether it was watched, finished early,
/// or ran while the window was hidden or covered." And "a slow frame skips ahead".
#[test]
fn where_it_stands_depends_on_the_time_alone() {
    let mut watched = dorn_folded(seconds(0.6));
    let mut slow = dorn_folded(seconds(0.1));
    slow.stop_within(seconds(0.6));
    slow.later(seconds(0.5));
    assert_eq!(slow.under(), watched.under());
    watched.next();
    let rest = watched.picture();

    let mut hidden = dorn_folded(seconds(0.1));
    let now = hidden.now();
    hidden.later(60 * SECOND);
    assert_eq!(hidden.now(), now + 60 * SECOND, "nothing moves any more");
    assert_eq!(hidden.picture(), rest);
    // Looking back and coming back draws the same without movement.
    hidden.clicks(Press::Earlier, 1);
    hidden.clicks(Press::BackToNow, 1);
    assert_eq!(hidden.picture(), rest);
}

/// Issue #235: "Moving the pointer finishes nothing." And "The window draws picture after picture only while
/// something moves, and then sleeps as today."
#[test]
fn the_window_draws_on_only_while_something_moves() {
    let mut hand = dorn_folded(seconds(0.3));
    let there = hand.under();
    hand.move_a_little();
    assert!(hand.frame(), "it goes on");
    assert_eq!(hand.under(), there, "so does the time alone");
    hand.next();
    assert_eq!(hand.under(), at_rest().under());
    hand.move_a_little();
    assert!(!hand.frame(), "it sleeps");
}

/// Issue #235: "Nothing moves behind Help or a question, while paused or looking back". The question can come
/// without a press in the window.
#[test]
fn a_question_ends_what_moves_behind_it() {
    let mut hand = dorn_folded(seconds(0.3));
    hand.stop_within(Duration::ZERO);
    hand.presses_the_title_bar();
    assert!(hand.table().asks_to_end());
    assert!(!hand.moves());
    assert_eq!(hand.under(), at_rest().under());
}

/// Spec #229: "I want whatever is in the air in front of everything on the table". Folded cards still slide under the
/// deck, and once they lie there they are in front of nothing else.
#[test]
fn folded_cards_pass_in_front_of_everything_but_the_deck() {
    let mut hand = at_rest();
    hand.stop_within(seconds(0.4));
    hand.act(Action::Fold);
    let highest = |hand: &mut Played, name| hand.depths_of(name).into_iter().max().expect(name);
    let on_top = |hand: &mut Played| {
        let mut names = [
            "reply",
            "help",
            "card face up",
            "card under the deck",
            "deck",
        ];
        names.sort_by_key(|name| highest(hand, name));
        names[3..].to_vec()
    };
    assert_eq!(on_top(&mut hand), ["card under the deck", "deck"]);
    hand.next();
    assert_eq!(on_top(&mut hand), ["help", "reply"]);
}

/// Issue #235: "The same evening with other concealed cards moves the same way at the same times."
#[test]
fn it_moves_the_same_way_with_other_concealed_cards() {
    let [seen, other] = [HANDS, ["A♣ 9♦", "A♠ Q♠", "J♥ J♦", "K♣ K♥"]].map(|dealt_to| {
        let mut hand = dealt(cards(dealt_to, BOARD), dorn_folds);
        let mut seen = Vec::new();
        while hand.table().choices().is_none() {
            hand.stop_within(seconds(0.4));
            hand.until_due();
            seen.push((hand.now(), hand.picture()));
            hand.next();
            seen.push((hand.now(), hand.picture()));
        }
        seen
    });
    assert_eq!(seen, other);
}
