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
//! make more than is said of them, comes from `Reason`. What a kind of hand is, which kinds are shown
//! and in what order is issue #133's.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZero;
use std::sync::atomic::{AtomicU64, Ordering};

use poker_unfolded::{
    Action, Against, Card, Category, Choice, Evening, Footing, Help, Holding, MadeHand, NextCard,
    Only, Part, Reason, Seat, StagedMember, StagedTable, Standing, Submission, ThreatKind, Unseen,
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
/// member had on them. In every fourth deal the member folds on the flop, and help goes on to say
/// what could beat their cards.
fn compare_a_deal(number: u64) -> Vec<Category> {
    let mut boards = Vec::new();
    let mut chance = Chance::new(number);
    let deal = chance.deal(&[Seat::A, Seat::B, Seat::C]);
    let own = deal.private_cards[&Seat::A];
    let member = || StagedMember {
        name: "Somebody".to_owned(),
        stack: 20,
    };
    let table = StagedTable {
        members: BTreeMap::from([Seat::A, Seat::B, Seat::C].map(|seat| (seat, member()))),
        human: Seat::A,
        button: Seat::A,
        previous_big_blind: None,
    };
    let mut evening = Evening::staged(table, deal).expect("a table and a deal of the rules");
    // Everybody checks or calls to the end, unless the member folds.
    let folds = number.is_multiple_of(4);
    let mut compared = None;
    while let Some(decision) = evening.view(Seat::A).and_then(|view| view.decision) {
        let view = evening.view(Seat::A).expect("a member has a view");
        let help = Help::of(&view);
        let folded = matches!(help.standing, Standing::Folded);
        let now = (view.board.len(), folded);
        let is_new = compared != Some(now) && (folded || decision.seat == Seat::A);
        if is_new && let Some(made) = help.made_hand {
            compared = Some(now);
            compare(&made, own, &view.board, folded);
            // Every holding against every next card takes a while, so a tenth of the boards.
            if number.is_multiple_of(10) && !folded {
                compare_next_cards(&made, own, &view.board);
            }
            boards.push(made.best_five.category);
        }
        let deciding = evening.view(decision.seat).expect("a member has a view");
        let choices = deciding.choices.expect("the deciding member has choices");
        let action = match choices.check {
            _ if folds && decision.seat == Seat::A && !view.board.is_empty() => Action::Fold,
            Choice::Offered(_) => Action::Check,
            Choice::Closed(_) => Action::Call,
        };
        let submission = Submission {
            decision: decision.moment,
            seat: decision.seat,
            action,
        };
        evening.submit(submission).expect("a legal action");
    }
    boards
}

fn compare(made: &MadeHand, own: [Card; 2], board: &[Card], folded: bool) {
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
    let shown = made
        .threat_kinds
        .as_ref()
        .expect("somebody could still win");
    compare_threats(shown, &mine, &holdings, folded || board.len() == 5);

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

/// The kinds of hand that help shows, against those that the holdings make. A kind is a category, or
/// the member's own made hand with a better side card. The strongest four are shown once no next
/// card can change anything for the member, and before that the strongest and the weakest.
fn compare_threats(
    shown: &[ThreatKind],
    mine: &Strength,
    holdings: &[([Card; 2], Strength)],
    nothing_to_come: bool,
) {
    // Of two in one category, the one that is not the member's own made hand is the stronger.
    let kind = |theirs: &Strength| (theirs.0, called(theirs) != called(mine));
    let beating = holdings.iter().filter(|(_, theirs)| theirs > mine);
    let beating: Vec<_> = beating.collect();
    let mut kinds: Vec<(u32, bool)> = beating.iter().map(|(_, it)| kind(it)).collect();
    kinds.sort_by(|one, other| other.cmp(one));
    kinds.dedup();
    if nothing_to_come {
        kinds.truncate(4);
    } else if let [strongest, .., weakest] = kinds[..] {
        kinds = vec![strongest, weakest];
    }
    let said = shown.iter().map(|threat| {
        let others = threat.holdings.iter();
        let mut others = others.map(|it| it.first_difference.is_none());
        let other = others.next().expect("a kind has holdings");
        assert!(others.all(|it| !it && !other), "{threat:?}");
        (category(threat.makes.category), other)
    });
    assert_eq!(said.collect::<Vec<_>>(), kinds, "beside {mine:?}");

    for (threat, this) in shown.iter().zip(kinds) {
        let by: Vec<Holding> = threat
            .holdings
            .iter()
            .flat_map(|it| it.holdings.clone())
            .collect();
        let meant = named(&by, holdings);
        assert!(meant.iter().all(|it| it > mine && kind(it) >= this));
        let more = meant.iter().any(|it| kind(it) > this);
        assert_eq!(threat.some_make_more, more, "{threat:?}");

        let of_it = beating.iter().filter(|(_, theirs)| kind(theirs) == this);
        let of_it: Vec<_> = of_it.collect();
        let mut ranks: Vec<Vec<u32>> = of_it.iter().map(|(_, it)| called(it).1).collect();
        ranks.dedup();
        let said: Vec<u32> = threat.makes.ranks.iter().map(|it| rank(*it)).collect();
        match &ranks[..] {
            [one] => assert_eq!(said, *one, "{threat:?}"),
            _ => assert!(said.is_empty(), "{threat:?}"),
        }

        // Which card of the member's each of them beats, and with which.
        let decides = |theirs: &Strength| {
            let mut places = 0..mine.1.len();
            let place = places.find(|place| theirs.1[*place] != mine.1[*place]);
            let place = place.expect("one of two made hands of one name is the stronger");
            (mine.1[place], theirs.1[place])
        };
        let mut beaten: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        for (pair, theirs) in of_it {
            let deciding = (!this.1).then(|| decides(theirs));
            let there = threat.holdings.iter().find(|it| {
                let own = it.first_difference.as_ref().map(|it| rank(it.own));
                own == deciding.map(|(own, _)| own)
            });
            let there = there.expect("the card that is beaten is named");
            let is_named = there.holdings.iter().any(|it| names(*it, *pair));
            assert!(is_named, "{pair:?} is left out of {threat:?}");
            if let Some((own, theirs)) = deciding {
                beaten.entry(own).or_default().insert(theirs);
            }
        }
        let differences = threat.holdings.iter();
        let differences = differences.filter_map(|it| it.first_difference.as_ref());
        let said = differences.map(|it| {
            let theirs = it.theirs.iter().map(|it| rank(*it)).collect();
            (rank(it.own), theirs)
        });
        // The card that is compared first is the highest.
        let beaten: Vec<_> = beaten.into_iter().rev().collect();
        assert_eq!(said.collect::<Vec<(u32, BTreeSet<u32>)>>(), beaten);
    }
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
    /// Every holding that is still possible.
    rivals: Vec<Moved>,
}

/// How the member stands against one holding before and after the card, and what it makes after.
struct Moved {
    pair: [Card; 2],
    from: Footing,
    to: Footing,
    makes: Strength,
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

    fn named<'a>(&self, dealt: &'a Dealt) -> impl Iterator<Item = &'a Moved> {
        let rival = *self;
        dealt.rivals.iter().filter(move |it| rival.names(it.pair))
    }

    /// Whether the card does this to everyone who is meant, and to somebody. "Would beat you" says
    /// nothing of now, so it needs only one who does not beat the member now.
    fn is_true(&self, dealt: &Dealt) -> bool {
        let (from, to) = self.way;
        let would_beat = self.way == (Footing::Lead, Footing::Loss);
        let is_one = |it: &Moved| match would_beat {
            true => it.from != Footing::Loss,
            false => it.from == from,
        };
        self.named(dealt).any(is_one)
            && self
                .named(dealt)
                .all(|it| it.to == to && (would_beat || is_one(it)))
    }

    /// Whether everyone who is meant makes the hand that is said, or more where `or_more`.
    fn make(&self, dealt: &Dealt, said: &Reason, or_more: bool) -> bool {
        let makes = &said.makes;
        let ranks: Vec<u32> = makes.ranks.iter().map(|it| rank(*it)).collect();
        let said_to_make = (category(makes.category), ranks);
        self.named(dealt).all(|it| {
            let (made, mut ranks) = called(&it.makes);
            ranks.truncate(said_to_make.1.len());
            match or_more {
                true => (made, ranks) >= said_to_make,
                false => (made, ranks) == said_to_make,
            }
        })
    }

    /// The same without a card, a suit or a limit, wherever the name has one to leave out. That a
    /// card is higher than the member's own says why it wins, so that limit can stay.
    fn wider(&self, own: [Card; 2]) -> Vec<Rival> {
        let wider = |unseen: Unseen| match unseen {
            Unseen::Card(card) => vec![Unseen::Rank(card.rank), Unseen::Suit(card.suit)],
            _ => Vec::new(),
        };
        let mut holdings = Vec::new();
        match self.holding {
            Holding::One(one) => holdings.extend(wider(one).into_iter().map(Holding::One)),
            Holding::Two(one, other) => {
                holdings.extend([Holding::One(one), Holding::One(other)]);
                let ones = [vec![one], wider(one)].concat();
                let others = [vec![other], wider(other)].concat();
                for one in &ones {
                    holdings.extend(others.iter().map(|other| Holding::Two(*one, *other)));
                }
            }
        }
        holdings.retain(|holding| *holding != self.holding);
        let with = |holding, only| Rival {
            holding,
            only,
            ..*self
        };
        let mut wider: Vec<Rival> = holdings.iter().map(|it| with(*it, self.only)).collect();
        let says_why = matches!(self.only, Some(Only::HigherThan(card)) if own.contains(&card));
        if self.only.is_some() && !says_why {
            wider.push(with(self.holding, None));
        }
        wider
    }

    /// Whether nobody who is meant is left with this card on the board.
    fn is_gone(&self, dealt: &Dealt) -> bool {
        self.named(dealt).next().is_none()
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
                Moved {
                    pair: *pair,
                    from,
                    to,
                    makes: then,
                }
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
            let holds = |rival: &Rival, it: &Dealt| rival.is_true(it) || rival.is_gone(it);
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
            for wider in rival.wider(own) {
                // A name that lets them make less than is said would say less.
                let says = |it: &&Dealt| holds(&wider, it) && wider.make(it, &against.reason, true);
                let as_true = about.iter().all(says);
                assert!(!as_true, "{wider:?} is as true as {rival:?}: {}", at());
            }
            // The first sentence says what the card gives the member too. A tie names five ranks.
            let says = |it: &Dealt| {
                let gives = !(example.improves && place == 0)
                    || it.mine > before && called(&it.mine) == made[0];
                let level = against.to != Footing::Tie || it.mine == about[0].mine;
                // "A higher flush" is higher than a flush of the member's.
                let beside = !against.reason.makes.ranks.is_empty()
                    || rival.is_gone(it)
                    || it.mine.0 == about[0].mine.0;
                gives
                    && level
                    && beside
                    && holds(&rival, it)
                    && rival.make(it, &against.reason, against.reason.some_make_more)
            };
            let left_out = |name: Unseen| {
                let others = others.iter().filter(move |it| covers(name, it.card));
                others.collect::<Vec<_>>()
            };
            let first = about[0].card;
            if about.iter().all(|it| it.card.rank == first.rank) {
                // Where no such rival is left, there is nothing to say of the card.
                let others = left_out(Unseen::Rank(first.rank));
                let as_true = others.iter().all(|it| says(it) && !rival.is_gone(it));
                assert!(others.is_empty() || !as_true, "by rank: {}", at());
            }
            if about.iter().all(|it| it.card.suit == first.suit) {
                let others = left_out(Unseen::Suit(first.suit));
                let as_true = others.iter().all(|it| says(it));
                assert!(others.is_empty() || !as_true, "by suit: {}", at());
            }
            let beside = about.iter().map(|it| {
                let theirs = rival.named(it).map(|it| it.makes.clone());
                (&it.mine, theirs.collect::<Vec<_>>())
            });
            compare_reason(&against.reason, &beside.collect::<Vec<_>>());
            if against.reason.makes.ranks.is_empty() {
                let is_flush = category(example.best_five.category) == 5;
                let mut beside = about.iter().filter(|it| !rival.is_gone(it));
                let alike = beside.all(|it| (it.mine.0 == 5) == is_flush);
                assert!(alike, "a higher flush: {}", at());
            }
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
            let does = it.rivals.iter().any(|rival| (rival.from, rival.to) == way);
            // An example of a suit whose rival would have to hold this card has told of it too.
            let tells = |rival: &Rival| rival.is_true(it) || rival.is_gone(it);
            let said = rivals().any(|rival| rival.way == way && tells(&rival));
            assert!(!does || said, "{way:?} with {}", at());
        }
        let is_danger = is_danger(it);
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
            rivals.any(|rival| rival.pair == pair && rival.to == Footing::Loss)
        };
        let mut alone = it.rivals.iter().filter(|rival| {
            (rival.from, rival.to) == (Footing::Lead, Footing::Loss)
                && !rival.pair.contains(&other.card)
                && !beaten_there(rival.pair)
        });
        if alone.clone().next().is_some() {
            let said = alone.any(|it| rivals().any(|rival| rival.names(it.pair)));
            assert!(said, "only {}", at());
        }
    }

    // First comes the lowest card that both improves and is a danger. An example of that rank tells
    // both, or else two examples of that card do.
    let does_both = |it: &&Dealt| it.mine > before && is_danger(it);
    let Some(lowest) = dealt.iter().filter(does_both).map(|it| it.card.rank).min() else {
        return;
    };
    let mut lowest = dealt
        .iter()
        .filter(|it| does_both(it) && it.card.rank == lowest);
    let first = lowest.any(|it| {
        let speaks_of_it = next.lead.iter().all(|example| speaks_of(example, it.card));
        let improves = next.lead.iter().any(|example| example.improves);
        let dangers = next.lead.iter().any(|example| !example.dangers.is_empty());
        speaks_of_it && improves && dangers
    });
    assert!(first, "{:?} for {own:?} on {board:?}", next.lead);
}

/// Whether the card turns a lead into a tie or a loss, or a tie into a loss, against anyone.
fn is_danger(dealt: &Dealt) -> bool {
    dealt.rivals.iter().any(|rival| rival.to > rival.from)
}
