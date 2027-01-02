//! How a member's face changes, and how what they say grows out of them. Which face they wear is in `faces`, and what
//! stands in a balloon in `talking`.
//!
//! The quotes are from issue #240, and the numbers from `art/rounds/08-pot-and-movement`.

use bevy::prelude::{Rect, Vec2};
use running_evening::{Asks, Expression, Line, To};

use super::at_the_table::{as_on_the_board, table_with};
use super::faces::{SELECTED_PLACES, all_bring_pictures, pictures, wide_left_png, wide_right_png};
use super::moving::seconds;
use super::*;
use crate::answers::Says;
use crate::played::LineOnItsWay;
use crate::portraits::{Portrait, Portraits, Reach};

/// How long a face bounces, and how much wider and lower it is at first.
const BOUNCES: f32 = 0.34;
const AT_FIRST: Vec2 = Vec2::new(1.017, 0.972);

/// How long a balloon grows, and how long the next part of a line fades in.
const GROWS: f32 = 0.4;
const FADES_IN: f32 = 0.3;

fn sly(words: &str) -> Line {
    Line {
        to: To::Table,
        words: words.to_owned(),
        expression: Expression::Sly,
    }
}

/// Everybody has a word for the table with what they do.
pub fn everybody_speaks(question: &Question) -> Option<Line> {
    matches!(question.asks, Asks::Decide(_)).then(|| sly("I\u{2019}ll look."))
}

/// Everybody has one once the hand is over.
fn after_the_hand(question: &Question) -> Option<Line> {
    (question.asks == Asks::Speak).then(|| sly("Well, well."))
}

/// Calls after more time than anything takes that moves.
fn at_leisure(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    vec![(9 * SECOND, reply(question, calls))]
}

/// The worked cards, where C decides first, then D, and B after the owner. They take their time and say this.
fn unhurried(says: Says) -> Underway {
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let members = Answers::of(at_leisure, |_| None).who_say(says);
    underway(table, staged_hand::cards(), members)
}

/// The same, where everybody brings pictures along.
pub fn with_pictures(says: Says) -> Played {
    Played::evening(all_bring_pictures(unhurried(says)))
}

/// Where a portrait of this member stands that is as wide as most.
fn place_of(seat: Seat) -> Rect {
    let mut places = SELECTED_PLACES.into_iter();
    places.find(|it| it.0 == seat).expect("a member's seat").1
}

impl Played {
    /// Plays on until somebody says something, and stays at the first moment of it.
    fn until_somebody_speaks(&mut self) {
        while !self.on_show("balloon") {
            self.next();
            self.stop_within(Duration::ZERO);
            self.goes_on(calls);
        }
    }

    /// Lets time pass until somebody has a word after the hand, and stays at the first moment of it. Says who.
    fn until_a_word_after_the_hand(&mut self) -> Seat {
        while self.table().unread().is_none() {
            self.stop_within(Duration::ZERO);
            self.until_due();
        }
        self.table().unread().expect("a line").by
    }

    /// The one picture at this member's place.
    pub fn portrait(&mut self, seat: Seat) -> Rect {
        let areas = self.portrait_areas(seat);
        assert_eq!(areas.len(), 1, "never two faces of {seat:?}: {areas:?}");
        areas[0]
    }

    /// Nothing that a member does moves any more: neither their face nor what they say.
    fn stands_still(&mut self, seat: Seat, when: &str) {
        let place = place_of(seat);
        let portrait = self.portrait(seat);
        let off = (portrait.min - place.min).abs() + (portrait.max - place.max).abs();
        assert!(off.max_element() < 2.0, "{when}: {portrait:?}");
        let balloon = self.balloon();
        assert_eq!((balloon.large, balloon.there), (1.0, 1.0), "{when}");
    }

    /// How the one balloon is seen now.
    fn balloon(&mut self) -> LineOnItsWay {
        let balloons = self.controls_on_their_way("balloon");
        assert_eq!(balloons.len(), 1);
        balloons[0]
    }
}

/// "The new face is there at once, 1.7% wider and 2.8% lower, and settles in 0.34 seconds. Two faces are never seen
/// at the same time."
#[test]
fn a_new_face_is_there_at_once_and_bounces_once() {
    let mut hand = with_pictures(everybody_speaks);
    for seat in [Seat::C, Seat::D, Seat::B] {
        hand.until_somebody_speaks();
        let first = hand.portrait(seat);
        let worn = hand.wears(seat);
        hand.on_to(seconds(0.5 * BOUNCES));
        let halfway = hand.portrait(seat);
        hand.on_to(seconds(BOUNCES));
        let rest = hand.portrait(seat);
        assert_eq!(worn, hand.wears(seat), "the new one from the first moment");
        let wider = first.size() / rest.size();
        assert!(wider.distance(AT_FIRST) < 0.001, "{seat:?}: {wider}");
        for bounces in [first, halfway] {
            let moved = bounces.center().x - rest.center().x;
            assert!(moved.abs() < 0.5, "{seat:?} stays in the middle: {moved}");
            let moved = bounces.max.y - rest.max.y;
            assert!(moved.abs() < 0.5, "{seat:?} stays on the chair: {moved}");
        }
        assert!(
            halfway.height() > rest.height() && halfway.width() < rest.width(),
            "{seat:?} bounces: {halfway:?} {rest:?}"
        );
        hand.next();
        assert_eq!(hand.portrait(seat), rest, "once");
        hand.read();
    }
}

/// Issue #276: a face that comes without a word does the same. "At the table it bounces once, as every
/// face does now, and elsewhere it only changes." And "the owner presses nothing for it".
#[test]
fn a_face_without_a_word_bounces_once_too() {
    let members = Answers::of(at_leisure, |_| None).who_wear(|question| match question.asks {
        Asks::Decide(_) => Some(Expression::Sly),
        _ => Some(Expression::AtEase),
    });
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let hand = underway(table, staged_hand::cards(), members);
    let mut hand = Played::evening(all_bring_pictures(hand));
    let calls_now = |hand: &Played| {
        let last = hand.table().view().history.last();
        matches!(last, Some(Event::Acted { seat: Seat::C, .. }))
    };
    while !calls_now(&hand) {
        hand.next();
        hand.stop_within(Duration::ZERO);
        hand.until_due();
    }
    let (first, worn) = (hand.portrait(Seat::C), hand.wears(Seat::C));
    hand.on_to(seconds(BOUNCES));
    let rest = hand.portrait(Seat::C);
    assert_eq!(
        worn,
        hand.wears(Seat::C),
        "the new one from the first moment"
    );
    let wider = first.size() / rest.size();
    assert!(wider.distance(AT_FIRST) < 0.001, "{wider}");
    hand.next();
    assert_eq!(hand.portrait(Seat::C), rest, "once");
    assert!(!hand.on_show("next"));

    hand.plays_up_to_the_sheet(calls);
    let at_first = hand.wears(Seat::C);
    while hand.wears(Seat::C) == at_first {
        hand.next();
        hand.stop_within(Duration::ZERO);
        hand.until_due();
    }
    let changed = hand.portrait_areas(Seat::C);
    hand.on_to(seconds(BOUNCES));
    assert_eq!(
        hand.portrait_areas(Seat::C),
        changed,
        "nothing bounces there"
    );
}

/// "A portrait that is wider than the others bounces around the member and not around the middle of its picture."
#[test]
fn a_wider_portrait_bounces_around_the_member() {
    let reaching = |bytes, reach| Portraits {
        others: [(Expression::Sly, Portrait::reaching(bytes, reach))].into(),
        ..pictures()
    };
    let right = reaching(wide_right_png(), Reach::Right);
    let left = reaching(wide_left_png(), Reach::Left);
    let mut hand = Played::evening(Underway {
        portraits: [(Seat::B, right), (Seat::C, left)].into(),
        ..unhurried(everybody_speaks)
    });
    for seat in [Seat::C, Seat::B] {
        while hand.table().unread().map(|it| it.by) != Some(seat) {
            hand.next();
            if hand.on_show("balloon") {
                hand.read();
            }
            hand.stop_within(Duration::ZERO);
            hand.goes_on(calls);
        }
        let first = hand.portrait(seat);
        hand.next();
        let rest = hand.portrait(seat);
        let place = place_of(seat);
        assert!(rest.width() > place.width() + 100.0, "{seat:?} is wider");
        let member = place.center().x;
        for (bounces, rests) in [(first.min.x, rest.min.x), (first.max.x, rest.max.x)] {
            let expected = member + AT_FIRST.x * (rests - member);
            assert!(
                (bounces - expected).abs() < 0.5,
                "{seat:?}: {bounces} {expected}"
            );
        }
        assert!((first.max.y - rest.max.y).abs() < 0.5, "{seat:?}");
    }
}

/// "Neither do the faces [...] beside a side pot."
#[test]
fn the_face_beside_a_side_pot_changes_without_bouncing() {
    let sends = |question: &Question, refused: u32| {
        let sends = as_on_the_board(question, refused).into_iter();
        sends.map(|(_, reply)| (9 * SECOND, reply)).collect()
    };
    let table = table_with(Seat::A, [235, 310, 260, 60]);
    let members = Answers::of(sends, |_| None);
    let hand = underway(table, staged_hand::cards(), members);
    let mut hand = Played::evening(all_bring_pictures(hand));
    while hand.pans().is_empty() {
        hand.goes_on(calls);
    }
    let thinks = hand.table().waits_for().expect("somebody thinks").0;
    let worn = hand.wears(thinks);
    assert_eq!(worn.len(), 2, "at their place and beside the pan");
    hand.stop_within(Duration::ZERO);
    hand.until_due();
    assert_ne!(hand.wears(thinks), worn);
    let first = hand.portrait_areas(thinks);
    hand.next();
    let rest = hand.portrait_areas(thinks);
    assert_eq!(first[0], rest[0], "the small one");
    assert_ne!(first[1], rest[1]);
}

/// "Neither do the faces in Help".
#[test]
fn no_face_bounces_in_help() {
    let mut hand = with_pictures(after_the_hand);
    hand.play_to_the_end(calls);
    let speaks = hand.until_a_word_after_the_hand();
    hand.clicks(Press::OpenHelp, 1);
    let first = hand.portrait_areas(speaks);
    assert_eq!(first.len(), 2, "at their place, and in their row");
    assert!(!hand.frame(), "nothing moves");
    assert_eq!(hand.portrait_areas(speaks), first);
}

/// "Neither do the faces [...] on the sheet between hands", in the rows and in the small picture of the table. Nor does
/// one bounce as the table comes back, whether the owner looks at it once more or has the next hand dealt.
#[test]
fn no_face_bounces_on_the_sheet_or_as_the_table_comes_back() {
    for (press, hand_number) in [
        (Press::ToTheTable { after: 1 }, 1),
        (Press::Deal { after: 1 }, 2),
    ] {
        let mut hand = with_pictures(after_the_hand);
        hand.plays_up_to_the_sheet(calls);
        let speaks = hand.until_a_word_after_the_hand();
        assert_eq!(hand.wears(speaks).len(), 2);
        let areas = |hand: &mut Played| {
            let small = hand.miniature_portrait_areas(speaks);
            (hand.portrait_areas(speaks), small)
        };
        let first = areas(&mut hand);
        assert!(!hand.draws_on(), "nothing moves");
        assert_eq!(areas(&mut hand), first);

        hand.stop_within(Duration::ZERO);
        hand.clicks(press, 1);
        while hand.table().at_the_sheet() {
            hand.stop_within(Duration::ZERO);
            hand.until_due();
        }
        assert_eq!(hand.hand(), hand_number);
        let first = hand.portrait(speaks);
        let worn = hand.wears(speaks);
        hand.on_to(seconds(0.1));
        assert_eq!((hand.portrait(speaks), hand.wears(speaks)), (first, worn));
    }
}

/// "A balloon grows from the tip of its tail in 0.4 seconds, from the speaker's side at every seat."
#[test]
fn a_balloon_grows_out_of_the_tip_of_its_tail() {
    let mut hand = with_pictures(everybody_speaks);
    for seat in [Seat::C, Seat::D, Seat::B] {
        hand.until_somebody_speaks();
        let mut seen = Vec::new();
        for time in [0.0, 0.1, 0.2, 0.3, GROWS] {
            hand.on_to(seconds(time));
            let words = hand.line_on_its_way("\u{201c}I\u{2019}ll look.\u{201d}");
            let next = hand.line_on_its_way("Next \u{203a}");
            let parts = [words, next].map(|it| it.expect("all of it is there"));
            seen.push((hand.balloon(), parts));
        }
        let (rest, parts_at_rest) = seen[seen.len() - 1];
        assert_eq!((rest.large, rest.there), (1.0, 1.0), "{seat:?}");
        let pointer = hand.outlines_of(crate::talk::POINTS).remove(0);
        let tip = pointer
            .into_iter()
            .max_by(|one, other| one.y.total_cmp(&other.y));
        let tip = tip.expect("its corners");
        let place = place_of(seat);
        let away = |it: Vec2| (it.x - place.center().x).abs();
        assert!(
            away(tip) < away(rest.middle),
            "{seat:?}: on the speaker's side"
        );

        let (first, _) = seen[0];
        assert!(first.large < 0.5 && first.there < 0.1, "{first:?}");
        assert!(seen.windows(2).all(|it| it[0].0.there <= it[1].0.there));
        let (late, _) = seen[3];
        assert!(late.large > 1.01, "a little too large at first: {late:?}");
        for (now, parts) in seen {
            let on_it = [(now, rest)]
                .into_iter()
                .chain(parts.into_iter().zip(parts_at_rest));
            for (now_part, rests) in on_it {
                let expected = tip + now.large * (rests.middle - tip);
                let off = now_part.middle.distance(expected);
                assert!(off < 1.0, "{seat:?}: {now_part:?} {expected}");
                assert!((now_part.large - now.large).abs() < 0.001);
            }
        }
        hand.read();
    }
}

/// "The next part of a long line fades in without the balloon growing again." And "a face that stays the same doesn't
/// bounce".
#[test]
fn the_next_part_of_a_line_fades_in() {
    let mut hand = with_pictures(|question| {
        let words = "Oh, that was unkind. I had such plans for those chips. A new coat of dark velvet cloth. Yes.";
        (question.seat == Seat::C).then(|| sly(words))
    });
    hand.until_somebody_speaks();
    hand.next();
    let (balloon, face) = (hand.balloon(), hand.portrait(Seat::C));
    hand.stop_within(Duration::ZERO);
    hand.read();
    let mut seen = Vec::new();
    for time in [0.0, 0.1, 0.2, FADES_IN] {
        hand.on_to(seconds(time));
        let words = hand.line_on_its_way("\u{201c}Yes.\u{201d}");
        seen.push(words.expect("the words").there);
        assert_eq!(hand.balloon(), balloon, "after {time} s");
        assert_eq!(hand.portrait(Seat::C), face, "after {time} s");
        let count = hand.line_on_its_way("2 of 2 \u{b7} waiting");
        assert_eq!(count.expect("the count").there, 1.0, "after {time} s");
    }
    assert!(
        seen.is_sorted() && (0.2..0.8).contains(&seen[1]),
        "{seen:?}"
    );
    assert_eq!((seen[0], seen[3]), (0.0, 1.0));
    assert!(!hand.frame(), "nothing else moves");
}

/// "A line that comes with an action, and one that comes while chips or cards move, has its balloon and its face at
/// once."
#[test]
fn a_line_comes_at_once_while_chips_or_cards_move() {
    let raises: Sends =
        |question, _| vec![(9 * SECOND, reply(question, |_| Action::Raise { to: 20 }))];
    let folds: Sends = |question, _| vec![(9 * SECOND, reply(question, |_| Action::Fold))];
    for sends in [raises, folds] {
        let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
        let members = Answers::of(sends, |_| None).who_say(everybody_speaks);
        let hand = underway(table, staged_hand::cards(), members);
        let mut hand = Played::evening(all_bring_pictures(hand));
        hand.until_somebody_speaks();
        let (face, balloon) = (hand.portrait(Seat::C), hand.balloon());
        assert!(hand.moves() && balloon.large < 0.5);
        hand.on_to(seconds(GROWS));
        assert!(hand.moves(), "the chips or the cards still do");
        hand.stands_still(Seat::C, "after 0.4 s");
        assert!(hand.portrait(Seat::C).width() < face.width());
    }
}

/// "\"Next\" works from the first moment, and what waits to be read stays until the owner reads on, as today."
#[test]
fn next_works_from_the_first_moment() {
    let reads: [fn(&mut Played); 2] = [|hand| hand.click("next"), |hand| hand.keys(" ")];
    for reads in reads {
        let mut hand = with_pictures(everybody_speaks);
        hand.until_somebody_speaks();
        let place = hand.area_of("next");
        hand.later(60 * SECOND);
        hand.stands_still(Seat::C, "after a minute");
        assert_eq!(hand.area_of("next"), place, "it is pressed in one place");

        let mut hand = with_pictures(everybody_speaks);
        hand.until_somebody_speaks();
        let line = hand.table().unread().expect("a line").number;
        reads(&mut hand);
        hand.stop_within(Duration::ZERO);
        hand.next();
        assert!(hand.table().unread().is_none_or(|it| it.number != line));
        assert!(!hand.on_show("balloon"));
    }
}

/// Spec #229: "Any press of a button or key finishes it". And "Nothing moves behind Help or a question, while paused or
/// looking back", nor does it once the owner comes back to what they have seen.
#[test]
fn what_a_press_has_finished_does_not_move_again() {
    let mut hand = with_pictures(everybody_speaks);
    hand.until_somebody_speaks();
    let now = hand.now();
    hand.click_at(Vec2::new(1536.0, 760.0));
    hand.frame();
    assert_eq!(hand.now(), now);
    hand.stands_still(Seat::C, "a press on nothing");

    for (away, back) in [
        (Press::OpenHelp, Press::CloseHelp),
        (Press::Pause, Press::Resume),
        (Press::Earlier, Press::BackToNow),
    ] {
        let mut hand = with_pictures(everybody_speaks);
        hand.until_somebody_speaks();
        hand.stop_within(Duration::ZERO);
        hand.clicks(away, 1);
        let there = hand.portrait(Seat::C);
        hand.next();
        assert_eq!(hand.portrait(Seat::C), there, "{away:?}");
        hand.stop_within(Duration::ZERO);
        hand.clicks(back, 1);
        hand.stands_still(Seat::C, &format!("back from {away:?}"));
    }
}
