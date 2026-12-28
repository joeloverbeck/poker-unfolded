//! What help says about cards nobody has shown: the cards that would improve the best five and
//! the holdings a rival could have that beat it. "An unseen ace with queen could beat it" is a
//! possibility, never a statement about anyone's cards.

use poker_unfolded::{
    Action, AwardReason, BettingRound, Card, Category, FirstDifference, HandName, Help, Holding,
    Improvement, Rank, Reason, RivalHand, Seat, StagedDeal, Suit, Unseen,
};

use crate::key_hands::{PlayedHand, a_calls, a_holding, help_on, made, name};
use crate::support::{cards, deck, key_deal, view};

use Category::*;
use Rank::*;

fn any(rank: Rank) -> Unseen {
    Unseen::Rank(rank)
}

fn both(one: Rank, other: Rank) -> Holding {
    Holding::Two(any(one), any(other))
}

/// The hand called `made`, which a rival has with any one of `holdings` and which is not the
/// member's own.
fn rival(category: Category, ranks: &[Rank], holdings: &[Holding]) -> RivalHand {
    let reason = Reason {
        makes: name(category, ranks),
        some_make_more: false,
        first_difference: None,
    };
    RivalHand {
        reason,
        holdings: holdings.to_vec(),
    }
}

/// The same, where some of the holdings make more than that.
fn at_least(mut rival: RivalHand) -> RivalHand {
    rival.reason.some_make_more = true;
    rival
}

/// The same, where that is the member's made hand too, and one of `theirs` beats their `own` card.
fn with_a_higher(theirs: &[Rank], own: Rank, mut rival: RivalHand) -> RivalHand {
    let theirs = theirs.to_vec();
    rival.reason.first_difference = Some(FirstDifference { own, theirs });
    rival
}

/// The hand that any one of `cards` would make if it came next.
fn next(category: Category, ranks: &[Rank], everyone: bool, cards: &[Unseen]) -> Improvement {
    Improvement {
        makes: name(category, ranks),
        cards: cards.to_vec(),
        everyone_can_use: everyone,
    }
}

/// Key, "The hand as each member can see it": "An unseen ace with queen could beat it. A nine
/// could make two pair." The rest of both lists is author-derived from the same board by "High-hand
/// order" in the rules. A♣ A♥ J♠ 9♦ 6♣ loses to three of a kind, to two pair, and to an ace with
/// a side card above the nine. An ace with a nine ties, and so is not listed.
/// With a king or a queen that is above A's jack, and with a ten above A's nine.
/// The last of A's side cards is the six, so every rank between it and the ace that makes no
/// pair is a higher side card.
#[test]
fn on_the_flop_help_names_what_beats_and_what_improves_as_pair_of_aces() {
    let help = help_on(&a_calls(key_deal()), Seat::A, BettingRound::Flop);
    let beaten_by = [
        rival(ThreeOfAKind, &[Ace], &[both(Ace, Ace)]),
        rival(ThreeOfAKind, &[Jack], &[both(Jack, Jack)]),
        rival(ThreeOfAKind, &[Six], &[both(Six, Six)]),
        rival(TwoPair, &[Ace, Jack], &[both(Ace, Jack)]),
        rival(TwoPair, &[Ace, Six], &[both(Ace, Six)]),
        rival(TwoPair, &[Jack, Six], &[both(Jack, Six)]),
        with_a_higher(
            &[King, Queen],
            Jack,
            rival(OnePair, &[Ace], &[both(Ace, King), both(Ace, Queen)]),
        ),
        with_a_higher(&[Ten], Nine, rival(OnePair, &[Ace], &[both(Ace, Ten)])),
    ];
    assert_eq!(made(&help).beaten_by.as_deref(), Some(&beaten_by[..]));

    let side_cards = [King, Queen, Ten, Eight, Seven].map(any);
    let improved_by = [
        next(ThreeOfAKind, &[Ace], false, &[any(Ace)]),
        next(TwoPair, &[Ace, Jack], true, &[any(Jack)]),
        next(TwoPair, &[Ace, Nine], false, &[any(Nine)]),
        next(TwoPair, &[Ace, Six], true, &[any(Six)]),
        next(OnePair, &[Ace], true, &side_cards),
    ];
    assert_eq!(made(&help).improved_by.as_deref(), Some(&improved_by[..]));
}

/// Key, "The hand as each member can see it": "Q and T in a rival's hand could now make a
/// straight. A nine could still make two pair." The rest is author-derived as on the flop, now
/// against A♣ A♥ K♦ J♠ 9♦: a queen beside the ace is above A's jack, and a ten above A's nine.
#[test]
fn on_the_turn_a_queen_with_a_ten_beats_a_and_a_nine_still_improves() {
    let help = help_on(&a_calls(key_deal()), Seat::A, BettingRound::Turn);
    let beaten_by = [
        rival(Straight, &[Ace], &[both(Queen, Ten)]),
        rival(ThreeOfAKind, &[Ace], &[both(Ace, Ace)]),
        rival(ThreeOfAKind, &[King], &[both(King, King)]),
        rival(ThreeOfAKind, &[Jack], &[both(Jack, Jack)]),
        rival(ThreeOfAKind, &[Six], &[both(Six, Six)]),
        rival(TwoPair, &[Ace, King], &[both(Ace, King)]),
        rival(TwoPair, &[Ace, Jack], &[both(Ace, Jack)]),
        rival(TwoPair, &[Ace, Six], &[both(Ace, Six)]),
        rival(TwoPair, &[King, Jack], &[both(King, Jack)]),
        rival(TwoPair, &[King, Six], &[both(King, Six)]),
        rival(TwoPair, &[Jack, Six], &[both(Jack, Six)]),
        with_a_higher(&[Queen], Jack, rival(OnePair, &[Ace], &[both(Ace, Queen)])),
        with_a_higher(&[Ten], Nine, rival(OnePair, &[Ace], &[both(Ace, Ten)])),
    ];
    assert_eq!(made(&help).beaten_by.as_deref(), Some(&beaten_by[..]));

    let improved_by = [
        next(ThreeOfAKind, &[Ace], false, &[any(Ace)]),
        next(TwoPair, &[Ace, King], true, &[any(King)]),
        next(TwoPair, &[Ace, Jack], true, &[any(Jack)]),
        next(TwoPair, &[Ace, Nine], false, &[any(Nine)]),
        next(TwoPair, &[Ace, Six], true, &[any(Six)]),
        next(OnePair, &[Ace], true, &[any(Queen), any(Ten)]),
    ];
    assert_eq!(made(&help).improved_by.as_deref(), Some(&improved_by[..]));
}

/// Key, "The hand as each member can see it": "A six in a rival's hand gives at least three
/// sixes. The river is final." The rest is author-derived against A♣ A♥ 6♣ 6♠ K♦: a six with an
/// ace, a king or a jack makes a full house, and a king with a jack makes a lower two pair.
#[test]
fn on_the_river_a_six_beats_a_and_nothing_is_said_of_future_cards() {
    let help = help_on(&a_calls(key_deal()), Seat::A, BettingRound::River);
    let beaten_by = [
        rival(FourOfAKind, &[Six], &[both(Six, Six)]),
        rival(FullHouse, &[Ace, Six], &[both(Ace, Ace)]),
        rival(FullHouse, &[King, Six], &[both(King, King)]),
        rival(FullHouse, &[Jack, Six], &[both(Jack, Jack)]),
        rival(FullHouse, &[Six, Ace], &[both(Ace, Six)]),
        rival(FullHouse, &[Six, King], &[both(King, Six)]),
        rival(FullHouse, &[Six, Jack], &[both(Jack, Six)]),
        rival(Straight, &[Ace], &[both(Queen, Ten)]),
        at_least(rival(ThreeOfAKind, &[Six], &[Holding::One(any(Six))])),
        rival(TwoPair, &[Ace, King], &[both(Ace, King)]),
        rival(TwoPair, &[Ace, Jack], &[both(Ace, Jack)]),
    ];
    assert_eq!(made(&help).beaten_by.as_deref(), Some(&beaten_by[..]));
    assert_eq!(made(&help).improved_by, None);
}

/// Author-derived from "Five cards of one suit". A♥ 9♥ on K♥ 4♥ 7♠: any heart makes a flush.
/// A card is named by its rank or its suit alone when that is all that matters.
#[test]
fn a_suit_is_named_when_it_is_what_improves_the_hand() {
    let help = help_on(
        &a_holding("A♥ 9♥", "K♥ 4♥ 7♠ 2♣ 2♦"),
        Seat::A,
        BettingRound::Flop,
    );
    let side_cards = [Queen, Jack, Ten, Eight, Six, Five].map(any);
    let improved_by = [
        next(Flush, &[Ace], false, &[Unseen::Suit(Suit::Hearts)]),
        next(OnePair, &[Ace], false, &[any(Ace)]),
        next(OnePair, &[King], true, &[any(King)]),
        next(OnePair, &[Nine], false, &[any(Nine)]),
        next(OnePair, &[Seven], true, &[any(Seven)]),
        next(OnePair, &[Four], true, &[any(Four)]),
        next(HighCard, &[Ace], true, &side_cards),
    ];
    assert_eq!(made(&help).improved_by.as_deref(), Some(&improved_by[..]));
}

/// Author-derived from "Flush: Five cards of one suit; compare all five ranks descending", on
/// boards with three and four hearts.
#[test]
fn a_rivals_holding_is_named_by_suit_or_by_card_only_where_that_matters() {
    let hearts = Unseen::Suit(Suit::Hearts);
    let beaten_by = |own: &str, board: &str, round| {
        let help = help_on(&a_holding(own, board), Seat::A, round);
        made(&help).beaten_by.clone().unwrap()
    };

    // Two hearts beat a pair of kings, whichever they are, and the ace of hearts makes an
    // ace-high flush.
    let expected = [
        at_least(rival(Flush, &[King], &[Holding::Two(hearts, hearts)])),
        rival(ThreeOfAKind, &[King], &[both(King, King)]),
        rival(ThreeOfAKind, &[Eight], &[both(Eight, Eight)]),
        rival(ThreeOfAKind, &[Three], &[both(Three, Three)]),
        rival(TwoPair, &[King, Eight], &[both(King, Eight)]),
        rival(TwoPair, &[King, Three], &[both(King, Three)]),
        rival(TwoPair, &[Eight, Three], &[both(Eight, Three)]),
        rival(OnePair, &[Ace], &[both(Ace, Ace)]),
    ];
    let board = "K♥ 8♥ 3♥ 2♥ 9♣";
    assert_eq!(beaten_by("A♣ K♣", board, BettingRound::Flop), expected);

    // Against a flush with the queen, only the ace of hearts with another heart will do.
    let [ace] = cards("A♥");
    let ace_and_heart = Holding::Two(Unseen::Card(ace), hearts);
    let expected = [rival(Flush, &[Ace], &[ace_and_heart])];
    assert_eq!(beaten_by("Q♥ 5♥", board, BettingRound::Flop), expected);

    // With four hearts on the board one heart is enough, beside whatever other card.
    let with_a_pair = beaten_by("A♣ A♦", board, BettingRound::Turn);
    let a_heart = at_least(rival(Flush, &[King], &[Holding::One(hearts)]));
    assert_eq!(with_a_pair[0], a_heart);
    let trips = with_a_pair
        .iter()
        .filter(|r| r.reason.makes.category == ThreeOfAKind);
    assert_eq!(trips.count(), 4);

    // Against a flush with the nine, one heart is enough only above the nine. Below the ace the
    // flush is king-high like A's own, unless the other card is the ace of hearts.
    let higher = cards::<4>("A♥ Q♥ J♥ T♥").map(|card| Holding::One(Unseen::Card(card)));
    let expected = [
        rival(Flush, &[Ace], &higher[..1]),
        at_least(with_a_higher(
            &[Queen, Jack, Ten],
            Nine,
            rival(Flush, &[King], &higher[1..]),
        )),
    ];
    assert_eq!(beaten_by("9♥ 4♣", board, BettingRound::Turn), expected);
}

/// Author-derived: "ace-high is royal flush", the strongest hand there is.
#[test]
fn nothing_beats_or_improves_the_strongest_hand() {
    let hand = a_holding("A♠ K♠", "Q♠ J♠ T♠ 2♦ 3♦");
    let help = help_on(&hand, Seat::A, BettingRound::Flop);
    assert_eq!(made(&help).improved_by, Some(vec![]));
    assert_eq!(made(&help).beaten_by, Some(vec![]));
}

/// "Once the river arrives, stop proposing future draws", and the play foundation's "An unshown
/// hand stays unshown". After the reveal every rival in the hand has shown, so no holding is left
/// to guess at. The same is true once everyone else has folded, and then no card is still to come.
#[test]
fn possibilities_stop_when_nothing_is_left_open() {
    let hand = a_calls(key_deal());
    for moment in hand.moments() {
        let help = Help::of(&hand.evening.view_at(Seat::A, moment).unwrap());
        let Some(made) = help.made_hand else { continue };
        let view = hand.evening.view_at(Seat::A, moment).unwrap();
        assert_eq!(made.improved_by.is_some(), view.board.len() < 5);
        let revealed = moment > hand.before_the_reveal();
        assert_eq!(made.beaten_by.is_some(), !revealed);
    }

    let folded_to_a = PlayedHand::new(
        key_deal(),
        &[
            (Seat::C, Action::Fold),
            (Seat::D, Action::Call),
            (Seat::A, Action::Call),
            (Seat::B, Action::Check),
            (Seat::A, Action::Bet { to: 20 }),
            (Seat::B, Action::Fold),
            (Seat::D, Action::Fold),
        ],
    );
    let help = Help::of(&view(&folded_to_a.evening, Seat::A));
    assert_eq!(made(&help).best_five.name(), name(OnePair, &[Ace]));
    assert_eq!(made(&help).improved_by, None);
    assert_eq!(made(&help).beaten_by, None);
}

/// Whether `named` covers `card`, read from the words of the type alone.
fn covers(named: Unseen, card: Card) -> bool {
    match named {
        Unseen::Rank(rank) => card.rank == rank,
        Unseen::Suit(suit) => card.suit == suit,
        Unseen::Card(this) => card == this,
    }
}

fn held_by(holding: Holding, [one, other]: [Card; 2]) -> bool {
    match holding {
        Holding::One(named) => covers(named, one) || covers(named, other),
        Holding::Two(a, b) => {
            covers(a, one) && covers(b, other) || covers(a, other) && covers(b, one)
        }
    }
}

/// The deals of the two tests below: A's cards and the board. The first is the key's. The
/// others bring flushes, straights, straight flushes and pairs on the board into play.
const DEALS: [(&str, &str); 5] = [
    ("A♣ 9♦", "A♥ J♠ 6♣ K♦ 6♠"),
    ("9♥ 4♣", "K♥ 8♥ 3♥ 7♥ 8♣"),
    ("Q♥ 5♥", "T♥ 9♥ 8♥ 8♠ 2♦"),
    ("7♣ 2♠", "9♠ 6♠ 5♦ 4♠ 9♦"),
    ("T♦ T♠", "Q♣ T♣ 9♦ Q♦ J♣"),
];

fn unseen(own: [Card; 2], board: &[Card]) -> Vec<Card> {
    let known = |card: &Card| own.contains(card) || board.contains(card);
    deck().filter(|card| !known(card)).collect()
}

/// Help's list against the game's own showdowns, for every holding C could have at the river.
/// This checks that two parts of the game agree. What each hand is worth is checked elsewhere,
/// against the key and the rules.
#[test]
fn a_holding_is_listed_exactly_when_it_would_win_the_showdown() {
    for (own, board) in DEALS {
        let hand = a_holding(own, board);
        let help = help_on(&hand, Seat::A, BettingRound::River);
        let beaten_by = made(&help).beaten_by.clone().unwrap();
        let unseen = unseen(cards(own), &cards::<5>(board));
        for (place, one) in unseen.iter().enumerate() {
            for other in &unseen[place + 1..] {
                let theirs = [*one, *other];
                let mut spare = unseen.iter().filter(|card| !theirs.contains(card));
                let mut two = || [*spare.next().unwrap(), *spare.next().unwrap()];
                let mut deal: StagedDeal = hand.deal.clone();
                deal.private_cards.insert(Seat::B, two());
                deal.private_cards.insert(Seat::C, theirs);
                deal.private_cards.insert(Seat::D, two());
                let shown = a_calls(deal);

                // The side pot is settled first. It is between A and C alone.
                let settlement = view(&shown.evening, Seat::A).settlement.unwrap();
                let [side_pot, _main_pot] = &settlement.pots[..] else {
                    panic!("there are two pots");
                };
                let AwardReason::StrongestBestFive { best_five, against } =
                    &side_pot.awards[0].reason
                else {
                    panic!("A and C compare their cards");
                };
                let [other] = against[..] else {
                    panic!("A and C are alone");
                };
                let to_c = side_pot.awards[0].seat == Seat::C;
                let c_wins = to_c && other.first_difference.is_some();
                let listed: Vec<&HandName> = beaten_by
                    .iter()
                    .filter(|rival| rival.holdings.iter().any(|h| held_by(*h, theirs)))
                    .map(|rival| &rival.reason.makes)
                    .collect();
                assert_eq!(!listed.is_empty(), c_wins, "{theirs:?} against {own}");
                // The strongest group that names the holding says what it makes.
                if let Some(strongest) = listed.first() {
                    assert_eq!(
                        strongest.category, best_five.category,
                        "{theirs:?} against {own}"
                    );
                }
            }
        }
    }
}

/// Help's list against the game's own best fives, for every card that could come on the turn. A
/// card is listed exactly when the best five it gives is stronger by "compare the listed ranks in
/// order". This too checks only that two parts of the game agree.
#[test]
fn a_card_is_listed_exactly_when_it_would_improve_the_best_five() {
    for (own, board) in DEALS {
        let hand = a_holding(own, board);
        let flop = &hand.deal.board[..3];
        let help = help_on(&hand, Seat::A, BettingRound::Flop);
        let improved_by = made(&help).improved_by.clone().unwrap();
        let strength = |help: &Help| {
            let five = made(help).best_five;
            (five.category, five.cards.map(|card| card.rank))
        };
        for card in unseen(cards(own), flop) {
            let mut others = unseen(cards(own), flop).into_iter();
            let river = others.find(|other| *other != card).unwrap();
            let text = |card: &Card| written(*card);
            let mut dealt: Vec<String> = flop.iter().map(text).collect();
            dealt.extend([text(&card), text(&river)]);
            let after = help_on(
                &a_holding(own, &dealt.join(" ")),
                Seat::A,
                BettingRound::Turn,
            );
            let listed: Vec<&Improvement> = improved_by
                .iter()
                .filter(|better| better.cards.iter().any(|named| covers(*named, card)))
                .collect();
            let better = strength(&after) > strength(&help);
            assert_eq!(!listed.is_empty(), better, "{card:?} with {own}");
            if let Some(strongest) = listed.first() {
                assert_eq!(
                    strongest.makes.category,
                    strength(&after).0,
                    "{card:?} with {own}"
                );
            }
        }
    }
}

/// The card as the answer key writes it.
fn written(card: Card) -> String {
    let rank = "23456789TJQKA".chars().nth(card.rank as usize).unwrap();
    let suit = "♣♦♥♠".chars().nth(card.suit as usize).unwrap();
    format!("{rank}{suit}")
}

/// "An unseen ace": no name stands for a card the member already knows, and none stands for
/// nothing.
#[test]
fn every_name_stands_for_a_card_that_is_unseen() {
    for (own, board) in DEALS {
        for round in [BettingRound::Flop, BettingRound::Turn, BettingRound::River] {
            let hand = a_holding(own, board);
            let help = help_on(&hand, Seat::A, round);
            let dealt = match round {
                BettingRound::Flop => 3,
                BettingRound::Turn => 4,
                _ => 5,
            };
            let unseen = unseen(cards(own), &hand.deal.board[..dealt]);
            let mut named: Vec<Unseen> = Vec::new();
            let beaten_by = made(&help).beaten_by.iter().flatten();
            let threats = made(&help).threat_kinds.iter().flatten();
            let threats = threats.flat_map(|threat| &threat.holdings);
            let holdings = beaten_by.map(|rival| &rival.holdings);
            for holdings in holdings.chain(threats.map(|it| &it.holdings)) {
                assert!(!holdings.is_empty());
                for holding in holdings {
                    match holding {
                        Holding::One(one) => named.push(*one),
                        Holding::Two(one, other) => named.extend([*one, *other]),
                    }
                }
            }
            for better in made(&help).improved_by.iter().flatten() {
                assert!(!better.cards.is_empty());
                named.extend(&better.cards);
            }
            let next_cards = made(&help).next_cards.iter();
            let examples = next_cards.flat_map(|next| next.lead.iter().chain(&next.others));
            for example in examples {
                named.push(example.card);
                for against in &example.dangers {
                    match against.holding {
                        Holding::One(one) => named.push(one),
                        Holding::Two(one, other) => named.extend([one, other]),
                    }
                }
            }
            for name in named {
                let stands_for = unseen.iter().find(|card| covers(name, **card));
                assert!(stands_for.is_some(), "{name:?}");
            }
        }
    }
}
