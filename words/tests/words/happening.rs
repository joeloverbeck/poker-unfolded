//! What has happened, what the hand waits for, and what is in the middle, one moment at a time.

use poker_unfolded::{Action, BetweenHands, Refusal, Seat, SubmissionBetweenHands, View};
use poker_words as words;

use super::support::{
    BOARD, DEAL, TO_THE_FLOP, TO_THE_RIVER_BY_80, at_88_then, expect, plain, play, seated,
    table_of, view_of, views,
};

/// The key's worked hand to its end: A's view at every moment.
fn worked() -> Vec<View> {
    views(&at_88_then(DEAL, &TO_THE_RIVER_BY_80))
}

/// What the hand waits for at this moment.
fn waits(view: &View) -> String {
    plain(&words::situation(view))
}

/// The latest event at this moment, in the window's words.
fn latest(view: &View) -> String {
    let event = view.history.last().expect("something has happened");
    plain(&words::happened(view, event))
}

/// Key, "Complete diagnostic deal": "D has the button, A the small blind and B the big blind",
/// so C is first and A gets the first card. Key, "Turn order and amounts": D "has 0 committed, owes
/// 2", B "may check", and "Checks and calls finish preflop". `house-rules.md`, "The button and
/// deal": "deal one face-down card per member in clockwise order, then another in the same order",
/// and "burn one concealed card, deal the three flop cards together".
///
/// Issue #181: "The line above the buttons says the last thing that was done and, when it isn't the
/// owner's turn, who decides."
#[test]
fn up_to_the_flop_the_hand_says_what_it_waits_for_and_what_was_dealt() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    let views = views(&evening);
    let [start, small, big, calla, dorn, you, bram, flop] = &views[..] else {
        panic!("two blinds, four actions and the flop: {views:#?}");
    };
    assert_eq!(waits(start), "The two blinds come first.");
    assert_eq!(
        waits(small),
        "You post the small blind, 1. The big blind comes next."
    );
    expect(
        &latest(big),
        &["two cards each, face down, one at a time clockwise from you"],
    );
    assert_eq!(
        waits(big),
        "Bram posts the big blind, 2. Calla decides first."
    );
    assert_eq!(waits(calla), "Calla calls 2. Dorn decides.");
    assert_eq!(waits(dorn), "Dorn calls 2. You have 1 in.");
    assert_eq!(waits(you), "You call 1. Bram decides, with nothing to add.");
    assert_eq!(
        waits(bram),
        "Bram checks. Betting in this round is over. The next cards come."
    );
    assert_eq!(
        waits(flop),
        "The flop is dealt. Nobody has bet in this round."
    );
    expect(
        &latest(flop),
        &[
            "One card is burned unseen",
            "The flop: ace of hearts, jack of spades and six of clubs",
        ],
    );
}

/// Key, "Turn order and amounts": after C's all-in call "Nobody has an outstanding response, so
/// finish the board", with "A's unmatched 12 returned" first. `house-rules.md`, "Ending the
/// hand": "Resolve the highest side pot first, working down to the main pot."
#[test]
fn once_nobody_can_bet_the_hand_says_each_step_to_its_end() {
    let called = worked();
    let [.., matched, returned, river, shown, side, main] = &called[..] else {
        panic!("the hand is over: {called:#?}");
    };
    assert_eq!(
        waits(matched),
        "Calla calls 68, all-in. Nobody has a wager left. The unmatched chips go back."
    );
    assert_eq!(
        waits(returned),
        "12 go back to you. Nobody has a wager left. The rest of the board comes."
    );
    assert_eq!(
        waits(river),
        "The river is dealt. The board is complete. The cards are shown next."
    );
    assert_eq!(
        waits(shown),
        "The cards are shown. The pots are awarded next, the side pot first."
    );
    assert_eq!(
        waits(side),
        "The side pot, 136, is split. The next pot is awarded next."
    );
    assert_eq!(waits(main), "The hand is over.");
    // Key, "If A folds instead": "forming one pot of 88".
    let folded = views(&at_88_then(DEAL, &[Action::Fold]));
    let [.., shown, awarded] = &folded[..] else {
        panic!("the hand is over: {folded:#?}");
    };
    assert_eq!(
        waits(shown),
        "The cards are shown. The pot is awarded next."
    );
    assert_eq!(waits(awarded), "The hand is over.");
}

/// Key, "Turn order and amounts": the pot is 98 when the flop closes and 178 after A's bet of 80
/// on the turn. Key, "Settlement": the awards of 136 and 98 are all of the 234.
#[test]
fn the_middle_says_when_its_chips_came_in_and_when_they_are_gone() {
    let called = worked();
    let sources = |view| plain(&words::pot_sources(view));
    let bet = called.iter().find(|view| view.pot.total() == 178);
    expect(&sources(bet.expect("A bets 80")), &["98 earlier + 80 now"]);
    let [start, .., end] = &called[..] else {
        panic!("a whole hand: {called:#?}");
    };
    expect(&sources(start), &["nothing in yet"]);
    expect(&sources(end), &["all of it awarded"]);
}

/// Key, "Settlement", the column "Final": 168, 98, 68 and 198.
#[test]
fn the_closing_stacks_say_what_each_member_ends_with() {
    let called = worked();
    let end = called.last().expect("a whole hand");
    let said = words::closing_stacks(end).expect("the hand is settled");
    expect(
        &plain(&said),
        &[
            "You end with 168",
            "Bram with 98",
            "Calla with 68",
            "Dorn with 198",
        ],
    );
}

/// Key, "Short cases", "Top-up, rebuy and departure": a member with 200 "falls to 37 and pays 163
/// to top up to 200". How the 163 are lost, to three kings or to two pair, is this test's own.
#[test]
fn a_top_up_says_who_buys_how_many_chips() {
    let members = [(Seat::A, 200, "A♣ Q♦"), (Seat::B, 200, "K♥ K♦")];
    let hands = [
        ("K♠ 9♥ 7♦ 4♣ 2♠", Seat::A, "You buy 163"),
        ("A♠ Q♥ 7♦ 4♣ 2♠", Seat::B, "Bram buys 163"),
    ];
    for (board, seat, said) in hands {
        let mut evening = seated(Seat::A, &members, board);
        play(&mut evening, &[Action::Raise { to: 163 }, Action::Call]);
        play(&mut evening, &[Action::Check; 6]);
        let top_up = SubmissionBetweenHands {
            after_hand: 1,
            seat,
            choice: BetweenHands::TopUp,
        };
        assert_eq!(evening.submit_between_hands(top_up), Ok(163));
        expect(&latest(&view_of(&evening)), &[said]);
    }
}

/// Issue #99: a member at another seat is told the same events, and "you" is then that member.
/// C decides first, being next after the big blind at B.
#[test]
fn the_words_speak_to_whoever_the_view_is_for() {
    let mut evening = table_of([200; 4], DEAL, BOARD);
    let first = Seat::C;
    play(&mut evening, &[Action::Raise { to: 6 }]);
    for seat in [Seat::A, Seat::B, Seat::C, Seat::D] {
        let view = evening.view(seat).expect("everybody is there");
        let said = plain(&latest(&view));
        let expected = match seat == first {
            true => "You raise to 6, adding 6.".to_owned(),
            false => format!("{} raises to 6, adding 6.", view.members[&first].name),
        };
        assert_eq!(said, expected);
        let too_much = words::judged(&view, seat, Refusal::AboveTheStack { most: 200 });
        assert_eq!(plain(&too_much), "All your chips make 200.");
    }
}
