//! The table in the painted card room: everything stands where `art/rounds/05-overhaul` has it, and
//! can be read there in every situation.
//!
//! The quotes are from issue #182 unless otherwise marked.

use bevy::math::Rect;

use super::in_the_hall::{a_folder, at_once, seated_with};
use super::*;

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

/// "The dealer button lies beside whoever has it, for each of the four seats."
#[test]
fn the_dealer_button_lies_beside_whoever_has_it() {
    let names = ["You", "Bram", "Calla", "Dorn"];
    for (seat, name) in [Seat::A, Seat::B, Seat::C, Seat::D].into_iter().zip(names) {
        let table = StagedTable::for_a_new_evening(super::names(), Seat::A, seat);
        let members = Answers::of(slowly, |_| None);
        let mut hand = at_the_table(table, staged_hand::cards(), members);
        hand.watch();
        let button = hand.dealer_button();
        let far = |hand: &mut Played, name: &str| {
            let (words, width) = (hand.found(name), if name == "You" { 330.0 } else { 440.0 });
            let left = bevy::math::Vec2::new(words.min.x - 46.0, words.center().y);
            let plate = Rect::new(left.x, left.y - 43.0, left.x + width, left.y + 43.0);
            distance(button, plate)
        };
        let its = far(&mut hand, name);
        for other in names.into_iter().filter(|it| *it != name) {
            let other = far(&mut hand, other);
            assert!(its < 60.0 && its < other, "{name}: {its}, {other}");
        }
        for card in ["Bram 1", "Calla 1", "Dorn 1", "yours 1"] {
            let card = hand.card(card);
            assert!(distance(button, card) > 0.0, "{name}: {button:?} {card:?}");
        }
        let decides = hand.found("Your decision");
        assert!(distance(button, decides) > 0.0, "{name}: {button:?}");
        hand.is_clear(name);
    }
}

/// "Labels sit on the upper edge of a name plate, with 'Wake' beside 'Dozed off'. The words are
/// today's."
#[test]
fn labels_sit_on_the_upper_edge_of_a_plate() {
    let on_the_plate = |hand: &mut Played, label: &str, name: &str| {
        let [label, name] = [label, name].map(|it| hand.found(it));
        let above = name.center().y - label.center().y;
        assert!((40.0..75.0).contains(&above), "{label:?} {name:?}");
        assert!(label.min.x > name.min.x - 46.0 && label.max.x < name.min.x + 394.0);
        label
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
    on_the_plate(&mut hand, "Deciding", "Calla");
    while !hand.on_show("wake") {
        hand.until_due();
    }
    let dozed = on_the_plate(&mut hand, "Dozed off", "Calla");
    let wake = on_the_plate(&mut hand, "Wake", "Calla");
    assert!(dozed.max.x < wake.min.x && dozed.center().y == wake.center().y);
    hand.is_clear("dozed off");
    hand.presses(Press::Wake(Seat::C));
    on_the_plate(&mut hand, "Waking\u{2026}", "Calla");
    hand.is_clear("being woken");

    let mut hand = known(slowly);
    hand.watch();
    on_the_plate(&mut hand, "Your decision", "You");
}

/// "The chips of this round, the owner's own among them, the pot with what it came from [...] can all
/// be read, each beside what it belongs to."
#[test]
fn chips_lie_beside_whose_they_are() {
    let mut hand = known(raises);
    hand.watch();
    // Beside the cards of whoever put them in.
    for (chips, cards, before) in [("14", "Dorn 2", None), ("2", "Calla 2", Some("Bram 2"))] {
        let places = hand.all_places_of(chips);
        let beside = |cards: Rect| {
            let is_near = |it: &&Rect| {
                let gap = it.min.x - cards.max.x;
                (0.0..200.0).contains(&gap) && (cards.min.y..cards.max.y).contains(&it.center().y)
            };
            places.iter().filter(is_near).count()
        };
        for cards in std::iter::once(cards).chain(before) {
            assert_eq!(
                beside(hand.card(cards)),
                1,
                "{chips} at {cards}: {places:?}"
            );
        }
    }
    let yours = hand.found("yours, this round");
    let number = hand.all_places_of("1");
    let above = number.iter().find(|it| distance(**it, yours) < 20.0);
    assert!(
        above.is_some_and(|it| it.center().y < yours.min.y),
        "{number:?}"
    );

    let [pot, total] = ["POT", "19"].map(|it| hand.found(it));
    let from = hand.found("19 this round");
    let unmatched = hand.found("12 of it Dorn\u{2019}s, unmatched");
    assert!(pot.center().y < total.min.y && total.min.x == pot.min.x);
    assert!(from.min.y > total.min.y && unmatched.min.y > from.min.y);
    hand.is_clear("the chips of this round");
}

/// Issue #186. On either side of every cut, the owner's raise shows its exact
/// total beside one of the six heights on the felt. The others have put in 2 each.
#[test]
fn clay_piles_grow_after_each_limit() {
    for (to, height) in [
        (10, 51),
        (11, 59),
        (20, 59),
        (21, 67),
        (40, 67),
        (41, 75),
        (80, 75),
        (81, 84),
        (160, 84),
        (161, 92),
    ] {
        let mut hand = known(slowly);
        hand.watch();
        hand.act(Action::Raise { to });
        let piles = hand.piles();
        let [left, yours, across, pot, small, right] = piles[..] else {
            panic!("four bets and two piles in the pot at {to}: {piles:?}");
        };
        assert_eq!(yours.width(), 104.0);
        assert!(
            (yours.height() - height as f32).abs() <= 1.0,
            "{to}: {yours:?}"
        );
        hand.amount_beside(yours, &to.to_string());
        for rival in [left, across, right] {
            hand.amount_beside(rival, "2");
        }
        assert_eq!((pot.width(), small.width()), (112.0, 112.0));
        assert_eq!(pot.max.x, small.min.x);
        hand.amount_beside(small, &(to + 6).to_string());
        hand.is_clear("after the raise");
    }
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
        hand.watch_for(|event| matches!(event, Event::Returned(_)));
        let piles = hand.piles();
        let [left, back, yours, across, pot, small, right] = piles[..] else {
            panic!("four bets, the return and the pot: {piles:?}");
        };
        hand.amount_beside(back, "39");
        assert!(distance(hand.found(&format!("back to {back_to}")), back) < 30.0);
        for (pile, amount) in [
            (left, "32"),
            (yours, "161"),
            (across, "100"),
            (right, "161"),
        ] {
            hand.amount_beside(pile, amount);
        }
        assert!(pot.height() > small.height());
        hand.amount_beside(small, "454");
        hand.is_clear("the return");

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
        let [pot, small] = hand.piles()[..] else {
            panic!("the pot alone");
        };
        assert!(pot.height() > small.height());
        hand.amount_beside(small, "1000000000");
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
        while !hand.table().hand_is_over() {
            hand.is_clear("all of 28886 chips");
            hand.goes_on(most);
        }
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
            assert_eq!(hand.colours_of(rank).0, Color::srgb_u8(red, green, blue));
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

/// Measured on selected-table.jpg. The backs taper away from us, one pair
/// beside each seat. Only the two face-up cards at that seat stand upright.
#[test]
fn the_six_covered_cards_lie_on_the_felt() {
    let mut hand = known(slowly);
    hand.watch();
    let button = hand.dealer_button();
    for (x, y) in [(385.0, 1249.0), (1295.0, 1184.0), (2425.0, 1195.0)] {
        for left in [x, x + 140.0] {
            let place = Rect::new(left, y, left + 130.0, y + 85.0);
            assert_eq!(hand.pictures_on(place), [place]);
            assert!(distance(place, button) > 0.0);
        }
    }
}
