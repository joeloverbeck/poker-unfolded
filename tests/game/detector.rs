//! Finds concealed values in what a member is shown.
//!
//! [`Detector`] works out what one member may know at one moment from the staged cards and the
//! public history, by "House information boundary" and "Ending the hand" in the rules. It never
//! asks the game what is concealed. Whatever a member may not know is an [`Objection`], so
//! another member's card, a burn card and a card still in the deck need no list of their own.
//!
//! It reads everything it is given through the `Debug` form, which prints every field, also one
//! added later. Two things escape it: a clue that is neither a card nor a large number, and a
//! `Debug` written by hand that leaves something out without saying so. [`twins`] is for those.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;

use poker_unfolded::{
    Action, AwardReason, Blind, Card, Evening, Event, Moment, Seat, StagedDeal, View,
};

use crate::key_hands::{PlayedHand, key_hands};
use crate::support::{SEATS, cards, key_deal, key_table, view};

/// What is wrong with something shown to a member.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Objection {
    /// A card the member may not know.
    Concealed(Card),
    /// A number above every chip count and position in the hand, as a seed or the state of a
    /// generator is.
    LargeNumber(String),
    /// The printed form says that it leaves something out.
    NotAllPrinted,
    /// The view lacks a card the member knows.
    Missing(Card),
    /// The view belongs to another member or to another moment.
    NotTheirs,
}

/// What each member of one hand may know at each of its moments.
pub struct Detector {
    deal: StagedDeal,
    history: Vec<Event>,
    largest_number: u128,
}

impl Detector {
    /// `deal` holds the cards as the test staged them, `history` is the public history, and
    /// `chips` counts every chip at the table.
    pub fn new(deal: StagedDeal, history: Vec<Event>, chips: u32) -> Self {
        let largest_number = u128::from(chips).max(history.len() as u128);
        Detector {
            deal,
            history,
            largest_number,
        }
    }

    pub fn of(hand: &PlayedHand) -> Self {
        let chips = key_table().members.values().map(|m| m.stack).sum();
        Detector::new(hand.deal.clone(), hand.history(), chips)
    }

    /// The member's own cards, once dealt. The rules: "Post blinds before exposing private
    /// cards", and the big blind posts last.
    fn own_cards(&self, seat: Seat, moment: Moment) -> Option<[Card; 2]> {
        let is_big_blind = |event: &Event| match event {
            Event::BlindPosted { blind, .. } => *blind == Blind::Big,
            _ => false,
        };
        let dealt = self.history[..moment.position].iter().any(is_big_blind);
        dealt.then(|| self.deal.private_cards[&seat])
    }

    /// Every card the member may know. Which cards those are comes from the staged deal. The
    /// history says only what has happened, so a card that it holds too early or by mistake is
    /// still objected to.
    pub fn known_cards(&self, seat: Seat, moment: Moment) -> BTreeSet<Card> {
        let mut board = 0;
        let mut still_in: BTreeSet<Seat> = self.deal.private_cards.keys().copied().collect();
        let mut revealed = BTreeSet::new();
        for event in &self.history[..moment.position] {
            match event {
                Event::BoardDealt { .. } => board += if board == 0 { 3 } else { 1 },
                Event::Acted {
                    seat,
                    action: Action::Fold,
                    ..
                } => {
                    still_in.remove(seat);
                }
                // "After betting has finished and the complete board is public, reveal both
                // cards of every remaining contestant together." "Folded cards and an
                // uncontested winner's cards stay private."
                Event::Showdown { .. } if board == 5 && still_in.len() > 1 => {
                    revealed.clone_from(&still_in);
                }
                _ => {}
            }
        }
        let own = self.own_cards(seat, moment).into_iter().flatten();
        let shown = revealed
            .iter()
            .flat_map(|seat| self.deal.private_cards[seat]);
        let board = self.deal.board[..board].iter().copied();
        own.chain(shown).chain(board).collect()
    }

    /// Every concealed value in anything shown to the member at `seat` at `moment`.
    pub fn concealed_in(&self, seat: Seat, moment: Moment, shown: &impl Debug) -> Vec<Objection> {
        let known = self.known_cards(seat, moment);
        let text = format!("{shown:?}");
        let concealed = cards_in(&text).into_iter();
        let concealed = concealed.filter(|card| !known.contains(card));
        let mut objections: Vec<Objection> = concealed.map(Objection::Concealed).collect();

        let numbers = text.split(|c: char| !c.is_ascii_digit());
        let numbers = numbers.filter(|digits| !digits.is_empty());
        let large = numbers.filter(|digits| {
            let number = digits.parse::<u128>();
            number.map_or(true, |number| number > self.largest_number)
        });
        objections.extend(large.map(|digits| Objection::LargeNumber(digits.to_owned())));

        // Rust ends a printed value with ".." when its author leaves fields out.
        let mut after_dots = text.split("..").skip(1);
        if after_dots.any(|rest| rest.trim_start().starts_with(['}', ')', ']'])) {
            objections.push(Objection::NotAllPrinted);
        }
        objections
    }

    /// Everything wrong with `view` as the view of the member at `seat` at `moment`. A view
    /// must also hold every card its member knows, which shows that the reading finds cards.
    pub fn objections(&self, seat: Seat, moment: Moment, view: &View) -> Vec<Objection> {
        let mut objections = self.concealed_in(seat, moment, view);
        let held = cards_in(&format!("{view:?}"));
        let known = self.known_cards(seat, moment).into_iter();
        objections.extend(known.filter(|c| !held.contains(c)).map(Objection::Missing));
        let own = self.own_cards(seat, moment);
        if (view.seat, view.moment, view.private_cards) != (seat, moment, own) {
            objections.push(Objection::NotTheirs);
        }
        objections
    }
}

/// The hand played again over other cards, once for each of [`moved_deals`] that keeps what the
/// member at `seat` may know at `moment`.
///
/// The member may know the same in all of them, so whatever they are shown at that moment must
/// be the same too. That finds a clue in any form, such as a number worked out from the deal,
/// the order of a list or a hand's category.
pub fn twins(hand: &PlayedHand, seat: Seat, moment: Moment) -> Vec<Evening> {
    let known = Detector::of(hand).known_cards(seat, moment);
    let deals = moved_deals(&hand.deal, &known).into_iter();
    deals.map(|deal| hand.replayed_with(&deal)).collect()
}

/// `deal` with other cards: once for each way to move every card outside `known` the same
/// number of places through that part of the deck. So each of them becomes every other card
/// outside `known` once.
pub fn moved_deals(deal: &StagedDeal, known: &BTreeSet<Card>) -> Vec<StagedDeal> {
    let unseen: Vec<Card> = deck().filter(|card| !known.contains(card)).collect();
    let moved = |places: usize| {
        let mut deal = deal.clone();
        let private_cards = deal.private_cards.values_mut().flatten();
        for card in private_cards.chain(&mut deal.board) {
            if let Some(place) = unseen.iter().position(|other| other == card) {
                *card = unseen[(place + places) % unseen.len()];
            }
        }
        deal
    };
    (1..unseen.len()).map(moved).collect()
}

/// The 52 cards.
fn deck() -> impl Iterator<Item = Card> {
    let ranks = "23456789TJQKA".chars();
    let named = ranks.flat_map(|rank| "♣♦♥♠".chars().map(move |suit| format!("{rank}{suit}")));
    named.map(|name| cards::<1>(&name)[0])
}

/// Every card named in `text`: a rank and a suit side by side as Rust prints them, or a card
/// as the answer key writes it.
fn cards_in(text: &str) -> BTreeSet<Card> {
    let printed: BTreeMap<(String, String), Card> = deck()
        .map(|card| {
            (
                (format!("{:?}", card.rank), format!("{:?}", card.suit)),
                card,
            )
        })
        .collect();
    let words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !["", "Card", "rank", "suit"].contains(word))
        .map(str::to_owned)
        .collect();
    let printed = words.windows(2).filter_map(|pair| {
        let named = (pair[0].clone(), pair[1].clone());
        printed.get(&named).copied()
    });

    let letters: Vec<char> = text.chars().collect();
    let written = letters.windows(2).filter_map(|pair| {
        let [rank, suit] = [pair[0], pair[1]];
        let is_card = "23456789TJQKA".contains(rank) && "♣♦♥♠".contains(suit);
        is_card.then(|| cards::<1>(&format!("{rank}{suit}"))[0])
    });
    printed.chain(written).collect()
}

/// Key, "The hand as each member can see it": "Before the simultaneous reveal, every other
/// seat's hole cards remain concealed", and "If A folds instead": "A's and D's cards stay
/// concealed from all other seats through disclosure and subsequent reviews".
#[test]
fn the_detector_objects_to_another_members_view() {
    for hand in key_hands() {
        let detector = Detector::of(&hand);
        let reveal = hand.before_the_reveal().position;
        let folded: Vec<Seat> = hand
            .submissions
            .iter()
            .filter(|submission| submission.action == Action::Fold)
            .map(|submission| submission.seat)
            .collect();
        for moment in hand.moments() {
            for owner in SEATS {
                let view = hand.evening.view_at(owner, moment).unwrap();
                for seat in SEATS.into_iter().filter(|seat| *seat != owner) {
                    let objections = detector.objections(seat, moment, &view);
                    assert!(objections.contains(&Objection::NotTheirs));
                    // The cards are dealt after the two blinds.
                    let concealed = moment.position >= 2
                        && (moment.position <= reveal || folded.contains(&owner));
                    for card in hand.deal.private_cards[&owner] {
                        let found = objections.contains(&Objection::Concealed(card));
                        assert_eq!(found, concealed, "{owner:?}'s {card:?} for {seat:?}");
                    }
                }
            }
        }
    }
}

/// What is planted, the concealed cards it brings in, and how it gets into a view.
type Plant = (&'static str, &'static str, fn(&mut View));

/// The key's staged hand at A's flop decision. The turn, the river, everyone else's cards and
/// the 39 cards that the key leaves unspecified, burn cards among them, are concealed from A.
#[test]
fn the_detector_objects_to_a_planted_card_wherever_a_view_can_hold_one() {
    let hand = &key_hands()[0];
    let detector = Detector::of(hand);
    let moment = hand.submissions[8].decision;
    let clean = hand.evening.view_at(Seat::A, moment).unwrap();
    assert_eq!(detector.objections(Seat::A, moment, &clean), []);

    let plants: [Plant; 7] = [
        ("B's cards, shown at B's place", "6♥ 5♥", |view| {
            view.members.get_mut(&Seat::B).unwrap().revealed_cards = Some(cards("6♥ 5♥"));
        }),
        ("D's folded cards, in the history", "7♣ 2♠", |view| {
            let private_cards = BTreeMap::from([(Seat::D, cards("7♣ 2♠"))]);
            view.history.push(Event::Showdown { private_cards });
        }),
        ("C's card, in words", "8♣", |view| {
            view.members.get_mut(&Seat::C).unwrap().name = "Member C, who holds 8♣".to_owned();
        }),
        (
            "the next cards of the deck, on the board",
            "K♦ 6♠",
            |view| {
                view.board.extend(cards::<2>("K♦ 6♠"));
            },
        ),
        ("a burn card, on the board", "3♦", |view| {
            view.board.extend(cards::<1>("3♦"));
        }),
        ("a burn card, dealt with the flop", "3♦", |view| {
            for event in &mut view.history {
                if let Event::BoardDealt { cards: dealt, .. } = event {
                    dealt.insert(0, cards::<1>("3♦")[0]);
                }
            }
        }),
        ("another card in place of A's own", "Q♥", |view| {
            view.private_cards = Some(cards("A♣ Q♥"));
        }),
    ];
    for (plant, concealed, plant_in) in plants {
        let mut view = clean.clone();
        plant_in(&mut view);
        // The detector lists cards from the lowest rank up.
        let concealed: BTreeSet<Card> = concealed.split(' ').flat_map(cards::<1>).collect();
        let expected: Vec<Objection> = concealed.into_iter().map(Objection::Concealed).collect();
        let found = detector.concealed_in(Seat::A, moment, &view);
        assert_eq!(found, expected, "{plant}");
    }

    let mut without_own = clean;
    without_own.private_cards = None;
    let [ace, nine] = cards("A♣ 9♦");
    let objections = detector.objections(Seat::A, moment, &without_own);
    let expected = [
        Objection::Missing(nine),
        Objection::Missing(ace),
        Objection::NotTheirs,
    ];
    assert_eq!(objections, expected);
}

/// Key, "Settlement": "Folded D's hand is never revealed". D's seven is planted in the last
/// place a view can hold a card: a best five of the settlement.
#[test]
fn the_detector_objects_to_a_folded_card_in_the_settlement() {
    let hand = &key_hands()[0];
    let detector = Detector::of(hand);
    let last = hand.moments().last().unwrap();
    let mut view = view(&hand.evening, Seat::A);
    assert_eq!(detector.objections(Seat::A, last, &view), []);

    let [seven] = cards("7♣");
    let settlement = view.settlement.as_mut().unwrap();
    let reason = &mut settlement.pots[0].awards[0].reason;
    let AwardReason::StrongestBestFive { best_five, .. } = reason else {
        panic!("the side pot went to the strongest best five");
    };
    best_five.cards[4] = seven;
    let objections = detector.objections(Seat::A, last, &view);
    assert_eq!(objections, [Objection::Concealed(seven)]);
}

/// These numbers stand in for a seed, because a staged hand has none. `live_views` plants the real
/// ones of a live hand. A view beside another value stands in for a view with a field that it
/// does not have today.
#[test]
fn the_detector_objects_to_a_planted_seed_and_to_fields_added_later() {
    struct Unprinted;
    impl Debug for Unprinted {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("Unprinted").finish_non_exhaustive()
        }
    }

    let hand = &key_hands()[0];
    let detector = Detector::of(hand);
    let moment = hand.submissions[8].decision;
    let view = hand.evening.view_at(Seat::A, moment).unwrap();
    let found = |shown: &dyn Debug| detector.concealed_in(Seat::A, moment, &shown);
    let large = |number: &str| Objection::LargeNumber(number.to_owned());

    let mut seeded = view.clone();
    seeded.full_increment = 2_862_933_555;
    assert_eq!(found(&seeded), [large("2862933555")]);

    let seed: u64 = 7_046_029_254_386_353_131;
    assert_eq!(found(&(&view, Some(seed))), [large("7046029254386353131")]);
    let state = [seed, 3_141_592_653];
    let both = [large("7046029254386353131"), large("3141592653")];
    assert_eq!(found(&(&view, state)), both);

    // A knows A♥, the first of these three cards of a deck, and neither of the others.
    let order = cards::<3>("A♥ 3♦ K♦");
    let [_, three, king] = order;
    let both = [Objection::Concealed(three), Objection::Concealed(king)];
    assert_eq!(found(&(&view, order)), both);

    assert_eq!(found(&(&view, Unprinted)), [Objection::NotAllPrinted]);
}

/// A twin differs in every card concealed from A, and in none that A knows. The comparison can
/// therefore fail: B's own view of the same moment is another one in every twin.
#[test]
fn twins_differ_in_everything_concealed_and_in_nothing_known() {
    let hand = &key_hands()[0];
    let moment = hand.submissions[8].decision;
    let twins = twins(hand, Seat::A, moment);
    // 52 cards less A's two and the flop leave 47, which can move 1 to 46 places.
    assert_eq!(twins.len(), 46);
    let last = view(&hand.evening, Seat::D);
    for twin in &twins {
        let other = view(twin, Seat::D);
        assert_eq!(other.board[..3], key_deal().board[..3]);
        assert_ne!(other.board[3], last.board[3]);
        assert_ne!(other.board[4], last.board[4]);
        for seat in [Seat::B, Seat::C, Seat::D] {
            let (theirs, others) = (
                hand.evening.view_at(seat, moment).unwrap(),
                twin.view_at(seat, moment).unwrap(),
            );
            let (theirs, others) = (theirs.private_cards.unwrap(), others.private_cards.unwrap());
            assert!(theirs[0] != others[0] && theirs[1] != others[1]);
        }
    }
}
