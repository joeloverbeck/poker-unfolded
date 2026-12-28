use poker_unfolded::{
    Action, Card, Category, Evening, Moment, Seat, StagedDeal, StagedMember, StagedTable, Status,
    Submission, View,
};

pub const EVERYONE: [Seat; 4] = [Seat::A, Seat::B, Seat::C, Seat::D];

/// The private cards from A on and the board of the key's "Complete diagnostic deal".
pub const DEAL: [&str; 4] = ["A♣ 9♦", "6♥ 5♥", "A♦ 8♣", "7♣ 2♠"];
pub const BOARD: &str = "A♥ J♠ 6♣ K♦ 6♠";

/// The key's line, "Turn order and amounts": three calls and Bram's check, then the flop up to A's
/// decision at 88, and then A's call, a bet of 80 on the turn and Calla's all-in call. Nobody can
/// bet any more.
pub const TO_THE_FLOP: [Action; 4] = [Action::Call, Action::Call, Action::Call, Action::Check];
pub const TO_88: [Action; 4] = [
    Action::Bet { to: 20 },
    Action::Raise { to: 30 },
    Action::Call,
    Action::Fold,
];
pub const TO_THE_RIVER_BY_80: [Action; 3] = [Action::Call, Action::Bet { to: 80 }, Action::Call];

/// Cards written as "A♣ 9♦".
fn cards<const N: usize>(written: &str) -> [Card; N] {
    let card = |written: &str| {
        let card = written.parse::<Card>();
        card.unwrap_or_else(|_| panic!("{written:?} names no card"))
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

/// A hand with fewer members, as the key's short cases have them: each with a seat, a stack and
/// two cards, and the blinds posted. The names are those of the staged table.
pub fn seated(button: Seat, members: &[(Seat, u32, &str)], board: &str) -> Evening {
    let name = |seat| match seat {
        Seat::A => "You",
        Seat::B => "Bram",
        Seat::C => "Calla",
        Seat::D => "Dorn",
    };
    let table = StagedTable {
        members: members
            .iter()
            .map(|&(seat, stack, _)| {
                let name = name(seat).to_owned();
                (seat, StagedMember { name, stack })
            })
            .collect(),
        human: Seat::A,
        button,
        previous_big_blind: None,
    };
    let deal = StagedDeal {
        private_cards: members
            .iter()
            .map(|&(seat, _, own)| (seat, cards(own)))
            .collect(),
        board: cards(board),
    };
    Evening::staged(table, deal).expect("a legal staged hand")
}

/// The opening stacks: A's view before the blinds.
pub fn opening(evening: &Evening) -> std::collections::BTreeMap<Seat, u32> {
    let start = Moment {
        position: 0,
        ..view_of(evening).moment
    };
    let view = evening
        .view_at(Seat::A, start)
        .expect("the start of the hand");
    let members = view.members.iter();
    members
        .map(|(seat, member)| (*seat, member.stack))
        .collect()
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

/// The key's line up to A's decision at 88 with these private cards, and then these actions.
pub fn at_88_then(own: [&str; 4], actions: &[Action]) -> Evening {
    let mut evening = table_of([200, 32, 100, 200], own, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &TO_88);
    play(&mut evening, actions);
    evening
}

/// A hand in which A holds these cards and everyone checks to the end. The rivals hold cards that are
/// neither A's nor the board's.
pub fn checked_down(own: &str, board: &str) -> Evening {
    let deck = "23456789TJQKA".chars().flat_map(|rank| {
        let suits = "♣♦♥♠".chars();
        suits.map(move |suit| format!("{rank}{suit}"))
    });
    let unused = deck.filter(|card| !own.contains(card) && !board.contains(card));
    let unused: Vec<String> = unused.collect();
    let [b, c, d] = [0, 2, 4].map(|place| unused[place..place + 2].join(" "));
    let mut evening = table_of([200; 4], [own, &b, &c, &d], board);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Check; 4 * 3]);
    evening
}

/// A's view now.
pub fn view_of(evening: &Evening) -> View {
    evening.view(Seat::A).expect("A is seated")
}

/// A's view at every public moment of the hand, from before the blinds up to now.
pub fn views(evening: &Evening) -> Vec<View> {
    let now = view_of(evening).moment;
    let moments = (0..=now.position).map(|position| Moment { position, ..now });
    let views = moments.map(|moment| evening.view_at(Seat::A, moment));
    views
        .map(|view| view.expect("a moment of this hand"))
        .collect()
}

/// A's view while the board had this many cards, at the first such moment.
pub fn view_with_a_board_of(evening: &Evening, cards: usize) -> View {
    let mut views = views(evening).into_iter();
    let view = views.find(|view| view.board.len() == cards);
    view.expect("the board came that far")
}

/// A's view just after A folded.
pub fn view_after_your_fold(evening: &Evening) -> View {
    let mut views = views(evening).into_iter();
    let view = views.find(|view| view.members[&Seat::A].status == Status::Folded);
    view.expect("A has folded")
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

/// The category that these words name a hand of: "At least three sixes", "Pair of aces, like yours".
pub fn named_in(words: &str) -> Category {
    let words = words.to_lowercase();
    let names = [
        ("straight flush", Category::StraightFlush),
        ("four ", Category::FourOfAKind),
        ("full house", Category::FullHouse),
        ("flush", Category::Flush),
        ("straight", Category::Straight),
        ("three ", Category::ThreeOfAKind),
        ("two pair", Category::TwoPair),
        ("pair", Category::OnePair),
        ("high", Category::HighCard),
    ];
    let named = names.into_iter().find(|(name, _)| words.contains(name));
    named.unwrap_or_else(|| panic!("{words:?} names no hand")).1
}

/// The same for a line that begins with "but", beside a hand of the owner's with this name. Where it says
/// only that the rival's is higher or beats it, both are of one category. Some name none.
pub fn named_by_a_but(said: &str, beside: &str) -> Option<Category> {
    if said.ends_with("beat it")
        || said.ends_with("have a higher one")
        || said.ends_with("make a higher one")
    {
        return Some(named_in(beside));
    }
    let hand = ["make ", "have ", "give a rival "]
        .iter()
        .find_map(|it| said.rsplit_once(it));
    hand.map(|(_, hand)| named_in(hand))
}
