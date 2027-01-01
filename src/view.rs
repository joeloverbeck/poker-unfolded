use std::collections::BTreeMap;

use crate::between_hands::ChoicesBetweenHands;
use crate::cards::Card;
use crate::decision::{Action, Betting, Choices, Cost, Decision};
use crate::pots::{Pot, Return, Unmatched};
use crate::settlement::{AwardedPot, Settlement};
use crate::table::{BettingRound, Blind, Blinds, Chips, Moment, Seat};

/// Everything one member may know at one moment: the public facts and their own private
/// cards. It is a value of its own, so whatever is worked out from it can use nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The member whose view this is.
    pub seat: Seat,
    /// The moment it belongs to, with the hand's number in the evening.
    pub moment: Moment,
    /// This member's own private cards, once the blinds are posted and the cards dealt.
    pub private_cards: Option<[Card; 2]>,
    /// What this member may do, while the pending decision is theirs.
    pub choices: Option<Choices>,
    /// What this member may do before the next hand, once this one is over. Nobody has a
    /// decision then.
    pub choices_between_hands: Option<ChoicesBetweenHands>,

    pub decision: Option<Decision>,
    /// Who still has a decision in this betting round, or what comes once nobody has. None
    /// before the blinds are in and once the hand is settled.
    pub betting: Option<Betting>,
    pub blinds: Blinds,
    /// The seat with the button, which stands empty when its member has left.
    pub button: Seat,
    /// Who has posted the small blind in this hand. Nobody does when it falls to an empty seat.
    pub small_blind: Option<Seat>,
    /// Who has posted the big blind in this hand.
    pub big_blind: Option<Seat>,
    pub round: BettingRound,
    /// The board so far, in the order it was dealt.
    pub board: Vec<Card>,
    /// Everyone at the table. A seat that is missing here stands empty.
    pub members: BTreeMap<Seat, Member>,
    /// Those who played this hand and have left since it ended. Their stacks went with them.
    pub departed: BTreeMap<Seat, Member>,
    /// What a member must have in for this betting round to stay in the hand.
    pub target: Chips,
    /// The action that set the target, which is what the next member answers. None while
    /// nobody has bet in this betting round.
    pub target_set_by: Option<TargetSetter>,
    /// The least a raise must add to the target, unless it is all-in.
    pub full_increment: Chips,
    /// All the chips in the middle, by when they came in.
    pub pot: PotTotal,
    /// The matched chips, from the main pot up, each with the members who can win it. There
    /// is more than one pot once a short all-in splits the chips.
    pub pots: Vec<Pot>,
    /// The rest of the chips in the middle: what one member has put in that nobody has
    /// matched, with the members who can still play for it.
    pub unmatched: Option<Unmatched>,
    /// How the hand ended, once nothing is left in the middle. It stays as it was while the
    /// members buy in or leave before the next hand.
    pub settlement: Option<Settlement>,
    /// Everything that has happened in the hand up to this moment, and between it and the next.
    pub history: Vec<Event>,
}

/// What everyone can see of one member.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    pub stack: Chips,
    /// Chips put in during this betting round.
    pub commitment: Chips,
    /// Chips put in over the whole hand.
    pub contribution: Chips,
    pub status: Status,
    /// Whether the member holds private cards that nobody else may see.
    pub holds_concealed_cards: bool,
    /// Both private cards, once a showdown has revealed them.
    pub revealed_cards: Option<[Card; 2]>,
}

impl View {
    /// Everyone who played this hand, also those who have left since.
    pub(crate) fn dealt_in(&self) -> BTreeMap<Seat, &Member> {
        let everyone = self.members.iter().chain(&self.departed);
        everyone.map(|(seat, member)| (*seat, member)).collect()
    }
}

impl Member {
    /// A member with this stack who has not been dealt into a hand yet.
    pub(crate) fn before_a_hand(name: String, stack: Chips) -> Self {
        Member {
            name,
            stack,
            commitment: 0,
            contribution: 0,
            status: Status::In,
            holds_concealed_cards: false,
            revealed_cards: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// In the hand, with chips left to wager.
    In,
    /// In the hand, with the whole stack put in.
    AllIn,
    Folded,
}

/// The action that set the target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetSetter {
    pub seat: Seat,
    pub by: Wager,
    /// The member's total for the betting round after it. A big blind that could not be
    /// posted in full is below the target it sets.
    pub total: Chips,
    pub all_in: bool,
}

/// The actions that set a target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wager {
    BigBlind,
    Bet,
    Raise,
}

/// All the chips put in and not yet returned or awarded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PotTotal {
    pub earlier_rounds: Chips,
    /// Everyone's commitments in the current betting round.
    pub this_round: Chips,
}

impl PotTotal {
    pub fn total(self) -> Chips {
        self.earlier_rounds + self.this_round
    }
}

/// One entry of a hand's public history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The amount is less than the blind when it is the member's whole stack.
    BlindPosted {
        seat: Seat,
        blind: Blind,
        amount: Chips,
        /// Who receives the first card when the big blind is posted.
        /// None on the small blind, before the deal.
        first_card_to: Option<Seat>,
    },
    Acted {
        seat: Seat,
        action: Action,
        cost: Cost,
    },
    BoardDealt {
        round: BettingRound,
        cards: Vec<Card>,
    },
    Returned(Return),
    /// Both private cards of everyone still in the hand become public together.
    Showdown {
        private_cards: BTreeMap<Seat, [Card; 2]>,
    },
    PotAwarded(AwardedPot),
    /// Between this hand and the next, a member brought a stack below 200 back to 200.
    ToppedUp {
        seat: Seat,
        amount: Chips,
    },
    /// Between this hand and the next, a member with no chips left bought 200.
    Rebought {
        seat: Seat,
        amount: Chips,
    },
    /// Between this hand and the next, these members left with their whole stacks.
    Left {
        taken_away: BTreeMap<Seat, Chips>,
    },
}
