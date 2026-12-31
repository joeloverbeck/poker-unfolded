use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::best_five::{BestFive, Category, Difference};
use crate::cards::{Card, Rank};
use crate::decision::Choices;
use crate::pots::Return;
use crate::settlement::AwardedPot;
use crate::table::{BettingRound, Chips, Seat};
use crate::view::{Event, PotTotal, Status, TargetSetter, View};

mod next_card;
mod outcome;
mod possibilities;
mod text;
mod threats;

pub use next_card::{But, Danger, NextCard, NextCardHelps, NextExample};
pub use outcome::{Folded, Outcome, ShownHand, StillIn};
pub use possibilities::{FirstDifference, Holding, Improvement, Reason, RivalHand, Unseen};
use possibilities::{Rivals, beaten_by, helps_everyone, improved_by};
pub use threats::{HoldingsThatBeat, InARivalsHand, ThreatKind};

/// The private, factual account of one member's cards, choices and costs at one moment, and of how the hand
/// came out.
///
/// [`Help::of`] works it out from that member's [`View`] and is given nothing else, so two
/// moments that look alike to the member get the same help, whatever the concealed cards are.
///
/// Everything here is a fact, apart from the lists of possibilities in [`MadeHand`]. They
/// are grouped by the made hand they lead to, and never counted, weighed or turned into advice.
///
/// These facts are the interface. Printing them gives plain text whose wording is provisional
/// until there is a window to settle it, so a client words the facts in its own way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Help {
    /// The member this help is for.
    pub seat: Seat,
    /// Everyone who played this hand, by name, also those who have left since.
    pub names: BTreeMap<Seat, String>,
    /// The board so far, in the order it was dealt.
    pub board: Vec<Card>,
    /// The member's private cards, once they are dealt. A member who folds keeps seeing them.
    pub private_cards: Option<PrivateCards>,
    /// The member's cards against the board, from the flop on. They are described the same way
    /// after the member has folded.
    pub made_hand: Option<MadeHand>,
    pub order_of_hands: OrderOfHands,

    /// The action that set the target, which the next decision answers.
    pub answering: Option<TargetSetter>,
    /// All the chips in the middle.
    pub pot: PotTotal,
    /// The chips the member has in for this betting round.
    pub commitment: Chips,
    /// The stack of everyone at the table.
    pub stacks: BTreeMap<Seat, Chips>,
    pub standing: Standing,

    /// Unmatched chips that went back to their owner. They are no award.
    pub returns: Vec<Return>,
    /// The pots awarded so far, from the highest side pot down, each with who paid into it, who
    /// could win it, and the reason for each award.
    pub awarded: Vec<AwardedPot>,
    /// The rivals whose private cards a showdown has revealed, beside the member's own.
    pub shown: Vec<ShownRival>,
    /// How the hand came out for everybody, once the cards are shown or all but one have folded.
    pub outcome: Option<Outcome>,
}

/// What the member can still do in this hand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Standing {
    /// The choices are those of the view. There are none unless the pending decision is theirs.
    InTheHand { choices: Option<Choices> },
    /// The member has no more choices in this hand and can win no pot.
    Folded,
}

/// The member's cards beside a rival's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownRival {
    pub seat: Seat,
    pub private_cards: [Card; 2],
    /// The two best fives on the board as it lay on each betting round from the flop on. This
    /// looks at the cards alone, whoever has folded.
    pub boards: Vec<Compared>,
}

/// Two best fives on one board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Compared {
    pub round: BettingRound,
    pub own: BestFive,
    pub theirs: BestFive,
    /// Whose is stronger, or nothing when all five tie.
    pub ahead: Option<Ahead>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ahead {
    pub seat: Seat,
    /// The first difference between the two.
    pub by: Difference,
}

/// Two private cards on their own. There is no made hand before the flop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrivateCards {
    pub cards: [Card; 2],
    /// Both are of one rank.
    pub pair: bool,
    /// Both are of one suit.
    pub one_suit: bool,
}

/// A member's made hand on the board so far, and how it stands there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MadeHand {
    pub best_five: BestFive,
    /// The other choices of five that are exactly as good. They differ from the best five only
    /// in suits, which never break a tie.
    pub equally_good: Vec<BestFive>,
    /// Each private card, and whether it counts.
    pub private_cards: [PrivateCard; 2],
    /// The five board cards alone are as good as anything the private cards add.
    pub board_alone: bool,
    /// The pairs, threes and fours in the best five, in the order they are compared.
    pub matching_ranks: Vec<MatchingRank>,
    /// What the last card dealt changed. The flop makes the first best five, so there is
    /// nothing for it to change.
    pub change: Option<Change>,
    /// The cards that would improve the best five if they came next. There is no such list once
    /// no card is still to come: on the river, or when all but one member have folded.
    pub improved_by: Option<Vec<Improvement>>,
    /// The made hands a rival could have now that beat this one. The list is empty when none
    /// does. There is none once no rival holds concealed cards.
    pub beaten_by: Option<Vec<RivalHand>>,
    /// What every category of the order of hands would be in a rival's hand now. It counts all the
    /// threats, also those that are not among the kinds that help shows. There is none once no rival
    /// holds concealed cards.
    pub in_a_rivals_hand: Option<BTreeMap<Category, InARivalsHand>>,
    /// The rank of every pair that a rival could hold as their two cards, and whether each such pair would
    /// beat the member now, by what it makes with the board. There is none once no rival holds concealed
    /// cards.
    pub pairs_of_a_rival: Option<BTreeMap<Rank, bool>>,
    /// The kinds of those hands that help shows, the strongest first. While a next card can still
    /// change something for the member, they are the strongest kind and the one just above the
    /// member's own hand. On the river, and after a fold, they are the strongest and the three just
    /// above it. The list is empty when nothing beats this hand, and there is none once no rival
    /// holds concealed cards.
    pub threat_kinds: Option<Vec<ThreatKind>>,
    /// Every danger: the next cards that would let a rival win who does not beat this hand now, each
    /// with one made hand and every holding that would make it. The one that hurts most comes first:
    /// the widest name for the cards, then the highest category, then the strongest made hand, then the
    /// lowest card. There are none once no card is still to come, or once the member has folded and has
    /// nothing to lose.
    pub dangers: Option<Vec<Danger>>,
    /// The two examples that help shows of the next card, the stronger hand first and the rival's first
    /// where both are in one category: the first of those dangers that the other example has not told
    /// already, and the improvement that helps most. That is one that uses the member's own cards before
    /// one that everyone can use, and then the highest category comes before the widest name. Either is left out
    /// where there is no such card. There is no such list when there is none of dangers.
    pub next_cards: Option<Vec<NextExample>>,
}

/// How one pair, three or four of the best five stands on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatchingRank {
    pub rank: Rank,
    pub place: PlaceOnBoard,
    /// The board alone holds all the cards of this rank that the best five uses, so everyone
    /// can use them.
    pub shared: bool,
}

/// A rank beside the ranks on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceOnBoard {
    /// Higher than every rank on the board.
    Above,
    /// The highest rank on the board.
    Highest,
    /// Lower than some rank on the board.
    Lower,
}

/// What the last card dealt did to the best five. A card plays when at least one of the equally
/// good choices of five uses it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub latest: Card,
    /// The latest card made the best five stronger. When it did not, a card that came in can
    /// only play in place of one of its rank.
    pub stronger: bool,
    /// The cards that play now and did not before.
    pub came_in: Vec<Card>,
    /// The cards that played before and do not now.
    pub dropped_out: Vec<Card>,
    /// The category before the latest card, when that card changed it.
    pub category_before: Option<Category>,
    /// The latest card made the best five stronger without the help of a private card, so
    /// everyone can use it, as [`Improvement::everyone_can_use`] says of a card to come.
    pub everyone_can_use: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrivateCard {
    pub card: Card,
    pub part: Part,
}

/// The part a private card has in the best five.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// It is in every equally good choice of five.
    Plays,
    /// It is in some of the equally good choices. In the others a card of its rank takes its
    /// place.
    Interchangeable,
    SitsOut,
}

/// The nine categories of made hands, and the one the member has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderOfHands {
    pub strongest_first: [Category; 9],
    /// The member's category, from the flop on. Before it there is no best five to place.
    pub current: Option<Category>,
}

impl Help {
    /// Works out help from a view, which is all it is ever given.
    ///
    /// # Panics
    ///
    /// Help expects a view just as an [`Evening`](crate::Evening) gives it, and never panics on
    /// one. A view that was put together or changed by hand can lack what every hand has, such
    /// as a member at the view's own seat, and then this can panic. So can printing help that
    /// was changed by hand.
    pub fn of(view: &View) -> Help {
        let own = view.private_cards;
        let made_hand = own.and_then(|own| MadeHand::of(own, view));
        let member = &view.members[&view.seat];
        let happened = || view.history.iter();
        Help {
            seat: view.seat,
            names: view
                .dealt_in()
                .into_iter()
                .map(|(seat, member)| (seat, member.name.clone()))
                .collect(),
            board: view.board.clone(),
            private_cards: own.map(PrivateCards::of),
            order_of_hands: OrderOfHands {
                strongest_first: Category::STRONGEST_FIRST,
                current: made_hand.as_ref().map(|made| made.best_five.category),
            },
            made_hand,
            answering: view.target_set_by,
            pot: view.pot,
            commitment: member.commitment,
            stacks: view.members.iter().map(|(s, m)| (*s, m.stack)).collect(),
            standing: match member.status {
                Status::Folded => Standing::Folded,
                Status::In | Status::AllIn => Standing::InTheHand {
                    choices: view.choices.clone(),
                },
            },
            returns: happened()
                .filter_map(|event| match event {
                    Event::Returned(returned) => Some(*returned),
                    _ => None,
                })
                .collect(),
            awarded: happened()
                .filter_map(|event| match event {
                    Event::PotAwarded(awarded) => Some(awarded.clone()),
                    _ => None,
                })
                .collect(),
            shown: own.map_or(Vec::new(), |own| ShownRival::all(own, view)),
            outcome: Outcome::of(view),
        }
    }
}

impl ShownRival {
    fn all(own: [Card; 2], view: &View) -> Vec<ShownRival> {
        let members = view.dealt_in().into_iter();
        let rivals = members.filter(|(seat, _)| *seat != view.seat);
        rivals
            .filter_map(|(seat, rival)| {
                let theirs = rival.revealed_cards?;
                let compare = |round: BettingRound| {
                    let board = view.board.get(..round.board_size())?;
                    let (own, theirs) = (BestFive::of(own, board)?, BestFive::of(theirs, board)?);
                    let ahead = own.first_difference(&theirs).map(|by| Ahead {
                        seat: if own.strength() > theirs.strength() {
                            view.seat
                        } else {
                            seat
                        },
                        by,
                    });
                    Some(Compared {
                        round,
                        own,
                        theirs,
                        ahead,
                    })
                };
                Some(ShownRival {
                    seat,
                    private_cards: theirs,
                    boards: BettingRound::ON_THE_BOARD
                        .into_iter()
                        .filter_map(compare)
                        .collect(),
                })
            })
            .collect()
    }
}

impl PrivateCards {
    fn of(cards: [Card; 2]) -> PrivateCards {
        let [one, other] = cards;
        PrivateCards {
            cards,
            pair: one.rank == other.rank,
            one_suit: one.suit == other.suit,
        }
    }
}

impl MadeHand {
    /// Nothing before the flop, when there are no five cards to choose.
    fn of(own: [Card; 2], view: &View) -> Option<MadeHand> {
        let board = &view.board[..];
        let every = BestFive::every(own, board);
        let (best_five, equally_good) = every.split_first()?;
        let next_card = card_to_come(view) && still_in(view);
        let conceals = rival_conceals(view);
        let all_rivals = (conceals || next_card).then(|| Rivals::of(best_five, own, board));
        let rivals = all_rivals.as_ref().filter(|_| conceals);
        let outlook = all_rivals.as_ref().filter(|_| next_card);
        let outlook = outlook.map(|now| next_card::outlook(best_five, own, board, now));
        let (dangers, next_cards) = outlook.map(|it| (it.dangers, it.shown)).unzip();
        Some(MadeHand {
            best_five: *best_five,
            equally_good: equally_good.to_vec(),
            private_cards: own.map(|card| PrivateCard {
                card,
                part: Part::of(card, &every),
            }),
            board_alone: board_alone(&every, board),
            matching_ranks: MatchingRank::all(best_five, board),
            change: Change::of(own, board, &every),
            improved_by: card_to_come(view).then(|| improved_by(best_five, own, board)),
            beaten_by: rivals.map(|rivals| beaten_by(best_five, rivals)),
            in_a_rivals_hand: rivals.map(threats::categories),
            pairs_of_a_rival: rivals.map(Rivals::pairs),
            threat_kinds: rivals.map(|rivals| threats::shown(best_five, rivals, next_card)),
            dangers,
            next_cards,
        })
    }
}

impl MatchingRank {
    fn all(best_five: &BestFive, board: &[Card]) -> Vec<MatchingRank> {
        let highest = board.iter().map(|card| card.rank).max();
        best_five
            .matching_ranks()
            .into_iter()
            .map(|rank| MatchingRank {
                rank,
                place: match Some(rank).cmp(&highest) {
                    Ordering::Greater => PlaceOnBoard::Above,
                    Ordering::Equal => PlaceOnBoard::Highest,
                    Ordering::Less => PlaceOnBoard::Lower,
                },
                shared: is_shared(rank, best_five, board),
            })
            .collect()
    }
}

/// Whether one of the equally good choices of five lies wholly on the board.
fn board_alone(every: &[BestFive], board: &[Card]) -> bool {
    five_on_the_board(every, board).is_some()
}

/// That choice, if there is one.
fn five_on_the_board<'a>(every: &'a [BestFive], board: &[Card]) -> Option<&'a BestFive> {
    let on_board = |five: &&BestFive| five.cards.iter().all(|card| board.contains(card));
    every.iter().find(on_board)
}

/// Whether another card will be dealt. The board is finished unless all but one have folded.
fn card_to_come(view: &View) -> bool {
    let members = view.dealt_in().into_values();
    let still_in = members.filter(|member| member.status != Status::Folded);
    view.board.len() < BettingRound::River.board_size() && still_in.count() > 1
}

/// Whether the member has not folded.
fn still_in(view: &View) -> bool {
    view.members[&view.seat].status != Status::Folded
}

fn rival_conceals(view: &View) -> bool {
    let members = view.dealt_in().into_iter();
    let mut rivals = members.filter(|(seat, _)| *seat != view.seat);
    rivals.any(|(_, rival)| rival.holds_concealed_cards)
}

/// Whether the board alone holds all the cards of `rank` that the best five uses.
fn is_shared(rank: Rank, best_five: &BestFive, board: &[Card]) -> bool {
    let of_rank = |cards: &[Card]| cards.iter().filter(|card| card.rank == rank).count();
    of_rank(board) >= of_rank(&best_five.cards)
}

impl Change {
    fn of(own: [Card; 2], board: &[Card], every: &[BestFive]) -> Option<Change> {
        let (latest, earlier) = board.split_last()?;
        let before = BestFive::every(own, earlier);
        let (best_five_before, best_five) = (before.first()?, &every[0]);
        let category = best_five_before.category;
        let stronger = best_five.strength() > best_five_before.strength();
        Some(Change {
            latest: *latest,
            stronger,
            came_in: only_in(every, &before),
            dropped_out: only_in(&before, every),
            category_before: (category != best_five.category).then_some(category),
            everyone_can_use: stronger && helps_everyone(*latest, own, board),
        })
    }
}

/// The cards that play in some of `these` choices of five and in none of the `others`.
fn only_in(these: &[BestFive], others: &[BestFive]) -> Vec<Card> {
    let mut found = Vec::new();
    for card in these.iter().flat_map(|five| five.cards) {
        if !found.contains(&card) && !others.iter().any(|five| five.cards.contains(&card)) {
            found.push(card);
        }
    }
    found
}

impl Part {
    fn of(card: Card, every: &[BestFive]) -> Part {
        let plays = |five: &BestFive| five.cards.contains(&card);
        if every.iter().all(plays) {
            Part::Plays
        } else if every.iter().any(plays) {
            Part::Interchangeable
        } else {
            Part::SitsOut
        }
    }
}
