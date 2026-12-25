//! An evening whose hands play by themselves, on the tables of `other_tables.rs`.
//!
//! Issue #86: "With no input at all, the next event is drawn when it is due. When nothing is due,
//! the window draws nothing." Wherever a journey watches for words, it sends the window nothing.

use std::time::{Duration, Instant};

use super::desk::{Desk, STILLS, Screen};
use super::{help_opens_and_closes, place};

const GOLD: [u8; 3] = [0xff, 0xc9, 0x4d];
const NAVY: [u8; 3] = [0x1a, 0x14, 0x33];

/// The colour of a place on the chosen still.
fn colour(screen: &Screen, x: f32, y: f32) -> [u8; 3] {
    let place = screen.still(x, y, 1.0, 1.0);
    let pixel = |at: f32| at.round() as u32;
    screen.frame.get_pixel(pixel(place.x), pixel(place.y)).0
}

/// Fails unless the middle of each card's upper edge has the colour that is said, for the five
/// cards of the board.
fn board_edges(screen: &Screen, edges: [[u8; 3]; 5]) {
    for (x, edge) in [1071.0, 1261.0, 1451.0, 1641.0, 1831.0]
        .into_iter()
        .zip(edges)
    {
        let drawn = colour(screen, x + 85.0, 1168.0);
        let near = drawn
            .iter()
            .zip(edge)
            .all(|(one, other)| one.abs_diff(other) < 24);
        assert!(near, "the card at {x} is edged in {drawn:?}, not {edge:?}");
    }
}

/// The members of the worked hand give their answers by themselves, and the end of the hand stands
/// as direction M has it. Key, the settlement: Bram wins the main pot of 98, and you and Calla
/// split the side pot of 136, 68 each.
pub fn the_worked_hand_plays_by_itself(desk: &mut Desk) {
    let opening = desk.look();
    assert_eq!(opening.control("continue"), None, "nothing to press");
    let first = desk.watch_for("Your decision");
    first.expect("You have 1 in.").expect("Dorn calls 2.");
    desk.press(&first, "call");
    desk.watch_for("The flop: ");
    let flop = desk.watch_for("Your decision");
    place(desk, &flop, "bet", "20");
    let at_88 = desk.watch_for("Bram is all-in to 30. You have 20 in.");
    at_88.expect("Dorn folds.");
    desk.press(&at_88, "call");
    desk.watch_for("The turn: ");
    let turn = desk.watch_for("Your decision");
    place(desk, &turn, "bet", "80");

    // Two seconds for the end to be seen, and then for what the owner can do.
    let award = desk.watch_for("Bram wins 98 with three of a kind");
    assert_eq!(award.control("deal").or(award.control("leave")), None);
    let end = desk.watch_for("The hand is over. Deal the next one or leave, at the top right.");
    end.expect("Bram wins 98 with three of a kind");
    end.expect("You and Calla split 136 with two pair");
    end.expect("Bram\u{2019}s three of a kind")
        .expect("three sixes");
    end.expect("+98").expect("+68");
    end.expect("The side pot, 136: 68 each from you and Calla.");
    // Bram's third six and both sixes of the board, with the ace and the king beside them.
    board_edges(&end, [GOLD, NAVY, GOLD, GOLD, GOLD]);
    desk.keep(&end, "the-end-of-the-hand");
    // The main pot went after the side pot, so why it did stands below.
    let read = desk.wheel(&end, "settled", true, 9);
    read.expect("The main pot, 98: 32 each from you, Bram and Calla; 2 from Dorn, who folded.");
    desk.keep(&read, "why-the-main-pot-went-to-bram");
    let end = desk.wheel(&read, "settled", false, 9);
    help_opens_and_closes(desk, &end, "deal");
    let back = desk.press(&end, "look back");
    back.expect("moment 19 of 20").expect_no("Bram wins 98");
    let end = desk.press(&back, "back to now");
    end.expect("Bram wins 98 with three of a kind");

    let dealt = desk.press(&end, "deal");
    dealt.expect("Hand 2").expect_no("Bram wins 98");
    let second = desk.watch_for("Your decision");
    let at_dorn = second.still(2290.0, 1010.0, 92.0, 92.0);
    let at_yours = second.still(600.0, 1286.0, 92.0, 92.0);
    assert!(
        second.changed(&end, at_dorn) > 0.5,
        "Dorn has the button no more"
    );
    assert!(second.changed(&end, at_yours) > 0.5, "it is yours now");
    desk.keep(&second, "the-second-hand");
    let leaving = desk.press(&second, "leave");
    assert_eq!(leaving.words_in("leave"), "Leaving after this hand");
    desk.press(&leaving, "fold");
    let over = desk.watch_for("You are leaving: Leave is at the top right.");
    assert_eq!(over.control("deal"), None, "no other hand");
    let dimmed = over.changed(&second, over.still(140.0, 1560.0, 150.0, 120.0));
    assert!(dimmed > 0.9, "your folded cards are dimmed");
    for x in [215.0, 461.0] {
        let edge = colour(&over, x, 1386.0);
        assert!(edge[0] < 100, "gold is for the cards that won: {edge:?}");
    }
    desk.keep(&over, "the-end-of-the-second-hand");
    desk.press_to_close(&over, "leave");
}

/// Issue #86: "While Help is open, while the owner looks back and while the table is paused, an
/// arriving answer is neither lost nor shown, and nobody after it is asked." Each member takes six
/// seconds, and each time the table is out of reach for longer.
pub fn nothing_is_pulled_away(desk: &mut Desk) {
    let ways = [
        ("Calla decides", "Calla calls 2.", "help", "close help"),
        ("Dorn decides", "Dorn calls 2.", "pause", "resume"),
    ];
    for (decides, called, away, back) in ways {
        let before = desk.watch_for(decides);
        let typed = desk.type_into(&before, "reply", "Take your");
        let gone = desk.press(&typed, away);
        std::thread::sleep(Duration::from_secs(7));
        let still = desk.look();
        assert!(still.frame == gone.frame, "nothing moves behind {away:?}");
        desk.press(&still, back);
        let now = desk.watch_for(called);
        assert_eq!(now.typed_in("reply"), "Take your", "typed and never sent");
    }
    let yours = desk.watch_for("Your decision");
    desk.press(&yours, "call");
    let bram = desk.watch_for("Bram decides");
    let back = desk.press(&bram, "look back");
    back.expect("LOOKING BACK");
    std::thread::sleep(Duration::from_secs(7));
    assert!(desk.look().frame == back.frame, "nothing moves meanwhile");
    desk.press(&back, "back to now");
    let flop = desk.watch_for("The flop: ");
    assert_eq!(flop.typed_in("reply"), "Take your");
}

/// Issue #86: after "three refusals in a row, they are seen to have dozed off, play is held, and
/// nobody acts for them. An answer that still comes to an open question counts, and they are awake
/// again." Meanwhile nothing is due, and the window draws nothing. The answer comes ten seconds
/// later, also when the window loses the keyboard in between.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn a_member_dozes_off_and_wakes() {
    let mut desk = Desk::open_on("dozing-evening", "a_member_dozes_off_and_wakes", STILLS);
    let desk = &mut desk;
    let dozing = desk.watch_for("Calla has dozed off.");
    let since = Instant::now();
    dozing.expect("Dozed off").expect_no("Deciding");
    desk.keep(&dozing, "dozed-off");
    let pictures = desk.asleep();
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(desk.asleep(), pictures, "the window sleeps");
    desk.focus_away();
    let awake = desk.watch_for("Calla calls 2.");
    let waited = since.elapsed();
    awake.expect_no("Dozed off");
    assert!(
        (Duration::from_secs(8)..Duration::from_secs(13)).contains(&waited),
        "it came after {waited:?}"
    );
    // The same answer once more changes nothing.
    desk.focus();
    let yours = desk.watch_for("Your decision");
    yours.expect("You have 1 in.");
    let pictures = desk.asleep();
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(desk.asleep(), pictures, "it waits for the owner, asleep");
}

/// Everybody goes all-in, and Bram wins it. Whoever has nothing left says whether they stay, one
/// after another, and the owner buys in by hand. Rules, "Sit down and leave".
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn whoever_has_no_chips_buys_in_again() {
    let journey = "whoever_has_no_chips_buys_in_again";
    let mut desk = Desk::open_on("all-in-evening", journey, STILLS);
    let desk = &mut desk;
    let yours = desk.watch_for("Your decision");
    desk.press(&yours, "call");
    let calla = desk.watch_for("Calla has no chips left, and is thinking about buying in again.");
    calla.expect("Thinking").expect("Bram wins 800");
    assert_eq!(calla.control("deal"), None, "not before everybody has said");
    desk.keep(&calla, "calla-thinks-about-buying-in");
    let yours = desk.watch_for("You have no chips left.");
    yours.expect("Dorn buys 200.");
    assert_eq!(yours.words_in("buy in"), "Buy in for 200");
    let bought = desk.press(&yours, "buy in");
    bought.expect("You buy 200.");
    let dealt = desk.watch_for("Deal hand 2");
    let dealt = desk.press(&dealt, "deal");
    dealt.expect("Hand 2");
}

/// Issue #86: "The button and blinds move after every hand and are drawn where they lie, at any
/// seat." Four hands, one to its showdown and three that everybody folds to a raise or a bet.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn hand_follows_hand() {
    let mut desk = Desk::open_on("quick-evening", "hand_follows_hand", STILLS);
    let desk = &mut desk;
    // The upper edge of the button at each place of the direction, from Dorn on.
    let places = [
        (2290.0, 1010.0),
        (600.0, 1286.0),
        (690.0, 990.0),
        (1252.0, 902.0),
    ];
    for (hand, (x, y)) in (1..).zip(places) {
        let mut yours = desk.watch_for("Your decision");
        yours.expect(&format!("Hand {hand}"));
        for place in places {
            let white = colour(&yours, place.0 + 20.0, place.1 + 46.0)
                .iter()
                .all(|it| *it > 220);
            assert_eq!(
                white,
                place == (x, y),
                "hand {hand}: the button lies at {place:?}"
            );
        }
        let over = if hand == 2 {
            loop {
                let button = ["check", "call"]
                    .into_iter()
                    .find(|it| yours.control(it).is_some());
                desk.press(&yours, button.expect("a check or a call"));
                let now = desk.watch_for_one_of(&["Your decision", "The hand is over. Deal"]);
                match now.control("deal") {
                    Some(_) => break now,
                    None => yours = now,
                }
            }
        } else {
            let button = ["bet", "raise"]
                .into_iter()
                .find(|it| yours.control(it).is_some());
            place(desk, &yours, button.expect("a bet or a raise"), "30");
            let over = desk.watch_for("The hand is over. Deal");
            over.expect("You win ").expect(": everyone else folded");
            over
        };
        let deal = format!("Deal hand {}", hand + 1);
        assert_eq!(over.words_in("deal"), deal);
        desk.press(&over, "deal");
    }
}

/// Issue #86: "The same scripted evening with different concealed cards and the same public play
/// gives [...] the owner the same picture, until a showdown reveals the difference."
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn concealed_cards_change_nothing_on_show() {
    let journey = "concealed_cards_change_nothing_on_show";
    let mut one = Desk::open_on("quick-evening", journey, STILLS);
    let mut other = Desk::open_on("quick-evening-dealt-otherwise", journey, STILLS);
    for (round, button) in [
        ("You have 1 in.", "call"),
        ("The flop: ", "check"),
        ("The turn: ", "check"),
        ("The river: ", "check"),
    ] {
        let decisions = [&mut one, &mut other].map(|desk| {
            desk.watch_for(round);
            desk.watch_for("Your decision")
        });
        let [this, that] = &decisions;
        assert!(this.frame == that.frame, "{round:?}: the same picture");
        one.press(this, button);
        other.press(that, button);
    }
    let this = one.watch_for("The hand is over.");
    let that = other.watch_for("The hand is over.");
    this.expect("Bram wins 8 with three of a kind");
    that.expect_no("Bram wins 8");
}

/// The program that the owner judges the pace of an evening by: it says what it is, and its members
/// act by themselves.
#[test]
#[ignore = "opens a window: run scripts/check-window"]
fn the_scripted_evening_says_what_it_is() {
    let mut desk = Desk::open_scripted("the_scripted_evening_says_what_it_is", STILLS);
    let opening = desk.look();
    opening.expect("Scripted members");
    opening.expect("Bram, Calla and Dorn play by a script, and nobody speaks");
    assert_eq!(opening.control("continue"), None);
    let big_blind = desk.watch_for("the big blind, 2.");
    // Each takes four to fourteen seconds, or the owner decides at once.
    if big_blind.control("fold").is_none() {
        let acted = desk.after(&big_blind);
        acted.expect("Scripted members");
    }
}
