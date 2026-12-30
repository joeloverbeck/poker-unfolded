//! What help says of a member's cards, against every holding and every next card there is.
//!
//! The strengths are this reading's own. That an entry names the least that a holding or a card
//! makes, and may name one again below what it makes, comes from the game's documentation of
//! `RivalHand` and `Improvement`, because the rules do not say. A danger here is a next card that would
//! let a rival win who does not beat the member now. Which improvement help shows, what the "but" says
//! and in what order is issue #134's, and which danger hurts most is issue #216's. Both are chosen here
//! from cards and holdings that this reading groups by itself. What the names cover comes from the game's documentation of
//! `NextCard`. Which ranks a made hand is called by comes from `HandName`. That a card decides only
//! between two made hands of one name, and when some holdings make more than is said of them, comes
//! from `Reason`. What a kind of hand is, which kinds are shown while a card can come and in what order
//! is issue #133's. Which kinds are shown after that, and what each row of the order of hands would be in
//! a rival's hand, is issue #216's.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZero;
use std::sync::atomic::{AtomicU64, Ordering};

use poker_unfolded::{
    Action, But, Card, Category, Choice, Danger, Evening, Help, Holding, InARivalsHand, MadeHand,
    NextCard, NextCardHelps, NextExample, Part, Rank, Reason, Seat, StagedMember, StagedTable,
    Standing, Submission, Suit, ThreatKind, Unseen,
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
            if !folded {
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
        compare_reason(&hand.reason, &mine, &named(&hand.holdings, &holdings));
    }
    let shown = made
        .threat_kinds
        .as_ref()
        .expect("somebody could still win");
    compare_threats(shown, &mine, &holdings, folded || board.len() == 5);
    compare_rows(made, &mine, &holdings);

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
/// the member's own made hand with a better side card. "On the river and after a fold, the panels show
/// the strongest kind and the three kinds just above the owner's hand [...]. With four kinds or fewer they
/// show all." Before that they show the strongest and the one just above.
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
    // All of these beat the member, so the ones just above their hand are the last.
    let just_above = if nothing_to_come { 3 } else { 1 };
    let all = kinds.len();
    let kinds = kinds.into_iter().enumerate();
    let kinds = kinds.filter(|(place, _)| *place == 0 || all - place <= just_above);
    let kinds: Vec<(u32, bool)> = kinds.map(|(_, kind)| kind).collect();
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

/// What every row of the order of hands would be in a rival's hand: dangerous where "some possible holding
/// gives a rival this kind of hand, and it beats the owner", safe where "some possible holding gives it, and
/// the owner would win", and impossible where "no possible holding gives it". A tie beats nobody. And which
/// pairs a rival could hold, and whether every one of a rank beats the member.
fn compare_rows(made: &MadeHand, mine: &Strength, holdings: &[([Card; 2], Strength)]) {
    let rows = made.in_a_rivals_hand.as_ref();
    let rows = rows.expect("somebody could still win");
    assert_eq!(rows.len(), 9);
    for (of, said) in rows {
        let of = category(*of);
        let has_it = || holdings.iter().filter(|(_, theirs)| theirs.0 == of);
        let expected = if has_it().count() == 0 {
            InARivalsHand::Impossible
        } else if has_it().all(|(_, theirs)| theirs <= mine) {
            InARivalsHand::NoThreat
        } else {
            InARivalsHand::Threat
        };
        assert_eq!(*said, expected, "{of} beside {mine:?}");
    }

    let mut pairs: BTreeMap<Rank, Vec<bool>> = BTreeMap::new();
    for ([one, other], theirs) in holdings {
        if one.rank == other.rank {
            pairs.entry(one.rank).or_default().push(theirs > mine);
        }
    }
    let pairs = pairs.into_iter();
    let pairs = pairs.map(|(rank, beat)| (rank, beat.into_iter().all(|it| it)));
    let said = made.pairs_of_a_rival.as_ref();
    assert_eq!(said, Some(&pairs.collect()), "beside {mine:?}");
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

/// A made hand as it is called: its category, and the ranks that match or else the highest.
type Made = (u32, Vec<u32>);

/// What the made hand of a best five is called.
fn called((category, ranks): &Strength) -> Made {
    // Two pair and a full house have two ranks that match, and every other name has one.
    let named = if matches!(category, 2 | 6) { 2 } else { 1 };
    (*category, ranks[..named].to_vec())
}

/// What help says that some holdings win with, against what each of them makes: the least of them,
/// whether any makes more, and the cards that decide.
fn compare_reason(said: &Reason, mine: &Strength, theirs: &[Strength]) {
    let least = theirs.iter().min().expect("a name stands for some holding");
    let ranks: Vec<u32> = said.makes.ranks.iter().map(|it| rank(*it)).collect();
    assert_eq!((category(said.makes.category), ranks), called(least));
    // The card of the member's that is beaten, whichever card beats it.
    let own_card = |it: &Strength| beaten(mine, it).map(|(own, _)| own);
    let as_little = |it: &&Strength| called(it) == called(least) && own_card(it) == own_card(least);
    let more = !theirs.iter().all(|it| as_little(&it));
    assert_eq!(said.some_make_more, more, "{said:?} beside {mine:?}");
    let decides = beaten(mine, least).map(|(own, _)| {
        let there = theirs.iter().filter(as_little);
        let there = there.filter_map(|it| Some(beaten(mine, it)?.1));
        (own, there.collect::<BTreeSet<u32>>())
    });
    let said = said.first_difference.as_ref().map(|it| {
        let theirs = it.theirs.iter().map(|it| rank(*it)).collect();
        (rank(it.own), theirs)
    });
    assert_eq!(said, decides, "beside {mine:?}");
}

/// The member's card that is beaten and the one that beats it, where both have the same made hand.
fn beaten(mine: &Strength, theirs: &Strength) -> Option<(u32, u32)> {
    if called(mine) != called(theirs) {
        return None;
    }
    let mut ranks = mine.1.iter().zip(&theirs.1);
    let (own, theirs) = ranks.find(|(own, theirs)| own != theirs)?;
    Some((*own, *theirs))
}

// ---- The next card ----

/// One next card against every holding.
struct Dealt {
    card: Card,
    /// The member's best five with it, whether it is stronger than now, and whether everyone could use
    /// the card as well.
    mine: Strength,
    improves: bool,
    for_everyone: bool,
    /// Every holding that is still possible.
    rivals: Vec<Rival>,
}

/// What one holding makes after the card.
struct Rival {
    pair: [Card; 2],
    makes: Strength,
    /// It beats the member then.
    wins: bool,
    /// It beats the member now already.
    beats_now: bool,
}

impl Dealt {
    fn every(own: [Card; 2], board: &[Card]) -> Vec<Dealt> {
        let mine_now = strength(&[&own, board].concat());
        let mut unseen = every_card();
        unseen.retain(|card| !own.contains(card) && !board.contains(card));
        unseen.sort_unstable();
        let now = every_holding(&unseen, board);
        let dealt = unseen.iter().map(|card| {
            let with: Vec<Card> = [board, &[*card]].concat();
            let mine = strength(&[&own[..], &with].concat());
            let improves = mine > mine_now;
            let possible = now.iter().filter(|(pair, _)| !pair.contains(card));
            let rivals = possible.map(|(pair, theirs)| {
                let makes = strength(&[&pair[..], &with].concat());
                Rival {
                    pair: *pair,
                    wins: makes > mine,
                    beats_now: *theirs > mine_now,
                    makes,
                }
            });
            Dealt {
                card: *card,
                rivals: rivals.collect(),
                improves,
                for_everyone: improves && needs_no_private_card(*card, &mine, &with),
                mine,
            }
        });
        dealt.collect()
    }

    /// Those who win with this card and do not beat the member now.
    fn new_winners(&self) -> impl Iterator<Item = &Rival> {
        self.rivals.iter().filter(|it| it.wins && !it.beats_now)
    }

    /// Whether everyone in this group would win with at least this made hand.
    fn lets_win(&self, who: impl Fn(&[Card; 2]) -> bool, with: &Made) -> bool {
        let mut group = self.rivals.iter().filter(|it| who(&it.pair)).peekable();
        group.peek().is_some() && group.all(|it| it.wins && at_least(&it.makes, with))
    }

    /// Whether one of this group does not beat the member now.
    fn has_new(&self, who: impl Fn(&[Card; 2]) -> bool) -> bool {
        self.rivals.iter().any(|it| who(&it.pair) && !it.beats_now)
    }

    /// Whether nobody of this group is left once this card lies on the board.
    fn takes_away(&self, who: impl Fn(&[Card; 2]) -> bool) -> bool {
        !self.rivals.iter().any(|it| who(&it.pair))
    }
}

/// Whether what the card adds to the member's best five lies on the board alone: "improve the best five
/// with the owner's own cards" means that a private card has a part in it. The five in a row or of one
/// suit are the board's, or else the board has as many cards of the new card's rank as the five use.
fn needs_no_private_card(card: Card, mine: &Strength, board: &[Card]) -> bool {
    match mine.0 {
        4 | 5 | 8 => board.len() == 5 && strength(board) == *mine,
        of => {
            let on_the_board = board.iter().filter(|it| it.rank == card.rank).count();
            // How many cards of each rank the five have, in the order in which the ranks are named.
            let many: &[usize] = match of {
                7 => &[4, 1],
                6 => &[3, 2],
                3 => &[3, 1, 1],
                2 => &[2, 2, 1],
                1 => &[2, 1, 1, 1],
                _ => &[1; 5],
            };
            let mut used = mine.1.iter().zip(many);
            let used = used.find(|(of, _)| **of == rank(card.rank));
            used.is_some_and(|(_, used)| on_the_board >= *used)
        }
    }
}

/// Whether a best five is this made hand or a stronger one. A flush can be meant without its ranks.
fn at_least(makes: &Strength, (of, ranks): &Made) -> bool {
    let (made, mut its) = called(makes);
    its.truncate(ranks.len());
    (made, its) >= (*of, ranks.clone())
}

/// A made hand as a danger names it: a flush goes with the card, so it has no ranks.
fn told_as(makes: &Strength) -> Made {
    match called(makes) {
        (5, _) => (5, Vec::new()),
        other => other,
    }
}

/// What this reading finds by itself that some next cards would do.
#[derive(Clone, Debug)]
struct Found {
    name: Unseen,
    /// Every card of which it is true.
    cards: Vec<Card>,
    /// Those that the rules of choice speak of. In a danger they let a rival win "who doesn't beat the
    /// owner now", and in an improvement they are all the cards.
    chosen_by: Vec<Card>,
    /// What it would make of a rival's hand, or of the member's.
    makes: Made,
    /// The highest row, the widest card, the strongest made hand and the lowest card, in that order.
    key: (Reverse<u32>, u8, Reverse<Vec<u32>>, u32),
}

impl Found {
    /// `least` is the weakest made hand that the cards lead to by which it is chosen.
    fn new(
        cards: Vec<Card>,
        chosen_by: Vec<Card>,
        makes: Made,
        least: &Strength,
        all: &[Dealt],
    ) -> Found {
        let first = cards[0];
        let of_its_rank = all.iter().filter(|it| it.card.rank == first.rank);
        let name = match makes.0 {
            5 if cards.len() > 1 => Unseen::Suit(first.suit),
            5 | 8 => Unseen::Card(first),
            _ if cards.len() > 1 || of_its_rank.count() == 1 => Unseen::Rank(first.rank),
            _ => Unseen::Card(first),
        };
        Found {
            key: (
                Reverse(makes.0),
                width(name),
                Reverse(called(least).1),
                rank(chosen_by[0].rank),
            ),
            name,
            cards,
            chosen_by,
            makes,
        }
    }
}

/// "A whole suit before a rank, and a rank before one exact card."
fn width(name: Unseen) -> u8 {
    match name {
        Unseen::Suit(_) => 0,
        Unseen::Rank(_) => 1,
        Unseen::Card(_) => 2,
    }
}

/// Every danger there is, each with whom it would let win, the strongest first.
fn every_danger(own: [Card; 2], board: &[Card], all: &[Dealt]) -> Vec<(Found, Vec<[Card; 2]>)> {
    let mut found = Vec::new();
    for of_one_rank in all.chunk_by(|one, other| one.card.rank == other.card.rank) {
        let mut told: Vec<(Made, Vec<Card>)> = Vec::new();
        for dealt in of_one_rank {
            let made: BTreeSet<_> = dealt.new_winners().map(|it| told_as(&it.makes)).collect();
            for made in made.into_iter().filter(|it| it.0 != 5) {
                let who = dealt.rivals.iter();
                let who = who.filter(|it| it.wins && told_as(&it.makes) == made);
                let who: Vec<[Card; 2]> = who.map(|it| it.pair).collect();
                // Suits matter to a straight flush alone.
                let ranks = |pair: &[Card; 2]| {
                    let mut ranks = pair.map(|card| card.rank);
                    ranks.sort_unstable();
                    ranks
                };
                let their_ranks: BTreeSet<_> = who.iter().map(ranks).collect();
                let does_it = |it: &&Dealt| {
                    it.card == dealt.card
                        || made.0 != 8 && it.lets_win(|it| their_ranks.contains(&ranks(it)), &made)
                };
                let does_it = || of_one_rank.iter().filter(does_it);
                let cards: Vec<Card> = does_it().map(|it| it.card).collect();
                let named = |pair: &[Card; 2]| their_ranks.contains(&ranks(pair));
                let new = does_it().filter(|it| it.has_new(named)).map(|it| it.card);
                let new: Vec<Card> = new.collect();
                if told.contains(&(made.clone(), cards.clone())) {
                    continue;
                }
                told.push((made.clone(), cards.clone()));
                let least = (made.0, made.1.clone());
                found.push((Found::new(cards, new, made, &least, all), who));
            }
        }
    }
    for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
        let of_suit = |cards: &[Card]| cards.iter().filter(|it| it.suit == suit).count();
        // A flush takes five: those on the board, the next card and the rival's own.
        let Some(needs) = 4_usize.checked_sub(of_suit(board)).filter(|it| *it <= 2) else {
            continue;
        };
        let highest = own.iter().filter(|card| card.suit == suit).max();
        let has_five = of_suit(&own) + of_suit(board) >= 4;
        let who = |pair: &[Card; 2]| {
            let mut theirs = pair.iter().filter(|card| card.suit == suit);
            of_suit(pair) >= needs.max(1) && (!has_five || theirs.any(|it| Some(it) > highest))
        };
        let flush = (5, Vec::new());
        let does_it = all.iter().filter(|it| it.card.suit == suit);
        let does_it: Vec<&Dealt> = does_it.filter(|it| it.lets_win(who, &flush)).collect();
        // Where each of them has more than a flush, that is told of the card and not of the suit.
        let is_flush = |it: &&Dealt| it.new_winners().any(|it| it.makes.0 == 5 && who(&it.pair));
        if !does_it.iter().any(is_flush) {
            continue;
        }
        let new: Vec<&&Dealt> = does_it.iter().filter(|it| it.has_new(who)).collect();
        let rivals = new.iter().flat_map(|it| &it.rivals);
        let least = rivals.filter(|it| who(&it.pair)).map(|it| &it.makes).min();
        let new = new.iter().map(|it| it.card).collect();
        let cards = does_it.iter().map(|it| it.card).collect();
        let found_here = Found::new(cards, new, flush, least.expect("one wins"), all);
        let rivals = does_it.iter().flat_map(|it| &it.rivals).map(|it| it.pair);
        let who: BTreeSet<[Card; 2]> = rivals.filter(who).collect();
        found.push((found_here, who.into_iter().collect()));
    }
    found.sort_by_key(|(found, _)| found.key.clone());
    found
}

/// The improvement that helps most, and whether everyone could use it.
fn helps_most(all: &[Dealt]) -> Option<(Found, bool)> {
    let mut groups: BTreeMap<_, Vec<&Dealt>> = BTreeMap::new();
    for dealt in all.iter().filter(|it| it.improves) {
        let made = told_as(&dealt.mine);
        // The cards of a flush are alike by their suit, and all others by their rank.
        let by = match made.0 {
            5 => (None, Some(dealt.card.suit)),
            8 => (Some(dealt.card.rank), Some(dealt.card.suit)),
            _ => (Some(dealt.card.rank), None),
        };
        let group = (dealt.for_everyone, made, by);
        groups.entry(group).or_default().push(dealt);
    }
    let found = groups.into_iter().map(|((everyone, made, _), group)| {
        let least = group.iter().map(|it| &it.mine).min().expect("a card");
        let cards: Vec<Card> = group.iter().map(|it| it.card).collect();
        let made = match group[..] {
            [only] => called(&only.mine),
            _ => made,
        };
        (Found::new(cards.clone(), cards, made, least, all), everyone)
    });
    found.min_by_key(|(found, everyone)| (*everyone, found.key.clone()))
}

/// Every danger that help lists, against every next card and every holding, and then the two examples
/// that it shows, against those that this reading chooses.
fn compare_next_cards(made: &MadeHand, own: [Card; 2], board: &[Card]) {
    let (Some(listed), Some(shown)) = (&made.dangers, &made.next_cards) else {
        assert_eq!(board.len(), 5, "only the river has no next card here");
        assert!(made.dangers.is_none() && made.next_cards.is_none());
        return;
    };
    let all = Dealt::every(own, board);
    let at = |what: &dyn std::fmt::Debug| format!("{what:?} for {own:?} on {board:?}");
    for danger in listed {
        compare_danger(danger, own, &all, &at(danger));
    }
    // "Complete": whoever would win and does not now is told of, with what they would make.
    for dealt in &all {
        for rival in dealt.new_winners() {
            let told = listed.iter().any(|danger| {
                danger.next.cards.contains(&dealt.card)
                    && said(&danger.threat) == told_as(&rival.makes)
                    && is_named(&danger.threat, rival.pair)
            });
            assert!(told, "{}", at(&(dealt.card, rival.pair, &rival.makes)));
        }
    }

    let dangers = every_danger(own, board, &all);
    let mine: Vec<_> = widest_first(&dangers).into_iter().map(same).collect();
    let theirs = listed.iter().map(|it| (&it.next, said(&it.threat)));
    let theirs: Vec<_> = theirs
        .map(|(next, made)| (next.name, next.cards.clone(), made))
        .collect();
    for (theirs, mine) in theirs.iter().zip(&mine) {
        assert_eq!(theirs, mine, "{}", at(&"the list"));
    }
    assert_eq!(theirs.len(), mine.len(), "{}", at(&"the list"));
    compare_choice(shown, &dangers, &all, &at(shown));
}

/// The dangers with the one that hurts most first. It "is the widest one: a whole suit before a rank, a
/// rank before one exact card. Among equals the order is as today".
fn widest_first(dangers: &[(Found, Vec<[Card; 2]>)]) -> Vec<&Found> {
    let mut dangers: Vec<&Found> = dangers.iter().map(|(it, _)| it).collect();
    dangers.sort_by_key(|it| (width(it.name), it.key.clone()));
    dangers
}

fn same(found: &Found) -> (Unseen, Vec<Card>, Made) {
    (found.name, found.cards.clone(), found.makes.clone())
}

/// The made hand that help names, by its category and ranks.
fn said(threat: &ThreatKind) -> Made {
    let ranks = threat.makes.ranks.iter().map(|it| rank(*it)).collect();
    (category(threat.makes.category), ranks)
}

fn is_named(threat: &ThreatKind, pair: [Card; 2]) -> bool {
    let mut holdings = threat.holdings.iter().flat_map(|it| &it.holdings);
    holdings.any(|it| names(*it, pair))
}

/// One danger of the list. "A card is named as widely as what the plate says is true of every unseen
/// card it covers", and it names "every holding that would make it".
fn compare_danger(danger: &Danger, own: [Card; 2], all: &[Dealt], at: &str) {
    let (next, threat) = (&danger.next, &danger.threat);
    let made = said(threat);
    let who = |pair: &[Card; 2]| is_named(threat, *pair);
    let covered = all.iter().filter(|it| covers(next.name, it.card));
    for dealt in covered.clone() {
        let (is_meant, is_out) = (
            next.cards.contains(&dealt.card),
            next.left_out.contains(&dealt.card),
        );
        assert_eq!(is_meant, dealt.lets_win(who, &made), "{at}");
        assert_eq!(!is_meant && !is_out, dealt.takes_away(who), "{at}");
    }
    let newly = |it: &Dealt| next.cards.contains(&it.card) && it.has_new(who);
    assert!(
        all.iter().any(newly),
        "it lets nobody win who does not now: {at}"
    );
    // A rank is named where two of its cards do it. "No plate names one card of a suit where the whole
    // suit does the same", and none names a rank there either.
    let does_it = |it: &&Dealt| it.lets_win(who, &made);
    if let Unseen::Card(card) = next.name {
        let of_its_rank = all.iter().filter(|it| it.card.rank == card.rank);
        assert_eq!(of_its_rank.filter(does_it).count(), 1, "{at}");
    }
    if !matches!(next.name, Unseen::Suit(_)) {
        for card in &next.cards {
            let of_its_suit = all.iter().filter(|it| it.card.suit == card.suit);
            let mut could_come = of_its_suit.filter(|it| !it.takes_away(who));
            assert!(!could_come.all(|it| does_it(&it)), "{at}");
        }
    }

    let meant = || all.iter().filter(|it| next.cards.contains(&it.card));
    let mut beaten_cards: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    let mut some_make_more = false;
    for dealt in meant() {
        for rival in dealt.rivals.iter().filter(|it| it.wins) {
            let makes_it = told_as(&rival.makes) == made && {
                // The member's own made hand is a danger apart from any other of its name.
                beaten(&dealt.mine, &rival.makes).is_some() == is_own(threat) || made.0 == 5
            };
            let named = is_named(threat, rival.pair);
            assert!(!makes_it || named, "{:?} is left out of {at}", rival.pair);
            some_make_more |= named && told_as(&rival.makes) != made;
            if named
                && is_own(threat)
                && let Some((mine, theirs)) = beaten(&dealt.mine, &rival.makes)
            {
                let group = threat.holdings.iter().find(|it| {
                    let first = it.first_difference.as_ref().expect("their own made hand");
                    rank(first.own) == mine
                });
                let group = group.expect("the card that is beaten is named");
                assert!(
                    group.holdings.iter().any(|it| names(*it, rival.pair)),
                    "{at}"
                );
                beaten_cards.entry(mine).or_default().insert(theirs);
            }
        }
    }
    assert_eq!(threat.some_make_more, some_make_more, "{at}");
    let decides = threat.holdings.iter();
    let decides = decides.filter_map(|it| it.first_difference.as_ref());
    let decides = decides.map(|it| {
        let theirs = it.theirs.iter().map(|it| rank(*it)).collect();
        (rank(it.own), theirs)
    });
    let beaten_cards: Vec<_> = beaten_cards.into_iter().rev().collect();
    assert_eq!(
        decides.collect::<Vec<(u32, BTreeSet<u32>)>>(),
        beaten_cards,
        "{at}"
    );

    let lowest = meant().map(|it| it.mine.0).min();
    assert_eq!(Some(category(danger.own)), lowest, "{at}");
    if let Some(above) = danger.above {
        let of_suit = |cards: &[Card]| -> Vec<Card> {
            let cards = cards.iter().copied();
            cards.filter(|card| card.suit == above.suit).collect()
        };
        assert_eq!(of_suit(&own).into_iter().max(), Some(above), "{at}");
        assert_eq!((made.0, category(danger.own)), (5, 5), "{at}");
        for rival in meant().flat_map(|it| &it.rivals) {
            let is_above = of_suit(&rival.pair).iter().any(|card| *card > above);
            assert!(is_above || !is_named(threat, rival.pair), "{at}");
        }
    } else if made.0 == 5 {
        // Then every card of the suit will do.
        let any = |it: Unseen| matches!(it, Unseen::Suit(_));
        let mut holdings = threat.holdings.iter().flat_map(|it| &it.holdings);
        assert!(
            holdings.all(|it| match it {
                Holding::One(one) => any(*one),
                Holding::Two(one, other) => any(*one) && any(*other),
            }),
            "{at}"
        );
    }
}

fn is_own(threat: &ThreatKind) -> bool {
    let mut holdings = threat.holdings.iter();
    holdings.any(|it| it.first_difference.is_some())
}

/// The two examples on show, against the rules of choice.
fn compare_choice(
    shown: &[NextExample],
    dangers: &[(Found, Vec<[Card; 2]>)],
    all: &[Dealt],
    at: &str,
) {
    let helps = helps_most(all);
    let (mut said_hurts, mut said_helps) = (None, None);
    for example in shown {
        match example {
            NextExample::Hurts(danger) => said_hurts = Some(danger),
            NextExample::Helps(helps) => said_helps = Some(helps),
        }
    }

    // "When every card on the gold plate would let such a rival win", with one danger. A card that only
    // the rival could hold cannot come.
    let one_for_all = helps.as_ref().and_then(|(helps, _)| {
        dangers.iter().find(|(danger, who)| {
            let is_one = |card: &Card| danger.chosen_by.contains(card);
            let cannot_come = |card: &Card| who.iter().all(|pair| pair.contains(card));
            helps.cards.iter().any(is_one)
                && helps.cards.iter().all(|it| {
                    is_one(it)
                        || danger.name != Unseen::Card(*it) && {
                            covers(danger.name, *it) && cannot_come(it)
                        }
                })
        })
    });
    // "It leaves out what the but line already says."
    let is_said = |danger: &Found| {
        let (Some((helps, _)), Some((said, _))) = (&helps, one_for_all) else {
            return false;
        };
        let of_the_same =
            danger.name == helps.name || danger.cards.iter().all(|card| helps.cards.contains(card));
        same(danger) == same(said) && of_the_same
    };
    let hurts = widest_first(dangers).into_iter().find(|it| !is_said(it));
    let named = |danger: &Danger| {
        let NextCard { name, cards, .. } = &danger.next;
        (*name, cards.clone(), said(&danger.threat))
    };
    assert_eq!(said_hurts.map(named), hurts.map(same), "{at}");

    let Some((helps, everyone)) = helps else {
        assert!(said_helps.is_none(), "{at}");
        return;
    };
    let NextCardHelps {
        next,
        makes,
        everyone_can_use,
        but,
    } = said_helps.expect("some card helps");
    let ranks = makes.ranks.iter().map(|it| rank(*it)).collect();
    let told = (
        next.name,
        next.cards.clone(),
        (category(makes.category), ranks),
    );
    assert_eq!((told, *everyone_can_use), (same(&helps), everyone), "{at}");
    let covered = all
        .iter()
        .map(|it| it.card)
        .filter(|it| covers(next.name, *it));
    let left_out: Vec<Card> = covered.filter(|it| !next.cards.contains(it)).collect();
    assert_eq!(next.left_out, left_out, "{at}");

    // "If only some of them would, the line names those cards, unless the other plate already shows
    // them."
    let row = |card: &Card| {
        let dealt = all
            .iter()
            .find(|it| it.card == *card)
            .expect("an unseen card");
        dealt.new_winners().map(|it| it.makes.0).max()
    };
    let mut some: Vec<Card> = helps.cards.clone();
    some.retain(|card| row(card).is_some());
    let every = some.len() == helps.cards.len();
    let is_shown = |card: &Card| hurts.is_some_and(|it| it.cards.contains(card));
    match (one_for_all, but) {
        (Some((danger, _)), Some(But::Danger(said))) => {
            assert_eq!(named(said), same(danger), "{at}");
        }
        (None, None) => assert!(!every && some.iter().all(is_shown), "{at}"),
        (
            None,
            Some(But::Cards {
                cards,
                every: said_of_every,
                makes,
            }),
        ) => {
            if !every {
                some.retain(|card| !is_shown(card));
            }
            assert_eq!((cards, *said_of_every), (&some, every), "{at}");
            let rows: BTreeSet<_> = some.iter().filter_map(row).collect();
            let one_row = (rows.len() == 1).then(|| rows.first().copied()).flatten();
            assert_eq!(makes.map(category), one_row, "{at}");
        }
        (expected, said) => panic!("{expected:?} and {said:?}: {at}"),
    }

    // "The stronger hand is on top. Where both are in one row, the rival's is."
    if let Some(hurts) = hurts {
        let helps_first = matches!(shown[0], NextExample::Helps(_));
        assert_eq!(helps_first, helps.makes.0 > hurts.makes.0, "{at}");
    }
}
