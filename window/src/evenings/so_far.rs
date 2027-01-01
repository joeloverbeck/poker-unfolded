//! "So far", the one board with everything that was done and said this evening, at the table and on
//! the sheet between hands.
//!
//! Issue #181 says what it holds, when it opens and closes, and where it scrolls to.

use running_evening::{Asks, Expression, LONGEST_LINE, LONGEST_NAME, Line, To};

use super::how_a_hand_ends::{folds_on_the_turn, two_winners};
use super::in_the_hall::{a_folder, at_once, seated_with};
use super::talking::{quoted, who_say};
use super::to_the_winner::until_it_goes;
use super::*;

fn line(to: To, words: &str) -> Line {
    Line {
        to,
        words: words.to_owned(),
        expression: Expression::Sly,
    }
}

/// Calla speaks to Bram as she calls, and Bram has an answer.
pub fn calla_and_bram(question: &Question) -> Option<Line> {
    match (question.seat, question.asks, question.view.moment.position) {
        (Seat::C, Asks::Decide(_), 2) => Some(line(To::Member(Seat::B), "Is it a six?")),
        (Seat::B, Asks::Speak, 3) => Some(line(To::Member(Seat::A), "Is she always like this?")),
        _ => None,
    }
}

impl Played {
    pub fn waits_to_be_read(&self) -> bool {
        self.table().unread().is_some()
    }

    /// Plays on in the same way, and reads whatever is said, up to this moment of the first hand.
    pub fn reads_up_to(&mut self, position: usize) {
        while self.position() < position || self.waits_to_be_read() {
            match self.waits_to_be_read() {
                true => self.read(),
                false => self.goes_on(calls),
            }
        }
    }

    fn opens_so_far(&mut self) {
        self.clicks(Press::OpenSoFar, 1);
        assert!(self.on_show("so far"));
    }

    /// Every line of "So far", which is open for that alone at the table. No click opens it here, so
    /// the keyboard and what is typed stay where they are.
    pub fn so_far(&mut self) -> Vec<String> {
        let closed = !self.on_show("so far");
        if closed {
            self.does(Press::OpenSoFar);
        }
        let lines = self.lines_in("so far");
        if closed {
            self.does(Press::CloseSoFar);
        }
        lines
    }
}

/// "Every public event and every line that the owner has read is in it, back to the beginning of the
/// evening. Words stand in quotation marks below the action they came with. Words without an action
/// stand by themselves, where they were said." "New shared cards and the end of a hand have a line of
/// their own." "Whom a line was said to, and with which face, can be read as today."
#[test]
fn everything_done_and_said_is_on_one_board() {
    let mut hand = who_say(calla_and_bram);
    assert!(!hand.on_show("so far"));
    while !hand.waits_to_be_read() {
        hand.until_due();
    }
    hand.opens_so_far();
    let blinds = [
        "You post the small blind, 1.",
        "Bram posts the big blind, 2. Then two cards each, face down, one at a time clockwise from \
         you.",
    ];
    // What waits to be read isn't in it yet.
    let mut expected = [&blinds[..], &["Calla calls 2."]].concat();
    assert_eq!(hand.lines_in("so far"), expected);
    hand.clicks(Press::CloseSoFar, 1);
    assert!(!hand.on_show("so far"));

    hand.reads_up_to(4);
    hand.fill("reply", "Always, Bram.");
    hand.enter();
    hand.next();
    hand.reads_up_to(8);
    hand.opens_so_far();
    expected.pop();
    expected.extend([
        "Calla calls 2.  sly, to Bram",
        "\u{201c}Is it a six?\u{201d}",
        "Bram  sly, to you",
        "\u{201c}Is she always like this?\u{201d}",
        "Dorn calls 2.",
        "You  to Bram",
        "\u{201c}Always, Bram.\u{201d}",
        "You call 1.",
        "Bram checks.",
        "One card is burned unseen. The flop: ace of hearts, jack of spades and six of clubs.",
        "You check.",
    ]);
    assert_eq!(hand.lines_in("so far"), expected);
    hand.clicks(Press::CloseSoFar, 1);

    hand.play_to_the_end(calls);
    hand.presses(Press::ToTheSheet { after: 1 });
    let lines = hand.lines_in("so far");
    assert_eq!(lines[..expected.len()], expected);
    let end = lines.iter().rposition(|it| it == "Hand 1 ended");
    assert!(lines[end.expect("the end of the hand") - 1].starts_with("The pot, 8, goes to"));
}

/// "The boxes keep today's look": whoever did or said something stands out in gold, the owner too,
/// whom the window calls "You" whatever name they sat down with.
#[test]
fn who_did_something_stands_out() {
    use crate::art::GOLD;

    let names = ["Robin", "Bram", "Calla", "Dorn"].map(str::to_owned);
    let table = StagedTable::for_a_new_evening(names, Seat::A, Seat::D);
    let members = Answers::of(slowly, |_| None).who_say(calla_and_bram);
    let mut hand = at_the_table(table, staged_hand::cards(), members);
    hand.reads_up_to(4);
    hand.opens_so_far();
    for (line, who) in [
        ("You post the small blind, 1.", "You"),
        ("Calla calls 2.  sly, to Bram", "Calla"),
        ("Bram  sly, to you", "Bram"),
    ] {
        let spans = hand.span_colours_of(line);
        assert_eq!(spans[0], (who.to_owned(), GOLD), "{line:?}");
        assert!(spans[1..].iter().all(|(_, ink)| *ink != GOLD), "{line:?}");
    }
}

/// "While it is open at the table, nothing new comes on show, as under Help."
#[test]
fn nothing_comes_while_so_far_is_open() {
    nothing_comes_between(Press::OpenSoFar, Press::CloseSoFar);
}

/// Nor does an answer that has arrived move the mark of whoever decides, or the line above the
/// buttons, before the owner can see that answer.
#[test]
fn an_answer_changes_nothing_while_so_far_is_open() {
    let mut hand = who_say(calla_and_bram);
    while !hand.waits_to_be_read() {
        hand.until_due();
    }
    hand.read();
    assert!(hand.says("Bram is thinking of an answer\u{2026}"));
    hand.opens_so_far();
    let words = hand.words();
    for _ in 0..20 {
        hand.later(SECOND);
        assert_eq!(hand.words(), words);
    }
    hand.clicks(Press::CloseSoFar, 1);
    assert!(hand.waits_to_be_read(), "Bram's answer");
}

/// Whatever play was about to do by itself waits for the owner to close it, and the window says so.
#[test]
fn the_window_says_that_play_waits_for_so_far_to_close() {
    let goes_on = "Play goes on once you close \u{201c}So far\u{201d}.";
    let place = a_folder();
    let mut table = seated_with(place.path(), at_once, ["Lucian", "Hedvig", "Casimir"]);
    while table.table().looks_for_words().is_none() {
        table.until_due();
    }
    table.opens_so_far();
    for _ in 0..20 {
        table.later(SECOND);
        assert!(table.says("Before the first hand") && table.says(goes_on));
    }
    table.can_all_be_read();
    table.clicks(Press::CloseSoFar, 1);
    assert!(!table.says(goes_on));
    while table.table().view().moment.position == 0 {
        table.until_due();
    }

    // Before the pot goes to whoever won it.
    let mut hand = known(slowly);
    hand.watch();
    hand.act(Action::Fold);
    hand.watch_for(|event| matches!(event, Event::Showdown { .. }));
    assert!(!hand.says(goes_on) && !hand.says("Continue"));
    hand.opens_so_far();
    hand.later(60 * SECOND);
    assert!(hand.says(goes_on) && !hand.says("Continue"));
    // Only the cards of the member it covers lie under it, and they lie there whole.
    let panel = hand.area_of("so far panel");
    for card in ["Dorn 1", "Dorn 2"].map(|it| hand.card(it)) {
        assert_eq!(panel.intersect(card), card, "sticks out of {panel:?}");
    }
    let covered = format!("runs into a box at {:?}", hand.area_of("so far panel"));
    let unreadable = hand.unreadable();
    assert!(
        unreadable.iter().all(|it| it.ends_with(&covered)),
        "{unreadable:#?}"
    );
    hand.clicks(Press::CloseSoFar, 1);
    hand.watch_for(|event| matches!(event, Event::PotAwarded(_)));
    assert!(hand.says("Continue"));

    // Between two pots.
    let mut hand = two_winners();
    until_it_goes(&mut hand, 1, folds_on_the_turn);
    hand.next();
    hand.opens_so_far();
    hand.later(60 * SECOND);
    assert!(hand.says(goes_on) && !hand.says("Continue"));
    assert_eq!(hand.won().len(), 1);
    hand.clicks(Press::CloseSoFar, 1);
    until_it_goes(&mut hand, 2, folds_on_the_turn);
    assert!(!hand.says(goes_on));
}

/// "Speaking or acting closes it, and play goes on." So does reading on, which brings new words on
/// show. What sets nothing in motion leaves it open.
#[test]
fn speaking_or_acting_closes_so_far() {
    // The owner acts.
    let mut hand = known(slowly);
    hand.watch();
    hand.opens_so_far();
    hand.fill("amount", "10");
    hand.next();
    assert!(hand.table().amount == "10" && hand.on_show("so far"));
    hand.fill("amount", "3");
    hand.next();
    hand.click("raise");
    hand.next();
    assert!(hand.says("Not placed"));
    assert!(hand.on_show("so far"), "nothing was done");
    let there = hand.position();
    hand.click("call");
    hand.next();
    assert_eq!(hand.position(), there + 1);
    assert!(!hand.on_show("so far"));
    hand.until_due();
    assert!(hand.position() > there + 1, "play goes on");

    // They speak, while it is somebody else's turn.
    let mut hand = who_say(calla_and_bram);
    while hand.position() < 2 {
        hand.until_due();
    }
    hand.does(Press::OpenSoFar);
    assert!(hand.says("Play goes on once you close \u{201c}So far\u{201d}."));
    hand.fill("reply", "write to me at a@b.example");
    hand.enter();
    hand.on_to(Duration::ZERO);
    assert!(hand.says("Not said") && hand.on_show("so far"));
    assert_eq!(hand.has_the_keyboard(), Some("reply"));
    hand.fill("reply", "Good evening.");
    hand.enter();
    hand.on_to(Duration::ZERO);
    assert!(!hand.on_show("so far") && hand.talk_has("Good evening."));
    assert_eq!(hand.position(), 2);
    while !hand.waits_to_be_read() {
        hand.until_due();
    }

    // They read the line that waits, by the button or with Space.
    for with_space in [false, true] {
        let mut hand = who_say(calla_and_bram);
        while !hand.waits_to_be_read() {
            hand.until_due();
        }
        hand.opens_so_far();
        assert!(hand.says("Play goes on once you have read it."));
        match with_space {
            true => hand.keys(" "),
            false => hand.click("next"),
        }
        hand.next();
        assert!(!hand.waits_to_be_read() && !hand.on_show("so far"));
    }

    // They go on to the sheet, where the list stands anyway, and find it closed at the table.
    let mut hand = known(slowly);
    hand.play_to_the_end(calls);
    hand.opens_so_far();
    hand.presses(Press::ToTheSheet { after: 1 });
    hand.presses(Press::ToTheTable { after: 1 });
    assert!(!hand.on_show("so far"));
}

/// "It opens at the latest entry, keeps its place once the owner has scrolled, and shows a scrollbar
/// when there is more."
#[test]
fn so_far_opens_at_the_latest_entry_and_keeps_its_place() {
    let mut hand = who_say(calla_and_bram);
    hand.opens_so_far();
    assert_eq!(
        hand.lines_in("so far"),
        ["Nothing has been done or said yet."]
    );
    assert!(!hand.on_show("so far scrollbar"));
    hand.clicks(Press::CloseSoFar, 1);

    hand.reads_up_to(4);
    hand.play_to_the_end(calls);
    hand.opens_so_far();
    assert!(hand.on_show("so far scrollbar"));
    let shows = hand.area_of("so far");
    let last = |hand: &mut Played| hand.texts_in("so far").pop().expect("an entry").0;
    assert!(shows.contains(last(&mut hand).center()), "the latest entry");
    let end = hand.scrolled("so far");
    hand.turn_the_wheel("so far", -3.0);
    let read = hand.scrolled("so far");
    assert!(read < end && !shows.contains(last(&mut hand).center()));
    // Help lies over it for a while, and the table is drawn again.
    hand.clicks(Press::OpenHelp, 1);
    hand.clicks(Press::CloseHelp, 1);
    assert_eq!(hand.scrolled("so far"), read);
    // Whoever opens it again finds the latest entry.
    hand.clicks(Press::CloseSoFar, 1);
    hand.opens_so_far();
    assert_eq!(hand.scrolled("so far"), end);
}

/// "Looking back shows the moment that is looked at, as today, and nothing that came later." The
/// words that came with an action belong to it, and an answer to them was said before the next.
#[test]
fn looking_back_ends_so_far_with_the_moment_on_show() {
    let mut hand = who_say(calla_and_bram);
    hand.reads_up_to(4);
    let now = hand.so_far();
    assert_eq!(now.last().map(|it| &**it), Some("Dorn calls 2."));
    hand.clicks(Press::Earlier, 1);
    assert!(hand.says("Looking back") && hand.says("moment 3 of 4"));
    assert!(hand.says("Calla calls 2. Dorn decides."));
    hand.opens_so_far();
    assert_eq!(hand.lines_in("so far"), now[..now.len() - 1]);
    hand.can_all_be_read();
    hand.clicks(Press::Earlier, 1);
    assert_eq!(hand.lines_in("so far"), now[..2], "the two blinds");
    hand.clicks(Press::Later, 1);
    assert_eq!(hand.lines_in("so far"), now[..now.len() - 1]);
    hand.clicks(Press::BackToNow, 1);
    assert_eq!(hand.lines_in("so far"), now);
}

/// The longest line, in one word, which fits on no line of the column.
fn in_one_word(to: To) -> Line {
    line(to, &"W".repeat(LONGEST_LINE))
}

/// Everybody says as much as they can, whatever they are asked, to the two others with the longest
/// names.
fn at_length(question: &Question) -> Option<Line> {
    let others = question.view.members.keys().copied();
    let others = others.filter(|seat| *seat != question.seat && *seat != Seat::A);
    let to = To::Members(others.collect());
    match question.number % 2 {
        0 => Some(in_one_word(to)),
        _ => {
            let words = "Seven wide women waited while Willem won. ".repeat(5);
            let words: String = words.chars().take(LONGEST_LINE).collect();
            Some(line(to, words.trim_end()))
        }
    }
}

impl Played {
    /// Everything in the open list lies whole between its two edges, one below the other.
    pub fn so_far_can_be_read(&mut self) {
        let column = self.area_of("so far");
        let texts = self.texts_in("so far");
        for (index, (area, words)) in texts.iter().enumerate() {
            let inside = area.min.x >= column.min.x - 1.0 && area.max.x <= column.max.x + 1.0;
            assert!(inside, "{words:?} ({area:?}) leaves {column:?}");
            for (other, below) in &texts[index + 1..] {
                let apart = area.intersect(*other).inflate(-0.5).is_empty();
                assert!(apart, "{words:?} ({area:?}) meets {below:?} ({other:?})");
            }
        }
    }
}

/// "The longest line and the longest names fit, before the first hand and after the evening too."
#[test]
fn the_longest_lines_and_names_fit_in_so_far() {
    assert!(
        WIDE_NAMES
            .iter()
            .all(|name| name.chars().count() == LONGEST_NAME)
    );
    let mut hand = first_dealt_with(
        WIDE_NAMES,
        staged_hand::cards(),
        Answers::of(all_in, |_| None).who_say(at_length),
    );
    let mut seen = 0;
    while !hand.table().hand_is_over() {
        match hand.waits_to_be_read() {
            true => {
                // What waits stays beside the open board, also what the member under it says.
                hand.opens_so_far();
                if hand.table().view().settlement.is_none() {
                    hand.can_all_be_read();
                    seen += 1;
                }
                hand.read();
            }
            false => hand.goes_on(most),
        }
    }
    assert!(seen >= 3, "each of the three has said something");
    hand.opens_so_far();
    hand.so_far_can_be_read();
    let lines = hand.so_far();
    let whole = quoted(&"W".repeat(LONGEST_LINE));
    assert!(lines.contains(&whole), "{lines:#?}");
    let manner = format!("sly, to {} and {}", WIDE_NAMES[0], WIDE_NAMES[2]);
    assert!(lines.iter().any(|it| it.ends_with(&manner)), "{lines:#?}");

    hand.presses(Press::ToTheSheet { after: 1 });
    while !hand.waits_to_be_read() {
        hand.until_due();
    }
    hand.so_far_can_be_read();
    hand.can_all_be_read();
    hand.presses(Press::AskToEnd);
    hand.presses(Press::EndIt);
    assert!(hand.says("THE EVENING IS OVER"));
    hand.so_far_can_be_read();
    hand.can_all_be_read();
    assert!(hand.on_show("so far scrollbar"));
}
