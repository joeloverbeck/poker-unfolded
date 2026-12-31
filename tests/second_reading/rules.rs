//! The rules of `docs/rules/house-rules.md` as this reading has them. Nothing here calls the game
//! for a ruling, and only [`Hand::can_still_add`] takes one from its documentation.

use std::collections::BTreeMap;

use poker_unfolded::{Action, Card, Category, Cost, Rank, Seat, Suit};

/// Clockwise round the table.
pub const SEATS: [Seat; 4] = [Seat::A, Seat::B, Seat::C, Seat::D];

pub const RANKS: [Rank; 13] = [
    Rank::Two,
    Rank::Three,
    Rank::Four,
    Rank::Five,
    Rank::Six,
    Rank::Seven,
    Rank::Eight,
    Rank::Nine,
    Rank::Ten,
    Rank::Jack,
    Rank::Queen,
    Rank::King,
    Rank::Ace,
];

pub const SUITS: [Suit; 4] = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];

/// A rank as a number, from 2 for a two to 14 for an ace.
pub fn rank(rank: Rank) -> u32 {
    let place = RANKS.iter().position(|other| *other == rank);
    place.expect("every rank is listed") as u32 + 2
}

/// The four seats clockwise after `seat`, which comes last.
fn clockwise_after(seat: Seat) -> [Seat; 4] {
    let place = SEATS.iter().position(|other| *other == seat);
    let place = place.expect("every seat is listed");
    [1, 2, 3, 4].map(|steps| SEATS[(place + steps) % 4])
}

fn next_member(seat: Seat, members: &[Seat]) -> Seat {
    let mut after = clockwise_after(seat).into_iter();
    let next = after.find(|other| members.contains(other));
    next.expect("somebody is at the table")
}

/// How strong the best five of some cards are: the number of its category, then the ranks that
/// decide within the category, in order. The greater of two is the stronger.
pub type Strength = (u32, Vec<u32>);

/// A category as a number, from 0 for high card to 8 for a straight flush.
pub fn category(category: Category) -> u32 {
    let weakest_first = [
        Category::HighCard,
        Category::OnePair,
        Category::TwoPair,
        Category::ThreeOfAKind,
        Category::Straight,
        Category::Flush,
        Category::FullHouse,
        Category::FourOfAKind,
        Category::StraightFlush,
    ];
    let place = weakest_first.iter().position(|other| *other == category);
    place.expect("every category is listed") as u32
}

/// The strength of the best five of five to seven cards, straight from how often each rank and
/// suit occurs. No five are ever picked out.
pub fn strength(cards: &[Card]) -> Strength {
    let count = |of: u32| cards.iter().filter(|card| rank(card.rank) == of).count();
    let ranks_with = |wanted: &dyn Fn(u32) -> bool| -> Vec<u32> {
        (2..=14).rev().filter(|rank| wanted(*rank)).collect()
    };
    // Five of one suit among seven cards leave no room for five of another.
    let flush = SUITS.into_iter().find_map(|suit| {
        let of_suit = cards.iter().filter(|card| card.suit == suit);
        let mut ranks: Vec<u32> = of_suit.map(|card| rank(card.rank)).collect();
        ranks.sort_by(|one, other| other.cmp(one));
        (ranks.len() >= 5).then_some(ranks)
    });
    if let Some(top) = flush.as_ref().and_then(|ranks| straight(ranks)) {
        return (8, vec![top]);
    }
    let fours = ranks_with(&|rank| count(rank) == 4);
    let threes = ranks_with(&|rank| count(rank) == 3);
    let pairs = ranks_with(&|rank| count(rank) == 2);
    let others = |used: &[u32]| ranks_with(&|rank| count(rank) > 0 && !used.contains(&rank));
    if let Some(four) = fours.first() {
        return (7, vec![*four, others(&[*four])[0]]);
    }
    if let Some((three, more)) = threes.split_first()
        && let Some(pair) = more.iter().chain(&pairs).max()
    {
        return (6, vec![*three, *pair]);
    }
    if let Some(ranks) = flush {
        return (5, ranks[..5].to_vec());
    }
    if let Some(top) = straight(&others(&[])) {
        return (4, vec![top]);
    }
    if let Some(three) = threes.first() {
        let side = others(&[*three]);
        return (3, vec![*three, side[0], side[1]]);
    }
    match pairs[..] {
        [high, low, ..] => (2, vec![high, low, others(&[high, low])[0]]),
        [pair] => {
            let side = others(&[pair]);
            (1, vec![pair, side[0], side[1], side[2]])
        }
        [] => (0, others(&[])[..5].to_vec()),
    }
}

/// The top of the highest straight among some ranks. An ace also plays below a two.
fn straight(ranks: &[u32]) -> Option<u32> {
    (5..=14).rev().find(|top| {
        let mut five = top - 4..=*top;
        five.all(|rank| ranks.contains(&if rank == 1 { 14 } else { rank }))
    })
}

/// Who has the button and who owes the blinds in one hand of an evening.
pub struct Positions {
    pub button: Seat,
    small_blind: Seat,
    pub big_blind: Seat,
    /// Everyone who has owed the big blind this evening, the latest last.
    big_blinds: Vec<Seat>,
}

impl Positions {
    pub fn first(button: Seat, members: &[Seat]) -> Self {
        let small_blind = match members.len() {
            2 => button,
            _ => next_member(button, members),
        };
        let big_blind = next_member(small_blind, members);
        Positions {
            button,
            small_blind,
            big_blind,
            big_blinds: vec![big_blind],
        }
    }

    /// The small blind is missing when its position has fallen on an empty seat.
    pub fn small_blind(&self, members: &[Seat]) -> Option<Seat> {
        Some(self.small_blind).filter(|seat| members.contains(seat))
    }

    pub fn move_on(&mut self, members: &[Seat]) {
        let next = next_member(self.big_blind, members);
        if let [one, other] = members[..] {
            // Of two members, the one who had the big blind last gets the button.
            let mut latest_first = self.big_blinds.iter().rev();
            let had_it = latest_first.find(|seat| members.contains(seat));
            let without = if next == one { other } else { one };
            self.button = *had_it.unwrap_or(&without);
            self.small_blind = self.button;
            self.big_blind = if self.button == one { other } else { one };
        } else {
            self.button = self.small_blind;
            self.small_blind = self.big_blind;
            self.big_blind = next;
        }
        self.big_blinds.push(self.big_blind);
    }
}

#[derive(Clone, Debug)]
pub struct Member {
    pub stack: u32,
    /// What they have in for this betting round, and for the whole hand.
    pub commitment: u32,
    pub contribution: u32,
    folded: bool,
    /// The target that they last acted on in this betting round.
    acted_on: Option<u32>,
}

impl Member {
    pub fn cost_of(&self, total: u32) -> Cost {
        Cost {
            already_in: self.commitment,
            to_add: total - self.commitment,
            total,
            left: self.commitment + self.stack - total,
        }
    }

    pub fn whole_stack(&self) -> u32 {
        self.commitment + self.stack
    }
}

#[derive(Debug, PartialEq)]
pub struct Pot {
    pub amount: u32,
    pub contributions: BTreeMap<Seat, u32>,
    pub eligible: Vec<Seat>,
}

/// The totals a member may bet or raise to, from the least to the most.
pub type Totals = Option<(u32, u32)>;

#[derive(Clone)]
pub struct Hand {
    pub members: BTreeMap<Seat, Member>,
    button: Seat,
    target: u32,
    full_increment: u32,
    /// The next decision is sought clockwise from here.
    last: Seat,
}

impl Hand {
    pub fn start(stacks: &BTreeMap<Seat, u32>, positions: &Positions) -> Self {
        let member = |stack: &u32| Member {
            stack: *stack,
            commitment: 0,
            contribution: 0,
            folded: false,
            acted_on: None,
        };
        let seats: Vec<Seat> = stacks.keys().copied().collect();
        let mut hand = Hand {
            members: stacks
                .iter()
                .map(|(s, stack)| (*s, member(stack)))
                .collect(),
            button: positions.button,
            target: 2,
            full_increment: 2,
            last: positions.big_blind,
        };
        if let Some(seat) = positions.small_blind(&seats) {
            hand.put_in(seat, stacks[&seat].min(1));
        }
        hand.put_in(positions.big_blind, stacks[&positions.big_blind].min(2));
        hand
    }

    fn put_in(&mut self, seat: Seat, chips: u32) {
        let member = self.members.get_mut(&seat).expect("a member of the hand");
        member.stack -= chips;
        member.commitment += chips;
        member.contribution += chips;
    }

    /// Everyone who has not folded.
    pub fn contesting(&self) -> Vec<Seat> {
        let members = self.members.iter();
        let still_in = members.filter(|(_, member)| !member.folded);
        still_in.map(|(seat, _)| *seat).collect()
    }

    /// Everyone who has not folded and has chips left.
    fn funded(&self) -> Vec<Seat> {
        let mut seats = self.contesting();
        seats.retain(|seat| self.members[seat].stack > 0);
        seats
    }

    /// What a member has to match. The last one with chips answers only "the actual opposing
    /// commitments".
    pub fn target_for(&self, seat: Seat) -> u32 {
        if self.funded().len() > 1 {
            return self.target;
        }
        let rivals = self.contesting().into_iter().filter(|rival| *rival != seat);
        let most = rivals.map(|rival| self.members[&rival].commitment).max();
        self.target.min(most.unwrap_or(0))
    }

    pub fn to_act(&self) -> Option<Seat> {
        if self.contesting().len() < 2 {
            return None;
        }
        let funded = self.funded();
        clockwise_after(self.last).into_iter().find(|seat| {
            funded.contains(seat) && {
                let member = &self.members[seat];
                let owes = member.commitment < self.target_for(*seat);
                owes || (member.acted_on.is_none() && funded.len() > 1)
            }
        })
    }

    /// The totals of an opening bet, when nobody has bet in this round.
    pub fn bet(&self, seat: Seat) -> Totals {
        let whole_stack = self.members[&seat].whole_stack();
        (self.target_for(seat) == 0).then(|| (whole_stack.min(2), whole_stack))
    }

    /// The totals of a raise. It needs a bet to raise, more chips than a call takes, a rival who
    /// can answer, and a target that has risen by the full increment since the member acted.
    pub fn raise(&self, seat: Seat) -> Totals {
        let (member, target) = (&self.members[&seat], self.target_for(seat));
        let whole_stack = member.whole_stack();
        let open = match member.acted_on {
            Some(acted_on) => target - acted_on >= self.full_increment,
            None => true,
        };
        let raises = target > 0 && whole_stack > target && self.funded().len() > 1 && open;
        raises.then(|| (whole_stack.min(target + self.full_increment), whole_stack))
    }

    /// Commits an action and gives what it costs.
    pub fn act(&mut self, seat: Seat, action: Action) -> Cost {
        let member = &self.members[&seat];
        let total = match action {
            Action::Check | Action::Fold => member.commitment,
            Action::Call => self.target_for(seat).min(member.whole_stack()),
            Action::Bet { to } | Action::Raise { to } => to,
        };
        let cost = member.cost_of(total);
        self.put_in(seat, cost.to_add);
        if let Action::Bet { to } | Action::Raise { to } = action {
            if to - self.target >= self.full_increment {
                self.full_increment = to - self.target;
            }
            self.target = to;
        }
        let member = self.members.get_mut(&seat).expect("a member of the hand");
        member.folded |= action == Action::Fold;
        member.acted_on = Some(self.target);
        self.last = seat;
        cost
    }

    /// The rivals who can still put in chips that a member who is all-in could win: those with
    /// chips left and less in, clockwise from the member. The rules do not name them, so this
    /// follows the game's documentation of `WholeStackCall::can_still_add`.
    pub fn can_still_add(&self, all_in: Seat) -> Vec<Seat> {
        let funded = self.funded();
        let most = self.members[&all_in].commitment;
        let mut rivals = clockwise_after(all_in).to_vec();
        rivals.retain(|rival| funded.contains(rival) && self.members[rival].commitment < most);
        rivals
    }

    /// Who can still play for the chips that only one member put in: that member, and everyone whom the rules
    /// still ask to match them or fold, if all their chips come to more than "the largest opposing contribution".
    /// Up to there the chips are matched already.
    pub fn can_still_play(&self, put_in_by: Seat) -> Vec<Seat> {
        let funded = self.funded();
        let opposing = self.members.iter().filter(|(seat, _)| **seat != put_in_by);
        let largest = opposing.map(|(_, member)| member.contribution).max();
        let mut seats: Vec<Seat> = self.members.keys().copied().collect();
        seats.retain(|seat| {
            let member = &self.members[seat];
            let owes = member.commitment < self.target_for(*seat);
            let reaches = Some(member.contribution + member.stack) > largest;
            *seat == put_in_by || (funded.contains(seat) && owes && reaches)
        });
        seats
    }

    /// "Return each unmatched excess": gives back what nobody matched, once a round is over.
    pub fn give_back(&mut self) -> Option<(Seat, u32)> {
        let (seat, chips) = self.pots().1?;
        let member = self.members.get_mut(&seat).expect("a member of the hand");
        member.stack += chips;
        member.contribution -= chips;
        Some((seat, chips))
    }

    pub fn start_the_next_round(&mut self) {
        for member in self.members.values_mut() {
            member.commitment = 0;
            member.acted_on = None;
        }
        self.target = 0;
        self.full_increment = 2;
        self.last = self.button;
    }

    /// The pots from the main pot up, and the excess that only one member put in. This is the
    /// way of "Ending the hand": one layer for each amount that somebody contributed.
    pub fn pots(&self) -> (Vec<Pot>, Option<(Seat, u32)>) {
        let mut amounts: Vec<u32> = self.members.values().map(|m| m.contribution).collect();
        amounts.sort_unstable();
        amounts.dedup();
        let (mut pots, mut excess, mut below) = (Vec::<Pot>::new(), None, 0);
        for amount in amounts.into_iter().filter(|amount| *amount > 0) {
            let each = amount - below;
            below = amount;
            let members = self.members.iter();
            let reached = members.filter(|(_, member)| member.contribution >= amount);
            let paid: Vec<Seat> = reached.map(|(seat, _)| *seat).collect();
            if let [alone] = paid[..] {
                assert_eq!(excess, None, "two members each paid the most");
                excess = Some((alone, each));
                continue;
            }
            let mut eligible = paid.clone();
            eligible.retain(|seat| !self.members[seat].folded);
            assert!(!eligible.is_empty(), "nobody can win a layer");
            if pots.last().is_none_or(|pot| pot.eligible != eligible) {
                pots.push(Pot {
                    amount: 0,
                    contributions: BTreeMap::new(),
                    eligible,
                });
            }
            let pot = pots.last_mut().expect("one was just ensured");
            pot.amount += each * paid.len() as u32;
            for seat in paid {
                *pot.contributions.entry(seat).or_insert(0) += each;
            }
        }
        (pots, excess)
    }

    /// What each winner of a pot gets, clockwise after the button. `shown` holds the strength of
    /// everyone who showed their cards.
    pub fn awards(&self, pot: &Pot, shown: &BTreeMap<Seat, Strength>) -> Vec<(Seat, u32)> {
        let strongest = pot.eligible.iter().filter_map(|seat| shown.get(seat)).max();
        let mut winners = clockwise_after(self.button).to_vec();
        winners.retain(|seat| {
            let ties = || shown.get(seat) == strongest;
            pot.eligible.contains(seat) && (pot.eligible.len() == 1 || ties())
        });
        let count = winners.len() as u32;
        let odd_chips = pot.amount % count;
        let shares = (0..count).map(|place| pot.amount / count + u32::from(place < odd_chips));
        winners.into_iter().zip(shares).collect()
    }

    pub fn award(&mut self, seat: Seat, chips: u32) {
        let member = self.members.get_mut(&seat).expect("a member of the hand");
        member.stack += chips;
    }
}
