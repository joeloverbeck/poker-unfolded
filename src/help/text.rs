//! Help as plain text. Every sentence is made from the facts in [`Help`] and from nothing else.
//! A client is free to word the same facts in its own way.

use std::fmt::{self, Display, Formatter};

use crate::best_five::{BestFive, Category, Difference, HandName};
use crate::cards::{Card, Rank, Suit};
use crate::decision::{Call, Choice, Choices, ClosedBy, Cost, Sizes};
use crate::pots::{Pot, PotName};
use crate::settlement::{Award, AwardReason, AwardedPot, Comparison};
use crate::table::{BettingRound, Chips, Seat};
use crate::view::{TargetSetter, Wager};

use super::{
    Ahead, Change, Compared, Help, Holding, Improvement, MadeHand, MatchingRank, OrderOfHands,
    Part, PlaceOnBoard, PrivateCard, PrivateCards, RivalHand, ShownRival, Standing, Unseen,
};

/// The help as sentences and short lists, one fact after another.
impl Display for Help {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match (&self.private_cards, &self.made_hand) {
            (None, _) => writeln!(f, "Your private cards are not dealt yet.")?,
            (Some(own), None) => writeln!(f, "{own} Your best five starts on the flop.")?,
            (Some(own), Some(made)) => {
                let (own, board) = (listed(&own.cards), listed(&self.board));
                writeln!(f, "Your private cards are {own}. The board is {board}.")?;
                write!(f, "{made}")?;
            }
        }
        for returned in &self.returns {
            let (amount, owner) = (returned.amount, self.who(returned.seat));
            writeln!(
                f,
                "{amount} went back to {owner}, because nobody matched it. That is a return, not an award."
            )?;
        }
        for shown in &self.shown {
            writeln!(f, "{}", self.shown_cards(shown))?;
        }
        for awarded in &self.awarded {
            writeln!(f, "{}", self.award(awarded))?;
        }
        self.costs(f)?;
        writeln!(f, "{}", self.order_of_hands)
    }
}

impl Help {
    /// The pot and the member's choices, or the stacks once every chip is out of the middle.
    fn costs(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.pot.total() == 0 {
            let stacks = self.stacks.iter();
            let stacks: Vec<String> = stacks
                .map(|(seat, chips)| format!("{} {chips}", self.has(*seat)))
                .collect();
            return writeln!(f, "Now {}.", all_of(&stacks));
        }
        let (earlier, now) = (self.pot.earlier_rounds, self.pot.this_round);
        write!(f, "The pot is {}", self.pot.total())?;
        if earlier > 0 && now > 0 {
            write!(
                f,
                ": {earlier} from earlier betting rounds and {now} from this one"
            )?;
        }
        write!(f, ".")?;
        if let Some(setter) = &self.answering {
            write!(f, " {}", self.target_set_by(setter))?;
        }
        let stack = self.stacks[&self.seat];
        let in_already = or_nothing(self.commitment);
        writeln!(
            f,
            " You have {in_already} in for this betting round, and your stack is {stack}."
        )?;
        match &self.standing {
            Standing::Folded => writeln!(
                f,
                "You have folded. You have no more choices in this hand and can win no pot."
            ),
            Standing::InTheHand { choices: None } => {
                writeln!(f, "There is nothing for you to decide now.")
            }
            Standing::InTheHand {
                choices: Some(choices),
            } => self.choices(choices, f),
        }
    }

    fn choices(&self, choices: &Choices, f: &mut Formatter<'_>) -> fmt::Result {
        let mut open = Vec::new();
        let mut closed = Vec::new();
        match &choices.check {
            Choice::Offered(cost) => open.push(format!("Check: {}.", spent(cost))),
            Choice::Closed(rule) => closed.push(("Check", rule)),
        }
        match &choices.bet {
            Choice::Offered(sizes) => open.push(format!("Bet: {}.", from_to(sizes))),
            Choice::Closed(rule) => closed.push(("Bet", rule)),
        }
        match &choices.call {
            Choice::Offered(call) => open.push(format!("Call: {}.", self.call(call))),
            Choice::Closed(rule) => closed.push(("Call", rule)),
        }
        match &choices.raise {
            Choice::Offered(sizes) => open.push(format!("Raise: {}.", from_to(sizes))),
            Choice::Closed(rule) => closed.push(("Raise", rule)),
        }
        let fold = spent(&choices.fold);
        open.push(format!("Fold: {fold}. That gives up every pot."));

        writeln!(f, "It is your decision. You can choose one of these:")?;
        for line in open {
            writeln!(f, "- {line}")?;
        }
        writeln!(f, "The rules close these to you now:")?;
        for (action, rule) in closed {
            writeln!(f, "- {action}: {}.", why_closed(rule))?;
        }
        Ok(())
    }

    fn call(&self, call: &Call) -> String {
        let mut text = spent(&call.cost);
        if let Some(whole_stack) = &call.whole_stack {
            let pots: Vec<String> = whole_stack.can_win.iter().map(pot).collect();
            text += &format!(". You could win {}", all_of(&pots));
            let adding = whole_stack.can_still_add.iter();
            let adding: Vec<String> = adding.map(|seat| self.who(*seat)).collect();
            if !adding.is_empty() {
                text += &format!(", and more if {} puts in chips", one_of(&adding));
            }
            if let Some(returned) = whole_stack.returned {
                let (amount, owner) = (returned.amount, self.who(returned.seat));
                text += &format!(", and {amount} would go back to {owner}");
            }
        }
        text
    }

    fn target_set_by(&self, setter: &TargetSetter) -> String {
        let (who, total) = (capital(&self.who(setter.seat)), setter.total);
        let did = match setter.by {
            Wager::BigBlind => format!("posted {total} as the big blind"),
            Wager::Bet => format!("bet {total}"),
            Wager::Raise => format!("raised to {total}"),
        };
        let all_in = match (setter.all_in, setter.seat == self.seat) {
            (false, _) => "",
            (true, true) => " and are all-in",
            (true, false) => " and is all-in",
        };
        format!("{who} {did}{all_in}.")
    }

    /// A rival's cards and best five, and the last earlier board on which someone else was ahead.
    fn shown_cards(&self, shown: &ShownRival) -> String {
        let who = capital(&self.who(shown.seat));
        let mut text = format!("{who} showed {}.", listed(&shown.private_cards));
        let Some((last, earlier)) = shown.boards.split_last() else {
            return text;
        };
        let (name, cards) = (called(&last.theirs.name()), listed(&last.theirs.cards));
        text += &format!(" Their best five make {name}: {cards}.");
        let leader = |compared: &Compared| compared.ahead.map(|ahead| ahead.seat);
        let mut earlier = earlier.iter().rev().filter(|c| leader(c) != leader(last));
        if let Some((compared, ahead)) = earlier.find_map(|c| Some((c, c.ahead?))) {
            let Ahead { seat, by } = ahead;
            let (ahead, behind, five) = if seat == self.seat {
                (self.whose(self.seat), "their", &compared.own)
            } else {
                ("their".to_owned(), "your", &compared.theirs)
            };
            let when = match compared.round {
                BettingRound::BeforeTheFlop => "Before the flop",
                BettingRound::Flop => "On the flop",
                BettingRound::Turn => "On the turn",
                BettingRound::River => "On the river",
            };
            let (beats, beaten) = decided(&by, five, &ahead, behind);
            text += &format!(" {when} {ahead} best five were ahead: {beats} {beaten}.");
        }
        text
    }

    /// One pot: who paid into it, who could win it, and who was awarded what and why.
    fn award(&self, awarded: &AwardedPot) -> String {
        let AwardedPot { pot: it, awards } = awarded;
        let paid = it.contributions.iter();
        let paid: Vec<String> = paid
            .map(|(seat, chips)| format!("{} put in {chips}", self.who(*seat)))
            .collect();
        let eligible: Vec<String> = it.eligible.iter().map(|seat| self.who(*seat)).collect();
        let gets: Vec<String> = awards.iter().map(|award| self.gets(award)).collect();
        let why = match &awards[0].reason {
            AwardReason::EveryoneElseFolded => {
                "Everyone else folded, so no cards were compared".to_owned()
            }
            AwardReason::NoOtherEligible => "Nobody else could win it".to_owned(),
            AwardReason::StrongestBestFive { best_five, against } => {
                self.compared(awards, best_five, against)
            }
        };
        format!(
            "{}: {}. {} could win it. {why}. {}.",
            capital(&pot(it)),
            all_of(&paid),
            capital(&all_of(&eligible)),
            capital(&all_of(&gets)),
        )
    }

    fn gets(&self, award: &Award) -> String {
        let are = if award.seat == self.seat { "are" } else { "is" };
        format!("{} {are} awarded {}", self.who(award.seat), award.amount)
    }

    /// Why the best five of a pot's first winner is the strongest, rival by rival.
    fn compared(&self, awards: &[Award], best: &BestFive, against: &[Comparison]) -> String {
        let winner = self.whose(awards[0].seat);
        let mut reasons = Vec::new();
        if awards.len() > 1 {
            let tied: Vec<String> = awards.iter().map(|award| self.who(award.seat)).collect();
            let ranks = best.cards.iter().map(|card| singular(card.rank));
            let ranks: Vec<String> = ranks.map(str::to_owned).collect();
            reasons.push(format!(
                "{} tie on all five: {}",
                all_of(&tied),
                all_of(&ranks)
            ));
        }
        let differences = against.iter().filter_map(|rival| {
            let theirs = self.whose(rival.rival);
            Some(decided(&rival.first_difference?, best, &winner, &theirs))
        });
        let differences: Vec<(String, String)> = differences.collect();
        for alike in differences.chunk_by(|a, b| a.0 == b.0) {
            let beaten: Vec<String> = alike.iter().map(|(_, beaten)| beaten.clone()).collect();
            reasons.push(format!("{} {}", alike[0].0, all_of(&beaten)));
        }
        capital(&reasons.join(". "))
    }

    fn who(&self, seat: Seat) -> String {
        if seat == self.seat {
            "you".to_owned()
        } else {
            self.names[&seat].clone()
        }
    }

    fn whose(&self, seat: Seat) -> String {
        if seat == self.seat {
            "your".to_owned()
        } else {
            format!("{}'s", self.names[&seat])
        }
    }

    fn has(&self, seat: Seat) -> String {
        let have = if seat == self.seat { "have" } else { "has" };
        format!("{} {have}", self.who(seat))
    }
}

impl Display for PrivateCards {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let [one, other] = self.cards;
        let suits = if self.one_suit {
            format!("both {}s", suit(one.suit))
        } else {
            "of two suits".to_owned()
        };
        write!(f, "Your private cards are {}: ", listed(&self.cards))?;
        if self.pair {
            write!(f, "a pair of {}, {suits}.", plural(one.rank))
        } else {
            let (one, other) = (a(singular(one.rank)), a(singular(other.rank)));
            write!(f, "{one} and {other}, {suits}. They are not a pair.")
        }
    }
}

/// Everything help says about the cards on the board. It holds no number.
impl Display for MadeHand {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let name = self.best_five.name();
        let cards = listed(&self.best_five.cards);
        write!(f, "Your best five make {}: {cards}.", called(&name))?;
        for five in &self.equally_good {
            write!(f, " Just as good: {}.", listed(&five.cards))?;
        }
        write!(f, " {}", private_parts(&self.private_cards))?;
        if self.board_alone {
            write!(
                f,
                " The board alone makes this hand, so everyone can use it."
            )?;
        }
        writeln!(f)?;

        let mut standing: Vec<String> = self
            .matching_ranks
            .iter()
            .map(|matching| on_this_board(matching, name.category))
            .collect();
        let kickers = self.best_five.kickers().iter();
        let kickers: Vec<String> = kickers
            .map(|card| format!("the {}", singular(card.rank)))
            .collect();
        match kickers.len() {
            0 => {}
            1 => standing.push(format!("The kicker is {}.", kickers[0])),
            _ => standing.push(format!("The kickers are {}.", all_of(&kickers))),
        }
        if !standing.is_empty() {
            writeln!(f, "{}", standing.join(" "))?;
        }

        if let Some(change) = &self.change {
            writeln!(f, "{}", self.changed(change))?;
        }
        match self.improved_by.as_deref() {
            None => {}
            Some([]) => writeln!(f, "No card still to come can improve it.")?,
            Some(improvements) => {
                writeln!(
                    f,
                    "A card still to come could improve it. If one of these came next, you would have at least:"
                )?;
                for better in improvements {
                    writeln!(f, "- {}", improvement(better, &self.best_five))?;
                }
            }
        }
        match self.beaten_by.as_deref() {
            None => {}
            Some([]) => writeln!(f, "No cards a rival could have would beat it.")?,
            Some(hands) => {
                writeln!(
                    f,
                    "A rival could have cards that beat it. Nobody has shown any, so these are possibilities:"
                )?;
                for same_category in hands.chunk_by(|a, b| a.makes.category == b.makes.category) {
                    writeln!(f, "- {}", rival_hands(same_category, name.category))?;
                }
            }
        }
        Ok(())
    }
}

impl MadeHand {
    fn changed(&self, change: &Change) -> String {
        let plays = |card: &Card| self.best_five.cards.contains(card);
        let effect = if change.came_in.is_empty() {
            "It changed nothing in your best five.".to_owned()
        } else if !change.came_in.iter().any(plays) {
            "It could play in place of a card of its rank, and makes your best five no stronger."
                .to_owned()
        } else if change.dropped_out.is_empty() {
            format!("{} came into your best five.", each(&change.came_in))
        } else {
            let (came_in, dropped_out) = (each(&change.came_in), each(&change.dropped_out));
            format!("{came_in} came into your best five and {dropped_out} dropped out.")
        };
        let now = category(self.best_five.category);
        let category = match change.category_before {
            None => format!("The category is still {now}."),
            Some(before) => format!("The category rose from {} to {now}.", category(before)),
        };
        format!(
            "The latest card is {}. {effect} {category}",
            card(&change.latest)
        )
    }
}

impl Display for OrderOfHands {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let named = self.strongest_first.map(|this| {
            let mark = if self.current == Some(this) {
                " (yours)"
            } else {
                ""
            };
            format!("{}{mark}", category(this))
        });
        let order = named.join(", ");
        write!(f, "The order of hands, strongest first: {order}.")
    }
}

fn private_parts(own: &[PrivateCard; 2]) -> String {
    let [one, other] = own;
    match (one.part, other.part) {
        (Part::Plays, Part::Plays) => "Both your private cards play.".to_owned(),
        (Part::SitsOut, Part::SitsOut) => "Both your private cards sit out.".to_owned(),
        _ => {
            let parts = own.map(|own| {
                let part = match own.part {
                    Part::Plays => "plays",
                    Part::SitsOut => "sits out",
                    Part::Interchangeable => "can play, or another card of its rank instead",
                };
                format!("your {} {part}", card(&own.card))
            });
            format!("{}.", capital(&all_of(&parts)))
        }
    }
}

fn on_this_board(matching: &MatchingRank, category: Category) -> String {
    let ranks = plural(matching.rank);
    let mut text = match matching.place {
        PlaceOnBoard::Highest if category == Category::OnePair => {
            format!("The {ranks} are the highest pair of the board's ranks.")
        }
        PlaceOnBoard::Highest => format!("No rank on the board is above the {ranks}."),
        PlaceOnBoard::Above => format!("The {ranks} are above every rank on the board."),
        PlaceOnBoard::Lower => format!("The board has a rank above the {ranks}."),
    };
    if matching.shared {
        text += &format!(" The {ranks} lie on the board, so everyone can use them.");
    }
    text
}

fn improvement(better: &Improvement, now: &BestFive) -> String {
    let cards: Vec<String> = better.cards.iter().map(unseen).collect();
    let cards = capital(&one_of(&cards));
    let mut makes = called(&better.makes);
    if better.makes == now.name() {
        let how = if now.kickers().is_empty() {
            "but stronger"
        } else {
            "with a higher kicker"
        };
        makes = format!("still {makes}, {how}");
    }
    let everyone = if better.everyone_can_use {
        " Everyone could use it."
    } else {
        ""
    };
    format!("{cards}: {makes}.{everyone}")
}

/// The holdings that make one category. Those that share their first card are told together.
fn rival_hands(hands: &[RivalHand], own: Category) -> String {
    let made = hands[0].makes.category;
    let holdings: Vec<&Holding> = hands.iter().flat_map(|hand| &hand.holdings).collect();
    let first = |holding: &Holding| match holding {
        Holding::Two(one, other) if one != other => Some(*one),
        _ => None,
    };
    let second = |holding: &&Holding| match holding {
        Holding::Two(_, other) | Holding::One(other) => unseen(other),
    };
    let alike = holdings.chunk_by(|a, b| first(a).is_some() && first(a) == first(b));
    let told: Vec<String> = alike
        .map(|alike| match alike[0] {
            Holding::One(one) => format!("{} with any other card", unseen(one)),
            Holding::Two(one, other) if one == other => two_of(one),
            Holding::Two(one, _) => {
                let others: Vec<String> = alike.iter().map(second).collect();
                format!("{} with {}", unseen(one), one_of(&others))
            }
        })
        .collect();

    let enough_alone = holdings.iter().any(|h| matches!(h, Holding::One(_)));
    let mut label = match hands {
        [only] => called(&only.makes),
        _ if enough_alone && category_is_one_thing(made) => a(category(made)),
        _ => category(made).to_owned(),
    };
    if enough_alone {
        label = format!("at least {label}");
    }
    if made == own {
        label += ", stronger than yours";
    }
    format!("{}: {}.", capital(&label), told.join("; "))
}

/// What decides for the best five `best` of `whose` over a rival's: what beats, and what is
/// beaten.
fn decided(
    difference: &Difference,
    best: &BestFive,
    whose: &str,
    rivals: &str,
) -> (String, String) {
    match difference {
        Difference::Category { stronger, weaker } => {
            let (stronger, weaker) = (category(*stronger), category(*weaker));
            (
                format!("{whose} {stronger} beats"),
                format!("{rivals} {weaker}"),
            )
        }
        Difference::Rank {
            position,
            stronger,
            weaker,
        } => {
            let several =
                |rank: Rank| best.cards.iter().filter(|card| card.rank == rank).count() > 1;
            let noun = |rank: Rank, several: bool| match several {
                true => plural(rank),
                false => singular(rank).to_owned(),
            };
            let mut equal: Vec<Rank> = best.cards[..*position].iter().map(|c| c.rank).collect();
            equal.dedup();
            let equal = equal.into_iter();
            let equal: Vec<String> = equal
                .map(|rank| format!("the {}", noun(rank, several(rank))))
                .collect();
            let after = match equal.is_empty() {
                true => String::new(),
                false => format!("after {}, ", all_of(&equal)),
            };
            let several = several(*stronger);
            let beat = if several { "beat" } else { "beats" };
            (
                format!("{after}{whose} {} {beat}", noun(*stronger, several)),
                format!("{rivals} {}", noun(*weaker, several)),
            )
        }
    }
}

fn why_closed(rule: &ClosedBy) -> String {
    match rule {
        ClosedBy::TargetToMatch { target, already_in } => {
            format!(
                "the target is {target} and you have {} in",
                or_nothing(*already_in)
            )
        }
        ClosedBy::RoundAlreadyOpen { target } => {
            format!("this betting round already has a target of {target}")
        }
        ClosedBy::NothingToCall { target: 0 } | ClosedBy::NothingToRaise => {
            "nobody has bet in this betting round".to_owned()
        }
        ClosedBy::NothingToCall { target } => format!("you already match the target of {target}"),
        ClosedBy::StackWithinTarget {
            whole_stack_to,
            target,
        } => format!(
            "your whole stack makes a total of {whole_stack_to}, which is not above the target of {target}"
        ),
        ClosedBy::NoRivalCanRespond => {
            "every rival still in the hand is all-in and could not answer".to_owned()
        }
        ClosedBy::NotReopened {
            risen_by,
            full_increment,
        } => format!(
            "since you last acted the target has gone up by {risen_by}, and it takes {full_increment} to let you raise again"
        ),
    }
}

fn or_nothing(chips: Chips) -> String {
    match chips {
        0 => "nothing".to_owned(),
        _ => chips.to_string(),
    }
}

fn spent(cost: &Cost) -> String {
    let Cost {
        to_add,
        total,
        left,
        ..
    } = cost;
    match (to_add, left) {
        (0, _) => format!("add nothing and keep {left}"),
        (_, 0) => {
            format!("add {to_add}, your whole stack, which makes {total} for this betting round")
        }
        _ => format!("add {to_add}, which makes {total} for this betting round, and keep {left}"),
    }
}

fn from_to(sizes: &Sizes) -> String {
    let Sizes { least, most } = sizes;
    if least == most {
        let (to_add, total) = (most.to_add, most.total);
        return format!(
            "only with your whole stack, which adds {to_add} and makes {total} for this betting round"
        );
    }
    format!(
        "any total from {} (add {}, keep {}) to {} (add {}, your whole stack)",
        least.total, least.to_add, least.left, most.total, most.to_add
    )
}

fn pot(pot: &Pot) -> String {
    let name = match pot.name {
        PotName::Main => "the main pot".to_owned(),
        PotName::Side(1) => "the side pot".to_owned(),
        PotName::Side(place) => format!("side pot {place}"),
    };
    format!("{name} of {}", pot.amount)
}

fn called(name: &HandName) -> String {
    let first = name.ranks[0];
    let high = a(&format!("{}-high", singular(first)));
    match (name.category, &name.ranks[..]) {
        (Category::OnePair, _) => format!("a pair of {}", plural(first)),
        (Category::ThreeOfAKind, _) => format!("three {}", plural(first)),
        (Category::FourOfAKind, _) => format!("four {}", plural(first)),
        (Category::HighCard, _) => format!("{} high", singular(first)),
        (Category::Straight | Category::Flush | Category::StraightFlush, _) => {
            format!("{high} {}", category(name.category))
        }
        (Category::TwoPair, [higher, lower]) => {
            format!("two pair, {} and {}", plural(*higher), plural(*lower))
        }
        (Category::FullHouse, [three, pair]) => {
            format!(
                "a full house, three {} and two {}",
                plural(*three),
                plural(*pair)
            )
        }
        (Category::TwoPair | Category::FullHouse, _) => unreachable!("two ranks name these"),
    }
}

/// Whether the category is called "a flush" and not just "one pair".
fn category_is_one_thing(category: Category) -> bool {
    matches!(
        category,
        Category::Straight | Category::Flush | Category::FullHouse | Category::StraightFlush
    )
}

fn category(category: Category) -> &'static str {
    match category {
        Category::HighCard => "high card",
        Category::OnePair => "one pair",
        Category::TwoPair => "two pair",
        Category::ThreeOfAKind => "three of a kind",
        Category::Straight => "straight",
        Category::Flush => "flush",
        Category::FullHouse => "full house",
        Category::FourOfAKind => "four of a kind",
        Category::StraightFlush => "straight flush",
    }
}

fn unseen(name: &Unseen) -> String {
    match name {
        Unseen::Rank(rank) => a(singular(*rank)),
        Unseen::Suit(this) => a(suit(*this)),
        Unseen::Card(this) => format!("the {}", card(this)),
    }
}

fn two_of(name: &Unseen) -> String {
    match name {
        Unseen::Rank(rank) => format!("two {}", plural(*rank)),
        Unseen::Suit(this) => format!("two {}s", suit(*this)),
        Unseen::Card(this) => card(this),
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
        Suit::Clubs => "club",
        Suit::Diamonds => "diamond",
        Suit::Hearts => "heart",
        Suit::Spades => "spade",
    }
}

fn card(card: &Card) -> String {
    let rank = match card.rank {
        Rank::Ace => "A",
        Rank::King => "K",
        Rank::Queen => "Q",
        Rank::Jack => "J",
        Rank::Ten => "10",
        Rank::Nine => "9",
        Rank::Eight => "8",
        Rank::Seven => "7",
        Rank::Six => "6",
        Rank::Five => "5",
        Rank::Four => "4",
        Rank::Three => "3",
        Rank::Two => "2",
    };
    let suit = match card.suit {
        Suit::Clubs => '♣',
        Suit::Diamonds => '♦',
        Suit::Hearts => '♥',
        Suit::Spades => '♠',
    };
    format!("{rank}{suit}")
}

/// The cards side by side, as they lie on the table.
fn listed(cards: &[Card]) -> String {
    let cards: Vec<String> = cards.iter().map(card).collect();
    cards.join(" ")
}

/// The cards within a sentence.
fn each(cards: &[Card]) -> String {
    let cards: Vec<String> = cards.iter().map(card).collect();
    all_of(&cards)
}

fn all_of(parts: &[String]) -> String {
    in_a_row(parts, "and")
}

fn one_of(parts: &[String]) -> String {
    in_a_row(parts, "or")
}

fn in_a_row(parts: &[String], last: &str) -> String {
    match parts {
        [] => String::new(),
        [only] => only.clone(),
        [first @ .., end] => format!("{} {last} {end}", first.join(", ")),
    }
}

fn a(noun: &str) -> String {
    let article = if noun.starts_with(['a', 'e']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {noun}")
}

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}
