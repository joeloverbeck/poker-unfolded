//! How cards come: the deal, the burned card, the flop, the turn and the river, and the rivals' cards at a
//! showdown, each seen on its way and once it lies there. What is true of everything that moves is in `moving`.

use bevy::input::ButtonState;
use bevy::prelude::{Rect, Vec2};
use poker_unfolded::StagedMember;

use super::moving::{BOARD, HANDS, near, seconds};
use super::*;

/// Where a card lies once it has been dealt: the first and the second of this member. Those of a rival lie
/// 0.32 of their width of 70 to either side of the middles in round 8, "Places".
fn dealt_place(seat: Seat, second: bool) -> Vec2 {
    let middle = match seat {
        Seat::A => return Vec2::new(if second { 934.0 } else { 680.0 }, 1546.0),
        Seat::B => Vec2::new(672.0, 1147.0),
        Seat::C => Vec2::new(1828.0, 1077.0),
        Seat::D => Vec2::new(2400.0, 1147.0),
    };
    middle + Vec2::new(if second { 22.4 } else { -22.4 }, 0.0)
}

impl Played {
    /// The middle of every card that anybody holds, on its way or not, face down or up.
    fn held(&mut self) -> Vec<Vec2> {
        let names = ["covered card", "your covered card", "card face up"];
        let all = names.map(|name| self.areas_of(name)).into_iter().flatten();
        all.map(|card| card.center()).collect()
    }

    /// Goes on to so long after the first card could leave the deck.
    fn deals_on_to(&mut self, time: f32) {
        self.on_to(self.cards_wait() + seconds(time));
    }
}

/// A hand when its two cards have been coming to everybody for so long. The chips of the big blind lie in the pot
/// before the first one leaves (issue #237).
fn at_the_deal(table: StagedTable, mut deal: StagedDeal, time: f32) -> Played {
    deal.private_cards
        .retain(|seat, _| table.members.contains_key(seat));
    let mut hand = at_the_table(table, deal, Answers::of(never, |_| None));
    while hand.table().due().is_some() && hand.table().view().private_cards.is_none() {
        hand.stop_within(Duration::ZERO);
        hand.until_due();
    }
    assert_eq!(hand.held(), [], "no card comes with the chips");
    hand.deals_on_to(time);
    hand
}

/// Issue #236: "The deal goes clockwise from the first member after the button, two rounds, one card every
/// 0.34 seconds. With two members left, the one without the button gets the first card. An empty place gets
/// none." Round 8 has 0.92 seconds for a card and 1.1 for yours.
#[test]
fn cards_are_dealt_one_at_a_time_clockwise_from_the_button() {
    use Seat::{A, B, C, D};
    let table = |button, sit: &[Seat], before| {
        let mut table = StagedTable::for_a_new_evening(names(), A, button);
        table
            .members
            .retain(|seat, _: &mut StagedMember| sit.contains(seat));
        table.previous_big_blind = before;
        table
    };
    for (table, order) in [
        (table(D, &[A, B, C, D], None), vec![A, B, C, D]),
        (table(B, &[A, B, C, D], None), vec![C, D, A, B]),
        (table(A, &[A, B, C, D], None), vec![B, C, D, A]),
        // Dorn's place is empty and has the button.
        (table(D, &[A, B, C], Some(A)), vec![A, B, C]),
        (table(A, &[A, C], None), vec![C, A]),
        (table(C, &[A, C], None), vec![A, C]),
    ] {
        let mut hand = at_the_deal(table, cards(HANDS, BOARD), 0.0);
        let deck = hand.area_of("deck").min + 0.5 * Vec2::new(62.0, 86.8);
        let rounds = [false, true].map(|second| order.iter().map(move |seat| (*seat, second)));
        let all: Vec<(Seat, bool)> = rounds.into_iter().flatten().collect();
        let mut comes = Vec::new();
        for (index, (seat, _)) in all.iter().enumerate() {
            let leaves = 0.34 * index as f32;
            let lies = leaves + if *seat == A { 1.1 } else { 0.92 };
            comes.extend([(leaves + 0.001, index, false), (lies + 0.001, index, true)]);
        }
        comes.sort_by(|one, other| one.0.total_cmp(&other.0));
        for (time, index, has_come) in comes {
            hand.deals_on_to(time);
            let held = hand.held();
            if has_come {
                let lies = |(seat, second): &&(Seat, bool)| {
                    let place = dealt_place(*seat, *second);
                    held.iter().any(|it| near(*it, place))
                };
                let lie: Vec<_> = all.iter().filter(lies).copied().collect();
                assert_eq!(lie, all[..=index], "{order:?}, after {time} s");
            } else {
                assert_eq!(held.len(), index + 1, "{order:?}, after {time} s");
                assert!(held.iter().any(|it| near(*it, deck)), "from the deck");
            }
        }
    }
}

/// Issue #236: "While a card shows its back, nothing in the picture knows which card it is." And round 8: yours
/// turn over on the way.
#[test]
fn your_cards_are_not_known_before_they_turn_over_on_the_way() {
    let table = || StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let deal = |yours| {
        let [_, others @ ..] = HANDS;
        let deal = cards(
            [[yours].as_slice(), &others].concat().try_into().unwrap(),
            BOARD,
        );
        at_the_deal(table(), deal, 0.0)
    };
    let mut hand = deal("A♣ 9♦");
    let (mut other_second, mut both_other) = (deal("A♣ Q♥"), deal("K♠ Q♥"));
    // The first leaves at once and the second after 1.36 seconds. Each has turned halfway 0.74 seconds later.
    for (time, face_up) in [
        (0.4, 0),
        (0.7, 0),
        (0.78, 1),
        (1.1, 1),
        (1.8, 1),
        (2.06, 1),
        (2.14, 2),
        (2.5, 2),
    ] {
        for hand in [&mut hand, &mut other_second, &mut both_other] {
            hand.deals_on_to(time);
            assert_eq!(hand.how_many("card face up"), face_up, "after {time} s");
        }
        let seen = hand.everything();
        assert_eq!(
            seen == other_second.everything(),
            face_up < 2,
            "after {time} s"
        );
        assert_eq!(
            seen == both_other.everything(),
            face_up < 1,
            "after {time} s"
        );
    }
    hand.next();
    assert_eq!(
        hand.table().view().history.len(),
        2,
        "nothing else has happened"
    );
}

/// The middle of each place on the board, as round 5 has them: from 1124 in steps of 208, and 193 wide.
const ON_THE_BOARD: [Vec2; 5] = [
    Vec2::new(1220.5, 1579.0),
    Vec2::new(1428.5, 1579.0),
    Vec2::new(1636.5, 1579.0),
    Vec2::new(1844.5, 1579.0),
    Vec2::new(2052.5, 1579.0),
];

/// Everybody calls, and so many cards of this board lie there or are on their way for so long.
pub(super) fn come(board: &str, count: usize, time: f32) -> Played {
    come_from(Seat::D, board, count, time)
}

/// The same when this one has the deck.
fn come_from(button: Seat, board: &str, count: usize, time: f32) -> Played {
    let mut hand = dealt_by(button, cards(HANDS, board), |question, _| {
        vec![(SECOND, reply(question, calls))]
    });
    loop {
        hand.stop_within(seconds(time));
        hand.goes_on(calls);
        if hand.table().view().board.len() == count {
            return hand;
        }
        hand.next();
    }
}

impl Played {
    /// The middles of the cards on their way to the board that show their backs, and of all its cards that lie
    /// face up.
    fn on_the_board(&mut self) -> (Vec<Vec2>, Vec<Vec2>) {
        let mut middles = |name| {
            let cards = self.areas_of(name).into_iter().map(|card| card.center());
            let mut there: Vec<_> = cards.filter(|it| it.x > 1100.0).collect();
            there.sort_by(|one, other| one.x.total_cmp(&other.x));
            there
        };
        (middles("covered board card"), middles("card face up"))
    }
}

fn all_near(cards: &[Vec2], places: &[Vec2]) -> bool {
    cards.len() == places.len()
        && cards
            .iter()
            .zip(places)
            .all(|(it, place)| near(*it, *place))
}

/// Issue #236: "The flop arrives face down in one place, turns over together and spreads." Round 8: "They turn
/// over together at 0.9 and spread at 1.4", with 2.1 seconds in all. They leave 0.74 seconds after the burned
/// card, as in round 9.
#[test]
fn the_flop_arrives_in_one_place_turns_over_and_spreads() {
    let mut hand = come(BOARD, 3, 0.0);
    let in_one_place = |cards: &[Vec2]| {
        cards.len() == 3 && cards.iter().all(|it| it.distance(ON_THE_BOARD[0]) < 25.0)
    };
    assert_eq!(hand.on_the_board(), (vec![], vec![]));
    for time in [1.61, 1.83] {
        hand.on_to(seconds(time));
        let (backs, faces) = hand.on_the_board();
        assert!(
            in_one_place(&backs) && faces.is_empty(),
            "{time} s: {backs:?} {faces:?}"
        );
    }
    for time in [1.87, 2.13] {
        hand.on_to(seconds(time));
        let (backs, faces) = hand.on_the_board();
        assert!(
            backs.is_empty() && in_one_place(&faces),
            "{time} s: {backs:?} {faces:?}"
        );
    }
    hand.on_to(seconds(2.49));
    let (_, faces) = hand.on_the_board();
    assert!(faces[1].x > ON_THE_BOARD[0].x + 50.0 && faces[1].x < ON_THE_BOARD[1].x - 50.0);
    hand.on_to(seconds(2.83));
    assert!(hand.moves());
    hand.next();
    assert!(all_near(&hand.on_the_board().1, &ON_THE_BOARD[..3]));
}

/// Issue #236: "The turn arrives, waits and turns over. The river does the same more slowly." Round 8 has 1.6
/// and 1.95 seconds for them.
#[test]
fn the_turn_and_the_river_arrive_and_then_turn_over() {
    for (count, half_over, lies) in [(4, 2.065, 2.34), (5, 2.24, 2.69)] {
        let mut hand = come(BOARD, count, 0.0);
        let (before, place) = (&ON_THE_BOARD[..count - 1], ON_THE_BOARD[count - 1]);
        for time in [1.69, 1.79, half_over - 0.02] {
            hand.on_to(seconds(time));
            let (backs, faces) = hand.on_the_board();
            assert!(all_near(&backs, &[place]), "after {time} s: {backs:?}");
            assert!(all_near(&faces, before), "after {time} s: {faces:?}");
        }
        hand.on_to(seconds(half_over + 0.02));
        let (backs, faces) = hand.on_the_board();
        assert!(backs.is_empty() && all_near(&faces, &ON_THE_BOARD[..count]));
        hand.on_to(seconds(lies - 0.01));
        assert!(hand.moves(), "it still turns");
    }
}

/// Issue #262: "Before the flop, the turn and the river the top card goes beside the deck while the deck rises, slides
/// under it, and the deck comes down. The new cards for the board leave the deck after that. From the owner's own deck
/// the burned card still leaves upwards." Round 9 has 0.66 seconds for the card, and the deck comes down from 0.54 to
/// 0.8.
#[test]
fn the_deck_rises_for_a_burned_card_before_the_flop_the_turn_and_the_river() {
    use Seat::{A, D};
    for (button, count, burned) in [(D, 3, 1), (D, 4, 2), (D, 5, 3), (A, 3, 1)] {
        let mut hand = come_from(button, BOARD, count, 0.0);
        let rest = hand.area_of("deck");
        let on_top = rest.min + 0.5 * Vec2::new(62.0, 86.8);
        let last = |hand: &mut Played| {
            let lie = hand.areas_of("card under the deck");
            assert_eq!(lie.len(), burned);
            let depth = hand.depths_of("card under the deck").into_iter().max();
            let highest = *lie.last().expect("the burned card");
            let deck = hand.depths_of("deck")[0];
            (highest, depth.expect("the burned card") > deck)
        };
        let is_up = |hand: &mut Played| {
            let up = rest.center() - Vec2::new(0.0, 26.0);
            near(hand.area_of("deck").center(), up)
        };
        let (card, is_above) = last(&mut hand);
        assert!(
            near(card.center(), on_top) && is_above,
            "it lies on the deck"
        );
        hand.on_to(seconds(0.32));
        let (card, is_above) = last(&mut hand);
        let beside = match button {
            A => card.center().y < rest.min.y,
            _ => card.center().y > rest.max.y,
        };
        assert!(is_above && beside, "it is beside the deck");
        // It goes from in front of the deck to below it while neither covers any of the other.
        for (time, is_in_front) in [(0.32, true), (0.34, false)] {
            hand.on_to(seconds(time));
            let (card, is_above) = last(&mut hand);
            let over_each_other = card.intersect(hand.area_of("deck"));
            assert!(over_each_other.is_empty(), "{button:?}, after {time} s");
            assert_eq!(is_above, is_in_front);
        }
        for time in [0.34, 0.53] {
            hand.on_to(seconds(time));
            assert!(is_up(&mut hand), "the deck is up after {time} s");
            assert!(!last(&mut hand).1, "it goes under the deck");
            let shadows = hand.shadows_of("card under the deck");
            assert!(shadows.iter().all(|it| *it < 8.1), "flat on the table");
        }
        hand.on_to(seconds(0.67));
        let (card, _) = last(&mut hand);
        assert!(!card.intersect(rest).is_empty() && !is_up(&mut hand));
        hand.on_to(seconds(0.73));
        assert_eq!(hand.how_many("covered board card"), 0, "none has left");
        hand.on_to(seconds(0.75));
        assert_eq!(hand.how_many("covered board card"), 1);
        hand.on_to(seconds(0.81));
        assert_eq!(hand.area_of("deck"), rest, "it has come down");
        hand.next();
        assert_eq!(last(&mut hand), (card, false), "it lies there");
    }
}

/// Issue #236: "While a card shows its back, nothing in the picture knows which card it is."
#[test]
fn no_card_of_the_board_is_known_before_it_turns_over() {
    // When the cards have turned halfway. The last king makes your nines the lower of three pairs.
    let boards = [
        (3, 1.85, [BOARD, "Q♦ T♠ 2♣ K♦ 4♠"]),
        (4, 2.065, [BOARD, "J♠ 8♠ 6♣ A♥ 4♠"]),
        (5, 2.24, [BOARD, "J♠ 8♠ 6♣ K♦ A♠"]),
        (4, 2.065, ["A♥ 9♠ K♦ 3♠ 4♠", "A♥ 9♠ K♦ K♥ 4♠"]),
    ];
    for (count, half_over, boards) in boards {
        let [mut hand, mut other] = boards.map(|board| come(board, count, 0.0));
        for time in [0.0, 0.5, 1.0, 1.5, half_over - 0.02] {
            for hand in [&mut hand, &mut other] {
                hand.on_to(seconds(time));
            }
            let is_known = hand.everything() != other.everything();
            assert!(!is_known, "{boards:?}, card {count}, {time} s");
        }
        for hand in [&mut hand, &mut other] {
            hand.on_to(seconds(half_over + 0.02));
        }
        assert!(hand.everything() != other.everything(), "{boards:?}");
    }
}

/// Everybody calls to the end, and so much time has passed since the last cards were shown.
fn shown(dealt_to: [&str; 4], time: f32) -> Played {
    let mut hand = dealt(cards(dealt_to, BOARD), |question, _| {
        vec![(SECOND, reply(question, calls))]
    });
    loop {
        hand.stop_within(seconds(time));
        hand.goes_on(calls);
        if hand.table().view().members[&Seat::B]
            .revealed_cards
            .is_some()
        {
            return hand;
        }
        hand.next();
    }
}

/// Issue #236: "At a showdown each card turns over in its place and grows, one after the other, member by
/// member." Round 8 has 0.95 seconds for a card, 0.3 apart.
#[test]
fn shown_cards_turn_over_and_grow_one_after_the_other() {
    let names = ["Bram 1", "Bram 2", "Calla 1", "Calla 2", "Dorn 1", "Dorn 2"];
    let mut hand = shown(HANDS, 0.0);
    let ends = names.map(|name| hand.card(name).center());
    let lie = |hand: &mut Played, name| {
        let cards = hand.areas_of(name).into_iter();
        // Neither yours nor those on the board.
        let theirs = cards.filter(|it| it.center().y < 1300.0);
        let mut theirs: Vec<Rect> = theirs.collect();
        theirs.sort_by(|one, other| one.center().x.total_cmp(&other.center().x));
        theirs
    };
    assert_eq!(lie(&mut hand, "covered card").len(), 6);
    assert_eq!(lie(&mut hand, "card face up").len(), 0);
    let mut comes = Vec::new();
    for index in 0..6 {
        let leaves = 0.3 * index as f32;
        // It begins to turn after a twentieth of its way and takes four fifths of it.
        comes.extend([(leaves + 0.40, index), (leaves + 0.46, index + 1)]);
    }
    comes.sort_by(|one, other| one.0.total_cmp(&other.0));
    for (time, face_up) in comes {
        hand.on_to(seconds(time));
        let faces = lie(&mut hand, "card face up").len();
        assert_eq!(faces, face_up, "after {time} s");
        assert_eq!(lie(&mut hand, "covered card").len(), 6 - face_up);
    }
    // The last left after 1.5 seconds.
    hand.on_to(seconds(2.44));
    assert!(hand.moves());
    hand.next();
    let cards = lie(&mut hand, "card face up");
    assert!(
        cards
            .iter()
            .zip(ends)
            .all(|(card, end)| near(card.center(), end))
    );
    assert!(cards.iter().all(|card| (card.width() - 111.0).abs() < 0.5));
}

/// The same with other concealed cards: a card that still lies face down is not known.
#[test]
fn a_card_that_is_shown_is_not_known_before_it_turns_over() {
    let mut hand = shown(HANDS, 0.0);
    // Dorn, whose cards come last, holds another second card.
    let mut other = shown(["A♣ 9♦", "2♥ 3♦", "7♣ T♦", "5♥ 2♣"], 0.0);
    for (time, same) in [(0.0, true), (1.0, true), (1.9, true), (1.96, false)] {
        for hand in [&mut hand, &mut other] {
            hand.on_to(seconds(time));
        }
        assert_eq!(
            hand.everything() == other.everything(),
            same,
            "after {time} s"
        );
    }
}

/// Two pair with yours, and a third card beside it.
const TWO_PAIR: &str = "A♥ 9♠ 6♣ K♦ 4♠";

/// Issue #236: "The name of the owner's hand, the five small cards and every gold edge come only once the card they
/// tell of lies face up." And "Gold edges ease in card by card, with a glow that rises and fades." Round 8 has 0.75
/// seconds for a card, 0.09 apart.
#[test]
fn names_and_gold_wait_until_the_cards_lie_face_up() {
    let mut hand = come(TWO_PAIR, 3, 0.0);
    let yours = ["yours 1", "yours 2"];
    // Each of the five small cards is its paper and its suit.
    let small = Rect::new(44.0, 1572.0, 504.0, 1690.0);
    for time in [0.0, 1.0, 2.0, 2.83] {
        hand.on_to(seconds(time));
        assert!(!hand.says("Two pair"), "after {time} s");
        assert_eq!(hand.pictures_on(small).len(), 0, "after {time} s");
        assert_eq!(hand.gold(), yours, "after {time} s");
    }
    // The three cards lie there after 2.84 seconds. The gold of each has come for a while before it is all there.
    let mut wide = [0.0; 3];
    for (time, board) in [(2.85, 0), (3.16, 1), (3.25, 2), (3.34, 3)] {
        hand.on_to(seconds(time));
        assert!(hand.says("Two pair"), "after {time} s");
        assert_eq!(hand.pictures_on(small).len(), 10, "after {time} s");
        let all = ["board 1", "board 2", "board 3", "yours 1", "yours 2"];
        assert_eq!(
            hand.gold(),
            [&all[..board], &yours].concat(),
            "after {time} s"
        );
        for (name, wide) in ["board 1", "board 2", "board 3"].iter().zip(&mut wide) {
            let (width, _) = hand.gold_around(name).expect("a card");
            assert!(width >= *wide, "{name} after {time} s");
            *wide = width;
        }
    }
    // The third only belongs to the hand. Its edge doesn't glow in the end.
    let light = |hand: &mut Played| hand.gold_around("board 3").expect("a card").1;
    let rises = light(&mut hand);
    hand.on_to(seconds(3.395));
    let most = light(&mut hand);
    hand.on_to(seconds(3.69));
    let fades = light(&mut hand);
    assert!(
        rises > 0.0 && most > rises && fades < most,
        "{rises} {most} {fades}"
    );
    hand.next();
    assert_eq!(light(&mut hand), 0.0);
    assert!(
        hand.gold_around("board 1").expect("a card").1 > 0.0,
        "it names the hand"
    );
}

/// The same for the first cards. "No cards yet" goes as soon as they come.
#[test]
fn your_first_cards_turn_gold_once_all_are_dealt() {
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let mut hand = at_the_deal(table, cards(HANDS, BOARD), 0.0);
    for time in [0.0, 2.0, 3.29] {
        hand.deals_on_to(time);
        for words in [
            "No cards yet",
            "both blinds are posted first",
            "Ace and nine",
        ] {
            assert!(!hand.says(words), "{words} after {time} s");
        }
        assert!(hand.gold().is_empty());
    }
    hand.next();
    assert!(hand.says("Ace and nine"));
    assert_eq!(hand.gold(), ["yours 1", "yours 2"]);
}

/// The cards that win turn gold one after the other too. Dorn wins with three kings.
#[test]
fn the_cards_that_win_turn_gold_one_after_the_other() {
    let mut hand = shown(["A♣ 9♦", "2♥ 3♦", "7♣ T♦", "K♣ K♥"], 0.0);
    hand.next();
    // The king on the board is in your hand, and jack and eight are in both.
    let yours = ["board 1", "board 2", "board 4", "yours 1", "yours 2"];
    assert_eq!(hand.gold(), yours);
    hand.stop_within(Duration::ZERO);
    hand.watch_for(|event| matches!(event, Event::PotAwarded(_)));
    // They wait for the pot.
    assert_eq!(hand.gold(), yours);
    hand.on_to(seconds(0.95));
    assert_eq!(hand.gold(), yours[..3]);
    hand.on_to(seconds(0.95 + 0.34));
    assert_eq!(hand.gold(), [&yours[..3], &["Dorn 1"]].concat());
    hand.next();
    assert_eq!(hand.gold(), [&yours[..3], &["Dorn 1", "Dorn 2"]].concat());
}

/// Issue #236: "Opening Help finishes the movement first, so it never explains a card that is face down." And #229:
/// "Any press of a button or key finishes it".
#[test]
fn help_finishes_what_is_on_its_way() {
    let mut rest = come(TWO_PAIR, 3, 0.0);
    rest.next();
    rest.lets_go_of_the_buttons();
    for time in [0.0, 0.3, 1.2, 2.0, 2.8] {
        let mut hand = come(TWO_PAIR, 3, time);
        assert!(hand.moves());
        hand.clicks(Press::OpenHelp, 1);
        assert!(!hand.moves(), "after {time} s");
        assert!(hand.on_the_board().0.is_empty() && hand.says("Two pair"));
        hand.clicks(Press::CloseHelp, 1);
        assert!(!hand.moves(), "after {time} s");
        hand.lets_go_of_the_buttons();
        assert!(hand.everything() == rest.everything(), "after {time} s");
    }
}

/// Issue #235: "Any press of a button or key finishes what is moving and does what it does today." The table is drawn again between
/// the two ends of a slow click.
#[test]
fn a_slow_click_counts_while_cards_are_on_their_way() {
    for time in [0.2, 1.2, 2.8] {
        let mut hand = come(TWO_PAIR, 3, time);
        let before = hand.position();
        hand.point("check");
        for state in [ButtonState::Pressed, ButtonState::Released] {
            assert_eq!(hand.position(), before);
            hand.button(state);
            hand.next();
        }
        assert_eq!(hand.position(), before + 1, "after {time} s");
    }
}

/// Issue #236: "When everybody is all-in, the flop, the turn and the river come one after the other without a press,
/// each at rest before the next."
#[test]
fn the_board_comes_by_itself_once_everybody_is_all_in() {
    let mut hand = dealt(cards(HANDS, BOARD), all_in);
    while hand.table().choices().is_none() {
        hand.until_due();
    }
    hand.act(most(hand.table().view()));
    let mut seen = Vec::new();
    while hand.table().view().board.len() < 5 {
        let before = hand.table().view().board.len();
        hand.until_due();
        let lie = hand.table().view().board.len();
        if lie > before {
            assert!(!hand.moves() && hand.table().choices().is_none());
            let (backs, faces) = hand.on_the_board();
            assert!(backs.is_empty() && all_near(&faces, &ON_THE_BOARD[..lie]));
            seen.push(lie);
        }
    }
    assert_eq!(seen, [3, 4, 5]);
}

/// Round 8: "What is in the air passes in front of everything that lies on the table: cards, name plates, the deck
/// and the folded cards." From Dorn's deck a card also passes the words and the buttons at the right.
#[test]
fn a_card_in_the_air_passes_in_front_of_everything() {
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    let mut deal = at_the_deal(table, cards(HANDS, BOARD), 1.7);
    let mut flop = come(BOARD, 3, 1.2);
    for (hand, name, flying) in [
        (&mut deal, "your covered card", 1),
        (&mut flop, "covered board card", 3),
    ] {
        let in_the_air = hand.depths_of(name);
        assert_eq!(in_the_air.len(), flying);
        let lowest = *in_the_air.iter().min().expect("a card in the air");
        for lies in ["deck", "help", "reply"] {
            let depths = hand.depths_of(lies);
            let is_behind = !depths.is_empty() && depths.iter().all(|it| *it < lowest);
            assert!(is_behind, "{lies} {depths:?} {name} {in_the_air:?}");
        }
        let faces = hand.depths_of("card face up");
        assert!(!faces.is_empty() && faces.iter().all(|it| *it < lowest));
        // It is no longer in front of anything once it lies there.
        hand.next();
        let deck = hand.depths_of("deck")[0];
        assert!(hand.depths_of("card face up").iter().all(|it| *it < deck));
    }
}
