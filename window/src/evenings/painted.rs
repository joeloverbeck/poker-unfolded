//! The painted boards and the club's lettering at the table.
//!
//! Issue #187 says what is painted there, what each colour means and which words are in Sansita.

use running_evening::{Asks, Expression, Line, To};

use super::in_the_hall::{a_folder, nobody_at_first, tonight};
use super::talking::who_say;
use super::*;
use crate::art::{GOLD, NAVY, WHITE};
use crate::pieces::Piece;

/// Dorn says something to the owner as he acts before them.
fn dorn_asks(question: &Question) -> Option<Line> {
    let asks = question.seat == Seat::D && question.asks != Asks::Speak;
    asks.then(|| Line {
        to: To::Member(Seat::A),
        words: "Your turn, friend.".to_owned(),
        expression: Expression::Sly,
    })
}

/// Coral "only on what goes on with play".
const GOES_ON: [&str; 9] = [
    "call", "check", "next", "continue", "back", "to now", "resume", "end it", "again",
];

/// Gold "on what is the owner's".
const THE_OWNERS: [&str; 5] = ["help", "wake", "amount board", "leave", "back to now"];

impl Played {
    /// No box is in the old look, and coral and gold stand on nothing else than what they mean.
    pub fn is_painted(&mut self, when: &str) {
        assert_eq!(self.unpainted(), [], "{when}");
        let boards = self.pieces();
        assert!(!boards.is_empty(), "{when}");
        for board in boards {
            let name = board.name.unwrap_or("no name");
            match board.piece {
                Piece::CoralButton | Piece::WideCoral => {
                    assert!(GOES_ON.contains(&name), "{when}: {board:?}");
                }
                Piece::GoldTag => {
                    let says = ["Your decision", "Leaving after this hand"];
                    let is_theirs = board.words.iter().all(|it| says.contains(&&**it));
                    assert!(
                        (is_theirs && !board.words.is_empty()) || THE_OWNERS.contains(&name),
                        "{when}: {board:?}"
                    );
                }
                _ => {}
            }
        }
    }

    fn is_painted_and_read(&mut self, when: &str) {
        self.is_painted(when);
        self.can_all_be_read();
    }
}

/// "At the table, every plate, label, button, field, balloon and panel is one of the club's painted
/// boards [...]. That holds for each moment at the table, and not only for the owner's turn."
#[test]
fn every_box_at_the_table_is_a_painted_board() {
    let place = a_folder();
    let mut table = Played::in_the_hall(tonight(place.path(), nobody_at_first, |_| None).0);
    table.writes("your name", "Robin");
    table.chooses("sit down");
    table.is_painted_and_read("while nobody can come");

    let mut hand = known(slowly);
    hand.is_painted_and_read("while somebody else decides");
    hand.watch();
    hand.is_painted_and_read("at the decision");
    hand.writes("reply", &"Not this time. ".repeat(12));
    hand.is_painted("with many words in the field");
    hand.writes("reply", "");
    hand.presses(Press::OpenSoFar);
    hand.is_painted_and_read("with So far");
    hand.presses(Press::CloseSoFar);
    hand.presses(Press::Earlier);
    hand.is_painted_and_read("looking back");
    hand.presses(Press::BackToNow);
    hand.presses(Press::Pause);
    hand.is_painted_and_read("paused");
    hand.presses(Press::Resume);
    hand.asks_to_close();
    hand.later(crate::JUST_NOW);
    hand.is_painted_and_read("before the owner leaves");
    hand.presses(Press::Stay);
    hand.act(Action::Call);
    hand.is_painted_and_read("once the owner has called");
    hand.play_to_the_end(calls);
    hand.is_painted_and_read("who won");

    let mut hand = who_say(dorn_asks);
    while !hand.on_show("balloon") {
        hand.until_due();
    }
    hand.is_painted_and_read("while a line waits");
    hand.presses(Press::OpenSoFar);
    hand.is_painted_and_read("beside a line that waits");
}

/// "While words are in the field, it is light paper that joins the buttons. Otherwise it is dark."
#[test]
fn the_field_is_paper_while_it_has_words() {
    const BUTTONS: f32 = 1506.0;
    let field = |hand: &mut Played| {
        let place = hand.area_of("field");
        let boards = hand.pieces().into_iter();
        let mut boards = boards.filter(|it| it.area.min == place.min && it.name.is_none());
        let board = boards.next().expect("the board of the field");
        (board.piece, board.area.max.y, hand.ink_in("reply"))
    };
    let mut hand = known(slowly);
    hand.watch();
    for nothing in ["", "   "] {
        hand.writes("reply", nothing);
        assert_eq!(field(&mut hand), (Piece::Plate, 1498.0, WHITE));
    }
    for words in ["Not this time.", &"Not this time. ".repeat(12)] {
        hand.writes("reply", words);
        assert_eq!(field(&mut hand), (Piece::Paper, BUTTONS, NAVY), "{words}");
    }
    hand.writes("reply", "");
    assert_eq!(field(&mut hand), (Piece::Plate, 1498.0, WHITE));
}

/// "Every label and every closed button says in words what its colour says."
#[test]
fn a_label_and_a_closed_button_have_their_colour_and_their_word() {
    let mut hand = known(slowly);
    while !hand.says("Deciding") {
        hand.until_due();
    }
    assert_eq!(hand.piece_under("Deciding"), Piece::GreenTag);
    let closed = ["Say", "Fold", "Call", "Raise"];
    for button in closed {
        assert_eq!(hand.piece_under(button), Piece::ClosedButton, "{button}");
    }
    assert_eq!((hand.times("no action"), hand.times("not now")), (1, 3));

    hand.watch();
    assert_eq!(hand.piece_under("Your decision"), Piece::GoldTag);
    let open = [
        ("Fold", Piece::CreamButton),
        ("Call 1", Piece::CoralButton),
        ("Raise", Piece::CreamButton),
    ];
    for (button, piece) in open {
        assert_eq!(hand.piece_under(button), piece, "{button}");
    }
    hand.writes("reply", "Not this time.");
    assert_eq!(hand.piece_under("Say"), Piece::PlumButton);
    hand.act(Action::Fold);
    assert_eq!(hand.piece_under("FOLDED"), Piece::BlueTag);
    assert!(hand.piece_under("Fold") == Piece::ClosedButton && hand.says("placed"));

    let mut hand = known(all_in);
    while !hand.says("ALL-IN") {
        hand.until_due();
    }
    assert_eq!(hand.piece_under("ALL-IN"), Piece::PlumTag);
}

/// "Every closed button says in words what its colour says." Once the hand has ended, nobody leaves
/// after it any more.
#[test]
fn leaving_after_the_hand_is_closed_once_it_has_ended() {
    let mut hand = known(slowly);
    while hand.table().live_view().settlement.is_none() {
        hand.goes_on(calls);
    }
    assert!(!hand.table().hand_is_over());
    assert_eq!(
        hand.piece_under("Leave \u{b7} not now"),
        Piece::ClosedButton
    );
    assert!(!hand.on_show("leave"));
}

/// "Coral is only on what goes on with play." A press that placed nothing doesn't.
#[test]
fn why_nothing_was_placed_is_not_in_coral() {
    let mut hand = known(slowly);
    hand.watch();
    hand.fill("amount", "3");
    hand.next();
    hand.click("raise");
    hand.next();
    let words = hand.words();
    let why = words.iter().find(|it| it.starts_with("Not placed"));
    let inks = hand.span_colours_of(why.expect("why"));
    assert!(
        !inks.is_empty() && inks.iter().all(|(_, ink)| [WHITE, GOLD].contains(ink)),
        "{inks:?}"
    );
}

/// "The name of the hand, the winner, the club's name and headings are in Sansita ExtraBold, and all
/// that is read, the buttons and the name plates in Nunito. A heading with a letter that Sansita
/// lacks is in Nunito as a whole."
#[test]
fn names_and_headings_are_in_the_clubs_lettering() {
    // Sansita has no Cyrillic letters, and Nunito has them.
    for (calla, lettering) in [("Zoë Ångström", "Sansita"), ("Ольга", "Nunito")] {
        let deal = cards(["5♣ 4♦", "A♥ 3♥", "K♣ 9♣", "T♣ 8♦"], "K♠ K♦ 6♠ 2♥ 2♣");
        let members = Answers::of(slowly, |_| None);
        let mut hand = first_dealt_with(["Bram", calla, "Dorn"], deal, members);
        assert_eq!(hand.typeface_of("The Side Pot"), "Sansita");
        hand.watch();
        for read in [calla, "You", "Fold", "Call 1", "Pause", "keep 199"] {
            assert_eq!(hand.typeface_of(read), "Nunito", "{read}");
        }
        hand.presses(Press::OpenSoFar);
        assert_eq!(hand.typeface_of("So far"), "Sansita");
        hand.presses(Press::CloseSoFar);
        hand.presses(Press::Earlier);
        assert_eq!(hand.typeface_of("Looking back"), "Sansita");
        hand.presses(Press::BackToNow);
        hand.presses(Press::Pause);
        assert_eq!(hand.typeface_of("Paused"), "Sansita");
        hand.presses(Press::Resume);
        hand.play_to_the_end(calls);
        let wins = format!("{calla} wins 8 with a full house");
        let theirs = format!("{calla}\u{2019}s full house");
        for heading in [wins, theirs] {
            assert_eq!(hand.typeface_of(&heading), lettering, "{heading}");
        }
        hand.can_all_be_read();
    }
}

/// "Painted pieces have no seams and no stretched corners at any size at which they are used, in a
/// small window too." A corner is drawn as large as everything else is, whatever its box is, and never
/// more than half of the box.
#[test]
fn corners_stay_in_proportion_in_a_small_window() {
    let mut hand = known(slowly);
    hand.watch();
    hand.writes("reply", "Not this time.");
    hand.presses(Press::OpenSoFar);
    let whole = hand.pieces();
    assert!(whole.len() > 15, "{whole:#?}");
    for board in &whole {
        let most = 0.5 * board.area.size();
        let fits = board.corner.x <= most.x && board.corner.y <= most.y;
        assert!(fits && board.corner.x > 0.0, "{board:?}");
    }
    for (width, height) in [(3072.0, 1728.0), (1280.0, 720.0), (960.0, 700.0)] {
        hand.resize(width, height, 1.0);
        let pieces = hand.pieces();
        assert_eq!(pieces.len(), whole.len());
        for (small, board) in pieces.iter().zip(&whole) {
            assert_eq!(small.piece, board.piece);
            // One that is drawn as high as its box shows the whole height of what is painted.
            let painted = match small.piece {
                Piece::Plate | Piece::YourPlate => 125,
                Piece::BlueTag | Piece::PlumTag => 94,
                Piece::GoldTag | Piece::GreenTag => 95,
                _ => small.picture.y,
            };
            assert_eq!(small.picture.y, painted, "{width} by {height}: {small:?}");
            // A small window has whole pixels only.
            let apart = (small.corner - board.corner).abs();
            assert!(apart.max_element() < 3.0, "{small:?} {board:?}");
        }
    }
}

/// "The paused board with "Resume" on it".
#[test]
fn resume_stands_on_the_paused_board() {
    let mut hand = known(slowly);
    hand.watch();
    hand.presses(Press::Pause);
    let resume = hand.area_of("resume");
    let mut boards = hand.pieces().into_iter();
    let board = boards.rfind(|it| it.piece == Piece::Sheet);
    let board = board.expect("the paused board");
    assert!(board.words.contains(&"Paused".to_owned()), "{board:?}");
    assert!(board.area.contains(resume.min) && board.area.contains(resume.max));
    assert!((board.area.center().x - resume.center().x).abs() < 1.0);
    hand.click("resume");
    hand.next();
    assert!(!hand.says("Paused"));
}

/// "The longest names, lines and amounts still fit."
#[test]
fn the_longest_names_fit_on_every_board() {
    let deal = || cards(["K♣ K♦", "A♥ 3♥", "Q♣ Q♠", "T♣ 8♦"], "K♥ 2♦ 2♥ 9♠ 2♣");
    // A label over each plate, and whoever is all-in, has folded or decides.
    let mut hand = first_dealt_with(WIDE_NAMES, deal(), Answers::of(all_in, |_| None));
    while !hand.table().hand_is_over() {
        hand.is_painted_and_read("with the longest names");
        match hand.table().choices() {
            Some(_) => hand.act(Action::Fold),
            None => hand.until_due(),
        }
    }
    hand.is_painted_and_read("who won, with the longest names");
    // The scrollbar stands beside them.
    let bar = hand.area_of("settled scrollbar");
    let explained = hand.texts_in("settled");
    assert!(explained.iter().any(|(_, it)| it.contains(WIDE_NAMES[0])));
    for (place, words) in explained {
        assert!(
            place.max.x <= bar.min.x,
            "{words}: {place:?} beside {bar:?}"
        );
    }
}
