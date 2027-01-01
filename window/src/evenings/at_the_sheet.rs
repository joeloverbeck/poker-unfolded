//! The time between two hands at the sheet, the way back to the table, and how the evening ends.

use running_evening::Asks;

use super::faces::all_bring_pictures;
use super::*;
use crate::pieces::Piece;

const NOTHING_WRONG: Vec<String> = Vec::new();

/// An evening with these cards, whose members bring pictures along.
fn evening_with_faces(deal: StagedDeal, members: Answers) -> Played {
    let table = StagedTable::for_a_new_evening(names(), Seat::A, Seat::D);
    Played::evening(all_bring_pictures(underway(table, deal, members)))
}

/// The worked cards. With calls all round Bram's three sixes win 8, 2 from each.
pub fn known_who_mean(means: Means) -> Played {
    evening_with_faces(staged_hand::cards(), Answers::of(slowly, means))
}

/// Everybody has kings and sixes. The owner's ace is the fifth card, and all four go all-in.
pub fn you_win_all(at_zero: Sends, means: Means) -> Played {
    let deal = cards(["A♥ 3♥", "5♣ 4♦", "J♣ 9♣", "T♣ 8♦"], "K♠ K♦ 6♠ 6♥ 2♣");
    let mut hand = evening_with_faces(deal, Answers::of(at_zero, means));
    hand.play_to_the_end(most);
    hand
}

/// Goes all-in, and at zero buys in again after four seconds.
pub fn buys_in_slowly(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let takes = match question.asks {
        Asks::BuyInOrLeave { .. } => 4 * SECOND,
        _ => SECOND,
    };
    vec![(takes, reply(question, most))]
}

/// Goes all-in, and never says anything at zero.
fn silent_at_zero(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    match question.asks {
        Asks::BuyInOrLeave { .. } => Vec::new(),
        _ => vec![(SECOND, reply(question, most))],
    }
}

impl Played {
    /// Plays the hand to its end and goes on to the sheet.
    pub fn plays_up_to_the_sheet(&mut self, plays: impl Fn(&View) -> Action) {
        self.play_to_the_end(plays);
        let after = self.table().live_view().moment.hand;
        self.presses(Press::ToTheSheet { after });
        assert!(self.table().at_the_sheet());
    }

    /// Is at the sheet before anybody has answered meanwhile.
    fn comes_to_the_sheet(&mut self) {
        let after = self.hand();
        self.does(Press::ToTheSheet { after });
        self.later(crate::JUST_NOW);
    }

    /// Asks for the next hand and lets time pass until it starts.
    pub fn deals(&mut self) {
        let after = self.hand();
        self.presses(Press::Deal { after });
        while self.hand() == after {
            self.until_due();
        }
    }

    pub fn says_all(&mut self, all: &[&str]) {
        let words = self.words();
        for one in all {
            assert!(
                words.iter().any(|line| line.contains(one)),
                "no {one:?} in {words:#?}"
            );
        }
    }

    /// The second click of two, wherever the pointer still is.
    fn clicks_again(&mut self) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            self.button(state);
            self.next();
        }
    }

    pub fn hand(&self) -> u32 {
        self.table().live_view().moment.hand
    }

    pub fn stack(&self, seat: Seat) -> u32 {
        self.table().live_view().members[&seat].stack
    }
}

// ---- The sheet ----

/// Issue #87: "The table as a picture, and for each person their chips, this hand, tonight, and
/// what they are doing now, with the result of the hand in words."
#[test]
fn the_sheet_says_how_everyone_stands() {
    let mut hand = known_who_mean(|view| match view.seat {
        Seat::C => Some(Afterwards::TopUp),
        Seat::D => Some(Afterwards::Leave),
        _ => None,
    });
    hand.play_to_the_end(calls);
    hand.writes("reply", "Well played");
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.later(3 * SECOND);
    let heading = ["AFTER HAND 1", "Bram won 8 with three of a kind"];
    let columns = ["chips", "this hand", "tonight"];
    // While the talk after the hand still goes on, Dorn is shown as going home and still sits in
    // the picture with his 198 chips.
    let doing = [
        "bought in for 200",
        "staying",
        "topped up 2",
        "going home",
        "GOING HOME",
    ];
    let buttons = [
        "Top up 2",
        "back to 200",
        "Deal hand 2",
        "everyone is ready",
        "Leave with 198",
        "ends the evening for everyone",
        "See the table",
    ];
    hand.says_all(&heading);
    hand.says_all(&columns);
    hand.says_all(&doing);
    hand.says_all(&buttons);
    let chips = ["198", "206", "200"].map(|chips| hand.times(chips));
    assert_eq!(chips, [4, 2, 2]);
    // The owner, Calla and Dorn lost 2 in the hand, which is all they have lost tonight.
    assert_eq!([hand.times("\u{2212}2"), hand.times("+6")], [6, 2]);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    // What the table offers is away. The reply field has come along, with what was typed.
    assert!(!hand.on_show("amount") && !hand.on_show("help") && hand.on_show("reply"));
    assert_eq!(hand.has_the_keyboard(), None);
    assert_eq!(hand.typed_in("reply"), "Well played");

    // Once the talk after the hand has ended, Dorn leaves with his 198 chips.
    while hand.table().view().members.contains_key(&Seat::D) {
        hand.until_due();
    }
    hand.says_all(&["left after hand 1", "LEFT"]);
    let chips = ["198", "206", "200"].map(|chips| hand.times(chips));
    assert_eq!(chips, [3, 2, 2]);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

/// Issue #87: "Top up to exactly 200 when below it. [...] Each addition counts as cost and leaves
/// "tonight" unchanged."
#[test]
fn the_owner_tops_up() {
    let mut hand = known(slowly);
    hand.plays_up_to_the_sheet(calls);
    let losses = hand.times("\u{2212}2");
    hand.presses(Press::TopUp { after: 1 });
    assert_eq!(hand.stack(Seat::A), 200);
    hand.says_all(&["bought in for 202", "Leave with 200"]);
    assert!(!hand.on_show("top up") && !hand.says("Top up"));
    assert_eq!(hand.times("\u{2212}2"), losses, "this hand and tonight");
    hand.deals();
    assert_eq!(hand.hand(), 2);
    assert!(
        !hand.table().at_the_sheet(),
        "a hand is played at the table"
    );
}

/// Issue #87: ""This hand" is the change of the stack from the start of the hand to its settlement
/// [...]. "Tonight" is the stack less all buy-ins." In the second hand everybody folds to Calla.
#[test]
fn this_hand_and_tonight_differ_after_a_second_hand() {
    let calls_then_folds: Sends = |question, _| {
        let plays = |view: &View| match view.moment.hand {
            1 => calls(view),
            _ => Action::Fold,
        };
        vec![(SECOND, reply(question, plays))]
    };
    let mut hand = known(calls_then_folds);
    hand.plays_up_to_the_sheet(calls);
    hand.presses(Press::TopUp { after: 1 });
    hand.deals();
    hand.plays_up_to_the_sheet(|_| Action::Fold);
    // The first hand brought Bram 6 and cost each of the others 2. The second cost Bram his small
    // blind of 1, which Calla won.
    let times = ["\u{2212}1", "+1", "+5", "\u{2212}2"].map(|change| hand.times(change));
    assert_eq!(times, [2, 1, 1, 2]);
}

/// Issue #87: "Buy in again for 200 at zero, where "Deal" is closed and says why and "Leave with 0"
/// is open."
#[test]
fn an_owner_without_chips_buys_in_again_before_the_deal() {
    let deal = cards(["5♣ 4♦", "A♥ 3♥", "J♣ 9♣", "T♣ 8♦"], "K♠ K♦ 6♠ 6♥ 2♣");
    let mut hand = dealt(deal, all_in);
    hand.plays_up_to_the_sheet(most);
    hand.says_all(&[
        "Buy in again for 200",
        "You have no chips left.",
        "Leave with 0",
    ]);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    assert!(!hand.on_show("deal") && hand.on_show("leave"));
    hand.click("deal, closed");
    hand.next();
    assert!(!hand.table().live_view().members.is_empty() && hand.hand() == 1);
    assert!(!hand.on_show("take back"), "nothing waits either");
    // A double click buys once, and does nothing else.
    hand.clicks(Press::BuyIn { after: 1 }, 1);
    hand.clicks_again();
    assert_eq!((hand.hand(), hand.stack(Seat::A)), (1, 200));
    hand.says_all(&["bought in for 400", "Leave with 200"]);
    hand.deals();
    assert_eq!(hand.hand(), 2);
}

/// Three pots of the worked stacks take three lines, and two show at a time.
#[test]
fn a_long_result_scrolls_beside_its_scrollbar() {
    let mut hand = three_pots(Answers::of(all_in, |_| None));
    hand.plays_up_to_the_sheet(most);
    assert!(hand.on_show("result scrollbar"));
    assert_eq!(hand.scrolled("result"), 0.0);
    hand.turn_the_wheel("result", 1.0);
    let read = hand.scrolled("result");
    assert!(read > 0.0);
    hand.presses(Press::AskToEnd);
    hand.presses(Press::Stay);
    assert_eq!(hand.scrolled("result"), read, "it stays there");
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

// ---- Deal ----

/// Issue #87: "Pressed while somebody at zero still has to decide, it holds the next hand, names
/// them, and can be taken back until the hand starts."
#[test]
fn a_deal_waits_says_for_whom_and_can_be_taken_back() {
    let mut hand = you_win_all(buys_in_slowly, |_| None);
    let deal = Press::Deal { after: 1 };
    let take_back = Press::TakeBackTheDeal { after: 1 };
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.says_all(&["starts once Bram, Calla and Dorn have decided", "DECIDING"]);
    // One is asked at a time.
    let at_zero = ["buy in again, or go home?", "no chips left"];
    assert_eq!(at_zero.map(|it| hand.times(it)), [1, 2]);
    hand.presses(deal);
    hand.says_all(&["Hand 2 is next", "waits for Bram, Calla and Dorn."]);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    hand.presses(take_back);
    hand.says_all(&["Deal hand 2", "starts once"]);
    // With everybody ready nothing starts by itself.
    while !hand.says("everyone is ready") {
        hand.until_due();
    }
    assert_eq!(hand.times("bought in again for 200"), 3);
    hand.later(60 * SECOND);
    assert_eq!(hand.hand(), 1);

    let mut hand = you_win_all(buys_in_slowly, |_| None);
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.presses(deal);
    let mut waits_for = Vec::new();
    while hand.hand() == 1 {
        let words = hand.words();
        let line = words.into_iter().find(|it| it.contains("take it back"));
        waits_for.push(line.expect("it can be taken back"));
        hand.until_due();
    }
    waits_for.dedup();
    let expected = [
        "waits for Bram, Calla and Dorn. Press to take it back.",
        "waits for Calla and Dorn. Press to take it back.",
        "waits for Dorn. Press to take it back.",
        "starts in a moment. Press to take it back.",
    ];
    assert_eq!(waits_for, expected);
    assert!(!hand.table().at_the_sheet());
}

/// "Only a member at zero must be asked." Nobody decides for one who is silent.
#[test]
fn a_member_who_is_silent_at_zero_is_seen_to_doze_off() {
    let mut hand = you_win_all(silent_at_zero, |_| None);
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.presses(Press::Deal { after: 1 });
    while !hand.says("DOZED OFF") {
        hand.until_due();
    }
    hand.says_all(&["no answer for 2 minutes", "waits for Bram, Calla and Dorn."]);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    hand.later(3600 * SECOND);
    assert_eq!(hand.hand(), 1);
    assert_eq!(hand.table().due(), None, "the window sleeps");
}

// ---- Pause ----

/// Story 29: "to pause at any moment and find everything as I left it". At the sheet that holds
/// the answers of the others and a deal that waits, as at the table.
#[test]
fn the_sheet_can_be_paused() {
    let mut hand = you_win_all(buys_in_slowly, |_| None);
    hand.comes_to_the_sheet();
    hand.clicks(Press::Deal { after: 1 }, 1);
    hand.fill("reply", "Somebody is at the d");
    hand.later(crate::JUST_NOW);
    let sheet = hand.words();
    hand.says_all(&["waits for Bram, Calla and Dorn."]);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    // It stands above the result, at the right end of the column.
    let names = ["pause", "result", "take back"];
    let [pause, result, button] = names.map(|name| hand.area_of(name));
    assert!(pause.max.y <= result.min.y, "{pause:?} {result:?}");
    assert_eq!(pause.max.x, button.max.x);
    hand.clicks(Press::Pause, 1);
    hand.says_all(&["Paused", "The next hand, what you have typed"]);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    let paused = hand.words();
    hand.clicks(Press::Resume, 1);
    assert_eq!(hand.words(), sheet);
    hand.clicks(Press::Pause, 1);
    for _ in 0..20 {
        hand.later(SECOND);
        assert_eq!(hand.words(), paused);
    }
    // No press goes through the veil.
    hand.presses(Press::TakeBackTheDeal { after: 1 });
    hand.presses(Press::AskToEnd);
    assert_eq!(hand.words(), paused);
    hand.clicks(Press::Resume, 1);
    assert_eq!(hand.typed_in("reply"), "Somebody is at the d");
    // Bram has answered meanwhile. Calla is asked only now that the owner can see that.
    hand.says_all(&["bought in again for 200", "waits for Calla and Dorn."]);
    hand.later(3 * SECOND);
    hand.says_all(&["waits for Calla and Dorn."]);
    while hand.hand() == 1 {
        hand.until_due();
    }
    assert!(!hand.table().at_the_sheet());
}

/// Once the evening has ended there is nothing left to hold.
#[test]
fn the_last_sheet_has_no_pause() {
    let mut hand = known(slowly);
    hand.plays_up_to_the_sheet(calls);
    assert!(hand.on_show("pause"));
    hand.presses(Press::AskToEnd);
    hand.presses(Press::EndIt);
    assert!(hand.says("THE EVENING IS OVER") && !hand.on_show("pause"));
}

// ---- Back to the table ----

/// Issue #87: "The picture opens the table as the hand left it, with Look back and Help, and "Back"
/// returns to the sheet with nothing changed."
#[test]
fn the_picture_opens_the_table_and_back_returns() {
    let mut hand = known(slowly);
    hand.play_to_the_end(calls);
    let goes_on = "Everyone\u{2019}s chips and the next hand";
    assert_eq!(hand.times(goes_on), 1);
    hand.presses(Press::ToTheSheet { after: 1 });
    while hand.table().looks_for_words().is_some() {
        hand.until_due();
    }
    let sheet = hand.words();
    let moment = hand.table().view().moment;
    hand.presses(Press::ToTheTable { after: 1 });
    assert!(!hand.table().at_the_sheet());
    hand.says_all(&["Bram wins 8 with three of a kind", "Back", "Look back"]);
    assert_eq!(hand.times(goes_on), 1);
    assert!(hand.on_show("back") && !hand.on_show("continue") && !hand.on_show("leave"));
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
    hand.presses(Press::Earlier);
    assert!(hand.says("Looking back") && !hand.on_show("back"));
    hand.presses(Press::BackToNow);
    hand.presses(Press::OpenHelp);
    hand.presses(Press::CloseHelp);
    assert_eq!(hand.table().view().moment, moment);
    hand.presses(Press::ToTheSheet { after: 1 });
    assert_eq!(hand.words(), sheet);
}

/// A deal that waits starts at the table too, where the owner looks at the hand before.
#[test]
fn the_next_hand_starts_wherever_the_owner_is() {
    let mut hand = you_win_all(buys_in_slowly, |_| None);
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.presses(Press::Deal { after: 1 });
    hand.presses(Press::ToTheTable { after: 1 });
    while hand.hand() == 1 {
        assert!(hand.on_show("back"));
        hand.until_due();
    }
    assert!(!hand.on_show("back") && !hand.on_show("continue"));
    hand.says_all(&["Leave after this hand"]);
}

// ---- An empty place ----

/// Key, "Button movement", with A, B, C and D clockwise and the button at D: "If A leaves instead,
/// C is due the big blind, B posts the small blind and A's former seat holds the dead button." The
/// owner sits at A, so here it is one seat further: the button at A in the second hand, and Bram,
/// who had the small blind, leaves after it.
#[test]
fn the_button_can_lie_at_an_empty_place() {
    let bram_leaves = |view: &View| {
        let leaves = view.seat == Seat::B && view.moment.hand == 2;
        leaves.then_some(Afterwards::Leave)
    };
    let mut hand = known_who_mean(bram_leaves);
    hand.plays_up_to_the_sheet(calls);
    hand.deals();
    assert_eq!(hand.table().live_view().button, Seat::A);
    hand.plays_up_to_the_sheet(calls);
    while hand.table().view().members.len() > 3 {
        hand.until_due();
    }
    hand.deals();
    hand.watch();
    let view = hand.table().live_view();
    assert_eq!(view.moment.hand, 3);
    let blinds = (view.small_blind, view.big_blind);
    assert_eq!(
        (view.button, blinds),
        (Seat::B, (Some(Seat::C), Some(Seat::D)))
    );
    assert_eq!((hand.wears(Seat::B).len(), hand.times("Bram")), (0, 0));
    // The deck lies there alone.
    let decks = hand.areas_of("deck");
    assert_eq!(decks.len(), 1);
    let (x, y) = (decks[0].min.x.round(), decks[0].min.y.round());
    assert_eq!((x, y), (118.0, 1102.0));
    let names = hand.pieces().into_iter();
    let names = names.filter(|it| it.piece == Piece::Plate && it.area.min.y < 1200.0);
    let left: Vec<f32> = names.map(|it| it.area.min.x.round()).collect();
    assert_eq!(left, [1316.0, 2472.0]);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

/// Issue #87: "The place is empty in the picture, at the table, in Help and in the history." "So far"
/// names them only for the hand that they were there for.
#[test]
fn whoever_has_left_leaves_an_empty_place() {
    let mut hand = known_who_mean(|view| (view.seat != Seat::B).then_some(Afterwards::Leave));
    hand.plays_up_to_the_sheet(calls);
    hand.says_all(&["Dorn", "Calla"]);
    // On the sheet a name stands in its row, and in the picture on its plate.
    while hand.table().view().members.len() > 2 {
        hand.until_due();
    }
    assert_eq!(
        [hand.times("Bram"), hand.times("Calla"), hand.times("Dorn")],
        [2, 1, 1]
    );
    // Whoever is there has a face in both.
    let others = [Seat::B, Seat::C, Seat::D];
    assert_eq!(others.map(|seat| hand.wears(seat).len()), [2, 0, 0]);
    hand.deals();
    assert_eq!(others.map(|seat| hand.wears(seat).len()), [1, 0, 0]);
    // Key, "Button movement": "If C and D leave, B had the most recent big blind and takes the
    // button and small blind, A the big blind." B acts first preflop.
    let view = hand.table().live_view();
    assert_eq!((hand.hand(), view.button), (2, Seat::B));
    hand.watch();
    let view = hand.table().live_view();
    assert_eq!(
        (view.small_blind, view.big_blind),
        (Some(Seat::B), Some(Seat::A))
    );
    for place in [None, Some((Press::OpenHelp, Press::CloseHelp))] {
        if let Some((open, _)) = place {
            hand.presses(open);
        }
        assert!(!hand.says("Calla") && !hand.says("Dorn"), "{place:?}");
        assert_eq!(hand.unreadable(), NOTHING_WRONG);
        if let Some((_, close)) = place {
            hand.presses(close);
        }
    }
    let so_far = hand.so_far();
    let end = so_far.iter().rposition(|it| it == "Hand 1 ended");
    let (hand_1, since) = so_far.split_at(end.expect("the end of the hand"));
    for name in ["Calla", "Dorn"] {
        assert!(hand_1.iter().any(|it| it.starts_with(name)));
        let leaves = format!("{name} leaves.");
        let named: Vec<&String> = since.iter().filter(|it| it.contains(name)).collect();
        assert_eq!(named, [&leaves]);
    }
}

/// Bram wins with the cards that he showed, and leaves. They are part of how the hand ended.
#[test]
fn a_winner_who_leaves_has_shown_their_cards() {
    let mut hand = known_who_mean(|view| (view.seat == Seat::B).then_some(Afterwards::Leave));
    hand.play_to_the_end(calls);
    let gold = hand.gold();
    while hand.table().view().members.contains_key(&Seat::B) {
        hand.until_due();
    }
    assert_eq!(hand.gold(), gold);
    assert!(gold.contains(&"Bram 1") && !hand.words().contains(&"Bram".to_owned()));
}

// ---- The end ----

/// Issue #87: "Leaving between hands and closing the window both ask "End the evening for
/// everyone?" with "End it" and "Stay"." The totals of a hand that was played to its end count it.
#[test]
fn leaving_and_closing_ask_once_between_hands() {
    for closes in [false, true] {
        let asks = |hand: &mut Played| match closes {
            true => hand.asks_to_close(),
            false => hand.presses(Press::AskToEnd),
        };
        let mut hand = known(slowly);
        hand.play_to_the_end(calls);
        hand.comes_to_the_sheet();
        let sheet = hand.words();
        asks(&mut hand);
        hand.says_all(&["End the evening for everyone?", "You leave with 198"]);
        assert!(!hand.says("count for nobody"));
        assert_eq!(hand.unreadable(), NOTHING_WRONG);
        hand.presses(Press::Stay);
        assert_eq!(hand.words(), sheet, "nothing has changed");
        asks(&mut hand);
        hand.presses(Press::EndIt);
        assert!(!hand.table().left);
        hand.says_all(&[
            "THE EVENING IS OVER",
            "You leave with 198, which is 2 down.",
        ]);
        hand.says_all(&["bought in", "taken away", "net", "stayed to the end"]);
        assert!(!hand.says("not finished"));
        // Each of the four bought in for 200. Bram took 206 away, and the others 198.
        assert_eq!([hand.times("+6"), hand.times("\u{2212}2")], [1, 3]);
        assert_eq!(hand.times("200"), 4);
        assert_eq!(hand.unreadable(), NOTHING_WRONG);
        // Closing the window now asks nothing any more.
        match closes {
            true => hand.asks_to_close(),
            false => hand.presses(Press::Leave),
        }
        assert!(hand.table().left);
    }
}

/// Issue #87: "In the middle of a hand the question adds that the hand will count for nobody. That
/// hand then changes no total, and the last sheet says that it was not finished."
#[test]
fn closing_in_the_middle_of_a_hand_counts_it_for_nobody() {
    let mut hand = known(slowly);
    hand.watch();
    hand.act(Action::Raise { to: 20 });
    hand.later(4 * SECOND);
    let position = hand.position();
    hand.asks_to_close();
    hand.says_all(&["End the evening for everyone?", "it will count for nobody"]);
    // While it is asked, nothing goes on.
    hand.later(60 * SECOND);
    assert_eq!(hand.position(), position);
    hand.presses(Press::Stay);
    hand.later(4 * SECOND);
    assert!(hand.position() > position, "it goes on");
    hand.asks_to_close();
    hand.presses(Press::EndIt);
    hand.says_all(&["THE EVENING IS OVER", "Hand 1 was not finished."]);
    hand.says_all(&["You leave with 200, as much as you bought in for."]);
    // Bought in and taken away, four times each. The picture still has the bets.
    assert_eq!((hand.times("200"), hand.times("0")), (8, 4));
    assert!(!hand.on_show("see the table") && !hand.on_show("raise"));
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

/// A closed window asks over a pause, Help or a look back too, and "Stay" leaves them as they were.
#[test]
fn the_question_comes_over_whatever_is_on_show() {
    for away in [Press::Pause, Press::OpenHelp, Press::Earlier] {
        let mut hand = known(slowly);
        hand.watch();
        hand.presses(away);
        let words = hand.words();
        hand.asks_to_close();
        assert_eq!(hand.unreadable(), NOTHING_WRONG);
        hand.presses(Press::Stay);
        assert_eq!(hand.words(), words, "{away:?}");
        hand.asks_to_close();
        hand.presses(Press::EndIt);
        assert!(hand.says("THE EVENING IS OVER"), "{away:?}");
        assert_eq!(hand.unreadable(), NOTHING_WRONG);
    }
}

/// Spec #85, answer 13: marking to leave asks nothing. The owner goes home after the hand, here
/// without a chip.
#[test]
fn an_owner_who_leaves_after_the_hand_sees_the_totals() {
    let deal = cards(["5♣ 4♦", "A♥ 3♥", "J♣ 9♣", "T♣ 8♦"], "K♠ K♦ 6♠ 6♥ 2♣");
    let mut hand = dealt(deal, all_in);
    hand.watch();
    hand.presses(Press::LeaveAfter { hand: 1 });
    hand.act(most(hand.table().view()));
    while !hand.table().has_ended() {
        hand.until_due();
    }
    hand.later(crate::JUST_NOW);
    hand.says_all(&["Bram wins 800: ace beats jack", "Everyone\u{2019}s totals"]);
    assert!(!hand.table().asks_to_end());
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.says_all(&["You leave with nothing, which is 200 down."]);
    assert_eq!([hand.times("+600"), hand.times("\u{2212}200")], [1, 3]);
    // The hand was played to its end, so the table can still be seen.
    hand.presses(Press::ToTheTable { after: 1 });
    hand.says_all(&["Back", "Everyone\u{2019}s totals"]);
    hand.presses(Press::ToTheSheet { after: 1 });
    assert!(hand.says("THE EVENING IS OVER"));
    let way_out = ["Good night", "closes the window"];
    assert_eq!(way_out.map(|it| hand.times(it)), [1, 1]);
}

/// "The evening also ends by itself, with the same totals, when fewer than two people stay." The
/// sheet that is open turns into the last one.
#[test]
fn the_evening_ends_by_itself_when_the_others_have_gone() {
    let mut hand = you_win_all(buys_in_slowly, |_| Some(Afterwards::Leave));
    hand.presses(Press::ToTheSheet { after: 1 });
    assert!(hand.says("AFTER HAND 1"));
    while !hand.table().has_ended() {
        hand.until_due();
    }
    hand.says_all(&[
        "THE EVENING IS OVER",
        "You leave with 800, which is 600 up.",
    ]);
    hand.says_all(&["Everybody else has gone home.", "left after hand 1"]);
    // Each is in their row, and nobody sits in the picture any more. Issue #96: "Nothing looks one
    // up for a member who has left."
    let names = ["Bram", "Calla", "Dorn"].map(|name| hand.times(name));
    assert_eq!(names, [1, 1, 1]);
    let others = [Seat::B, Seat::C, Seat::D];
    assert_eq!(others.map(|seat| hand.wears(seat).len()), [0, 0, 0]);
    assert_eq!([hand.times("+600"), hand.times("\u{2212}200")], [1, 3]);
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

// ---- Late presses ----

/// "A press made for a hand or a sheet that is already gone does nothing." So the second click of
/// two finds nothing where the first has brought up something else.
#[test]
fn the_second_click_of_two_does_nothing() {
    let twice = |hand: &mut Played, press: Press| {
        let clicked = hand.now();
        hand.stop_on_the_way(Duration::ZERO);
        hand.clicks(press, 1);
        let stands = |hand: &Played| {
            let table = hand.table();
            (table.scene(), table.live_view().clone(), table.left)
        };
        let before = stands(hand);
        hand.clicks_again();
        assert_eq!(stands(hand), before, "after {press:?}");
        hand.until_it_counts(clicked);
    };
    let mut hand = you_win_all(silent_at_zero, |_| None);
    // "Leave" lies where "Continue" and "Back" were, and "Deal" turns into what takes it back.
    twice(&mut hand, Press::ToTheSheet { after: 1 });
    twice(&mut hand, Press::ToTheTable { after: 1 });
    twice(&mut hand, Press::ToTheSheet { after: 1 });
    twice(&mut hand, Press::Deal { after: 1 });
    assert!(hand.on_show("take back"));
    twice(&mut hand, Press::AskToEnd);
    twice(&mut hand, Press::Stay);
    twice(&mut hand, Press::AskToEnd);
    twice(&mut hand, Press::EndIt);
    assert!(hand.table().has_ended() && !hand.table().left);
}

/// Each press says after which hand it was made. No control is left that could send one of these,
/// so they come to the table itself.
#[test]
fn a_press_counts_only_at_its_own_sheet() {
    let mut table = Table::at(shuffled(0, slowly));
    let plays_a_hand = |table: &mut Table| {
        for _ in 0..FOR_EVER {
            if table.hand_is_over() {
                return;
            }
            match table.view().decision.filter(|_| table.choices().is_some()) {
                Some(decision) => table.press(Press::act(decision.moment, Action::Fold)),
                None => {
                    table.pass(table.due().expect("something is due"));
                }
            }
        }
        panic!("the hand never ends");
    };
    let of_the_first = [
        Press::ToTheSheet { after: 1 },
        Press::ToTheTable { after: 1 },
        Press::TopUp { after: 1 },
        Press::Deal { after: 1 },
    ];
    let nothing_happens = |table: &mut Table, hand| {
        for press in of_the_first {
            table.press(press);
            let at = (table.view().moment.hand, table.at_the_sheet());
            assert_eq!(at, (hand, false), "{press:?}");
        }
    };
    nothing_happens(&mut table, 1);
    plays_a_hand(&mut table);
    table.press(Press::ToTheSheet { after: 1 });
    assert!(table.at_the_sheet());
    table.press(Press::Deal { after: 1 });
    nothing_happens(&mut table, 2);
    plays_a_hand(&mut table);
    nothing_happens(&mut table, 2);
}

/// The hand that was asked for starts under the pointer of an owner who is about to take it back.
#[test]
fn a_press_to_take_a_deal_back_can_come_too_late() {
    let mut hand = you_win_all(buys_in_slowly, |_| None);
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.presses(Press::Deal { after: 1 });
    hand.point("take back");
    while hand.hand() == 1 {
        hand.until_due();
    }
    let words = hand.words();
    hand.clicks_again();
    assert_eq!(hand.words(), words);
    assert_eq!(hand.hand(), 2);
}

/// Issue #167: the `Deal` / `Hand N is next` button note stays inside its button even when waiting
/// on three 24-letter mixed-case, all-caps, or widest-glyph names.
#[test]
fn deal_button_note_stays_inside_its_button_with_long_names() {
    use running_evening::LONGEST_NAME;

    let sets = [
        (["Petronella", "Hedvig", "Caldra"], true),
        (
            [
                "Wolframmwintersteinbrook",
                "Margaret Mountwarrington",
                "Bartholomew Featherstone",
            ],
            false,
        ),
        (WIDE_NAMES, false),
    ];
    let deal = cards(["A♥ 3♥", "5♣ 4♦", "J♣ 9♣", "T♣ 8♦"], "K♠ K♦ 6♠ 6♥ 2♣");
    for (names, full_size) in sets {
        if !full_size {
            for name in names {
                assert_eq!(name.chars().count(), LONGEST_NAME);
            }
        }
        let mut hand = first_dealt_with(names, deal.clone(), Answers::of(buys_in_slowly, |_| None));
        hand.play_to_the_end(most);
        hand.presses(Press::ToTheSheet { after: 1 });

        let before = format!(
            "starts once {}, {} and {} have decided",
            names[0], names[1], names[2]
        );
        if full_size {
            assert_eq!(hand.size_of(&before), 28.0);
        }
        let note = hand
            .place_of(&before)
            .unwrap_or_else(|| panic!("missing Deal note {before:?} in {:#?}", hand.words()));
        let button = hand.area_of("deal");
        assert!(
            note.min.x >= button.min.x + 32.0 && note.max.x <= button.max.x - 32.0,
            "{before:?} ({note:?}) leaves Deal interior ({button:?})"
        );
        assert!(
            note.min.y >= button.min.y + 4.0 && note.max.y <= button.max.y - 4.0,
            "{before:?} ({note:?}) leaves Deal vertically ({button:?})"
        );
        assert_eq!(hand.unreadable(), NOTHING_WRONG, "{names:?} before deal");

        hand.presses(Press::Deal { after: 1 });
        let after = format!(
            "waits for {}, {} and {}. Press to take it back.",
            names[0], names[1], names[2]
        );
        if full_size {
            assert_eq!(hand.size_of(&after), 28.0);
        }
        let note = hand
            .place_of(&after)
            .unwrap_or_else(|| panic!("missing take-back note {after:?} in {:#?}", hand.words()));
        let button = hand.area_of("take back");
        assert!(
            note.min.x >= button.min.x + 32.0 && note.max.x <= button.max.x - 32.0,
            "{after:?} ({note:?}) leaves take-back interior ({button:?})"
        );
        assert!(
            note.min.y >= button.min.y + 4.0 && note.max.y <= button.max.y - 4.0,
            "{after:?} ({note:?}) leaves take-back vertically ({button:?})"
        );
        assert_eq!(hand.unreadable(), NOTHING_WRONG, "{names:?} after deal");
    }
}

/// Issue #167: on the sheet between hands, member names stay clear of the chips column (for
/// 3-digit and 4-digit stacks), and `Wake` / `Waking …` stay inside their buttons for
/// Petronella and 24-letter wide/all-caps names.
#[test]
fn sheet_rows_and_wake_buttons_stay_clear_with_long_names() {
    use poker_unfolded::StagedMember;
    use running_evening::LONGEST_NAME;

    let seat_b_dozes = |question: &Question| {
        let speaks = question.asks == Asks::Speak && question.view.settlement.is_some();
        (question.seat == Seat::B && speaks && question.session == 1).then_some(SECOND)
    };

    // Case 1: Live cast with Petronella at full 50 px in her row, and Wake / Waking buttons clear.
    {
        let members = Answers::of(slowly, |_| None).who_doze(seat_b_dozes, |_, _| None);
        let mut hand = first_dealt_with(
            ["Petronella", "Hedvig", "Caldra"],
            staged_hand::cards(),
            members,
        );
        hand.plays_up_to_the_sheet(calls);
        while !hand.says("DOZED OFF") {
            hand.until_due();
        }
        assert!(hand.sizes_of("Petronella").contains(&50.0));
        let name = hand.place_of("Petronella").expect("Petronella row name");
        let chips = hand.place_of("206").expect("Petronella chips");
        assert!(name.max.x < chips.min.x, "{name:?} meets {chips:?}");
        let wake_box = hand.area_of("wake");
        let wake_text = hand.place_of("Wake Petronella").expect("Wake Petronella");
        assert!(
            wake_text.min.x >= wake_box.min.x + 3.0 && wake_text.max.x <= wake_box.max.x - 3.0,
            "{wake_text:?} leaves {wake_box:?}"
        );
        assert_eq!(hand.unreadable(), NOTHING_WRONG);
        hand.clicks(Press::Wake(Seat::B), 1);
        let waking_box = hand.area_of("waking");
        let waking_text = hand
            .place_of("Waking Petronella\u{2026}")
            .expect("Waking Petronella");
        assert!(
            waking_text.min.x >= waking_box.min.x + 3.0
                && waking_text.max.x <= waking_box.max.x - 3.0,
            "{waking_text:?} leaves {waking_box:?}"
        );
        assert_eq!(hand.unreadable(), NOTHING_WRONG);
    }

    // Case 2: 24-letter wide, all-caps, and mixed-case names with 4-digit stack (1006) + Wake/Waking.
    for name in WIDE_NAMES {
        assert_eq!(name.chars().count(), LONGEST_NAME);
    }
    let member = |name: &str, stack| StagedMember {
        name: name.to_owned(),
        stack,
    };
    let mut table = staged_hand::table();
    table.button = Seat::D;
    table.members.insert(Seat::A, member("You", 1000));
    table.members.insert(Seat::B, member(WIDE_NAMES[0], 1000));
    table.members.insert(Seat::C, member(WIDE_NAMES[1], 1000));
    table.members.insert(Seat::D, member(WIDE_NAMES[2], 1000));
    let members = Answers::of(slowly, |_| None).who_doze(seat_b_dozes, |_, _| None);
    let mut hand = at_the_table(table, staged_hand::cards(), members);
    hand.plays_up_to_the_sheet(calls);
    while !hand.says("DOZED OFF") {
        hand.until_due();
    }
    // B wins 8 (stack 1006); C and D have 998. Every row name stays strictly left of its chips.
    let chips_b = hand.place_of("1006").expect("B's 4-digit stack");
    let name_b = hand.place_of(WIDE_NAMES[0]).expect("B's row name");
    assert!(
        name_b.max.x < chips_b.min.x,
        "{} ({name_b:?}) runs into 4-digit stack ({chips_b:?})",
        WIDE_NAMES[0]
    );
    for name in [WIDE_NAMES[1], WIDE_NAMES[2]] {
        let label = hand.place_of(name).expect("rival row name");
        assert!(
            label.max.x < chips_b.min.x,
            "{name} ({label:?}) runs into chips column ({chips_b:?})"
        );
    }
    let wake_label = format!("Wake {}", WIDE_NAMES[0]);
    let wake_box = hand.area_of("wake");
    let wake_text = hand.place_of(&wake_label).expect("Wake wide name");
    assert!(
        wake_text.min.x >= wake_box.min.x + 3.0 && wake_text.max.x <= wake_box.max.x - 3.0,
        "{wake_label:?} ({wake_text:?}) leaves {wake_box:?}"
    );
    assert_eq!(hand.unreadable(), NOTHING_WRONG);

    hand.clicks(Press::Wake(Seat::B), 1);
    let waking_label = format!("Waking {}\u{2026}", WIDE_NAMES[0]);
    let waking_box = hand.area_of("waking");
    let waking_text = hand.place_of(&waking_label).expect("Waking wide name");
    assert!(
        waking_text.min.x >= waking_box.min.x + 3.0 && waking_text.max.x <= waking_box.max.x - 3.0,
        "{waking_label:?} ({waking_text:?}) leaves {waking_box:?}"
    );
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}
