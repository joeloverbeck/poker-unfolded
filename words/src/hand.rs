//! The owner's cards: what they make, which of them play, and what the board could still do.

use poker_unfolded::{
    Against, BestFive, Card, Category, Change, FirstDifference, Footing, Help, Holding, MadeHand,
    NextCard, NextCards, Only, Part, PlaceOnBoard, PrivateCards, Reason, Standing, Unseen,
};

use super::{
    a, all_of, any_of, called, capital, category, holding, kind, listed, one_of_suit, plural,
    ranks, singular, suit, unseen, with_article,
};

/// The name of the made hand, or of the two private cards before there is one.
pub fn hand_name(help: &Help) -> String {
    match (&help.made_hand, &help.private_cards) {
        (Some(made), _) => capital(&called(&made.best_five.name())),
        (None, Some(own)) => {
            let [one, other] = own.cards.map(|card| singular(card.rank));
            if own.pair {
                format!("Pair of {}", plural(own.cards[0].rank))
            } else {
                format!("{} and {other}", capital(one))
            }
        }
        (None, None) => "No cards yet".to_owned(),
    }
}

/// One line under the name: what the latest card did to the best five, once there was one
/// before it.
pub fn hand_line(help: &Help) -> String {
    if let Some(made) = &help.made_hand {
        if made.board_alone {
            return "the board alone, so everyone has it".to_owned();
        }
        if let Some(change) = &made.change {
            return came_and_went(change).unwrap_or_else(|| {
                format!("the {} changed nothing", singular(change.latest.rank))
            });
        }
        let Some(matching) = made.matching_ranks.first() else {
            return match made.best_five.category {
                Category::HighCard => "no two cards match".to_owned(),
                straight_or_flush => category(straight_or_flush).1.to_owned(),
            };
        };
        return match (made.best_five.category, matching.place) {
            (Category::OnePair, PlaceOnBoard::Highest) => "the highest pair on this board",
            (_, PlaceOnBoard::Highest) => "no rank on the board is higher",
            (_, PlaceOnBoard::Above) => "above every rank on the board",
            (_, PlaceOnBoard::Lower) => "the board has a higher rank",
        }
        .to_owned();
    }
    let Some(own) = &help.private_cards else {
        return "both blinds are posted first".to_owned();
    };
    let suits = if own.one_suit {
        format!("both {}", suit(own.cards[0].suit))
    } else {
        "two suits".to_owned()
    };
    let pair = if own.pair {
        "already a pair"
    } else {
        "not a pair"
    };
    format!("{suits}, {pair}")
}

/// What the owner's cards are and make, for the Help sheet. After a fold that is said first.
pub fn your_hand(help: &Help) -> String {
    let cards = your_cards(help);
    match help.standing {
        Standing::Folded => format!("You folded, so you can\u{2019}t win the pot. {cards}"),
        Standing::InTheHand { .. } => cards,
    }
}

fn your_cards(help: &Help) -> String {
    let Some(own) = &help.private_cards else {
        return "Your two cards come once both blinds are posted.".to_owned();
    };
    let Some(made) = &help.made_hand else {
        let [one, _] = own.cards;
        let pair = if own.pair {
            format!("They are a pair of {}", plural(one.rank))
        } else {
            "They are not a pair".to_owned()
        };
        let suits = if own.one_suit {
            format!("both are {}", suit(one.suit))
        } else {
            "their suits differ".to_owned()
        };
        return format!(
            "You hold {}. {pair}, and {suits}. A hand is five cards, so you have no made \
             hand before the flop.",
            listed(&own.cards)
        );
    };
    let five = &made.best_five;
    let kickers = five.kickers().iter().map(|card| singular(card.rank));
    let kickers: Vec<String> = kickers.map(str::to_owned).collect();
    let mut text = format!("Your best five make {}.", with_article(&five.name()));
    match &kickers[..] {
        [] => {}
        [only] => text += &format!(" The {only} is the fifth card."),
        others => text += &format!(" Your other cards are {}.", all_of(others)),
    }
    text += &format!(" {}", yours_play(made));
    if !made.equally_good.is_empty() {
        text += " Another choice of five is exactly as good, because suits never break a tie.";
    }
    if let Some(change) = &made.change {
        text += &format!(" {}", changed(change, five.category));
    }
    text
}

/// The part that each private card has in the best five.
fn yours_play(made: &MadeHand) -> String {
    if made.board_alone {
        return "Neither of your own cards is needed. The board alone makes this, so everyone \
                has it."
            .to_owned();
    }
    let [one, other] = made.private_cards;
    match (one.part, other.part) {
        (Part::Plays, Part::Plays) => return "Both of your own cards play.".to_owned(),
        (Part::SitsOut, Part::SitsOut) => {
            return "Neither of your own cards plays.".to_owned();
        }
        _ => {}
    }
    let part = |card: Card, part| {
        let rank = singular(card.rank);
        match part {
            Part::Plays => format!("the {rank} plays"),
            Part::Interchangeable => format!("another {rank} could play in place of yours"),
            Part::SitsOut => format!("the {rank} sits out"),
        }
    };
    let (one, other) = (part(one.card, one.part), part(other.card, other.part));
    format!("Of your own cards, {one} and {other}.")
}

/// What the latest card did to the best five, now of this category, and whether everyone can
/// use it.
fn changed(change: &Change, now: Category) -> String {
    let latest = listed(&[change.latest]);
    let Some(moved) = came_and_went(change) else {
        return format!("The {latest} changed nothing.");
    };
    let everyone = match change.everyone_can_use {
        true => format!(" Everyone can use {}.", shared(change)),
        false => String::new(),
    };
    let moved = match change.category_before {
        Some(before) => format!(
            "The {latest} turned your {} into {}: {moved}.",
            category(before).0.to_lowercase(),
            kind(now)
        ),
        None => format!("The {latest} changed your best five: {moved}."),
    };
    moved + &everyone
}

/// The board's cards that everyone can use since the latest card: "the king", or "those sixes"
/// when it matched one of its rank that came in with it.
fn shared(change: &Change) -> String {
    let rank = change.latest.rank;
    let alike = change.came_in.iter().filter(|card| card.rank == rank);
    match alike.count() {
        0 | 1 => format!("the {}", singular(rank)),
        _ => format!("those {}", plural(rank)),
    }
}

/// "the king came in, the six dropped out", or nothing when the best five is no stronger. A
/// card that then came in only plays in place of one of its rank.
fn came_and_went(change: &Change) -> Option<String> {
    let ranks = |cards: &[Card]| {
        let mut ranks: Vec<_> = cards.iter().map(|card| card.rank).collect();
        ranks.sort_unstable_by(|one, other| other.cmp(one));
        let named = ranks.chunk_by(|one, other| one == other);
        let named = named.map(|alike| match alike {
            [only] => format!("the {}", singular(*only)),
            several => format!("the {}", plural(several[0])),
        });
        all_of(&named.collect::<Vec<_>>())
    };
    if !change.stronger {
        return None;
    }
    let came = format!("{} came in", ranks(&change.came_in));
    Some(match change.dropped_out[..] {
        [] => came,
        _ => format!("{came}, {} dropped out", ranks(&change.dropped_out)),
    })
}

/// What stands on one side of the order of hands in Help. What could beat the owner and what a card
/// could do are possibilities, and never say what anybody holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Side {
    /// There is nothing to say.
    Empty,
    /// What the board could make of the two private cards, before the flop.
    BoardCouldGive(String),
    /// The holdings that beat the owner's cards now, one made hand to a sentence, the strongest
    /// first.
    BeatsYou(Vec<String>),
    /// What the next card could do, as examples in the order in which the game gives them.
    NextCard(Vec<String>),
    /// The best fives shown beside the owner's, and [`compared`](super::compared).
    HandsShown,
    /// What went back, and where each pot went and why.
    Pots,
}

impl Side {
    pub fn heading(&self) -> Option<&'static str> {
        match self {
            Side::Empty => None,
            Side::BoardCouldGive(_) => Some("WHAT THE BOARD COULD GIVE YOU"),
            Side::BeatsYou(_) => Some("WHAT COULD BEAT YOU NOW"),
            Side::NextCard(_) => Some("WHAT THE NEXT CARD COULD DO"),
            Side::HandsShown => Some("THE HANDS SHOWN"),
            Side::Pots => Some("THE POTS"),
        }
    }
}

/// What stands on the left and on the right side of Help. Once cards are shown or the hand is
/// over, facts take the place of possibilities. After a fold the cards are still the owner's, so
/// what beats them is there too, but no card to come can win them a pot.
pub fn sides(help: &Help) -> [Side; 2] {
    // Chips can go back while a hand goes on, and are told at the table then. The big blind can go
    // back whole, and that ends the hand with nothing to award.
    let went_back = !help.returns.is_empty();
    let settled = !help.awarded.is_empty() || (went_back && help.pot.total() == 0);
    if !help.shown.is_empty() {
        let pots = match settled || went_back {
            true => Side::Pots,
            false => Side::Empty,
        };
        return [Side::HandsShown, pots];
    }
    if settled {
        return [Side::Pots, Side::Empty];
    }
    match (&help.private_cards, &help.made_hand) {
        (None, _) => [Side::Empty, Side::Empty],
        (Some(own), None) => [Side::Empty, Side::BoardCouldGive(from_the_board(own))],
        (Some(_), Some(made)) => {
            let yours = match help.standing {
                Standing::InTheHand { .. } => "you",
                Standing::Folded => "your cards",
            };
            let beats_you = beaten_by(made, yours);
            let beats_you = match beats_you.is_empty() {
                true => Side::Empty,
                false => Side::BeatsYou(beats_you),
            };
            let next = made.next_cards.as_ref();
            let next = next.map_or(Side::Empty, |next| Side::NextCard(next_cards(made, next)));
            [beats_you, next]
        }
    }
}

/// What the board could make of two private cards.
fn from_the_board(own: &PrivateCards) -> String {
    let [one, other] = own.cards;
    let mut text = if own.pair {
        let again = singular(one.rank);
        format!("Another {again} on the board would give you three of a kind.")
    } else {
        let (one, other) = (a(singular(one.rank)), a(singular(other.rank)));
        format!(
            "{} or {other} on the board would give you a pair.",
            capital(&one)
        )
    };
    if own.one_suit {
        let more = suit(own.cards[0].suit);
        text += &format!(" Three more {more} would give you a flush.");
    }
    text
}

/// What the next card could do, one example to a sentence. The card that comes first has one for
/// each kind of rival it is a danger against, and then come the others.
fn next_cards(made: &MadeHand, next: &NextCards) -> Vec<String> {
    let lead = next.lead.iter().map(|card| next_card(made, card));
    let (first, more): (Vec<String>, Vec<Vec<String>>) =
        lead.map(|mut said| (said.remove(0), said)).unzip();
    let mut examples = vec![match &first[..] {
        [] => "No next card would make your best five stronger, or cost you a lead or a tie."
            .to_owned(),
        _ => first.join(" "),
    }];
    examples.extend(more.into_iter().flatten());
    examples.extend(next.others.iter().flat_map(|card| next_card(made, card)));
    examples
}

/// Every holding that beats the owner's cards now, one sentence for each made hand they make, and
/// for each card of the owner's that is beaten where it is the owner's made hand too.
/// `yours` is who they would beat.
fn beaten_by(made: &MadeHand, yours: &str) -> Vec<String> {
    let hands = made.beaten_by.iter().flatten();
    let said = hands.map(|hand| {
        let makes = beats_with(&hand.reason);
        let holdings: Vec<String> = hand.holdings.iter().map(holding).collect();
        format!(
            "{}: a rival holding {} would beat {yours} now.",
            capital(&makes),
            any_of(&holdings)
        )
    });
    said.collect()
}

/// What holdings beat the owner with: "three sevens", or "at least three sixes" where some of them
/// make more. Where it is the owner's own made hand, the cards that decide are named too: "the same
/// pair of aces, and their king is higher than your jack".
fn beats_with(reason: &Reason) -> String {
    let (makes, some_make_more) = (&reason.makes, reason.some_make_more);
    let Some(FirstDifference { own, theirs }) = &reason.first_difference else {
        let made = with_article(makes);
        return match some_make_more {
            true => format!("at least {made}"),
            false => made,
        };
    };
    let theirs: Vec<String> = theirs.iter().map(|it| singular(*it).to_owned()).collect();
    let (theirs, yours) = (any_of(&theirs), singular(*own));
    // Two hands of the same high card are no "same ace high".
    let (same, too) = match makes.category {
        Category::HighCard => (called(makes), " too"),
        _ => (format!("the same {}", called(makes)), ""),
    };
    match some_make_more {
        true => format!(
            "at least {same}, and {} that is higher than your {yours}",
            a(&theirs)
        ),
        false => format!("{same}{too}, and their {theirs} is higher than your {yours}"),
    }
}

/// A flush above another whose highest card is left open.
const HIGHER: &str = "a higher flush";

/// What one next card would do, in examples that each name one kind of rival at most. The first says
/// what the card would give the owner too.
fn next_card(made: &MadeHand, next: &NextCard) -> Vec<String> {
    let mut dangers = next.dangers.iter();
    let mut said = Vec::new();
    if next.improves {
        let better = gives(made, next);
        let higher = match raises_a_flush(made, next) {
            true => "an even higher flush",
            false => HIGHER,
        };
        said.push(match dangers.next() {
            Some(against) => {
                let rival = rival(made, against);
                let does = match against.to {
                    Footing::Tie => format!("tie you: {}", level(next)),
                    _ => format!("beat you with {}", with(next, against, higher)),
                };
                format!("{better}, but {rival} would {does}.")
            }
            None => format!("{better}."),
        });
    }
    said.extend(dangers.map(|against| {
        let any = match holds_one_of(against, next.card) {
            true => "any other",
            false => "any",
        };
        let (rival, card) = (rival(made, against), one_of(next, any));
        if against.to == Footing::Tie {
            let rival = capital(&rival);
            return format!("{rival} would tie you with {card}: {}.", level(next));
        }
        let with = with(next, against, HIGHER);
        format!("With {card}, {rival} would beat you with {with}.")
    }));
    said
}

/// "A six would give you two pair, aces and sixes, and everyone could use it".
fn gives(made: &MadeHand, next: &NextCard) -> String {
    let card = capital(&one_of(next, "any"));
    let name = next.best_five.name();
    let mut better = match next.card {
        // The cards of a suit make several flushes.
        Unseen::Suit(_) if name.category == Category::Flush => {
            let flush = match raises_a_flush(made, next) {
                true => HIGHER.to_owned(),
                false => kind(name.category),
            };
            format!("{card} would give you {flush}")
        }
        _ if name == made.best_five.name() => {
            format!(
                "{card} would give your {} a higher side card",
                called(&name)
            )
        }
        _ => format!("{card} would give you {}", with_article(&name)),
    };
    if next.everyone_can_use {
        better += ", and everyone could use it";
    }
    better
}

/// Whether the cards of a suit would each give the owner a higher flush than they have.
fn raises_a_flush(made: &MadeHand, next: &NextCard) -> bool {
    let is_flush = |five: &BestFive| five.category == Category::Flush;
    matches!(next.card, Unseen::Suit(_)) && is_flush(&made.best_five) && is_flush(&next.best_five)
}

/// The next cards that an example is about: "a four", "any club except the ace". A suit's begin
/// with `any`.
fn one_of(next: &NextCard, any: &str) -> String {
    let but = next.but.iter();
    match next.card {
        Unseen::Suit(of) if next.but.is_empty() => format!("{any} {}", one_of_suit(of)),
        Unseen::Suit(of) => {
            let but = but.map(|card| format!("the {}", singular(card.rank)));
            let but = all_of(&but.collect::<Vec<_>>());
            format!("{any} {} except {but}", one_of_suit(of))
        }
        _ if next.but.is_empty() => unseen(&next.card),
        _ => {
            let but = but.map(|card| a(one_of_suit(card.suit)));
            let but = any_of(&but.collect::<Vec<_>>());
            format!("{} that is not {but}", unseen(&next.card))
        }
    }
}

/// Whether the rival is said to hold a card of this suit, which then cannot come next.
fn holds_one_of(against: &Against, next: Unseen) -> bool {
    let Unseen::Suit(suit) = next else {
        return false;
    };
    let is_one = |it: Unseen| matches!(it, Unseen::Card(card) if card.suit == suit);
    match against.holding {
        Holding::One(one) => is_one(one),
        Holding::Two(one, other) => is_one(one) || is_one(other),
    }
}

/// "a rival holding a queen and a two, whom you beat now,". Of a rival who would beat the owner it
/// says nothing about now, unless they tie.
fn rival(made: &MadeHand, against: &Against) -> String {
    let held = holding(&against.holding);
    let held = match (&against.holding, against.only) {
        (_, None) => held,
        (Holding::Two(one @ Unseen::Card(_), other), Some(Only::OfDifferentSuits)) => {
            format!("{} and {} of another suit", unseen(one), unseen(other))
        }
        (_, Some(Only::OfDifferentSuits)) => format!("{held} of different suits"),
        (_, Some(Only::NotOf(of))) => format!("{held} that are not {}", suit(of)),
        (of, Some(Only::HigherThan(card))) => {
            let mut yours = made.private_cards.iter();
            let whose = match yours.any(|own| own.card == card) {
                true => "your",
                false => "the",
            };
            let one = one_of_suit(card.suit);
            let higher = format!("a higher {one} than {whose} {}", singular(card.rank));
            match of {
                Holding::One(_) => higher,
                Holding::Two(..) => format!("{higher} and any other {one}"),
            }
        }
    };
    match (against.from, against.to) {
        (Footing::Tie, _) => format!("a rival holding {held}, who ties you now,"),
        (_, Footing::Tie) => format!("a rival holding {held}, whom you beat now,"),
        _ => format!("a rival holding {held}"),
    }
}

/// What a rival would beat the owner with once the next card is dealt. A flush whose highest card is
/// left open is higher than the owner's, if they have one.
fn with(next: &NextCard, against: &Against, higher: &str) -> String {
    let Reason { makes, .. } = &against.reason;
    if !makes.ranks.is_empty() {
        return beats_with(&against.reason);
    }
    let made = match (makes.category, next.best_five.category) {
        (Category::Flush, Category::Flush) => higher.to_owned(),
        _ => kind(makes.category),
    };
    match against.reason.some_make_more {
        true => format!("at least {made}"),
        false => made,
    }
}

/// Why a lead would become a tie: "your nine would drop out, and you would both play A A 6 6 K".
fn level(next: &NextCard) -> String {
    let both = format!("you would both play {}", ranks(&next.best_five.cards));
    match next.dropped_out[..] {
        [] => both,
        [one, other] if one.rank == other.rank => {
            format!("your {} would drop out, and {both}", plural(one.rank))
        }
        _ => {
            let dropped = next.dropped_out.iter();
            let dropped = dropped.map(|card| singular(card.rank).to_owned());
            let dropped = all_of(&dropped.collect::<Vec<_>>());
            format!("your {dropped} would drop out, and {both}")
        }
    }
}

/// Where a card of the best five comes from.
pub fn source(help: &Help, card: Card) -> &'static str {
    let own = help.private_cards.as_ref();
    if own.is_some_and(|own| own.cards.contains(&card)) {
        "yours"
    } else {
        "board"
    }
}
