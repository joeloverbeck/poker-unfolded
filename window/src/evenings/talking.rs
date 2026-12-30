//! What is said in an evening: the line on show, Table Talk and the owner's own words, at the table
//! and on the sheet between hands.

use running_evening::{Asks, Expression, LONGEST_LINE, Line, Said, To};

use super::*;
use crate::answers::Says;

fn line(to: To, words: &str) -> Line {
    Line {
        to,
        words: words.to_owned(),
        expression: Expression::Sly,
    }
}

/// The worked cards with calls all round, each after four seconds, by members who say this.
pub fn who_say(says: Says) -> Played {
    evening_of(staged_hand::cards(), slowly, says)
}

fn evening_of(deal: StagedDeal, sends: Sends, says: Says) -> Played {
    first_dealt(deal, Answers::of(sends, |_| None).who_say(says))
}

/// Calla speaks to Bram as she calls, and Bram has an answer.
fn calla_and_bram(question: &Question) -> Option<Line> {
    match (question.seat, question.asks, question.view.moment.position) {
        (Seat::C, Asks::Decide(_), 2) => {
            let words = "You look like a man with a six.";
            Some(line(To::Member(Seat::B), words))
        }
        (Seat::B, Asks::Speak, _) => Some(line(To::Member(Seat::A), "Is she always like this?")),
        _ => None,
    }
}

/// Everybody has a line of their own for the table whenever they are asked.
fn chatter(question: &Question) -> Option<Line> {
    let words = format!("This is what I say to question {}.", question.number);
    Some(line(To::Table, &words))
}

/// Everybody speaks once the hand is over, to nobody in particular.
fn after_the_hand(question: &Question) -> Option<Line> {
    let words = ["", "Sixes!", "Well.", "I was asleep."][question.seat as usize];
    (question.asks == Asks::Speak).then(|| line(To::Table, words))
}

impl Played {
    fn unread(&self) -> Option<&Said> {
        self.table().evening().expect("an evening").unread()
    }

    /// Lets time pass until somebody has said something.
    fn listen(&mut self) {
        while self.unread().is_none() {
            self.until_due();
        }
    }

    /// Reads whatever is said on the way to the owner's next decision or the end of the hand, also
    /// what came with that decision.
    fn listens_up_to_the_decision(&mut self) {
        while !self.table().hand_is_over() {
            match self.unread().is_some() {
                true => self.read(),
                false if self.table().choices().is_some() => return,
                false => self.until_due(),
            }
        }
    }

    fn goes_to_the_sheet(&mut self) {
        while !self.table().hand_is_over() {
            self.listens_up_to_the_decision();
            if self.table().choices().is_some() {
                self.act(calls(self.table().view()));
            }
        }
        self.presses(Press::ToTheSheet { after: 1 });
    }

    /// Whether these words stand in Table Talk, scrolled out of sight or not. What waits to be read
    /// ends with a quotation mark.
    fn talk_has(&mut self, words: &str) -> bool {
        self.words().iter().any(|it| it.ends_with(words))
    }

    /// The balloon and the box on the sheet put a line in quotation marks. At the table the
    /// balloon draws pre-broken lines joined by newlines.
    fn quotes(&mut self, words: &str) -> bool {
        let quoted = format!("\u{201c}{words}\u{201d}");
        self.words()
            .iter()
            .any(|it| it.replace('\n', " ").ends_with(&quoted))
    }

    fn can_all_be_read(&mut self) {
        assert_eq!(self.unreadable(), Vec::<String>::new());
    }
}

const SIX: &str = "You look like a man with a six.";

// ---- At the table ----

/// Issue #88: "It names whom it is said to and carries an expression that the member chose. The
/// action and its line appear together." "Play stops at it. Until it is read, nobody is asked for
/// anything [...] It never expires."
#[test]
fn a_line_stands_beside_its_speaker_with_the_action_it_came_with() {
    let mut hand = who_say(calla_and_bram);
    while !hand.on_show("balloon") {
        assert!(
            !hand.says("Calla calls 2."),
            "the call came without its line"
        );
        hand.until_due();
    }
    assert!(hand.says("Calla calls 2."));
    assert!(hand.quotes(SIX) && hand.says("sly, to Bram"));
    assert_eq!(hand.times("waiting"), 1);
    assert!(!hand.says("1 of 1"));
    assert_eq!(hand.balloon_dots(), 0);
    assert!(hand.says("Calla has said something."));
    assert!(!hand.says("Deciding"), "nobody is asked yet");
    let goes_on = "This is not your decision. Play goes on once you have read it.";
    assert_eq!(hand.times(goes_on), 1);
    assert!(!hand.talk_has(SIX), "nobody has read it yet");
    hand.can_all_be_read();
    let there = hand.position();
    hand.later(3600 * SECOND);
    assert_eq!(hand.position(), there);
    assert!(hand.quotes(SIX));
    assert_eq!(hand.table().due(), None, "there is nothing to wake up for");

    hand.read();
    assert!(!hand.on_show("balloon") && hand.talk_has(SIX));
    assert_eq!(hand.position(), there, "reading plays nothing");
}

/// Issue #88: "A line said to a member lets that member answer." Play waits for that, and whoever
/// watches sees for whom.
#[test]
fn whoever_looks_for_an_answer_is_seen() {
    let mut hand = who_say(calla_and_bram);
    hand.listen();
    assert!(!hand.says("Thinking"));
    hand.read();
    let there = hand.position();
    for _ in 0..3 {
        assert!(hand.says("Bram is thinking of an answer\u{2026}"));
        assert!(hand.says("Thinking"), "on Bram's plate");
        assert!(!hand.says("Deciding") && !hand.says("Dorn decides"));
        hand.can_all_be_read();
        hand.later(SECOND);
    }
    hand.listen();
    assert!(hand.quotes("Is she always like this?") && hand.says("sly, to you"));
    assert!(!hand.says("is thinking of"));
    assert_eq!(hand.position(), there);
}

/// Whoever has folded or is all-in and looks for an answer keeps that mark. Dorn has folded, and
/// Bram and Calla have put everything in. Calla speaks to Dorn then, and he to Bram.
#[test]
fn a_folded_and_an_all_in_member_keep_their_mark() {
    let sends: Sends = |question, _| {
        let plays = |view: &View| match view.seat {
            Seat::B => most(view),
            Seat::D => Action::Fold,
            _ => calls(view),
        };
        vec![(4 * SECOND, reply(question, plays))]
    };
    let says: Says = |question| match (question.seat, question.asks) {
        (Seat::C, Asks::Decide(moment)) if moment.position > 5 => {
            Some(line(To::Member(Seat::D), "Asleep, Dorn?"))
        }
        (Seat::D, Asks::Speak) => Some(line(To::Member(Seat::B), "Is he bluffing?")),
        _ => None,
    };
    let mut hand = evening_of(staged_hand::cards(), sends, says);
    hand.watch();
    hand.act(Action::Call);
    for name in ["Dorn", "Bram"] {
        hand.listen();
        hand.read();
        assert!(hand.says(&format!("{name} is thinking of an answer\u{2026}")));
        let marks = ["FOLDED", "ALL-IN", "Thinking"].map(|mark| hand.times(mark));
        assert_eq!(marks, [1, 2, 0], "while {name} thinks");
        hand.can_all_be_read();
    }
}

/// Issue #118: "The three buttons have the closed look that the table already has, and the reason
/// names the speaker." A press "places nothing, reads nothing". The owner goes on by button or
/// Space, or replies, and the buttons are open again.
#[test]
fn a_line_is_read_before_the_owner_acts() {
    let dorn: Says = |question| match (question.seat, question.asks) {
        (Seat::D, Asks::Decide(_)) => Some(line(To::Member(Seat::A), "Your turn, friend.")),
        _ => None,
    };
    let words = "Your turn, friend.";
    let at_your_turn = || {
        let mut hand = who_say(dorn);
        hand.listen();
        while hand.table().choices().is_none() {
            hand.until_due();
        }
        assert!(hand.quotes(words));
        hand.can_all_be_read();
        hand
    };
    let is_read = |hand: &mut Played| !hand.on_show("balloon") && hand.talk_has(words);

    let first = "Dorn\u{2019}s line waits. Read it first, then choose.";
    let mut hand = at_your_turn();
    hand.fill("amount", "40");
    hand.next();
    assert!(hand.says(first) && hand.buttons_are_closed());
    let before = hand.table().view().clone();
    for control in ["fold", "call", "raise"] {
        hand.click(control);
        hand.next();
        assert_eq!(hand.table().view(), &before, "{control}");
        assert!(hand.quotes(words) && hand.says(first), "{control}");
        hand.can_all_be_read();
    }
    // An amount that cannot be placed changes nothing about that.
    hand.fill("amount", "");
    hand.next();
    hand.click("raise");
    hand.next();
    assert!(hand.says(first) && !hand.says("Not placed"));
    hand.fill("amount", "40");
    hand.next();
    hand.click("next");
    hand.next();
    assert!(is_read(&mut hand) && !hand.buttons_are_closed());
    assert!(!hand.says(first) && !hand.says("Not placed"));
    assert_eq!(hand.table().amount, "40", "what was set waits");
    hand.click("raise");
    hand.next();
    let raised = hand.table().view().history.last().cloned();
    assert!(matches!(
        raised,
        Some(Event::Acted {
            action: Action::Raise { to: 40 },
            ..
        })
    ));

    let mut hand = at_your_turn();
    hand.keys(" ");
    hand.next();
    assert!(is_read(&mut hand) && !hand.buttons_are_closed());

    let mut hand = at_your_turn();
    hand.fill("reply", "Friend?");
    hand.next();
    hand.enter();
    hand.next();
    assert!(is_read(&mut hand) && hand.talk_has("Friend?"));
    assert_eq!(hand.typed_in("reply"), "");
    assert!(!hand.buttons_are_closed(), "Dorn only looks for an answer");
    assert!(hand.says("Dorn is thinking of an answer\u{2026}"));
    hand.can_all_be_read();
    hand.act(Action::Call);
}

/// Issue #88: "stays unread when the reply is sent. The typed text stays as it was until then."
#[test]
fn a_line_that_arrives_while_the_owner_types_is_still_to_be_read() {
    let mut hand = who_say(calla_and_bram);
    hand.fill("reply", "Deal me something goo");
    hand.next();
    hand.listen();
    assert_eq!(hand.typed_in("reply"), "Deal me something goo");
    assert_eq!(hand.has_the_keyboard(), Some("reply"));
    hand.keys("d");
    hand.enter();
    hand.next();
    assert!(hand.talk_has("Deal me something good"));
    assert_eq!(hand.typed_in("reply"), "");
    assert!(
        hand.quotes(SIX) && !hand.talk_has(SIX),
        "it is still to be read"
    );
    // What is written now is written with that line on show.
    hand.keys("So");
    hand.next();
    hand.enter();
    hand.next();
    assert!(hand.talk_has(SIX) && !hand.on_show("balloon"));
}

/// Issue #88: "with no email address in it. Any other is refused with the reason". The owner's
/// words follow the same rule, and what they typed stays theirs to change.
#[test]
fn words_that_cannot_be_said_stay_in_the_field() {
    let mut hand = who_say(calla_and_bram);
    hand.listen();
    for (words, why) in [
        ("write to me at a@b.example", "it has an email address"),
        ("a card: \u{1f0a1}", "a sign in it can\u{2019}t be drawn"),
    ] {
        hand.fill("reply", words);
        hand.next();
        hand.enter();
        hand.next();
        assert!(hand.says(why), "{:#?}", hand.words());
        assert_eq!(hand.typed_in("reply"), words);
        assert!(!hand.talk_has(words) && hand.quotes(SIX));
        hand.can_all_be_read();
        hand.keys("!");
        hand.next();
        assert!(
            !hand.says("Not said"),
            "it is about words that have changed"
        );
    }
}

/// Enter with nothing to send says nothing. While the table is out of reach it sends nothing either,
/// and what was typed stays. The line waits all the same.
#[test]
fn enter_without_words_or_out_of_reach_says_nothing() {
    for (words, away) in [
        ("", None),
        ("   ", None),
        ("Well folded.", Some(Press::Pause)),
        ("Well folded.", Some(Press::OpenHelp)),
        ("Well folded.", Some(Press::Earlier)),
    ] {
        let mut hand = who_say(calla_and_bram);
        hand.listen();
        if let Some(away) = away {
            hand.clicks(away, 1);
        }
        hand.fill("reply", words);
        hand.enter();
        hand.next();
        let said = hand.table().evening().unwrap().said();
        assert_eq!(said.len(), 1, "{words:?}, {away:?}: Calla\u{2019}s alone");
        if away.is_none() {
            assert!(hand.quotes(SIX), "{words:?}");
        } else {
            assert_eq!(hand.typed_in("reply"), words, "{away:?}");
        }
    }
}

/// Issue #88: "It scrolls beside a visible scrollbar and keeps its place when a line arrives."
/// Whoever reads its end goes on reading the end, as in the public history.
#[test]
fn table_talk_keeps_its_place() {
    let mut hand = who_say(chatter);
    hand.listens_up_to_the_decision();
    hand.act(Action::Call);
    hand.listens_up_to_the_decision();
    assert!(hand.on_show("talk scrollbar"));
    let end = hand.scrolled("table talk");
    hand.turn_the_wheel("table talk", -2.0);
    let read = hand.scrolled("table talk");
    assert!(read < end, "the wheel moved it from {end} to {read}");
    let said = hand.table().evening().unwrap().said().len();
    hand.act(Action::Check);
    hand.listens_up_to_the_decision();
    assert!(hand.table().evening().unwrap().said().len() > said + 2);
    assert_eq!(hand.scrolled("table talk"), read);
    hand.turn_the_wheel("table talk", 100.0);
    let end = hand.scrolled("table talk");
    assert!(end > read);
    hand.act(Action::Check);
    hand.listens_up_to_the_decision();
    assert!(hand.scrolled("table talk") > end, "it follows its end");
}

/// Issue #88: "A line is at most 200 characters". The longest that is one sentence does not fit the
/// balloon at its size, so it scrolls there beside a scrollbar, and starts at its top.
#[test]
fn the_longest_line_scrolls_in_the_balloon() {
    let longest: Says = |question| {
        let words = "Seven wide women waited while Willem won, ".repeat(5);
        let words: String = words.chars().take(LONGEST_LINE).collect();
        let words = format!("{}{}", question.number % 10, &words[1..]);
        Some(line(To::Table, &words))
    };
    let mut hand = who_say(longest);
    for _ in 0..2 {
        hand.listen();
        assert_eq!(hand.unread().unwrap().words.chars().count(), LONGEST_LINE);
        assert!(hand.on_show("line scrollbar"));
        assert_eq!(hand.scrolled("line"), 0.0);
        hand.can_all_be_read();
        hand.turn_the_wheel("line", 20.0);
        assert!(hand.scrolled("line") > 0.0);
        hand.read();
    }
    let mut hand = who_say(calla_and_bram);
    hand.listen();
    assert!(!hand.on_show("line scrollbar"));
}

/// Spec #85: an answer "waits while Help is open, while I look back and while the table is paused".
/// So does a line, and Space reads nothing there.
#[test]
fn a_line_waits_while_the_table_is_out_of_reach() {
    for (away, back) in [
        (Press::Pause, Press::Resume),
        (Press::OpenHelp, Press::CloseHelp),
        (Press::Earlier, Press::BackToNow),
    ] {
        let mut hand = who_say(calla_and_bram);
        hand.listen();
        hand.clicks(away, 1);
        hand.keys(" ");
        hand.next();
        hand.later(60 * SECOND);
        if away == Press::Earlier {
            assert!(!hand.on_show("balloon"), "it was said later than that");
            assert!(!hand.says("has said something"));
            let waits = "What is said waits here until you are back at the live moment.";
            assert_eq!(hand.times(waits), 1);
        }
        hand.clicks(back, 1);
        assert!(hand.quotes(SIX), "{away:?}");
    }
}

/// Two quick clicks on Next, or two taps of Space, in one frame read the line on show, and not the
/// one that is to come.
#[test]
fn a_late_press_on_next_reads_nothing_more() {
    let mut hand = who_say(chatter);
    hand.listen();
    let first = hand.unread().unwrap().number;
    let shown = hand.table().shown().unwrap();
    hand.clicks(Press::Next(shown), 2);
    hand.keys("  ");
    hand.next();
    hand.listen();
    assert_eq!(hand.unread().unwrap().number, first + 1);

    // Nor do they pass over a balloon of the same line.
    let mut hand = who_say(dorn_tells);
    hand.listen();
    let shown = hand.table().shown().unwrap();
    hand.clicks(Press::Next(shown), 2);
    assert!(hand.quotes(STORY[1]));
    hand.keys("  ");
    hand.next();
    assert!(hand.quotes(STORY[2]));
}

// ---- Balloon by balloon ----

/// Dorn's story, which he tells the owner as he calls. Its sentences have 49, 29 and 103
/// characters; none of them can join, so they stand in three balloons.
pub const STORY: [&str; 3] = [
    "I worked nights at a lighthouse for eleven years.",
    "Nobody bluffed me there once.",
    "Nobody spoke to me either, I grant you, but when the fog came down I always knew exactly \
     where I stood.",
];

pub fn dorn_tells(question: &Question) -> Option<Line> {
    let tells = question.seat == Seat::D && matches!(question.asks, Asks::Decide(_));
    tells.then(|| line(To::Member(Seat::A), &STORY.join(" ")))
}

impl Played {
    /// This balloon alone stands on show, with its place in the line.
    pub fn has_come_to(&mut self, balloon: usize) {
        for (index, words) in STORY.into_iter().enumerate() {
            assert_eq!(self.quotes(words), index == balloon, "{words}");
        }
        assert!(self.says(&format!("{} of 3 \u{b7} waiting", balloon + 1)));
        assert!(self.says("sly, to you"));
        assert!(!self.talk_has(STORY[2]), "nobody has read the line yet");
        self.can_all_be_read();
    }
}

/// `art/rounds/01-table`, "Short sentences share a balloon": the balloon counts balloons and
/// advances with Next or Space. The last Next or Space reads the line.
#[test]
fn a_line_is_read_balloon_by_balloon() {
    let mut hand = who_say(dorn_tells);
    hand.listen();
    hand.has_come_to(0);
    hand.read();
    hand.has_come_to(1);
    let there = hand.position();
    hand.later(60 * SECOND);
    assert_eq!(hand.position(), there, "play waits for the whole line");
    hand.keys(" ");
    hand.next();
    hand.has_come_to(2);
    hand.read();
    assert!(!hand.on_show("balloon"));
    assert!(hand.talk_has(&STORY.join(" ")));
}

/// Issue #118: "No words about a waiting line or a refused press are left over." Bram looks for an
/// answer to Dorn, so the buttons are open, and says it after a press that placed nothing.
#[test]
fn a_new_line_takes_the_place_of_a_refused_press() {
    let mut hand = who_say(|question| match (question.seat, question.asks) {
        (Seat::D, Asks::Decide(_)) => Some(line(To::Member(Seat::B), "Well, Bram?")),
        (Seat::B, Asks::Speak) => Some(line(To::Table, "Well what?")),
        _ => None,
    });
    hand.listen();
    hand.read();
    assert!(!hand.buttons_are_closed());
    hand.fill("amount", "3");
    hand.next();
    hand.click("raise");
    hand.next();
    assert!(hand.says("Not placed"));
    hand.listen();
    assert!(hand.buttons_are_closed() && !hand.says("Not placed"));
    assert!(hand.says("Bram\u{2019}s line waits."));
    hand.read();
    assert!(!hand.buttons_are_closed() && !hand.says("Not placed"));
    assert_eq!(hand.table().amount, "3");
}

/// A reply reads all of a line. A move reads none of it, and is closed until
/// the last balloon has been read.
#[test]
fn a_reply_reads_every_balloon_and_a_move_none() {
    let whole = STORY.join(" ");
    let at_the_second = || {
        let mut hand = who_say(dorn_tells);
        hand.listen();
        hand.read();
        hand.watch();
        hand.has_come_to(1);
        hand
    };
    let mut hand = at_the_second();
    hand.fill("reply", "Go on.");
    hand.next();
    hand.enter();
    hand.next();
    assert!(!hand.on_show("balloon") && hand.talk_has(&whole));

    let mut hand = at_the_second();
    for balloon in [1, 2] {
        hand.click("call");
        hand.next();
        hand.has_come_to(balloon);
        assert!(hand.buttons_are_closed());
        hand.read();
    }
    assert!(!hand.on_show("balloon") && hand.talk_has(&whole));
    hand.act(Action::Call);
}

/// Issue #118: "With the keyboard in the amount field, Space reads the waiting sentence and the
/// amount is unchanged. Enter there places nothing, whether or not a line waits."
#[test]
fn space_reads_while_an_amount_is_set() {
    let mut hand = who_say(dorn_tells);
    hand.listen();
    let before = hand.table().view().clone();
    hand.fill("amount", "40");
    hand.next();
    for balloon in [0, 1, 2] {
        hand.has_come_to(balloon);
        hand.enter();
        hand.next();
        hand.has_come_to(balloon);
        hand.keys(" ");
        hand.next();
        assert_eq!(hand.has_the_keyboard(), Some("amount"));
        assert_eq!(hand.typed_in("amount"), "40");
    }
    assert!(!hand.on_show("balloon") && hand.talk_has(&STORY.join(" ")));
    hand.enter();
    hand.next();
    assert_eq!(hand.table().view(), &before, "nothing is placed");

    // In the reply it is a letter.
    let mut hand = who_say(dorn_tells);
    hand.listen();
    hand.fill("reply", "Go");
    hand.next();
    hand.keys(" on");
    hand.next();
    hand.has_come_to(0);
}

/// Help, a pause and a look back leave the owner at the balloon they had come to.
#[test]
fn the_balloon_waits_while_the_table_is_out_of_reach() {
    for (away, back) in [
        (Press::Pause, Press::Resume),
        (Press::OpenHelp, Press::CloseHelp),
        (Press::Earlier, Press::BackToNow),
    ] {
        let mut hand = who_say(dorn_tells);
        hand.listen();
        hand.read();
        hand.clicks(away, 1);
        hand.keys(" ");
        hand.next();
        hand.clicks(back, 1);
        hand.has_come_to(1);
    }
}

/// On the sheet the whole line stands at once, as direction M draws it, and one Next reads it. At
/// the table it is where the owner had come to.
#[test]
fn the_sheet_has_the_whole_line() {
    let after: Says = |question| {
        let tells = question.seat == Seat::B && question.asks == Asks::Speak;
        tells.then(|| line(To::Member(Seat::A), &STORY.join(" ")))
    };
    let mut hand = who_say(after);
    while !hand.table().hand_is_over() {
        hand.watch();
        if hand.table().choices().is_some() {
            hand.act(calls(hand.table().view()));
        }
    }
    hand.listen();
    hand.read();
    hand.has_come_to(1);
    hand.presses(Press::ToTheSheet { after: 1 });
    assert!(hand.quotes(&STORY.join(" ")) && !hand.says(" of 3"));
    hand.can_all_be_read();
    hand.presses(Press::TopUp { after: 1 });
    hand.presses(Press::ToTheTable { after: 1 });
    hand.has_come_to(1);
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.read();
    assert!(hand.unread().is_none() && hand.talk_has(&STORY.join(" ")));
}

/// The type goes by whether the balloon fits in three lines of large type (46 px) or needs small
/// type (36 px). Each balloon begins at its top, whatever the one before it needed.
#[test]
fn each_balloon_has_its_own_type_and_begins_at_its_top() {
    let says: Says = |question| {
        let long = "Seven wide women waited while Willem won, and nobody said a word to them, ";
        let long = format!("{}until it rained.", long.repeat(2));
        let words = format!("Listen. {long} Yes.");
        (question.seat == Seat::C).then(|| line(To::Table, &words))
    };
    let mut hand = who_say(says);
    hand.listen();
    assert_eq!(hand.size_of("\u{201c}Listen.\u{201d}"), 46.0);
    assert!(!hand.on_show("line scrollbar"));
    hand.read();
    assert_eq!(hand.size_of("until it rained.\u{201d}"), 36.0);
    assert!(hand.on_show("line scrollbar"));
    assert_eq!(hand.scrolled("line"), 0.0);
    hand.turn_the_wheel("line", 20.0);
    assert!(hand.scrolled("line") > 0.0);
    hand.can_all_be_read();
    hand.read();
    assert_eq!(hand.size_of("\u{201c}Yes.\u{201d}"), 46.0);
    assert_eq!(hand.scrolled("line"), 0.0);
}

/// Fifty short "No." sentences pack into a few balloons rather than fifty, and a line that still
/// takes more than four balloons shows its count without dots.
#[test]
fn many_short_sentences_are_counted() {
    let fifty_no: Says = |question| {
        let words = "No. ".repeat(LONGEST_LINE / 4);
        (question.seat == Seat::C).then(|| line(To::Member(Seat::B), words.trim_end()))
    };
    let mut hand = who_say(fifty_no);
    hand.listen();
    let mut seen_words = Vec::new();
    let mut count = 0usize;
    while hand.on_show("balloon") {
        count += 1;
        let laid = hand.line_layout();
        assert!(laid.lines <= 3, "balloon {count} drew {} lines", laid.lines);
        assert!(laid.area.max.x <= laid.column.max.x + 1.0, "{laid:?}");
        assert!(!hand.on_show("line scrollbar"), "balloon {count} scrolled");
        let text = laid.text.replace('\n', " ");
        let inner = text
            .strip_prefix('\u{201c}')
            .and_then(|it| it.strip_suffix('\u{201d}'))
            .expect("quoted balloon text");
        seen_words.push(inner.to_owned());
        hand.can_all_be_read();
        hand.read();
    }
    assert!(count < 5, "fifty 'No.'s packed into {count} balloons");
    assert_eq!(
        seen_words.join(" "),
        "No. ".repeat(LONGEST_LINE / 4).trim_end()
    );

    // Four balloons still show four dots; five balloons show none.
    const FIVE: [&str; 5] = [
        "WWWWWW WWWWWW WWWWWW WWWWWW.",
        "MMMMMM MMMMMM MMMMMM MMMMMM.",
        "WWWWWW MMMMMM WWWWWW MMMMMM.",
        "MMMMMM WWWWWW MMMMMM WWWWWW.",
        "WWWWWW WWWWWW MMMMMM MMMMMM.",
    ];
    let four_balloons: Says = |question| {
        let joined = FIVE[..4].join(" ");
        (question.seat == Seat::C).then(|| line(To::Member(Seat::B), &joined))
    };
    let mut hand = who_say(four_balloons);
    hand.listen();
    for (index, sentence) in FIVE[..4].iter().enumerate() {
        assert!(
            hand.quotes(sentence),
            "balloon {index}: {:?}",
            hand.line_layout().text
        );
        assert!(hand.says(&format!("{} of 4 \u{b7} waiting", index + 1)));
        assert_eq!(hand.balloon_dots(), 4, "four balloons show four dots");
        hand.can_all_be_read();
        hand.read();
    }
    assert!(!hand.on_show("balloon"));

    let five_balloons: Says = |question| {
        let joined = FIVE.join(" ");
        assert!(joined.chars().count() <= LONGEST_LINE);
        (question.seat == Seat::C).then(|| line(To::Member(Seat::B), &joined))
    };
    let mut hand = who_say(five_balloons);
    hand.listen();
    for (index, sentence) in FIVE.into_iter().enumerate() {
        assert!(
            hand.quotes(sentence),
            "balloon {index}: {:?}",
            hand.line_layout().text
        );
        assert!(hand.says(&format!("{} of 5 \u{b7} waiting", index + 1)));
        assert_eq!(
            hand.balloon_dots(),
            0,
            "above four balloons there are no dots"
        );
        hand.can_all_be_read();
        hand.read();
    }
    assert!(!hand.on_show("balloon"));
}

// ---- On the sheet ----

/// Issue #88: "Between hands the sheet has the talk and a field for it." Direction M sets what was
/// said before the hand ended apart, and holds the line on show in a box with a coral edge.
#[test]
fn the_sheet_has_the_talk() {
    let mut hand = who_say(after_the_hand);
    hand.goes_to_the_sheet();
    assert!(hand.says("TABLE TALK") && hand.talk_has("Hand 1 ended"));
    assert!(hand.says("Say something to the table"));
    // Bram has won, so his chips changed most.
    assert!(hand.says("Bram is thinking of something to say\u{2026}"));
    assert!(hand.talk_has("THINKING"));
    hand.can_all_be_read();
    hand.listen();
    assert!(hand.quotes("Sixes!") && hand.talk_has("sly"));
    assert!(!hand.says("is thinking of") && !hand.talk_has("THINKING"));
    hand.can_all_be_read();
    hand.read();
    assert!(hand.talk_has("Sixes!") && !hand.quotes("Sixes!"));
    assert!(hand.says("Calla is thinking of something to say\u{2026}"));
    // Space does the same, and so does a reply.
    hand.listen();
    hand.keys(" ");
    hand.next();
    assert!(hand.talk_has("Well."));
    hand.listen();
    hand.fill("reply", "Good night, Dorn.");
    hand.next();
    hand.enter();
    hand.next();
    assert!(hand.talk_has("I was asleep.") && hand.talk_has("Good night, Dorn."));
    assert_eq!(hand.typed_in("reply"), "");
    hand.can_all_be_read();
}

/// Only whoever was spoken to looks for an answer. The owner speaks to Calla while Bram looks for
/// something to say, then to Bram while he still does, and in the end to the whole table.
#[test]
fn whoever_was_not_spoken_to_looks_for_something_to_say() {
    let mut hand = who_say(|_| None);
    hand.goes_to_the_sheet();
    let say = |hand: &mut Played, words: &str| {
        hand.fill("reply", words);
        hand.next();
        hand.enter();
        hand.next();
    };
    let thinks = |hand: &mut Played| {
        let lines = hand.words().into_iter();
        let mut lines = lines.filter(|line| line.contains(" is thinking of "));
        let line = lines.next();
        assert_eq!(lines.next(), None);
        line
    };
    say(&mut hand, "Good night, Calla.");
    say(&mut hand, "And you, Bram?");
    let mut seen = vec![thinks(&mut hand)];
    while seen.last().unwrap().is_some() {
        assert!(seen.len() < 60, "somebody thinks for ever: {seen:?}");
        hand.later(SECOND);
        seen.push(thinks(&mut hand));
    }
    seen.dedup();
    let expected = [
        "Bram is thinking of something to say\u{2026}",
        "Bram is thinking of an answer\u{2026}",
        "Calla is thinking of an answer\u{2026}",
        "Dorn is thinking of something to say\u{2026}",
    ];
    let seen: Vec<_> = seen.iter().flatten().collect();
    assert_eq!(seen, expected);
    // The latest line was the owner's own ("And you, Bram?"), after which Bram was asked first.
    say(&mut hand, "Well played, all of you.");
    assert!(hand.says(expected[1]));
}

/// Issue #123: after reading a member's line to the owner, an unnamed line from the owner asks
/// that member rather than whoever has been silent longest, and stays to everybody in Table Talk.
#[test]
fn unnamed_line_after_reading_asks_the_last_speaker_and_stays_to_everybody_in_table_talk() {
    let says: Says = |question| match (question.seat, question.asks) {
        (Seat::D, Asks::Decide(_)) => Some(line(To::Member(Seat::A), "Easy call.")),
        (Seat::D, Asks::Speak) => Some(line(To::Member(Seat::A), "Always am.")),
        _ => None,
    };
    let mut hand = who_say(says);
    hand.listen();
    assert!(hand.quotes("Easy call."));
    hand.read();
    hand.fill("reply", "You\u{2019}re very sure of yourself.");
    hand.next();
    hand.enter();
    hand.next();
    assert!(hand.talk_has("You\u{2019}re very sure of yourself."));
    assert!(!hand.talk_has("to Dorn  You\u{2019}re very sure of yourself."));
    assert!(hand.says("Dorn is thinking of an answer\u{2026}"));
    hand.can_all_be_read();
    hand.listen();
    assert!(hand.quotes("Always am."));
    hand.read();
    hand.can_all_be_read();
}

/// Issue #87: "'Back' returns to the sheet with nothing changed." So it does with a result and a
/// talk that the owner has scrolled.
#[test]
fn back_returns_to_where_the_owner_was_reading() {
    let at_length: Says = |question| {
        let words = format!("This is what I say to question {}. ", question.number).repeat(5);
        Some(line(To::Table, words.trim_end()))
    };
    let mut hand = three_pots(Answers::of(all_in, |_| None).who_say(at_length));
    hand.goes_to_the_sheet();
    hand.turn_the_wheel("result", 1.0);
    hand.turn_the_wheel("table talk", -2.0);
    let places = |hand: &mut Played| ["result", "table talk"].map(|it| hand.scrolled(it));
    let read = places(&mut hand);
    assert!(read[0] > 0.0);
    hand.turn_the_wheel("table talk", 100.0);
    assert!(
        hand.scrolled("table talk") > read[1],
        "it was not at its end"
    );
    hand.turn_the_wheel("table talk", -2.0);
    assert_eq!(places(&mut hand), read);
    hand.presses(Press::ToTheTable { after: 1 });
    hand.presses(Press::ToTheSheet { after: 1 });
    assert_eq!(places(&mut hand), read);
}

/// The sheet shows a whole line and the table one balloon of it, and each scrolls by itself.
/// What the owner scrolls in the one changes nothing in the other.
#[test]
fn the_line_on_the_sheet_and_its_balloon_keep_their_own_places() {
    let says: Says = |question| {
        let long = "Seven wide women waited while Willem won, and nobody said a word to them, ";
        let words = format!("Listen. {long}{long}until it rained.");
        (question.asks == Asks::Speak).then(|| line(To::Table, &words))
    };
    let mut hand = who_say(says);
    hand.goes_to_the_sheet();
    hand.listen();
    hand.turn_the_wheel("line", 1.0);
    let sheet = hand.scrolled("line");
    assert!(sheet > 0.0);
    hand.presses(Press::ToTheTable { after: 1 });
    hand.read();
    assert_eq!(hand.scrolled("line"), 0.0, "the balloon begins at its top");
    hand.turn_the_wheel("line", 20.0);
    let table = hand.scrolled("line");
    assert!(table > 0.0 && table != sheet);
    for _ in 0..2 {
        hand.presses(Press::ToTheSheet { after: 1 });
        assert_eq!(hand.scrolled("line"), sheet);
        hand.presses(Press::ToTheTable { after: 1 });
        assert_eq!(hand.scrolled("line"), table);
    }
}

/// Issue #88: "'Deal' is open throughout, and somebody who is only looking for something to say
/// doesn't hold it up." So it is with a line that nobody has read.
#[test]
fn the_owner_deals_during_the_talk() {
    for reads_it_first in [false, true] {
        let mut hand = who_say(after_the_hand);
        hand.goes_to_the_sheet();
        if reads_it_first {
            hand.listen();
        }
        hand.fill("reply", "Deal alrea");
        hand.next();
        assert!(hand.says("everyone is ready"));
        hand.presses(Press::Deal { after: 1 });
        assert_eq!(hand.table().live_view().moment.hand, 2);
        assert!(!hand.table().at_the_sheet());
        assert_eq!(hand.talk_has("Sixes!"), reads_it_first);
        assert_eq!(hand.typed_in("reply"), "Deal alrea");
        hand.can_all_be_read();
    }
}

/// The three others buy in again with a word for the owner, who asks for the next hand at the first
/// of them. It waits for each of the other lines to be read, and the button says so.
#[test]
fn a_deal_waits_until_you_have_read_what_was_said() {
    let deal = cards(["A♥ 3♥", "5♣ 4♦", "J♣ 9♣", "T♣ 8♦"], "K♠ K♦ 6♠ 6♥ 2♣");
    let says: Says = |question| {
        let at_zero = matches!(question.asks, Asks::BuyInOrLeave { .. });
        at_zero.then(|| line(To::Member(Seat::A), "Again."))
    };
    let mut hand = evening_of(deal, all_in, says);
    hand.play_to_the_end(most);
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.listen();
    hand.presses(Press::Deal { after: 1 });
    for name in ["Calla", "Dorn"] {
        hand.listen();
        let waits = format!("waits until you have read what {name} said.");
        assert!(hand.says(&waits), "{:#?}", hand.words());
        hand.can_all_be_read();
        hand.later(60 * SECOND);
        assert_eq!(hand.table().live_view().moment.hand, 1);
        hand.read();
    }
    while hand.table().live_view().moment.hand == 1 {
        hand.until_due();
    }
}

/// The talk of a whole hand is longer than its place on the sheet. It shows the end of it, and it
/// stays where the owner has scrolled it.
#[test]
fn the_talk_on_the_sheet_keeps_its_place() {
    let mut hand = who_say(chatter);
    hand.goes_to_the_sheet();
    assert!(hand.on_show("talk scrollbar"));
    let end = hand.scrolled("table talk");
    assert!(end > 0.0);
    hand.turn_the_wheel("table talk", -3.0);
    let read = hand.scrolled("table talk");
    assert!(read < end, "the wheel moved it from {end} to {read}");
    for _ in 0..2 {
        hand.listen();
        assert_eq!(hand.scrolled("table talk"), read);
        hand.can_all_be_read();
        hand.read();
        assert_eq!(hand.scrolled("table talk"), read);
    }
}

/// Direction M: what was said while the hand was played stands above the line that says it ended,
/// and what was said since below it.
#[test]
fn the_end_of_the_hand_parts_the_talk() {
    let mut hand = who_say(chatter);
    hand.goes_to_the_sheet();
    let before = hand.table().evening().unwrap().said().len();
    hand.listen();
    hand.read();
    let lines = hand.lines_in("table talk");
    let is_said = |line: &&String| line.starts_with("This is what I say");
    let ended = lines.iter().position(|line| line == "Hand 1 ended");
    let ended = ended.expect("the end of the hand");
    let above = lines[..ended].iter().filter(is_said).count();
    let below = lines[ended..].iter().filter(is_said).count();
    assert_eq!((above, below), (before, 1), "{lines:#?}");
}

/// The longest line on the sheet, which scrolls in its box there.
#[test]
fn the_longest_line_can_be_read_on_the_sheet() {
    let says: Says = |question| {
        let words = "Seven wide women waited while Willem won. ".repeat(5);
        let words: String = words.chars().take(LONGEST_LINE).collect();
        (question.asks == Asks::Speak).then(|| line(To::Member(Seat::A), &words))
    };
    let mut hand = who_say(says);
    hand.goes_to_the_sheet();
    hand.listen();
    assert!(hand.on_show("line scrollbar"));
    hand.can_all_be_read();
    hand.turn_the_wheel("line", 20.0);
    assert!(hand.scrolled("line") > 0.0);
}

/// Issue #117: Table Talk names whoever is called out ahead of someone only mentioned, and asks
/// several called-out members in order.
#[test]
fn table_talk_names_called_out_listeners_and_asks_them_in_order() {
    let answers: Says = |question| match (question.seat, question.asks) {
        (Seat::B, Asks::Speak) => Some(line(To::Member(Seat::A), "Nothing to fear here.")),
        (Seat::D, Asks::Speak) => Some(line(To::Member(Seat::A), "I say we play on.")),
        _ => None,
    };
    let mut hand = who_say(answers);
    hand.watch();
    let say = |hand: &mut Played, words: &str| {
        hand.fill("reply", words);
        hand.next();
        hand.enter();
        hand.next();
    };
    say(
        &mut hand,
        "Calla frightens me, Bram. Tell me something kind",
    );
    assert!(hand.says("to Bram  Calla frightens me, Bram. Tell me something kind"));
    assert!(hand.says("Bram is thinking of an answer\u{2026}"));
    hand.can_all_be_read();
    hand.listen();
    assert!(hand.quotes("Nothing to fear here."));
    hand.read();

    say(&mut hand, "Dorn, Bram, what do you think?");
    assert!(hand.says("to Dorn and Bram  Dorn, Bram, what do you think?"));
    assert!(hand.says("Dorn is thinking of an answer\u{2026}"));
    hand.can_all_be_read();
    hand.listen();
    assert!(hand.quotes("I say we play on."));
    hand.read();
    assert!(hand.says("Bram is thinking of an answer\u{2026}"));
    hand.listen();
    assert!(hand.quotes("Nothing to fear here."));
    hand.read();
    hand.can_all_be_read();
}

/// Issue #117: a member going home stays seated for goodbyes with their row saying so, Deal never
/// waits for a goodbye, and when everybody else is going home Deal is closed until the evening
/// ends with those last words heard.
#[test]
fn goodbyes_stay_open_until_talk_ends_or_deal() {
    let goodbyes: Says = |question| match (question.seat, question.asks) {
        (Seat::D, Asks::Speak) => {
            let reply = question
                .said
                .iter()
                .any(|it| it.words.contains("Safe home"));
            let words = if reply {
                "Good night, everyone."
            } else {
                "I\u{2019}ll be off."
            };
            Some(line(To::Table, words))
        }
        (Seat::C, Asks::Speak) if question.going_home.contains(&Seat::D) => {
            Some(line(To::Member(Seat::D), "Bye, Dorn."))
        }
        _ => None,
    };
    let going_home_dorn = || {
        first_dealt(
            staged_hand::cards(),
            Answers::of(slowly, |view| {
                (view.seat == Seat::D).then_some(Afterwards::Leave)
            })
            .who_say(goodbyes),
        )
    };

    let say_safe_home = |hand: &mut Played| {
        hand.fill("reply", "Safe home, Dorn.");
        hand.next();
        hand.enter();
        hand.next();
        while !hand.says("Dorn is thinking of an answer\u{2026}") {
            hand.until_due();
        }
    };

    // Case 1: Dorn shows as going home, answers the owner's goodbye, receives Calla's, and then
    // leaves once talk ends.
    let mut hand = going_home_dorn();
    hand.goes_to_the_sheet();
    hand.later(SECOND);
    assert!(hand.says("going home") && hand.says("GOING HOME"));
    hand.can_all_be_read();
    say_safe_home(&mut hand);
    hand.listen();
    assert!(hand.quotes("Good night, everyone."));
    hand.read();
    assert!(hand.talk_has("Good night, everyone."));
    while hand.table().view().members.contains_key(&Seat::D) {
        if hand.unread().is_some() {
            hand.read();
        } else {
            hand.until_due();
        }
    }
    assert!(hand.talk_has("Bye, Dorn."));
    assert!(hand.says("left after hand 1") && hand.says("LEFT"));
    hand.can_all_be_read();

    // Case 2: Deal never waits for a goodbye and removes Dorn at once before Hand 2.
    let mut hand = going_home_dorn();
    hand.goes_to_the_sheet();
    hand.later(SECOND);
    say_safe_home(&mut hand);
    assert!(hand.says("everyone is ready"));
    hand.presses(Press::Deal { after: 1 });
    assert_eq!(hand.table().live_view().moment.hand, 2);
    assert!(!hand.table().at_the_sheet());
    assert!(!hand.table().live_view().members.contains_key(&Seat::D));
    hand.can_all_be_read();

    // Case 3: When everybody else is going home, Deal stays closed and the evening ends by itself
    // once the last words are heard.
    let last_words: Says = |question| match question.asks {
        Asks::Speak => Some(line(To::Table, "Good night.")),
        _ => None,
    };
    let mut hand = first_dealt(
        staged_hand::cards(),
        Answers::of(slowly, |_| Some(Afterwards::Leave)).who_say(last_words),
    );
    hand.goes_to_the_sheet();
    hand.later(SECOND);
    assert!(hand.says("Everybody else is going home."));
    assert!(!hand.on_show("deal"));
    hand.can_all_be_read();
    while !hand.table().has_ended() {
        if hand.unread().is_some() {
            hand.read();
        } else {
            hand.until_due();
        }
    }
    assert!(hand.says("THE EVENING IS OVER"));
    assert!(hand.talk_has("Good night."));
    hand.can_all_be_read();

    // Case 4: If the owner pressed Deal while the last staying member at zero still decided, and
    // they choose to go home with a farewell line, Deal closes to "Everybody else is going home."
    let deal = cards(["A♥ 3♥", "5♣ 4♦", "J♣ 9♣", "T♣ 8♦"], "K♠ K♦ 6♠ 6♥ 2♣");
    let leaves_at_zero: Sends = |question, _| match question.asks {
        Asks::BuyInOrLeave { .. } => vec![(
            4 * SECOND,
            Reply::BetweenHands(poker_unfolded::BetweenHands::Leave),
        )],
        _ => vec![(SECOND, reply(question, most))],
    };
    let farewell: Says = |question| match (question.seat, question.asks) {
        (Seat::D, Asks::BuyInOrLeave { .. }) => {
            Some(line(To::Table, "That\u{2019}s me done, good night."))
        }
        _ => None,
    };
    let mut hand = first_dealt(
        deal,
        Answers::of(leaves_at_zero, |view| {
            (view.seat != Seat::D).then_some(Afterwards::Leave)
        })
        .who_say(farewell),
    );
    hand.play_to_the_end(most);
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.presses(Press::Deal { after: 1 });
    assert!(hand.says("Hand 2 is next"));
    hand.listen();
    assert!(hand.quotes("That\u{2019}s me done, good night."));
    assert!(!hand.says("Hand 2 is next"));
    assert!(hand.says("Everybody else is going home."));
    hand.can_all_be_read();
    hand.later(crate::JUST_NOW);
    hand.read();
    while !hand.table().has_ended() {
        hand.until_due();
    }
    assert!(hand.says("THE EVENING IS OVER"));
    assert!(hand.talk_has("That\u{2019}s me done, good night."));
    hand.can_all_be_read();
}

/// Table Talk "holds everything said tonight", also once the evening is over. Nobody hears the
/// owner any more, so there is no field.
#[test]
fn the_talk_can_be_read_after_the_evening() {
    let mut hand = who_say(after_the_hand);
    hand.goes_to_the_sheet();
    hand.listen();
    hand.fill("reply", "Good ni");
    hand.next();
    hand.presses(Press::AskToEnd);
    hand.presses(Press::EndIt);
    assert!(hand.table().has_ended());
    assert!(hand.talk_has("Sixes!"));
    assert!(!hand.on_show("reply") && !hand.says("Say something to the table"));
    assert_eq!(hand.has_the_keyboard(), None);
    hand.can_all_be_read();
}

// ---- Whole evenings ----

/// Says something of any length to anybody, or nothing. What it does follows from the question
/// alone.
fn says_anything(question: &Question) -> Option<Line> {
    let number = question.number as usize;
    let others = question.view.members.keys().copied();
    let others: Vec<Seat> = others.filter(|seat| *seat != question.seat).collect();
    let to = match number % 5 {
        0 => return None,
        1 | 2 => To::Table,
        _ => To::Member(others[number % others.len()]),
    };
    let words = "Wait, was that my card? ".repeat(9);
    let words: String = words.chars().take(4 + number * 37 % 197).collect();
    let expression = [Expression::Flustered, Expression::AtEase][number % 2];
    Some(Line {
        expression,
        ..line(to, &words)
    })
}

/// Everything on show can be read, whoever says what, for as long as an evening goes.
#[test]
fn every_moment_of_the_talk_can_be_read() {
    let mut problems = BTreeMap::new();
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for number in 0..3 {
        let mut underway = who_mean(number, plays_anything, means_anything);
        underway.seats =
            Box::new(Answers::of(plays_anything, means_anything).who_say(says_anything));
        let mut hand = Played::evening(underway);
        let mut moments = 0;
        while hand.table().view().moment.hand < 5 && !hand.table().has_ended() {
            moments += 1;
            assert!(moments < FOR_EVER, "evening {number} never ends");
            for problem in hand.unreadable() {
                let at = hand.table().view().moment;
                problems.entry(problem).or_insert((number, at));
            }
            let at_the_sheet = hand.table().at_the_sheet();
            let does = match hand.table().shown() {
                Some(shown) => {
                    hand.clicks(Press::Next(shown), 1);
                    assert_ne!(hand.table().shown(), Some(shown), "Next goes on");
                    if at_the_sheet {
                        "reading there"
                    } else {
                        "reading"
                    }
                }
                None if at_the_sheet && hand.table().looks_for_words().is_some() => {
                    hand.until_due();
                    "listening"
                }
                None => hand.plays_on(),
            };
            *seen.entry(does).or_default() += 1;
        }
    }
    println!("{seen:?}");
    assert!(
        seen["reading"] > 50 && seen["reading there"] > 10,
        "{seen:?}"
    );
    assert!(problems.is_empty(), "{problems:#?}");
}

/// Issue #171: the owner's examples and row B of `art/rounds/01-table/balloon-limits.png` divide
/// into balloons under limit B, with measured large/small type, matching rendered line counts, and
/// balloon counts ("waiting" without dots when a single balloon holds the line).
#[test]
fn short_sentences_share_a_balloon_in_the_owner_and_sheet_examples() {
    const OWNER_ONE: &str = "So. I've lost. I would have wished something better for such an \
                             evening, but it seems luck isn't with me. Tomorrow then.";
    const OWNER_TWO: &str = "Ha ha! I knew I had it. You were bluffing!";
    const SHEET_LINE: &str = "Oh, that was unkind. I had such plans for those chips. A new coat. \
                              A small boat, perhaps. Deal again.";
    fn says_one(question: &Question) -> Option<Line> {
        let speaks = question.seat == Seat::C && matches!(question.asks, Asks::Decide(_));
        speaks.then(|| line(To::Member(Seat::A), OWNER_ONE))
    }
    fn says_two(question: &Question) -> Option<Line> {
        let speaks = question.seat == Seat::C && matches!(question.asks, Asks::Decide(_));
        speaks.then(|| line(To::Member(Seat::A), OWNER_TWO))
    }
    fn says_sheet(question: &Question) -> Option<Line> {
        let speaks = question.seat == Seat::C && matches!(question.asks, Asks::Decide(_));
        speaks.then(|| line(To::Member(Seat::A), SHEET_LINE))
    }

    struct Expected {
        words: &'static str,
        size: f32,
        max_lines: usize,
    }
    struct Case<'a> {
        spoken: &'static str,
        says: Says,
        balloons: &'a [Expected],
    }
    const fn balloon(words: &'static str, size: f32, max_lines: usize) -> Expected {
        Expected {
            words,
            size,
            max_lines,
        }
    }

    let cases = [
        Case {
            spoken: OWNER_ONE,
            says: says_one,
            balloons: &[
                balloon("So. I've lost.", 46.0, 3),
                // A single 4-line sentence stands alone without joining; 4 × 46 = 184 still fits.
                balloon(
                    "I would have wished something better for such an evening, but it seems luck \
                     isn't with me.",
                    36.0,
                    4,
                ),
                balloon("Tomorrow then.", 46.0, 3),
            ],
        },
        Case {
            spoken: OWNER_TWO,
            says: says_two,
            balloons: &[balloon(OWNER_TWO, 46.0, 3)],
        },
        Case {
            spoken: SHEET_LINE,
            says: says_sheet,
            balloons: &[
                balloon(
                    "Oh, that was unkind. I had such plans for those chips. A new coat.",
                    36.0,
                    3,
                ),
                balloon("A small boat, perhaps. Deal again.", 46.0, 3),
            ],
        },
    ];

    for Case {
        spoken,
        says,
        balloons: expected,
    } in cases
    {
        let mut hand = first_dealt(
            staged_hand::cards(),
            Answers::of(slowly, |_| None).who_say(says),
        );
        hand.listen();
        let count = expected.len();
        for (
            index,
            &Expected {
                words,
                size: expected_size,
                max_lines,
            },
        ) in expected.iter().enumerate()
        {
            assert!(
                hand.quotes(words),
                "case {spoken:?}, balloon {index}: got {:?}",
                hand.line_layout().text
            );
            let laid = hand.line_layout();
            assert_eq!(
                laid.size, expected_size,
                "case {spoken:?}, balloon {index}: {laid:?}"
            );
            assert!(
                laid.lines <= max_lines,
                "case {spoken:?}, balloon {index} drew {} lines (expected <= {max_lines}): {laid:?}",
                laid.lines
            );
            assert!(
                laid.area.max.x <= laid.column.max.x + 1.0,
                "case {spoken:?}, balloon {index} ink {:?} exceeds column {:?}",
                laid.area,
                laid.column
            );
            assert!(
                !hand.on_show("line scrollbar"),
                "case {spoken:?}, balloon {index} should not scroll: {laid:?}"
            );
            if count == 1 {
                assert_eq!(hand.balloon_dots(), 0, "single balloon has no dot");
                assert!(hand.times("waiting") == 1, "{:#?}", hand.words());
                assert!(!hand.says("1 of 1"), "{:#?}", hand.words());
            } else {
                assert_eq!(hand.balloon_dots(), count, "dots match balloon count");
                assert!(
                    hand.says(&format!("{} of {count} \u{b7} waiting", index + 1)),
                    "{:#?}",
                    hand.words()
                );
            }
            hand.can_all_be_read();
            hand.read();
        }
        assert!(!hand.on_show("balloon"), "case {spoken:?} ended");
        assert!(hand.talk_has(spoken), "Table Talk holds whole line");
    }
}

/// Issue #171: large vs small type follows the shipped typeface rather than 60 characters,
/// no balloon in large type needs a scrollbar, and consecutive scrolling balloons each begin at
/// their top.
#[test]
fn type_size_and_scrolling_follow_measured_lines_not_character_count() {
    const NARROW: &str = "It is a little tilt, still I'll sit till it lifts; it fits all right.";
    const WIDE: &str = "WWWWWW WWWWWW WWWWWW WWWWWW WWWWWW.";
    fn says_narrow(question: &Question) -> Option<Line> {
        let speaks = question.seat == Seat::C && matches!(question.asks, Asks::Decide(_));
        speaks.then(|| line(To::Table, NARROW))
    }
    fn says_wide(question: &Question) -> Option<Line> {
        let speaks = question.seat == Seat::C && matches!(question.asks, Asks::Decide(_));
        speaks.then(|| line(To::Table, WIDE))
    }
    fn says_two_scrolling(question: &Question) -> Option<Line> {
        let first = "WWWWWW ".repeat(14);
        let second = "MMMMMM ".repeat(14);
        let words = format!("{}. {}.", first.trim_end(), second.trim_end());
        assert!(words.chars().count() <= LONGEST_LINE);
        let speaks = question.seat == Seat::C && matches!(question.asks, Asks::Decide(_));
        speaks.then(|| line(To::Table, &words))
    }

    // Narrow > 60 chars gets large type (46 px) with <= 3 rendered lines and no scrollbar.
    assert!(NARROW.chars().count() > 60);
    let mut hand = who_say(says_narrow);
    hand.listen();
    let laid = hand.line_layout();
    assert_eq!(laid.size, 46.0, "{laid:?}");
    assert!(laid.lines <= 3, "{laid:?}");
    assert!(laid.area.max.x <= laid.column.max.x + 1.0, "{laid:?}");
    assert!(!hand.on_show("line scrollbar"));
    hand.can_all_be_read();

    // Wide <= 60 chars gets small type (36 px) so large type never needs a scrollbar.
    assert!(WIDE.chars().count() <= 60);
    let mut hand = who_say(says_wide);
    hand.listen();
    let laid = hand.line_layout();
    assert_eq!(laid.size, 36.0, "{laid:?}");
    assert!(laid.lines <= 3, "{laid:?}");
    assert!(laid.area.max.x <= laid.column.max.x + 1.0, "{laid:?}");
    assert!(!hand.on_show("line scrollbar"));
    hand.can_all_be_read();

    // Razor-edge 3-line balloons in both large (46 px) and small (36 px) type draw in exactly 3
    // lines on screen with no scrollbar and stay clear of the scrollbar at left + 590.
    const LARGE_THREE: &str = "Alpha bravo charlie delta echo foxtrot golf hotel india kilo.";
    const SMALL_THREE: &str =
        "Oh, that was unkind. I had such plans for those chips. A new coat of dark velvet cloth.";
    fn says_large_three(question: &Question) -> Option<Line> {
        let speaks = question.seat == Seat::C && matches!(question.asks, Asks::Decide(_));
        speaks.then(|| line(To::Table, LARGE_THREE))
    }
    fn says_small_three(question: &Question) -> Option<Line> {
        let speaks = question.seat == Seat::C && matches!(question.asks, Asks::Decide(_));
        speaks.then(|| line(To::Table, SMALL_THREE))
    }
    for (says, expected_size) in [(says_large_three as Says, 46.0), (says_small_three, 36.0)] {
        let mut hand = who_say(says);
        hand.listen();
        let laid = hand.line_layout();
        assert_eq!(laid.size, expected_size, "{laid:?}");
        assert_eq!(
            laid.lines, 3,
            "razor-edge balloon must draw 3 lines: {laid:?}"
        );
        assert!(
            laid.area.max.x <= laid.column.max.x + 1.0,
            "razor-edge balloon ink {:?} exceeds column {:?}",
            laid.area,
            laid.column
        );
        assert!(!hand.on_show("line scrollbar"), "{laid:?}");
        hand.can_all_be_read();
    }

    // Over-wide unbroken tokens (such as a legal 24-W name), spaceless em-dash dialogue, and
    // breakable Unicode thin spaces (U+2009) all wrap cleanly inside the balloon column rather
    // than overflowing horizontally, and scroll vertically when over four lines.
    fn says_wide_name(question: &Question) -> Option<Line> {
        let speaks = question.seat == Seat::C && matches!(question.asks, Asks::Decide(_));
        speaks.then(|| line(To::Table, "WWWWWWWWWWWWWWWWWWWWWWWW, nice call!"))
    }
    fn says_em_dashes(question: &Question) -> Option<Line> {
        let speaks = question.seat == Seat::C && matches!(question.asks, Asks::Decide(_));
        speaks.then(|| {
            line(
                To::Table,
                "Wait\u{2014}no\u{2014}stop\u{2014}I\u{2014}didn't\u{2014}mean\u{2014}to\u{2014}call\u{2014}that\u{2014}bet\u{2014}right\u{2014}now!",
            )
        })
    }
    fn says_thin_spaces(question: &Question) -> Option<Line> {
        let speaks = question.seat == Seat::C && matches!(question.asks, Asks::Decide(_));
        speaks.then(|| {
            line(
                To::Table,
                "Quiet\u{2009}tonight\u{2009}at\u{2009}The\u{2009}Side\u{2009}Pot\u{2009}with\u{2009}fresh\u{2009}company.",
            )
        })
    }
    fn says_unbroken_200(question: &Question) -> Option<Line> {
        let speaks = question.seat == Seat::C && matches!(question.asks, Asks::Decide(_));
        speaks.then(|| line(To::Table, &"W".repeat(LONGEST_LINE)))
    }
    for (label, says, expects_scroll) in [
        ("24-W name", says_wide_name as Says, false),
        ("em-dashes", says_em_dashes, false),
        ("thin spaces", says_thin_spaces, false),
        ("200 unbroken W", says_unbroken_200, true),
    ] {
        let mut hand = who_say(says);
        hand.listen();
        let laid = hand.line_layout();
        assert!(
            laid.area.max.x <= laid.column.max.x + 1.0,
            "{label} overflowed column {:?}: {:?}",
            laid.column,
            laid.area
        );
        assert_eq!(
            hand.on_show("line scrollbar"),
            expects_scroll,
            "{label}: {laid:?}"
        );
        hand.can_all_be_read();
    }

    // Two consecutive scrolling balloons in one line: scrolling the first leaves the second at its
    // top (0.0).
    let mut hand = who_say(says_two_scrolling);
    hand.listen();
    assert_eq!(hand.line_layout().size, 36.0);
    assert!(hand.on_show("line scrollbar"));
    assert_eq!(hand.scrolled("line"), 0.0);
    hand.turn_the_wheel("line", 20.0);
    assert!(hand.scrolled("line") > 0.0);
    hand.read();
    assert_eq!(hand.line_layout().size, 36.0);
    assert!(hand.on_show("line scrollbar"));
    assert_eq!(
        hand.scrolled("line"),
        0.0,
        "second scrolling balloon starts at its top"
    );
    hand.can_all_be_read();
    hand.read();
    assert!(!hand.on_show("balloon"));
}

/// Issue #171: Next, Space, double clicks, closed actions, Help, Pause, Look back, and replies all
/// operate on joined balloons at the table.
#[test]
fn reading_joined_balloons_with_next_space_double_click_and_interruptions() {
    const LINE: &str = "So. I've lost. I would have wished something better for such an evening, \
                        but it seems luck isn't with me. Tomorrow then.";
    const BALLOONS: [&str; 3] = [
        "So. I've lost.",
        "I would have wished something better for such an evening, but it seems luck isn't with me.",
        "Tomorrow then.",
    ];
    fn dorn_speaks(question: &Question) -> Option<Line> {
        let speaks = question.seat == Seat::D && matches!(question.asks, Asks::Decide(_));
        speaks.then(|| line(To::Member(Seat::A), LINE))
    }

    // 1. Double click on Next passes one balloon, Space double-tap passes one balloon, and actions
    // stay closed until the last balloon is read.
    let mut hand = who_say(dorn_speaks);
    hand.listen();
    while hand.table().choices().is_none() {
        hand.until_due();
    }
    assert!(hand.quotes(BALLOONS[0]) && hand.buttons_are_closed());
    hand.click("call");
    hand.next();
    assert!(hand.quotes(BALLOONS[0]) && hand.buttons_are_closed());

    let shown = hand.table().shown().unwrap();
    hand.clicks(Press::Next(shown), 2);
    assert!(hand.quotes(BALLOONS[1]) && hand.buttons_are_closed());
    assert!(hand.says("2 of 3 \u{b7} waiting"));

    // Help, Pause and Look back all return to balloon 1 (the second balloon).
    for (away, back) in [
        (Press::OpenHelp, Press::CloseHelp),
        (Press::Pause, Press::Resume),
        (Press::Earlier, Press::BackToNow),
    ] {
        hand.clicks(away, 1);
        hand.keys(" ");
        hand.next();
        hand.clicks(back, 1);
        assert!(hand.quotes(BALLOONS[1]), "{away:?}");
        assert!(hand.says("2 of 3 \u{b7} waiting"), "{away:?}");
    }

    // Double tap of Space in one frame passes one balloon (from balloon 1 to balloon 2).
    hand.keys("  ");
    hand.next();
    assert!(hand.quotes(BALLOONS[2]) && hand.buttons_are_closed());
    assert!(hand.says("3 of 3 \u{b7} waiting"));

    // Reading the last balloon opens the owner's actions and puts the whole line in Table Talk.
    hand.keys(" ");
    hand.next();
    assert!(!hand.on_show("balloon") && !hand.buttons_are_closed());
    assert!(hand.talk_has(LINE));
    hand.act(Action::Call);

    // 2. A reply on balloon 0 of a joined multi-balloon line reads the whole line at once.
    let mut hand = who_say(dorn_speaks);
    hand.listen();
    assert!(hand.quotes(BALLOONS[0]));
    hand.fill("reply", "Tomorrow then.");
    hand.next();
    hand.enter();
    hand.next();
    assert!(!hand.on_show("balloon") && hand.talk_has(LINE));

    // 3. On the sheet between hands a joined multi-balloon line stands whole, and returning to the
    // table keeps the balloon the owner had come to.
    const SHEET_JOINED: &str = "Oh, that was unkind. I had such plans for those chips. A new coat. \
                                A small boat, perhaps. Deal again.";
    let after_joined: Says = |question| {
        let tells = question.seat == Seat::B && question.asks == Asks::Speak;
        tells.then(|| line(To::Member(Seat::A), SHEET_JOINED))
    };
    let mut hand = who_say(after_joined);
    while !hand.table().hand_is_over() {
        hand.watch();
        if hand.table().choices().is_some() {
            hand.act(calls(hand.table().view()));
        }
    }
    hand.listen();
    assert!(hand.quotes("Oh, that was unkind. I had such plans for those chips. A new coat."));
    hand.read();
    assert!(hand.quotes("A small boat, perhaps. Deal again."));
    assert!(hand.says("2 of 2 \u{b7} waiting"));
    hand.presses(Press::ToTheSheet { after: 1 });
    assert!(hand.quotes(SHEET_JOINED) && !hand.says(" of 2"));
    hand.presses(Press::ToTheTable { after: 1 });
    assert!(hand.quotes("A small boat, perhaps. Deal again."));
    assert!(hand.says("2 of 2 \u{b7} waiting"));
    hand.read();
    assert!(!hand.on_show("balloon") && hand.talk_has(SHEET_JOINED));
}

/// Issue #167: the balloon's speaker tab and manner line stay inside the balloon and clear of
/// Next for Petronella, the rest of the live cast, and 24-letter wide/all-caps names.
#[test]
fn balloon_tab_and_manner_stay_clear_with_long_names() {
    use super::in_the_hall::{a_folder, at_once, tonight};
    use crate::portraits::{Portrait, Portraits};
    use running_evening::{Introduction, LONGEST_NAME};

    const SAMPLE: &[u8] = include_bytes!("../../../art/rounds/01-table/elements/b-chip-blue.png");
    let portraits_with_all = || Portraits {
        at_ease: Portrait::new(SAMPLE),
        thinking: Portrait::new(SAMPLE),
        dozed_off: Portrait::new(SAMPLE),
        others: [
            (Expression::AtEase, Portrait::new(SAMPLE)),
            (Expression::Sly, Portrait::new(SAMPLE)),
            (Expression::MortallyWounded, Portrait::new(SAMPLE)),
            (Expression::StruckByInspiration, Portrait::new(SAMPLE)),
            (Expression::SalesmansRegret, Portrait::new(SAMPLE)),
        ]
        .into(),
    };

    let check_balloon =
        |hand: &mut Played, speaker: &str, expected_manner: &str, full_tab: bool| {
            assert!(hand.on_show("balloon"), "{speaker}: {expected_manner}");
            let balloon = hand.area_of("balloon");
            let next = hand.area_of("next");
            let tab_text = hand
                .all_places_of(speaker)
                .into_iter()
                .find(|area| balloon.contains(area.center()))
                .unwrap_or_else(|| panic!("no tab name for {speaker:?} inside {balloon:?}"));
            assert!(
                tab_text.min.x >= balloon.min.x && tab_text.max.x <= balloon.max.x - 24.0,
                "tab name for {speaker:?} leaves balloon {balloon:?}: {tab_text:?}"
            );
            if full_tab {
                let sizes = hand.sizes_of(speaker);
                assert!(
                    sizes.contains(&32.0),
                    "{speaker:?} shrunk below 32 in tab: {sizes:?}"
                );
            }
            let manner = hand.place_of(expected_manner).unwrap_or_else(|| {
                panic!("missing manner {expected_manner:?} in {:?}", hand.words())
            });
            assert!(
                manner.max.x < next.min.x,
                "{expected_manner:?} ({manner:?}) runs into Next ({next:?})"
            );
            // White interior of the balloon ends ~366.5 px below balloon.min.y.
            assert!(
                manner.max.y <= balloon.min.y + 366.5,
                "{expected_manner:?} ({manner:?}) leaves white balloon bottom ({})",
                balloon.min.y + 366.5
            );
            assert_eq!(
                hand.unreadable(),
                Vec::<String>::new(),
                "speaker={speaker:?}, manner={expected_manner:?}"
            );
        };

    let run_case = |names: [&str; 3], says: Says, checks: [(&str, &str, bool); 3]| {
        let place = a_folder();
        let (mut evening, _) = tonight(place.path(), at_once, says);
        for (seat, name) in names.into_iter().enumerate() {
            evening.members[seat][0].introduction = Introduction::new(name, "Tall.").unwrap();
            evening.members[seat][0].portraits = Some(portraits_with_all());
        }
        let mut hand = Played::in_the_hall(evening);
        hand.writes("your name", "Robin");
        hand.chooses("sit down");
        let mut seen = [false; 3];
        while !seen.iter().all(|&it| it) {
            if let Some(unread) = hand.unread() {
                let speaker = hand.table().names()[&unread.by].clone();
                if let Some((idx, &(_, expected_manner, full_tab))) = checks
                    .iter()
                    .enumerate()
                    .find(|(_, (who, ..))| *who == speaker)
                {
                    check_balloon(&mut hand, &speaker, expected_manner, full_tab);
                    seen[idx] = true;
                }
                hand.read();
            } else if hand.table().choices().is_some() {
                hand.act(calls(hand.table().view()));
            } else {
                hand.until_due();
            }
        }
    };

    // Case 1: Live cast with Petronella (Seat B, left-tail), Hedvig (Seat C, right-tail),
    // Caldra (Seat D, right-tail) — covers Petronella's coral tab and the live manner overflows.
    let live_says: Says = |question| {
        if !matches!(question.asks, Asks::Decide(_)) || !question.view.board.is_empty() {
            return None;
        }
        match question.seat {
            Seat::B => Some(Line {
                to: To::Members(vec![Seat::A, Seat::C]),
                words: "Watch this angle.".to_owned(),
                expression: Expression::AtEase,
            }),
            Seat::C => Some(Line {
                to: To::Members(vec![Seat::B, Seat::D]),
                words: "Steady now.".to_owned(),
                expression: Expression::AtEase,
            }),
            Seat::D => Some(Line {
                to: To::Members(vec![Seat::B, Seat::C]),
                words: "A bold idea.".to_owned(),
                expression: Expression::StruckByInspiration,
            }),
            Seat::A => None,
        }
    };
    run_case(
        ["Petronella", "Hedvig", "Caldra"],
        live_says,
        [
            ("Petronella", "at ease, to you and Hedvig", true),
            ("Hedvig", "at ease, to Petronella and Caldra", true),
            (
                "Caldra",
                "struck by inspiration, to Petronella and Hedvig",
                true,
            ),
        ],
    );

    // Case 2: Live cast with Petronella, Lucian, and Casimir — covers salesman's regret,
    // mortally wounded, and struck by inspiration to you and Petronella.
    let live_two: Says = |question| {
        if !matches!(question.asks, Asks::Decide(_)) || !question.view.board.is_empty() {
            return None;
        }
        match question.seat {
            Seat::B => Some(Line {
                to: To::Member(Seat::C),
                words: "My deepest apologies.".to_owned(),
                expression: Expression::SalesmansRegret,
            }),
            Seat::C => Some(Line {
                to: To::Member(Seat::B),
                words: "You cut me to the quick.".to_owned(),
                expression: Expression::MortallyWounded,
            }),
            Seat::D => Some(Line {
                to: To::Members(vec![Seat::A, Seat::B]),
                words: "I just thought of something.".to_owned(),
                expression: Expression::StruckByInspiration,
            }),
            Seat::A => None,
        }
    };
    run_case(
        ["Petronella", "Lucian", "Casimir"],
        live_two,
        [
            ("Petronella", "a salesman\u{2019}s regret, to Lucian", true),
            ("Lucian", "mortally wounded, to Petronella", true),
            (
                "Casimir",
                "struck by inspiration, to you and Petronella",
                true,
            ),
        ],
    );

    // Case 3: 24-letter mixed-case, all-caps, and widest-glyph (24 W) names in tab and manner.
    for name in WIDE_NAMES {
        assert_eq!(name.chars().count(), LONGEST_NAME);
    }
    let wide_says: Says = |question| {
        if !matches!(question.asks, Asks::Decide(_)) || !question.view.board.is_empty() {
            return None;
        }
        match question.seat {
            Seat::B => Some(Line {
                to: To::Members(vec![Seat::C, Seat::D]),
                words: "Wide greeting.".to_owned(),
                expression: Expression::StruckByInspiration,
            }),
            Seat::C => Some(Line {
                to: To::Members(vec![Seat::B, Seat::D]),
                words: "All-caps greeting.".to_owned(),
                expression: Expression::SalesmansRegret,
            }),
            Seat::D => Some(Line {
                to: To::Members(vec![Seat::B, Seat::C]),
                words: "Mixed-case greeting.".to_owned(),
                expression: Expression::MortallyWounded,
            }),
            Seat::A => None,
        }
    };
    run_case(
        WIDE_NAMES,
        wide_says,
        [
            (
                WIDE_NAMES[0],
                "struck by inspiration, to BARTHOLOMEW FEATHERSTONE and Wolframmwintersteinbrook",
                false,
            ),
            (
                WIDE_NAMES[1],
                "a salesman\u{2019}s regret, to WWWWWWWWWWWWWWWWWWWWWWWW and Wolframmwintersteinbrook",
                false,
            ),
            (
                WIDE_NAMES[2],
                "mortally wounded, to WWWWWWWWWWWWWWWWWWWWWWWW and BARTHOLOMEW FEATHERSTONE",
                false,
            ),
        ],
    );
}

/// Issue #167: Table Talk at the table keeps Petronella, Casimir, and 24-letter speaker names
/// clear of their spoken words and inside the Table Talk column without clipping or overlap.
#[test]
fn table_talk_at_the_table_keeps_long_names_clear_of_words() {
    use running_evening::LONGEST_NAME;

    let check_table_talk = |names: [&str; 3]| {
        let speaks: Says = |question| {
            if !matches!(question.asks, Asks::Decide(_)) || !question.view.board.is_empty() {
                return None;
            }
            let seat_b = &question.view.members[&Seat::B].name;
            let (to, words) = match question.seat {
                Seat::B => (To::Member(Seat::A), "All of it! Obviously!".to_owned()),
                Seat::C => (To::Member(Seat::A), format!("{seat_b}, nice call!")),
                Seat::D => (
                    To::Members(vec![Seat::B, Seat::C]),
                    "A steady hand.".to_owned(),
                ),
                Seat::A => return None,
            };
            Some(line(to, &words))
        };
        let mut hand = first_dealt_with(
            names,
            staged_hand::cards(),
            Answers::of(slowly, |_| None).who_say(speaks),
        );
        // Play through preflop reading all three lines into Table Talk.
        while hand.table().view().board.is_empty() {
            if hand.unread().is_some() {
                hand.read();
            } else if hand.table().choices().is_some() {
                hand.act(calls(hand.table().view()));
            } else {
                hand.until_due();
            }
        }
        let column = hand.area_of("table talk");
        let entries = hand.texts_in("table talk");
        assert!(!entries.is_empty(), "Table Talk has read lines");
        for (i, (area, text)) in entries.iter().enumerate() {
            assert!(
                area.min.x >= column.min.x - 1.0 && area.max.x <= column.max.x + 1.0,
                "{text:?} ({area:?}) leaves Table Talk column ({column:?})"
            );
            for (other_area, other_text) in &entries[i + 1..] {
                assert!(
                    area.intersect(*other_area).inflate(-0.5).is_empty(),
                    "{text:?} ({area:?}) overlaps {other_text:?} ({other_area:?})"
                );
            }
        }
        for name in names {
            assert!(
                entries.iter().any(|(_, text)| text.contains(name)),
                "missing {name:?} in {entries:#?}"
            );
        }
        assert_eq!(hand.unreadable(), Vec::<String>::new());
    };

    check_table_talk(["Petronella", "Casimir", "Caldra"]);
    for name in WIDE_NAMES {
        assert_eq!(name.chars().count(), LONGEST_NAME);
    }
    check_table_talk(WIDE_NAMES);
}

/// Issue #167: Table Talk on the sheet keeps header rows (`said_on_the_sheet`, `on_show`) and
/// `thinking` inside their columns for Petronella and 24-letter wide/all-caps names.
#[test]
fn sheet_table_talk_stays_in_its_column_with_long_names() {
    use running_evening::LONGEST_NAME;

    let after_hand_line: Says = |question| {
        if question.asks == Asks::Speak
            && question.view.settlement.is_some()
            && question.seat == Seat::B
        {
            Some(line(
                To::Members(vec![Seat::C, Seat::D]),
                "That pot took a turn.",
            ))
        } else {
            None
        }
    };

    for (names, full_size) in [
        (["Petronella", "Hedvig", "Caldra"], true),
        (WIDE_NAMES, false),
    ] {
        if !full_size {
            for name in names {
                assert_eq!(name.chars().count(), LONGEST_NAME);
            }
        }
        let mut hand = first_dealt_with(
            names,
            staged_hand::cards(),
            Answers::of(slowly, |_| None).who_say(after_hand_line),
        );
        hand.plays_up_to_the_sheet(calls);

        // 1. `thinking` on the sheet stays inside the WORDS column (1853..2943).
        let thinking = format!("{} is thinking of something to say\u{2026}", names[0]);
        while !hand.says(&thinking) {
            hand.until_due();
        }
        if full_size {
            assert_eq!(hand.size_of(&thinking), 32.0);
        }
        let thinking_area = hand.place_of(&thinking).expect("sheet thinking line");
        assert!(
            thinking_area.max.x <= 1853.0 + 1090.0,
            "{thinking:?} ({thinking_area:?}) leaves sheet Table Talk column"
        );
        assert_eq!(hand.unreadable(), Vec::<String>::new());

        // 2. `on_show` on the sheet keeps speaker name and manner inside the white box and clear
        // of Next.
        hand.listen();
        let box_area = hand.area_of("line on show");
        let next_area = hand.area_of("next");
        let manner_text = format!("sly, to {} and {}", names[1], names[2]);
        let speaker_area = hand
            .all_places_of(names[0])
            .into_iter()
            .find(|area| box_area.contains(area.center()))
            .unwrap_or_else(|| panic!("no speaker name inside {box_area:?}"));
        let manner_area = hand
            .place_of(&manner_text)
            .unwrap_or_else(|| panic!("no manner {manner_text:?} in {:#?}", hand.words()));
        if full_size {
            assert!(hand.sizes_of(names[0]).contains(&34.0));
            assert_eq!(hand.size_of(&manner_text), 28.0);
        }
        assert!(
            speaker_area.max.x < manner_area.min.x,
            "speaker ({speaker_area:?}) overlaps manner ({manner_area:?})"
        );
        assert!(
            manner_area.max.x < next_area.min.x,
            "manner ({manner_area:?}) runs into Next ({next_area:?})"
        );
        assert!(
            manner_area.max.x <= box_area.max.x,
            "manner ({manner_area:?}) leaves white box ({box_area:?})"
        );
        assert_eq!(hand.unreadable(), Vec::<String>::new());

        // 3. `said_on_the_sheet` keeps speaker name and manner inside the scrolling Table Talk
        // column, and handles an owner's own line with empty manner too.
        hand.read();
        hand.fill("reply", "Good hand.");
        hand.enter();
        hand.next();
        let column = hand.area_of("table talk");
        let entries = hand.texts_in("table talk");
        let speaker = entries
            .iter()
            .find(|(_, text)| text == names[0])
            .map(|(area, _)| *area)
            .expect("read speaker on sheet");
        let manner = entries
            .iter()
            .find(|(_, text)| text == &manner_text)
            .map(|(area, _)| *area)
            .expect("read manner on sheet");
        assert!(
            speaker.max.x < manner.min.x,
            "sheet speaker ({speaker:?}) overlaps manner ({manner:?})"
        );
        assert!(
            manner.max.x <= column.max.x + 1.0,
            "sheet manner ({manner:?}) leaves Table Talk column ({column:?})"
        );
        assert!(entries.iter().any(|(_, text)| text == "Good hand."));
        assert_eq!(hand.unreadable(), Vec::<String>::new());
    }
}
