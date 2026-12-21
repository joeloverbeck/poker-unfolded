//! Helpers that every test of the game shares. They use only the public interface.

use std::collections::BTreeMap;

use poker_unfolded::{
    Action, Call, Card, Choice, Cost, Evening, Event, Moment, Rank, Seat, Sizes, StagedDeal,
    StagedMember, StagedTable, Submission, Suit, View,
};

pub const SEATS: [Seat; 4] = [Seat::A, Seat::B, Seat::C, Seat::D];

/// Cards written as the answer key writes them, such as "A♣ 9♦".
pub fn cards<const N: usize>(text: &str) -> [Card; N] {
    let cards: Vec<Card> = text.split_whitespace().map(card).collect();
    cards
        .try_into()
        .unwrap_or_else(|_| panic!("{text:?} does not name {N} cards"))
}

fn card(text: &str) -> Card {
    let rank = match text.chars().next() {
        Some('2') => Rank::Two,
        Some('3') => Rank::Three,
        Some('4') => Rank::Four,
        Some('5') => Rank::Five,
        Some('6') => Rank::Six,
        Some('7') => Rank::Seven,
        Some('8') => Rank::Eight,
        Some('9') => Rank::Nine,
        Some('T') => Rank::Ten,
        Some('J') => Rank::Jack,
        Some('Q') => Rank::Queen,
        Some('K') => Rank::King,
        Some('A') => Rank::Ace,
        _ => panic!("no rank in {text:?}"),
    };
    let suit = match text.chars().nth(1) {
        Some('♣') => Suit::Clubs,
        Some('♦') => Suit::Diamonds,
        Some('♥') => Suit::Hearts,
        Some('♠') => Suit::Spades,
        _ => panic!("no suit in {text:?}"),
    };
    Card { rank, suit }
}

/// The key, "Complete diagnostic deal": who sits where, the opening stacks and the button.
/// The key names seats only, so each member here is named after their seat.
pub fn key_table() -> StagedTable {
    let member = |name: &str, stack| StagedMember {
        name: name.to_owned(),
        stack,
    };
    StagedTable {
        members: BTreeMap::from([
            (Seat::A, member("Member A", 200)),
            (Seat::B, member("Member B", 32)),
            (Seat::C, member("Member C", 100)),
            (Seat::D, member("Member D", 200)),
        ]),
        // The key: "Only A has the owner's private help."
        human: Seat::A,
        button: Seat::D,
        previous_big_blind: None,
    }
}

/// The key, "Complete diagnostic deal": the thirteen cards.
pub fn key_deal() -> StagedDeal {
    StagedDeal {
        private_cards: BTreeMap::from([
            (Seat::A, cards("A♣ 9♦")),
            (Seat::B, cards("6♥ 5♥")),
            (Seat::C, cards("A♦ 8♣")),
            (Seat::D, cards("7♣ 2♠")),
        ]),
        board: cards("A♥ J♠ 6♣ K♦ 6♠"),
    }
}

/// The key's staged hand, with the blinds posted and the first decision pending.
pub fn key_hand() -> Evening {
    Evening::staged(key_table(), key_deal()).expect("the key's deal is a legal staged hand")
}

/// The view that the member at `seat` has now.
pub fn view(evening: &Evening, seat: Seat) -> View {
    evening.view(seat).expect("a member sits at this seat")
}

/// Every member's view now, clockwise from seat A.
pub fn views(evening: &Evening) -> Vec<View> {
    SEATS
        .iter()
        .filter_map(|seat| evening.view(*seat))
        .collect()
}

/// The seat whose decision is pending, on which every member's view must agree.
pub fn deciding(evening: &Evening) -> Option<Seat> {
    let decisions: Vec<_> = views(evening).iter().map(|view| view.decision).collect();
    assert!(decisions.iter().all(|decision| *decision == decisions[0]));
    decisions[0].map(|decision| decision.seat)
}

/// `action`, submitted by the member at `seat` for the decision now pending.
pub fn answer(evening: &Evening, seat: Seat, action: Action) -> Submission {
    let decision = view(evening, seat).decision.expect("a decision is pending");
    Submission {
        decision: decision.moment,
        seat,
        action,
    }
}

/// Submits `action` for the member at `seat`, whose decision must be the pending one.
pub fn act(evening: &mut Evening, seat: Seat, action: Action) {
    assert_eq!(deciding(evening), Some(seat), "whose decision is pending");
    evening
        .submit(answer(evening, seat, action))
        .expect("the action is legal");
}

/// Every decision left in the hand is a check.
pub fn check_to_the_showdown(evening: &mut Evening) {
    while let Some(seat) = deciding(evening) {
        act(evening, seat, Action::Check);
    }
}

/// The four numbers in the order the rules list them.
pub fn cost(already_in: u32, to_add: u32, total: u32, left: u32) -> Cost {
    Cost {
        already_in,
        to_add,
        total,
        left,
    }
}

/// An offered call that leaves the member chips.
pub fn call_for(cost: Cost) -> Choice<Call> {
    Choice::Offered(Call {
        cost,
        whole_stack: None,
    })
}

/// An offered bet or raise, from its least to its most.
pub fn from_to(least: Cost, most: Cost) -> Choice<Sizes> {
    Choice::Offered(Sizes { least, most })
}

/// Everything that anyone can read through the interface: every member's view of every
/// moment of every hand so far. A hand's moments end where nobody has a view.
pub fn everything_readable(evening: &Evening) -> Vec<View> {
    let views_at = |hand, position| -> Vec<View> {
        let moment = Moment { hand, position };
        let views = SEATS.iter().map(|seat| evening.view_at(*seat, moment));
        views.flatten().collect()
    };
    let moments_of = |hand| {
        (0..)
            .map(move |position| views_at(hand, position))
            .take_while(|views| !views.is_empty())
    };
    (1..)
        .map(|hand| moments_of(hand).flatten().collect::<Vec<View>>())
        .take_while(|views| !views.is_empty())
        .flatten()
        .collect()
}

/// The view the member at `seat` had right after `event`, which must have happened once.
pub fn view_after(evening: &Evening, seat: Seat, event: &Event) -> View {
    let now = view(evening, seat);
    let entries = now.history.iter().enumerate();
    let positions: Vec<usize> = entries
        .filter(|(_, entry)| *entry == event)
        .map(|(index, _)| index + 1)
        .collect();
    let [position] = positions[..] else {
        panic!("{event:?} happened {} times", positions.len());
    };
    let moment = Moment {
        position,
        ..now.moment
    };
    evening.view_at(seat, moment).expect("a past moment")
}
