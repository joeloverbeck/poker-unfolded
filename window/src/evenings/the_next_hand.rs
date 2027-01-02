//! How one hand leads into the next, how the first begins, and the whole hand of the chosen film.
//!
//! The quotes are from issue #238 unless otherwise marked.

use bevy::prelude::{Rect, Vec2};
use poker_unfolded::BetweenHands;
use running_evening::Asks;

use super::at_the_table::{numbers, table_with};
use super::how_a_hand_ends::{AT_THE_WINNER, a_split_pot, sixes_for};
use super::in_the_hall::{a_folder, at_once, seated_with};
use super::moving::{near, seconds};
use super::*;

/// Where the card on top of the deck lies at each plate.
fn deck_at(button: Seat) -> Vec2 {
    let corner = match button {
        Seat::A => Vec2::new(34.0, 1354.0),
        Seat::B => Vec2::new(118.0, 1102.0),
        Seat::C => Vec2::new(1274.0, 1032.0),
        Seat::D => Vec2::new(2888.0, 1102.0),
    };
    corner + 0.5 * Vec2::new(62.0, 87.0)
}

/// Goes on to the sheet and deals the next hand, whose first picture stays as it is after so long.
pub(super) fn deals_the_next(hand: &mut Played, time: f32) {
    let after = hand.table().live_view().moment.hand;
    hand.later(crate::JUST_NOW);
    hand.presses(Press::ToTheSheet { after });
    hand.stop_within(seconds(time));
    hand.clicks(Press::Deal { after }, 1);
    while hand.table().live_view().moment.hand == after {
        hand.stop_within(seconds(time));
        hand.until_due();
    }
}

/// The cards that lie on the table: those that are seen face up, and those face down under the deck and where the
/// owner's hand was named.
fn lie(hand: &mut Played) -> Vec<Rect> {
    let all = ["card face up", "card under the deck", "folded card"];
    all.into_iter().flat_map(|it| hand.areas_of(it)).collect()
}

/// "For the next hand all cards on the table, the burned and folded ones too, go to the new dealer's deck, 0.1
/// seconds apart. The pot comes back empty to the middle." In round 9 the first leaves after 0.2 seconds.
#[test]
fn every_card_goes_to_the_next_deck_and_the_pot_comes_back() {
    let folds = |question: &Question, _: u32| {
        let plays = |view: &View| match view.seat {
            Seat::C => Action::Fold,
            _ => calls(view),
        };
        vec![(SECOND, reply(question, plays))]
    };
    for you_fold in [false, true] {
        let mut hand = known(folds);
        let yours = |view: &View| match you_fold && view.board.len() == 3 {
            true => Action::Fold,
            false => calls(view),
        };
        hand.play_to_the_end(yours);
        let (lay, won) = (lie(&mut hand), hand.won().remove(0).area);
        // Yours and the board, what Bram and Dorn show, and two that Calla has folded with three that were burned.
        // Once you fold, two more are there, and two lie where your hand was named.
        let yours = if you_fold { 2 + 2 } else { 0 };
        assert_eq!(lay.len(), 2 + 5 + 4 + 2 + 3 + yours);

        deals_the_next(&mut hand, 0.0);
        let cards = hand.areas_of("gathered card");
        assert_eq!(cards.len(), lay.len());
        for card in &cards {
            let same = |it: &&Rect| near(it.center(), card.center());
            assert!(lay.iter().any(|it| same(&it)), "{card:?} lay elsewhere");
        }
        assert!(near(top_of_the_deck(&mut hand), deck_at(Seat::D)));
        let pot = hand.pot().expect("the pot").area;
        assert!(pot.min.distance(won.min) < 1.0 && pot.max.distance(won.max) < 1.0);
        assert_eq!(hand.areas_of("covered card"), []);

        // They arrive one after the other.
        let arrive = |hand: &mut Played, time: f32| {
            hand.on_to(seconds(time));
            hand.areas_of("gathered card").len()
        };
        for gone in [0, 1, 5, cards.len() - 1] {
            let left = arrive(&mut hand, 1.2 + 0.1 * gone as f32 + 0.05);
            assert_eq!(
                left,
                cards.len() - 1 - gone,
                "{gone} later ones have arrived"
            );
            // You deal now.
            assert!(near(top_of_the_deck(&mut hand), deck_at(Seat::A)));
        }
        hand.next();
        let pot = hand.pot().expect("the pot");
        assert_eq!((pot.chips.len(), &*pot.number), (0, ""));
        assert_eq!(lie(&mut hand), []);
        assert_eq!(hand.table().live_view().moment.position, 0);
    }
}

/// Issue #262: "The deck rises, crosses in the air to whoever deals next, and comes down there. The cards that lay under
/// it stay until it has gone from over them, and then follow. None of them passes in front of it while it still covers
/// them. No card gets to the new place before the deck does." In round 9 that takes the deck 1.2 seconds, and the first
/// of those cards leaves 0.5 seconds after it has begun when the deck was yours.
#[test]
fn the_deck_is_carried_over_and_the_cards_under_it_wait_until_it_has_gone() {
    use Seat::{A, B, C, D};
    for (button, next, leaves) in [(A, B, 500), (B, C, 400), (C, D, 400), (D, A, 400)] {
        // You win at once, so that only your two cards leave before those under the deck.
        let folds = |question: &Question, _: u32| vec![(SECOND, reply(question, |_| Action::Fold))];
        let mut hand = dealt_by(button, staged_hand::cards(), folds);
        hand.play_to_the_end(calls);
        let rest = hand.area_of("deck");
        let lay = hand.areas_of("card under the deck");
        assert_eq!(lay.len(), 6);
        deals_the_next(&mut hand, 0.0);
        assert!(near(top_of_the_deck(&mut hand), deck_at(button)));
        let mut covered = 0;
        for time in (20..1200).step_by(20) {
            let when = format!("{button:?} has dealt, {time} ms");
            hand.on_to(Duration::from_millis(time));
            let (deck, above) = (hand.area_of("deck"), hand.depths_of("deck")[0]);
            // All the way up it is 8% larger, and takes a little more room because it is turned.
            let is_up = deck.width() > 1.12 * rest.width();
            assert!(is_up || !(260..940).contains(&time), "{when}");
            let cards = hand.areas_of("gathered card");
            assert_eq!(cards.len(), 8, "{when}: none is there before the deck");
            let mut depths = hand.depths_of("gathered card");
            depths.sort();
            let waits = |lies: &Rect| {
                let mut all = cards.iter().zip(&depths);
                all.any(|(card, depth)| near(card.center(), lies.center()) && *depth < above)
            };
            // The corners of the turned deck are not quite where its area has them.
            let covers = |card: &Rect| !card.intersect(deck.inflate(-4.0)).is_empty();
            if lay.iter().any(covers) {
                covered += 1;
                assert!(lay.iter().all(waits), "{when}: they wait under it");
            }
            let uppermost = lay.last().expect("a card");
            match time {
                it if it < leaves => assert!(waits(uppermost), "{when}"),
                it if it > leaves + 100 => assert!(!waits(uppermost), "{when}"),
                _ => {}
            }
        }
        assert!(covered > 5, "it covered them at first");
        hand.on_to(seconds(1.21));
        assert!(near(top_of_the_deck(&mut hand), deck_at(next)));
        assert_eq!(hand.area_of("deck").size(), rest.size());
        assert_eq!(hand.how_many("gathered card"), 7);
        hand.next();
        assert_eq!(hand.how_many("gathered card"), 0);
    }
}

/// The same holds for every other card that the deck passes over, such as one that a rival has shown: it stays below
/// until the deck has gone.
#[test]
fn no_card_comes_out_in_front_of_a_deck_that_is_over_it() {
    for button in [Seat::A, Seat::B, Seat::C, Seat::D] {
        let mut hand = dealt_by(button, staged_hand::cards(), slowly);
        hand.play_to_the_end(calls);
        deals_the_next(&mut hand, 0.0);
        let lay = hand.areas_of("gathered card");
        assert_eq!(lay.len(), 2 + 5 + 6 + 3);
        let mut is_covered = vec![false; lay.len()];
        let mut covered = 0;
        for time in (10..1500).step_by(10) {
            hand.on_to(Duration::from_millis(time));
            let (deck, above) = (hand.area_of("deck"), hand.depths_of("deck")[0]);
            let cards = hand.areas_of("gathered card");
            let mut depths = hand.depths_of("gathered card");
            depths.sort();
            for (lies, is_covered) in lay.iter().zip(&mut is_covered) {
                let mut all = cards.iter().zip(&depths);
                let waits =
                    all.any(|(card, depth)| near(card.center(), lies.center()) && *depth < above);
                let when = format!("{button:?} has dealt, {time} ms: {lies:?}");
                assert!(waits || !*is_covered, "{when}");
                let covers = !lies.intersect(deck.inflate(-4.0)).is_empty();
                *is_covered = waits && covers;
                covered += usize::from(*is_covered);
            }
        }
        assert!(covered > 0);
    }
}

/// "Words follow the cards": what was said of your last hand goes, and that you have no cards yet is said once they
/// are on their way to the deck.
#[test]
fn what_is_said_of_your_hand_follows_your_cards() {
    for (you_fold, said) in [(false, "Two pair, aces and fives"), (true, "Folded")] {
        let yours = |view: &View| match you_fold && view.board.len() == 3 {
            true => Action::Fold,
            false => calls(view),
        };
        let mut hand = at_the_table(
            table_with(Seat::D, [200; 4]),
            cards(["J♣ 5♠", "T♠ J♥", "8♣ 9♦", "Q♦ 3♣"], "5♥ 2♣ 4♣ A♥ A♠"),
            Answers::of(slowly, |_| None),
        );
        hand.play_to_the_end(yours);
        deals_the_next(&mut hand, 0.0);
        let next = "No cards yet";
        assert_eq!(hand.line_on_its_way(said).expect(said).there, 1.0);
        assert!(!hand.says(next));
        hand.on_to(seconds(0.15));
        let there = hand.line_on_its_way(said).expect(said).there;
        assert!((0.2..0.8).contains(&there), "{there}");
        hand.on_to(seconds(0.4));
        assert!(!hand.says(said) && !hand.says(next));
        hand.next();
        assert!(!hand.says(said));
        assert_eq!(hand.line_on_its_way(next).expect(next).there, 1.0);
    }
}

/// Round 8: "with a green 'BOUGHT IN 200' on the plate until you press 'Continue'".
#[test]
fn who_has_bought_in_is_not_said_again_for_the_next_hand() {
    let mut hand = three_pots(Answers::of(all_in, |_| None));
    hand.play_to_the_end(most);
    while !hand.says("BOUGHT IN 200") {
        hand.until_due();
    }
    deals_the_next(&mut hand, 0.0);
    for time in [0.0, 0.1, 0.2, 0.3] {
        hand.on_to(seconds(time));
        assert!(!hand.says("BOUGHT IN 200"), "after {time} s");
    }
}

/// The middle of the card on top of the deck where it is drawn now.
fn top_of_the_deck(hand: &mut Played) -> Vec2 {
    let to_the_middle_of_it_all = 0.5 * 5.0 * Vec2::new(2.6, 2.2);
    hand.area_of("deck").center() - to_the_middle_of_it_all
}

/// A card that lies face up turns over on its way, and arrives with its back up.
#[test]
fn a_card_on_its_way_to_the_deck_turns_over_and_comes_ever_nearer() {
    let mut hand = known(slowly);
    hand.play_to_the_end(calls);
    deals_the_next(&mut hand, 0.0);
    let faces = hand.faces_of("gathered card");
    assert_eq!(faces, 2 + 5 + 6);
    // The last of those that lay face up leaves after 1.4 seconds.
    hand.on_to(seconds(1.4 + 0.26));
    assert_eq!(hand.faces_of("gathered card"), 0);

    let mut hand = known(slowly);
    hand.play_to_the_end(calls);
    deals_the_next(&mut hand, 0.0);
    let to = deck_at(Seat::A);
    let mut away = f32::MAX;
    for time in [0.0, 0.3, 0.5, 0.7, 0.9, 1.1, 1.6, 2.1] {
        hand.on_to(seconds(time));
        let cards = hand.areas_of("gathered card");
        let now: f32 = cards.iter().map(|it| it.center().distance(to)).sum();
        assert!(now < away, "after {time} s");
        away = now;
    }
}

/// The pot is empty before it has come back, and lies nowhere else meanwhile.
#[test]
fn the_pot_comes_back_empty() {
    let mut hand = known(slowly);
    hand.play_to_the_end(calls);
    deals_the_next(&mut hand, 0.2);
    let from = Vec2::new(AT_THE_WINNER[1].0, AT_THE_WINNER[1].1);
    let corner = |pot: Rect| Vec2::new(pot.min.x, pot.max.y);
    let mut away = 0.0;
    for time in [0.2, 0.4, 0.6, 0.9] {
        hand.on_to(seconds(time));
        let pot = hand.pot().expect("the pot");
        assert!(corner(pot.area).distance(from) > away);
        away = corner(pot.area).distance(from);
        assert_eq!(pot.chips.is_empty(), time > 0.35, "after {time} s");
        assert!(hand.won().is_empty() && hand.pans().is_empty());
    }
    let pot = hand.pot().expect("the pot").area;
    assert_eq!((pot.min.x, pot.max.y, pot.width()), (1340.0, 1420.0, 392.0));
}

/// Several pots come back as one, and one that was split comes out of nothing.
#[test]
fn several_pots_come_back_as_one() {
    let mut hand = three_pots(Answers::of(all_in, |_| None));
    hand.play_to_the_end(most);
    hand.watch_for(|event| matches!(event, Event::Rebought { .. }));
    let stood = hand.won().len();
    deals_the_next(&mut hand, 0.5);
    assert_eq!(hand.pot().into_iter().chain(hand.pans()).count(), stood);
    hand.next();
    assert!(hand.pot().is_some() && hand.pans().is_empty() && hand.won().is_empty());

    let mut hand = a_split_pot();
    hand.play_to_the_end(calls);
    assert_eq!(hand.won(), []);
    deals_the_next(&mut hand, 0.0);
    assert_eq!(hand.pot(), None);
    hand.on_to(seconds(0.9));
    assert_eq!(numbers(&mut hand), [""]);
}

/// "For the first hand the pot and the deck come softly with the first blind."
#[test]
fn the_pot_and_the_deck_come_softly_with_the_first_blind() {
    let place = a_folder();
    let mut table = seated_with(place.path(), at_once, ["Lucian", "Hedvig", "Casimir"]);
    while table.table().view().moment.position == 0 {
        assert!(table.pot().is_none() && !table.on_show("deck"));
        table.stop_within(Duration::ZERO);
        table.until_due();
    }
    let there = |table: &mut Played| {
        ["pot", "deck"].map(|name| {
            let all = table.controls_on_their_way(name);
            all.first().map_or(0.0, |it| it.there)
        })
    };
    assert_eq!(there(&mut table), [0.0; 2]);
    table.on_to(seconds(0.25));
    assert_eq!(there(&mut table), [0.5; 2]);
    table.on_to(seconds(0.5));
    assert_eq!(there(&mut table), [1.0; 2]);
    table.next();
    assert_eq!(numbers(&mut table), ["1"]);
}

/// Spec #229: "If the button is at a place that a member has left, the deck lies there alone." The cards go there
/// too.
#[test]
fn the_deck_comes_to_a_place_that_a_member_has_left() {
    // Dorn is next after Calla, puts 60 in and loses them.
    let leaves = |question: &Question, _: u32| {
        let reply = match (&question.asks, question.seat) {
            (Asks::BuyInOrLeave { .. }, _) => Reply::BetweenHands(BetweenHands::Leave),
            (_, Seat::D) => reply(question, most),
            _ => reply(question, calls),
        };
        vec![(SECOND, reply)]
    };
    let table = table_with(Seat::C, [200, 200, 200, 60]);
    let mut hand = at_the_table(table, sixes_for(1), Answers::of(leaves, |_| None));
    hand.play_to_the_end(calls);
    hand.watch_for(|event| matches!(event, Event::Left { .. }));
    assert!(!hand.table().live_view().members.contains_key(&Seat::D));
    let lay = lie(&mut hand).len();
    deals_the_next(&mut hand, 0.0);
    assert_eq!(hand.table().live_view().button, Seat::D);
    // What Dorn has shown goes too.
    assert_eq!(hand.areas_of("gathered card").len(), lay);
    hand.on_to(seconds(1.17 + 0.1 * (lay - 1) as f32));
    let last = hand.areas_of("gathered card");
    assert_eq!(last.len(), 1);
    assert!(last[0].center().distance(deck_at(Seat::D)) < 30.0);
    hand.next();
    assert!(near(top_of_the_deck(&mut hand), deck_at(Seat::D)));
}

/// How Petronella, Hedvig and Casimir play the hand of the film.
fn as_in_the_film(question: &Question, _: u32) -> Vec<(Duration, Reply)> {
    let plays = |view: &View| match (view.seat, view.board.len()) {
        (Seat::C | Seat::D, _) => Action::Fold,
        (_, 0) => Action::Raise { to: 8 },
        (_, 3) => Action::Bet { to: 69 },
        (_, 4) => Action::Check,
        _ => Action::Bet { to: 123 },
    };
    vec![(SECOND, reply(question, plays))]
}

/// That hand as the owner plays it. They watch everything, or press something in every movement.
struct Film {
    hand: Played,
    presses: bool,
    movements: usize,
}

impl Film {
    fn begin(presses: bool) -> Self {
        let names = ["You", "Petronella", "Hedvig", "Casimir"].map(str::to_owned);
        let table = StagedTable::for_a_new_evening(names, Seat::A, Seat::C);
        let deal = cards(["J♣ 5♠", "T♠ J♥", "9♦ 3♣", "7♥ 2♦"], "5♥ 2♣ 4♣ A♥ A♠");
        let hand = at_the_table(table, deal, Answers::of(as_in_the_film, |_| None));
        Film {
            hand,
            presses,
            movements: 0,
        }
    }

    /// Does this, and sees what comes of it to its end, or finishes it with a press on the wall.
    fn does(&mut self, what: impl FnOnce(&mut Played)) {
        if self.presses {
            self.hand.stop_within(seconds(0.3));
            self.hand.stop_on_the_way(seconds(0.3));
        }
        what(&mut self.hand);
        if self.presses && self.hand.moves() {
            self.movements += 1;
            self.hand.click_at(Vec2::new(1536.0, 300.0));
            self.hand.next();
            assert!(!self.hand.moves());
        }
    }

    /// Goes on by itself until so much has happened in this hand.
    fn until(&mut self, is_there: impl Fn(&Event) -> bool) {
        while !self
            .hand
            .table()
            .view()
            .history
            .last()
            .is_some_and(&is_there)
        {
            self.does(Played::until_due);
        }
    }

    /// What everybody has left and has put in, and what lies in the pot.
    fn has(&mut self, stacks: [u32; 4], bets: [u32; 4], pot: &[u32]) {
        let all = [0, 1, 2, 3].map(|whose| self.hand.reads(whose));
        assert_eq!(all.each_ref().map(|it| it.stack), stacks);
        assert_eq!(all.each_ref().map(|it| it.bet), bets);
        assert_eq!(all[0].pots, pot);
    }

    fn lie_under_the_deck(&mut self) -> usize {
        self.hand.how_many("card under the deck")
    }
}

/// "The hand of the film runs from the first blind to the next deal as the spec's 'First end-to-end check' says, row
/// by row, once watched to the end and once with a press in every movement."
#[test]
fn the_hand_of_the_film_runs_from_the_first_blind_to_the_next_deal() {
    for presses in [false, true] {
        let mut film = Film::begin(presses);
        // "Casimir puts in 1 and I put in 2."
        film.until(|it| matches!(it, Event::BlindPosted { .. }));
        film.has([200, 200, 200, 199], [0, 0, 0, 1], &[1]);
        assert!(near(top_of_the_deck(&mut film.hand), deck_at(Seat::C)));
        film.does(Played::until_due);
        film.has([198, 200, 200, 199], [2, 0, 0, 1], &[3]);
        assert_eq!(film.hand.how_many("covered card"), 6);
        assert_eq!(film.hand.how_many("card face up"), 2);
        // "Petronella raises to 8, Hedvig and Casimir fold."
        while film.hand.table().choices().is_none() {
            film.does(Played::until_due);
        }
        film.has([198, 192, 200, 199], [2, 8, 0, 1], &[11]);
        assert_eq!(
            (film.lie_under_the_deck(), film.hand.times("FOLDED")),
            (4, 2)
        );
        // "I call", and the flop comes.
        film.does(|hand| hand.act(Action::Call));
        film.has([192, 192, 200, 199], [8, 8, 0, 1], &[17]);
        film.until(|it| matches!(it, Event::BoardDealt { .. }));
        film.has([192, 192, 200, 199], [0; 4], &[17]);
        assert!(film.lie_under_the_deck() == 5 && film.hand.says("Pair of fives"));
        // "I check, Petronella bets 69, I call."
        film.does(|hand| hand.act(Action::Check));
        film.until(|it| matches!(it, Event::Acted { seat: Seat::B, .. }));
        film.has([192, 123, 200, 199], [0, 69, 0, 0], &[86]);
        film.does(|hand| hand.act(Action::Call));
        film.has([123, 123, 200, 199], [69, 69, 0, 0], &[155]);
        // "The turn comes: A♥. We both check. The river comes: A♠."
        film.until(|it| matches!(it, Event::BoardDealt { .. }));
        film.does(|hand| hand.act(Action::Check));
        film.until(|it| matches!(it, Event::BoardDealt { .. }));
        assert_eq!(film.hand.table().view().board.len(), 5);
        // "I check, she goes all-in for 123." "I press 'Call' while her chips are in the air."
        film.does(|hand| hand.act(Action::Check));
        film.hand.stop_within(seconds(0.5));
        film.hand.until_due();
        assert!(film.hand.moves() && film.hand.says("401"));
        let bets = film.hand.reads(0).pots[0];
        assert!((155..278).contains(&bets), "{bets}");
        film.hand.stop_within(Duration::ZERO);
        film.hand.act(Action::Call);
        film.has([123, 0, 200, 199], [0, 123, 0, 0], &[278]);
        film.does(Played::next);
        film.has([0, 0, 200, 199], [123, 123, 0, 0], &[401]);
        assert!(film.hand.pans().is_empty() && film.hand.times("ALL-IN") == 2);
        // "Her cards turn over: 10♠ J♥." "The pot goes to me."
        film.until(|it| matches!(it, Event::Showdown { .. }));
        assert_eq!(film.hand.how_many("card face up"), 2 + 5 + 2);
        film.until(|it| matches!(it, Event::PotAwarded(_)));
        assert!(film.hand.says("You win 401") && film.hand.says("Continue"));
        assert_eq!((film.hand.reads(0).stack, film.hand.pot()), (401, None));
        assert!(!film.hand.says("Check") && !film.hand.says("Call"));
        // "I open Help."
        film.hand.presses(Press::OpenHelp);
        for words in ["Two pair beats a pair", "+201", "\u{2212}200", "\u{2212}1"] {
            assert!(film.hand.says(words), "{words}: {:?}", film.hand.words());
        }
        film.hand.presses(Press::CloseHelp);
        // "Petronella buys in."
        film.until(|it| matches!(it, Event::Rebought { .. }));
        assert!(film.hand.says("BOUGHT IN 200") && film.hand.reads(1).stack == 200);
        // "I continue, and deal the next hand."
        film.hand.presses(Press::ToTheSheet { after: 1 });
        film.does(|hand| {
            hand.clicks(Press::Deal { after: 1 }, 1);
            while hand.table().live_view().moment.hand == 1 {
                hand.until_due();
            }
        });
        assert!(near(top_of_the_deck(&mut film.hand), deck_at(Seat::D)));
        assert_eq!(
            (numbers(&mut film.hand), lie(&mut film.hand)),
            (vec![String::new()], Vec::new())
        );
        film.has([401, 200, 200, 199], [0; 4], &[0]);
        film.does(Played::until_due);
        film.has([400, 200, 200, 199], [1, 0, 0, 0], &[1]);
        assert_eq!(film.movements > 15, presses, "{}", film.movements);
    }
}
