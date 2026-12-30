//! The plates of what could beat the owner now: which hand each names, the cards it draws and why
//! they beat the owner. Issue #133 has the worked cases, and round 3 of `art/rounds` the wording
//! that these are taken from. Where pairs are among the cards, both are those of issue #216 and round 7.
//! What a rival makes is author-derived from "High-hand order" in `house-rules.md`.

use poker_unfolded::{Action, Card, Evening, Help, Rank, Suit, Unseen};
use poker_words as words;
use words::{Example, Plate, Row, Side, ToCome, Way, WayShows};

use super::support::{
    DEAL, TO_THE_FLOP, TO_THE_RIVER_BY_80, at_88_then, checked_down, named_in, play, table_of,
    view_after_your_fold, view_with_a_board_of,
};

use Rank::*;

fn rank(rank: Rank) -> Unseen {
    Unseen::Rank(rank)
}

fn ranks(ranks: &[Rank]) -> Vec<Unseen> {
    ranks.iter().map(|it| rank(*it)).collect()
}

fn both(one: Rank, other: Rank) -> [Unseen; 2] {
    [rank(one), rank(other)]
}

fn pairs(of: &[Rank]) -> Row {
    Row::Pairs(of.iter().map(|it| both(*it, *it)).collect())
}

fn singles(of: &[Rank]) -> Row {
    Row::Ones(ranks(of))
}

/// The single cards of a way.
fn one_of(these: &[Rank]) -> WayShows {
    WayShows::Ones(ranks(these))
}

/// Ways to one hand, each under its own words.
fn ways(ways: &[(&str, WayShows)]) -> Row {
    let ways = ways.iter().map(|(says, shows)| Way {
        says: (*says).to_owned(),
        shows: shows.clone(),
    });
    Row::Ways(ways.collect())
}

/// The plates of both sides while the board has this many cards. A side without any has none.
fn plates(evening: &Evening, cards: usize) -> [Vec<Plate>; 2] {
    let sides = words::sides(&Help::of(&view_with_a_board_of(evening, cards)));
    sides.map(|side| match side {
        Side::CouldBeat { plates, .. } => plates,
        _ => Vec::new(),
    })
}

/// What A's cards are up against on this board of five, of which so many cards lie there.
fn against(own: &str, board: &str, cards: usize) -> [Vec<Plate>; 2] {
    plates(&checked_down(own, board), cards)
}

fn example(name: &str, reason: &[&str], picture: Vec<Row>) -> Plate {
    Plate::Rival(Example {
        to_come: ToCome::Nothing,
        picture,
        name: name.to_owned(),
        makes: named_in(name),
        reason: reason.iter().map(|&line| line.to_owned()).collect(),
        but: None,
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
        vec![Row::Pairs(vec![both(Queen, Ten)])],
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
            &["any of them would match", "one on the board"],
            vec![ways(&[(
                "a pair of these",
                WayShows::TwoOf(ranks(&on_the_board))
            )])]
        )
    );
}

#[track_caller]
fn rival(plate: &Plate) -> &Example {
    match plate {
        Plate::Rival(example) => example,
        other => panic!("no rival's hand: {other:?}"),
    }
}

fn name(plate: &Plate) -> String {
    rival(plate).name.clone()
}

/// Key, "The hand as each member can see it": "A six in a rival's hand gives at least three sixes."
/// With a six and a two of their own, A has three sixes on that board. A pair of kings, jacks or aces makes
/// a full house there, and so does a six with one of them, so that kind has a line for each.
#[test]
fn a_plate_says_when_some_of_its_holdings_make_more() {
    let evening = at_88_then(DEAL, &[Action::Call, Action::Check, Action::Check]);
    let [left, right] = plates(&evening, 5);
    let names = [&left[0], &right[0], &left[1], &right[1]].map(name);
    let shown = [
        "Four sixes",
        "Ace-high straight",
        "At least three sixes",
        "Two pair",
    ];
    assert_eq!(names, shown);
    let sixes = example(
        "At least three sixes",
        &["a six would join", "the two on the board"],
        vec![singles(&[Six])],
    );
    assert_eq!(left[1], sixes);

    let [left, _] = against("6♥ 2♣", "A♥ J♠ 6♣ K♦ 6♠", 5);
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
    assert_eq!(left[0], full_house);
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
            &["any of them would make", "a higher two pair than yours"],
            vec![ways(&[(
                "a pair of these",
                WayShows::TwoOf(ranks(&[Ace, Queen, Jack, Ten, Nine, Eight, Seven, Six]))
            )])]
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
/// the sixes, with the twos on the board, and by a six and a five. Those two are another way, so they stand
/// beside the pairs.
#[test]
fn two_different_cards_are_a_way_beside_many_pairs() {
    let [turn, _] = against("6♥ A♣", "5♥ 2♠ 6♠ 2♦ K♣", 4);
    let higher = [Ace, King, Queen, Jack, Ten, Nine, Eight, Seven];
    let expected = ways(&[
        ("a pair of these", WayShows::TwoOf(ranks(&higher))),
        ("these two", WayShows::Pairs(vec![both(Six, Five)])),
    ]);
    assert_eq!(rival(&turn[1]).picture, [expected]);
    assert_eq!(
        rival(&turn[1]).reason,
        ["either would make", "a higher two pair than yours"]
    );
}

/// Issue #216, "Hands to check": "At least two pair: a queen or a seven, or a pair, 5s or higher", "At least a
/// pair: an ace, a queen or a nine, or a pair, 10s or higher", and "At least a pair: one of five ranks, or any
/// pair". Round 7 has the words above each way and the reasons. On the last board a pair of fives or of
/// threes makes three of a kind, and beats A all the same.
#[test]
fn one_card_or_two_alike_stand_side_by_side() {
    let one_or = |ones: &[Rank], says, from| {
        let one = ("one of these", one_of(ones));
        vec![ways(&[one, (says, WayShows::Alike(from))])]
    };
    let [left, right] = against("T♦ 4♦", "4♣ J♦ 7♠ J♣ Q♥", 5);
    let names = [&left[0], &right[0], &left[1], &right[1]].map(name);
    let shown = [
        "Four jacks",
        "At least three jacks",
        "At least two pair",
        "Two pair, like yours",
    ];
    assert_eq!(names, shown);
    assert_eq!(
        left[1],
        example(
            "At least two pair",
            &["either would make a pair", "beside the one on the board"],
            one_or(&[Queen, Seven], "a pair, 5s or higher", Some(rank(Five)))
        )
    );

    let no_match = [
        "one would match a card on the board,",
        "a pair needs no match",
    ];
    let [left, right] = against("8♦ 4♠", "8♣ Q♥ A♦ 9♣ 2♥", 5);
    let names = [&left[0], &right[0], &left[1], &right[1]].map(name);
    let shown = [
        "Queen-high straight",
        "Two pair",
        "At least a pair",
        "Pair of eights, like yours",
    ];
    assert_eq!(names, shown);
    let tens = Some(rank(Ten));
    let picture = one_or(&[Ace, Queen, Nine], "a pair, 10s or higher", tens);
    assert_eq!(left[1], example("At least a pair", &no_match, picture));

    let [left, right] = against("K♥ Q♦", "A♣ T♣ 6♣ 5♦ 3♠", 5);
    let names = [&left[0], &right[0], &left[1], &right[1]].map(name);
    let shown = [
        "Ace-high flush",
        "Three of a kind",
        "At least two pair",
        "At least a pair",
    ];
    assert_eq!(names, shown);
    let picture = one_or(&[Ace, Ten, Six, Five, Three], "any pair", None);
    assert_eq!(right[1], example("At least a pair", &no_match, picture));
}

/// "The lowest pair from which every higher one would beat the owner too", and "when only one pair counts,
/// that pair under this pair". With queens and an ace only kings and aces are higher pairs, and one heart
/// beside the four on the board makes more. With kings and queens only a pair of aces makes a higher two
/// pair, and with the ace of clubs a flush.
#[test]
fn pairs_that_are_the_only_way_stand_under_their_words() {
    let [left, right] = against("Q♣ A♠", "Q♥ J♥ T♦ 8♥ 6♥", 5);
    let mut plates = left.iter().chain(&right).map(rival);
    let pair = plates.find(|it| it.name == "At least a pair").expect("one");
    let kings = WayShows::Alike(Some(rank(King)));
    assert_eq!(pair.picture, [ways(&[("a pair, kings or higher", kings)])]);
    assert_eq!(
        pair.reason,
        ["any such pair would make", "a higher pair than yours"]
    );

    let [left, right] = against("K♠ A♥", "Q♥ 9♣ K♣ Q♣ 2♣", 5);
    let mut plates = left.iter().chain(&right).map(rival);
    let two_pair = plates.find(|it| it.name == "At least two pair");
    let two_pair = two_pair.expect("one");
    let aces = WayShows::Alike(Some(rank(Ace)));
    assert_eq!(two_pair.picture, [ways(&[("this pair", aces)])]);
    assert_eq!(
        two_pair.reason,
        ["two aces would make", "a higher two pair than yours"]
    );
}

/// "A full house lists its pairs, because a higher pair may not make one." On 8♠ 8♣ 9♥ 3♦ 3♥ an eight or a
/// three makes one, and so do two nines. On 9♥ 9♣ 6♦ 2♠ 9♦ every pair above the tens does, more than three.
#[test]
fn a_full_house_lists_its_pairs_beside_the_single_cards() {
    let full_house = |plates: [Vec<Plate>; 2]| {
        let plates = plates.concat();
        let mut examples = plates.iter().map(rival);
        let found = examples.find(|it| it.name == "At least a full house");
        found.expect("one").clone()
    };
    let few = full_house(against("5♣ A♦", "8♠ 8♣ 9♥ 3♦ 3♥", 5));
    let either = ["either would make three", "of one rank and two of another"];
    let expected = ways(&[
        ("one of these", one_of(&[Eight, Three])),
        ("this pair", WayShows::Pairs(vec![both(Nine, Nine)])),
    ]);
    assert_eq!(few.picture, [expected]);
    assert_eq!(few.reason, either);

    let many = full_house(against("8♠ T♠", "9♥ 9♣ 6♦ 2♠ 9♦", 5));
    let [Row::Ways(ways)] = &many.picture[..] else {
        panic!("{many:?}");
    };
    let says: Vec<&str> = ways.iter().map(|it| &*it.says).collect();
    assert_eq!(says, ["one of these", "a pair of these"]);
    assert!(matches!(ways[1].shows, WayShows::TwoOf(_)), "{many:?}");
    assert_eq!(many.reason, either);
}

/// Author-derived from "High-hand order". Q♦ T♠ on Q♣ 2♦ 6♦ 2♥ K♠ are queens and twos with a king. A king
/// makes kings and twos, a pair of aces aces and twos, and a queen and a six queens and sixes. Kings are
/// the lowest pair above the queens, but whoever has them has three on that board, so aces are the lowest
/// that this panel is about. A queen alone would make the owner's own pair beside the twos, so the reason
/// for all three is the higher two pair.
#[test]
fn a_third_way_stands_beside_the_two() {
    let [left, right] = against("Q♦ T♠", "Q♣ 2♦ 6♦ 2♥ K♠", 5);
    let mut plates = left.iter().chain(&right).map(rival);
    let two_pair = plates.find(|it| it.name == "At least two pair");
    let two_pair = two_pair.expect("one");
    let expected = ways(&[
        ("this card", one_of(&[King])),
        ("this pair", WayShows::Alike(Some(rank(Ace)))),
        ("these two", WayShows::Pairs(vec![both(Queen, Six)])),
    ]);
    assert_eq!(two_pair.picture, [expected]);
    assert_eq!(
        two_pair.reason,
        ["any of them would make", "a higher two pair than yours"]
    );
}

/// Issue #216: "What the words say is true for every pair that a rival could hold." Two pairs lie on
/// 9♣ 9♦ 5♠ 5♥ K♣, so nothing there goes "beside the one on the board". A king makes kings and nines, and a
/// pair of sixes or a higher one makes two pair above nines and fives. Above queens and nines there are only
/// a king and a pair of aces: two kings make a full house.
#[test]
fn a_board_with_two_pairs_has_no_one_pair_to_stand_beside() {
    let hands = [
        ("2♣ 3♥", "a pair, 6s or higher", Six),
        ("Q♠ Q♥", "this pair", Ace),
    ];
    for (own, says, lowest) in hands {
        let [left, right] = against(own, "9♣ 9♦ 5♠ 5♥ K♣", 5);
        let mut plates = left.iter().chain(&right).map(rival);
        let two_pair = plates.find(|it| it.name == "At least two pair");
        let two_pair = two_pair.expect("one");
        let expected = ways(&[
            ("this card", one_of(&[King])),
            (says, WayShows::Alike(Some(rank(lowest)))),
        ]);
        assert_eq!(two_pair.picture, [expected], "{own}");
        assert_eq!(
            two_pair.reason,
            ["either would make", "a higher two pair than yours"],
            "{own}"
        );
    }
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
            vec![Row::Ones(vec![hearts])]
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
            vec![Row::Pairs(vec![[ace, hearts]])]
        )]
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

/// Author-derived from "High-hand order". On 5♠ 4♥ 3♦ 4♣ A has a pair of fours with 8 5 3. A nine or more
/// beats the eight. A six beats the five, whatever comes with it: beside a two or a seven it even makes
/// a straight. A seven does only with an eight. So two lines beat the five, and each is told.
#[test]
fn every_line_is_told_where_two_of_them_beat_one_card_of_yours() {
    let [turn, _] = against("8♣ 2♦", "5♠ 4♥ 3♦ 4♣ K♥", 4);
    assert_eq!(
        turn[1],
        example(
            "At least your pair of fours",
            &[
                "from the top, the rows would beat",
                "your eight, five and five"
            ],
            vec![
                singles(&[Ace, King, Queen, Jack, Ten, Nine]),
                singles(&[Six]),
                Row::Pairs(vec![both(Eight, Seven)]),
            ]
        )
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
/// one when fewer than two kinds beat the owner." The first is a royal flush. In the second four
/// kings are stronger than A's kings full of sevens, but A holds one of the kings, so no rival could
/// have them. In the third A has all four, and only two aces make a higher four.
#[test]
fn a_side_with_no_example_says_so() {
    let nothing = "Nothing that a rival could hold would beat you now.";
    let [flop, _] = against("A♠ K♠", "Q♠ J♠ T♠ 2♦ 3♦", 3);
    assert_eq!(flop, [Plate::Plain(nothing.to_owned())]);
    let river = against("A♠ K♠", "Q♠ J♠ T♠ 2♦ 3♦", 5);
    let as_good = "Your hand is as good as any that a rival could hold.";
    let neither = [nothing, as_good].map(|said| vec![Plate::Plain(said.to_owned())]);
    assert_eq!(river, neither);
    assert_eq!(against("K♦ 7♣", "K♠ K♥ 7♦ 4♣ 2♠", 5), neither);
    let [left, right] = against("K♦ K♣", "K♠ K♥ A♦ A♣ 2♠", 5);
    assert_eq!(left.iter().map(name).collect::<Vec<_>>(), ["Four aces"]);
    let nothing_else = "Nothing else that a rival could hold would beat you now.";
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
