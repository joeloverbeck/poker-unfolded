//! What help says the next card could do: the card that hurts the member most, the card that helps
//! most, and every danger that the first of them is chosen from.
//!
//! Which cards are chosen is issue #134's, but for the order of what hurts. That is issue #216's: "The
//! next card that hurts most is the widest one: a whole suit before a rank, and a rank before one exact
//! card. Among equals the order is as today: the highest row, the strongest made hand, the lowest card."
//! What each hand makes is author-derived from "High-hand order" in the rules, by hand and before the
//! program ran.

use poker_unfolded::{
    BettingRound, But, Card, Category, Danger, FirstDifference, Help, Holding, HoldingsThatBeat,
    NextCard, NextCardHelps, NextExample, Rank, Seat, Suit, ThreatKind, Unseen,
};

use crate::key_hands::{a_calls, a_folds, a_holding, help_on, key_deals, made, name};
use crate::support::{cards, key_deal};

use BettingRound::{Flop, River, Turn};
use Category::*;
use Rank::*;

fn card(written: &str) -> Card {
    let [card] = cards(written);
    card
}

fn one(rank: Rank) -> Holding {
    Holding::One(Unseen::Rank(rank))
}

fn both(one: Rank, other: Rank) -> Holding {
    Holding::Two(Unseen::Rank(one), Unseen::Rank(other))
}

fn two_of(suit: Suit) -> Holding {
    Holding::Two(Unseen::Suit(suit), Unseen::Suit(suit))
}

/// Next cards by their name, those that it stands for, and the unseen ones that it leaves out.
fn next<const N: usize, const M: usize>(name: Unseen, meant: &str, left_out: &str) -> NextCard {
    NextCard {
        name,
        cards: cards::<N>(meant).to_vec(),
        left_out: cards::<M>(left_out).to_vec(),
    }
}

/// A rival's made hand that is not the member's own, and the holdings that would make it.
fn threat(category: Category, ranks: &[Rank], holdings: &[Holding]) -> ThreatKind {
    ThreatKind {
        makes: name(category, ranks),
        some_make_more: false,
        holdings: vec![HoldingsThatBeat {
            first_difference: None,
            holdings: holdings.to_vec(),
        }],
    }
}

/// The two cards that help shows while A holds `own` on the board as `round` leaves it.
fn shown(own: &str, board: &str, round: BettingRound) -> Vec<NextExample> {
    let help = help_on(&a_holding(own, board), Seat::A, round);
    let shown = made(&help).next_cards.clone();
    shown.expect("a card is still to come")
}

fn dangers(help: &Help) -> &[Danger] {
    let dangers = made(help).dangers.as_deref();
    dangers.expect("a card is still to come")
}

/// The card that hurts most and the card that helps most, where there is one, whichever is on top.
fn hurts_and_helps(shown: Vec<NextExample>) -> (Option<Danger>, Option<NextCardHelps>) {
    let (mut hurts, mut helps) = (None, None);
    for example in shown {
        let before = match example {
            NextExample::Hurts(it) => hurts.replace(it).is_some(),
            NextExample::Helps(it) => helps.replace(it).is_some(),
        };
        assert!(!before, "one of each at most");
    }
    (hurts, helps)
}

/// The ticket's first case. A A K J 9 on A♥ J♠ 6♣ K♦. No suit is there twice, so no flush can come. A
/// rival who does not beat A now has no pair, or one below the aces, or aces with a lower side card: no
/// river gives them a full house. A ten or a queen makes A K Q J 10 for whoever has the other, and the
/// ten is the lower. An ace makes A's pair three aces, which stands above two pair. Two aces and a king
/// or a jack beat A now already, and a queen and a ten too.
#[test]
fn a_ten_hurts_a_pair_of_aces_most_and_an_ace_helps_it_most() {
    assert_eq!(
        shown("A♣ 9♦", "A♥ J♠ 6♣ K♦ 4♠", Turn),
        [
            NextExample::Hurts(Danger {
                next: next::<4, 0>(Unseen::Rank(Ten), "T♣ T♦ T♥ T♠", ""),
                threat: threat(Straight, &[Ace], &[one(Queen)]),
                own: OnePair,
                above: None,
            }),
            NextExample::Helps(NextCardHelps {
                next: next::<2, 0>(Unseen::Rank(Ace), "A♦ A♠", ""),
                makes: name(ThreeOfAKind, &[Ace]),
                everyone_can_use: false,
                but: None,
            }),
        ]
    );
}

/// The ticket's second case. 10♠ 3♠ on 10♦ 8♠ 2♠ have four spades. Any other spade makes five, and
/// two rival spades with an ace, a king, a queen or a jack a higher five, whichever comes. That is the
/// highest row a danger leads to, because sets and two pair beat A now already, and the "but" says it.
/// The next row is a straight: a nine makes Q J 10 9 8 for a queen and a jack, a jack the same for a
/// queen and a nine and a queen for a jack and a nine, and the nine is the lowest. With the nine of
/// spades A has a flush, which no straight beats.
#[test]
fn any_spade_helps_most_but_could_give_a_rival_a_higher_flush() {
    let spades = Unseen::Suit(Suit::Spades);
    let above_the_ten = ["A♠", "K♠", "Q♠", "J♠"];
    let above_the_ten = above_the_ten.map(|it| Holding::Two(Unseen::Card(card(it)), spades));
    let any_spade = next::<9, 0>(spades, "4♠ 5♠ 6♠ 7♠ 9♠ J♠ Q♠ K♠ A♠", "");
    let higher_flush = Danger {
        next: any_spade.clone(),
        threat: threat(Flush, &[], &above_the_ten),
        own: Flush,
        above: Some(card("T♠")),
    };
    assert_eq!(
        shown("T♠ 3♠", "T♦ 8♠ 2♠ K♥ 5♦", Flop),
        [
            NextExample::Helps(NextCardHelps {
                next: any_spade,
                makes: name(Flush, &[]),
                everyone_can_use: false,
                but: Some(But::Danger(higher_flush)),
            }),
            NextExample::Hurts(Danger {
                next: next::<3, 1>(Unseen::Rank(Nine), "9♣ 9♦ 9♥", "9♠"),
                threat: threat(Straight, &[Queen], &[both(Queen, Jack)]),
                own: OnePair,
                above: None,
            }),
        ]
    );
}

/// The ticket's third case. 8♦ 9♦ on 8♠ A♥ 3♣ A♦ are aces and eights. Two aces are four of them now
/// and one ace three, so no river makes a danger of either. Two sevens have aces and sevens, behind A,
/// and with a third seven a full house. Two of a lower rank make a lower one, and two nines are ahead
/// already. An eight gives A eights full of aces. An ace would give A aces full of eights, which is
/// higher, but the board alone has all three aces, so everyone could use it.
#[test]
fn a_card_that_only_you_can_use_comes_before_a_stronger_one_for_everyone() {
    assert_eq!(
        shown("8♦ 9♦", "8♠ A♥ 3♣ A♦ 2♠", Turn),
        [
            NextExample::Hurts(Danger {
                next: next::<4, 0>(Unseen::Rank(Seven), "7♣ 7♦ 7♥ 7♠", ""),
                threat: threat(FullHouse, &[Seven, Ace], &[both(Seven, Seven)]),
                own: TwoPair,
                above: None,
            }),
            NextExample::Helps(NextCardHelps {
                next: next::<2, 0>(Unseen::Rank(Eight), "8♣ 8♥", ""),
                makes: name(FullHouse, &[Eight, Ace]),
                everyone_can_use: false,
                but: None,
            }),
        ]
    );
}

/// The ticket's fourth case. 10♣ 8♦ on 10♥ 3♥ J♠ lose to two hearts whichever heart comes, also when
/// it is the eight, which gives A two pair. "The widest card comes before the strongest flush, or this
/// would say the ace of hearts." A ten is A's third.
#[test]
fn a_whole_suit_comes_before_the_card_of_the_strongest_flush() {
    let any_heart = next::<11, 0>(
        Unseen::Suit(Suit::Hearts),
        "2♥ 4♥ 5♥ 6♥ 7♥ 8♥ 9♥ J♥ Q♥ K♥ A♥",
        "",
    );
    let hurts = Danger {
        next: any_heart,
        threat: threat(Flush, &[], &[two_of(Suit::Hearts)]),
        own: OnePair,
        above: None,
    };
    let helps = |tens: &str| NextCardHelps {
        next: next::<2, 0>(Unseen::Rank(Ten), tens, ""),
        makes: name(ThreeOfAKind, &[Ten]),
        everyone_can_use: false,
        but: None,
    };
    assert_eq!(
        shown("T♣ 8♦", "T♥ 3♥ J♠ 2♦ 2♠", Flop),
        [
            NextExample::Hurts(hurts),
            NextExample::Helps(helps("T♦ T♠"))
        ]
    );
    // With 3♥ and J♥ on the board, the ten of hearts is one of the tens that help. "The line names
    // those cards, unless the other plate already shows them", and any heart does.
    let (hurts, same) = hurts_and_helps(shown("T♣ 8♦", "T♠ 3♥ J♥ 2♦ 2♠", Flop));
    let hurts = hurts.expect("a danger");
    assert_eq!(hurts.next.name, Unseen::Suit(Suit::Hearts));
    assert!(hurts.next.cards.contains(&card("T♥")));
    assert_eq!(same, Some(helps("T♦ T♥")));
}

/// The ticket's fifth case, "A danger is stated by itself". A♦ 2♣ on 10♣ Q♥ 4♣ is ace high. Two clubs
/// beat it with any club, whatever that club gives A. An ace gives A a pair, and whoever has a king and
/// a jack, king high now, A K Q J 10. With the ace of clubs, those two of clubs would be a flush.
#[test]
fn a_danger_says_nothing_of_what_the_card_gives_you() {
    let straight = Danger {
        next: next::<3, 0>(Unseen::Rank(Ace), "A♣ A♥ A♠", ""),
        threat: ThreatKind {
            some_make_more: true,
            ..threat(Straight, &[Ace], &[both(King, Jack)])
        },
        own: OnePair,
        above: None,
    };
    let any_club = "3♣ 5♣ 6♣ 7♣ 8♣ 9♣ J♣ Q♣ K♣ A♣";
    assert_eq!(
        shown("A♦ 2♣", "T♣ Q♥ 4♣ 9♠ 9♥", Flop),
        [
            NextExample::Hurts(Danger {
                next: next::<10, 0>(Unseen::Suit(Suit::Clubs), any_club, ""),
                threat: threat(Flush, &[], &[two_of(Suit::Clubs)]),
                own: HighCard,
                above: None,
            }),
            NextExample::Helps(NextCardHelps {
                next: next::<3, 0>(Unseen::Rank(Ace), "A♣ A♥ A♠", ""),
                makes: name(OnePair, &[Ace]),
                everyone_can_use: false,
                but: Some(But::Danger(straight)),
            }),
        ]
    );
}

/// The ticket's sixth case. 3♠ 10♥ on 9♣ 8♥ 5♣ A♥ is ace high. Two hearts make an ace-high flush with
/// any heart and two clubs a lower one with any club, so the hearts come first. Six and seven of clubs
/// could make a straight flush, but they are a straight now. A ten gives A a pair, and of the three tens
/// only that of clubs lets anybody win who does not now: a seven with a jack, a queen or a six is ahead
/// already.
#[test]
fn a_but_that_is_true_of_one_card_names_that_card() {
    let but = But::Cards {
        cards: vec![card("T♣")],
        every: false,
        makes: Some(Flush),
    };
    let (hurts, helps) = hurts_and_helps(shown("3♠ T♥", "9♣ 8♥ 5♣ A♥ 2♦", Turn));
    assert_eq!(
        helps,
        Some(NextCardHelps {
            next: next::<3, 0>(Unseen::Rank(Ten), "T♣ T♦ T♠", ""),
            makes: name(OnePair, &[Ten]),
            everyone_can_use: false,
            but: Some(but),
        })
    );
    let hurts = hurts.expect("a danger");
    assert_eq!(hurts.next.name, Unseen::Suit(Suit::Hearts));
    assert_eq!(hurts.next.left_out, []);
    assert_eq!(hurts.threat, threat(Flush, &[], &[two_of(Suit::Hearts)]));
}

/// "A card is named as widely as what the plate says is true of every unseen card it covers." 3♥ 2♥ on
/// A♠ K♣ 10♣ ties with a three and a two, and loses to all others. So of any two clubs only 3♣ 2♣ could
/// win that do not beat A now, and neither of those cards can then come. With the 2♣ on the board two clubs
/// are a flush all the same, and any club is true. With Q♣ or A♣ some of them make a straight flush.
///
/// 8♣ Q♣ on 10♣ 5♣ K♦ 8♦ is a pair of eights and has a queen-high flush with any club. After the A♣ only the
/// king beats it, and a king is ahead of the eights already. The K♣ and the A♣ still beat a queen after any
/// club. What that does to the gold plate stands on the plum one, so it has no "but".
#[test]
fn a_suit_is_named_whole_where_it_only_helps_those_who_are_ahead_already() {
    let (hurts, _) = hurts_and_helps(shown("3♥ 2♥", "A♠ K♣ T♣ 7♦ 8♦", Flop));
    let clubs = "2♣ 3♣ 4♣ 5♣ 6♣ 7♣ 8♣ 9♣ J♣ Q♣ A♣";
    assert_eq!(
        hurts,
        Some(Danger {
            next: next::<11, 0>(Unseen::Suit(Suit::Clubs), clubs, ""),
            threat: ThreatKind {
                some_make_more: true,
                ..threat(Flush, &[], &[two_of(Suit::Clubs)])
            },
            own: HighCard,
            above: None,
        })
    );

    let (hurts, helps) = hurts_and_helps(shown("8♣ Q♣", "T♣ 5♣ K♦ 8♦ 2♥", Turn));
    let clubs = "2♣ 3♣ 4♣ 6♣ 7♣ 9♣ J♣ K♣ A♣";
    let with = |one| Holding::Two(Unseen::Card(card(one)), Unseen::Suit(Suit::Clubs));
    assert_eq!(
        hurts,
        Some(Danger {
            next: next::<9, 0>(Unseen::Suit(Suit::Clubs), clubs, ""),
            threat: threat(Flush, &[], &[with("A♣"), with("K♣")]),
            own: Flush,
            above: Some(card("Q♣")),
        })
    );
    assert_eq!(helps.expect("any club helps").but, None);
}

/// The ticket's seventh case. 9♠ 8♦ on 7♣ 6♥ 5♠ is a nine-high straight. Three sevens, sixes or fives
/// lose to it, and a fourth would not. A ten makes 10 9 8 7 6, and nobody can have a higher one: that
/// takes a jack and a nine and an eight, or six cards.
#[test]
fn a_card_can_help_within_your_own_row() {
    assert_eq!(
        shown("9♠ 8♦", "7♣ 6♥ 5♠ 2♦ 2♥", Flop),
        [
            NextExample::Hurts(Danger {
                next: next::<3, 0>(Unseen::Rank(Seven), "7♦ 7♥ 7♠", ""),
                threat: threat(FourOfAKind, &[Seven], &[both(Seven, Seven)]),
                own: Straight,
                above: None,
            }),
            NextExample::Helps(NextCardHelps {
                next: next::<4, 0>(Unseen::Rank(Ten), "T♣ T♦ T♥ T♠", ""),
                makes: name(Straight, &[Ten]),
                everyone_can_use: false,
                but: None,
            }),
        ]
    );
}

/// The ticket's last case: nothing improves an ace-high straight flush, and nothing beats it.
#[test]
fn no_next_card_does_anything_to_a_royal_flush() {
    let help = help_on(&a_holding("A♠ K♠", "Q♠ J♠ T♠ 3♦ 2♣"), Seat::A, Flop);
    assert_eq!(made(&help).next_cards, Some(vec![]));
    assert_eq!(dangers(&help), []);
}

/// "A rank before one exact card." 10♠ 9♠ on 8♠ 7♠ 2♦ is ten high. The four of spades would give the six
/// and five of spades a straight flush, the highest row, but it is one exact card. Whoever has two spades
/// with one above the ten beats A now already, and two lower ones never do. Of the ranks a nine makes 10 9
/// 8 7 6 for a ten and a six, the highest straight that is a danger: a jack and a ten beat A now already.
/// What helps is still chosen by the row first: the jack of spades makes J 10 9 8 7 of spades.
#[test]
fn a_rank_hurts_more_than_the_card_of_a_straight_flush() {
    assert_eq!(
        shown("T♠ 9♠", "8♠ 7♠ 2♦ K♥ K♣", Flop),
        [
            NextExample::Helps(NextCardHelps {
                next: next::<1, 0>(Unseen::Card(card("J♠")), "J♠", ""),
                makes: name(StraightFlush, &[Jack]),
                everyone_can_use: false,
                but: None,
            }),
            NextExample::Hurts(Danger {
                next: next::<3, 0>(Unseen::Rank(Nine), "9♣ 9♦ 9♥", ""),
                threat: threat(Straight, &[Ten], &[both(Ten, Six)]),
                own: OnePair,
                above: None,
            }),
        ]
    );
}

/// The ticket's last hand. K♠ 6♠ on 8♥ J♥ A♠ is ace high. "Hurts most: any heart, for two hearts. Today
/// it is the nine of hearts alone, for a straight flush." The list has that danger too, after the hearts
/// and after every rank.
#[test]
fn any_heart_hurts_more_than_the_nine_of_hearts() {
    let help = help_on(&a_holding("K♠ 6♠", "8♥ J♥ A♠ 2♦ 2♣"), Seat::A, Flop);
    let hearts = "2♥ 3♥ 4♥ 5♥ 6♥ 7♥ 9♥ T♥ Q♥ K♥ A♥";
    let (hurts, _) = hurts_and_helps(made(&help).next_cards.clone().expect("a card to come"));
    let hurts = hurts.expect("a danger");
    assert_eq!(
        hurts.next,
        next::<11, 0>(Unseen::Suit(Suit::Hearts), hearts, "")
    );
    assert_eq!(hurts.threat.makes, name(Flush, &[]));
    assert_eq!(
        hurts.threat.holdings,
        [HoldingsThatBeat {
            first_difference: None,
            holdings: vec![two_of(Suit::Hearts)],
        }]
    );
    assert_eq!(dangers(&help)[0], hurts);
    let width = |danger: &Danger| match danger.next.name {
        Unseen::Suit(_) => 0,
        Unseen::Rank(_) => 1,
        Unseen::Card(_) => 2,
    };
    assert!(dangers(&help).is_sorted_by_key(width));
    let nine = dangers(&help)
        .iter()
        .find(|it| it.next.name == Unseen::Card(card("9♥")));
    let nine = nine.expect("the nine of hearts is a danger all the same");
    assert_eq!(nine.threat.makes.category, StraightFlush);
}

/// 8♥ 7♥ on K♥ 9♥ 4♥ are a flush, K 9 8 7 4. A heart above the four comes in for it, and the three and
/// the two do not. Whichever heart comes, one rival heart above the eight is enough for a higher flush:
/// two hearts of which one is above it win now already. "It leaves out what the but line already says",
/// so the danger shown is another: three kings lose to a flush, and four do not. The hearts give A no
/// pair, so no king helps.
#[test]
fn a_flush_can_rise_and_a_higher_heart_would_still_beat_it() {
    let hearts = Unseen::Suit(Suit::Hearts);
    let above_the_eight = ["A♥", "Q♥", "J♥", "T♥"];
    let above_the_eight = above_the_eight.map(|it| Holding::One(Unseen::Card(card(it))));
    // A queen and a jack of hearts make K Q J 10 9 with the ten.
    let at_least_a_flush = ThreatKind {
        some_make_more: true,
        ..threat(Flush, &[], &above_the_eight)
    };
    let higher_flush = Danger {
        next: next::<8, 0>(hearts, "2♥ 3♥ 5♥ 6♥ T♥ J♥ Q♥ A♥", ""),
        threat: at_least_a_flush,
        own: Flush,
        above: Some(card("8♥")),
    };
    let (hurts, helps) = hurts_and_helps(shown("8♥ 7♥", "K♥ 9♥ 4♥ 2♦ 2♠", Flop));
    assert_eq!(
        helps,
        Some(NextCardHelps {
            next: next::<6, 2>(hearts, "5♥ 6♥ T♥ J♥ Q♥ A♥", "2♥ 3♥"),
            makes: name(Flush, &[]),
            everyone_can_use: false,
            but: Some(But::Danger(higher_flush)),
        })
    );
    let hurts = hurts.expect("another danger");
    assert_eq!(hurts.next.name, Unseen::Rank(King));
    assert_eq!(
        hurts.threat,
        threat(FourOfAKind, &[King], &[both(King, King)])
    );
}

/// "Only if there are none, those that everyone can use." 8♠ 8♥ on 8♦ 8♣ 5♠ are four eights with a
/// five. No card of A's can add to that. A higher side card would, on the board for everyone, and of the
/// cards above the five the six is the lowest. No made hand on this board could beat four eights.
#[test]
fn a_card_for_everyone_helps_when_none_is_for_you_alone() {
    assert_eq!(
        shown("8♠ 8♥", "8♦ 8♣ 5♠ 2♦ 2♥", Flop),
        [NextExample::Helps(NextCardHelps {
            next: next::<4, 0>(Unseen::Rank(Six), "6♣ 6♦ 6♥ 6♠", ""),
            makes: name(FourOfAKind, &[Eight]),
            everyone_can_use: true,
            but: None,
        })]
    );
}

/// The list that the danger on show is chosen from has every other one. J♣ 4♠ on 9♥ 9♠ 4♦ 5♣ are nines
/// and fours with a jack. A five makes nines and fives of it with the jack still beside them, and of a
/// queen, a king or an ace too: A's own two pair, and the side card decides.
#[test]
fn a_danger_can_be_your_own_made_hand_with_a_higher_side_card() {
    let help = help_on(&a_holding("J♣ 4♠", "9♥ 9♠ 4♦ 5♣ K♦"), Seat::A, Turn);
    let fives = dangers(&help).iter().find(|danger| {
        danger.next.name == Unseen::Rank(Five) && danger.threat.makes.category == TwoPair
    });
    let fives = fives.expect("a five is a danger");
    let above_the_jack = [Ace, King, Queen];
    let decides = HoldingsThatBeat {
        first_difference: Some(FirstDifference {
            own: Jack,
            theirs: above_the_jack.to_vec(),
        }),
        holdings: above_the_jack.map(one).to_vec(),
    };
    assert_eq!(fives.threat.makes, name(TwoPair, &[Nine, Five]));
    assert_eq!(fives.threat.holdings, [decides]);
    assert_eq!(fives.own, TwoPair);
}

/// The rules: "Once the river arrives, stop proposing future draws", and after A folds there is
/// no lead or tie left to lose (the key, "If A folds instead": "A has folded, has no wagering
/// choices or eligibility").
#[test]
fn no_next_card_on_the_river_or_after_a_fold() {
    let called = a_calls(key_deal());
    let river = help_on(&called, Seat::A, River);
    let folded = help_on(&a_folds(key_deal()), Seat::A, Turn);
    for help in [river, folded] {
        assert_eq!(made(&help).next_cards, None);
        assert_eq!(made(&help).dangers, None);
    }
}

/// The rules, "House information boundary": the key's three deals differ only in cards A cannot
/// see, and so does a deal with other rivals' cards and another river. A's whole help on the
/// flop and the turn is the same in all of them, and a turn card A can see changes it.
#[test]
fn the_next_cards_are_the_same_whatever_a_cannot_see() {
    let other_river = a_holding("A♣ 9♦", "A♥ J♠ 6♣ K♦ 2♣");
    for round in [Flop, Turn] {
        let helps = key_deals().map(|deal| help_on(&a_calls(deal), Seat::A, round));
        assert!(helps.iter().all(|help| *help == helps[0]));
        assert_eq!(help_on(&other_river, Seat::A, round), helps[0]);
        assert!(made(&helps[0]).next_cards.is_some());
    }
    let other_turn = a_holding("A♣ 9♦", "A♥ J♠ 6♣ Q♦ 6♠");
    let turn = help_on(&a_calls(key_deal()), Seat::A, Turn);
    let changed = help_on(&other_turn, Seat::A, Turn);
    assert_ne!(made(&changed).next_cards, made(&turn).next_cards);
}
