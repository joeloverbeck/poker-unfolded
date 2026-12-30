//! The painted boards and the club's lettering at the table, on the landing and between hands.
//!
//! Issues #187 and #188 say what is painted there, what each colour means and which words are in
//! Sansita.

use poker_words::{self as say, Plate, Side};
use running_evening::{
    Asks, Expression, Introduction, LONGEST_INTRODUCTION, LONGEST_LINE, LONGEST_NAME, Line, To,
    TurnedAway, Wake,
};

use super::another_member::seven_at_the_left;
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
const GOES_ON: [&str; 11] = [
    "call", "check", "next", "continue", "back", "to now", "resume", "end it", "again", "sit down",
    "deal",
];

/// Gold "on what is the owner's".
const THE_OWNERS: [&str; 7] = [
    "help",
    "wake",
    "amount board",
    "leave",
    "back to now",
    "top up",
    "buy in",
];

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
                    let says = [
                        "Your decision",
                        "Leaving after this hand",
                        "your hand now",
                        "you",
                    ];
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

/// Issue #189: Help "gets the new look", and a rival's panels and the owner's have "each \[...\] its word". The
/// names of hands are in the club's lettering there too.
#[test]
fn every_box_in_help_is_a_painted_board() {
    let mut hand = known(slowly);
    let mut moments = 0;
    loop {
        let moment = hand.table().view().moment;
        hand.presses(Press::OpenHelp);
        hand.is_painted_and_read(&format!("Help at {moment:?}"));
        for whose in ["a rival", "you"] {
            let on = match whose {
                "you" => Piece::GoldTag,
                _ => Piece::BlueTag,
            };
            let panels = hand.paints_of(match whose {
                "you" => "a hand of yours",
                _ => "a rival's hand",
            });
            let pieces = hand.pieces().into_iter();
            let says_it: Vec<Piece> = pieces
                .filter(|it| it.words == [whose])
                .map(|it| it.piece)
                .collect();
            assert_eq!(says_it, vec![on; panels.len()], "{moment:?}");
        }
        let help = hand.table().help().clone();
        let named = say::sides(&help).into_iter().flat_map(|side| match side {
            Side::CouldBeat { plates, .. } | Side::NextCard(plates) => plates,
            _ => Vec::new(),
        });
        // Some hands are named just like their row in the order of hands, which is read in Nunito.
        let rows = help.order_of_hands.strongest_first;
        let rows = rows.map(|it| say::category(it).0);
        for plate in named {
            if let Plate::Rival(example) | Plate::Yours(example) = plate {
                let expected = match rows.contains(&&*example.name) {
                    true => "Nunito",
                    false => "Sansita",
                };
                assert_eq!(hand.typeface_of(&example.name), expected, "{moment:?}");
                assert_eq!(hand.typeface_of(&example.reason[0]), "Nunito");
            }
        }
        if help.private_cards.is_some() {
            // A long one takes two lines.
            let name = say::hand_name(&help);
            let on_two = name.replacen(", ", ",\n", 1);
            let name = hand.place_of(&name).map_or(on_two, |_| name);
            assert_eq!(hand.typeface_of(&name), "Sansita");
        }
        hand.presses(Press::CloseHelp);
        moments += 1;
        if hand.table().hand_is_over() {
            break;
        }
        hand.goes_on(calls);
    }
    assert!(moments > 10, "{moments}");

    let mut hand = known(slowly);
    hand.watch();
    hand.act(Action::Fold);
    hand.presses(Press::OpenHelp);
    hand.is_painted_and_read("Help after a fold");
}

// ---- The landing ----

/// Bram is here at once, Calla needs half a minute, and Dorn is turned away at the first call.
fn one_of_each(seat: Seat, call: u32) -> Option<(Duration, Result<(), TurnedAway>)> {
    match seat {
        Seat::C => Some((30 * SECOND, Ok(()))),
        Seat::D => nobody_at_first(seat, call),
        _ => Some((Duration::ZERO, Ok(()))),
    }
}

/// "On the landing: the sheet, the list, the row of faces, both fields of the owner's page, the
/// labels, all buttons, and every notice."
#[test]
fn every_box_on_the_landing_is_a_painted_board() {
    let place = a_folder();
    let mut hall = Played::in_the_hall(tonight(place.path(), one_of_each, |_| None).0);
    hall.is_painted_and_read("before the owner has a name");
    assert_eq!(hall.piece_under("Sit down"), Piece::ClosedButton);
    hall.writes("your name", "Robin");
    hall.is_painted_and_read("on the owner's page");
    assert_eq!(hall.piece_under("Sit down"), Piece::WideCoral);
    hall.writes("your introduction", &"Tall. ".repeat(LONGEST_INTRODUCTION));
    hall.is_painted_and_read("with too long an introduction");
    hall.writes("your introduction", "Tall.");
    for page in ["first page", "second page", "third page"] {
        hall.chooses(page);
        hall.is_painted_and_read(page);
    }
    hall.chooses("your page");
    hall.chooses("sit down");
    let mut second = Played::in_the_hall(tonight(place.path(), one_of_each, |_| None).0);
    assert!(!second.on_show("sit down"));
    second.is_painted_and_read("while another evening is on");

    let place = a_folder();
    let mut hall = Played::in_the_hall(seven_at_the_left(place.path(), one_of_each).0);
    hall.chooses("first page");
    hall.chooses("fourth face");
    assert!(hall.on_show("faces scrollbar") && hall.on_show("ask tonight"));
    hall.is_painted_and_read("with seven for one seat");
}

/// Round 5 draws both fields as light paper.
#[test]
fn the_owner_writes_on_paper_on_the_landing() {
    let place = a_folder();
    let mut hall = Played::in_the_hall(tonight(place.path(), one_of_each, |_| None).0);
    for field in ["your name", "your introduction"] {
        let written = hall.area_of(field);
        let boards = hall.pieces().into_iter().rev();
        let mut boards = boards.filter(|it| it.area.contains(written.center()));
        let board = boards.next().expect("the board of the field");
        assert_eq!(board.piece, Piece::Paper, "{field}");
        assert!(board.area.contains(written.min) && board.area.contains(written.max));
        assert_eq!(hall.ink_in(field), NAVY, "{field}");
    }
}

/// The gold line stands on the row whose page is open, as on both boards of the landing.
#[test]
fn the_open_row_on_the_landing_has_a_gold_line() {
    let place = a_folder();
    let mut hall = Played::in_the_hall(tonight(place.path(), one_of_each, |_| None).0);
    let rows = ["your page", "first page", "second page", "third page"];
    for open in rows {
        hall.chooses(open);
        let boards = hall.pieces();
        for row in rows {
            let board = boards.iter().find(|it| it.name == Some(row));
            let piece = board.expect("the row").piece;
            assert_eq!(piece == Piece::GoldRow, row == open, "{row} at {open}");
            assert!([Piece::Row, Piece::GoldRow].contains(&piece));
        }
    }
}

/// "Every label says in words what its colour says: on the way, here, unable to come."
#[test]
fn how_far_a_member_has_come_has_its_colour_and_its_word() {
    let place = a_folder();
    let mut hall = Played::in_the_hall(tonight(place.path(), one_of_each, |_| None).0);
    for (word, piece) in [
        ("HERE", Piece::GreenTag),
        ("ON THE WAY", Piece::PlumTag),
        ("CAN\u{2019}T COME", Piece::BlueTag),
    ] {
        assert_eq!((hall.times(word), hall.piece_under(word)), (1, piece));
    }
}

/// "The club's lettering on ranks, names and headings", and Nunito for all that is read. A name with
/// a letter that Sansita lacks is in Nunito as a whole.
#[test]
fn names_and_headings_on_the_landing_are_in_the_clubs_lettering() {
    for (name, lettering) in [("Zoë Ångström", "Sansita"), ("Ольга", "Nunito")] {
        let place = a_folder();
        let (mut evening, _) = tonight(place.path(), one_of_each, |_| None);
        evening.members[0][0].introduction = Introduction::new(name, "Tall.").unwrap();
        let mut hall = Played::in_the_hall(evening);
        hall.chooses("first page");
        assert_eq!(hall.typeface_of(name), lettering);
        for heading in [
            "You",
            "One is here, one is on the way, one can\u{2019}t come",
        ] {
            assert_eq!(hall.typeface_of(heading), "Sansita", "{heading}");
        }
        for read in [
            "Tall.",
            "TONIGHT",
            "INTRODUCTION",
            "HERE",
            "Sit down",
            "Not tonight",
        ] {
            assert_eq!(hall.typeface_of(read), "Nunito", "{read}");
        }
        hall.is_painted_and_read(name);
    }
}

// ---- Between hands ----

/// Calla's session ends after the hand, and Bram has something to say.
fn calla_ends_after_the_hand(question: &Question) -> Option<Duration> {
    let speaks = question.asks == Asks::Speak && question.view.settlement.is_some();
    (question.seat == Seat::C && speaks && question.session == 1).then_some(SECOND)
}

/// Her own session cannot be woken, and a fresh one can.
fn only_by_a_fresh_session(_: Seat, how: Wake) -> Option<(Duration, Result<(), TurnedAway>)> {
    let away = TurnedAway {
        why: "Their client has said that it reached the limit of what it may use today.".to_owned(),
        remedy: "Wait until it is allowed to go on, and then wake them again.".to_owned(),
    };
    Some((
        3 * SECOND,
        if how == Wake::SameSession {
            Err(away)
        } else {
            Ok(())
        },
    ))
}

fn dorn_speaks_after_the_hand(question: &Question) -> Option<Line> {
    let speaks = question.asks == Asks::Speak && question.view.settlement.is_some();
    (question.seat == Seat::D && speaks).then(|| Line {
        to: To::Members(vec![Seat::A, Seat::B]),
        words: "Which of us were you waiting for?".to_owned(),
        expression: Expression::Sly,
    })
}

/// The owner's kings lose all their chips, or their aces win everybody's. At zero the others need
/// four seconds to buy in again.
fn all_at_stake(owner: &str, bram: &str) -> Played {
    let deal = cards([owner, bram, "J♣ 9♣", "T♣ 8♦"], "K♠ K♦ 6♠ 6♥ 2♣");
    let sends: Sends = |question, _| {
        let takes = match question.asks {
            Asks::BuyInOrLeave { .. } => 4 * SECOND,
            _ => SECOND,
        };
        vec![(takes, reply(question, most))]
    };
    let mut hand = dealt(deal, sends);
    hand.plays_up_to_the_sheet(most);
    hand
}

/// "Between hands: the frame round the table, the rows with chips, this hand and tonight, the list
/// “So far” with its field, and all buttons." "The end of an evening, with what everybody bought in
/// for, took away, and won or lost, is in the same look."
#[test]
fn every_box_between_hands_is_a_painted_board() {
    let members = Answers::of(slowly, |_| None).who_say(dorn_speaks_after_the_hand);
    let members = members.who_doze(calla_ends_after_the_hand, only_by_a_fresh_session);
    let mut hand = first_dealt(staged_hand::cards(), members);
    hand.plays_up_to_the_sheet(calls);
    hand.is_painted_and_read("while somebody looks for something to say");
    let frame = hand
        .pieces()
        .into_iter()
        .find(|it| it.name == Some("see the table"));
    assert_eq!(
        frame.expect("the frame round the table").piece,
        Piece::Sheet
    );
    while !(hand.on_show("line on show") && hand.says("DOZED OFF")) {
        hand.until_due();
    }
    hand.is_painted_and_read("while a line waits and somebody sleeps");
    hand.writes("reply", "Neither of you.");
    hand.is_painted_and_read("with words in the field");
    hand.writes("reply", "");
    hand.presses(Press::Wake(Seat::C));
    hand.is_painted_and_read("while somebody is woken");
    hand.later(3 * SECOND);
    hand.is_painted_and_read("once somebody could not be woken");
    hand.presses(Press::Deal { after: 1 });
    hand.is_painted_and_read("while the deal waits");
    hand.presses(Press::Pause);
    hand.is_painted_and_read("while the sheet is paused");
    hand.presses(Press::Resume);
    hand.asks_to_close();
    hand.later(crate::JUST_NOW);
    hand.is_painted_and_read("before the evening ends");
    hand.presses(Press::EndIt);
    assert!(hand.says("THE EVENING IS OVER"));
    hand.is_painted_and_read("at the end of the evening");

    let mut hand = all_at_stake("5♣ 4♦", "A♥ 3♥");
    hand.is_painted_and_read("without chips");
    assert!(hand.on_show("buy in"));
    assert_eq!(hand.piece_under("Deal hand 2"), Piece::ClosedButton);
    let mut hand = all_at_stake("A♥ 3♥", "5♣ 4♦");
    assert!(hand.says("DECIDING"));
    hand.is_painted_and_read("while somebody buys in again or goes home");
}

/// "The owner's own row has a gold line", between hands and once the evening is over.
#[test]
fn the_owners_own_row_has_a_gold_line() {
    let mut hand = known(slowly);
    hand.plays_up_to_the_sheet(calls);
    for _ in 0..2 {
        assert_eq!(hand.piece_under("You"), Piece::GoldRow);
        for rival in ["Bram", "Calla", "Dorn"] {
            assert_eq!(hand.piece_under(rival), Piece::Row, "{rival}");
        }
        if !hand.table().has_ended() {
            hand.presses(Press::AskToEnd);
            hand.presses(Press::EndIt);
        }
    }
    assert!(hand.says("THE EVENING IS OVER"));
}

/// "Every label says in words what its colour says: [...] thinking, dozed off, going home."
#[test]
fn what_somebody_does_between_hands_has_its_colour_and_its_word() {
    let members = Answers::of(slowly, |_| None);
    let members = members.who_doze(calla_ends_after_the_hand, |_, _| None);
    let mut hand = first_dealt(staged_hand::cards(), members);
    hand.plays_up_to_the_sheet(calls);
    while !hand.says("THINKING") {
        hand.until_due();
    }
    assert_eq!(hand.piece_under("THINKING"), Piece::BlueTag);
    while !hand.says("DOZED OFF") {
        hand.until_due();
    }
    assert_eq!(hand.piece_under("DOZED OFF"), Piece::PlumTag);
    let (after, seat) = (1, Seat::C);
    hand.presses(Press::GoOnWithout { after, seat });
    assert_eq!(hand.piece_under("LEFT"), Piece::BlueTag);

    let mut hand = all_at_stake("A♥ 3♥", "5♣ 4♦");
    assert_eq!(hand.piece_under("DECIDING"), Piece::BlueTag);

    let leave: Means = |_| Some(Afterwards::Leave);
    let mut hand = first_dealt(staged_hand::cards(), Answers::of(slowly, leave));
    hand.plays_up_to_the_sheet(calls);
    while !hand.says("GOING HOME") {
        hand.until_due();
    }
    assert_eq!(hand.piece_under("GOING HOME"), Piece::BlueTag);
}

/// The field on the sheet turns into light paper as the one at the table does.
#[test]
fn the_field_between_hands_is_paper_while_it_has_words() {
    let mut hand = known(slowly);
    hand.plays_up_to_the_sheet(calls);
    for (words, piece, ink) in [
        ("", Piece::Plate, WHITE),
        ("Neither of you.", Piece::Paper, NAVY),
        ("  ", Piece::Plate, WHITE),
    ] {
        hand.writes("reply", words);
        let place = hand.area_of("field");
        let boards = hand.pieces();
        let board = boards.iter().rfind(|it| it.area == place);
        assert_eq!(board.expect("the board of the field").piece, piece);
        assert_eq!(hand.ink_in("reply"), ink);
    }
}

/// The names in the rows, and who won, are in the club's lettering. The figures are read.
#[test]
fn names_and_headings_between_hands_are_in_the_clubs_lettering() {
    let deal = cards(["5♣ 4♦", "A♥ 3♥", "K♣ 9♣", "T♣ 8♦"], "K♠ K♦ 6♠ 2♥ 2♣");
    let members = Answers::of(slowly, |_| None);
    let mut hand = first_dealt_with(["Bram", "Ольга", "Zoë Ångström"], deal, members);
    hand.plays_up_to_the_sheet(calls);
    for (words, typeface) in [
        ("You", "Sansita"),
        ("Zoë Ångström", "Sansita"),
        ("Ольга", "Nunito"),
        ("Ольга won 8 with a full house", "Nunito"),
        ("AFTER HAND 1", "Nunito"),
        ("SO FAR", "Nunito"),
        ("198", "Nunito"),
        ("Deal hand 2", "Nunito"),
    ] {
        assert_eq!(hand.typeface_of(words), typeface, "{words}");
    }
    let mut hand = known(slowly);
    hand.plays_up_to_the_sheet(calls);
    let won = hand.words();
    let won = won.iter().find(|it| it.starts_with("Bram won 8 with"));
    assert_eq!(hand.typeface_of(won.expect("who won")), "Sansita");
}

/// "The longest name, an introduction of 600 characters and seven people for one seat still fit or
/// scroll with a bar in sight."
#[test]
fn the_longest_words_fit_on_the_landing_and_between_hands() {
    let place = a_folder();
    let (mut evening, _) = seven_at_the_left(place.path(), one_of_each);
    let longest: String = "Tall, and never late. ".repeat(40);
    let longest: String = longest.chars().take(LONGEST_INTRODUCTION).collect();
    for (member, name) in evening.members[0].iter_mut().zip(WIDE_NAMES) {
        member.introduction = Introduction::new(name, longest.trim()).unwrap();
    }
    let mut hall = Played::in_the_hall(evening);
    hall.writes("your name", &"W".repeat(LONGEST_NAME));
    hall.writes("your introduction", &longest);
    hall.is_painted_and_read("the owner's page with the longest words");
    for field in ["your name", "your introduction"] {
        assert_eq!(hall.cut_at_the_left(field), 0.0, "{field}");
    }
    // A space at the end of a full line reaches beyond the paper.
    hall.writes("your introduction", &format!("{}  I", "Tall ".repeat(60)));
    assert_eq!(hall.cut_at_the_left("your introduction"), 0.0);
    hall.writes("your introduction", &"W".repeat(LONGEST_INTRODUCTION));
    assert_eq!(hall.cut_at_the_left("your introduction"), 0.0);
    hall.writes("your introduction", &longest);
    for page in ["first page", "second face"] {
        hall.chooses(page);
        hall.is_painted_and_read(page);
        assert!(hall.on_show("faces scrollbar") && hall.on_show("introduction scrollbar"));
        // Whoever is asked and whoever stays away share one button.
        if page == "second face" {
            for asked in ["second face", "first face"] {
                hall.chooses(asked);
                let button = hall.area_of("ask tonight");
                let mut on_it = hall.lines_on(button);
                on_it.sort_by(|one, other| one.0.min.x.total_cmp(&other.0.min.x));
                let [(ask, _), (other, _)] = &on_it[..] else {
                    panic!("{on_it:?}");
                };
                assert!(ask.max.x + 20.0 <= other.min.x, "{on_it:?}");
                assert!(other.max.x <= button.max.x - 30.0, "{on_it:?} {button:?}");
                hall.chooses("ask tonight");
            }
        }
        // What scrolls is no part of what is checked above.
        let names = hall.texts_in("faces");
        for (index, (area, name)) in names.iter().enumerate() {
            for (there, other) in &names[index + 1..] {
                // "Tonight" stands close under a name of two lines, but none of their letters meet.
                let apart = area.intersect(*there).inflate(-4.0).is_empty();
                assert!(apart, "{name:?} {area:?} runs into {other:?} {there:?}");
            }
        }
    }

    fn at_length(question: &Question) -> Option<Line> {
        (question.asks == Asks::Speak).then(|| Line {
            to: To::Members(vec![Seat::A, Seat::B]),
            words: "W".repeat(LONGEST_LINE),
            expression: Expression::Sly,
        })
    }
    let members = Answers::of(slowly, |_| None).who_say(at_length);
    let members = members.who_doze(calla_ends_after_the_hand, only_by_a_fresh_session);
    let mut hand = first_dealt_with(WIDE_NAMES, staged_hand::cards(), members);
    hand.plays_up_to_the_sheet(calls);
    while !hand.on_show("line on show") {
        hand.until_due();
    }
    hand.writes("reply", &"W".repeat(LONGEST_LINE));
    hand.is_painted_and_read("a long line and a long answer");
    hand.presses(Press::AskToEnd);
    hand.presses(Press::EndIt);
    hand.is_painted_and_read("the end with the longest names");
}

// ---- The field, and what each colour says ----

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
