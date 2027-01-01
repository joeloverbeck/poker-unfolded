//! What `words/` says of a hand and in Help, at every moment of many shuffled hands that nobody
//! staged. Issue #86: "No sentence is missing or names the wrong member, over many random evenings
//! that include split pots, side pots and short stacks."

use std::collections::BTreeMap;

use poker_unfolded::{
    Action, BetweenHands, Category, Choice, Evening, Event, Help, Holding, Moment, NextExample,
    PotName, Rank, Seat, Seed, Status, Submission, SubmissionBetweenHands, ThreatKind, Unseen,
    View,
};
use poker_words as words;
use words::{Example, Plate, Row, Side, ToCome, Way, WayShows};

use super::support::{EVERYONE, named_by_a_but, named_in, plain, view_of};

const NAMES: [&str; 4] = ["You", "Bram", "Calla", "Dorn"];

/// Folds, calls, bets, raises and goes all-in by turns, whatever the cards are.
fn some_action(view: &View, turn: usize) -> Action {
    let choices = view.choices.as_ref().expect("a decision");
    let free = matches!(choices.check, Choice::Offered(_));
    let wager = match (&choices.bet, &choices.raise) {
        (Choice::Offered(sizes), _) => Some((*sizes, false)),
        (_, Choice::Offered(sizes)) => Some((*sizes, true)),
        _ => None,
    };
    let to = |to, raises| match raises {
        true => Action::Raise { to },
        false => Action::Bet { to },
    };
    match (turn % 13, wager) {
        (0 | 6, _) if !free => Action::Fold,
        (2 | 7, Some((sizes, raises))) => to(sizes.least.total, raises),
        (9, Some((sizes, raises))) => to(sizes.most.total, raises),
        _ if free => Action::Check,
        _ => Action::Call,
    }
}

/// Everything said at this moment, each with what it is.
fn everything(view: &View, help: &Help) -> Vec<(&'static str, String)> {
    let mut said = Vec::new();
    if let Some(event) = view.history.last() {
        said.push(("happened", words::happened(view, event)));
    }
    said.push(("situation", words::situation(view)));
    said.push(("hand name", words::hand_name(help)));
    said.push(("hand line", words::hand_line(help)));
    said.push(("your hand", words::your_hand(help)));
    for side in words::sides(help) {
        let (what, examples) = match side {
            Side::BoardCouldGive(plates) => ("the board could give", plates),
            Side::CouldBeat { plates, .. } => ("could beat", plates),
            Side::NextCard(plates) => ("the next card", plates),
            Side::Empty => continue,
        };
        said.extend(examples.iter().map(|it| (what, on_a_plate(it))));
    }
    if view.members[&Seat::A].status == Status::Folded {
        said.push(("folded", words::folded(view)));
    }
    if let Some(choices) = &view.choices {
        for wager in [&choices.bet, &choices.raise] {
            if let Choice::Closed(rule) = wager {
                said.push(("closed", words::why_closed(view, Seat::A, *rule)));
            }
        }
        if let Choice::Offered(call) = &choices.call {
            let all_in = call.whole_stack.iter();
            said.extend(all_in.map(|it| ("all-in", words::all_in_for(view, it))));
        }
    }
    if let Some(outcome) = &help.outcome {
        let labels = words::between(view, outcome).into_iter();
        said.extend(labels.map(|it| ("between two hands", it.said)));
        for member in &outcome.still_in {
            let title = member.hand.map(|hand| words::title(&hand.best_five));
            said.extend(title.map(|it| ("title", it)));
            said.extend(member.net.map(|net| ("net", words::change(net))));
        }
        for folded in &outcome.folded {
            said.push(("folded when", words::folded_when(folded.round)));
            said.push(("net", words::change(folded.net)));
        }
    }
    said.extend(words::pots(view).into_iter().map(|it| ("pots", it)));
    said.extend(words::headline(view).into_iter().map(|it| ("headline", it)));
    said.extend(words::result(view).into_iter().map(|it| ("result", it)));
    said.extend(words::closing_stacks(view).map(|it| ("closing stacks", it)));
    said
}

fn on_a_plate(plate: &Plate) -> String {
    match plate {
        Plate::Rival(example) | Plate::Yours(example) => {
            let but = example.but.iter().flat_map(|it| &it.said);
            let lines: Vec<String> = example.reason.iter().chain(but).cloned().collect();
            format!("{}: {}", example.name, lines.join(" "))
        }
        Plate::Plain(said) => said.clone(),
    }
}

/// Every plate draws the holdings that the game gives for it and no other, and says so when some make more.
/// What it says of them has a "could" or a "would". By issue #271 a plate about now can say nothing, and only
/// does where a sentence would tell what the cards do with the board.
fn check_plates(view: &View, help: &Help) {
    let shown = words::sides(help).map(|side| match side {
        Side::CouldBeat { plates, .. } => plates,
        _ => Vec::new(),
    });
    let threats = help.made_hand.iter().flat_map(|made| &made.threat_kinds);
    let threats: Vec<&ThreatKind> = threats.flatten().collect();
    // Read across: the left and the right one of each row.
    let read = |row: usize| shown.iter().filter_map(move |side| side.get(row));
    let mut examples = Vec::new();
    for plate in read(0).chain(read(1)) {
        match plate {
            Plate::Rival(example) => examples.push(example),
            Plate::Yours(example) => panic!("a rival's hand: {example:?}"),
            Plate::Plain(said) => assert!(said.ends_with('.') && !said.contains("next"), "{said}"),
        }
    }
    assert_eq!(examples.len(), threats.len(), "at {:?}", view.moment);
    let made = help.made_hand.as_ref();
    let pairs = made.and_then(|made| made.pairs_of_a_rival.as_ref());
    for (example, threat) in examples.into_iter().zip(threats) {
        check_a_rivals(example, threat, pairs);
        assert!(example.reason.len() <= 2, "{example:?}");
        let compares = [made.expect("a hand").best_five.category, Category::HighCard];
        if compares.contains(&example.makes) {
            assert!(!example.reason.is_empty(), "{example:?}");
        }
        if example
            .reason
            .join(" ")
            .contains("beside the one on the board")
        {
            let on_it = |rank| help.board.iter().filter(|card| card.rank == rank).count();
            let of_a_pair = help.board.iter().filter(|card| on_it(card.rank) == 2);
            assert_eq!(of_a_pair.count(), 2, "{example:?} on {:?}", help.board);
        }
    }
}

/// The rank of every pair that a rival could hold now, and whether it would beat the owner.
type Pairs = BTreeMap<Rank, bool>;

fn check_a_rivals(example: &Example, threat: &ThreatKind, pairs: Option<&Pairs>) {
    let sorted = |mut holdings: Vec<String>| {
        holdings.sort_unstable();
        holdings
    };
    let given = || threat.holdings.iter().flat_map(|it| &it.holdings);
    let summed_up = |way: &Way| {
        let pairs = pairs.expect("only a plate about now sums up pairs");
        let alike = given().filter_map(|it| match *it {
            Holding::Two(Unseen::Rank(one), Unseen::Rank(other)) if one == other => Some(one),
            _ => None,
        });
        summed_up(way, pairs, alike.collect())
    };
    let drawn = example
        .picture
        .iter()
        .flat_map(|row| drawn(row, &summed_up));
    let given = given().map(as_drawn);
    assert_eq!(
        sorted(drawn.collect()),
        sorted(given.collect()),
        "{example:?}"
    );
    assert_eq!(
        example.name.starts_with("At least"),
        threat.some_make_more,
        "{example:?}"
    );
    assert_eq!(example.makes, threat.makes.category);
    assert_eq!(example.makes, named_in(&example.name), "{example:?}");
    check_lines(&example.name, &example.reason);
}

/// Every line fits a plate in the window, and together they say "could" or "would".
fn check_lines(name: &str, lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    let said = lines.join(" ");
    assert!(
        said.contains("would") || said.contains("could"),
        "{name}: {said}"
    );
    assert!(!format!("{name} {said}").contains("others"), "{said}");
    let longest = lines.iter().map(|line| line.chars().count()).max();
    assert!(longest <= Some(38), "{lines:?}");
}

/// The plates of the next card are the examples that the game gives, in its order. Each draws the card
/// that the game names, with the suits struck that it leaves out, and a gold one with a "but" begins
/// that line with it.
fn check_next_card(help: &Help) {
    let [_, Side::NextCard(plates)] = words::sides(help) else {
        return;
    };
    let made = help.made_hand.as_ref().expect("a hand to improve");
    let given = made.next_cards.as_ref().expect("a card to come");
    if given.is_empty() {
        assert!(matches!(plates[..], [Plate::Plain(_)]), "{plates:?}");
        return;
    }
    assert_eq!(plates.len(), given.len());
    for (plate, given) in plates.iter().zip(given) {
        let (example, next) = match (plate, given) {
            (Plate::Rival(example), NextExample::Hurts(danger)) => {
                check_a_rivals(example, &danger.threat, None);
                assert!(!example.reason.is_empty(), "{example:?}");
                assert!(example.but.is_none(), "{example:?}");
                (example, &danger.next)
            }
            (Plate::Yours(example), NextExample::Helps(helps)) => {
                assert!(example.picture.is_empty(), "{example:?}");
                check_lines(&example.name, &example.reason);
                let everyone = example.reason.join(" ").contains("everyone could use it");
                assert_eq!(everyone, helps.everyone_can_use, "{example:?}");
                assert_eq!(example.makes, named_in(&example.name), "{example:?}");
                assert_eq!(helps.but.is_some(), example.but.is_some(), "{example:?}");
                if let Some(but) = &example.but {
                    assert!(but.said[0].starts_with("but "), "{example:?}");
                    assert!(but.said.len() <= 3, "{example:?}");
                    check_lines(&example.name, &but.said);
                    let named = named_by_a_but(&but.said.join(" "), &example.name);
                    assert_eq!(but.makes, named, "{example:?}");
                }
                (example, &helps.next)
            }
            other => panic!("another plate than the game's: {other:?}"),
        };
        assert!(example.reason.len() <= 3, "{example:?}");
        let left_out = match next.name {
            Unseen::Rank(_) => next.left_out.iter().map(|card| card.suit).collect(),
            _ => Vec::new(),
        };
        let to_come = ToCome::Next {
            shows: next.name,
            struck: left_out,
        };
        assert_eq!(example.to_come, to_come);
    }
}

fn as_drawn(holding: &Holding) -> String {
    match *holding {
        Holding::One(one) => format!("{:?}", [one]),
        Holding::Two(one, other) => two(one, other),
    }
}

/// Two cards of a rival's, whichever is named first.
fn two(one: Unseen, other: Unseen) -> String {
    let mut two = [format!("{one:?}"), format!("{other:?}")];
    two.sort_unstable();
    two.join(" and ")
}

/// Pairs that stand as one picture. Issue #216: "What the words say is true for every pair that a rival could
/// hold, also for one that makes more than the panel's name." Gives those of the plate that it stands for.
fn summed_up(way: &Way, pairs: &Pairs, on_the_plate: Vec<Rank>) -> Vec<String> {
    let from = match way.shows {
        WayShows::Alike(Some(Unseen::Rank(from))) => from,
        WayShows::Alike(None) => Rank::Two,
        _ => panic!("no pairs as one: {way:?}"),
    };
    let meant: Vec<bool> = pairs.range(from..).map(|(_, beats)| *beats).collect();
    assert!(meant.iter().all(|beats| *beats), "{way:?} of {pairs:?}");
    match &*way.says {
        "any pair" => assert_eq!(way.shows, WayShows::Alike(None)),
        "this pair" => assert_eq!(meant.len(), 1, "{way:?} of {pairs:?}"),
        says => {
            assert!(says.starts_with("a pair, ") && says.ends_with(" or higher"));
            assert!(meant.len() > 1, "{way:?} of {pairs:?}");
        }
    }
    let stands_for = on_the_plate.into_iter().filter(|it| *it >= from);
    let stands_for = stands_for.map(|it| two(Unseen::Rank(it), Unseen::Rank(it)));
    stands_for.collect()
}

/// Each holding that a row stands for. "The higher card lies first."
fn drawn(row: &Row, summed_up: &impl Fn(&Way) -> Vec<String>) -> Vec<String> {
    let each = |holdings: &[Holding]| -> Vec<String> {
        for holding in holdings {
            if let Holding::Two(Unseen::Rank(first), Unseen::Rank(second)) = holding {
                assert!(first >= second, "{holdings:?}");
            }
        }
        holdings.iter().map(as_drawn).collect()
    };
    match row {
        Row::Ways(ways) => {
            let shown = ways.iter().map(|way| match &way.shows {
                WayShows::Alike(_) => summed_up(way),
                WayShows::Each(holdings) => each(holdings),
                WayShows::AnyTwo(cards) => {
                    assert!(cards.len() >= 5, "{way:?}");
                    let pairs = cards.iter().enumerate();
                    let pairs = pairs.flat_map(|(place, one)| {
                        let below = cards[place + 1..].iter();
                        below.map(|other| two(*one, *other))
                    });
                    pairs.collect()
                }
            });
            shown.flatten().collect()
        }
        Row::Each(holdings) => each(holdings),
        Row::Beside(card, lines) => lines.concat().iter().map(|it| two(*card, *it)).collect(),
    }
}

/// The seats that a sentence names. "You" and "you" are the owner.
fn named(said: &str) -> Vec<Seat> {
    let words = said.split(|letter: char| !letter.is_alphabetic());
    let words: Vec<String> = words.map(str::to_lowercase).collect();
    let is_named = |name: &str| words.iter().any(|word| word == &name.to_lowercase());
    let seats = EVERYONE.into_iter().zip(NAMES);
    seats
        .filter(|(_, name)| is_named(name))
        .map(|(seat, _)| seat)
        .collect()
}

fn check(view: &View, what: &str, said: &str) {
    let at = view.moment;
    assert!(!said.trim().is_empty(), "{what} is empty at {at:?}");
    assert!(
        !said.contains("Seat "),
        "{what} has no name at {at:?}: {said}"
    );
    assert!(!said.contains("  "), "{what} has a gap at {at:?}: {said}");
    assert_eq!(said.matches('*').count() % 2, 0, "{what} at {at:?}: {said}");
}

/// What the last public event says names whom the game says it was about, and nobody else.
fn check_who(view: &View) {
    let Some(event) = view.history.last() else {
        return;
    };
    let said = plain(&words::happened(view, event));
    let about = match event {
        Event::Acted { seat, .. } | Event::ToppedUp { seat, .. } | Event::Rebought { seat, .. } => {
            vec![*seat]
        }
        Event::Returned(back) => vec![back.seat],
        Event::Showdown { private_cards } => private_cards.keys().copied().collect(),
        Event::PotAwarded(pot) => pot.awards.iter().map(|award| award.seat).collect(),
        // The big blind's sentence names whom the deal starts with too.
        Event::BlindPosted { seat, .. } => {
            assert!(named(&said).contains(seat), "{said}");
            return;
        }
        Event::Left { taken_away } => taken_away.keys().copied().collect(),
        Event::BoardDealt { .. } => Vec::new(),
    };
    let mut about = about;
    about.sort_unstable();
    assert_eq!(named(&said), about, "at {:?}: {said}", view.moment);
}

/// The headline adds up to every pot that was won, and names only winners. It isn't there before the last of
/// them has gone.
fn check_headline(view: &View) {
    let pots = view.history.iter().filter_map(|event| match event {
        Event::PotAwarded(pot) => Some(pot),
        _ => None,
    });
    let (mut amount, mut winners) = (0, Vec::new());
    for pot in pots {
        amount += pot.pot.amount;
        winners.extend(pot.awards.iter().map(|award| award.seat));
    }
    let lines = words::headline(view);
    if view.settlement.is_none() {
        assert_eq!(lines, Vec::<String>::new());
        return;
    }
    if winners.is_empty() {
        return;
    }
    winners.sort_unstable();
    winners.dedup();
    let numbers = lines.iter().flat_map(|line| line.split([' ', ':']));
    let said: u32 = numbers.filter_map(|it| it.parse::<u32>().ok()).sum();
    assert_eq!(said, amount, "{lines:?}");
    assert_eq!(named(&lines.join(" ")), winners, "{lines:?}");
}

#[test]
fn every_moment_of_many_shuffled_hands_has_its_words() {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for number in 0..12_u64 {
        let names = NAMES.map(str::to_owned);
        let seeds = (Seed::recorded(number), Seed::recorded(1000 * number));
        let mut evening = Evening::live(names, Seat::A, seeds.0, seeds.1);
        for hand in 1..=12_u32 {
            for turn in 0.. {
                let Some(decision) = view_of(&evening).decision else {
                    break;
                };
                let own = evening
                    .view(decision.seat)
                    .expect("whoever decides is seated");
                let turn = turn * 3 + number as usize + hand as usize * 5;
                let submission = Submission {
                    decision: decision.moment,
                    seat: decision.seat,
                    action: some_action(&own, turn),
                };
                evening.submit(submission).expect("a legal action");
            }
            let last = view_of(&evening).moment;
            for position in 0..=last.position {
                let moment = Moment { position, ..last };
                let view = evening.view_at(Seat::A, moment).expect("A stays");
                let help = Help::of(&view);
                for (what, said) in everything(&view, &help) {
                    check(&view, what, &said);
                    *seen.entry(what).or_default() += 1;
                }
                check_who(&view);
                check_headline(&view);
                check_plates(&view, &help);
                check_next_card(&help);
            }
            let settlement = view_of(&evening).settlement.expect("the hand is over");
            for pot in &settlement.pots {
                if pot.awards.len() > 1 {
                    *seen.entry("a split pot").or_default() += 1;
                }
                if matches!(pot.pot.name, PotName::Side(_)) {
                    *seen.entry("a side pot").or_default() += 1;
                }
            }
            for (seat, stack) in settlement.closing_stacks {
                // From the seventh hand on, one after another goes home, with chips or without.
                let goes_home =
                    seat != Seat::A && hand > 4 && (seat as u32 + hand).is_multiple_of(5);
                let (what, choice) = match stack {
                    _ if goes_home => ("a member who leaves", BetweenHands::Leave),
                    0 => ("a member at zero", BetweenHands::Rebuy),
                    1..=150 => ("a top-up", BetweenHands::TopUp),
                    _ => continue,
                };
                *seen.entry(what).or_default() += 1;
                let submission = SubmissionBetweenHands {
                    after_hand: hand,
                    seat,
                    choice,
                };
                evening
                    .submit_between_hands(submission)
                    .expect("they can do that between hands");
                if evening.is_over() {
                    break;
                }
                let view = view_of(&evening);
                for (what, said) in everything(&view, &Help::of(&view)) {
                    check(&view, what, &said);
                }
                check_who(&view);
                check_headline(&view);
            }
            if evening.is_over() {
                break;
            }
            let seed = Seed::recorded(1000 * number + u64::from(hand));
            evening.next_live_hand(seed).expect("everyone has chips");
        }
    }
    println!("{seen:#?}");
    let hoped_for = [
        "a member who leaves",
        "a top-up",
        "a member at zero",
        "a side pot",
        "a split pot",
        "between two hands",
        "title",
        "net",
        "folded when",
        "could beat",
        "the board could give",
        "the next card",
        "folded",
        "closed",
        "all-in",
        "pots",
        "headline",
    ];
    let missing = hoped_for.iter().filter(|what| !seen.contains_key(*what));
    assert_eq!(
        missing.collect::<Vec<_>>(),
        Vec::<&&str>::new(),
        "never came up"
    );
}
