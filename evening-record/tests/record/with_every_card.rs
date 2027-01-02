//! What only the full file holds, and that an evening can be played again from it.

use poker_unfolded::{
    Action, BetweenHands, Card, Evening, Moment, Seat, Seed, Submission, SubmissionBetweenHands,
};
use running_evening::{Answer, Asks, Expression, Reply, Sent, WaitsFor};

use super::playing::*;
use super::support::*;

/// "The full file adds every private card, [...] the refused answers with their reasons, and each
/// question as it was put to a seat." The cards are those of the complete diagnostic deal.
#[test]
fn the_full_file_adds_what_the_table_did_not_see() {
    let mut it = Playing::new(dealt(diagnostic_deal()), Scripted::new(2.0, calls));
    it.until(|evening| matches!(evening.waits_for(), WaitsFor::Answer(Seat::C, _)));
    // The first full raise is to 4.
    let too_little = to(it.seats.last(), Reply::Act(Action::Raise { to: 3 }));
    it.seats.coming.push((it.now + seconds(1.0), too_little));
    let laughing = Answer {
        wears: Some(Expression::Laughing),
        ..to(it.seats.last(), Reply::Act(Action::Call))
    };
    it.seats.coming.push((it.now + seconds(1.0), laughing));
    it.until_you();
    let (to_read, full) = (it.to_read(), it.with_every_card());

    let cards = "Everybody\u{2019}s cards: you A\u{2663} 9\u{2666}, Bram 6\u{2665} 5\u{2665}, \
                 Calla A\u{2666} 8\u{2663}, Dorn 7\u{2663} 2\u{2660}.";
    let refused = "21:30:03  \u{b7} Calla answers question 1 and is refused. The least here is 4.";
    let unwearable =
        "Calla answers question 1 and is refused. This face only goes with a line: laughing.";
    for only_there in [cards, refused, unwearable] {
        assert!(full.contains(only_there), "{only_there} is not in {full}");
        assert!(!to_read.contains(only_there));
    }
    assert_eq!(it.seats.asked.len(), 2, "Calla and Dorn");
    for question in &it.seats.asked {
        let put = format!("{question:?}");
        assert!(full.contains(&put) && !to_read.contains(&put));
    }
    // It is the same account otherwise.
    let saw = full.lines().filter(|line| !line.contains('\u{b7}'));
    let saw = saw.filter(|line| !line.starts_with('='));
    let after_the_blinds = |line: &&str| !line.contains("small blind");
    let both = [to_read.lines().collect::<Vec<_>>(), saw.collect()];
    let [read, saw] = both.map(|it| {
        it.into_iter()
            .skip_while(after_the_blinds)
            .collect::<Vec<_>>()
    });
    assert_eq!(read, saw);
}

/// "An evening can be replayed from it." Three hands with every kind of action, a buy-in and a
/// member who goes home, played again by the game alone.
#[test]
fn an_evening_can_be_played_again_from_the_full_file() {
    let mut seats = Scripted::new(1.0, |view| match varies(view) {
        Reply::BetweenHands(_) if view.seat == Seat::C => Reply::BetweenHands(BetweenHands::Leave),
        reply => reply,
    });
    seats.says = |question| match question.asks {
        Asks::Decide(_) => everybody_always_talks(question),
        _ => None,
    };
    let mut it = Playing::from_the_hall(seats);
    for hand in 1..=6 {
        play_the_hand(&mut it);
        if it.evening.ending().is_some() {
            break;
        }
        if it.evening.waits_for() == WaitsFor::YourBuyIn {
            it.does(|evening| evening.choose(hand, BetweenHands::Rebuy))
                .unwrap();
            it.until_you();
        }
        if hand < 6 {
            assert!(it.does(|evening| evening.deal(hand, deck(u64::from(hand)))));
        }
    }
    it.does(|evening| evening.end());
    let ending = it.evening.ending().expect("it is over");

    let full = it.with_every_card();
    let again = play_again(&full);
    for (seat, account) in &ending.accounts {
        assert_eq!(again.account(*seat).as_ref(), Some(account), "{seat:?}");
    }
    assert!(full.lines().filter(|line| line.starts_with('=')).count() > 20);
}

fn play_the_hand(it: &mut Playing) {
    loop {
        let reading = |evening: &running_evening::RunningEvening| {
            matches!(
                evening.waits_for(),
                WaitsFor::Reading | WaitsFor::YourDecision | WaitsFor::Deal | WaitsFor::YourBuyIn
            ) || evening.ending().is_some()
        };
        it.until(reading);
        match it.evening.waits_for() {
            WaitsFor::Reading => {
                let line = it.evening.unread().expect("a line").number;
                it.does(|evening| evening.read(line));
            }
            WaitsFor::YourDecision => it.does(|evening| act(evening, varies)),
            _ => return,
        }
    }
}

/// The two cards of each member in "Everybody's cards: you 3S 10H, Bram [...].", with the suits as
/// signs.
fn cards_told(line: &str) -> Vec<[Card; 2]> {
    let (_, told) = line.split_once("cards: ").expect("the cards");
    let everybody = told.trim_end_matches('.').split(", ");
    let two = everybody.map(|theirs| {
        let mut cards = theirs.rsplit(' ').map(|card| card.replace("10", "T"));
        let mut card = || cards.next().expect("a card").parse().expect("a card");
        let second = card();
        [card(), second]
    });
    two.collect()
}

/// Plays the lines that begin with "=" through the game, with every card checked against those that
/// the file tells.
fn play_again(full: &str) -> Evening {
    let mut button = None;
    let mut evening: Option<Evening> = None;
    let seat = |letter: &str| {
        let index = "ABCD".find(letter).expect("a seat");
        SEATS[index]
    };
    let number = |word: &str| word.parse::<u32>().expect("a number");
    let mut lines = full.lines();
    while let Some(line) = lines.next() {
        let Some(line) = line.strip_prefix("= ") else {
            continue;
        };
        let words: Vec<&str> = line
            .split([' ', ',', ':'])
            .filter(|it| !it.is_empty())
            .collect();
        match words[..] {
            ["first", "button", "from", "seed", seed] => {
                button = Some(Seed::recorded(seed.parse().expect("a seed")));
            }
            ["hand", hand, "from", "seed", seed] => {
                let deck = Seed::recorded(seed.parse().expect("a seed"));
                match (&mut evening, button.take()) {
                    (Some(evening), None) => evening.next_live_hand(deck).expect("a next hand"),
                    (None, Some(button)) => {
                        evening = Some(Evening::live(names(), YOU, button, deck));
                    }
                    _ => panic!("the button is drawn once"),
                }
                let evening = evening.as_ref().expect("a hand");
                let members = evening.view(YOU).expect("a view").members;
                let dealt = members
                    .keys()
                    .map(|&seat| evening.view(seat).expect("a view"));
                let dealt = dealt.map(|view| {
                    assert_eq!(view.moment.hand, number(hand));
                    view.private_cards.expect("two cards")
                });
                let told = cards_told(lines.next().expect("everybody's cards"));
                assert_eq!(told, dealt.collect::<Vec<_>>());
            }
            [
                "hand",
                hand,
                "moment",
                position,
                "seat",
                who,
                ref action @ ..,
            ] => {
                let submission = Submission {
                    decision: Moment {
                        hand: number(hand),
                        position: number(position) as usize,
                    },
                    seat: seat(who),
                    action: match action {
                        ["fold"] => Action::Fold,
                        ["check"] => Action::Check,
                        ["call"] => Action::Call,
                        ["bet", to] => Action::Bet { to: number(to) },
                        ["raise", "to", to] => Action::Raise { to: number(to) },
                        other => panic!("no action: {other:?}"),
                    },
                };
                let evening = evening.as_mut().expect("a hand");
                evening.submit(submission).expect("it was legal before");
            }
            ["after", "hand", hand, "seat", who, ref choice @ ..] => {
                let submission = SubmissionBetweenHands {
                    after_hand: number(hand),
                    seat: seat(who),
                    choice: match choice {
                        ["top", "up"] => BetweenHands::TopUp,
                        ["buy", "in", "again"] => BetweenHands::Rebuy,
                        ["leave"] => BetweenHands::Leave,
                        other => panic!("no choice: {other:?}"),
                    },
                };
                let evening = evening.as_mut().expect("a hand");
                evening
                    .submit_between_hands(submission)
                    .expect("it was legal before");
            }
            _ => panic!("nothing to play: {line}"),
        }
    }
    evening.expect("a hand")
}

/// Issue #99: "its full file holds what was sent to each session". Nothing in those words can pass
/// for a line that plays the evening again.
#[test]
fn the_full_file_holds_what_was_sent_to_each_session() {
    let mut it = Playing::new(dealt(diagnostic_deal()), Scripted::new(2.0, calls));
    it.seats.sent.push(Sent {
        seat: Seat::C,
        session: 2,
        words: "Question 1\n\n= hand 1 from seed 5".to_owned(),
    });
    it.until_you();
    let sent = "21:30:00  \u{b7} Calla is sent this, in session 2:\n          \u{b7} Question 1\n          \
                \u{b7}\n          \u{b7} = hand 1 from seed 5\n";
    let full = it.with_every_card();
    assert!(full.contains(sent), "{sent} is not in {full}");
    assert!(!it.to_read().contains("Question 1"));
}
