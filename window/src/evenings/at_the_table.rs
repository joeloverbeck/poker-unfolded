//! The table in the painted card room: everything stands where `art/rounds/05-overhaul` or, after it,
//! `art/rounds/08-pot-and-movement` has it, and can be read there in every situation.
//!
//! The quotes are from issue #182 unless otherwise marked.

use bevy::math::{Rect, Vec2};

use super::in_the_hall::{a_folder, at_once, seated_with};
use super::*;
use crate::chip::Chip;
use crate::pieces::Piece;
use crate::played::LaidPot;

const NOTHING_WRONG: Vec<String> = Vec::new();

impl Played {
    /// All of it can be read, and nothing lies on the strip of cards.
    fn is_clear(&mut self, situation: &str) {
        assert_eq!(self.unreadable(), NOTHING_WRONG, "{situation}");
        assert_eq!(self.on_the_strip(), NOTHING_WRONG, "{situation}");
    }

    fn found(&mut self, words: &str) -> Rect {
        let place = self.place_of(words);
        place.unwrap_or_else(|| panic!("no {words:?} in {:#?}", self.words()))
    }

    fn amount_beside(&mut self, pile: Rect, amount: &str) {
        let places = self.all_places_of(amount);
        let beside = places.iter().any(|number| {
            (0.0..20.0).contains(&(number.min.x - pile.max.x))
                && (pile.min.y..pile.max.y).contains(&number.center().y)
        });
        assert!(
            beside,
            "expected {amount} beside {pile:?}, found {places:?}"
        );
    }
}

/// How far this place is from that one.
fn distance(one: Rect, other: Rect) -> f32 {
    let gap = (one.min - other.max).max(other.min - one.max);
    gap.max(bevy::math::Vec2::ZERO).length()
}

/// Dorn raises to 14 before the flop, and Bram bets 20 on it.
fn raises(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match (view.board.len(), view.seat, view.target) {
        (0, Seat::D, 2) => Action::Raise { to: 14 },
        (3, Seat::B, 0) => Action::Bet { to: 20 },
        _ => calls(view),
    };
    vec![(SECOND, reply(question, plays))]
}

/// "The strip shows the owner's two cards and the five shared ones, with dashed places for those to
/// come. [...] Nothing at the table covers the strip." And "it holds in every situation".
#[test]
fn nothing_covers_the_strip_of_cards() {
    let mut hand = known(raises);
    let mut boards = Vec::new();
    while !hand.table().hand_is_over() {
        hand.is_clear("a hand");
        boards.push(hand.table().view().board.len());
        if hand.table().choices().is_some() {
            hand.presses(Press::Earlier);
            hand.is_clear("looking back");
            hand.presses(Press::OpenSoFar);
            hand.is_clear("looking back with So far");
            hand.presses(Press::BackToNow);
            hand.is_clear("So far");
            hand.presses(Press::CloseSoFar);
        }
        hand.goes_on(calls);
    }
    boards.dedup();
    assert_eq!(boards, [0, 3, 4, 5]);
    hand.is_clear("who won");

    let mut hand = three_pots(Answers::of(all_in, |_| None));
    while !hand.table().hand_is_over() {
        hand.is_clear("four people all-in");
        hand.goes_on(most);
    }
    hand.is_clear("who won each pot");
}

/// "Everything" at its place in the strip: the hand left of the owner's cards, the owner's cards
/// left of the shared ones, and what the owner does at the right of them.
#[test]
fn the_near_edge_goes_from_the_hand_to_the_buttons() {
    let mut hand = known(raises);
    while !hand.says("Dorn calls 20. You have 0 in.") {
        hand.goes_on(calls);
    }
    let [first, last] = ["board 1", "board 5"].map(|it| hand.card(it));
    let [ace, nine] = ["yours 1", "yours 2"].map(|it| hand.card(it));
    let name = hand.found("Pair of aces");
    assert!(name.min.x < 60.0 && name.max.x < ace.min.x, "{name:?}");
    assert!(ace.max.x < nine.min.x && nine.max.x < first.min.x);

    let line = hand.found("Dorn calls 20. You have 0 in.");
    let fold = hand.area_of("fold");
    let [field, call, raise, so_far] =
        ["reply", "call", "raise", "open so far"].map(|it| hand.area_of(it));
    for area in [line, field, fold, call, raise, so_far] {
        assert!(area.min.x > last.max.x, "{area:?} is right of the strip");
    }
    assert!(line.max.y < field.min.y && field.max.y < fold.min.y);
    assert!(fold.max.x < call.min.x && call.max.x < raise.min.x);

    // "'Look back', 'Pause' and 'Leave after this hand' at the top right, 'Help' beside the owner's
    // name plate".
    let [back, pause, leave, help] =
        ["look back", "pause", "leave", "help"].map(|it| hand.area_of(it));
    assert!(back.max.x < pause.min.x && pause.max.x < leave.min.x);
    for pill in [back, pause, leave] {
        assert!(pill.min.x > 2200.0 && pill.max.y < 100.0, "{pill:?}");
    }
    let you = hand.found("You");
    assert!(help.min.x > you.max.x && help.max.x < ace.min.x);
    assert!((help.center().y - you.center().y).abs() < 5.0);
}

/// Where each plate lies: yours, and those at your left, across and at your right. Yours makes room for
/// the deck while you deal. The numbers are those of round 8, "Places".
fn plates(you_deal: bool) -> [Rect; 4] {
    let yours = match you_deal {
        true => Rect::new(96.0, 1364.0, 366.0, 1450.0),
        false => Rect::new(36.0, 1364.0, 366.0, 1450.0),
    };
    let rival = |x, y| Rect::new(x, y, x + 440.0, y + 86.0);
    [
        yours,
        rival(160.0, 1104.0),
        rival(1316.0, 1034.0),
        rival(2472.0, 1104.0),
    ]
}

fn assert_stands_at(what: Rect, (x, y): (f32, f32), called: &str) {
    let off = what.min.distance(bevy::math::Vec2::new(x, y));
    assert!(off < 1.0, "{called}: {what:?} is {off} off {x}, {y}");
}

fn assert_centred(what: Rect, on: Rect, called: &str) {
    let off = (what.center().x - on.center().x).abs();
    assert!(off < 1.0, "{called}: {what:?} is {off} off {on:?}");
}

/// Issue #230: "The deck lies at the dealer's plate, the owner's included, whose plate is shorter then."
#[test]
fn the_deck_lies_at_the_plate_of_whoever_deals() {
    let places = [
        (Seat::A, (34.0, 1354.0)),
        (Seat::B, (118.0, 1102.0)),
        (Seat::C, (1274.0, 1032.0)),
        (Seat::D, (2888.0, 1102.0)),
    ];
    for (index, (seat, (x, y))) in places.into_iter().enumerate() {
        let table = StagedTable::for_a_new_evening(super::names(), Seat::A, seat);
        let members = Answers::of(slowly, |_| None);
        let mut hand = at_the_table(table, staged_hand::cards(), members);
        hand.watch();
        let [deck] = hand.areas_of("deck")[..] else {
            panic!("one deck at {seat:?}");
        };
        assert_stands_at(deck, (x, y), "the deck");
        // The cards in it are 62 wide and lie a little apart.
        assert!((62.0..80.0).contains(&deck.width()), "{seat:?}: {deck:?}");
        let plates = plates(seat == Seat::A);
        for (other, plate) in plates.into_iter().enumerate() {
            let there = distance(deck, plate) == 0.0;
            assert_eq!(there, other == index, "{seat:?}: {deck:?} {plate:?}");
        }
        let pieces = hand.pieces();
        let yours = pieces.iter().find(|it| it.piece == Piece::YourPlate);
        assert_eq!(yours.expect("your plate").area, plates[0], "{seat:?}");
        hand.is_clear("the deck at each plate");
    }
}

/// Calla folds before the flop, Bram on the turn, and Dorn bets on the river.
fn folds_one_by_one(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match (view.board.len(), view.seat, view.target) {
        (0, Seat::C, _) | (4, Seat::B, 10) => Action::Fold,
        (5, Seat::D, 0) => Action::Bet { to: 20 },
        _ => calls(view),
    };
    vec![(SECOND, reply(question, plays))]
}

/// The owner bets on the turn and folds on the river.
fn bets_and_folds(view: &View) -> Action {
    match (view.board.len(), view.target) {
        (4, 0) => Action::Bet { to: 10 },
        (5, 20) => Action::Fold,
        _ => calls(view),
    }
}

/// Issue #230: "Folded cards, two for each member, and one burned card for the flop, the turn and the
/// river each lie face down and crosswise under the deck. Nobody can tell which is whose, and nothing in
/// the picture knows which cards they are." The rivals hold other cards the second time.
#[test]
fn folded_and_burned_cards_lie_crosswise_under_the_deck() {
    let board = "J♠ 8♠ 6♣ K♦ 4♠";
    let evenings = [
        ["A♣ 9♦", "2♥ 3♦", "7♣ T♦", "5♥ 9♣"],
        ["A♣ 9♦", "A♠ Q♠", "J♥ J♦", "K♣ K♥"],
    ]
    .map(|dealt_to| {
        let mut hand = dealt(cards(dealt_to, board), folds_one_by_one);
        let mut seen = Vec::new();
        while !hand.table().hand_is_over() {
            let out = hand.areas_of("card under the deck");
            let covered = hand.areas_of("covered card");
            seen.push((hand.position(), out, covered, hand.words()));
            hand.is_clear("cards under the deck");
            hand.goes_on(bets_and_folds);
        }
        (seen, hand)
    });
    let [(seen, mut hand), (other, _)] = evenings;
    assert_eq!(seen, other);

    let mut counts: Vec<usize> = seen.iter().map(|(_, out, ..)| out.len()).collect();
    counts.dedup();
    // Calla's two, the flop's, the turn's, Bram's two, the river's, and yours.
    assert_eq!(counts, [0, 2, 3, 4, 6, 7, 9]);

    let deck = hand.area_of("deck");
    let all = hand.areas_of("card under the deck");
    assert_eq!(all.len(), 9);
    for (index, card) in all.iter().enumerate() {
        assert!(card.width() > card.height(), "{card:?} lies crosswise");
        assert!(!card.intersect(deck).is_empty(), "{card:?} {deck:?}");
        assert!(!all[..index].contains(card), "{card:?} hides another");
    }
    let above = hand.depths_of("deck");
    let below = hand.depths_of("card under the deck");
    assert!(below.iter().all(|it| *it < above[0]), "{below:?} {above:?}");
}

/// Issue #230: the same while the owner looks back.
#[test]
fn looking_back_shows_what_lay_under_the_deck_then() {
    let mut hand = known(folds_one_by_one);
    let mut lay = BTreeMap::new();
    while hand.table().view().board.len() < 5 || hand.table().choices().is_none() {
        lay.insert(hand.position(), hand.how_many("card under the deck"));
        hand.goes_on(bets_and_folds);
    }
    let mut seen = Vec::new();
    while hand.table().view().moment.position > 0 {
        hand.presses(Press::Earlier);
        let then = hand.table().view().moment.position;
        let out = hand.how_many("card under the deck");
        assert_eq!(out, lay[&then], "moment {then}");
        seen.push(out);
    }
    seen.dedup();
    assert_eq!(seen, [6, 4, 3, 2, 0]);
}

/// Issue #230: "A rival who is in the hand has two cards face down beside their name, on the side of the
/// pot. Whoever has folded has none there."
#[test]
fn a_rivals_two_cards_stand_beside_their_name() {
    let mut hand = known(folds_one_by_one);
    // The middle of the two at your left, across and at your right.
    let places = [(672.0, 1147.0), (1828.0, 1077.0), (2400.0, 1147.0)];
    let stand = |hand: &mut Played, which: &[usize]| {
        let mut cards = hand.areas_of("covered card");
        cards.sort_by(|one, other| one.min.x.total_cmp(&other.min.x));
        assert_eq!(cards.len(), 2 * which.len(), "{cards:?}");
        for (pair, which) in cards.chunks(2).zip(which) {
            let (x, y) = places[*which];
            let both = pair[0].union(pair[1]);
            let middle = both.center();
            assert!((middle.x - x).abs() < 1.0 && (middle.y - y).abs() < 1.0);
            let plate = plates(false)[which + 1];
            assert!(both.intersect(plate).is_empty(), "{both:?} {plate:?}");
            assert!(distance(both, plate) < 30.0, "{both:?} {plate:?}");
        }
    };
    // They are dealt after the blinds.
    hand.watch_for(|event| matches!(event, Event::BlindPosted { amount: 2, .. }));
    stand(&mut hand, &[0, 1, 2]);
    hand.watch();
    stand(&mut hand, &[0, 2]);
    while hand.table().view().board.len() < 5 {
        hand.goes_on(bets_and_folds);
    }
    stand(&mut hand, &[2]);
    // Whoever wins because everybody else folded shows nothing.
    hand.play_to_the_end(bets_and_folds);
    stand(&mut hand, &[2]);
}

impl Played {
    /// The number of this betting round on show at each plate, from yours on around the table: what it
    /// says, and where it stands.
    fn commitments(&mut self, plates: [Rect; 4]) -> [Option<(String, Rect)>; 4] {
        let pieces = self.pieces().into_iter();
        let numbers = pieces.filter(|it| it.name == Some("commitment"));
        let mut there = [None, None, None, None];
        for number in numbers {
            let near = |plate: &Rect| distance(number.area, *plate) < 10.0;
            let whose = plates.iter().position(near).expect("a plate beside it");
            let said = (number.words.concat(), number.area);
            assert!(there[whose].replace(said).is_none(), "two at {whose}");
        }
        there
    }

    fn amounts(&mut self) -> [Option<u32>; 4] {
        let there = self.commitments(plates(false));
        there.map(|it| it.map(|(words, _)| words.parse().expect("a number")))
    }
}

/// Dorn raises before the flop, and Bram bets on the flop and on the river.
fn bets_on_the_river(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match (view.board.len(), view.seat, view.target) {
        (0, Seat::D, 2) => Action::Raise { to: 14 },
        (3 | 5, Seat::B, 0) => Action::Bet { to: 20 },
        _ => calls(view),
    };
    vec![(SECOND, reply(question, plays))]
}

/// Issue #230: "Each rival's number for this betting round hangs from the middle of their plate, and the
/// owner's stands above theirs. It is there only while they have something in, and goes when the round
/// ends." And: "No chips lie in front of a member during a hand, and the texts beside them are gone."
#[test]
fn a_number_says_what_each_member_has_in_this_round() {
    let mut hand = known(bets_on_the_river);
    assert_eq!(hand.amounts(), [None; 4], "before the blinds");
    hand.watch();
    let plates = plates(false);
    let there = hand.commitments(plates);
    let said = there.each_ref().map(|it| it.as_ref().map(|it| &*it.0));
    // You posted 1 and Bram 2. Calla called that, and Dorn raised.
    assert_eq!(said, [Some("1"), Some("2"), Some("2"), Some("14")]);
    for (index, (_, number)) in there.into_iter().flatten().enumerate().skip(1) {
        let plate = plates[index];
        assert_centred(number, plate, "a rival's number");
        assert_eq!((number.width(), number.height()), (150.0, 58.0));
        assert_stands_at(number, (number.min.x, plate.min.y + 68.0), "a number");
    }

    let mut seen = Vec::new();
    while !hand.table().hand_is_over() {
        let amounts = hand.amounts();
        if seen.last() != Some(&amounts) {
            seen.push(amounts);
        }
        // No chips lie on the felt until the pot is won.
        if hand.table().view().settlement.is_none() {
            assert_eq!(hand.piles(), []);
            assert!(!hand.says("yours"), "{:?}", hand.words());
        }
        hand.is_clear("the numbers of a round");
        hand.goes_on(calls);
    }
    let round = |last: [u32; 4]| last.map(|it| (it > 0).then_some(it));
    let expected = [
        [1, 2, 2, 14],
        [14, 2, 2, 14],
        [14, 14, 2, 14],
        [14, 14, 14, 14],
        // The flop
        [0, 0, 0, 0],
        [0, 20, 0, 0],
        [0, 20, 20, 0],
        [0, 20, 20, 20],
        [20, 20, 20, 20],
        // The turn, on which everybody checks, and the river
        [0, 0, 0, 0],
        [0, 20, 0, 0],
        [0, 20, 20, 0],
        [0, 20, 20, 20],
        [20, 20, 20, 20],
        // The cards are shown.
        [0, 0, 0, 0],
    ];
    assert_eq!(seen, expected.map(round));
}

/// Dorn raises before the flop, and Bram raises on whoever calls that.
fn raises_again(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match (view.board.len(), view.seat, view.target) {
        (0, Seat::D, 2) => Action::Raise { to: 14 },
        (0, Seat::B, 14) => Action::Raise { to: 50 },
        _ => calls(view),
    };
    vec![(SECOND, reply(question, plays))]
}

/// Issue #230: "'Your decision' and the owner's number are centred together above the plate, and each alone
/// when only one is there."
#[test]
fn your_number_and_your_label_are_centred_together() {
    for button in [Seat::A, Seat::D] {
        let table = StagedTable::for_a_new_evening(super::names(), Seat::A, button);
        let members = Answers::of(raises_again, |_| None);
        let mut hand = at_the_table(table, staged_hand::cards(), members);
        let plates = plates(button == Seat::A);
        let above = |hand: &mut Played, label: Option<&str>| {
            let number = hand.commitments(plates)[0].take().map(|it| it.1);
            let pieces = hand.pieces();
            let label = label.map(|label| {
                let it = pieces.iter().find(|it| it.words == [label]);
                it.unwrap_or_else(|| panic!("no {label:?}")).area
            });
            for it in label.iter().chain(&number) {
                assert!(it.min.y >= 1300.0 && it.max.y <= 1358.0, "{it:?}");
            }
            (label, number)
        };
        // Both: at one seat you have posted a blind, and at the other you have called.
        let has_none_in = |hand: &Played| hand.table().view().members[&Seat::A].commitment == 0;
        while hand.table().choices().is_none() || has_none_in(&hand) {
            hand.goes_on(calls);
        }
        let (Some(label), Some(number)) = above(&mut hand, Some("Your decision")) else {
            panic!("both at {button:?}");
        };
        assert!((number.min.x - label.max.x - 14.0).abs() < 1.0);
        assert_centred(label.union(number), plates[0], "both");
        hand.is_clear("your number beside your label");
        // The number alone, while somebody else decides.
        hand.act(Action::Call);
        let (None, Some(number)) = above(&mut hand, None) else {
            panic!("the number alone at {button:?}");
        };
        assert_eq!((number.width(), number.height()), (140.0, 58.0));
        assert_centred(number, plates[0], "the number alone");
        // The label alone, at the first decision on the flop.
        while hand.table().view().board.is_empty() || hand.table().choices().is_none() {
            hand.goes_on(calls);
        }
        let (Some(label), None) = above(&mut hand, Some("Your decision")) else {
            panic!("the label alone at {button:?}");
        };
        assert_centred(label, plates[0], "the label alone");
        // And the same for the labels of whoever decides no more.
        hand.act(Action::Bet { to: 150 });
        let (Some(label), Some(number)) = above(&mut hand, Some("ALL-IN")) else {
            panic!("all-in at {button:?}");
        };
        assert_centred(label.union(number), plates[0], "all-in");
        hand.is_clear("your number beside ALL-IN");
    }
}

/// "Labels sit on the upper edge of a name plate, with 'Wake' beside 'Dozed off'. The words are
/// today's." Issue #230: "'ALL-IN', 'FOLDED' and every other label that stands on a plate's upper edge
/// are centred there."
#[test]
fn labels_sit_in_the_middle_of_the_upper_edge_of_a_plate() {
    let on_the_plate = |hand: &mut Played, labels: &[&str], plate: usize| {
        let plate = plates(false)[plate];
        let pieces = hand.pieces();
        let areas: Vec<Rect> = labels
            .iter()
            .map(|label| {
                let here = pieces.iter().find(|it| {
                    it.words == [*label] && (it.area.center().x - plate.center().x).abs() < 220.0
                });
                here.unwrap_or_else(|| panic!("no {label:?} at {plate:?}"))
                    .area
            })
            .collect();
        for label in &areas {
            assert_eq!((label.min.y, label.height()), (plate.min.y - 32.0, 48.0));
        }
        let all = areas.iter().copied().reduce(|one, other| one.union(other));
        let all = all.expect("a label");
        assert_centred(all, plate, &format!("{labels:?}"));
        assert!(all.min.x > plate.min.x && all.max.x < plate.max.x);
        areas
    };
    let ends = |question: &Question| {
        let decides = matches!(question.asks, running_evening::Asks::Decide(_));
        (question.seat == Seat::C && decides).then_some(3 * SECOND)
    };
    let members = Answers::of(never, |_| None).who_doze(ends, |_, _| None);
    let mut hand = first_dealt(staged_hand::cards(), members);
    while !hand.says("Deciding") {
        hand.until_due();
    }
    on_the_plate(&mut hand, &["Deciding"], 2);
    while !hand.on_show("wake") {
        hand.until_due();
    }
    let labels = on_the_plate(&mut hand, &["Dozed off", "Wake"], 2);
    assert!((labels[1].min.x - labels[0].max.x - 14.0).abs() < 1.0);
    hand.is_clear("dozed off");
    hand.presses(Press::Wake(Seat::C));
    on_the_plate(&mut hand, &["Dozed off", "Waking\u{2026}"], 2);
    hand.is_clear("being woken");

    let plays = |question: &Question, _: u32| {
        let plays = |view: &View| match view.seat {
            Seat::B => most(view),
            _ => Action::Fold,
        };
        vec![(SECOND, reply(question, plays))]
    };
    let mut hand = known(plays);
    hand.watch();
    hand.act(Action::Call);
    while !hand.says("ALL-IN") {
        hand.until_due();
    }
    on_the_plate(&mut hand, &["ALL-IN"], 1);
    on_the_plate(&mut hand, &["FOLDED"], 2);
    on_the_plate(&mut hand, &["FOLDED"], 3);
}

/// Calla folds, and Dorn goes all-in with what they have.
fn dorn_goes_all_in(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match view.seat {
        Seat::D => most(view),
        _ => Action::Fold,
    };
    vec![(SECOND, reply(question, plays))]
}

/// A hand in which Dorn has so many chips.
fn with_dorn_at(stack: u32, deal: StagedDeal, sends: Sends) -> Played {
    let mut table = staged_hand::table();
    table.members.get_mut(&Seat::D).unwrap().stack = stack;
    at_the_table(table, deal, Answers::of(sends, |_| None))
}

/// How deep the floor of the pot and of a pan is under the rim, and how far the rim is from the middle.
const POT: (f32, f32) = (3.85, 9.03);
const PAN: (f32, f32) = (4.2, 5.76);

fn lies_in(chip: &Chip, (deep, wide): (f32, f32)) -> bool {
    chip.at.y > -deep && chip.at.x.hypot(chip.at.z) < wide + 1.0
}

/// Issue #231: "The pot has everything that is in the middle, this round's bets included, and one number."
/// It "shows as many chips as the spec works out: 81 at 401, never more than 90, never more than the
/// amount." And: "With 1, 3, 401, 1000 and 2400 in the pot no chip lies outside, and none covers a member's
/// number." Its place is on the page of round 8.
#[test]
fn the_pot_has_every_bet_and_shows_its_chips() {
    let folds = |question: &Question, _: u32| vec![(SECOND, reply(question, |_| Action::Fold))];
    let hands: [(u32, usize, Sends); 5] = [
        (1, 1, folds),
        (3, 3, folds),
        (401, 81, dorn_goes_all_in),
        (1000, 90, dorn_goes_all_in),
        (2400, 90, dorn_goes_all_in),
    ];
    for (total, chips, sends) in hands {
        // The blinds are 3 of it. With one chip alone Dorn couldn't play for all of them.
        let stack = if total > 3 { total - 3 } else { 200 };
        let mut hand = with_dorn_at(stack, staged_hand::cards(), sends);
        while hand.table().view().pot.total() < total {
            hand.until_due();
        }
        let pot = hand.pot().expect("the pot");
        assert_eq!(pot.number, total.to_string());
        assert_eq!(pot.chips.len(), chips, "of {total}");
        assert_eq!((pot.area.width(), pot.area.center().x), (392.0, 1536.0));
        assert!((pot.area.max.y - 1420.0).abs() < 0.5, "{:?}", pot.area);
        let numbers = hand.commitments(plates(false));
        for (chip, lies) in &pot.chips {
            let inside = chip.min.x > pot.area.min.x && chip.max.x < pot.area.max.x;
            assert!(inside && chip.max.y < pot.area.max.y, "{chip:?} at {total}");
            assert!(lies_in(lies, POT), "{lies:?} at {total}");
            for (_, number) in numbers.iter().flatten() {
                assert!(number.intersect(*chip).is_empty(), "{chip:?} at {total}");
            }
        }
        // "The front of the pot covers the chips inside it." As in the film, those that lie before it are at least
        // 0.25 over its rim.
        for (_, chip) in &pot.chips[pot.behind_the_front..] {
            assert!(chip.at.y >= 0.25, "{chip:?} at {total}");
        }
        for gone in ["this round", "earlier", "before the flop", "POT"] {
            assert!(!hand.says(gone), "{gone:?} in {:?}", hand.words());
        }
        hand.is_clear("the pot");
    }
}

/// The hand of `selected-table.jpg` in round 8. Dorn is all-in with 60 before the flop. Bram bets 30 on the flop
/// and 50 on the turn, and everybody else calls.
pub fn as_on_the_board(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match (view.board.len(), view.seat, view.target) {
        (0, Seat::D, _) => most(view),
        (3, Seat::B, 0) => Action::Bet { to: 30 },
        (4, Seat::B, 0) => Action::Bet { to: 50 },
        _ => calls(view),
    };
    vec![(SECOND, reply(question, plays))]
}

/// The hand of `moment-two-side-pots.jpg`, with the amounts of issue #232. Bram raises to 100 before the flop,
/// which takes all of Calla's chips and more than the 40 that Dorn has. On the flop he bets 60 more.
fn bets_beyond_two(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match (view.board.len(), view.seat, view.target) {
        (0, Seat::B, 2) => Action::Raise { to: 100 },
        (3, Seat::B, 0) => Action::Bet { to: 60 },
        _ => calls(view),
    };
    vec![(SECOND, reply(question, plays))]
}

/// A hand in which you and the others have these chips, from you on around the table.
fn with_stacks(button: Seat, stacks: [u32; 4], sends: Sends) -> Played {
    let table = table_with(button, stacks);
    at_the_table(table, staged_hand::cards(), Answers::of(sends, |_| None))
}

pub fn table_with(button: Seat, stacks: [u32; 4]) -> StagedTable {
    let mut table = staged_hand::table();
    table.button = button;
    for (member, stack) in table.members.values_mut().zip(stacks) {
        member.stack = stack;
    }
    table
}

/// A pot or a pan stands with its left edge and its foot here, and is so wide.
fn assert_place(pot: &LaidPot, (left, foot, width): (f32, f32, f32)) {
    let Rect { min, max } = pot.area;
    let off = [min.x - left, max.y - foot, max.x - min.x - width];
    assert!(off.iter().all(|it| it.abs() < 1.0), "{:?}", pot.area);
}

/// These faces stand beside a pan: the left edge of the first, their top, how wide each is, and how far it is
/// from one to the next.
fn assert_faces(pan: &LaidPot, whose: &[&str], (left, top, width, step): (f32, f32, f32, f32)) {
    let shown: Vec<&str> = pan.faces.iter().map(|it| &*it.1).collect();
    assert_eq!(shown, whose);
    for (index, (face, _)) in pan.faces.iter().enumerate() {
        let middle = Vec2::new(left + step * index as f32, top) + 0.5 * width;
        assert!(face.center().distance(middle) < 1.0, "{face:?}");
        // There is a line around it.
        assert!((width..width + 6.0).contains(&face.width()), "{face:?}");
    }
}

/// Issue #232: "One side pot, and two, stand where the boards have them. The main pot has no faces." The places
/// are those of round 8.
#[test]
fn a_side_pot_stands_beside_the_main_pot_with_the_faces_of_those_who_can_win_it() {
    let mut hand = with_stacks(Seat::A, [235, 310, 260, 60], as_on_the_board);
    while hand.table().view().board.len() < 4 || hand.table().choices().is_none() {
        hand.goes_on(calls);
    }
    let pot = hand.pot().expect("the pot");
    assert_eq!((&*pot.number, pot.faces.len()), ("240", 0));
    assert_place(&pot, (1124.0, 1416.0, 385.0));
    let [pan] = &hand.pans()[..] else {
        panic!("one side pot");
    };
    assert_eq!((&*pan.number, pan.chips.len()), ("190", 27));
    assert_place(pan, (1560.0, 1416.0, 330.0));
    assert_faces(pan, &["B", "C", "you"], (1800.0, 1346.0, 62.0, 76.0));
    for gone in ["main", "side 1", "unmatched"] {
        assert!(!hand.says(gone), "{gone:?} in {:?}", hand.words());
    }
    hand.is_clear("one side pot");
}

/// Issue #232: "With somebody all-in for 40, somebody for 100, Petronella at 160 and the owner at 100, three pots
/// stand at the owner's decision: 160, 180 with three faces and 60 with two." The last are the chips that nobody
/// has matched.
#[test]
fn chips_that_somebody_all_in_cannot_win_lie_in_a_pan_of_their_own() {
    let mut hand = with_stacks(Seat::C, [230, 300, 100, 40], bets_beyond_two);
    while hand.table().view().board.is_empty() {
        hand.goes_on(calls);
    }
    let check = |view: &View| match view.target {
        0 => Action::Check,
        _ => Action::Fold,
    };
    while hand.table().choices().is_none() || hand.table().view().target == 0 {
        hand.goes_on(check);
    }
    let pot = hand.pot().expect("the pot");
    assert_eq!((&*pot.number, pot.faces.len()), ("160", 0));
    assert_place(&pot, (1124.0, 1416.0, 300.0));
    let [first, second] = &hand.pans()[..] else {
        panic!("two side pots");
    };
    assert_eq!((&*first.number, &*second.number), ("180", "60"));
    assert_place(first, (1450.0, 1416.0, 240.0));
    assert_faces(first, &["B", "C", "you"], (1622.0, 1364.0, 46.0, 56.0));
    assert_place(second, (1824.0, 1416.0, 240.0));
    assert_faces(second, &["B", "you"], (1996.0, 1364.0, 46.0, 56.0));
    // Half as many as the 52 and the 29 of such a main pot.
    assert_eq!((first.chips.len(), second.chips.len()), (26, 14));
    hand.is_clear("two side pots");

    // You fold.
    hand.goes_on(check);
    assert_eq!(side_pots(&mut hand), ["180 of B, C", "60 of B"]);
    while hand.table().view().unmatched.is_some() {
        hand.until_due();
    }
    // One side pot is left.
    assert_place(&hand.pot().expect("the pot"), (1124.0, 1416.0, 385.0));
    let [pan] = &hand.pans()[..] else {
        panic!("one side pot");
    };
    assert_place(pan, (1560.0, 1416.0, 330.0));
    assert_faces(pan, &["B", "C"], (1800.0, 1346.0, 62.0, 76.0));
    hand.is_clear("the 60 go back");
}

/// The amount of each side pot, and whose faces stand beside it.
fn side_pots(hand: &mut Played) -> Vec<String> {
    let pans = hand.pans().into_iter().map(|pan| {
        let whose: Vec<String> = pan.faces.into_iter().map(|it| it.1).collect();
        format!("{} of {}", pan.number, whose.join(", "))
    });
    pans.collect()
}

/// Issue #232: "If nobody else can play for them any more, they stay where they are until they go back." Bram has
/// raised to 100, Calla is all-in with 60, Dorn has folded, and you have 30. Your call divides what is matched, and
/// no part of Bram's 40 comes into it.
#[test]
fn chips_that_you_cannot_reach_never_have_your_face() {
    let sends = |question: &Question, _: u32| {
        let plays = |view: &View| match view.seat {
            Seat::B if view.target == 2 => Action::Raise { to: 100 },
            Seat::D => Action::Fold,
            _ => calls(view),
        };
        vec![(SECOND, reply(question, plays))]
    };
    for (action, stands, stays) in [
        (Action::Call, vec!["91"], vec!["60 of B, C"]),
        (Action::Fold, vec!["123"], vec![]),
    ] {
        let mut hand = with_stacks(Seat::C, [30, 200, 60, 200], sends);
        hand.watch();
        assert_eq!(numbers(&mut hand), ["123", "40"]);
        assert_eq!(side_pots(&mut hand), ["40 of B"]);
        hand.is_clear("chips that you cannot reach");

        hand.act(action);
        let mut before = stays.clone();
        before.push("40 of B");
        assert_eq!(side_pots(&mut hand), before);
        hand.is_clear("your answer");
        while hand.table().view().unmatched.is_some() {
            hand.until_due();
        }
        assert_eq!(side_pots(&mut hand), stays);
        let pot = hand.pot().expect("the pot");
        assert_eq!(vec![&*pot.number], stands);
        // The places of round 8: "The pot, alone", and the pot beside a side pot.
        let place = match stays.is_empty() {
            true => (1340.0, 1420.0, 392.0),
            false => (1124.0, 1416.0, 385.0),
        };
        assert_place(&pot, place);
        hand.is_clear("the 40 go back");
    }
}

/// The amounts on the pot and on the pans, from left to right.
pub fn numbers(hand: &mut Played) -> Vec<String> {
    let pots = hand.pot().into_iter().chain(hand.pans());
    pots.map(|pot| pot.number).collect()
}

/// The chips of the pot on the table.
fn pile(hand: &mut Played) -> Vec<Chip> {
    let pot = hand.pot().expect("the pot");
    pot.chips.into_iter().map(|(_, chip)| chip).collect()
}

/// Issue #231: "Looking back shows each earlier moment's pile as it lay then."
#[test]
fn looking_back_shows_the_chips_as_they_lay() {
    let mut hand = known(bets_on_the_river);
    let mut seen = Vec::new();
    while seen.len() < 12 {
        seen.push((hand.table().view().moment, pile(&mut hand)));
        hand.goes_on(calls);
    }
    for (moment, lay) in seen.into_iter().rev() {
        while hand.table().view().moment != moment {
            hand.presses(Press::Earlier);
        }
        assert_eq!(pile(&mut hand), lay, "at {moment:?}");
    }
}

/// Issue #231: "A fall depends on the hand's number, the event and the amounts. Never on the seed of the
/// shuffle or on a card."
#[test]
fn chips_fall_the_same_whatever_the_cards_are() {
    // Dorn deals in both, so the same members post the blinds.
    let hands = (0..).map(|deck| Played::evening(shuffled(deck, slowly)));
    let mut hands = hands.filter(|it| it.table().view().button == Seat::D);
    let (mut one, mut other) = (hands.next().unwrap(), hands.next().unwrap());
    while one.table().view().board.len() < 5 {
        assert_eq!(pile(&mut one), pile(&mut other));
        one.goes_on(calls);
        other.goes_on(calls);
    }
    let board = |hand: &Played| hand.table().view().board.clone();
    assert_ne!(board(&one), board(&other));
    assert_eq!(pile(&mut one), pile(&mut other));
}

/// The same line. After four hands the same members post the same blinds again.
#[test]
fn the_chips_of_each_hand_fall_in_their_own_way() {
    let mut evening = known(slowly);
    let mut blinds = |hand: u32| {
        while evening.table().live_view().moment.hand < hand {
            evening.play_to_the_end(calls);
            evening.plays_on();
        }
        while evening.table().view().pot.total() < 3 {
            evening.until_due();
        }
        (evening.table().view().button, pile(&mut evening))
    };
    let (first, fifth) = (blinds(1), blinds(5));
    assert_eq!((first.0, first.1.len()), (fifth.0, fifth.1.len()));
    assert_ne!(first.1, fifth.1);
}

/// Issue #231: "What lay still after one event is where the next fall begins." You call after Dorn has put in
/// 398, and nine more chips come to the 81.
#[test]
fn chips_fall_on_those_that_lay_there() {
    let mut hand = with_stacks(Seat::D, [398, 32, 100, 398], dorn_goes_all_in);
    hand.watch();
    let lay = pile(&mut hand);
    hand.act(Action::Call);
    let lies = pile(&mut hand);
    assert_eq!((lay.len(), lies.len()), (81, 90));
    let stayed = |chip: &&Chip| lies.iter().any(|it| it.at.distance(chip.at) < 1.0);
    let stayed = lay.iter().filter(stayed).count();
    assert!(stayed > 60, "just {stayed} stayed about where they lay");
}

/// Issue #231: "The small picture on the sheet between hands shows the same pile as the table." The pot is in
/// it when the evening ends within a hand.
#[test]
fn the_picture_on_the_sheet_has_the_same_chips() {
    let mut hand = known(raises);
    hand.watch();
    let lay = pile(&mut hand);
    hand.asks_to_close();
    hand.later(crate::JUST_NOW);
    hand.presses(Press::EndIt);
    let pot = hand.pots().pop().expect("the pot in the picture");
    assert!(pot.area.width() < 300.0, "{:?}", pot.area);
    let chips: Vec<Chip> = pot.chips.into_iter().map(|it| it.1).collect();
    assert_eq!((pot.number.as_str(), chips), ("19", lay));
}

/// Issue #186. The unmatched 39 come back separately. Of the 454 left in
/// the middle, Bram takes 4 × 32, the owner and Calla split 3 × 68, and
/// the owner also takes the 2 × 61 above Calla's all-in.
#[test]
fn chips_that_go_back_are_separate_from_bets_and_wins() {
    for (shorter, back_to) in [(Seat::D, "you"), (Seat::A, "Dorn")] {
        let mut table = staged_hand::table();
        table.members.get_mut(&shorter).unwrap().stack = 161;
        let mut hand = at_the_table(table, staged_hand::cards(), Answers::of(all_in, |_| None));
        hand.watch();
        hand.goes_on(most);
        let mut pans = Vec::new();
        while !matches!(hand.table().view().history.last(), Some(Event::Returned(_))) {
            pans = hand.pans();
            hand.until_due();
        }
        // They lay in the last side pot. They are taken from the top, and the others stay as they lay.
        let before = pans.pop().expect("two side pots");
        let after = hand.pans().pop().expect("two side pots");
        assert_eq!((&*before.number, &*after.number), ("161", "122"));
        let [lay, lies] = [before, after]
            .map(|pan| -> Vec<Chip> { pan.chips.into_iter().map(|it| it.1).collect() });
        assert_eq!((lay.len(), lies.len()), (25, 21));
        let gone = lay.iter().filter(|it| !lies.contains(it));
        let lowest = gone.map(|it| it.at.y).fold(f32::MAX, f32::min);
        assert!(lies.iter().all(|it| lay.contains(it) && it.at.y <= lowest));
        assert_eq!(numbers(&mut hand), ["128", "204", "122"]);
        let piles = hand.piles();
        let [back] = piles[..] else {
            panic!("just the return: {piles:?}");
        };
        hand.amount_beside(back, "39");
        assert!(distance(hand.found(&format!("back to {back_to}")), back) < 30.0);
        assert_eq!(hand.amounts(), [161, 32, 100, 161].map(Some));
        hand.is_clear("the return");

        // What you have won stands there while others still play for the rest. The pots that are left keep their
        // places until the last has gone.
        let stood = hand.pot().expect("the pot").area;
        while hand.piles().is_empty() || hand.says("back to") {
            hand.until_due();
        }
        assert_eq!(numbers(&mut hand), ["128", "204"]);
        assert_eq!(hand.pot().expect("the pot").area, stood);
        assert!(hand.size_of("+122") > 40.0);
        hand.is_clear("the first award");

        hand.play_to_the_end(calls);
        let piles = hand.piles();
        let [left, yours, across] = piles[..] else {
            panic!("just the three winners: {piles:?}");
        };
        hand.amount_beside(left, "+128");
        hand.amount_beside(yours, "+224");
        hand.amount_beside(across, "+102");
        hand.is_clear("the three awards");
    }
}

/// Issue #186. Four equal stacks at the staged table's limit make one pot.
/// The sixes win it all, whether the owner or the member on the left holds them.
#[test]
fn the_whole_table_can_go_to_one_member() {
    for winner in ["You", "Bram"] {
        let mut table = staged_hand::table();
        for member in table.members.values_mut() {
            member.stack = 250_000_000;
        }
        let mut pair = ["A♣ 9♦", "6♥ 5♥", "A♦ 8♣", "7♣ 2♠"];
        if winner == "You" {
            pair.swap(0, 1);
        }
        let deal = cards(pair, "A♥ J♠ 6♣ K♦ 6♠");
        let mut hand = at_the_table(table, deal, Answers::of(all_in, |_| None));
        hand.watch();
        hand.goes_on(most);
        hand.watch_for(|event| matches!(event, Event::Showdown { .. }));
        assert_eq!(hand.piles(), []);
        assert_eq!(hand.pot().expect("the pot").number, "1000000000");
        hand.is_clear("all four stacks in the pot");
        hand.play_to_the_end(calls);
        let [won] = hand.piles()[..] else {
            panic!("one award");
        };
        hand.amount_beside(won, "+1000000000");
        assert!(hand.found(winner).max.x < hand.stack_beside(winner).min.x);
        hand.is_clear("one winner");
    }
}

/// "The longest names and the largest amounts fit." Everybody has bought in more often than an
/// evening allows for, and every chip goes in.
#[test]
fn the_longest_names_and_the_largest_amounts_fit() {
    let names = [
        "WWWWWWWWWWWWWWWWWWWWWWWW",
        "Wolframmwintersteinbrook",
        "BARTHOLOMEW FEATHERSTONE",
    ];
    let folder = a_folder();
    let mut before = seated_with(folder.path(), at_once, names);
    before.is_clear("before the first hand");

    for button in [Seat::A, Seat::B, Seat::C, Seat::D] {
        let mut table = staged_hand::table();
        table.button = button;
        let stacks = [8888, 6666, 4444, 8888];
        let everybody = [Seat::A, Seat::B, Seat::C, Seat::D].into_iter();
        for ((seat, stack), name) in everybody.zip(stacks).zip(["You"].into_iter().chain(names)) {
            let name = name.to_owned();
            table
                .members
                .insert(seat, poker_unfolded::StagedMember { name, stack });
        }
        let mut hand = at_the_table(table, staged_hand::cards(), Answers::of(all_in, |_| None));
        let mut most_chips = 0;
        while !hand.table().hand_is_over() {
            hand.is_clear("all of 28886 chips");
            let (pot, pans) = (hand.pot().into_iter(), hand.pans().into_iter());
            for (pot, inside) in pot.map(|it| (it, POT)).chain(pans.map(|it| (it, PAN))) {
                for (_, chip) in &pot.chips {
                    assert!(lies_in(chip, inside), "{chip:?} of {}", pot.number);
                }
            }
            // Issue #232: "A side pot shows half as many chips as a main pot of its size, at most 45."
            most_chips = hand
                .pans()
                .iter()
                .map(|it| it.chips.len())
                .fold(most_chips, usize::max);
            hand.goes_on(most);
        }
        assert_eq!(most_chips, 45);
        hand.is_clear("who won 28886 chips");
    }
}

/// Round 5 gives the bards, knights, rangers and mages different heights so they
/// can stand beside the corner mark. Even with the gold edge the feet line up.
#[test]
fn the_twelve_adventurers_stand_on_their_cards() {
    use bevy::prelude::Color;
    for (suit, ink, heights) in [
        ("♥", [0xde, 0x44, 0x25], [0.872, 0.899, 0.917]),
        ("♠", [0x17, 0x19, 0x24], [0.908, 0.890, 0.890]),
        ("♣", [0x1a, 0x6e, 0x3d], [0.792, 0.836, 0.854]),
        ("♦", [0x24, 0x70, 0xc4], [0.908, 0.854, 0.818]),
    ] {
        let own = format!("K{suit} Q{suit}");
        let board = format!("J{suit} 9♣ T♣ 5♦ 7♥");
        let mut hand = dealt(cards([&own, "2♠ 3♠", "2♥ 3♥", "2♦ 3♦"], &board), slowly);
        while hand.table().view().board.is_empty() {
            hand.goes_on(calls);
        }
        let [red, green, blue] = ink;
        let ranks = [("K", "yours 1"), ("Q", "yours 2"), ("J", "board 1")];
        for ((rank, place), height) in ranks.into_iter().zip(heights) {
            assert_eq!(hand.colour_of(rank), Color::srgb_u8(red, green, blue));
            let card = hand.card(place);
            let pictures = hand.pictures_on(card);
            // From smallest to largest, the suit, the adventurer and the map.
            let [suit_mark, figure, paper] = pictures[..] else {
                panic!("{rank}{suit} shows {pictures:?}");
            };
            assert_eq!(paper, card);
            assert!(suit_mark.width() < 0.25 * card.width());
            assert!((figure.height() - height * card.height()).abs() <= 1.0);
            assert!((card.max.x - figure.max.x - 0.031 * card.width()).abs() <= 1.0);
            assert!((card.max.y - figure.max.y - 0.035 * card.height()).abs() <= 1.0);
        }
    }
}
