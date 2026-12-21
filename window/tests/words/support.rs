use poker_unfolded::{
    Action, Card, Evening, Moment, Rank, Seat, StagedDeal, StagedMember, StagedTable, Submission,
    Suit, View,
};

pub const EVERYONE: [Seat; 4] = [Seat::A, Seat::B, Seat::C, Seat::D];

/// Cards written as "A♣ 9♦".
fn cards<const N: usize>(written: &str) -> [Card; N] {
    let card = |written: &str| {
        let mut marks = written.chars();
        let rank = match marks.next().expect("a rank") {
            '2' => Rank::Two,
            '3' => Rank::Three,
            '4' => Rank::Four,
            '5' => Rank::Five,
            '6' => Rank::Six,
            '7' => Rank::Seven,
            '8' => Rank::Eight,
            '9' => Rank::Nine,
            'T' => Rank::Ten,
            'J' => Rank::Jack,
            'Q' => Rank::Queen,
            'K' => Rank::King,
            'A' => Rank::Ace,
            other => panic!("no rank {other:?}"),
        };
        let suit = match marks.next().expect("a suit") {
            '♣' => Suit::Clubs,
            '♦' => Suit::Diamonds,
            '♥' => Suit::Hearts,
            '♠' => Suit::Spades,
            other => panic!("no suit {other:?}"),
        };
        Card { rank, suit }
    };
    let cards: Vec<Card> = written.split_whitespace().map(card).collect();
    cards.try_into().expect("as many cards as asked")
}

/// A hand at A's table with these stacks and cards from A on, the button at Dorn, and the
/// blinds posted.
pub fn table_of(stacks: [u32; 4], private_cards: [&str; 4], board: &str) -> Evening {
    with_the_button_at(Seat::D, stacks, private_cards, board)
}

pub fn with_the_button_at(
    button: Seat,
    stacks: [u32; 4],
    private_cards: [&str; 4],
    board: &str,
) -> Evening {
    let names = ["You", "Bram", "Calla", "Dorn"].map(str::to_owned);
    let members = names.into_iter().zip(stacks);
    let members = members.map(|(name, stack)| StagedMember { name, stack });
    let table = StagedTable {
        members: EVERYONE.into_iter().zip(members).collect(),
        human: Seat::A,
        button,
        previous_big_blind: None,
    };
    let deal = StagedDeal {
        private_cards: EVERYONE.into_iter().zip(private_cards.map(cards)).collect(),
        board: cards(board),
    };
    Evening::staged(table, deal).expect("a legal staged hand")
}

/// Each action is for whoever has the decision.
pub fn play(evening: &mut Evening, actions: &[Action]) {
    for action in actions {
        let decision = view_of(evening).decision.expect("a decision is pending");
        let submission = Submission {
            decision: decision.moment,
            seat: decision.seat,
            action: *action,
        };
        let judged = evening.submit(submission);
        judged.unwrap_or_else(|refusal| panic!("{action:?} of {actions:?}: {refusal:?}"));
    }
}

/// A's view now.
pub fn view_of(evening: &Evening) -> View {
    evening.view(Seat::A).expect("A is seated")
}

/// A's view while the board had this many cards, at the first such moment.
pub fn view_with_a_board_of(evening: &Evening, cards: usize) -> View {
    let now = view_of(evening).moment;
    let moments = (0..=now.position).map(|position| Moment { position, ..now });
    let mut views = moments.filter_map(|moment| evening.view_at(Seat::A, moment));
    let view = views.find(|view| view.board.len() == cards);
    view.expect("the board came that far")
}

/// The words with the marks around numbers taken out.
pub fn plain(words: &str) -> String {
    words.replace('*', "")
}

/// Fails unless `said` has every one of `facts`, whatever stands around them.
pub fn expect(said: &str, facts: &[&str]) {
    for fact in facts {
        assert!(said.contains(fact), "{fact:?} is missing: {said}");
    }
}
