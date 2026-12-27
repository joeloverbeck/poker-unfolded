//! What help says of a member's cards, against every holding and every next card there is.
//!
//! The strengths are this reading's own. That an entry names the least that a holding or a card
//! makes, and may name one again below what it makes, comes from the game's documentation of
//! `RivalHand` and `Improvement`, because the rules do not say. A danger is the glossary's: a
//! next card that turns a lead into a tie or a loss, or a tie into a loss, against the same
//! holding. That an example of a next card may name one card for others of its rank comes from
//! the game's documentation of `NextCard`. Which ranks a made hand is called by comes from
//! `HandName`. That a card decides only between two made hands of one name, and when some holdings
//! make more than is said of them, comes from `Reason`.

use std::collections::BTreeMap;

use poker_unfolded::{
    Action, Card, Choice, Evening, Footing, Help, Holding, MadeHand, NextCard, Part, Reason, Seat,
    StagedMember, StagedTable, Submission, Unseen,
};

use crate::chance::{Chance, every_card};
use crate::rules::{Strength, category, rank, strength};

fn covers(unseen: Unseen, card: Card) -> bool {
    match unseen {
        Unseen::Rank(rank) => card.rank == rank,
        Unseen::Suit(suit) => card.suit == suit,
        Unseen::Card(named) => card == named,
    }
}

fn names(holding: Holding, [one, other]: [Card; 2]) -> bool {
    match holding {
        Holding::One(card) => covers(card, one) || covers(card, other),
        Holding::Two(first, second) => {
            (covers(first, one) && covers(second, other))
                || (covers(first, other) && covers(second, one))
        }
    }
}

#[test]
#[ignore = "tries every holding on thousands of boards, in seconds in a release build"]
fn help_and_a_second_reading_of_the_rules_agree_on_random_boards() {
    let mut boards = BTreeMap::new();
    for number in 0..1_500 {
        let mut chance = Chance::new(number);
        let deal = chance.deal(&[Seat::A, Seat::B]);
        let own = deal.private_cards[&Seat::A];
        let member = || StagedMember {
            name: "Somebody".to_owned(),
            stack: 20,
        };
        let table = StagedTable {
            members: BTreeMap::from([(Seat::A, member()), (Seat::B, member())]),
            human: Seat::A,
            button: Seat::A,
            previous_big_blind: None,
        };
        let mut evening = Evening::staged(table, deal).expect("a table and a deal of the rules");
        // Both check or call to the end.
        while let Some(decision) = evening.view(Seat::A).and_then(|view| view.decision) {
            let view = evening.view(decision.seat).expect("a member has a view");
            if decision.seat == Seat::A && !view.board.is_empty() {
                let made = Help::of(&view).made_hand.expect("there is a board");
                compare(&made, own, &view.board);
                // Every holding against every next card takes a while, so a tenth of the boards.
                if number % 10 == 0 {
                    compare_next_cards(&made, own, &view.board);
                }
                *boards.entry(made.best_five.category).or_insert(0) += 1;
            }
            let choices = view.choices.expect("the deciding member has choices");
            let action = match choices.check {
                Choice::Offered(_) => Action::Check,
                Choice::Closed(_) => Action::Call,
            };
            let submission = Submission {
                decision: decision.moment,
                seat: decision.seat,
                action,
            };
            evening.submit(submission).expect("a check or a call");
        }
    }
    println!("{boards:#?}");
}

fn compare(made: &MadeHand, own: [Card; 2], board: &[Card]) {
    let mine = strength(&[&own, board].concat());
    assert_eq!(category(made.best_five.category), mine.0);
    let mut unseen = every_card();
    unseen.retain(|card| !own.contains(card) && !board.contains(card));

    let beaten_by = made.beaten_by.as_ref().expect("somebody could still win");
    let holdings = every_holding(&unseen, board);
    for (holding, theirs) in &holdings {
        let listed = beaten_by.iter();
        let listed = listed.filter(|r| r.holdings.iter().any(|h| names(*h, *holding)));
        let made: Vec<u32> = listed.map(|r| category(r.reason.makes.category)).collect();
        // The strongest comes first, and a holding can be named again below what it makes.
        let expected = (*theirs > mine).then_some(theirs.0);
        assert_eq!(made.first().copied(), expected, "{holding:?} on {board:?}");
        assert!(made.iter().all(|category| *category <= theirs.0));
    }
    for hand in beaten_by {
        compare_reason(&hand.reason, &named(&hand.holdings, &holdings), &mine);
    }

    assert_eq!(made.improved_by.is_none(), board.len() == 5);
    for next in unseen.iter().filter(|_| board.len() < 5) {
        let better = strength(&[&own, board, &[*next]].concat());
        let listed = made.improved_by.iter().flatten();
        let mut listed = listed.filter(|i| i.cards.iter().any(|card| covers(*card, *next)));
        let named = listed.next().map(|i| category(i.makes.category));
        assert_eq!(named, (better > mine).then_some(better.0));
    }

    // A private card plays when the best five are weaker without it.
    for private in &made.private_cards {
        let mut others = [&own, board].concat();
        others.retain(|card| *card != private.card);
        let needed = others.len() < 5 || strength(&others) != mine;
        assert_eq!(matches!(private.part, Part::Plays), needed);
    }
    let board_alone = board.len() == 5 && strength(board) == mine;
    assert_eq!(made.board_alone, board_alone);
}

/// Every two of the unseen cards, and how strong they are with the board.
fn every_holding(unseen: &[Card], board: &[Card]) -> Vec<([Card; 2], Strength)> {
    let mut holdings = Vec::new();
    for (place, one) in unseen.iter().enumerate() {
        for other in &unseen[place + 1..] {
            let holding = [*one, *other];
            holdings.push((holding, strength(&[&holding, board].concat())));
        }
    }
    holdings
}

/// What those of `every` make that help names.
fn named(by: &[Holding], every: &[([Card; 2], Strength)]) -> Vec<Strength> {
    let is_named = |holding| by.iter().any(|it| names(*it, holding));
    let named = every.iter().filter(|(holding, _)| is_named(*holding));
    named.map(|(_, strength)| strength.clone()).collect()
}

/// What a made hand is called: its category, and the ranks that match or else the highest.
fn called((category, ranks): &Strength) -> (u32, Vec<u32>) {
    // Two pair and a full house have two ranks that match, and every other name has one.
    let named = if matches!(category, 2 | 6) { 2 } else { 1 };
    (*category, ranks[..named].to_vec())
}

/// What help says that some holdings win with, against what each of them makes, `theirs`, beside
/// `mine`: the least of them, whether any makes more, and the cards that decide.
fn compare_reason(said: &Reason, theirs: &[Strength], mine: &Strength) {
    let makes = &said.makes;
    // Two made hands of one name have equally many ranks that decide.
    let place = |other: &Strength| {
        let mut places = 0..mine.1.len();
        let same_name = called(other) == called(mine);
        same_name.then(|| places.find(|place| mine.1[*place] != other.1[*place]))?
    };
    let least = theirs.iter().min().expect("a name stands for some holding");
    let ranks: Vec<u32> = makes.ranks.iter().map(|it| rank(*it)).collect();
    assert_eq!((category(makes.category), ranks), called(least));

    let as_little = |it: &&Strength| called(it) == called(least) && place(it) == place(least);
    let more = !theirs.iter().all(|it| as_little(&it));
    assert_eq!(said.some_make_more, more, "{makes:?} beside {mine:?}");

    let decides = place(least).map(|place| {
        let there = theirs.iter().filter(as_little).map(|it| it.1[place]);
        let mut there: Vec<u32> = there.collect();
        there.sort_by(|one, other| other.cmp(one));
        there.dedup();
        (mine.1[place], there)
    });
    let said = said.first_difference.as_ref().map(|it| {
        let theirs = it.theirs.iter().map(|it| rank(*it)).collect();
        (rank(it.own), theirs)
    });
    assert_eq!(said, decides, "{makes:?} beside {mine:?}");
}

fn footing(own: &Strength, theirs: &Strength) -> Footing {
    match own.cmp(theirs) {
        std::cmp::Ordering::Greater => Footing::Lead,
        std::cmp::Ordering::Equal => Footing::Tie,
        std::cmp::Ordering::Less => Footing::Loss,
    }
}

/// Every next card against every holding: what help says of each card it names is so, and
/// every danger of such a card is named, with how it moves the holding.
fn compare_next_cards(made: &MadeHand, own: [Card; 2], board: &[Card]) {
    let Some(next) = &made.next_cards else {
        assert_eq!(board.len(), 5, "only the river has no next card here");
        return;
    };
    let examples: Vec<&NextCard> = next.lead.iter().chain(&next.others).collect();
    let mine = strength(&[&own, board].concat());
    let mut unseen = every_card();
    unseen.retain(|card| !own.contains(card) && !board.contains(card));
    for card in &unseen {
        let with: Vec<Card> = [board, &[*card]].concat();
        let after = strength(&[&own[..], &with].concat());
        let mut dangers = Vec::new();
        let others: Vec<&Card> = unseen.iter().filter(|other| *other != card).collect();
        for (place, one) in others.iter().enumerate() {
            for other in &others[place + 1..] {
                let pair = [**one, **other];
                let from = footing(&mine, &strength(&[&pair, board].concat()));
                let to = footing(&after, &strength(&[&pair[..], &with].concat()));
                if to > from {
                    dangers.push((pair, from, to));
                }
            }
        }
        let improves = after > mine;
        let mut covering = examples.iter().filter(|it| covers(it.card, *card));
        let Some(example) = covering.next() else {
            // A card left out is either one of no effect, or one of a rank whose cards do
            // different things, which an example names by one of them.
            if improves || !dangers.is_empty() {
                let of_rank = |it: &&&NextCard| match it.card {
                    Unseen::Card(named) => named.rank == card.rank,
                    _ => false,
                };
                assert!(
                    examples.iter().any(|it| of_rank(&it)),
                    "{card:?} on {board:?}"
                );
            }
            continue;
        };
        assert!(covering.next().is_none(), "one example for {card:?}");
        assert_eq!(example.improves, improves, "{card:?} on {board:?}");
        for (pair, from, to) in &dangers {
            let groups = example.dangers.iter();
            let mut naming = groups.filter(|it| it.holdings.iter().any(|h| names(*h, *pair)));
            let named = naming
                .next()
                .unwrap_or_else(|| panic!("{pair:?} {card:?} {board:?}"));
            assert_eq!(
                (named.from, named.to),
                (*from, *to),
                "{pair:?} {card:?} {board:?}"
            );
        }
        // A holding named is a danger of the card in the way said, whatever its two cards.
        let listed = example.dangers.iter().flat_map(|it| {
            let way = (it.from, it.to);
            it.holdings.iter().map(move |holding| (*holding, way))
        });
        for (holding, way) in listed {
            for (place, one) in others.iter().enumerate() {
                for other in &others[place + 1..] {
                    let pair = [**one, **other];
                    if names(holding, pair) {
                        let found = dangers.iter().find(|it| it.0 == pair);
                        let found = found.map(|it| (it.1, it.2));
                        assert_eq!(found, Some(way), "{holding:?} {pair:?} {card:?} {board:?}");
                    }
                }
            }
        }
    }
    // An example named by rank speaks for every unseen card of that rank.
    for example in examples.iter().filter(|it| !it.dangers.is_empty()) {
        let cards: Vec<Card> = unseen
            .iter()
            .copied()
            .filter(|c| covers(example.card, *c))
            .collect();
        let after = |card: &Card| strength(&[&own, board, &[*card]].concat());
        let mine = after(&cards[0]);
        assert!(cards.iter().all(|card| after(card) == mine));
        let holdings = cards.iter().flat_map(|card| {
            let others: Vec<Card> = unseen.iter().copied().filter(|it| it != card).collect();
            every_holding(&others, &[board, &[*card]].concat())
        });
        let holdings: Vec<([Card; 2], Strength)> = holdings.collect();
        for against in &example.dangers {
            let theirs = named(&against.holdings, &holdings);
            compare_reason(&against.reason, &theirs, &mine);
        }
    }
}
