//! What help says of a member's cards, against every holding and every next card there is.
//!
//! The strengths are this reading's own. That an entry names the least that a holding or a card
//! makes, and may name one again below what it makes, comes from the game's documentation of
//! `RivalHand` and `Improvement`, because the rules do not say. A danger is the glossary's: a
//! next card that turns a lead into a tie or a loss, or a tie into a loss, against the same
//! holding. That each example is of one kind of rival, names a suit or a second card only where that
//! changes the result, and comes in this order is issue #124's. What the names cover comes from the
//! game's documentation of `NextCard` and `Against`. Which ranks a made hand is called by comes from
//! `HandName`. That a card decides only between two made hands of one name, and when some holdings
//! make more than is said of them, comes from `Reason`.

use std::collections::BTreeMap;
use std::num::NonZero;
use std::sync::atomic::{AtomicU64, Ordering};

use poker_unfolded::{
    Action, Against, Card, Category, Choice, Evening, Footing, Help, Holding, MadeHand, NextCard,
    Only, Part, Reason, Seat, StagedMember, StagedTable, Submission, Unseen,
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
    // Threads share the deals out, because every holding against every next card takes a while.
    let threads = std::thread::available_parallelism().map_or(1, NonZero::get);
    let next = AtomicU64::new(0);
    let mut boards = BTreeMap::new();
    std::thread::scope(|scope| {
        let shares = (0..threads).map(|_| {
            scope.spawn(|| {
                let numbers = std::iter::repeat_with(|| next.fetch_add(1, Ordering::Relaxed));
                let numbers = numbers.take_while(|number| *number < 1_500);
                numbers.flat_map(compare_a_deal).collect::<Vec<_>>()
            })
        });
        for share in shares.collect::<Vec<_>>() {
            for category in share.join().expect("the two readings agree") {
                *boards.entry(category).or_insert(0) += 1;
            }
        }
    });
    println!("{boards:#?}");
}

/// Plays one random deal to the end and compares what help says on each board. Gives what the
/// member had on them.
fn compare_a_deal(number: u64) -> Vec<Category> {
    let mut boards = Vec::new();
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
            if number.is_multiple_of(10) {
                compare_next_cards(&made, own, &view.board);
            }
            boards.push(made.best_five.category);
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
    boards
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
        compare_reason(&hand.reason, &[(&mine, named(&hand.holdings, &holdings))]);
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

/// What help says that some holdings win with, against what each of them makes beside the member's
/// own: the least of them, whether any makes more, and the cards that decide. Each next card has
/// its own best five of the member's, with what the holdings make beside it.
fn compare_reason(said: &Reason, beside: &[(&Strength, Vec<Strength>)]) {
    let makes = &said.makes;
    let each = beside.iter().flat_map(|(mine, theirs)| {
        let pairs = theirs.iter().map(|it| ((*mine).clone(), it.clone()));
        pairs.collect::<Vec<(Strength, Strength)>>()
    });
    let each: Vec<(Strength, Strength)> = each.collect();
    let least = each.iter().min_by_key(|(_, theirs)| theirs);
    let (mine, least) = least.expect("a name stands for some holding");
    if makes.ranks.is_empty() {
        // A flush or a straight flush whose ranks go with the next card or the holding.
        assert_eq!(category(makes.category), least.0);
        assert!(matches!(least.0, 5 | 8));
        assert_eq!(said.some_make_more, each.iter().any(|it| it.1.0 > least.0));
        assert_eq!(said.first_difference, None);
        return;
    }
    // Two made hands of one name have equally many ranks that decide.
    let place = |mine: &Strength, other: &Strength| {
        let mut places = 0..mine.1.len();
        let same_name = called(other) == called(mine);
        same_name.then(|| places.find(|place| mine.1[*place] != other.1[*place]))?
    };
    let ranks: Vec<u32> = makes.ranks.iter().map(|it| rank(*it)).collect();
    assert_eq!((category(makes.category), ranks), called(least));

    // The card of the member's that is beaten, whose place can move with the next card.
    let beaten = |own: &Strength, it: &Strength| place(own, it).map(|place| own.1[place]);
    let as_little = |(own, it): &&(Strength, Strength)| {
        called(it) == called(least) && beaten(own, it) == beaten(mine, least)
    };
    let more = !each.iter().all(|it| as_little(&it));
    assert_eq!(said.some_make_more, more, "{makes:?} beside {mine:?}");

    let decides = beaten(mine, least).map(|card| {
        let there = each.iter().filter(as_little);
        let there = there.filter_map(|(own, it)| Some(it.1[place(own, it)?]));
        let mut there: Vec<u32> = there.collect();
        there.sort_by(|one, other| other.cmp(one));
        there.dedup();
        (card, there)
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

/// One next card against every holding.
struct Dealt {
    card: Card,
    /// The member's best five with it.
    mine: Strength,
    /// Every holding that is still possible, how the member stands against it before and after the
    /// card, and what it makes after.
    rivals: Vec<([Card; 2], Footing, Footing, Strength)>,
}

/// What a sentence of help says of a rival, whose name can be tried without a part of it.
#[derive(Clone, Copy, Debug)]
struct Rival {
    holding: Holding,
    only: Option<Only>,
    way: (Footing, Footing),
}

impl Rival {
    fn of(against: &Against) -> Rival {
        Rival {
            holding: against.holding,
            only: against.only,
            way: (against.from, against.to),
        }
    }

    fn names(&self, pair: [Card; 2]) -> bool {
        let [one, other] = pair;
        let higher = |than: Card, card: Card| card.suit == than.suit && card.rank > than.rank;
        names(self.holding, pair)
            && match self.only {
                None => true,
                Some(Only::OfDifferentSuits) => one.suit != other.suit,
                Some(Only::NotOf(suit)) => one.suit != suit && other.suit != suit,
                Some(Only::HigherThan(than)) => higher(than, one) || higher(than, other),
            }
    }

    fn named<'a>(
        &self,
        dealt: &'a Dealt,
    ) -> impl Iterator<Item = &'a ([Card; 2], Footing, Footing, Strength)> {
        let rival = *self;
        dealt.rivals.iter().filter(move |it| rival.names(it.0))
    }

    /// Whether the card does this to everyone who is meant, and to somebody. "Would beat you" says
    /// nothing of now, so it needs only one whom the member beats now.
    fn is_true(&self, dealt: &Dealt) -> bool {
        let (from, to) = self.way;
        let would_beat = self.way == (Footing::Lead, Footing::Loss);
        self.named(dealt).any(|it| it.1 == from)
            && self
                .named(dealt)
                .all(|it| it.2 == to && (would_beat || it.1 == from))
    }

    /// Whether everyone who is meant makes the hand that is said, or more where that is said.
    fn make(&self, dealt: &Dealt, said: &Reason) -> bool {
        let makes = &said.makes;
        let ranks: Vec<u32> = makes.ranks.iter().map(|it| rank(*it)).collect();
        let said_to_make = (category(makes.category), ranks);
        self.named(dealt).all(|(.., theirs)| {
            let (made, mut ranks) = called(theirs);
            ranks.truncate(said_to_make.1.len());
            match said.some_make_more {
                true => (made, ranks) >= said_to_make,
                false => (made, ranks) == said_to_make,
            }
        })
    }

    /// The same without a card, a suit or a limit, wherever the name has one to leave out.
    fn wider(&self) -> Vec<Rival> {
        let by_rank = |card: Unseen| match card {
            Unseen::Card(card) => Unseen::Rank(card.rank),
            other => other,
        };
        let mut holdings = Vec::new();
        match self.holding {
            Holding::One(one) => holdings.push(Holding::One(by_rank(one))),
            Holding::Two(one, other) => {
                holdings.extend([Holding::One(one), Holding::One(other)]);
                holdings.push(Holding::Two(by_rank(one), other));
                holdings.push(Holding::Two(one, by_rank(other)));
                holdings.push(Holding::Two(by_rank(one), by_rank(other)));
            }
        }
        holdings.retain(|holding| *holding != self.holding);
        let with = |holding, only| Rival {
            holding,
            only,
            ..*self
        };
        let mut wider: Vec<Rival> = holdings.iter().map(|it| with(*it, self.only)).collect();
        if !matches!(self.only, None | Some(Only::HigherThan(_))) {
            wider.push(with(self.holding, None));
        }
        wider
    }

    /// Whether everyone who is meant holds this card, so that it cannot come next.
    fn holds(&self, card: Card) -> bool {
        match self.holding {
            Holding::One(one) => one == Unseen::Card(card),
            Holding::Two(one, other) => [one, other].contains(&Unseen::Card(card)),
        }
    }
}

/// Every next card against every holding. What help says is so of every card and every holding that
/// a sentence covers, and would not be so in fewer words. Every card that does something has an
/// example of each thing it does.
fn compare_next_cards(made: &MadeHand, own: [Card; 2], board: &[Card]) {
    let Some(next) = &made.next_cards else {
        assert_eq!(board.len(), 5, "only the river has no next card here");
        return;
    };
    let examples: Vec<&NextCard> = next.lead.iter().chain(&next.others).collect();
    let before = strength(&[&own, board].concat());
    let mut unseen = every_card();
    unseen.retain(|card| !own.contains(card) && !board.contains(card));
    let now = every_holding(&unseen, board);
    let dealt: Vec<Dealt> = unseen
        .iter()
        .map(|card| {
            let with: Vec<Card> = [board, &[*card]].concat();
            let mine = strength(&[&own[..], &with].concat());
            let possible = now.iter().filter(|(pair, _)| !pair.contains(card));
            let rivals = possible.map(|(pair, theirs)| {
                let then = strength(&[&pair[..], &with].concat());
                let (from, to) = (footing(&before, theirs), footing(&mine, &then));
                (*pair, from, to, then)
            });
            let rivals = rivals.collect();
            Dealt {
                card: *card,
                mine,
                rivals,
            }
        })
        .collect();
    let speaks_of =
        |example: &NextCard, card: Card| covers(example.card, card) && !example.but.contains(&card);

    for example in &examples {
        let (about, others): (Vec<&Dealt>, Vec<&Dealt>) =
            dealt.iter().partition(|it| speaks_of(example, it.card));
        let at = || format!("{example:?} for {own:?} on {board:?}");
        assert!(example.improves || !example.dangers.is_empty(), "{}", at());
        // The cards of a rank make one made hand of the member's, and those of a suit a flush each.
        let made: Vec<_> = about.iter().map(|it| called(&it.mine)).collect();
        let one_name = made.iter().all(|it| *it == made[0]);
        if example.improves {
            assert!(about.iter().all(|it| it.mine > before), "{}", at());
            let flushes = made.iter().all(|it| it.0 == 5);
            assert!(one_name || flushes, "{}", at());
        }
        let least = about.iter().map(|it| &it.mine).min().expect("a card");
        assert_eq!(category(example.best_five.category), least.0);

        for (place, against) in example.dangers.iter().enumerate() {
            let rival = Rival::of(against);
            let holds = |rival: &Rival, it: &Dealt| rival.is_true(it) || rival.holds(it.card);
            assert!(
                about.iter().all(|it| holds(&rival, it)),
                "{rival:?}: {}",
                at()
            );
            assert!(
                about.iter().any(|it| rival.is_true(it)),
                "{rival:?}: {}",
                at()
            );
            for wider in rival.wider() {
                let as_true = about.iter().all(|it| holds(&wider, it));
                assert!(!as_true, "{wider:?} is as true as {rival:?}: {}", at());
            }
            // The first sentence says what the card gives the member too. A tie names five ranks.
            let says = |it: &&&Dealt| {
                let gives = !(example.improves && place == 0)
                    || it.mine > before && called(&it.mine) == made[0];
                let level = against.to != Footing::Tie || it.mine == about[0].mine;
                gives && level && holds(&rival, it) && rival.make(it, &against.reason)
            };
            let shorter = |name: Unseen| {
                let mut left_out = others.iter().filter(|it| covers(name, it.card)).peekable();
                left_out.peek().is_some() && left_out.all(|it| says(&it))
            };
            let first = about[0].card;
            if about.iter().all(|it| it.card.rank == first.rank) {
                assert!(!shorter(Unseen::Rank(first.rank)), "by rank: {}", at());
            }
            if about.iter().all(|it| it.card.suit == first.suit) {
                assert!(!shorter(Unseen::Suit(first.suit)), "by suit: {}", at());
            }
            let beside = about.iter().map(|it| {
                let theirs = rival.named(it).map(|it| it.3.clone());
                (&it.mine, theirs.collect::<Vec<_>>())
            });
            compare_reason(&against.reason, &beside.collect::<Vec<_>>());
            if against.to == Footing::Tie {
                assert!(about.iter().all(|it| it.mine == about[0].mine), "{}", at());
            }
        }
    }

    for it in &dealt {
        let of_it = || {
            examples
                .iter()
                .filter(|example| speaks_of(example, it.card))
        };
        let at = || format!("{:?} for {own:?} on {board:?}", it.card);
        assert_eq!(it.mine > before, of_it().any(|it| it.improves), "{}", at());
        let rivals = || of_it().flat_map(|it| &it.dangers).map(Rival::of);
        for way in [
            (Footing::Lead, Footing::Loss),
            (Footing::Tie, Footing::Loss),
            (Footing::Lead, Footing::Tie),
        ] {
            let does = it.rivals.iter().any(|rival| (rival.1, rival.2) == way);
            // An example of a suit whose rival would have to hold this card has told of it too.
            let tells = |rival: &Rival| rival.is_true(it) || rival.holds(it.card);
            let said = rivals().any(|rival| rival.way == way && tells(&rival));
            assert!(!does || said, "{way:?} with {}", at());
        }
        let is_danger = it.rivals.iter().any(|rival| rival.2 > rival.1);
        let said = rivals().any(|rival| rival.is_true(it));
        assert_eq!(is_danger, said, "{}", at());
        // What only this card of its rank lets a rival do is said too.
        let alike = dealt.iter().find(|other| {
            let same_rank = other.card.rank == it.card.rank && other.card != it.card;
            same_rank && other.mine == it.mine
        });
        let Some(other) = alike else {
            continue;
        };
        let beaten_there = |pair: [Card; 2]| {
            let mut rivals = other.rivals.iter();
            rivals.any(|rival| rival.0 == pair && rival.2 == Footing::Loss)
        };
        let mut alone = it.rivals.iter().filter(|rival| {
            let (pair, from, to, _) = rival;
            (*from, *to) == (Footing::Lead, Footing::Loss)
                && !pair.contains(&other.card)
                && !beaten_there(*pair)
        });
        if alone.clone().next().is_some() {
            let said = alone.any(|(pair, ..)| rivals().any(|rival| rival.names(*pair)));
            assert!(said, "only {}", at());
        }
    }

    // First comes a card that both improves and is a danger, and of those the lowest.
    let does_both = |it: &&NextCard| it.improves && !it.dangers.is_empty();
    let lowest = |example: &NextCard| {
        let cards = unseen.iter().filter(|card| speaks_of(example, **card));
        cards.map(|card| card.rank).min().expect("a card")
    };
    let both: Vec<&&NextCard> = examples.iter().filter(|it| does_both(it)).collect();
    if let Some(first) = both.iter().map(|it| lowest(it)).min() {
        assert_eq!(next.lead.len(), 1);
        assert!(does_both(&&next.lead[0]) && lowest(&next.lead[0]) == first);
    }
}
