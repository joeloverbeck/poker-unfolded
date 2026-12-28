//! Issue #132: what stands where on the Help sheet at each moment of a hand, and that all of it can be
//! read. What the sentences say is tested in `words/`.

use bevy::math::Rect;
use poker_unfolded::StagedMember;
use poker_words::{self as say, Side};

use super::*;
use crate::answers::calls;

const NOTHING_WRONG: Vec<String> = Vec::new();

/// The columns that scroll: the sentence beside your five cards, and the two sides.
const COLUMNS: [&str; 3] = [
    "your hand in help",
    "left side of help",
    "right side of help",
];

const BEATS_YOU: &str = "WHAT COULD BEAT YOU NOW";
const NEXT_CARD: &str = "WHAT THE NEXT CARD COULD DO";
const THE_BOARD: &str = "WHAT THE BOARD COULD GIVE YOU";
const HANDS_SHOWN: &str = "THE HANDS SHOWN";
const POTS: &str = "THE POTS";
const HEADINGS: [&str; 5] = [BEATS_YOU, NEXT_CARD, THE_BOARD, HANDS_SHOWN, POTS];

impl Played {
    fn opens_help(&mut self) {
        self.presses(Press::OpenHelp);
        assert!(self.on_show("help sheet"), "{:#?}", self.words());
    }

    /// The headings on show, from the left to the right.
    fn headings(&mut self) -> Vec<&'static str> {
        let mut headings: Vec<_> = HEADINGS
            .into_iter()
            .filter_map(|heading| Some((self.place_of(heading)?.min.x, heading)))
            .collect();
        headings.sort_by(|one, other| one.0.total_cmp(&other.0));
        headings.into_iter().map(|(_, heading)| heading).collect()
    }

    /// Every line in the columns that are on show.
    fn told(&mut self) -> Vec<Vec<String>> {
        let there = COLUMNS.into_iter().filter(|it| self.on_show(it));
        let there: Vec<_> = there.collect();
        there.into_iter().map(|it| self.lines_in(it)).collect()
    }

    /// Fails unless what lies in this column can be read down to its last line, beside a scrollbar if
    /// it takes one. Says whether it does.
    #[track_caller]
    fn reads_to_the_end(&mut self, column: &str) -> bool {
        let (sheet, shows) = (self.area_of("help sheet"), self.area_of(column));
        assert!(sheet.contains(shows.min) && sheet.contains(shows.max));
        let texts = self.texts_in(column);
        let (first, words) = texts.first().expect("a line");
        assert!(first.min.y >= shows.min.y - 1.0, "{words:?} begins above");
        for (line, words) in &texts {
            let inside = line.min.x >= shows.min.x - 1.0 && line.max.x <= shows.max.x + 1.0;
            assert!(inside, "{words:?} at {line:?} leaves {shows:?}");
        }
        let (last, words) = texts.last().expect("a line").clone();
        let scrolls = last.max.y > shows.max.y + 1.0;
        let bar = match column {
            "your hand in help" => "your hand scrollbar",
            "left side of help" => "left side scrollbar",
            _ => "right side scrollbar",
        };
        assert_eq!(self.on_show(bar), scrolls, "{column}: {bar}");
        self.turn_the_wheel(column, 1000.0);
        let (last, _) = self.texts_in(column).pop().expect("the last line");
        assert!(
            last.max.y <= shows.max.y + 1.0,
            "{words:?} is cut: {last:?}"
        );
        self.turn_the_wheel(column, -1000.0);
        scrolls
    }
}

/// The owner calls and checks to the end.
fn to_the_flop(hand: &mut Played) {
    while hand.table().view().board.is_empty() || hand.table().choices().is_none() {
        match hand.table().choices() {
            Some(_) => hand.act(calls(hand.table().view())),
            None => hand.until_due(),
        }
    }
}

/// "Everything Help says at a moment is on the sheet when it opens." What it has to say of the key's
/// flop is the game's and in `words/`, one sentence to each example.
#[test]
fn every_example_is_on_the_sheet_when_it_opens() {
    let mut hand = known(slowly);
    to_the_flop(&mut hand);
    hand.opens_help();
    assert_eq!(hand.headings(), [BEATS_YOU, NEXT_CARD]);
    let sides = say::sides(hand.table().help());
    let [Side::BeatsYou(now), Side::NextCard(next)] = sides else {
        panic!("{sides:#?}");
    };
    assert!(now.len() > 5 && next.len() > 5);
    let told = hand.told();
    assert_eq!(told[1..], [now, next]);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

/// The table of moments, on a hand that the owner plays to the showdown. The five cards and the row
/// of the owner's hand come with the flop.
#[test]
fn the_sheet_follows_the_hand() {
    let mut hand = known(slowly);
    let mut moments: Vec<(Vec<&str>, usize, bool)> = Vec::new();
    loop {
        hand.opens_help();
        let cards = hand.cards_in_help().len();
        moments.push((hand.headings(), cards, hand.says("your hand now")));
        assert!(hand.says("strongest first") && hand.says("none of these: the highest cards"));
        assert_eq!(hand.unreadable(), NOTHING_WRONG);
        hand.presses(Press::CloseHelp);
        if hand.table().hand_is_over() {
            break;
        }
        match hand.table().choices() {
            Some(_) => hand.act(calls(hand.table().view())),
            None => hand.until_due(),
        }
    }
    moments.dedup();
    assert_eq!(
        moments,
        [
            (vec![], 0, false),
            (vec![THE_BOARD], 2, false),
            (vec![BEATS_YOU, NEXT_CARD], 5, true),
            (vec![BEATS_YOU], 5, true),
            (vec![HANDS_SHOWN], 5, true),
            (vec![HANDS_SHOWN, POTS], 5, true),
        ]
    );
}

/// "The head has the name, the five cards with the ones that make the hand edged in gold and "yours"
/// or "board" under each". Key, "The hand as each member can see it": on the flop A plays
/// A♣ A♥ J♠ 9♦ 6♣, of which A♣ and 9♦ are A's own.
#[test]
fn the_head_shows_which_cards_make_your_hand_and_whose_they_are() {
    let mut hand = known(slowly);
    to_the_flop(&mut hand);
    hand.opens_help();
    assert_eq!(hand.cards_in_help(), [true, true, false, false, false]);
    let under = ["yours", "board", "board", "yours", "board"];
    assert_eq!(hand.left_to_right(&["yours", "board"]), under);
}

/// "A sentence too long for its place scrolls beside a visible scrollbar. So does each side." On the
/// key's flop the sentence has room. After the fold at 88, it also has the fold to tell.
#[test]
fn a_long_sentence_in_the_head_scrolls_to_its_end() {
    let mut hand = known(slowly);
    to_the_flop(&mut hand);
    hand.opens_help();
    assert!(!hand.reads_to_the_end(COLUMNS[0]), "a short one fits");
    assert!(hand.reads_to_the_end(COLUMNS[2]));
    hand.presses(Press::CloseHelp);
    hand.act(Action::Fold);
    hand.watch();
    hand.opens_help();
    assert!(hand.reads_to_the_end(COLUMNS[0]));
}

/// "The longest name fits." Two cards of the owner's and a flop for each of the longest: they stand on
/// one line or two in their place.
#[test]
fn the_longest_names_fit_in_the_head() {
    let hands = [
        ("Q♣ Q♦", "Q♥ 7♣ 7♦", "Full house,\nqueens and sevens"),
        ("7♣ 7♦", "7♥ Q♣ Q♦", "Full house,\nsevens and queens"),
        ("Q♣ 8♦", "Q♥ 8♣ 2♦", "Two pair,\nqueens and eights"),
        ("Q♥ J♥", "T♥ 9♥ 8♥", "Queen-high straight flush"),
        ("7♥ 6♥", "5♥ 4♥ 3♥", "Seven-high straight flush"),
        ("Q♥ J♣", "T♥ 9♥ 8♥", "Queen-high straight"),
        ("Q♥ 9♥", "T♥ 2♥ 8♥", "Queen-high flush"),
        ("Q♥ Q♣", "T♥ 2♥ 8♥", "Pair of queens"),
    ];
    for (own, flop, name) in hands {
        let deal = cards([own, "2♣ 3♦", "2♠ 4♦", "3♠ 4♠"], &format!("{flop} K♠ A♠"));
        let mut hand = dealt(deal, slowly);
        to_the_flop(&mut hand);
        hand.opens_help();
        let room = Rect::new(492.0, 313.0, 1132.0, 481.0);
        let lies = hand.place_of(name).expect("the name");
        assert!(
            room.contains(lies.min) && room.contains(lies.max),
            "{name:?} at {lies:?}"
        );
        assert_eq!(hand.unreadable(), NOTHING_WRONG, "{name:?}");
    }
    // Before the flop the two ranks stand there, up to the longest.
    let deal = cards(["Q♣ 7♦", "2♣ 3♦", "2♠ 4♦", "3♠ 4♠"], "5♥ 9♥ J♥ K♠ A♠");
    let mut hand = dealt(deal, slowly);
    hand.watch();
    hand.opens_help();
    assert_eq!(hand.cards_in_help(), [false, false]);
    assert!(hand.says("Queen and seven"));
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

/// Over whole evenings of shuffled hands, with side pots, splits and folds, nothing on the sheet is
/// cut or runs into something else, and every column can be read to its end.
#[test]
fn help_can_be_read_at_every_moment_of_shuffled_hands() {
    for number in 0..2 {
        let mut hand = Played::evening(who_mean(number, plays_anything, means_anything));
        let mut read = None;
        while hand.table().view().moment.hand < 6 && !hand.table().has_ended() {
            let moment = hand.table().view().moment;
            if !hand.table().at_the_sheet() && read != Some(moment) {
                read = Some(moment);
                hand.opens_help();
                assert_eq!(hand.unreadable(), NOTHING_WRONG, "{number}: {moment:?}");
                for column in COLUMNS {
                    if hand.on_show(column) {
                        hand.reads_to_the_end(column);
                    }
                }
                hand.presses(Press::CloseHelp);
            }
            let at_the_sheet = hand.table().at_the_sheet();
            hand.plays_on();
            if at_the_sheet && !hand.table().at_the_sheet() {
                // The table that has just come up takes no press yet.
                hand.later(SECOND / 2);
            }
        }
    }
}

/// "Help works the same when looking back [...]. Opening, scrolling and closing it changes nothing at
/// the table".
#[test]
fn help_says_the_same_when_you_look_back_and_changes_nothing() {
    let mut hand = known(slowly);
    to_the_flop(&mut hand);
    hand.fill("amount", "35");
    hand.next();
    let (before, position) = (hand.words(), hand.position());
    hand.opens_help();
    let told = hand.told();
    assert_eq!(told.len(), 3);
    for column in COLUMNS {
        hand.turn_the_wheel(column, 3.0);
    }
    assert!(hand.scrolled(COLUMNS[2]) > 0.0);
    hand.presses(Press::CloseHelp);
    assert_eq!((hand.words(), hand.position()), (before, position));
    assert_eq!(hand.typed_in("amount"), "35");
    hand.act(Action::Fold);
    hand.watch();
    while hand.table().view().moment.position > position {
        hand.presses(Press::Earlier);
    }
    assert!(hand.table().looking_back().is_some());
    hand.opens_help();
    assert_eq!(hand.scrolled(COLUMNS[2]), 0.0, "it opens at its top");
    assert_eq!(hand.told(), told);
}

/// "THE HANDS SHOWN, or THE POTS if nobody showed cards". The table left behind the sheet between
/// hands still explains how the hand ended.
#[test]
fn between_hands_help_tells_how_the_hand_ended() {
    let mut hand = known(all_in);
    hand.watch();
    hand.act(Action::Fold);
    hand.watch();
    let after = hand.table().view().moment.hand;
    hand.later(3 * SECOND);
    hand.presses(Press::ToTheSheet { after });
    hand.presses(Press::ToTheTable { after });
    hand.opens_help();
    assert_eq!(hand.headings(), [HANDS_SHOWN, POTS]);
    let [head, shown, pots] = &hand.told()[..] else {
        panic!("three columns");
    };
    assert!(head[0].starts_with("You folded, so you can\u{2019}t win the pot."));
    for name in ["You", "Bram"] {
        assert!(shown.iter().any(|line| line == name), "{shown:#?}");
    }
    assert!(pots.last().expect("a line").contains("All chips:"));

    let mut hand = known(|question, _| vec![(SECOND, reply(question, |_| Action::Fold))]);
    hand.watch();
    hand.act(Action::Call);
    hand.watch();
    hand.opens_help();
    assert_eq!(hand.headings(), [POTS]);
}

// ---- What stays beside the buttons ----

/// Issue #132: "What each choice costs, why a raise is closed, and which pots an all-in call can win
/// still stand beside the buttons." Key, "Turn order and amounts": at 88 "A may call 10 more, leaving
/// 168, or fold", for 30 in the round, and "cannot raise".
#[test]
fn each_choice_has_its_cost_and_a_closed_raise_its_reason_beside_the_buttons() {
    let mut hand = Played::bet_on_the_flop();
    hand.go_on();
    for line in [
        "keep 178",
        "Call 10",
        "30 in \u{b7} 168 left",
        "No raise. The bet rose by only 10 since you acted. A full raise adds at least 20.",
    ] {
        assert!(hand.says(line), "{line:?}: {:#?}", hand.words());
    }
}

/// `house-rules.md`: "If calling costs the entire remaining stack, identify the resulting pots the
/// caller can win." Author-derived: Calla and Dorn go all-in for 200 each. A's 50 make the main pot 50
/// from each of three and Bram's 2, which is 152, and Bram can still add to it.
#[test]
fn an_all_in_call_has_its_pots_beside_the_buttons() {
    let mut table = staged_hand::table();
    let member = |name: &str, stack| StagedMember {
        name: name.to_owned(),
        stack,
    };
    table.members.insert(Seat::A, member("You", 50));
    table.members.insert(Seat::C, member("Calla", 200));
    let members = Answers::of(all_in, |_| None);
    let mut hand = at_the_table(table, staged_hand::cards(), members);
    hand.watch();
    let said = "This call is all-in. You could win a pot of 152. Bram can still add to that.";
    assert!(hand.says(said), "{:#?}", hand.words());
}
