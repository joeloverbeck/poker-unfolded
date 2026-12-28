//! Issues #132, #133 and #134: what stands where on the Help sheet at each moment of a hand, and that
//! all of it can be read. What the sentences and the plates say is tested in `words/`.

use bevy::math::{Rect, Vec2};
use poker_unfolded::StagedMember;
use poker_words::{self as say, Plate, Side, ToCome};

use super::*;
use crate::answers::calls;
use crate::played::{LaidCard, LaidPlate};
use crate::scrolling::{InHelp, LongText};

const NOTHING_WRONG: Vec<String> = Vec::new();

/// The columns that scroll: the sentence beside your five cards, and the two sides.
const COLUMNS: [&str; 3] = [
    "your hand in help",
    "left side of help",
    "right side of help",
];

const BEATS_YOU: &str = "WHAT COULD BEAT YOU NOW";
const BEATS_YOUR_CARDS: &str = "WHAT COULD BEAT YOUR CARDS NOW";
const NEXT_CARD: &str = "WHAT THE NEXT CARD COULD DO";
const THE_BOARD: &str = "WHAT THE BOARD COULD GIVE YOU";
const HANDS_SHOWN: &str = "THE HANDS SHOWN";
const POTS: &str = "THE POTS";
const HEADINGS: [&str; 6] = [
    BEATS_YOU,
    BEATS_YOUR_CARDS,
    NEXT_CARD,
    THE_BOARD,
    HANDS_SHOWN,
    POTS,
];

/// What a plate calls a card that is still to come.
const TO_COME: &str = "card to come on a plate";

/// Everything that a plate in the window says, from its top down.
fn all_of(plate: &Plate) -> Vec<String> {
    let (whose, example) = match plate {
        Plate::Rival(example) => ("a rival", example),
        Plate::Yours(example) => ("you", example),
        Plate::Plain(said) => return vec![said.clone()],
    };
    // Between the cards to come and those of a rival.
    let between = match (&example.to_come, &example.picture[..]) {
        (ToCome::Next { .. }, [_, ..]) => Some("+"),
        (ToCome::Either(_), _) => Some("or"),
        _ => None,
    };
    let first = [Some(whose), between, Some(&example.name)];
    let first = first.into_iter().flatten().map(str::to_owned);
    let but = example.but.iter().flat_map(|it| &it.said);
    let more = example.reason.iter().chain(but).cloned();
    first.chain(more).collect()
}

impl Played {
    fn opens_help(&mut self) {
        self.presses(Press::OpenHelp);
        assert!(self.on_show("help sheet"), "{:#?}", self.words());
    }

    /// The headings on show, from the left to the right.
    fn headings(&mut self) -> Vec<String> {
        self.left_to_right(&HEADINGS)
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
        let parts = [InHelp::YourHand, InHelp::Left, InHelp::Right];
        let names = parts.map(|part| LongText::Help(part).names());
        let [_, bar] = names
            .into_iter()
            .find(|it| it[0] == column)
            .expect("a part of Help");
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

/// The sides of the order of hands, on the still.
const SIDES: [Rect; 2] = [
    Rect {
        min: Vec2::new(492.0, 590.0),
        max: Vec2::new(1112.0, 1536.0),
    },
    Rect {
        min: Vec2::new(1960.0, 590.0),
        max: Vec2::new(2580.0, 1536.0),
    },
];

impl Played {
    /// Opens Help on two private cards, on the flop, the turn and the river of this hand, and after a fold
    /// on the flop if the owner folds. Nothing may leave its plate.
    fn looks_at_every_board(&mut self, folds: bool) {
        while self.table().help().private_cards.is_none() {
            self.goes_on(calls);
        }
        self.opens_help();
        assert_eq!(self.headings(), [THE_BOARD; 2]);
        self.plates_hold_everything();
        self.presses(Press::CloseHelp);
        for cards in [3, 4, 5] {
            while self.table().view().board.len() < cards {
                self.goes_on(calls);
            }
            self.opens_help();
            self.plates_hold_everything();
            self.presses(Press::CloseHelp);
            if folds && cards == 3 {
                to_the_flop(self);
                self.act(Action::Fold);
                self.opens_help();
                assert_eq!(self.headings(), [BEATS_YOUR_CARDS; 2]);
                self.plates_hold_everything();
                self.presses(Press::CloseHelp);
            }
        }
    }

    /// Fails unless each plate lies on its side with everything that stands on it. "Cards and tiles get
    /// smaller together, to two thirds at the least", so all on a side have one part of their full
    /// size.
    #[track_caller]
    fn plates_hold_everything(&mut self) {
        let holds = |outer: Rect, inner: Rect| {
            let outer = outer.inflate(0.5);
            outer.contains(inner.min) && outer.contains(inner.max)
        };
        let plates = self.plates();
        // The least and the most that a card can have been scaled by. Its edges lie on whole pixels, so
        // its width can be off by one.
        let mut scales: Vec<(usize, [f32; 2])> = Vec::new();
        for (place, plate) in plates.iter().enumerate() {
            let side = SIDES.iter().position(|side| holds(*side, plate.area));
            let side = side.unwrap_or_else(|| panic!("{plate:#?} is on neither side"));
            let above = plates[..place]
                .iter()
                .find(|it| !it.area.intersect(plate.area).is_empty());
            assert!(above.is_none(), "{plate:#?} lies on {above:#?}");
            for card in &plate.cards {
                let on_it = holds(plate.area.inflate(-4.0), card.area);
                assert!(on_it, "{card:?} leaves {plate:#?}");
                let scale = [-1.0, 1.0].map(|off| (card.area.width() + off) / full_width(card));
                scales.push((side, scale));
            }
        }
        let said: Vec<_> = plates.iter().map(|plate| &plate.words).collect();
        for side in 0..SIDES.len() {
            let on_it = scales.iter().filter(|it| it.0 == side).map(|it| it.1);
            let [least, most] = on_it.fold([2.0_f32 / 3.0, 1.0_f32], |[least, most], scale| {
                [least.max(scale[0]), most.min(scale[1])]
            });
            assert!(least <= most, "no one scale: {scales:?}, {said:?}");
        }
        assert_eq!(self.unreadable(), NOTHING_WRONG, "{said:?}");
    }
}

/// How wide a card or a tile of this form is on a plate with room, in a still of the table.
fn full_width(card: &LaidCard) -> f32 {
    match card.form {
        "card on a plate" | TO_COME => 98.0,
        "tile on a plate" => 65.0,
        "large tile on a plate" => 78.0,
        "tile of a pair on a plate" => 70.0,
        other => panic!("{other}"),
    }
}

/// A hand of the owner's with these cards and this board, which nobody else has a card of. Everyone
/// checks or calls.
fn up_against(own: &str, board: &str) -> Played {
    let suits = "\u{2663}\u{2666}\u{2665}\u{2660}";
    let deck = "23456789TJQKA".chars();
    let deck = deck.flat_map(|rank| suits.chars().map(move |suit| format!("{rank}{suit}")));
    let unused = deck.filter(|card| !own.contains(card) && !board.contains(card));
    let unused: Vec<String> = unused.collect();
    let [b, c, d] = [0, 2, 4].map(|place| unused[place..place + 2].join(" "));
    dealt(cards([own, &b, &c, &d], board), slowly)
}

/// The owner calls up to their first decision on the flop.
fn to_the_flop(hand: &mut Played) {
    while hand.table().view().board.is_empty() || hand.table().choices().is_none() {
        hand.goes_on(calls);
    }
}

/// Issue #133: each example "says that this is a rival's hand, draws every holding that makes it, names
/// the made hand and gives the reason". On the key's flop two aces, jacks or sixes make three of a kind,
/// and an ace with a king, a queen or a ten beats A's pair. Beside them are the plates of issue #134.
#[test]
fn every_example_is_on_the_sheet_when_it_opens() {
    let mut hand = known(slowly);
    to_the_flop(&mut hand);
    hand.opens_help();
    assert_eq!(hand.headings(), [BEATS_YOU, NEXT_CARD]);
    let shown = hand.plates();
    let [three, aces, next @ ..] = &shown[..] else {
        panic!("two plates on the left: {shown:#?}");
    };
    let marks = |plate: &LaidPlate| plate.cards.iter().map(|it| it.mark.clone()).collect();
    let (on_three, on_aces): (Vec<String>, Vec<String>) = (marks(three), marks(aces));
    assert_eq!(on_three, ["A", "A", "J", "J", "6", "6"]);
    assert_eq!(on_aces, ["A", "K", "Q", "10"]);
    assert!(three.area.max.y < aces.area.min.y, "the stronger is on top");
    assert_eq!(three.area.height(), aces.area.height());
    assert!(next.iter().all(|plate| SIDES[1].contains(plate.area.min)));

    let sides = say::sides(hand.table().help());
    let [Side::CouldBeat { plates: now, .. }, Side::NextCard(to_come)] = &sides else {
        panic!("{sides:?}");
    };
    let words: Vec<_> = shown.into_iter().map(|plate| plate.words).collect();
    let said: Vec<_> = now.iter().chain(to_come).map(all_of).collect();
    assert_eq!(words, said);
    hand.plates_hold_everything();
}

/// Issue #134: "The next card has a mint edge, a rival's cards beside it a coral one. A suit that
/// doesn't count is struck." 10♠3♠ on 10♦8♠2♠ has any spade on a gold plate, and below it any nine but
/// the spade with a queen and a jack.
#[test]
fn the_next_card_stands_apart_from_the_cards_of_a_rival() {
    let mut hand = up_against("T♠ 3♠", "T♦ 8♠ 2♠ K♥ 5♦");
    to_the_flop(&mut hand);
    hand.opens_help();
    let shown = hand.plates();
    let [.., yours, rivals] = &shown[..] else {
        panic!("two plates on the right: {shown:#?}");
    };
    assert!(yours.is_yours && !rivals.is_yours);
    let cards = |plate: &LaidPlate| -> Vec<(String, &str)> {
        let cards = plate.cards.iter();
        cards.map(|it| (it.mark.clone(), it.form)).collect()
    };
    let there = |mark: &str, form| (mark.to_owned(), form);
    assert_eq!(cards(yours), [there("any", TO_COME)]);
    let card = "card on a plate";
    let beside = [there("9", TO_COME), there("Q", card), there("J", card)];
    assert_eq!(cards(rivals), beside);
    let from_the_left = rivals.cards.windows(2);
    let mut from_the_left = from_the_left.map(|two| two[0].area.max.x < two[1].area.min.x);
    assert!(from_the_left.all(|it| it), "{rivals:#?}");
    assert_eq!(hand.how_many("a suit that does not count"), 1);
    hand.plates_hold_everything();
}

/// "Before the flop a gold plate on the left shows the pair that either card could make, [...] one on the
/// right shows a flush for two cards of one suit [...]. No row is marked."
#[test]
fn before_the_flop_the_board_could_give_you_a_pair_or_a_flush() {
    let mut hand = up_against("Q♥ 6♥", "T♦ 8♠ 2♠ K♥ 5♦");
    while hand.table().help().private_cards.is_none() {
        hand.goes_on(calls);
    }
    hand.opens_help();
    let shown = hand.plates();
    let marks = |plate: &LaidPlate| -> Vec<String> {
        assert!(plate.is_yours && plate.cards.iter().all(|it| it.form == TO_COME));
        plate.cards.iter().map(|it| it.mark.clone()).collect()
    };
    let [pair, flush] = &shown[..] else {
        panic!("one plate on each side: {shown:#?}");
    };
    assert_eq!([pair.area, flush.area], SIDES);
    assert_eq!(marks(pair), ["Q", "6"]);
    assert_eq!(marks(flush), ["any"; 3]);
    let said = say::sides(hand.table().help()).map(|side| match side {
        Side::BoardCouldGive(plates) => all_of(&plates[0]),
        other => panic!("{other:?}"),
    });
    assert_eq!([&pair.words, &flush.words], said.each_ref());
    assert!(!hand.says("your hand now"));
    hand.plates_hold_everything();
}

/// "On the river the four are read across", "one example on a side fills it", and "a side with none has
/// a plain navy plate with one true sentence". After a fold the heading speaks of the owner's cards.
/// Three kinds beat A's pair of aces on the key's flop. Nothing beats A♠ K♠ on Q♠ J♠ T♠, now or later.
#[test]
fn both_sides_fill_with_what_beats_you_once_no_card_can_change_it() {
    let names = |hand: &mut Played| -> Vec<String> {
        let plates = hand.plates().into_iter();
        plates
            .map(|mut plate| plate.words.remove(usize::from(!plate.is_plain)))
            .collect()
    };
    let mut hand = up_against("A♣ 9♦", "A♥ J♠ 6♣ K♦ 4♠");
    while hand.table().view().board.len() < 5 {
        hand.goes_on(calls);
    }
    hand.opens_help();
    assert_eq!(hand.headings(), [BEATS_YOU; 2]);
    let left = ["Ace-high straight", "Two pair"];
    let right = ["Three of a kind", "Pair of aces, like yours"];
    assert_eq!(names(&mut hand), [left, right].concat());
    hand.plates_hold_everything();

    let mut hand = known(slowly);
    to_the_flop(&mut hand);
    hand.act(Action::Fold);
    hand.opens_help();
    assert_eq!(hand.headings(), [BEATS_YOUR_CARDS; 2]);
    let three = ["Three of a kind", "Pair of aces, like yours", "Two pair"];
    assert_eq!(names(&mut hand), three);
    let alone = hand.plates().pop().expect("a plate on the right");
    assert_eq!(alone.area, SIDES[1]);
    hand.plates_hold_everything();

    let mut hand = up_against("A♠ K♠", "Q♠ J♠ T♠ 2♦ 3♦");
    to_the_flop(&mut hand);
    hand.opens_help();
    let nothing = "Nothing that a rival could hold would beat you now.";
    let no_next = "No next card would improve your hand or let another rival win.";
    assert_eq!(names(&mut hand), [nothing, no_next]);
    for (plate, side) in hand.plates().iter().zip(SIDES) {
        assert!(plate.is_plain && plate.area == side);
    }
    hand.plates_hold_everything();
}

/// Two whole cards are one holding. Where a rival needs only one of several, each is a tile. On
/// 4♣ 3♦ 6♥ 5♥ a seven or a two makes five in a row by itself. Two queens on Q♠ Q♦ 8♥ need only a third.
#[test]
fn cards_that_each_do_it_alone_are_not_drawn_as_one_holding() {
    let looks = |own: &str, board: &str, cards: usize, name: &str| -> Vec<(String, bool)> {
        let mut hand = up_against(own, board);
        while hand.table().view().board.len() < cards {
            hand.goes_on(calls);
        }
        hand.opens_help();
        let mut plates = hand.plates().into_iter();
        let plate = plates.find(|plate| plate.words[1] == name);
        let on_it = plate.expect("the plate").cards.into_iter();
        on_it
            .map(|it| (it.mark, it.form == "card on a plate"))
            .collect()
    };
    let there = |mark: &str, is_card| (mark.to_owned(), is_card);
    let straight = looks("5♦ 6♠", "4♣ 3♦ 6♥ 5♥ J♠", 4, "Straight");
    assert_eq!(straight, [there("7", false), there("2", false)]);
    let queens = looks("A♣ K♦", "Q♠ Q♦ 8♥ 2♣ 3♣", 5, "At least three queens");
    assert_eq!(queens, [there("Q", true)]);
}

/// "Nothing leaves its plate", on the hands with the most lines, the most pairs, the longest line of
/// tiles and the longest names that 6,000 random deals had. In the first a line is too wide for its plate,
/// and in the second two lines beat one card. The last seven have the most lines and the most tiles beside
/// a next card.
#[test]
fn the_fullest_plates_hold_everything() {
    let hands = [
        ("5♣ 3♠", "2♥ 6♦ 5♥ K♠ J♣"),
        ("8♣ 2♦", "5♠ 4♥ 3♦ 4♣ J♠"),
        ("2♦ 3♦", "5♦ 3♠ 5♣ 9♥ K♣"),
        ("2♣ 7♣", "5♥ 7♦ 7♥ K♠ J♦"),
        ("A♠ 3♠", "7♣ T♠ Q♦ 2♥ 5♥"),
        ("6♠ 9♦", "3♥ 8♥ 3♦ 8♦ 2♠"),
        ("5♣ 2♣", "6♠ K♦ 2♥ A♣ 5♦"),
        ("7♥ 8♠", "T♥ 8♣ 5♥ 9♣ 7♦"),
        ("Q♦ 2♠", "A♥ 3♠ 3♥ 9♣ 7♦"),
        ("K♥ Q♣", "9♦ A♥ 9♠ 2♣ 5♦"),
        ("2♥ 4♣", "T♦ T♠ T♣ 8♥ J♠"),
        ("Q♥ K♣", "A♦ 9♦ 2♥ 7♣ 4♠"),
        ("K♥ 4♠", "8♥ 3♦ A♥ J♦ 2♣"),
        ("2♣ 4♥", "9♥ 9♠ K♦ 7♣ J♦"),
        ("4♦ 2♥", "9♠ 7♥ A♣ J♦ Q♠"),
        ("4♦ 2♦", "T♣ A♥ 7♠ J♠ 8♥"),
        ("6♥ 2♠", "A♣ J♦ 9♦ 4♠ T♥"),
        ("3♣ 3♠", "8♦ 8♥ 3♥ 8♠ 8♣"),
        ("8♥ 7♣", "6♦ 5♥ 4♠ J♣ J♦"),
        ("Q♥ 7♥", "T♥ 2♥ 8♥ 3♣ K♦"),
        ("8♣ 6♦", "7♦ J♦ T♦ 2♠ 3♣"),
        ("6♠ J♠", "9♣ 9♠ K♣ K♠ 2♦"),
        ("5♠ 7♣", "8♣ 3♣ A♣ 2♠ K♦"),
        ("5♠ 9♥", "Q♥ K♥ 9♠ T♥ 2♦"),
        ("4♦ 8♠", "K♠ 5♦ 7♦ 3♦ J♣"),
        ("8♣ T♥", "K♦ K♥ K♣ 8♠ 2♦"),
        ("Q♦ 8♦", "Q♠ 7♠ 7♦ 7♣ 2♥"),
    ];
    for (own, board) in hands {
        up_against(own, board).looks_at_every_board(true);
    }
}

/// The same for shuffled hands, of which the owner plays every other one to its end.
#[test]
fn the_plates_of_many_shuffled_hands_hold_everything() {
    let mut evening = Played::evening(shuffled(200, slowly));
    for hand in 1..=72_u32 {
        evening.looks_at_every_board(hand.is_multiple_of(2));
        evening.play_to_the_end(calls);
        while evening.table().live_view().moment.hand == hand {
            evening.plays_on();
        }
        // The table that has just come up takes no press yet.
        evening.later(SECOND / 2);
    }
}

/// The table of moments, on a hand that the owner plays to the showdown. The five cards and the row
/// of the owner's hand come with the flop.
#[test]
fn the_sheet_follows_the_hand() {
    let mut hand = known(slowly);
    let mut moments: Vec<(Vec<String>, usize, bool)> = Vec::new();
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
        hand.goes_on(calls);
    }
    moments.dedup();
    let there = |headings: &[&str], cards, row| {
        let headings = headings.iter().map(|&it| it.to_owned()).collect();
        (headings, cards, row)
    };
    assert_eq!(
        moments,
        [
            there(&[], 0, false),
            there(&[THE_BOARD; 2], 2, false),
            there(&[BEATS_YOU, NEXT_CARD], 5, true),
            there(&[BEATS_YOU; 2], 5, true),
            there(&[HANDS_SHOWN], 5, true),
            there(&[HANDS_SHOWN, POTS], 5, true),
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

/// "A sentence too long for its place scrolls beside a visible scrollbar." On the key's flop the
/// sentence has room. After the fold at 88, it also has the fold to tell.
#[test]
fn a_long_sentence_in_the_head_scrolls_to_its_end() {
    let mut hand = known(slowly);
    to_the_flop(&mut hand);
    hand.opens_help();
    assert!(!hand.reads_to_the_end(COLUMNS[0]), "a short one fits");
    hand.presses(Press::CloseHelp);
    hand.act(Action::Fold);
    hand.watch();
    hand.opens_help();
    assert!(hand.reads_to_the_end(COLUMNS[0]));
}

/// "The longest name fits." Two cards of the owner's and a flop for each of the longest: they stand on
/// one line or two in their place. Author-derived from the categories in `house-rules.md`: each name
/// is the best five of those cards.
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
                hand.plates_hold_everything();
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
    let (told, plates) = (hand.told(), hand.plates());
    assert_eq!((told.len(), plates.len()), (1, 4));
    hand.presses(Press::CloseHelp);
    assert_eq!((hand.words(), hand.position()), (before, position));
    assert_eq!(hand.typed_in("amount"), "35");
    hand.act(Action::Fold);
    hand.watch();
    // Now the sentence is longer than its place.
    let (before, now) = (hand.words(), hand.position());
    hand.opens_help();
    hand.turn_the_wheel(COLUMNS[0], 3.0);
    assert!(hand.scrolled(COLUMNS[0]) > 0.0);
    hand.presses(Press::CloseHelp);
    assert_eq!((hand.words(), hand.position()), (before, now));
    while hand.table().view().moment.position > position {
        hand.presses(Press::Earlier);
    }
    assert!(hand.table().looking_back().is_some());
    hand.opens_help();
    assert_eq!(hand.scrolled(COLUMNS[0]), 0.0, "it opens at its top");
    assert_eq!((hand.told(), hand.plates()), (told, plates));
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
