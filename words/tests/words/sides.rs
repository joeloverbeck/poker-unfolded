//! What stands on the two sides of Help at each moment of a hand, and the sentences about what the
//! next cards could do. `could_beat` has the plates of what beats A's cards now.

use poker_unfolded::{Action, BetweenHands, Evening, Help, Seat, Seed, SubmissionBetweenHands};
use poker_words as words;
use words::Side;

use super::support::{
    BOARD, DEAL, TO_THE_FLOP, TO_THE_RIVER_BY_80, at_88_then, checked_down, expect, plain, play,
    seated, table_of, view_of, view_with_a_board_of, views,
};

/// What the next cards could do while the board has this many, one example to a sentence.
fn examples(evening: &Evening, cards: usize) -> Vec<String> {
    match words::sides(&Help::of(&view_with_a_board_of(evening, cards))) {
        [_, Side::NextCard(examples)] => examples.iter().map(|it| plain(it)).collect(),
        other => panic!("no next card: {other:?}"),
    }
}

/// What stands on the sheet once a showdown has shown the cards, and once everyone else has folded.
const SHOWN: [Side; 2] = [Side::HandsShown, Side::Pots];
const WON_BY_FOLDS: [Side; 2] = [Side::Pots, Side::Empty];

fn now(evening: &Evening) -> [Side; 2] {
    words::sides(&Help::of(&view_of(evening)))
}

/// The headings of the two sides at every moment of the hand, each pair once.
fn headings(evening: &Evening) -> Vec<[&'static str; 2]> {
    let sides = views(evening)
        .into_iter()
        .map(|view| words::sides(&Help::of(&view)));
    let headings = sides.map(|sides| sides.map(|side| side.heading().unwrap_or("")));
    let mut headings: Vec<_> = headings.collect();
    headings.dedup();
    headings
}

const NOTHING: [&str; 2] = ["", ""];
const BEFORE_THE_FLOP: [&str; 2] = ["", "WHAT THE BOARD COULD GIVE YOU"];
const BEFORE_THE_RIVER: [&str; 2] = ["WHAT COULD BEAT YOU NOW", "WHAT THE NEXT CARD COULD DO"];
const ON_THE_RIVER: [&str; 2] = ["WHAT COULD BEAT YOU NOW"; 2];
const AFTER_A_FOLD: [&str; 2] = ["WHAT COULD BEAT YOUR CARDS NOW"; 2];
const HANDS_SHOWN: [&str; 2] = ["THE HANDS SHOWN", ""];
const HANDS_AND_POTS: [&str; 2] = ["THE HANDS SHOWN", "THE POTS"];

/// Issues #132 and #133, the table of moments, on the key's line to the showdown and on the one where A folds
/// at 88. Nothing went back in the second, so its pots come with the first award, after the cards.
#[test]
fn each_side_has_what_belongs_to_the_moment() {
    assert_eq!(
        headings(&at_88_then(DEAL, &TO_THE_RIVER_BY_80)),
        [
            NOTHING,
            BEFORE_THE_FLOP,
            BEFORE_THE_RIVER,
            ON_THE_RIVER,
            HANDS_AND_POTS,
        ]
    );
    assert_eq!(
        headings(&at_88_then(DEAL, &[Action::Fold])),
        [
            NOTHING,
            BEFORE_THE_FLOP,
            BEFORE_THE_RIVER,
            AFTER_A_FOLD,
            HANDS_SHOWN,
            HANDS_AND_POTS,
        ]
    );
}

/// The same table: "THE POTS if nobody showed cards". A fold before the flop leaves A's two cards
/// what they are, and the first row that speaks of a fold starts "from the flop on".
#[test]
fn a_hand_won_by_folds_ends_with_the_pot_alone() {
    let mut evening = table_of([200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Fold; 3]);
    assert_eq!(
        headings(&evening),
        [NOTHING, BEFORE_THE_FLOP, ["THE POTS", ""]]
    );
}

/// Key, "Button movement": "If B leaves, C is due the big blind, B's former seat is the missing small
/// blind and A holds the button." When D and A then fold, C's 2 go back and there is no pot. The hand
/// is over all the same, and the chips that went back are what there is to tell of it.
#[test]
fn a_hand_that_ends_without_a_pot_tells_what_went_back() {
    let mut evening = table_of([200; 4], DEAL, BOARD);
    play(&mut evening, &[Action::Fold; 3]);
    let left = evening.submit_between_hands(SubmissionBetweenHands {
        after_hand: 1,
        seat: Seat::B,
        choice: BetweenHands::Leave,
    });
    left.expect("anybody can leave between hands");
    let dealt = evening.next_live_hand(Seed::recorded(1));
    dealt.expect("three are left");
    play(&mut evening, &[Action::Fold; 2]);
    let settlement = view_of(&evening).settlement.expect("the hand is over");
    assert_eq!((settlement.pots.len(), settlement.returns.len()), (0, 1));
    assert_eq!(now(&evening), WON_BY_FOLDS);
}

/// Fails unless one of the examples has every one of `facts`.
fn one_says(examples: &[String], facts: &[&str]) {
    let found = examples
        .iter()
        .any(|example| facts.iter().all(|fact| example.contains(fact)));
    assert!(found, "no example says {facts:?}: {examples:#?}");
}

/// The place of the only example that has every one of `facts`.
#[track_caller]
fn only_one(examples: &[String], facts: &[&str]) -> usize {
    let has_all = |example: &String| facts.iter().all(|fact| example.contains(fact));
    let places: Vec<usize> = (0..examples.len())
        .filter(|place| has_all(&examples[*place]))
        .collect();
    let [place] = places[..] else {
        panic!("{} examples say {facts:?}: {examples:#?}", places.len());
    };
    place
}

/// Key, "If A folds instead": "After disclosure A's current help can explain B's win", so what
/// a rival could hold is no longer open.
#[test]
fn once_the_cards_are_shown_no_holding_is_named() {
    assert_eq!(now(&at_88_then(DEAL, &TO_THE_RIVER_BY_80)), SHOWN);
    assert_eq!(now(&at_88_then(DEAL, &[Action::Fold])), SHOWN);
}

/// Author-derived from `house-rules.md`: "If only one contestant remains, stop immediately and
/// settle by folds", so no holding can beat A's hand any more.
#[test]
fn once_everyone_else_has_folded_on_the_river_no_holding_is_named() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Check; 8]);
    assert_eq!(view_of(&evening).board.len(), 5);
    play(&mut evening, &[Action::Bet { to: 20 }]);
    play(&mut evening, &[Action::Fold; 3]);
    assert_eq!(now(&evening), WON_BY_FOLDS);
}

/// Folds can end a hand on the flop too, with no card to come. Author-derived from `house-rules.md`, "Ending
/// the hand": A has folded and Calla wins, and "an uncontested winner's cards stay private", so a
/// rival's cards are still concealed.
#[test]
fn a_hand_that_ends_on_the_flop_leaves_the_pot_to_tell() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Check, Action::Check]);
    play(&mut evening, &[Action::Bet { to: 20 }]);
    play(&mut evening, &[Action::Fold; 3]);
    let view = view_of(&evening);
    assert_eq!((view.board.len(), view.decision), (3, None));
    assert_eq!(now(&evening), WON_BY_FOLDS);
}

/// Key, "Settlement": "On the turn the private nine and eight were the first difference after
/// the aces, king and jack." Author-derived from `house-rules.md`, "High-hand order": with a queen
/// on the river A has A A K Q J, and so has an ace with a two, which A's nine beat before. Any ten
/// makes the straight A K Q J T with it.
#[test]
fn a_card_that_replaces_your_side_card_is_said_to_cost_you_the_lead_it_gave() {
    let turn = examples(&checked_down("A♣ 9♦", BOARD), 4);
    let queen = only_one(
        &turn,
        &["A queen would give your pair of aces a higher side card"],
    );
    expect(
        &turn[queen],
        &["a rival holding a ten would beat you with an ace-high straight."],
    );
    expect(
        &turn[queen + 1],
        &[
            "A rival holding an ace and a two, whom you beat now, would tie you with a queen",
            "your nine would drop out",
        ],
    );
}

/// Author-derived from `house-rules.md`, "High-hand order": straights "compare the highest rank
/// of the sequence". A's ace and ten make A K Q J T, and no straight is higher. A ten on the
/// board gives the same one to every ace. On 8 7 6 A's ten and nine make T 9 8 7 6. A ten on the
/// board gives that to every nine, and J T 9 8 7 to a jack and a nine.
#[test]
fn a_card_that_gives_a_rival_your_straight_is_said_to_turn_your_lead_into_a_tie() {
    let highest = examples(&checked_down("A♣ T♦", "K♥ Q♠ J♦ 5♣ 6♠"), 3);
    one_says(
        &highest,
        &["A rival holding an ace and a two, whom you beat now, would tie you with a ten"],
    );
    let lower = examples(&checked_down("T♣ 9♦", "8♥ 7♠ 6♦ 2♠ K♠"), 3);
    one_says(
        &lower,
        &["With a ten, a rival holding a jack and a nine would beat you"],
    );
    one_says(
        &lower,
        &["A rival holding a nine and a two, whom you beat now, would tie you with a ten"],
    );
}

/// Author-derived from `house-rules.md`, "High-hand order": with A K Q J on the board, A's three
/// and a rival's four are both too low to play, so two aces tie. "Suits and unused cards never
/// break a pot tie." A four then gives that rival two pair, and three fours to a pair of them. A
/// ten puts A K Q J T on the board, which everyone has.
#[test]
fn a_card_can_cost_you_a_tie_or_give_everyone_the_board() {
    let turn = examples(&checked_down("A♣ 3♦", "A♥ K♠ Q♦ J♣ 7♠"), 4);
    one_says(
        &turn,
        &["With a four, a rival holding two fours would beat you"],
    );
    one_says(
        &turn,
        &["With a four, a rival holding an ace and a four, who ties you now, would beat you"],
    );
    one_says(
        &turn,
        &[
            "A ten would give you an ace-high straight, and everyone could use it",
            "a rival holding two twos, whom you beat now, would tie you",
        ],
    );
}

/// Author-derived from `house-rules.md`, "High-hand order". Two nines and the nine of clubs are
/// three nines. Any two more clubs are then five with the five, the seven and the nine: a flush,
/// which stands above three of a kind, with the nine or a higher club on top. Aces and jacks are two
/// pair, which three sevens beat. Two queens with two tens are two pair, and so are two kings with
/// two queens, whose "Higher pair" is higher. A king with an ace has the same, and two kings more.
#[test]
fn a_danger_names_the_hand_that_would_beat_you() {
    let flop = examples(&checked_down("9♦ 9♥", "5♣ 7♣ K♦ J♠ T♠"), 3);
    one_says(
        &flop,
        &[
            "The nine of clubs would give you three nines",
            "a rival holding two clubs would beat you with at least a nine-high flush.",
        ],
    );
    let turn = examples(&checked_down("A♣ J♦", "A♥ J♠ 6♣ 2♦ 9♠"), 4);
    one_says(
        &turn,
        &[
            "A seven would",
            "two sevens would beat you with three sevens.",
        ],
    );
    let of_your_category = examples(&checked_down("T♣ T♦", "Q♠ Q♥ 5♣ 8♦ 2♦"), 3);
    one_says(
        &of_your_category,
        &[
            "A king would give your two pair, queens and tens a higher side card",
            "a rival holding a king would beat you with at least two pair, kings and queens.",
        ],
    );
}

/// Author-derived from `house-rules.md`, "High-hand order", "Higher pair, lower pair, then the
/// kicker". On 9 9 4 5 a jack and a four make 9 9 4 4 J. With another five everyone has nines and
/// fives, so the fifth card decides. A queen is above the jack, and beside her a rival could have a
/// king or an ace, or a hand of another name. With another jack A has J J 9 9 5, and whoever holds
/// another with a six has a six in the five's place.
#[test]
fn a_danger_with_your_own_made_hand_names_the_two_cards_that_decide() {
    let turn = examples(&checked_down("J♣ 4♠", "9♥ 9♠ 4♦ 5♣ K♦"), 4);
    one_says(
        &turn,
        &[
            "A five would give you two pair, nines and fives",
            "a rival holding a queen would beat you with at least the same two pair, nines and \
             fives, and an ace, king or queen that is higher than your jack.",
        ],
    );
    one_says(
        &turn,
        &[
            "A jack would give you two pair, jacks and nines",
            "a rival holding a jack and a six would beat you with the same two pair, jacks and \
             nines, and their six is higher than your five.",
        ],
    );
}

/// Author-derived from `house-rules.md`, "High-hand order". Two diamonds with Q T K of diamonds are
/// at least a king-high flush, and more with the ace of diamonds or with the jack and the nine. On Q 9 Q 2 a queen has
/// three queens, and with a nine or a two a full house. The seven of diamonds makes three diamonds
/// on the board. An ace with a king then has queens and an ace like A's own, with a king above the
/// ten, unless both are diamonds: that is a flush.
#[test]
fn what_only_some_of_the_holdings_make_is_said_to_be_the_least() {
    let flop = examples(&checked_down("J♣ J♥", "Q♥ T♦ Q♦ 7♠ 8♠"), 3);
    one_says(
        &flop,
        &[
            "The king of diamonds would",
            "two diamonds would beat you with at least a king-high flush.",
        ],
    );
}

/// Author-derived from `house-rules.md`: "Equal comparisons through the whole best five tie." On
/// 9 9 4 5 with another five, a jack and a four play 9 9 5 5 J, and so do a jack and a two. On
/// 8 7 6 a ten on the board gives every nine the straight T 9 8 7 6. The third deal is that of
/// [`a_card_can_cost_you_a_tie_or_give_everyone_the_board`]: with a four next, two fours make three
/// of them, and an ace and a four make two pair over A's pair of aces.
#[test]
fn a_lead_that_becomes_a_tie_and_a_tie_that_is_lost_say_why() {
    let two_pair = examples(&checked_down("J♣ 4♠", "9♥ 9♠ 4♦ 5♣ K♦"), 4);
    one_says(
        &two_pair,
        &[
            "A rival holding a jack and a two, whom you beat now, would tie you with a five: your \
             four would drop out, and you would both play 9 9 5 5 J.",
        ],
    );
    let straight = examples(&checked_down("T♣ 9♦", "8♥ 7♠ 6♦ 2♠ K♠"), 3);
    one_says(
        &straight,
        &["a rival holding a jack and a nine would beat you with a jack-high straight."],
    );
    one_says(
        &straight,
        &[
            "A rival holding a nine and a two, whom you beat now, would tie you with a ten: you \
             would both play 10 9 8 7 6.",
        ],
    );
    let tie_lost = examples(&checked_down("A♣ 3♦", "A♥ K♠ Q♦ J♣ 7♠"), 4);
    one_says(
        &tie_lost,
        &["a rival holding two fours would beat you with three fours."],
    );
    one_says(
        &tie_lost,
        &[
            "With a four, a rival holding an ace and a four, who ties you now, would beat you with \
             two pair, aces and fours.",
        ],
    );
}

/// A's examples of next cards alone, heads-up against these two cards, which play no part in them.
/// The board gets this many of the five cards.
fn next_card_examples(own: &str, rival: &str, board: &str, cards: usize) -> Vec<String> {
    let members = [(Seat::A, 50, own), (Seat::B, 50, rival)];
    let mut evening = seated(Seat::A, &members, board);
    play(&mut evening, &[Action::Call, Action::Check]);
    play(&mut evening, &[Action::Check; 2 * 3]);
    examples(&evening, cards)
}

/// #124, "What is wrong", first row. Author-derived from `house-rules.md`, "High-hand order". A's
/// queens have 8 5 3 beside them on Q 8 5. Any four gives everybody 8 5 4 there. A seven and a six
/// then have 8 7 6 5 4, five in a row. A queen and a two had 8 5 2, behind A's three, and then have
/// the same 8 5 4. Only the four of spades is a third spade beside the queen and the five.
#[test]
fn each_example_of_a_next_card_is_about_one_kind_of_rival() {
    let flop = next_card_examples("Q♣ 3♣", "K♦ K♥", "Q♠ 8♣ 5♠ J♦ J♥", 3);
    let four =
        "A four would give your pair of queens a higher side card, and everyone could use it";
    let beaten = only_one(&flop, &[four]);
    expect(
        &flop[beaten],
        &[
            "but a rival holding a seven and a six would beat you with",
            "eight-high straight.",
        ],
    );
    assert!(!flop[beaten].contains("tie"), "{}", flop[beaten]);
    let tied = only_one(
        &flop,
        &[
            "A rival holding a queen and a two, whom you beat now, would tie you with a four",
            "your three would drop out",
            "you would both play Q Q 8 5 4.",
        ],
    );
    assert_eq!(tied, beaten + 1, "{flop:#?}");
    let spades = only_one(&flop, &["The four of spades would"]);
    expect(
        &flop[spades],
        &["a rival holding two spades would beat you", "flush"],
    );
}

/// #124, "What is wrong", second row. Author-derived from `house-rules.md`, "High-hand order": a
/// flush compares "all five ranks descending", and 5 7 J of clubs with one more club are everybody's.
/// So whoever adds a higher club than A's eight has the higher flush, whatever the other card is. An
/// eight that is no club leaves A with a pair, and a nine and a six then have 9 8 7 6 5.
#[test]
fn a_suit_that_does_the_same_with_every_card_is_one_example() {
    let flop = next_card_examples("T♠ 8♣", "K♦ K♥", "5♣ 7♣ J♣ 2♦ 2♥", 3);
    assert_eq!(
        flop[0],
        "Any club would give you a flush, but a rival holding a higher club than your eight would \
         beat you with a higher flush."
    );
    for card in [
        "two", "three", "four", "six", "nine", "ten", "queen", "king", "ace",
    ] {
        for of_one_club in [
            format!("The {card} of clubs would"),
            format!("With the {card} of clubs"),
        ] {
            let mut examples = flop.iter();
            assert!(!examples.any(|it| it.contains(&of_one_club)), "{flop:#?}");
        }
    }
    let eight = only_one(&flop, &["An eight would give you a pair of eights"]);
    expect(
        &flop[eight],
        &["a rival holding a nine and a six would beat you"],
    );
}

/// #124, "Acceptance criteria". Author-derived from `house-rules.md`, "High-hand order": with a two
/// everybody has 9 9 2 2 and a side card, and A's ten and any other ten are level. With the two of
/// hearts the board has three hearts, and the ten and three of hearts are then a flush.
#[test]
fn a_tie_that_a_flush_would_break_is_not_said_of_two_cards_of_one_suit() {
    let turn = next_card_examples("T♣ 6♦", "K♦ K♥", "9♦ 2♠ 9♥ 5♥ J♠", 4);
    let tied = only_one(&turn, &["A two would"]);
    expect(
        &turn[tied],
        &[
            "give you two pair, nines and twos, and everyone could use it",
            "a rival holding a ten and a three of different suits, whom you beat now, would tie you",
            "you would both play 9 9 2 2 10.",
        ],
    );
    let flush = only_one(&turn, &["The two of hearts would"]);
    expect(
        &turn[flush],
        &["a rival holding two hearts would beat you", "flush"],
    );
}

/// #124, "The order": "First comes a card that both improves your hand and is a danger, and among
/// those the lowest rank." A two does nothing for Q 3 on Q 8 5, and a three gives A two pair, which
/// two threes beat with a third one. On the turn of the key's deal the six is the lowest card that
/// gives A anything.
#[test]
fn the_lowest_card_that_helps_and_threatens_you_comes_first() {
    let flop = next_card_examples("Q♣ 3♣", "K♦ K♥", "Q♠ 8♣ 5♠ J♦ J♥", 3);
    expect(
        &flop[0],
        &[
            "A three would give you two pair, queens and threes",
            "a rival holding two threes would beat you with",
        ],
    );
    let turn = next_card_examples("A♣ 9♦", "Q♠ Q♥", BOARD, 4);
    expect(
        &turn[0],
        &[
            "A six would give you two pair, aces and sixes, and everyone could use it",
            "a rival holding a six would beat you with at least three sixes.",
        ],
    );
    // What else the first card does comes straight after it.
    let next_card = examples(&checked_down("A♣ 9♦", BOARD), 4);
    expect(
        &next_card[1],
        &[
            "A rival holding an ace and a two, whom you beat now, would tie you with a six",
            "you would both play A A 6 6 K.",
        ],
    );
}

/// Author-derived from `house-rules.md`, "High-hand order". A's T 8 6 5 2 of hearts is a flush, and
/// each unseen heart is higher than the two, so any of them raises it. Then four hearts are
/// everybody's, and one heart above the ten is enough for a higher flush than A's.
#[test]
fn a_higher_flush_than_your_higher_flush_is_said_to_be_higher_still() {
    let flop = next_card_examples("T♥ 5♥", "K♦ K♠", "8♥ 6♥ 2♥ J♦ J♠", 3);
    assert_eq!(
        flop[0],
        "Any heart would give you a higher flush, but a rival holding a higher heart than your ten \
         would beat you with an even higher flush."
    );
}

/// Author-derived from `house-rules.md`, "High-hand order": with a fifth heart the board alone is a
/// king-high flush, and neither of A's aces nor a pair of twos has a part in it.
#[test]
fn two_private_cards_of_one_rank_drop_out_together() {
    let turn = next_card_examples("A♠ A♦", "4♦ 4♠", "K♥ Q♥ 8♥ 7♥ J♠", 4);
    let two = only_one(
        &turn,
        &["The two of hearts would give you a king-high flush"],
    );
    expect(
        &turn[two],
        &["would tie you: your aces would drop out, and you would both play K Q 8 7 2."],
    );
}

/// Author-derived from `house-rules.md`, "High-hand order". A has two pair, aces and nines, and the
/// king of spades makes five spades of the queen, the ace, the jack and the nine: a flush. Two of
/// the other kings then have three kings and two nines, a full house, which stands above it.
#[test]
fn a_flush_that_a_full_house_would_beat_says_so_for_that_very_card() {
    let turn = next_card_examples("Q♠ A♣", "4♦ 4♥", "J♠ 9♦ A♠ 9♠ 2♣", 4);
    one_says(
        &turn,
        &[
            "The king of spades would give you an ace-high flush",
            "a rival holding two kings would beat you with a full house, kings and nines.",
        ],
    );
}

/// Author-derived from `house-rules.md`, "High-hand order". With the three of spades A has A K 7 6 3
/// of spades. Two more spades beat that with an eight or higher, and the five with the four are a
/// straight from the six down. With K♥ 5♥ and the queen of hearts, only the ace is above A's king.
/// With A♥ and the ten of hearts, only the king of hearts makes more: K Q J T 9.
#[test]
fn a_rival_is_not_said_to_hold_a_higher_card_than_one_you_beat_yourself() {
    let two_spades = next_card_examples("4♣ 7♠", "9♦ 9♥", "2♠ 6♠ K♠ A♠ J♦", 4);
    one_says(
        &two_spades,
        &[
            "The three of spades would",
            "a rival holding two spades would beat you",
        ],
    );
    let ace = next_card_examples("K♥ 5♥", "9♦ 9♠", "7♥ 8♥ J♥ K♦ 2♣", 4);
    one_says(
        &ace,
        &[
            "The queen of hearts would",
            "a rival holding the ace of hearts would beat you with an ace-high flush",
        ],
    );
    let king = next_card_examples("A♥ 8♣", "7♦ 7♠", "Q♥ J♥ 9♥ 2♣ 3♦", 3);
    one_says(
        &king,
        &["a rival holding the king of hearts would beat you with a king-high straight flush."],
    );
}

/// Author-derived from `house-rules.md`, "High-hand order". A's four is the lowest heart but the two
/// and the three, and the king and the seven are on the board, so every higher heart that a rival
/// could hold makes the higher flush, whichever heart comes: with the six, too, the eight makes
/// K 8 7 6 5 over A's K 7 6 5 4. The nine and the eight then have more: 9 8 7 6 5 of hearts.
#[test]
fn every_card_of_the_suit_is_meant_where_a_higher_one_always_wins() {
    let flop = next_card_examples("8♣ 4♥", "2♦ 2♠", "T♣ 5♥ 7♥ K♥ 3♠", 4);
    one_says(
        &flop,
        &[
            "Any heart would give you a flush",
            "a rival holding a higher heart than your four would beat you with at least a higher \
             flush.",
        ],
    );
}

/// #124, "What to build", 3: the lowest card that improves the hand and is a danger comes first.
/// Author-derived from `house-rules.md`, "High-hand order". The two of diamonds makes a flush of
/// A's ace and king with the queen and the five. Two other twos then have twos full of queens.
#[test]
fn the_lowest_card_comes_first_also_when_two_examples_tell_of_it() {
    let flop = next_card_examples("K♦ A♦", "9♣ 9♠", "Q♦ 5♦ Q♠ A♥ 7♣", 4);
    let first = "Any diamond would give you a flush. With a two, a rival holding two twos would beat \
                 you with a full house, twos and queens.";
    assert_eq!(flop[0], first, "{flop:#?}");
}

/// Author-derived from `house-rules.md`, "High-hand order". A three with any club plays Q Q 3 3 A, as
/// A does. With a fourth club on the board that club makes a flush, whichever two they are.
#[test]
fn a_suit_and_a_rank_are_named_without_the_rank_of_the_suit() {
    let flop = next_card_examples("3♥ J♥", "9♦ 9♠", "A♣ 3♣ Q♣ Q♠ 2♦", 4);
    one_says(
        &flop,
        &[
            "With any club, a rival holding one of the clubs and a three, who ties you now, would \
             beat you with",
        ],
    );
}

/// #124, "What to build", 2. Author-derived from `house-rules.md`, "High-hand order". On A 6 6 7 two
/// eights have a full house with any other eight, eights and sixes, whichever suit it is of. The
/// eight of clubs gives A a flush, and the ten and the nine of clubs T 9 8 7 6 of one suit, which is
/// more. So two eights are not said of that eight again.
#[test]
fn a_card_that_gives_a_flush_is_not_named_by_its_suit_for_what_its_rank_does() {
    let turn = next_card_examples("A♣ 2♣", "K♦ K♥", "A♦ 6♦ 6♣ 7♣ 3♥", 4);
    let eight = only_one(
        &turn,
        &["The eight of clubs would give you an ace-high flush"],
    );
    expect(
        &turn[eight],
        &[
            "a rival holding the ten of clubs and the nine of clubs would beat you with a ten-high \
             straight flush.",
        ],
    );
    let two_eights = only_one(&turn, &["two eights would beat you with a full house"]);
    expect(&turn[two_eights], &["An eight that is not a club would"]);
}
