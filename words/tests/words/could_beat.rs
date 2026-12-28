//! The plates of what could beat the owner now: which hand each names, the cards it draws and why
//! they beat the owner. Issue #133 has the worked cases, and round 3 of `art/rounds` the wording
//! that these are taken from. What a rival makes is author-derived from "High-hand order" in
//! `house-rules.md`.

use poker_unfolded::{Action, Card, Evening, Help, Holding, Rank, Suit, Unseen};
use poker_words as words;
use words::{Example, Plate, Row, Side};

use super::support::{
    DEAL, TO_THE_FLOP, TO_THE_RIVER_BY_80, at_88_then, checked_down, play, table_of,
    view_after_your_fold, view_with_a_board_of,
};

use Rank::*;

fn rank(rank: Rank) -> Unseen {
    Unseen::Rank(rank)
}

fn ranks(ranks: &[Rank]) -> Vec<Unseen> {
    ranks.iter().map(|it| rank(*it)).collect()
}

fn both(one: Rank, other: Rank) -> Holding {
    Holding::Two(rank(one), rank(other))
}

fn pairs(ranks: &[Rank]) -> Row {
    Row::Holdings(ranks.iter().map(|it| both(*it, *it)).collect())
}

fn singles(ranks: &[Rank]) -> Row {
    Row::Holdings(ranks.iter().map(|it| Holding::One(rank(*it))).collect())
}

/// The plates of both sides while the board has this many cards. A side without any has none.
fn plates(evening: &Evening, cards: usize) -> [Vec<Plate>; 2] {
    let sides = words::sides(&Help::of(&view_with_a_board_of(evening, cards)));
    sides.map(|side| match side {
        Side::CouldBeat { plates, .. } => plates,
        _ => Vec::new(),
    })
}

/// What A's cards are up against on this board of five, of which so many cards lie there. Everyone
/// checks to the end, and the rivals hold cards that are neither A's nor the board's.
fn against(own: &str, board: &str, cards: usize) -> [Vec<Plate>; 2] {
    let deck = "23456789TJQKA".chars().flat_map(|rank| {
        let suits = "♣♦♥♠".chars();
        suits.map(move |suit| format!("{rank}{suit}"))
    });
    let unused = deck.filter(|card| !own.contains(card) && !board.contains(card));
    let unused: Vec<String> = unused.collect();
    let [b, c, d] = [0, 2, 4].map(|place| unused[place..place + 2].join(" "));
    let mut evening = table_of([200; 4], [own, &b, &c, &d], board);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Check; 4 * 3]);
    plates(&evening, cards)
}

fn example(name: &str, reason: &[&str], picture: Vec<Row>) -> Plate {
    Plate::Rival(Example {
        picture,
        name: name.to_owned(),
        reason: reason.iter().map(|&line| line.to_owned()).collect(),
    })
}

/// The ticket's three hands with something above them, drawn as on the boards of T: two cards, three
/// pairs of cards, and one card that stays the same with a line of tiles for each card of A's.
#[test]
fn the_worked_hands_have_the_plates_of_the_boards() {
    let [easy, _] = against("A♣ 9♦", BOARD_WITH_A_FOUR, 4);
    let straight = example(
        "Ace-high straight",
        &[
            "a queen and a ten would join",
            "the board\u{2019}s ace, king and jack",
        ],
        vec![Row::Holdings(vec![both(Queen, Ten)])],
    );
    let like_yours = example(
        "Pair of aces, like yours",
        &[
            "a queen would beat your jack,",
            "a ten would beat your nine",
        ],
        vec![Row::Beside(rank(Ace), vec![ranks(&[Queen]), ranks(&[Ten])])],
    );
    assert_eq!(easy, [straight, like_yours]);

    let [long, _] = against("T♠ 3♠", "T♦ 8♠ 2♠ K♥ 5♦", 3);
    let three = example(
        "Three of a kind",
        &[
            "two tens, two eights or two twos",
            "would match one on the board",
        ],
        vec![pairs(&[Ten, Eight, Two])],
    );
    let tens = example(
        "Pair of tens, like yours",
        &[
            "the top row would beat your eight,",
            "the bottom row your three",
        ],
        vec![Row::Beside(
            rank(Ten),
            vec![
                ranks(&[Ace, King, Queen, Jack, Nine]),
                ranks(&[Seven, Six, Five, Four]),
            ],
        )],
    );
    assert_eq!(long, [three, tens]);

    let [far, _] = against("8♦ 9♦", "8♠ A♥ 3♣ A♦ 2♠", 4);
    let four = example(
        "Four aces",
        &["two aces would join", "the two on the board"],
        vec![pairs(&[Ace])],
    );
    let two_pair = example(
        "Two pair, like yours",
        &["any one beside it would beat", "your nine"],
        vec![Row::Beside(
            rank(Eight),
            vec![ranks(&[King, Queen, Jack, Ten])],
        )],
    );
    assert_eq!(far, [four, two_pair]);
}

const BOARD_WITH_A_FOUR: &str = "A♥ J♠ 6♣ K♦ 4♠";

/// "On the river the four are read across: first and second on top, third and fourth below."
#[test]
fn on_the_river_four_plates_are_read_across() {
    let [left, right] = against("A♣ 9♦", BOARD_WITH_A_FOUR, 5);
    let names = |plates: &[Plate]| -> Vec<String> { plates.iter().map(name).collect() };
    assert_eq!(names(&left), ["Ace-high straight", "Two pair"]);
    assert_eq!(
        names(&right),
        ["Three of a kind", "Pair of aces, like yours"]
    );
    let on_the_board = [Ace, King, Jack, Six, Four];
    assert_eq!(
        left[1],
        example(
            "Two pair",
            &["any two of these would match", "two on the board"],
            vec![Row::AnyTwo(ranks(&on_the_board))]
        )
    );
    assert_eq!(
        right[0],
        example(
            "Three of a kind",
            &["any of these pairs would match", "one on the board"],
            vec![pairs(&on_the_board)]
        )
    );
}

#[track_caller]
fn rival(plate: &Plate) -> &Example {
    match plate {
        Plate::Rival(example) => example,
        Plate::Plain(said) => panic!("no example: {said}"),
    }
}

fn name(plate: &Plate) -> String {
    rival(plate).name.clone()
}

/// Key, "The hand as each member can see it": "A six in a rival's hand gives at least three sixes."
/// A pair of kings, jacks or aces makes a full house on that board, and so does a six with one of
/// them, so that kind has a line for each.
#[test]
fn a_plate_says_when_some_of_its_holdings_make_more() {
    let evening = at_88_then(DEAL, &[Action::Call, Action::Check, Action::Check]);
    let [left, right] = plates(&evening, 5);
    assert_eq!(name(&left[0]), "Four sixes");
    let full_house = example(
        "Full house",
        &[
            "any of these would make three",
            "of one rank and two of another",
        ],
        vec![
            pairs(&[Ace, King, Jack]),
            Row::Beside(rank(Six), vec![ranks(&[Ace, King, Jack])]),
        ],
    );
    assert_eq!(right[0], full_house);
    let sixes = example(
        "At least three sixes",
        &["a six would join", "the two on the board"],
        vec![singles(&[Six])],
    );
    assert_eq!(right[1], sixes);
}

/// The river of a board with K♠ K♥ 5♦ 5♣ 2♠ and A's seven beside them. Any one card above the seven
/// beats it, and with another of its rank it makes a higher two pair. Three hearts on the board let
/// a pair of aces make a flush, so it is "at least" that.
#[test]
fn your_own_hand_is_named_as_yours_also_when_it_is_the_least() {
    let [left, right] = against("7♦ 3♣", "K♠ K♥ 5♦ 5♣ 2♠", 5);
    let above = [Ace, Queen, Jack, Ten, Nine, Eight];
    assert_eq!(
        left[1],
        example(
            "Two pair",
            &[
                "any of these pairs would make",
                "a higher two pair than yours"
            ],
            vec![pairs(&[Ace, Queen, Jack, Ten, Nine, Eight, Seven, Six])]
        )
    );
    assert_eq!(
        right[1],
        example(
            "At least your two pair",
            &["any one of these would beat", "your seven"],
            vec![singles(&above)]
        )
    );
}

/// Author-derived from "High-hand order". A's sixes and twos on 6♠ 5♥ 2♠ 2♦ are beaten by every pair above
/// the sixes, with the twos on the board, and by a six and a five. That is one more pair of cards
/// among the others, since neither of the two stays the same.
#[test]
fn a_single_pair_of_different_cards_stands_among_the_others() {
    let [turn, _] = against("6♥ A♣", "5♥ 2♠ 6♠ 2♦ K♣", 4);
    let higher = [Ace, King, Queen, Jack, Ten, Nine, Eight, Seven];
    let mut pairs = higher.map(|rank| both(rank, rank)).to_vec();
    pairs.push(both(Six, Five));
    assert_eq!(rival(&turn[1]).picture, [Row::Holdings(pairs)]);
}

/// 10♣ 6♦ on A♥ 8♠ 3♣ is A 10 8 6 3, and three of those cards can be beaten. The two that take a ten
/// beside them share it.
#[test]
fn three_cards_of_yours_that_are_beaten_are_told_from_the_top() {
    let [flop, _] = against("T♣ 6♦", "A♥ 8♠ 3♣ K♦ 2♠", 3);
    assert_eq!(
        flop[1],
        example(
            "At least your ace high",
            &[
                "from the top, the rows would beat",
                "your ten, eight and six"
            ],
            vec![
                singles(&[King, Queen, Jack]),
                Row::Beside(rank(Ten), vec![ranks(&[Nine]), ranks(&[Seven])]),
            ]
        )
    );
}

/// With a flush, a suit or an exact card is what matters. On K♥ 8♥ 3♥ 2♥ any heart beats A's aces.
/// Against A's queen-high heart on K♥ 8♥ 3♥ only the ace of hearts is higher.
#[test]
fn a_flush_names_a_suit_or_a_card() {
    let hearts = Unseen::Suit(Suit::Hearts);
    let [turn, _] = against("A♣ A♦", "K♥ 8♥ 3♥ 2♥ 9♣", 4);
    assert_eq!(
        turn[0],
        example(
            "Flush",
            &["any heart would make five", "with the four on the board"],
            vec![Row::Holdings(vec![Holding::One(hearts)])]
        )
    );
    let [flop, _] = against("Q♥ 5♥", "K♥ 8♥ 3♥ 2♣ 9♣", 3);
    let ace = Unseen::Card(Card {
        rank: Ace,
        suit: Suit::Hearts,
    });
    assert_eq!(
        flop,
        [example(
            "Ace-high flush",
            &["these two would make", "a higher flush than yours"],
            vec![Row::Holdings(vec![Holding::Two(ace, hearts)])]
        )]
    );
}

/// Author-derived from "High-hand order". Beside Q♣ 9♦ Q♦ a queen makes three of them, and a full house
/// with a nine. On the river A has queens with A T 9 beside them. An ace with a king or a jack beats
/// that ten, and is a flush where both are diamonds.
#[test]
fn at_least_is_said_of_your_own_hand_too() {
    let evening = checked_down("A♥ T♦", "Q♣ 9♦ Q♦ 2♠ 7♦");
    let [turn, _] = plates(&evening, 4);
    assert_eq!(name(&turn[0]), "Four queens");
    let [_, river] = plates(&evening, 5);
    assert_eq!(name(&river[0]), "Full house");
    let beside_queens = plates(&evening, 5).concat();
    assert!(
        beside_queens
            .iter()
            .all(|it| !name(it).contains("like yours"))
    );
}

/// The deal is that of #116. Author-derived from "High-hand order", "ranks usually descend": A holds
/// A 8 7 4 3. An ace with a nine or more puts that card before the eight. With a six or a five it is
/// A 8 7 6 3 or A 8 7 5 3, above the four.
#[test]
fn each_card_of_yours_that_is_beaten_has_a_line_of_its_own() {
    let own = ["A♦ 4♣", "2♥ 3♥", "2♣ 3♣", "4♥ 4♦"];
    let mut evening = table_of([200; 4], own, "3♠ 8♠ 7♣ K♥ K♦");
    play(&mut evening, &TO_THE_FLOP);
    let [flop, _] = plates(&evening, 3);
    let over_the_eight = ranks(&[King, Queen, Jack, Ten, Nine]);
    assert_eq!(
        rival(&flop[1]).picture,
        [Row::Beside(
            rank(Ace),
            vec![over_the_eight, ranks(&[Six, Five])]
        )]
    );
    assert_eq!(
        rival(&flop[1]).reason,
        [
            "the top row would beat your eight,",
            "the bottom row your four"
        ]
    );
}

/// `house-rules.md`, "House information boundary": "Concealed cards of other members" cannot affect
/// Help. The two other deals are the key's: "With B's alternate Q♥ 5♥" and "With D's alternate
/// Q♣ T♣", whose cards are then one of the holdings on a plate.
#[test]
fn the_plates_do_not_tell_what_a_rival_holds() {
    let [a, b, c, d] = DEAL;
    let lines: [&[Action]; 3] = [
        &[Action::Call, Action::Check, Action::Check],
        &TO_THE_RIVER_BY_80,
        &[Action::Fold],
    ];
    for line in lines {
        let all = |own| {
            let evening = at_88_then(own, line);
            [3, 4, 5].map(|cards| plates(&evening, cards))
        };
        let worked = all(DEAL);
        assert_eq!(all([a, "Q♥ 5♥", c, d]), worked);
        assert_eq!(all([a, b, c, "Q♣ T♣"]), worked);
    }
}

/// "A side with none has a plain navy plate with one true sentence. On the river the right side has
/// one when fewer than two kinds beat the owner." The board alone is a royal flush in the first.
/// In the second A has two kings with the board's two, and only two aces make a higher four.
#[test]
fn a_side_with_no_example_says_so() {
    let nothing = "Nothing that a rival could hold would beat you now.";
    let [flop, _] = against("A♠ K♠", "Q♠ J♠ T♠ 2♦ 3♦", 3);
    assert_eq!(flop, [Plate::Plain(nothing.to_owned())]);
    let river = against("A♠ K♠", "Q♠ J♠ T♠ 2♦ 3♦", 5);
    let no_better = "No hand on this board is stronger than yours.";
    assert_eq!(
        river,
        [nothing, no_better].map(|said| vec![Plate::Plain(said.to_owned())])
    );
    let [left, right] = against("K♦ K♣", "K♠ K♥ A♦ A♣ 2♠", 5);
    assert_eq!(left.iter().map(name).collect::<Vec<_>>(), ["Four aces"]);
    let nothing_else = "No other kind of hand would beat you now.";
    assert_eq!(right, [Plate::Plain(nothing_else.to_owned())]);
}

/// "After a fold the heading is WHAT COULD BEAT YOUR CARDS NOW, on both sides, and nothing on them
/// speaks of a card to come." Three kinds beat A's pair of aces on the flop.
#[test]
fn after_a_fold_both_sides_speak_of_your_cards() {
    let evening = at_88_then(DEAL, &[Action::Fold]);
    let sides = words::sides(&Help::of(&view_after_your_fold(&evening)));
    for side in &sides {
        assert_eq!(side.heading(), Some("WHAT COULD BEAT YOUR CARDS NOW"));
    }
    let shown = sides.map(|side| match side {
        Side::CouldBeat { plates, .. } => plates.iter().map(name).collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    });
    let three = ["Three of a kind", "Pair of aces, like yours"];
    assert_eq!(shown, [three.to_vec(), vec!["Two pair"]]);
}
