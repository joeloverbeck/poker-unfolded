//! What has happened, what the hand waits for, and what is in the middle, one moment at a time.

use poker_unfolded::{Action, BetweenHands, Refusal, Seat, SubmissionBetweenHands, View};
use poker_words as words;
use staged_hand::{Next, StagedHand};

use super::support::{
    BOARD, DEAL, TO_THE_FLOP, TO_THE_RIVER_BY_80, at_88_then, expect, plain, play, seated,
    table_of, view_of, views,
};

/// The key's worked hand to its end: A's view at every moment.
fn worked() -> Vec<View> {
    views(&at_88_then(DEAL, &TO_THE_RIVER_BY_80))
}

/// What the hand waits for at this moment of a hand that goes on.
fn waits(view: &View) -> String {
    plain(&words::situation(view, Next::Continue))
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
#[test]
fn up_to_the_flop_the_hand_says_what_it_waits_for_and_what_was_dealt() {
    let mut evening = table_of([200, 32, 100, 200], DEAL, BOARD);
    play(&mut evening, &TO_THE_FLOP);
    let views = views(&evening);
    let [start, small, big, calla, _dorn, you, bram, flop] = &views[..] else {
        panic!("two blinds, four actions and the flop: {views:#?}");
    };
    expect(&waits(start), &["The two blinds come first"]);
    expect(&waits(small), &["The big blind comes next"]);
    expect(
        &latest(big),
        &["two cards each, face down, one at a time clockwise from you"],
    );
    expect(
        &waits(big),
        &["Calla decides first, being next after the big blind"],
    );
    expect(
        &waits(calla),
        &["Dorn decides", "asks for 2", "Dorn has 0 in"],
    );
    expect(&waits(you), &["Bram decides, with nothing to add"]);
    expect(
        &waits(bram),
        &["Betting in this round is over", "The next cards come"],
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
    let [.., matched, returned, _river, shown, side, _main] = &called[..] else {
        panic!("the hand is over: {called:#?}");
    };
    expect(
        &waits(matched),
        &["Nobody has a wager left", "The unmatched chips go back"],
    );
    expect(
        &waits(returned),
        &["Nobody has a wager left", "The rest of the board comes"],
    );
    expect(
        &waits(shown),
        &["The pots are awarded next, the side pot first"],
    );
    expect(&waits(side), &["The next pot is awarded next"]);
    // Key, "If A folds instead": "forming one pot of 88".
    let folded = views(&at_88_then(DEAL, &[Action::Fold]));
    let [.., shown, _awarded] = &folded[..] else {
        panic!("the hand is over: {folded:#?}");
    };
    expect(&waits(shown), &["The pot is awarded next"]);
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

/// Key, "Turn order and amounts": before the flop C may "raise to 4–100". `house-rules.md`,
/// "House action boundary": "Reject illegal, duplicate, stale and out-of-turn submissions
/// without affecting the current decision."
#[test]
fn a_prepared_response_that_the_game_refuses_stops_play_and_says_why() {
    let too_much = |_: &View| Some(Action::Raise { to: 500 });
    let hand = StagedHand::with(staged_hand::table(), staged_hand::cards(), too_much);
    let mut hand = hand.expect("the worked deal is legal");
    while hand.next() == Next::Continue {
        hand.go_on();
    }
    let Next::Stopped(why) = hand.next() else {
        panic!("play stops: {:?}", hand.next());
    };
    let said = plain(&words::stopped(hand.view(), why));
    expect(
        &said,
        &["prepared for Calla, to raise to 500, is not legal here"],
    );
    expect(&said, &["The most here is 100"]);
    expect(&said, &["Play stops here", "The decision stays with Calla"]);
    expect(&said, &["Nobody has acted for them", "no chips have moved"]);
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
