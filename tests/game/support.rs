//! Helpers that every test of the game shares. They use only the public interface.

use std::collections::{BTreeMap, BTreeSet};

use poker_unfolded::{
    Account, Action, BestFive, Call, Card, Category, Choice, Cost, Evening, Event, Help, Moment,
    Rank, Seat, Sizes, StagedDeal, StagedMember, StagedTable, Submission, Suit, View,
};

pub const SEATS: [Seat; 4] = [Seat::A, Seat::B, Seat::C, Seat::D];

const SUITS: [char; 4] = ['♣', '♦', '♥', '♠'];

/// One value for each seat, clockwise from seat A.
pub fn by_seat<T>([a, b, c, d]: [T; 4]) -> [(Seat, T); 4] {
    [(Seat::A, a), (Seat::B, b), (Seat::C, c), (Seat::D, d)]
}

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

/// The 52 cards, from the twos up to the aces.
pub fn deck() -> impl Iterator<Item = Card> {
    cards_of("23456789TJQKA")
}

/// The clubs, diamonds, hearts and spades of each of these ranks, rank by rank.
pub fn cards_of(ranks: &str) -> impl Iterator<Item = Card> {
    let four_of = |rank| SUITS.map(|suit| card(&format!("{rank}{suit}")));
    ranks.chars().flat_map(four_of)
}

/// Five cards of this category, in the order they are compared.
pub fn best_five(category: Category, five: &str) -> BestFive {
    BestFive {
        category,
        cards: cards(five),
    }
}

/// A member's name. The key names seats only, so each member here is named after their seat.
fn name(seat: Seat) -> String {
    format!("Member {seat:?}")
}

/// The four members, clockwise from seat A.
pub fn names() -> [String; 4] {
    SEATS.map(name)
}

/// The members at these seats with these opening stacks, in the first hand of an evening. The
/// first of them is the human.
pub fn table_of(members: &[(Seat, u32)], button: Seat) -> StagedTable {
    let member = |&(seat, stack): &(Seat, u32)| {
        let name = name(seat);
        (seat, StagedMember { name, stack })
    };
    StagedTable {
        members: members.iter().map(member).collect(),
        human: members[0].0,
        button,
        previous_big_blind: None,
    }
}

/// Two private cards for the member at each of these seats, and the five cards of the board.
pub fn deal_of(private_cards: &[(Seat, &str)], board: &str) -> StagedDeal {
    let two = |(seat, own): &(Seat, &str)| (*seat, cards(own));
    StagedDeal {
        private_cards: private_cards.iter().map(two).collect(),
        board: cards(board),
    }
}

/// A staged first hand. Each member has a seat, an opening stack and two private cards.
pub fn staged(button: Seat, members: &[(Seat, u32, &str)], board: &str) -> Evening {
    let stacks: Vec<(Seat, u32)> = members.iter().map(|m| (m.0, m.1)).collect();
    let private_cards: Vec<(Seat, &str)> = members.iter().map(|m| (m.0, m.2)).collect();
    let table = table_of(&stacks, button);
    Evening::staged(table, deal_of(&private_cards, board)).expect("a legal staged hand")
}

/// The key, "Complete diagnostic deal": who sits where, the opening stacks and the button. The
/// human is A: "Only A has the owner's private help."
pub fn key_table() -> StagedTable {
    table_of(&by_seat([200, 32, 100, 200]), Seat::D)
}

/// The key, "Complete diagnostic deal": the thirteen cards.
pub fn key_deal() -> StagedDeal {
    let private_cards = by_seat(["A♣ 9♦", "6♥ 5♥", "A♦ 8♣", "7♣ 2♠"]);
    deal_of(&private_cards, "A♥ J♠ 6♣ K♦ 6♠")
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

/// The member at `seat` calls what they owe, or checks when they owe nothing.
pub fn check_or_call(evening: &mut Evening, seat: Seat) {
    let view = view(evening, seat);
    let owes = view.members[&seat].commitment < view.target;
    let action = if owes { Action::Call } else { Action::Check };
    act(evening, seat, action);
}

/// Everyone checks or calls to the showdown.
pub fn call_down(evening: &mut Evening) {
    while let Some(seat) = deciding(evening) {
        check_or_call(evening, seat);
    }
}

/// The hand is over with these closing stacks. They total the opening stacks, and so did all
/// the chips at every moment on the way.
pub fn assert_closes(evening: &Evening, opening_stacks: &[u32], closing_stacks: &[(Seat, u32)]) {
    let opening_total: u32 = opening_stacks.iter().sum();
    let closing_total: u32 = closing_stacks.iter().map(|(_, stack)| stack).sum();
    assert_eq!(closing_total, opening_total);

    let settlement = view(evening, Seat::A).settlement.expect("the hand is over");
    let expected: BTreeMap<Seat, u32> = closing_stacks.iter().copied().collect();
    assert_eq!(settlement.closing_stacks, expected);
    for view in everything_readable(evening) {
        let stacks: u32 = view.members.values().map(|member| member.stack).sum();
        assert_eq!(stacks + view.pot.total(), opening_total);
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

/// Every view that the member at `seat` has had.
pub fn views_of(evening: &Evening, seat: Seat) -> Vec<View> {
    let mut views = everything_readable(evening);
    views.retain(|view| view.seat == seat);
    views
}

/// The account of whoever sat down at each seat.
pub fn accounts(evening: &Evening) -> [Option<Account>; 4] {
    SEATS.map(|seat| evening.account(seat))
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

/// Help without the lists that name unseen cards on purpose. `help_possibilities` covers those.
pub fn help_without_possibilities(view: &View) -> Help {
    let mut help = Help::of(view);
    if let Some(made) = &mut help.made_hand {
        made.improved_by = None;
        made.beaten_by = None;
        made.next_cards = None;
    }
    help
}

/// Every run of digits in `text`, such as "200".
pub fn digits_in(text: &str) -> impl Iterator<Item = &str> {
    let digits = text.split(|c: char| !c.is_ascii_digit());
    digits.filter(|digits| !digits.is_empty())
}

/// The numbers in `text`, apart from the ranks of cards such as "9♦" and "10♣".
pub fn numbers_in(text: &str) -> BTreeSet<u32> {
    let mut parts: Vec<&str> = text.split(SUITS).collect();
    let last = parts.pop().into_iter();
    let before_suits = parts.into_iter();
    let before_suits = before_suits.map(|part| part.trim_end_matches(|c: char| c.is_ascii_digit()));
    let digits = before_suits.chain(last).flat_map(digits_in);
    let numbers = digits.map(|digits| digits.parse().expect("a number of chips fits"));
    numbers.collect()
}
