//! The owner's cards: what they make, which of them play, and what the board could still do.

use poker_unfolded::{
    Against, Card, Category, Change, FirstDifference, Footing, Help, MadeHand, NextCard, Part,
    PlaceOnBoard, Reason, Standing,
};

use super::{
    a, all_of, any_of, called, capital, category, holding, kind, listed, plural, ranks, singular,
    suit, unseen, with_article,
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

/// What the owner's cards are and make, for the Help sheet.
pub fn your_hand(help: &Help) -> String {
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

/// Whether the board is complete, so that no card can change the owner's cards any more.
fn on_the_river(help: &Help) -> bool {
    help.board.len() == 5
}

/// The heading over the examples of [`could_change`], which has to be true on the river too,
/// where nothing can change.
pub fn could_change_heading(help: &Help) -> &'static str {
    match on_the_river(help) {
        true => "WHAT COULD BEAT YOUR HAND",
        false => "WHAT COULD CHANGE",
    }
}

/// What the board could still do for the owner's cards, as examples to read one at a time: the
/// first two sentences come first, then the holdings that beat the cards now, one made hand at a
/// time and the strongest first, then the other next cards. After a fold the cards are still the
/// owner's, so the holdings that beat them are there too. On the river only those holdings are
/// left, until the cards are shown, and nothing when none beats the cards. All of it is
/// possibility.
pub fn could_change(help: &Help) -> Option<Vec<String>> {
    let own = help.private_cards.as_ref()?;
    let Some(made) = &help.made_hand else {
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
        return Some(vec![text]);
    };
    if on_the_river(help) {
        let yours = match help.standing {
            Standing::InTheHand { .. } => "you",
            Standing::Folded => "your cards",
        };
        let examples = beaten_by(made, yours);
        return (!examples.is_empty()).then_some(examples);
    }
    let improvements = made.improved_by.as_ref()?;
    let Some(next) = &made.next_cards else {
        // Folded: the cards are still the owner's, and no pot is.
        let mut text = "You have folded, so no card to come can win you a pot.".to_owned();
        if let Some(better) = improvements.first()
            && let Some(card) = better.cards.first()
        {
            text += &format!(
                " {} would still make your cards {}.",
                capital(&unseen(card)),
                with_article(&better.makes)
            );
        }
        let mut examples = vec![text];
        examples.extend(beaten_by(made, "your cards"));
        return Some(examples);
    };
    let mut examples = Vec::new();
    examples.push(match &next.lead[..] {
        [] => "No next card would make your best five stronger, or cost you a lead or a tie."
            .to_owned(),
        lead => {
            let each: Vec<String> = lead.iter().map(|card| next_card(made, card)).collect();
            each.join(" ")
        }
    });
    examples.extend(beaten_by(made, "you"));
    examples.extend(next.others.iter().map(|card| next_card(made, card)));
    Some(examples)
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

/// What one next card would do, in one or two sentences.
fn next_card(made: &MadeHand, next: &NextCard) -> String {
    let card = capital(&unseen(&next.card));
    let moved = |from, to| {
        next.dangers
            .iter()
            .find(|it| it.from == from && it.to == to)
    };
    let lead_lost = moved(Footing::Lead, Footing::Loss);
    let tie_lost = moved(Footing::Tie, Footing::Loss);
    let tied = moved(Footing::Lead, Footing::Tie);
    let lost = lead_lost.or(tie_lost);
    let rival = |against: &Against| {
        let holding = holding(&against.holdings[0]);
        match against.from {
            Footing::Tie => format!("a rival holding {holding}, who ties you now,"),
            _ => format!("a rival holding {holding}"),
        }
    };
    let level = |against: &Against| {
        format!(
            "your lead over {} into a tie: you would both play the same five ranks, {}",
            holding(&against.holdings[0]),
            ranks(&next.best_five.cards)
        )
    };
    let dropped: Vec<String> = next
        .dropped_out
        .iter()
        .map(|c| singular(c.rank).to_owned())
        .collect();
    let drop_out = match &dropped[..] {
        [] => None,
        cards => Some(format!("your {} would drop out", all_of(cards))),
    };
    if !next.improves {
        // The lead lost first, then a tie lost, then a lead turned into a tie.
        let beaten = [lead_lost, tie_lost].into_iter().flatten();
        let mut said: Vec<String> = beaten
            .enumerate()
            .map(|(place, against)| {
                let (rival, with) = (rival(against), beats_with(&against.reason));
                match place {
                    0 => format!(
                        "With {}, {rival} would beat you with {with}.",
                        unseen(&next.card)
                    ),
                    _ => format!("{} would beat you too, with {with}.", capital(&rival)),
                }
            })
            .collect();
        said.extend(tied.map(|tied| match said.is_empty() {
            true => format!("{card} would turn {}.", level(tied)),
            false => format!("It would also turn {}.", level(tied)),
        }));
        return said.join(" ");
    }
    let name = next.best_five.name();
    let mut better = if name == made.best_five.name() {
        format!(
            "{card} would give your {} a higher side card",
            called(&name)
        )
    } else {
        format!("{card} would give you {}", with_article(&name))
    };
    if next.everyone_can_use {
        better += ", and everyone could use it";
    }
    let first = match lost {
        Some(lost) => {
            let (rival, with) = (rival(lost), beats_with(&lost.reason));
            format!("{better}, but {rival} would beat you with {with}.")
        }
        None => format!("{better}."),
    };
    let second = match (tied, drop_out) {
        (Some(tied), Some(drop)) => Some(format!("{}, turning {}.", capital(&drop), level(tied))),
        (Some(tied), None) => Some(format!("It would also turn {}.", level(tied))),
        (None, _) => None,
    };
    match second {
        Some(second) => format!("{first} {second}"),
        None => first,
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
