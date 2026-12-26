//! The real window on an X11 display, with real input: the owner walks through the club's
//! hall and sits down, plays the staged hand from the blinds to its end, along the worked line and
//! away from it, and evenings that go on by themselves. `scripts/check-window` runs it.
//!
//! Every journey opens a window on a display of its own and shares nothing with the others, so
//! they run side by side. The ones that a player can take run at the size of the chosen still
//! and at the owner's. The short cases, the presses that come in one frame, the comparisons
//! of deals and most evenings run at the still's size.
//!
//! Expected numbers cite `docs/rules/worked-answers.md`, the key, or are labelled
//! "author-derived" with the rule of `docs/rules/house-rules.md` they follow from. What the
//! table looks like is compared with the stills that the owner chose. A passing run says that
//! the window works. How it reads is for the owner to judge.

mod after_the_hand;
mod before_the_flop;
mod between_hands;
mod concealed;
mod desk;
mod evening;
mod evening_talk;
mod finish;
mod hall;
mod refused;
mod short_cases;
mod talk;
mod what_could_change;
mod worked_hand;

use desk::{Desk, Screen};
use image::RgbImage;

/// Makes each journey at each of its sizes a test of its own. It starts at the staged hand, or
/// at the table or in the hall of `other_tables.rs` that it names.
macro_rules! journeys {
    (@open $name:ident, $size:ident) => {
        super::desk::Desk::open($name, super::desk::$size)
    };
    (@open $name:ident, $size:ident, $table:literal) => {
        super::desk::Desk::open_on($table, $name, super::desk::$size)
    };
    ($at:ident, $size:ident: $($part:ident::$journey:ident $(at $table:literal)?),* $(,)?) => {
        mod $at {
            $(
                #[test]
                #[ignore = "opens a window: run scripts/check-window"]
                fn $journey() {
                    let name = stringify!($journey);
                    let mut desk = journeys!(@open name, $size $(, $table)?);
                    super::$part::$journey(&mut desk);
                }
            )*
        }
    };
}

/// Continues past the two blinds and the two calls, one public event at a time.
fn to_your_first_decision(desk: &mut Desk) -> Screen {
    let mut screen = desk.look();
    for _ in 0..4 {
        screen = desk.press(&screen, "continue");
    }
    screen.expect("Your decision");
    assert_eq!(screen.control("continue"), None);
    screen
}

/// Calls at the first decision, and continues to the owner's decision on the flop.
fn to_the_flop(desk: &mut Desk) -> Screen {
    let decision = to_your_first_decision(desk);
    let called = desk.press(&decision, "call");
    let checked = go_on(desk, &called, "Bram checks.");
    go_on(desk, &checked, "The flop: ")
}

/// Continues by one public event, which has to be this one.
fn go_on(desk: &mut Desk, screen: &Screen, said: &str) -> Screen {
    let next = desk.press(screen, "continue");
    next.expect(said);
    next
}

/// Puts a total in the amount field and presses the button that places it.
fn place(desk: &mut Desk, screen: &Screen, button: &str, total: &str) -> Screen {
    let typed = desk.type_into(screen, "amount", total);
    desk.press(&typed, button)
}

journeys! { at_the_stills_size, STILLS:
    hall::the_owner_introduces_themselves_and_sits_down_early at "hall",
    hall::practice_leads_back_and_not_tonight_goes_home at "hall",
    hall::whoever_cannot_come_is_called_again at "hall-that-turns-dorn-away",
    evening_talk::lines_are_read_answered_and_played_through at "talking-evening",
    evening_talk::a_line_arrives_while_you_type at "talking-evening",
    evening_talk::talking_and_dealing_on_the_sheet at "evening-with-talk-after-hands",
    between_hands::topping_up_and_seeing_the_table_again at "quick-evening",
    between_hands::buying_in_again_and_dealing_early at "all-in-evening",
    between_hands::the_others_go_home_one_by_one at "evening-of-departures",
    evening::the_worked_hand_plays_by_itself at "worked-evening",
    evening::nothing_is_pulled_away at "slow-evening",
    before_the_flop::calling_brings_the_flop,
    before_the_flop::only_the_button_places_a_typed_raise,
    worked_hand::the_worked_hand_plays_to_its_end,
    worked_hand::folding_at_88_leaves_a_hand_to_watch,
    finish::a_bet_that_everyone_folds_to_ends_the_hand,
    finish::a_whole_stack_call_names_its_pots,
    finish::bram_answers_a_bet_of_40_with_30,
    refused::a_raise_over_30_adds_to_the_10_already_in,
    what_could_change::help_says_who_still_decides_and_what_a_card_could_do,
    what_could_change::after_a_fold_help_keeps_your_cards_and_who_still_decides,
    talk::dorn_speaks_while_you_decide_at_88,
    talk::space_reads_one_sentence_a_press,
    talk::focus_and_a_held_space_leave_the_sentence,
    after_the_hand::looking_back_after_the_hand_tells_only_what_you_knew,
    after_the_hand::looking_back_mid_hand_keeps_your_place,
    after_the_hand::playing_again_deals_the_same_hand_afresh,
    after_the_hand::leaving_after_this_hand_closes_the_table,
}

journeys! { at_the_owners_size, OWNERS:
    hall::the_owner_introduces_themselves_and_sits_down_early at "hall",
    hall::practice_leads_back_and_not_tonight_goes_home at "hall",
    hall::whoever_cannot_come_is_called_again at "hall-that-turns-dorn-away",
    evening_talk::lines_are_read_answered_and_played_through at "talking-evening",
    evening_talk::a_line_arrives_while_you_type at "talking-evening",
    evening_talk::talking_and_dealing_on_the_sheet at "evening-with-talk-after-hands",
    between_hands::topping_up_and_seeing_the_table_again at "quick-evening",
    between_hands::buying_in_again_and_dealing_early at "all-in-evening",
    between_hands::the_others_go_home_one_by_one at "evening-of-departures",
    evening::the_worked_hand_plays_by_itself at "worked-evening",
    evening::nothing_is_pulled_away at "slow-evening",
    before_the_flop::calling_brings_the_flop,
    before_the_flop::only_the_button_places_a_typed_raise,
    worked_hand::the_worked_hand_plays_to_its_end,
    worked_hand::folding_at_88_leaves_a_hand_to_watch,
    finish::a_bet_that_everyone_folds_to_ends_the_hand,
    finish::a_whole_stack_call_names_its_pots,
    finish::bram_answers_a_bet_of_40_with_30,
    refused::a_raise_over_30_adds_to_the_10_already_in,
    what_could_change::help_says_who_still_decides_and_what_a_card_could_do,
    what_could_change::after_a_fold_help_keeps_your_cards_and_who_still_decides,
    talk::dorn_speaks_while_you_decide_at_88,
    talk::space_reads_one_sentence_a_press,
    talk::focus_and_a_held_space_leave_the_sentence,
    after_the_hand::looking_back_after_the_hand_tells_only_what_you_knew,
    after_the_hand::looking_back_mid_hand_keeps_your_place,
    after_the_hand::playing_again_deals_the_same_hand_afresh,
    after_the_hand::leaving_after_this_hand_closes_the_table,
}

fn chosen(still: &str) -> RgbImage {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../art/rounds/");
    let still = image::open(format!("{folder}{still}.png")).expect("the chosen still");
    still.to_rgb8()
}

/// Fails unless the window draws a rectangle of the chosen still much as the still does. Another
/// program softens the edges of letters and shapes a little differently, so up to 4% may differ.
/// A few changed words in a large area are less than that, so this does not see them.
fn expect_like(screen: &Screen, still: &RgbImage, what: &str, area: (f32, f32, f32, f32)) {
    let unlike = screen.unlike(still, area);
    println!("{what}: {:.2}% unlike the still", unlike * 100.0);
    assert!(unlike < 0.04, "{what} is unlike the still: {unlike}");
}

/// Opens Help, presses the control `under` it, reads Help to the end of its column, and closes
/// it: the table is then as it was.
fn help_opens_and_closes(desk: &mut Desk, screen: &Screen, under: &str) -> Read {
    let open = desk.press(screen, "help");
    let corner = screen.still(0.0, 0.0, 400.0, 400.0);
    assert!(open.changed(screen, corner) > 0.5, "the veil covers it");
    desk.click(screen, under, 1);
    assert!(desk.look().frame == open.frame, "{under:?} is under Help");
    let read = read_help(desk, open);
    let closed = desk.press(read.last(), "close help");
    assert!(closed.frame == screen.frame, "the table is as it was");
    read
}

/// More wheel turns than any column of Help needs to reach its end.
const TO_THE_END: u32 = 40;

/// Wheel turns that scroll Help's column by less than it shows, so that a line cut at the foot
/// of one screen is whole on the next: a turn of xdotool's wheel is two lines of 42 px, so 12
/// are 1008 of the column's 1262.
const A_SCREEN: u32 = 12;

/// Help as it opens and, when its column holds more than shows, each screenful down to the
/// column's end.
struct Read {
    top: Screen,
    below: Vec<Screen>,
}

impl Read {
    fn screens(&self) -> impl Iterator<Item = &Screen> {
        std::iter::once(&self.top).chain(&self.below)
    }

    fn last(&self) -> &Screen {
        self.below.last().unwrap_or(&self.top)
    }

    /// Fails unless Help says `words` somewhere in its column.
    fn expect(&self, words: &str) -> &Self {
        let said = |screen: &Screen| screen.words().iter().any(|line| line.contains(words));
        let found = self.screens().any(said);
        assert!(
            found,
            "{words:?} is in no part of Help: {:#?}",
            self.top.words()
        );
        self
    }

    fn expect_no(&self, words: &str) -> &Self {
        for screen in self.screens() {
            screen.expect_no(words);
        }
        self
    }

    fn keep(&self, desk: &mut Desk, step: &str) {
        desk.keep(&self.top, step);
        for (index, below) in self.below.iter().enumerate() {
            let step = match index {
                0 => format!("{step}-scrolled"),
                _ => format!("{step}-scrolled-{}", index + 1),
            };
            desk.keep(below, &step);
        }
    }
}

/// Reads open Help a screenful at a time to the end of its column, which then shows its last
/// line whole.
fn read_help(desk: &mut Desk, top: Screen) -> Read {
    let mut below: Vec<Screen> = Vec::new();
    if top.control("help scrollbar").is_some() {
        loop {
            let last = below.last().unwrap_or(&top);
            let next = desk.wheel(last, "your hand in help", true, A_SCREEN);
            if next.frame == last.frame {
                break;
            }
            below.push(next);
            assert!(below.len() < TO_THE_END as usize, "the column ends");
        }
        assert!(!below.is_empty(), "the column scrolls");
    }
    Read { top, below }
}
