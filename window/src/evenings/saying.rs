//! The field in which the owner writes, and "Say", which says what stands in it without an action.
//!
//! Issue #183 says how the field grows, where "Say" stands, when it opens, and what stays in the
//! field.

use bevy::math::{Rect, Vec2};
use running_evening::{Asks, Expression, LETTERS, LONGEST_LINE, Line, To};

use super::in_the_hall::{a_folder, at_once, seated_with};
use super::talking::who_say;
use super::*;
use crate::going::Place;
use crate::paint::STILL;

/// The place of "Say" on the page of round 5: "Say, Fold, Call, Raise, 132 high: 2204, 2390, 2590 and
/// 2814, 1506, widths 176, 190, 214 and 226".
const SAY: Rect = Rect {
    min: Vec2::new(2204.0, 1506.0),
    max: Vec2::new(2380.0, 1638.0),
};

/// Calla says something to the owner as she calls.
fn calla_asks(question: &Question) -> Option<Line> {
    let asks = question.seat == Seat::C && question.asks != Asks::Speak;
    (asks && question.view.board.is_empty()).then(|| Line {
        to: To::Member(Seat::A),
        words: "Are you going to be bold this time?".to_owned(),
        expression: Expression::Sly,
    })
}

impl Played {
    fn presses_say(&mut self) {
        self.click("say");
        self.next();
    }

    /// "Say" is closed without words, open with some, and says them, always at its place.
    fn say_opens_with_words(&mut self, when: &str) {
        for nothing in ["", "   "] {
            self.writes("reply", nothing);
            assert!(!self.on_show("say"), "{when}: {nothing:?}");
            assert_eq!(self.area_of("say, closed"), SAY, "{when}");
            self.can_all_be_read();
        }
        let words = format!("This is what I say: {when}");
        self.writes("reply", &words);
        assert!(!self.on_show("say, closed"), "{when}");
        assert_eq!(self.area_of("say"), SAY, "{when}");
        self.can_all_be_read();
        self.presses_say();
        assert!(self.talk_has(&words), "{when}");
        assert_eq!(self.typed_in("reply"), "", "{when}");
        assert!(!self.on_show("say") && self.on_show("say, closed"));
    }
}

/// "“Say” and Enter do the same. Neither ever places anything, and the owner's turn stays open."
#[test]
fn say_and_enter_say_the_words_alone() {
    for with_say in [true, false] {
        let mut hand = known(slowly);
        hand.watch();
        let before = hand.table().view().clone();
        hand.writes("reply", "Not this time.");
        match with_say {
            true => hand.presses_say(),
            false => {
                hand.enter();
                hand.next();
            }
        }
        assert!(hand.talk_has("Not this time."), "with Say: {with_say}");
        assert_eq!(hand.typed_in("reply"), "");
        assert_eq!(hand.table().view(), &before, "nothing is placed");
        assert!(!hand.buttons_are_closed(), "the turn stays open");
        // The next words can follow at once. A Space among them is a letter.
        hand.keys("Or is it");
        hand.next();
        assert_eq!(hand.typed_in("reply"), "Or is it", "with Say: {with_say}");
    }
}

/// "“Say” is closed while the field is empty or holds only spaces. Otherwise it opens at any time at
/// which the owner can speak today, also after a fold and while somebody else decides." It stands
/// "always at the same place".
#[test]
fn say_opens_whenever_the_owner_can_speak() {
    let place = a_folder();
    let mut table = seated_with(place.path(), at_once, ["Lucian", "Hedvig", "Casimir"]);
    assert!(table.table().is_arriving());
    table.say_opens_with_words("before the first hand");

    let mut hand = known(slowly);
    while hand.position() < 2 {
        hand.until_due();
    }
    assert!(hand.table().choices().is_none());
    hand.say_opens_with_words("while somebody else decides");
    hand.watch();
    hand.say_opens_with_words("at the decision");
    hand.act(Action::Fold);
    hand.say_opens_with_words("after a fold");
    hand.play_to_the_end(calls);
    hand.say_opens_with_words("after the hand");
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.presses(Press::ToTheTable { after: 1 });
    hand.say_opens_with_words("back at the table");

    let mut hand = who_say(calla_asks);
    while !hand.on_show("balloon") {
        hand.until_due();
    }
    hand.say_opens_with_words("while a line waits");
    assert!(!hand.on_show("balloon"), "it is answered");
}

/// What a sentence of 200 characters looks like.
pub const LONG: &str = "Not this time. Watch me be sensible, and all of you can write it down. Petronella \
                    may laugh as much as she likes, because tomorrow I shall still have my chips and \
                    she will only have her good mood.";

impl Played {
    /// All that stands in the field can be seen: it is not scrolled, and no word leaves it.
    fn all_words_show(&mut self) {
        let [shows, words] = self.reach_in("reply");
        assert_eq!(self.scrolled_in("reply"), 0.0, "{shows:?}");
        let whole = shows.inflate(1.0);
        assert!(whole.contains(words.max), "{words:?} leaves {shows:?}");
        let field = self.area_of("field");
        assert!(field.contains(shows.min) && field.contains(shows.max));
    }
}

/// The widest of all the letters that can be said, in the typeface of the field.
fn the_widest_letter() -> char {
    let width = |letter: &char| crate::keys::TYPED.width_of(&letter.to_string());
    let letters = LETTERS.iter().flat_map(|(first, last)| *first..=*last);
    letters
        .max_by(|one, other| width(one).total_cmp(&width(other)))
        .expect("letters")
}

impl Played {
    /// This line and "So far" stand over the field, side by side, and can be read there.
    fn stands_over_the_field(&mut self, line: &str) {
        let [field, button] = ["field", "open so far"].map(|it| self.area_of(it));
        let place = self.place_of(line);
        let place = place.unwrap_or_else(|| panic!("no {line:?} in {:#?}", self.words()));
        for above in [button, place] {
            let gap = field.min.y - above.max.y;
            assert!((0.0..50.0).contains(&gap), "{above:?} over {field:?}");
        }
        assert!(place.max.x < button.min.x, "{line:?} reaches \"So far\"");
        let problems = self.unreadable().into_iter();
        let about_it = |it: &String| it.contains(line) || it.contains("\"So far\"");
        let problems: Vec<String> = problems.filter(about_it).collect();
        assert_eq!(problems, Vec::<String>::new());
    }
}

/// "The field's lower edge stays, and it grows upwards with its text. No button moves, and no word is
/// hidden, up to the longest line of 200 characters in the widest letters." The page of round 5 has
/// the empty field: "836 × 86, 2204, 1412. Its lower edge stays, and it grows upwards".
#[test]
fn the_field_grows_upwards_with_its_words() {
    let widest = the_widest_letter().to_string().repeat(LONGEST_LINE);
    let mut hand = known(slowly);
    hand.watch();
    let buttons = [
        "help", "fold", "call", "raise", "least", "less", "amount", "more", "most", "pause",
    ];
    let before = buttons.map(|it| hand.area_of(it));
    let empty = Rect::new(2204.0, 1412.0, 3040.0, 1498.0);
    assert_eq!(hand.area_of("field"), empty);
    let mut tall = empty.height();
    for (words, grows) in [
        ("Not this time.", false),
        // On the board with words these take two rows.
        (&LONG[..70], true),
        (LONG, true),
        (&LONG.to_uppercase(), true),
        (&widest, true),
    ] {
        hand.writes("reply", words);
        hand.all_words_show();
        let field = hand.area_of("field");
        assert_eq!(field.height() > tall, grows, "{words:?}");
        tall = field.height();
        assert_eq!((field.min.x, field.max), (empty.min.x, empty.max));
        assert_eq!(buttons.map(|it| hand.area_of(it)), before, "{words:?}");
    }
    hand.presses_say();
    assert_eq!(hand.area_of("field"), empty);
}

/// "Words that can't be said stay in the field, and the reason shows." On the board with words the
/// line above the field stands over the taller one, and so does the button beside it.
#[test]
fn what_stands_over_the_field_makes_room_for_it() {
    let mut hand = known(slowly);
    hand.watch();
    let line = "Dorn calls 2. You have 1 in.";
    let widest = the_widest_letter().to_string().repeat(LONGEST_LINE - 13);
    let mail = "a@b.example, ";
    for words in ["", &LONG[..57], &LONG[..187], &widest] {
        hand.writes("reply", &format!("{mail}{words}"));
        hand.stands_over_the_field(line);
        hand.enter();
        hand.next();
        hand.stands_over_the_field("Not said: it has an email address");
        assert_eq!(hand.typed_in("reply"), format!("{mail}{words}"));
        hand.all_words_show();

        // "So far" opens over what the field leaves free, and closes at the same place.
        let button = hand.area_of("open so far");
        hand.clicks(Press::OpenSoFar, 1);
        assert_eq!(hand.area_of("close so far"), button);
        assert!(hand.area_of("so far panel").max.y < button.min.y);
        hand.so_far_can_be_read();
        hand.clicks(Press::CloseSoFar, 1);
    }
    hand.writes("reply", "");
    hand.stands_over_the_field(line);
    hand.can_all_be_read();
}

/// Bram has the longest line after the hand.
fn bram_goes_on_at_length(question: &Question) -> Option<Line> {
    let words = "Seven wide women waited while Willem won. ".repeat(5);
    let words: String = words.chars().take(LONGEST_LINE).collect();
    let after = question.asks == Asks::Speak && question.view.settlement.is_some();
    (after && question.seat == Seat::B).then(|| Line {
        to: To::Member(Seat::A),
        words: words.trim_end().to_owned(),
        expression: Expression::Sly,
    })
}

/// The field between two hands wraps and grows upwards too, and what stands above it makes room.
#[test]
fn the_field_on_the_sheet_grows_upwards_with_its_words() {
    let widest = the_widest_letter().to_string().repeat(LONGEST_LINE);
    let mut hand = who_say(bram_goes_on_at_length);
    hand.plays_up_to_the_sheet(calls);
    let thinks = "Bram is thinking of something to say\u{2026}";
    while !hand.says(thinks) {
        hand.until_due();
    }
    let empty = Rect::new(1853.0, 1217.0, 2967.0, 1293.0);
    let buttons = ["deal", "top up", "pause", "leave"].map(|it| hand.area_of(it));
    for line_waits in [false, true] {
        if line_waits {
            hand.listen();
        }
        for words in ["", LONG, &widest] {
            hand.writes("reply", words);
            hand.all_words_show();
            let field = hand.area_of("field");
            assert_eq!((field.min.x, field.max), (empty.min.x, empty.max));
            assert_eq!(field.min.y < empty.min.y, !words.is_empty());
            assert_eq!(
                ["deal", "top up", "pause", "leave"].map(|it| hand.area_of(it)),
                buttons
            );
            let above = match line_waits {
                true => hand.area_of("line on show"),
                false => hand.place_of(thinks).expect("who is thinking"),
            };
            assert!(above.max.y < field.min.y, "{above:?} over {field:?}");
            let list = hand.area_of("so far");
            assert!(
                list.max.y < above.min.y && list.height() > 200.0,
                "{list:?}"
            );
            hand.can_all_be_read();
        }
    }
}

/// #191: a press on any action takes the words and clears the field.
#[test]
fn each_action_takes_the_words_on_its_button() {
    for action in [
        Action::Fold,
        Action::Call,
        Action::Raise { to: 40 },
        Action::Check,
        Action::Bet { to: 20 },
    ] {
        let mut hand = known(slowly);
        hand.watch();
        if matches!(action, Action::Check | Action::Bet { .. }) {
            hand.act(Action::Call);
            hand.watch();
        }
        hand.writes("reply", "Not this time, Dorn.");
        assert_eq!(hand.times("“"), 3);
        hand.act(action);
        assert_eq!(hand.typed_in("reply"), "", "{action:?}");
        let evening = hand.table().evening().unwrap();
        let [said] = evening.said() else {
            panic!("one line with {action:?}")
        };
        assert_eq!(said.words, "Not this time, Dorn.");
        assert!(said.with_action && said.at == evening.view().moment);
        assert!(
            matches!(evening.view().history.last(), Some(Event::Acted { action: placed, .. }) if *placed == action)
        );
    }
}

#[test]
fn a_new_line_or_a_refusal_leaves_the_words_and_decision_intact() {
    let mut hand = who_say(super::talking::dorn_tells);
    hand.writes("reply", "Here goes.");
    hand.listen();
    let before = hand.table().view().clone();
    let refused = |hand: &mut Played, action, words: &str, why| {
        hand.click(action);
        hand.next();
        assert_eq!(hand.table().view(), &before);
        assert_eq!(hand.typed_in("reply"), words);
        assert!(hand.says(why), "{:?}", hand.words());
        assert!(hand.on_show("balloon"));
        assert_eq!(hand.table().evening().unwrap().said().len(), 1);
    };
    refused(
        &mut hand,
        "fold",
        "Here goes.",
        "Dorn’s line waits. Read it first",
    );
    hand.writes("reply", "");
    hand.writes("reply", "nobody@example.org");
    refused(&mut hand, "fold", "nobody@example.org", "Not said");
    hand.writes("amount", "");
    refused(&mut hand, "raise", "nobody@example.org", "Not said");
    hand.writes("reply", "Here goes.");
    hand.writes("amount", "3");
    refused(&mut hand, "raise", "Here goes.", "Not placed");
    hand.act(Action::Raise { to: 40 });
    assert!(!hand.on_show("balloon"));
    assert!(hand.talk_has("Here goes."));
}

#[test]
fn a_press_out_of_turn_cannot_take_the_draft_or_the_line() {
    let mut hand = who_say(calla_asks);
    hand.writes("reply", "Well?");
    hand.listen();
    hand.click("fold, not now");
    hand.next();
    assert!(hand.on_show("balloon"));
    assert_eq!(hand.typed_in("reply"), "Well?");
    assert_eq!(hand.table().evening().unwrap().said().len(), 1);
}

#[test]
fn writing_a_reply_opens_the_actions_and_marks_them() {
    let mut hand = who_say(super::talking::dorn_tells);
    hand.listen();
    assert!(hand.says("Answer Dorn"));
    hand.writes("reply", "   ");
    assert!(hand.buttons_are_closed());
    assert_eq!(hand.times("“"), 0);
    hand.writes("reply", "Not this time, Dorn.");
    assert!(!hand.buttons_are_closed());
    assert_eq!(hand.times("“"), 3);
    hand.can_all_be_read();
    hand.click("fold");
    hand.click("fold");
    hand.next();
    assert!(!hand.on_show("balloon"));
    assert_eq!(hand.times("“"), 0);
    assert_eq!(hand.typed_in("reply"), "");
    assert_eq!(hand.table().evening().unwrap().said().len(), 2);
    assert!(hand.talk_has("Not this time, Dorn."));
}

/// "Before the first hand and on the sheet between hands words are said alone, and what is in the
/// field stays there through “Continue”, “Deal” and “Top up”."
#[test]
fn what_is_in_the_field_stays_through_everything_but_saying_it() {
    let mut hand = known(slowly);
    hand.watch();
    hand.act(Action::Call);
    hand.play_to_the_end(calls);
    hand.writes("reply", LONG);
    hand.all_words_show();
    let stays = |hand: &mut Played, after: &str| {
        hand.next();
        assert_eq!(hand.typed_in("reply"), LONG, "after {after}");
        assert!(!hand.talk_has(LONG), "after {after}");
        hand.all_words_show();
    };
    hand.presses(Press::ToTheSheet { after: 1 });
    stays(&mut hand, "Continue");
    hand.presses(Press::TopUp { after: 1 });
    stays(&mut hand, "Top up");
    // That press has taken the keyboard from the field.
    hand.click("reply");
    hand.next();
    hand.enter();
    hand.next();
    assert!(hand.talk_has(LONG), "Enter says it on the sheet");
    assert_eq!(hand.typed_in("reply"), "");
    let second = "And another thing.";
    hand.writes("reply", second);
    hand.deals();
    assert_eq!(hand.typed_in("reply"), second);
    assert!(!hand.talk_has(second));
}

/// "a line that comes while the owner writes, and a press within 0.4 seconds of a change behave as
/// today", with "Say" as with Enter. The second click of two finds nothing left to say.
#[test]
fn say_keeps_to_what_was_there_when_it_was_pressed() {
    let mut hand = who_say(calla_asks);
    hand.writes("reply", "Deal me something goo");
    while !hand.on_show("balloon") {
        hand.until_due();
    }
    assert_eq!(hand.typed_in("reply"), "Deal me something goo");
    assert_eq!(hand.has_the_keyboard(), Some("reply"));
    // The last key and the clicks come in the same frame.
    hand.keys("d");
    hand.clicks(Press::Say, 2);
    let said = |hand: &Played| hand.table().evening().unwrap().said().len();
    assert!(hand.talk_has("Deal me something good"));
    assert_eq!(said(&hand), 2, "Calla's line and the owner's");
    assert_eq!(hand.typed_in("reply"), "");
    assert!(hand.on_show("balloon"), "it came while they wrote");

    // What is written now is written with that line on show.
    hand.writes("reply", "So be it");
    hand.presses_say();
    assert!(hand.talk_has("So be it") && !hand.on_show("balloon"));
}

/// While the owner looks back there is nothing to answer, and the words wait out of sight. A press
/// within 0.4 seconds of a change of scene does nothing, on "Say" as on any other button.
#[test]
fn words_wait_while_the_owner_looks_back_and_for_a_press_that_comes_too_soon() {
    let mut hand = known(slowly);
    hand.watch();
    hand.writes("reply", "Too soon");
    hand.presses(Press::Earlier);
    assert!(
        ["say", "say, closed", "field"]
            .iter()
            .all(|it| !hand.on_show(it))
    );
    hand.presses(Press::BackToNow);
    assert_eq!(hand.typed_in("reply"), "Too soon");

    // Back from the sheet "Say" counts only once the owner can have seen it.
    hand.writes("reply", "");
    hand.plays_up_to_the_sheet(calls);
    hand.writes("reply", "Too soon");
    hand.stop_on_the_way(Duration::ZERO);
    hand.clicks(Press::ToTheTable { after: 1 }, 1);
    hand.presses_say();
    assert!(!hand.talk_has("Too soon"));
    assert_eq!(hand.typed_in("reply"), "Too soon");
    hand.later(crate::JUST_NOW);
    hand.presses_say();
    assert!(hand.talk_has("Too soon"));
}

/// Dorn's first session ends over their first decision.
fn dorn_ends_deciding(question: &Question) -> Option<Duration> {
    let decides = matches!(question.asks, Asks::Decide(_)) && question.session == 1;
    (question.seat == Seat::D && decides).then_some(SECOND)
}

/// "While it is tall it may cover the cards of the player at the right. They are free again once the
/// words are said." What it covers can't be pressed through it.
#[test]
fn a_tall_field_covers_the_member_at_the_right_until_the_words_are_said() {
    let widest = the_widest_letter().to_string().repeat(LONGEST_LINE);
    let members = Answers::of(slowly, |_| None).who_doze(dorn_ends_deciding, |_, _| None);
    let mut hand = first_dealt(staged_hand::cards(), members);
    while !hand.on_show("wake") {
        hand.until_due();
    }
    let wake = hand.area_of("wake");
    let mut covered = hand.areas_of("covered card");
    covered.retain(|it| it.min.x > hand.card("board 5").max.x);
    assert_eq!(covered.len(), 2);
    covered.push(wake);
    hand.writes("reply", &widest);
    let field = hand.area_of("field");
    assert!(covered.iter().all(|it| !it.intersect(field).is_empty()));
    // The pointer goes where "Wake" lies under the field.
    let at_wake = |hand: &mut Played| {
        hand.click("wake");
        hand.next();
    };
    at_wake(&mut hand);
    assert!(hand.on_show("wake"), "nobody is woken through the field");
    hand.writes("reply", &widest);
    hand.presses_say();
    let field = hand.area_of("field");
    assert!(covered.iter().all(|it| it.intersect(field).is_empty()));
    assert!(!hand.on_show("over the field"));
    at_wake(&mut hand);
    assert!(!hand.on_show("wake"), "now they are");
}

impl Played {
    /// Clicks this, and compares the box of the field with the rows of its words in each frame that
    /// comes of it.
    fn fits_in_every_frame(&mut self, press: Press) {
        self.point_at(&format!("{press:?}"), |_, it| it == Some(&press));
        self.button(ButtonState::Pressed);
        self.button(ButtonState::Released);
        for frame in 0.. {
            let more = self.frame();
            // On the way back to the table the field comes nearer with it.
            let near = match self.on_its_way(Place::Table) {
                Some(table) if !self.table().at_the_sheet() => table.area.width() / STILL.x,
                _ => 1.0,
            };
            if self.on_show("field") {
                let [_, words] = self.reach_in("reply");
                let rows = (words.height() / near / 44.0).round().max(1.0);
                assert!(rows <= 4.0, "{press:?}, frame {frame}: {rows} rows");
                let single = match self.table().at_the_sheet() {
                    true => 76.0,
                    false => 86.0,
                };
                let tall = self.area_of("field").height() / near;
                let wanted = single + (rows - 1.0) * 44.0;
                assert!(
                    (tall - wanted).abs() < 0.1,
                    "{press:?}, frame {frame}: {tall} for {rows} rows"
                );
            }
            if !more {
                break;
            }
            self.pass(Duration::from_millis(50));
        }
    }
}

/// The field is as tall as its words from the first frame on, wherever it comes on show again. Where it stays on
/// show it grows and shrinks softly, as `growing` tests.
#[test]
fn the_field_fits_its_words_in_every_frame() {
    let mut hand = known(slowly);
    hand.watch();
    hand.writes("reply", LONG);
    hand.presses(Press::Earlier);
    hand.fits_in_every_frame(Press::BackToNow);
    hand.play_to_the_end(calls);
    hand.writes("reply", LONG);
    hand.fits_in_every_frame(Press::ToTheSheet { after: 1 });
    hand.later(crate::JUST_NOW);
    hand.fits_in_every_frame(Press::ToTheTable { after: 1 });
}
