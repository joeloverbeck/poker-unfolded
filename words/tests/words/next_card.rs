//! The plates of what the next card could do, and of what the board could give two private cards.
//! Issue #134 has the worked cases. The wording follows the boards of T in round 3 of `art/rounds`,
//! with a "would" in each line. What a rival makes is author-derived from "High-hand order" in
//! `house-rules.md`.

use poker_unfolded::{Card, Help, Holding, Rank, Suit, Unseen};
use poker_words as words;
use words::{Example, ForARival, Plate, Row, Side, ToCome};

use super::support::{
    checked_down, named_by_a_but, named_in, table_of, view_of, view_with_a_board_of,
};

use Rank::*;
use Suit::*;

fn rank(rank: Rank) -> Unseen {
    Unseen::Rank(rank)
}

fn lines(said: &[&str]) -> Vec<String> {
    said.iter().map(|&line| line.to_owned()).collect()
}

/// The next card, of any suit but these.
fn next(shows: Unseen, struck: &[Suit]) -> ToCome {
    ToCome::Next {
        shows,
        struck: struck.to_vec(),
    }
}

/// A rival's hand after a next card, with these cards of theirs.
fn hurts(to_come: ToCome, theirs: Row, name: &str, reason: &[&str]) -> Plate {
    Plate::Rival(Example {
        to_come,
        picture: vec![theirs],
        name: name.to_owned(),
        makes: named_in(name),
        reason: lines(reason),
        but: None,
    })
}

/// A hand that a next card would give A.
fn helps(to_come: ToCome, name: &str, reason: &[&str], but: &[&str]) -> Plate {
    Plate::Yours(Example {
        to_come,
        picture: Vec::new(),
        name: name.to_owned(),
        makes: named_in(name),
        reason: lines(reason),
        but: (!but.is_empty()).then(|| ForARival {
            makes: named_by_a_but(&but.join(" "), name),
            said: lines(but),
        }),
    })
}

fn two(one: Unseen, other: Unseen) -> Row {
    Row::Each(vec![Holding::Two(one, other)])
}

/// Cards that are each enough.
fn one_of(these: &[Unseen]) -> Row {
    Row::Each(these.iter().copied().map(Holding::One).collect())
}

fn a_pair_of(of: Rank) -> Row {
    two(rank(of), rank(of))
}

fn two_of(suit: Suit) -> Row {
    two(Unseen::Suit(suit), Unseen::Suit(suit))
}

/// What the next card could do while A holds `own` and so many cards of the board lie there.
fn plates(own: &str, board: &str, cards: usize) -> Vec<Plate> {
    let evening = checked_down(own, board);
    let help = Help::of(&view_with_a_board_of(&evening, cards));
    match words::sides(&help) {
        [_, Side::NextCard(plates)] => plates,
        other => panic!("no next card: {other:?}"),
    }
}

/// The ticket's first case, and its third, in which both hands are in one row and "the rival's is" on
/// top.
#[test]
fn a_plate_draws_the_next_card_and_the_cards_beside_it() {
    assert_eq!(
        plates("A♣ 9♦", "A♥ J♠ 6♣ K♦ 6♠", 4),
        [
            hurts(
                next(rank(Ten), &[]),
                one_of(&[rank(Queen)]),
                "Ace-high straight",
                &["a ten would give it to", "any rival with a queen"],
            ),
            helps(
                next(rank(Ace), &[]),
                "Three aces",
                &["your pair would gain a third ace"],
                &[],
            ),
        ]
    );
    assert_eq!(
        plates("8♦ 9♦", "8♠ A♥ 3♣ A♦ 2♠", 4),
        [
            hurts(
                next(rank(Seven), &[]),
                a_pair_of(Seven),
                "Full house",
                &["a seven would give it to", "any rival with two sevens"],
            ),
            helps(
                next(rank(Eight), &[]),
                "Full house",
                &["an eight would make", "three eights and two aces"],
                &[],
            ),
        ]
    );
}

/// The ticket's second case: 10♠3♠ on 10♦8♠2♠. The nine of spades would give A a flush, so it is
/// struck. "Any spade" gives A one, "but two rival spades with one above the ten beat it".
#[test]
fn a_suit_that_does_not_count_is_struck_and_the_but_line_names_your_highest() {
    assert_eq!(
        plates("T♠ 3♠", "T♦ 8♠ 2♠ K♥ 5♦", 3),
        [
            helps(
                next(Unseen::Suit(Spades), &[]),
                "Flush",
                &["any spade would be your fifth"],
                &[
                    "but two rival spades, with one",
                    "above your ten, would beat it",
                ],
            ),
            hurts(
                next(rank(Nine), &[Spades]),
                two(rank(Queen), rank(Jack)),
                "Queen-high straight",
                &[
                    "any nine but the spade would give it",
                    "to any rival with a queen and a jack",
                ],
            ),
        ]
    );
}

/// The ticket's cases with a flush for a rival. "Any" stands on both of their cards. An ace
/// gives A a pair, "but a king and a jack make a straight", and a ten one too, "but the ten of clubs
/// could give a rival a flush".
#[test]
fn a_flush_danger_shows_the_suit_and_the_gold_plate_says_but() {
    let two_clubs = hurts(
        next(Unseen::Suit(Clubs), &[]),
        two_of(Clubs),
        "Flush",
        &["any club would give it to", "any rival with two clubs"],
    );
    let ace = helps(
        next(rank(Ace), &[]),
        "Pair of aces",
        &["an ace would match your ace"],
        &[
            "but a rival\u{2019}s king and jack",
            "would make at least a straight",
        ],
    );
    assert_eq!(plates("A♦ 2♣", "T♣ Q♥ 4♣ 9♦ 9♠", 3), [two_clubs, ace]);

    let two_hearts = hurts(
        next(Unseen::Suit(Hearts), &[]),
        two_of(Hearts),
        "Flush",
        &["any heart would give it to", "any rival with two hearts"],
    );
    let ten = helps(
        next(rank(Ten), &[]),
        "Pair of tens",
        &["a ten would match your ten"],
        &["but the ten of clubs could", "give a rival a flush"],
    );
    assert_eq!(plates("3♠ T♥", "9♣ 8♥ 5♣ A♥ K♦", 4), [two_hearts, ten]);
}

/// "The stronger hand is on top", and the ticket's seventh case: four sevens for two sevens, and a
/// ten-high straight in A's own row.
#[test]
fn a_better_hand_in_your_own_row_says_that_it_is_higher() {
    let shown = plates("9♠ 8♦", "7♣ 6♥ 5♠ K♦ K♠", 3);
    let [hurts_most, helps_most] = &shown[..] else {
        panic!("two plates: {shown:?}");
    };
    assert_eq!(
        *helps_most,
        helps(
            next(rank(Ten), &[]),
            "Ten-high straight",
            &["a ten would give you a higher one"],
            &[],
        )
    );
    assert_eq!(
        *hurts_most,
        hurts(
            next(rank(Seven), &[]),
            a_pair_of(Seven),
            "Four sevens",
            &["a seven would give it to", "any rival with two sevens"],
        )
    );
}

/// Author-derived from "High-hand order". 5♥ 5♦ on 9♥ 9♠ 9♦ 5♣ is nines full of fives. The last nine gives
/// everyone four nines with one card beside them. A's is a five, so any one card above it wins. That
/// cannot be a nine, since all four lie there.
#[test]
fn a_card_that_gives_everyone_your_hand_names_the_kicker_that_any_one_card_beats() {
    let shown = plates("5♥ 5♦", "9♥ 9♠ 9♦ 5♣ K♦", 4);
    let above_the_five = [Ace, King, Queen, Jack, Ten, Eight, Seven, Six].map(rank);
    let danger = hurts(
        next(rank(Nine), &[]),
        one_of(&above_the_five),
        "Four nines, like yours",
        &[
            "with a nine on the board,",
            "any one of these would beat",
            "your five",
        ],
    );
    assert!(shown.contains(&danger), "{shown:?}");
}

/// The ticket's last case: A K Q J 10 of spades. Nothing beats it and nothing improves it.
#[test]
fn with_neither_example_a_plain_plate_says_so() {
    assert_eq!(
        plates("A♠ K♠", "Q♠ J♠ T♠ 5♦ 5♥", 3),
        [Plate::Plain(
            "No next card would improve your hand or let another rival win.".to_owned()
        )]
    );
}

/// What is said of a rival has to be true of every holding it names. 6♥ J♣ on 3♦ J♠ 2♠ 5♠ has a six-high
/// straight with a four. Seven and six then have a seven-high one, and after the 4♠ the two spades have a
/// flush, which is no higher straight. J♠ 8♥ on 3♥ 3♠ 7♥ 7♠ has jacks and sevens with a jack. A rival
/// needs a jack for that too, and beside it a nine, a ten, a queen, a king or an ace.
#[test]
fn a_but_says_no_more_than_is_true_of_every_holding() {
    let but = |own: &str, board: &str| {
        let shown = plates(own, board, 4);
        let gold = shown.iter().find_map(|plate| match plate {
            Plate::Yours(example) => example.but.as_ref().map(|but| but.said.join(" ")),
            _ => None,
        });
        gold.expect("a card helps")
    };
    assert_eq!(
        but("6♥ J♣", "3♦ J♠ 2♠ 5♠ K♦"),
        "but a rival\u{2019}s seven and six would beat it"
    );
    assert_eq!(
        but("J♠ 8♥", "3♥ 3♠ 7♥ 7♠ K♦"),
        "but a rival with a jack and a higher side card would beat it"
    );
}

/// "A gold plate says so when everyone could use the card as well." With 8♠8♥ on 8♦8♣5♠, only a
/// card above the five gives A anything, a higher side card on the board.
#[test]
fn a_gold_plate_says_when_everyone_could_use_the_card() {
    let shown = plates("8♠ 8♥", "8♦ 8♣ 5♠ K♦ K♠", 3);
    let gold = shown.iter().find_map(|plate| match plate {
        Plate::Yours(example) => Some(example),
        _ => None,
    });
    let gold = gold.expect("a higher side card helps");
    assert_eq!(gold.name, "Four eights");
    let said = gold.reason.join(" ");
    assert!(
        said.ends_with("would give you a higher side card, and everyone could use it"),
        "{said}"
    );
}

/// "Before the flop a gold plate on the left shows the pair that either card could make, or three of
/// a kind for a pair in hand; one on the right shows a flush for two cards of one suit; for two suits
/// a plain navy plate says that a flush would need four more of one suit."
#[test]
fn before_the_flop_both_sides_say_what_the_board_could_give() {
    let could_give = |own: &str| {
        let private_cards = [own, "7♣ 2♦", "4♣ 5♣", "8♣ T♦"];
        let evening = table_of([200; 4], private_cards, "3♠ 4♠ 5♠ J♠ K♠");
        match words::sides(&Help::of(&view_of(&evening))) {
            [Side::BoardCouldGive(left), Side::BoardCouldGive(right)] => [left, right],
            other => panic!("what the board could give: {other:?}"),
        }
    };
    let no_flush = Plate::Plain("A flush would need four more of one suit.".to_owned());
    assert_eq!(
        could_give("A♣ 9♦"),
        [
            vec![helps(
                ToCome::Either([rank(Ace), rank(Nine)]),
                "Pair",
                &["an ace or a nine would match yours"],
                &[],
            )],
            vec![no_flush.clone()],
        ]
    );
    assert_eq!(
        could_give("9♣ 9♦"),
        [
            vec![helps(
                next(rank(Nine), &[]),
                "Three nines",
                &["your pair would gain a third nine"],
                &[],
            )],
            vec![no_flush],
        ]
    );
    let hearts = ToCome::All(vec![Unseen::Suit(Hearts); 3]);
    let [_, right] = could_give("Q♥ 6♥");
    assert_eq!(
        right,
        [helps(
            hearts,
            "Flush",
            &["three more hearts would join your two"],
            &[]
        )]
    );
}

/// A card that is named by itself shows its own suit. 10♠ 9♠ on 8♠ 7♠ 2♦ have the jack of spades. Four
/// aces on A♠ 5♠ A♣ fall only to a straight flush. That takes two of the two, three and four of spades, with
/// the third as the next card, and of equal cards the lowest comes first.
#[test]
fn one_exact_card_is_named_with_its_suit() {
    let spade = |rank| Unseen::Card(Card { rank, suit: Spades });
    let shown = plates("T♠ 9♠", "8♠ 7♠ 2♦ K♦ K♥", 3);
    assert_eq!(
        shown[0],
        helps(
            next(spade(Jack), &[]),
            "Jack-high straight flush",
            &[
                "the jack of spades would make",
                "five in a row, all in one suit",
            ],
            &[],
        )
    );
    let shown = plates("A♦ A♥", "A♠ 5♠ A♣ K♦ K♥", 3);
    assert_eq!(
        shown[0],
        hurts(
            next(spade(Two), &[]),
            two(spade(Four), spade(Three)),
            "Five-high straight flush",
            &[
                "the two of spades would give",
                "it to any rival with the",
                "four and three of spades",
            ],
        )
    );
}
