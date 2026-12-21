//! The game's facts in plain language, as the window says them to the owner at seat A.
//!
//! Every sentence is made from a [`View`] or from [`Help`], which hold only what A may know at
//! the moment on show. Nothing here works out a rule: a price, a bound or a reason is the
//! game's. A number of chips stands between asterisks, such as `*30*`, and is drawn in gold.

use poker_unfolded::{
    Action, BestFive, BettingRound, Blind, Card, Category, Choice, Choices, ClosedBy, Cost, Event,
    HandName, Help, Holding, PlaceOnBoard, Pot, PotName, Rank, Refusal, Seat, Sizes, Standing,
    Suit, Unseen, View, Wager,
};
use staged_hand::{Next, Stopped, Why, YOU};

/// A sentence about one action, which opens with the action's name.
pub struct Said {
    pub action: &'static str,
    pub text: String,
}

// ---- What is happening ----

/// One entry of the public history.
pub fn happened(view: &View, event: &Event) -> String {
    match event {
        Event::BlindPosted {
            seat,
            blind: Blind::Small,
            amount,
        } => format!("{} the small blind, *{amount}*.", does(view, *seat, "post")),
        Event::BlindPosted {
            seat,
            blind: Blind::Big,
            amount,
        } => {
            // The cards are dealt with the second blind. The game says so in the views alone.
            let dealt = match view.small_blind {
                Some(first) => format!(
                    " Then two cards each, face down, one at a time clockwise from {}.",
                    who(view, first)
                ),
                None => String::new(),
            };
            let posts = does(view, *seat, "post");
            format!("{posts} the big blind, *{amount}*.{dealt}")
        }
        Event::Acted { seat, action, cost } => acted(view, *seat, *action, *cost),
        Event::BoardDealt { round, cards } => {
            format!(
                "One card is burned unseen. {}: {}.",
                capital(round_name(*round)),
                listed(cards)
            )
        }
        Event::Returned(back) => format!(
            "*{}* go back to {}, because nobody matched them.",
            back.amount,
            who(view, back.seat)
        ),
        Event::Showdown { private_cards } => {
            let shown = private_cards.iter();
            let shown: Vec<String> = shown
                .map(|(seat, cards)| format!("{} {}", does(view, *seat, "show"), listed(cards)))
                .collect();
            format!("{}.", shown.join(". "))
        }
        Event::PotAwarded(awarded) => {
            let from = pot_name(&awarded.pot);
            let awards = awarded.awards.iter();
            let awards: Vec<String> = awards
                .map(|award| {
                    format!(
                        "*{}* from {from} to {}",
                        award.amount,
                        who(view, award.seat)
                    )
                })
                .collect();
            format!("{}.", all_of(&awards))
        }
        Event::ToppedUp { seat, amount } | Event::Rebought { seat, amount } => {
            format!("{} *{amount}*.", does(view, *seat, "buy"))
        }
        Event::Left { taken_away } => {
            let left = taken_away.keys();
            let left: Vec<String> = left.map(|seat| does(view, *seat, "leave")).collect();
            format!("{}.", capital(&all_of(&left)))
        }
    }
}

fn acted(view: &View, seat: Seat, action: Action, cost: Cost) -> String {
    let did = match action {
        Action::Check => does(view, seat, "check"),
        Action::Call => format!("{} *{}*", does(view, seat, "call"), cost.to_add),
        Action::Bet { to } => format!("{} *{to}*", does(view, seat, "bet")),
        Action::Raise { to } => {
            let raises = does(view, seat, "raise");
            format!("{raises} to *{to}*, adding *{}*", cost.to_add)
        }
        Action::Fold => does(view, seat, "fold"),
    };
    let all_in = if cost.left == 0 && cost.to_add > 0 {
        ", all-in"
    } else {
        ""
    };
    format!("{did}{all_in}.")
}

/// Whose decision it is and what it answers, or what the hand waits for instead.
pub fn situation(view: &View, next: Next) -> String {
    let Some(decision) = view.decision else {
        return match next {
            Next::HandOver => "The hand is over.".to_owned(),
            _ if view.history.is_empty() => format!(
                "{} the button. The two blinds come first.",
                does(view, view.button, "have")
            ),
            _ if view.big_blind.is_none() => "The big blind comes next.".to_owned(),
            _ => "Betting is over for now.".to_owned(),
        };
    };
    let seat = decision.seat;
    if seat != YOU {
        let decides = does(view, seat, "decide");
        let first = !view
            .history
            .iter()
            .any(|event| matches!(event, Event::Acted { .. }));
        let nothing_to_add = view.target > 0 && view.members[&seat].commitment == view.target;
        return if first {
            format!("{decides} first, being next after the big blind.")
        } else if nothing_to_add {
            format!("{decides}, with nothing to add.")
        } else {
            format!("{decides}. {}", to_match(view, seat))
        };
    }
    to_match(view, seat)
}

/// The action that set the target, and what the member at `seat` has in against it.
fn to_match(view: &View, seat: Seat) -> String {
    let has = does(view, seat, "have");
    let own = view.members[&seat].commitment;
    let Some(setter) = view.target_set_by else {
        return "Nobody has bet in this round.".to_owned();
    };
    let target = view.target;
    let set = match (setter.by, setter.all_in) {
        (Wager::BigBlind, _) => format!(
            "{} big blind asks for *{target}*.",
            whose(view, setter.seat)
        ),
        (_, true) => format!("{} all-in to *{target}*.", does(view, setter.seat, "be")),
        (Wager::Bet, false) => format!("{} *{target}*.", does(view, setter.seat, "bet")),
        (Wager::Raise, false) => format!("{} to *{target}*.", does(view, setter.seat, "raise")),
    };
    format!("{} {has} *{own}* in.", capital(&set))
}

/// Why play cannot go on, and what has not happened because of it.
pub fn stopped(view: &View, stopped: Stopped) -> String {
    let name = who(view, stopped.seat);
    let why = match stopped.why {
        Why::NoResponse => format!("No response is prepared for {name} at this decision."),
        Why::Refused(action, refusal) => format!(
            "The response prepared for {name}, to {}, is not legal here: {}",
            match action {
                Action::Check => "check".to_owned(),
                Action::Call => "call".to_owned(),
                Action::Bet { to } => format!("bet *{to}*"),
                Action::Raise { to } => format!("raise to *{to}*"),
                Action::Fold => "fold".to_owned(),
            },
            refused(view, refusal)
        ),
    };
    format!(
        "Play stops here. {why} The decision stays with {name}. Nobody has acted for them, and \
         no chips have moved."
    )
}

/// What the pot is made of, by when the chips came in.
pub fn pot_sources(view: &View) -> String {
    let (earlier, now) = (view.pot.earlier_rounds, view.pot.this_round);
    let when = if view.round <= BettingRound::Flop {
        "before the flop"
    } else {
        "from earlier rounds"
    };
    match (earlier, now) {
        (0, 0) => "nothing in yet".to_owned(),
        (0, now) => format!("{now} this round"),
        (earlier, 0) => format!("{earlier} {when}"),
        (earlier, now) => format!("{earlier} {when} + {now} now"),
    }
}

/// The part of the pot that no rival has matched, which can still go back.
pub fn unmatched(view: &View) -> Option<String> {
    let unmatched = view.unmatched?;
    let whose = match unmatched.seat {
        YOU => "yours".to_owned(),
        seat => whose(view, seat),
    };
    Some(format!("{} of it {whose}, unmatched", unmatched.amount))
}

// ---- The owner's cards ----

/// The name of the made hand, or of the two private cards before there is one.
pub fn hand_name(help: &Help) -> String {
    match (&help.made_hand, &help.private_cards) {
        (Some(made), _) => capital(&called(&made.best_five.name())),
        (None, Some(own)) => {
            let [one, other] = own.cards.map(|card| singular(card.rank));
            if own.pair {
                format!("Pair of {}", plural(own.cards[0].rank))
            } else {
                format!("{} and {other}", capital(one))
            }
        }
        (None, None) => "No cards yet".to_owned(),
    }
}

/// One line under the name.
pub fn hand_line(help: &Help) -> String {
    if let Some(made) = &help.made_hand {
        let Some(matching) = made.matching_ranks.first() else {
            return match made.best_five.category {
                Category::HighCard => "no two cards match".to_owned(),
                straight_or_flush => category(straight_or_flush).1.to_owned(),
            };
        };
        return match (made.best_five.category, matching.place) {
            (_, _) if made.board_alone => "the board alone, so everyone has it",
            (Category::OnePair, PlaceOnBoard::Highest) => "the highest pair on this board",
            (_, PlaceOnBoard::Highest) => "no rank on the board is higher",
            (_, PlaceOnBoard::Above) => "above every rank on the board",
            (_, PlaceOnBoard::Lower) => "the board has a higher rank",
        }
        .to_owned();
    }
    let Some(own) = &help.private_cards else {
        return "both blinds are posted first".to_owned();
    };
    let suits = if own.one_suit {
        format!("both {}", suit(own.cards[0].suit))
    } else {
        "two suits".to_owned()
    };
    let pair = if own.pair {
        "already a pair"
    } else {
        "not a pair"
    };
    format!("{suits}, {pair}")
}

/// What the owner's cards are and make, for the Help sheet.
pub fn your_hand(help: &Help) -> String {
    let Some(own) = &help.private_cards else {
        return "Your two cards come once both blinds are posted.".to_owned();
    };
    let Some(made) = &help.made_hand else {
        let [one, _] = own.cards;
        let pair = if own.pair {
            format!("They are a pair of {}", plural(one.rank))
        } else {
            "They are not a pair".to_owned()
        };
        let suits = if own.one_suit {
            format!("both are {}", suit(one.suit))
        } else {
            "their suits differ".to_owned()
        };
        return format!(
            "You hold {}. {pair}, and {suits}. A hand is five cards, so you have no made \
             hand before the flop.",
            listed(&own.cards)
        );
    };
    let five = &made.best_five;
    let kickers = five.kickers().iter().map(|card| singular(card.rank));
    let kickers: Vec<String> = kickers.map(str::to_owned).collect();
    let mut text = format!("Your best five make {}.", with_article(&five.name()));
    if !kickers.is_empty() && kickers.len() < five.cards.len() {
        let others = if kickers.len() == 1 {
            "Your other card is"
        } else {
            "Your other cards are"
        };
        text += &format!(" {others} {}.", all_of(&kickers));
    }
    if !made.equally_good.is_empty() {
        text += " Another choice of five is exactly as good, because suits never break a tie.";
    }
    text
}

/// What the board could still do for the owner's cards, and a holding that beats them now. All
/// of it is possibility. None of it is left once no card is to come.
pub fn could_change(help: &Help) -> Option<String> {
    let own = help.private_cards.as_ref()?;
    let Some(made) = &help.made_hand else {
        let [one, other] = own.cards;
        let mut text = if own.pair {
            let again = singular(one.rank);
            format!("Another {again} on the board would give you three of a kind.")
        } else {
            let (one, other) = (a(singular(one.rank)), a(singular(other.rank)));
            format!(
                "{} or {other} on the board would give you a pair.",
                capital(&one)
            )
        };
        if own.one_suit {
            let more = suit(own.cards[0].suit);
            text += &format!(" Three more {more} would give you a flush.");
        }
        return Some(text);
    };
    let improvements = made.improved_by.as_ref()?;
    let mut sentences = Vec::new();
    let nearest = made.beaten_by.as_ref().and_then(|hands| hands.last());
    if let Some(rival) = nearest.and_then(|hand| hand.holdings.first()) {
        sentences.push(format!(
            "A rival holding {} would beat you now.",
            holding(rival)
        ));
    }
    let own_alone = improvements.iter().find(|better| !better.everyone_can_use);
    if let Some(better) = own_alone.or(improvements.first())
        && let Some(card) = better.cards.first()
    {
        let shared = if better.everyone_can_use {
            ", and everyone could use it"
        } else {
            ""
        };
        sentences.push(format!(
            "{} would give you {}{shared}.",
            capital(&unseen(card)),
            with_article(&better.makes)
        ));
    }
    Some(sentences.join(" "))
}

/// Where a card of the best five comes from.
pub fn source(help: &Help, card: Card) -> &'static str {
    let own = help.private_cards.as_ref();
    if own.is_some_and(|own| own.cards.contains(&card)) {
        "yours"
    } else {
        "board"
    }
}

// ---- The owner's choices ----

/// The situation in one sentence, and then every action with its cost or the reason it is
/// closed. `sizing` is the total that the owner has on show for a bet or a raise.
pub fn choices(view: &View, help: &Help, next: Next, sizing: Option<u32>) -> (String, Vec<Said>) {
    let Standing::InTheHand { choices } = &help.standing else {
        let you = &view.members[&YOU];
        let text = format!(
            "You have folded. You keep *{}*, and the *{}* you put in stays in the pot. You have \
             no more choices in this hand and can win no pot.",
            you.stack, you.contribution
        );
        return (text, Vec::new());
    };
    match choices {
        Some(choices) => (situation(view, next), each_choice(view, choices, sizing)),
        None => {
            let text = match next {
                Next::Stopped(why) => stopped(view, why),
                _ => format!(
                    "{} There is nothing for you to decide now.",
                    situation(view, next)
                ),
            };
            (text, Vec::new())
        }
    }
}

fn each_choice(view: &View, choices: &Choices, sizing: Option<u32>) -> Vec<Said> {
    let said = |action, text| Said { action, text };
    let not_open = |rule: &ClosedBy| format!("not open. {}", why_closed(view, *rule));
    let put_in = view.members[&YOU].contribution;
    let left_behind = if put_in > 0 {
        format!(" The *{put_in}* you put in stays in the pot.")
    } else {
        String::new()
    };
    let sizes = |offer: &Sizes| {
        let (least, most) = (offer.least, offer.most);
        let range = if least == most {
            format!("only to *{}*, your whole stack.", most.total)
        } else {
            format!(
                "to any total from *{}*, adding *{}*, up to *{}*, adding *{}*.",
                least.total, least.to_add, most.total, most.to_add
            )
        };
        let on_show = sizing.filter(|total| (least.total..=most.total).contains(total));
        match on_show {
            Some(total) => format!(
                "{range} At *{total}* you add *{}* and keep *{}*.",
                total - most.already_in,
                most.total - total
            ),
            None => range,
        }
    };
    vec![
        said(
            "Fold",
            format!("keep *{}*.{left_behind}", choices.fold.left),
        ),
        said(
            "Check",
            match &choices.check {
                Choice::Offered(cost) => format!("free. You keep *{}*.", cost.left),
                Choice::Closed(rule) => not_open(rule),
            },
        ),
        said(
            "Call",
            match &choices.call {
                Choice::Offered(call) => format!(
                    "add *{}*, for *{}* in this round. You keep *{}*.",
                    call.cost.to_add, call.cost.total, call.cost.left
                ),
                Choice::Closed(rule) => not_open(rule),
            },
        ),
        said(
            "Bet",
            match &choices.bet {
                Choice::Offered(offer) => sizes(offer),
                Choice::Closed(rule) => not_open(rule),
            },
        ),
        said(
            "Raise",
            match &choices.raise {
                Choice::Offered(offer) => sizes(offer),
                Choice::Closed(rule) => not_open(rule),
            },
        ),
    ]
}

/// The rule that closes an action, with its numbers.
pub fn why_closed(view: &View, rule: ClosedBy) -> String {
    match rule {
        ClosedBy::TargetToMatch { target, already_in } => {
            format!("There are *{target}* to match, and you have *{already_in}* in.")
        }
        ClosedBy::RoundAlreadyOpen { target } => match view.target_set_by {
            Some(setter) if setter.by == Wager::BigBlind => {
                format!("The big blind already asks for *{target}*, so more is a raise.")
            }
            _ => format!("There is already a bet of *{target}*, so more is a raise."),
        },
        ClosedBy::NothingToCall { target: 0 } => "Nobody has bet in this round.".to_owned(),
        ClosedBy::NothingToCall { target } => format!("You have matched the *{target}*."),
        ClosedBy::NothingToRaise => "Nobody has bet in this round.".to_owned(),
        ClosedBy::StackWithinTarget {
            whole_stack_to,
            target,
        } => format!("All your chips make *{whole_stack_to}*, not more than *{target}*."),
        ClosedBy::NoRivalCanRespond => "Every rival still in the hand is all-in.".to_owned(),
        ClosedBy::NotReopened {
            risen_by,
            full_increment,
        } => format!(
            "It rose by only *{risen_by}* since you acted, and a full raise adds at least \
             *{full_increment}*."
        ),
    }
}

/// Why the game refused what the owner submitted.
pub fn refused(view: &View, refusal: Refusal) -> String {
    match refusal {
        Refusal::NotThePendingDecision => "That decision is already made.".to_owned(),
        Refusal::NotThisMembersDecision { deciding } => {
            format!("{}.", does(view, deciding, "decide"))
        }
        Refusal::ClosedAction(rule) => why_closed(view, rule),
        Refusal::BelowTheLeast { least } => format!("The least here is *{least}*."),
        Refusal::AboveTheStack { most } => format!("All your chips make *{most}*."),
        Refusal::BetweenHands
        | Refusal::ClosedBetweenHands(_)
        | Refusal::HandBeingPlayed
        | Refusal::NotTheLastHand { .. }
        | Refusal::NotAtTheTable
        | Refusal::EveningOver => "The hand is not waiting for that.".to_owned(),
    }
}

// ---- The order of hands ----

/// A category's name and what makes it.
pub fn category(category: Category) -> (&'static str, &'static str) {
    match category {
        Category::StraightFlush => ("Straight flush", "five ranks in a row, all one suit"),
        Category::FourOfAKind => ("Four of a kind", "four cards of one rank"),
        Category::FullHouse => ("Full house", "three of one rank and two of another"),
        Category::Flush => ("Flush", "five cards of one suit"),
        Category::Straight => ("Straight", "five ranks in a row"),
        Category::ThreeOfAKind => ("Three of a kind", "three cards of one rank"),
        Category::TwoPair => ("Two pair", "two cards of one rank, twice"),
        Category::OnePair => ("Pair", "two cards of one rank"),
        Category::HighCard => ("High card", "none of these: the highest card decides"),
    }
}

// ---- Parts of sentences ----

/// The member's name, or "you".
fn who(view: &View, seat: Seat) -> String {
    match seat {
        YOU => "you".to_owned(),
        _ => name(view, seat),
    }
}

/// The member's name as their plate gives it.
pub fn name(view: &View, seat: Seat) -> String {
    let member = view.members.get(&seat).or(view.departed.get(&seat));
    member.map_or_else(|| format!("Seat {seat:?}"), |member| member.name.clone())
}

fn whose(view: &View, seat: Seat) -> String {
    match seat {
        YOU => "your".to_owned(),
        _ => format!("{}'s", name(view, seat)).replace('\'', "\u{2019}"),
    }
}

/// "You call", "Bram calls".
fn does(view: &View, seat: Seat, verb: &str) -> String {
    let verb = match (seat, verb) {
        (YOU, "be") => "are".to_owned(),
        (YOU, _) => verb.to_owned(),
        (_, "be") => "is".to_owned(),
        (_, "have") => "has".to_owned(),
        _ => format!("{verb}s"),
    };
    format!("{} {verb}", capital(&who(view, seat)))
}

fn pot_name(pot: &Pot) -> String {
    match pot.name {
        PotName::Main => "the main pot".to_owned(),
        PotName::Side(number) => format!("side pot {number}"),
    }
}

fn round_name(round: BettingRound) -> &'static str {
    match round {
        BettingRound::BeforeTheFlop => "before the flop",
        BettingRound::Flop => "the flop",
        BettingRound::Turn => "the turn",
        BettingRound::River => "the river",
    }
}

fn listed(cards: &[Card]) -> String {
    let named = cards.iter().map(|card| {
        let (rank, suit) = (singular(card.rank), suit(card.suit));
        format!("{rank} of {suit}")
    });
    all_of(&named.collect::<Vec<_>>())
}

fn holding(holding: &Holding) -> String {
    match holding {
        Holding::One(one) => unseen(one),
        Holding::Two(one, other) if one == other => match one {
            Unseen::Rank(rank) => format!("two {}", plural(*rank)),
            Unseen::Suit(of) => format!("two {}", suit(*of)),
            Unseen::Card(_) => unseen(one),
        },
        Holding::Two(one, other) => format!("{} and {}", unseen(one), unseen(other)),
    }
}

fn unseen(card: &Unseen) -> String {
    match card {
        Unseen::Rank(rank) => a(singular(*rank)),
        Unseen::Suit(of) => format!("one of the {}", suit(*of)),
        Unseen::Card(card) => format!("the {}", listed(&[*card])),
    }
}

/// A made hand's name as a title: "pair of aces".
fn called(name: &HandName) -> String {
    let ranks = &name.ranks;
    match name.category {
        Category::StraightFlush => format!("{}-high straight flush", singular(ranks[0])),
        Category::FourOfAKind => format!("four {}", plural(ranks[0])),
        Category::FullHouse => format!("full house, {} and {}", plural(ranks[0]), plural(ranks[1])),
        Category::Flush => format!("{}-high flush", singular(ranks[0])),
        Category::Straight => format!("{}-high straight", singular(ranks[0])),
        Category::ThreeOfAKind => format!("three {}", plural(ranks[0])),
        Category::TwoPair => format!("two pair, {} and {}", plural(ranks[0]), plural(ranks[1])),
        Category::OnePair => format!("pair of {}", plural(ranks[0])),
        Category::HighCard => format!("{} high", singular(ranks[0])),
    }
}

/// The same inside a sentence: "a pair of aces".
fn with_article(name: &HandName) -> String {
    match name.category {
        Category::FourOfAKind | Category::ThreeOfAKind | Category::TwoPair | Category::HighCard => {
            called(name)
        }
        _ => a(&called(name)),
    }
}

/// How many cards of the best five make its category, counted from the first. The rest are
/// kickers.
pub fn making(five: &BestFive) -> usize {
    match five.category {
        Category::HighCard => 0,
        _ => five.cards.len() - five.kickers().len(),
    }
}

fn singular(rank: Rank) -> &'static str {
    match rank {
        Rank::Two => "two",
        Rank::Three => "three",
        Rank::Four => "four",
        Rank::Five => "five",
        Rank::Six => "six",
        Rank::Seven => "seven",
        Rank::Eight => "eight",
        Rank::Nine => "nine",
        Rank::Ten => "ten",
        Rank::Jack => "jack",
        Rank::Queen => "queen",
        Rank::King => "king",
        Rank::Ace => "ace",
    }
}

fn plural(rank: Rank) -> String {
    match rank {
        Rank::Six => "sixes".to_owned(),
        _ => format!("{}s", singular(rank)),
    }
}

fn suit(suit: Suit) -> &'static str {
    match suit {
        Suit::Clubs => "clubs",
        Suit::Diamonds => "diamonds",
        Suit::Hearts => "hearts",
        Suit::Spades => "spades",
    }
}

fn a(noun: &str) -> String {
    let an = noun.starts_with(['a', 'e']);
    format!("{} {noun}", if an { "an" } else { "a" })
}

fn capital(text: &str) -> String {
    let mut characters = text.chars();
    match characters.next() {
        Some(first) => first.to_uppercase().chain(characters).collect(),
        None => String::new(),
    }
}

/// "one", "one and two", "one, two and three".
fn all_of(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [only] => only.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}
