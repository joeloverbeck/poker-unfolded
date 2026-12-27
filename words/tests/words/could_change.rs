//! What the board could still do for A's cards, one example at a time: the next cards, and every
//! holding that already beats A's cards.

use poker_unfolded::{Action, Evening, Help, Seat};
use poker_words as words;

use super::support::{
    BOARD, DEAL, TO_THE_FLOP, TO_THE_RIVER_BY_80, at_88_then, checked_down, plain, play, seated,
    table_of, view_after_your_fold, view_of, view_with_a_board_of,
};

/// From A's decision at 88 to the river, where A decides again: A calls and checks the turn, and
/// so does Calla.
const TO_THE_RIVER_DECISION: [Action; 3] = [Action::Call, Action::Check, Action::Check];

/// Every example that Help offers while the board has this many cards.
fn examples(evening: &Evening, cards: usize) -> Vec<String> {
    let help = Help::of(&view_with_a_board_of(evening, cards));
    let examples = words::could_change(&help).expect("Help has examples to offer");
    examples.iter().map(|it| plain(it)).collect()
}

/// Fails unless one of the examples has every one of `facts`.
fn one_says(examples: &[String], facts: &[&str]) {
    let found = examples
        .iter()
        .any(|example| facts.iter().all(|fact| example.contains(fact)));
    assert!(found, "no example says {facts:?}: {examples:#?}");
}

/// Key, "The hand as each member can see it": on the flop "An unseen ace with queen could beat
/// it", and "On the turn K♦ replaces 6♣; Q and T in a rival's hand could now make a straight".
/// play.md, the K♦ row: "Someone holding queen and ten could already have a straight." Spec #36:
/// "Keep other examples and current threats available in Help at reading speed."
#[test]
fn every_holding_that_beats_your_cards_now_is_an_example() {
    let evening = at_88_then(DEAL, &[Action::Call]);
    let flop = examples(&evening, 3);
    one_says(
        &flop,
        &["a rival holding", "an ace and a queen", "beat you now"],
    );
    // It is a pair of aces like A's, and only the queen beside it is higher.
    one_says(
        &flop,
        &[
            "The same pair of aces, and their king or queen is higher than your jack",
            "an ace and a queen",
        ],
    );
    let turn = examples(&evening, 4);
    one_says(&turn, &["straight", "a queen and a ten", "beat you now"]);
    // The pair of aces with the queen beside it beats A's on the turn too.
    one_says(&turn, &["an ace and a queen", "beat you now"]);
}

/// Each made hand that beats A's two pair, aces and sixes with a king, on the river's board, and
/// the holding that makes it, the strongest first. Only a six can make more than is said of it. Two are the key's: "A six in a rival's hand
/// gives at least three sixes", and "Q and T in a rival's hand could now make a straight", which
/// the river leaves there. The rest is author-derived from "High-hand order" in the rules.
const BEATS_ACES_AND_SIXES: [(&str, &str); 11] = [
    ("four sixes", "two sixes"),
    ("full house, aces and sixes", "two aces"),
    ("full house, kings and sixes", "two kings"),
    ("full house, jacks and sixes", "two jacks"),
    ("full house, sixes and aces", "an ace and a six"),
    ("full house, sixes and kings", "a king and a six"),
    ("full house, sixes and jacks", "a jack and a six"),
    ("ace-high straight", "a queen and a ten"),
    ("at least three sixes", "a six"),
    ("two pair, aces and kings", "an ace and a king"),
    ("two pair, aces and jacks", "an ace and a jack"),
];

/// Fails unless the examples are those holdings in that order, each said to beat `yours` now.
#[track_caller]
fn all_eleven_beat(river: &[String], yours: &str) {
    assert_eq!(river.len(), BEATS_ACES_AND_SIXES.len(), "{river:#?}");
    for (example, (made, holding)) in river.iter().zip(BEATS_ACES_AND_SIXES) {
        let holding = format!("holding {holding} would beat {yours} now");
        let example = example.to_lowercase();
        assert!(example.contains(made), "{made:?} is missing: {example}");
        assert_eq!(example.contains("at least"), made.contains("at least"));
        assert!(
            example.contains(&holding),
            "{holding:?} is missing: {example}"
        );
    }
}

/// Key, "The hand as each member can see it": "The river is final." `house-rules.md`, "Cards and
/// explanations": "compare on this board with possible rival holdings".
#[test]
fn at_your_river_decision_help_names_the_holdings_that_beat_your_hand() {
    let evening = at_88_then(DEAL, &TO_THE_RIVER_DECISION);
    let decision = view_of(&evening).decision.expect("a decision is pending");
    assert_eq!(decision.seat, Seat::A);
    all_eleven_beat(&examples(&evening, 5), "you");
}

/// The same holdings, where no decision is left to A before the cards are shown. Key, "River
/// before disclosure": "the board is complete and the award is still unknown. A remains folded."
#[test]
fn on_the_river_help_names_them_until_the_cards_are_shown() {
    let bet_80 = at_88_then(DEAL, &TO_THE_RIVER_BY_80);
    all_eleven_beat(&examples(&bet_80, 5), "you");
    let folded = at_88_then(DEAL, &[Action::Fold]);
    all_eleven_beat(&examples(&folded, 5), "your cards");
}

/// Author-derived from `house-rules.md`, "Cards and explanations": "Once the river arrives, stop
/// proposing future draws", so the heading speaks of change on the flop and the turn alone.
#[test]
fn the_heading_speaks_of_change_only_while_a_card_is_to_come() {
    let lines: [&[Action]; 3] = [&TO_THE_RIVER_DECISION, &TO_THE_RIVER_BY_80, &[Action::Fold]];
    for line in lines {
        let evening = at_88_then(DEAL, line);
        let heading = |cards| {
            let help = Help::of(&view_with_a_board_of(&evening, cards));
            words::could_change_heading(&help).to_lowercase()
        };
        for cards in [3, 4] {
            assert!(heading(cards).contains("change"), "{line:?}, {cards} cards");
        }
        assert!(heading(5).contains("beat your hand"), "{line:?}");
        assert!(!heading(5).contains("change"), "{line:?}");
    }
}

/// The river's examples at the three moments: A's decision, after the bet of 80, and after the
/// fold at 88.
fn on_the_river(own: [&str; 4]) -> [Vec<String>; 3] {
    let lines: [&[Action]; 3] = [&TO_THE_RIVER_DECISION, &TO_THE_RIVER_BY_80, &[Action::Fold]];
    lines.map(|line| examples(&at_88_then(own, line), 5))
}

/// `house-rules.md`, "Cards and explanations": "Once the river arrives, stop proposing future
/// draws." Each example is of what a rival could hold now, and of nothing else.
#[test]
fn no_river_example_speaks_of_a_card_to_come() {
    for examples in on_the_river(DEAL) {
        for example in examples {
            assert!(example.contains("a rival holding"), "{example}");
            assert!(example.contains("now"), "{example}");
            for of_a_draw in ["give", "make your", "to come", "next", "turn"] {
                assert!(!example.contains(of_a_draw), "{of_a_draw:?}: {example}");
            }
        }
    }
}

/// `house-rules.md`, "House information boundary": "Concealed cards of other members" cannot
/// affect Help. The two other deals are the key's: "With B's alternate Q♥ 5♥" and "With D's
/// alternate Q♣ T♣", whose cards are then one of the holdings that Help names.
#[test]
fn the_rivers_examples_do_not_tell_what_a_rival_holds() {
    let [a, b, c, d] = DEAL;
    let worked = on_the_river(DEAL);
    assert_eq!(on_the_river([a, "Q♥ 5♥", c, d]), worked);
    assert_eq!(on_the_river([a, b, c, "Q♣ T♣"]), worked);
}

/// Fails if Help offers any example now.
#[track_caller]
fn silent(evening: &Evening) {
    let help = Help::of(&view_of(evening));
    assert_eq!(words::could_change(&help), None);
}

/// Key, "If A folds instead": "After disclosure A's current help can explain B's win", so what
/// a rival could hold is no longer open.
#[test]
fn once_the_cards_are_shown_no_holding_is_named() {
    silent(&at_88_then(DEAL, &TO_THE_RIVER_BY_80));
    silent(&at_88_then(DEAL, &[Action::Fold]));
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
    silent(&evening);
}

/// Folds can end a hand on the flop too, with no card to come. #47: "Help on the flop and the
/// turn reads as it did", which is silent there. Author-derived from `house-rules.md`, "Ending
/// the hand": A has folded and Calla wins, and "an uncontested winner's cards stay private", so a
/// rival's cards are still concealed.
#[test]
fn a_hand_that_ends_on_the_flop_leaves_nothing_to_say() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    play(&mut evening, &[Action::Check, Action::Check]);
    play(&mut evening, &[Action::Bet { to: 20 }]);
    play(&mut evening, &[Action::Fold; 3]);
    let view = view_of(&evening);
    assert_eq!((view.board.len(), view.decision), (3, None));
    silent(&evening);
}

/// Author-derived from "High-hand order": "ace-high is royal flush", the strongest hand there
/// is, and here it is the board's, so nobody can hold better. The deal is the key's, "Board
/// alone and odd split". Help stays silent, as #47 asks: "When nothing beats your hand, Help
/// stays silent".
#[test]
fn no_holding_is_said_to_beat_a_royal_flush_on_the_board() {
    let members = [
        (Seat::A, 20, "2♥ 3♦"),
        (Seat::B, 20, "4♥ 5♣"),
        (Seat::C, 20, "6♦ 7♥"),
    ];
    let mut evening = seated(Seat::C, &members, "A♠ K♠ Q♠ J♠ T♠");
    play(
        &mut evening,
        &[Action::Raise { to: 5 }, Action::Call, Action::Call],
    );
    play(&mut evening, &[Action::Check, Action::Check, Action::Fold]);
    play(&mut evening, &[Action::Check, Action::Check]);
    let view = view_of(&evening);
    assert_eq!(view.board.len(), 5);
    assert!(view.decision.is_some(), "the cards are not shown yet");
    silent(&evening);
}

/// Key, "If A folds instead", "Turn before disclosure": "A rival with Q and T could make a
/// straight, but no holding has been established. A remains folded."
#[test]
fn after_a_fold_help_still_names_the_holdings_that_beat_your_cards() {
    let turn = examples(&at_88_then(DEAL, &[Action::Fold]), 4);
    assert!(turn[0].contains("You have folded"), "{turn:#?}");
    one_says(&turn, &["straight", "a queen and a ten"]);
}

/// Author-derived from `house-rules.md`. "High-hand order": A's cards are still two aces after the
/// fold, and one more makes "Three matching ranks". "Betting decisions": "Fold gives up
/// eligibility for every pot", so no card wins one.
#[test]
fn after_a_fold_help_says_what_a_card_would_still_make_of_your_cards() {
    let evening = at_88_then(DEAL, &[Action::Fold]);
    let help = Help::of(&view_after_your_fold(&evening));
    let flop = words::could_change(&help).expect("Help has examples to offer");
    let facts = [
        "no card to come can win you a pot",
        "An ace would still make your cards three aces",
    ];
    for fact in facts {
        assert!(flop[0].contains(fact), "{fact:?} is missing: {flop:#?}");
    }
}

/// Key, "Settlement": "On the turn the private nine and eight were the first difference after
/// the aces, king and jack." Author-derived from `house-rules.md`, "High-hand order": with a queen
/// on the river A has A A K Q J, and so has an ace with a two, which A's nine beat before. A ten
/// makes the straight A K Q J T with it.
#[test]
fn a_card_that_replaces_your_side_card_is_said_to_cost_you_the_lead_it_gave() {
    let turn = examples(&checked_down("A♣ 9♦", BOARD), 4);
    one_says(
        &turn,
        &[
            "A queen would give your pair of aces a higher side card",
            "a rival holding a ten and a two would beat you",
            "Your nine would drop out, turning your lead over an ace and a two into a tie",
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
        &["A ten would turn your lead over an ace and a two into a tie"],
    );
    let lower = examples(&checked_down("T♣ 9♦", "8♥ 7♠ 6♦ 2♠ K♠"), 3);
    one_says(
        &lower,
        &[
            "With a ten, a rival holding a jack and a nine would beat you",
            "It would also turn your lead over a nine and a two into a tie",
        ],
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
        &[
            "With a four, a rival holding two fours would beat you",
            "A rival holding an ace and a four, who ties you now, would beat you too",
        ],
    );
    one_says(
        &turn,
        &[
            "A ten would give you an ace-high straight, and everyone could use it",
            "It would also turn your lead over two twos into a tie",
        ],
    );
}

/// Author-derived from `house-rules.md`, "High-hand order". Two nines and the nine of clubs are
/// three nines, and the ace and two of clubs are then five clubs with the five, the seven and the
/// nine: a flush, which stands above three of a kind. Aces and jacks are two pair, which three
/// sevens beat. Two queens with two tens are two pair, and so are two kings with two queens, whose
/// "Higher pair" is higher.
#[test]
fn a_danger_names_the_hand_that_would_beat_you() {
    let flop = examples(&checked_down("9♦ 9♥", "5♣ 7♣ K♦ J♠ T♠"), 3);
    one_says(
        &flop,
        &[
            "The nine of clubs would give you three nines",
            "the ace of clubs and the two of clubs would beat you with an ace-high flush.",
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
            "a king and a two would beat you with two pair, kings and queens.",
        ],
    );
}

/// Author-derived from `house-rules.md`, "High-hand order", "Higher pair, lower pair, then the
/// kicker". On 9 9 4 5 a jack and a four make 9 9 4 4 J. With another five everyone has nines and
/// fives, so the fifth card decides, and a queen is above the jack. A flush compares "all five
/// ranks descending": with the ace of hearts next, a ten and a five make A T 8 6 5, and the jack of
/// hearts with another heart has a jack in the ten's place, or that heart if it is higher.
#[test]
fn a_danger_with_your_own_made_hand_names_the_two_cards_that_decide() {
    let two_pair = examples(&checked_down("J♣ 4♠", "9♥ 9♠ 4♦ 5♣ K♦"), 4);
    one_says(
        &two_pair,
        &[
            "A five would give you two pair, nines and fives",
            "a queen and a two would beat you with the same two pair, nines and fives, \
             and their queen is higher than your jack.",
        ],
    );
    let flush = examples(&checked_down("T♥ 5♥", "8♥ 6♥ 5♠ A♥ K♠"), 3);
    one_says(
        &flush,
        &[
            "The ace of hearts would give you an ace-high flush",
            "the jack of hearts and one of the hearts would beat you with the same ace-high \
             flush, and their king, queen or jack is higher than your ten.",
        ],
    );
}

/// Author-derived from `house-rules.md`, "High-hand order". Two diamonds with Q T K of diamonds are
/// a flush under a king, but with the ace of diamonds one under an ace. On Q 9 Q 2 a queen has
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
    let evening = checked_down("A♥ T♦", "Q♣ 9♦ Q♦ 2♠ 7♦");
    one_says(
        &examples(&evening, 4),
        &["At least three queens: a rival holding a queen would beat you now."],
    );
    one_says(
        &examples(&evening, 5),
        &[
            "At least the same pair of queens, and a king or jack higher than your ten: a rival \
             holding an ace and a king or an ace and a jack would beat you now.",
        ],
    );
}

/// #116: "Where rivals would have your made hand, each example is about one card of yours, and A♦ 4♣
/// on 3♠ 8♠ 7♣ gives the two examples above." A holds A 8 7 4 3. An ace with a nine or more puts
/// that card before the eight. With a six or a five it is A 8 7 6 3 or A 8 7 5 3, above the four.
#[test]
fn each_card_of_yours_that_is_beaten_now_is_an_example_of_its_own() {
    let own = ["A♦ 4♣", "2♥ 3♥", "2♣ 3♣", "4♥ 4♦"];
    let mut evening = table_of([200; 4], own, "3♠ 8♠ 7♣ K♥ K♦");
    play(&mut evening, &TO_THE_FLOP);
    let flop = examples(&evening, 3);
    let same: Vec<&String> = flop.iter().filter(|it| it.contains("too, and")).collect();
    let expected = [
        "Ace high too, and their king, queen, jack, ten or nine is higher than your eight: a rival \
         holding an ace and a king, an ace and a queen, an ace and a jack, an ace and a ten or an \
         ace and a nine would beat you now.",
        "Ace high too, and their six or five is higher than your four: a rival holding an ace and \
         a six or an ace and a five would beat you now.",
    ];
    assert_eq!(same, expected);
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
            "Your four would drop out, turning your lead over a jack and a two into a tie: you would \
             both play the same five ranks, 9 9 5 5 J.",
        ],
    );
    let straight = examples(&checked_down("T♣ 9♦", "8♥ 7♠ 6♦ 2♠ K♠"), 3);
    one_says(
        &straight,
        &[
            "a rival holding a jack and a nine would beat you with a jack-high straight.",
            "It would also turn your lead over a nine and a two into a tie: you would both play the \
             same five ranks, 10 9 8 7 6.",
        ],
    );
    let tie_lost = examples(&checked_down("A♣ 3♦", "A♥ K♠ Q♦ J♣ 7♠"), 4);
    one_says(
        &tie_lost,
        &[
            "a rival holding two fours would beat you with three fours.",
            "A rival holding an ace and a four, who ties you now, would beat you too, with two pair, \
             aces and fours.",
        ],
    );
}

/// Key, "If A folds instead": on the flop A's cards are still A A J 9 6, and on the river A A 6 6 K.
/// A king or a queen beside an ace beats the jack, and a six with an ace, a king or a jack makes a
/// full house where any other makes three sixes.
#[test]
fn after_a_fold_the_reasons_stay() {
    let evening = at_88_then(DEAL, &[Action::Fold]);
    let help = Help::of(&view_after_your_fold(&evening));
    let flop = words::could_change(&help).expect("Help has examples to offer");
    one_says(
        &flop,
        &[
            "The same pair of aces, and their king or queen is higher than your jack: a rival holding \
             an ace and a king or an ace and a queen would beat your cards now.",
        ],
    );
    one_says(
        &examples(&evening, 5),
        &["At least three sixes: a rival holding a six would beat your cards now."],
    );
}
