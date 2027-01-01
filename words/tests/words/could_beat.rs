//! The plates of what could beat the owner now: which hand each names, the cards it draws and why
//! they beat the owner. Issue #133 has the worked cases, and round 3 of `art/rounds` the wording
//! that these are taken from. Where one card is enough and two alike are too, both are those of issue #216
//! and round 7. Which cards stand together, and where no sentence does, is that of issue #271 and round 10.
//! What a rival makes is author-derived from "High-hand order" in `house-rules.md`.

use poker_unfolded::{Action, Card, Evening, Help, Holding, Rank, Suit, Unseen};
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

fn both(one: Rank, other: Rank) -> Holding {
    Holding::Two(rank(one), rank(other))
}

/// Holdings of two cards, the first of each named first.
fn each(two: &[(Rank, Rank)]) -> Row {
    Row::Each(two.iter().map(|(one, other)| both(*one, *other)).collect())
}

fn pairs(of: &[Rank]) -> Row {
    Row::Each(of.iter().map(|it| both(*it, *it)).collect())
}

fn singles(of: &[Rank]) -> Row {
    Row::Each(ranks(of).into_iter().map(Holding::One).collect())
}

/// The single cards of a way.
fn one_of(these: &[Rank]) -> WayShows {
    WayShows::Each(ranks(these).into_iter().map(Holding::One).collect())
}

fn any_two_of(these: &[Rank]) -> Row {
    ways(&[("any two of these", WayShows::AnyTwo(ranks(these)))])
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

/// The ticket's three hands with something above them: two cards, three pairs of cards, and one card that
/// stays the same with a line of tiles for each card of A's. Issue #271: a sentence that only says what the
/// cards do with the board isn't there.
#[test]
fn the_worked_hands_have_the_plates_of_the_boards() {
    let [easy, _] = against("A♣ 9♦", BOARD_WITH_A_FOUR, 4);
    let straight = example("Ace-high straight", &[], vec![each(&[(Queen, Ten)])]);
    let like_yours = example(
        "Pair of aces, like yours",
        &[
            "a queen would beat your jack,",
            "a ten would beat your nine",
        ],
        vec![each(&[(Ace, Queen), (Ace, Ten)])],
    );
    assert_eq!(easy, [straight, like_yours]);

    let [long, _] = against("T♠ 3♠", "T♦ 8♠ 2♠ K♥ 5♦", 3);
    let three = example("Three of a kind", &[], vec![pairs(&[Ten, Eight, Two])]);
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
    let four = example("Four aces", &[], vec![pairs(&[Ace])]);
    let two_pair = example(
        "Two pair, like yours",
        &["any of these would beat", "your nine"],
        vec![each(&[
            (King, Eight),
            (Queen, Eight),
            (Jack, Eight),
            (Ten, Eight),
        ])],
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
        example("Two pair", &[], vec![any_two_of(&on_the_board)])
    );
    assert_eq!(
        right[0],
        example("Three of a kind", &[], vec![pairs(&on_the_board)])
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
/// a full house there, and so does a six with one of them: "a pair stands before the holding of that rank
/// with another card", and the higher card of two comes first.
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
    let sixes = example("At least three sixes", &[], vec![singles(&[Six])]);
    assert_eq!(left[1], sixes);

    let [left, _] = against("6♥ 2♣", "A♥ J♠ 6♣ K♦ 6♠", 5);
    let holdings = [
        (Ace, Ace),
        (Ace, Six),
        (King, King),
        (King, Six),
        (Jack, Jack),
        (Jack, Six),
    ];
    let full_house = example("Full house", &[], vec![each(&holdings)]);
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
/// the sixes, with the twos on the board, and by a six and a five. Each is two cards, so they stand in one
/// row, the highest first.
#[test]
fn two_different_cards_stand_among_many_pairs() {
    let [turn, _] = against("6♥ A♣", "5♥ 2♠ 6♠ 2♦ K♣", 4);
    let higher = [Ace, King, Queen, Jack, Ten, Nine, Eight, Seven];
    let higher = higher.map(|it| (it, it));
    let expected = [&higher[..], &[(Six, Five)]].concat();
    assert_eq!(rival(&turn[1]).picture, [each(&expected)]);
    assert_eq!(
        rival(&turn[1]).reason,
        ["any of these would make", "a higher two pair than yours"]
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
/// three makes one, and so do two nines. On 9♥ 9♣ 6♦ 2♠ 9♦ every pair above the tens does. What makes three of
/// one rank and two of another is for the cards to show.
#[test]
fn a_full_house_lists_its_pairs_beside_the_single_cards() {
    let full_house = |plates: [Vec<Plate>; 2]| {
        let plates = plates.concat();
        let mut examples = plates.iter().map(rival);
        let found = examples.find(|it| it.name == "At least a full house");
        found.expect("one").clone()
    };
    let few = full_house(against("5♣ A♦", "8♠ 8♣ 9♥ 3♦ 3♥", 5));
    let expected = ways(&[
        ("one of these", one_of(&[Eight, Three])),
        ("this pair", WayShows::Each(vec![both(Nine, Nine)])),
    ]);
    assert_eq!(few.picture, [expected]);
    assert!(few.reason.is_empty());

    let many = full_house(against("8♠ T♠", "9♥ 9♣ 6♦ 2♠ 9♦", 5));
    let [Row::Ways(ways)] = &many.picture[..] else {
        panic!("{many:?}");
    };
    let says: Vec<&str> = ways.iter().map(|it| &*it.says).collect();
    assert_eq!(says, ["one of these", "one of these pairs"]);
    let WayShows::Each(pairs) = &ways[1].shows else {
        panic!("{many:?}");
    };
    let is_pair = |it: &Holding| matches!(it, Holding::Two(one, other) if one == other);
    assert!(pairs.len() > 3 && pairs.iter().all(is_pair), "{many:?}");
    assert!(many.reason.is_empty());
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
        ("these two", WayShows::Each(vec![both(Queen, Six)])),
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
        example("Flush", &[], vec![Row::Each(vec![Holding::One(hearts)])])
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
            vec![Row::Each(vec![Holding::Two(ace, hearts)])]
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
                each(&[(Eight, Seven)]),
            ]
        )
    );
}

/// Issue #271, "Hands to check".
#[test]
fn the_cards_of_each_holding_stand_together() {
    // Four holdings on the turn, and the kicker beside the fours.
    let (own, board) = ("J♦ 4♠", "4♥ K♠ 9♠ 4♦ 6♣");
    let [turn, _] = against(own, board, 4);
    let of_kings_and_nines = [(King, King), (King, Four), (Nine, Nine), (Nine, Four)];
    let like_yours = example(
        "Three fours, like yours",
        &[
            "an ace would beat your king,",
            "a queen would beat your jack",
        ],
        vec![each(&[(Ace, Four), (Queen, Four)])],
    );
    let full_house = example("Full house", &[], vec![each(&of_kings_and_nines)]);
    assert_eq!(turn, [full_house, like_yours.clone()]);
    let [left, right] = against(own, board, 5);
    let with_sixes = [&of_kings_and_nines[..], &[(Six, Six), (Six, Four)]].concat();
    assert_eq!(left, [example("Full house", &[], vec![each(&with_sixes)])]);
    assert_eq!(right, [like_yours]);

    let [left, right] = against("A♥ 7♦", "2♥ T♠ K♥ 9♦ Q♥", 5);
    let on_the_board = [King, Queen, Ten, Nine, Two];
    let hearts = Unseen::Suit(Suit::Hearts);
    let flush = Row::Each(vec![Holding::Two(hearts, hearts)]);
    assert_eq!(left[0], example("King-high flush", &[], vec![flush]));
    let two_pair = vec![any_two_of(&on_the_board)];
    assert_eq!(left[1], example("At least two pair", &[], two_pair));
    let three = vec![pairs(&on_the_board)];
    assert_eq!(right[0], example("Three of a kind", &[], three));
    let pair = ways(&[
        ("one of these", one_of(&on_the_board)),
        ("any pair", WayShows::Alike(None)),
    ]);
    assert_eq!(rival(&right[1]).picture, [pair]);

    // "K, Q, J or 10, then 8, then a 6 with 5, 4 or 3, each in a row of its own."
    let [flop, _] = against("2♦ 6♥", "7♠ 9♥ A♠ K♣ Q♦", 3);
    let high = rival(&flop[1]);
    assert_eq!(high.name, "At least your ace high");
    let rows = vec![
        singles(&[King, Queen, Jack, Ten]),
        singles(&[Eight]),
        Row::Beside(rank(Six), vec![ranks(&[Five, Four, Three])]),
    ];
    assert_eq!(high.picture, rows);
}

/// Issue #271: "Any two of three or four cards are drawn as every holding. Five or more stand in one row under
/// any two of these." A's king is the best kicker beside the aces, so two pair is the kind just above theirs.
#[test]
fn any_two_of_a_few_cards_are_every_holding() {
    let (own, board) = ("A♣ K♦", "A♥ T♣ 6♠ 3♦ 8♥");
    let two_pair = |cards| {
        let plates = against(own, board, cards).concat();
        let mut examples = plates.iter().filter_map(|plate| match plate {
            Plate::Rival(example) => Some(example),
            _ => None,
        });
        let found = examples.find(|it| it.name == "Two pair");
        found.expect("the plate").clone()
    };
    let of_three = [(Ace, Ten), (Ace, Six), (Ten, Six)];
    assert_eq!(two_pair(3).picture, [each(&of_three)]);
    let of_four = [
        (Ace, Ten),
        (Ace, Six),
        (Ace, Three),
        (Ten, Six),
        (Ten, Three),
        (Six, Three),
    ];
    assert_eq!(two_pair(4).picture, [each(&of_four)]);
    let of_five = any_two_of(&[Ace, Ten, Eight, Six, Three]);
    assert_eq!(two_pair(5).picture, [of_five]);
}

/// Issue #271: "Where the sentence speaks of rows, each row still holds just the cards that it speaks of", and
/// "everything fits". Eight ranks beat A's five on 2♥ 5♦ 9♥, more than a row has room for, so they take two
/// rows, and the sentence counts both.
#[test]
fn a_row_with_no_room_is_two_that_the_sentence_counts() {
    let [flop, _] = against("9♣ 3♦", "2♥ 5♦ 9♥ J♠ K♣", 3);
    let nines = example(
        "Pair of nines, like yours",
        &[
            "from the top, the rows would beat",
            "your five, five and three",
        ],
        vec![Row::Beside(
            rank(Nine),
            vec![
                ranks(&[Ace, King, Queen, Jack]),
                ranks(&[Ten, Eight, Seven, Six]),
                ranks(&[Four]),
            ],
        )],
    );
    assert_eq!(flop[1], nines);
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
