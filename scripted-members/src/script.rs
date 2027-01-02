//! What a scripted member does. The numbers are made up, on a scale from 0 to about 100.

use poker_unfolded::{
    Action, BetweenHands, Card, Category, Chips, Choice, Help, PlaceOnBoard, Settlement, Sizes,
    Status, View,
};
use running_evening::{Afterwards, Expression, Question, Reply};

/// Nobody goes home before this many hands have been played.
const EVERYONE_PLAYS: u32 = 3;

/// What this member says of the time after the hand: they top up once more than a quarter of the
/// first stack is gone, and now and then somebody goes home. `chance` is a number below 100.
pub fn afterwards(view: &View, chance: u32) -> Option<Afterwards> {
    if view.moment.hand > EVERYONE_PLAYS && chance == 0 {
        return Some(Afterwards::Leave);
    }
    let own = &view.members[&view.seat];
    (own.stack < 150).then_some(Afterwards::TopUp)
}

/// The answer of whoever sees this view. `chance` is a number below 100.
pub fn reply(view: &View, chance: u32) -> Reply {
    let Some(choices) = &view.choices else {
        let goes_home = view.moment.hand > EVERYONE_PLAYS && chance < 30;
        return Reply::BetweenHands(match goes_home {
            true => BetweenHands::Leave,
            false => BetweenHands::Rebuy,
        });
    };
    let liking = strength(view) + chance * 3 / 10;
    let pot = view.pot.total();
    let action = match (&choices.check, &choices.bet, &choices.raise) {
        (Choice::Offered(_), Choice::Offered(sizes), _) if liking >= 75 => Action::Bet {
            to: within(sizes, pot / 2 + pot * chance / 200),
        },
        (Choice::Offered(_), _, Choice::Offered(sizes)) if liking >= 85 => Action::Raise {
            to: within(sizes, view.target * 3),
        },
        (Choice::Offered(_), ..) => Action::Check,
        (_, _, Choice::Offered(sizes)) if liking >= 104 => Action::Raise {
            to: sizes.most.total,
        },
        (_, _, Choice::Offered(sizes)) if liking >= 84 => Action::Raise {
            to: within(sizes, view.target * 2 + pot / 2),
        },
        _ if liking >= price(view) => Action::Call,
        _ => Action::Fold,
    };
    Reply::Act(action)
}

/// The face that somebody wears from their answer to this question on. It follows from what everybody
/// sees, and not from their cards. `chance` is a number below 100.
pub fn face(question: &Question, chance: u32) -> Expression {
    use Expression::{Amused, Annoyed, AtEase, Bored, Flustered, Furious, Sad, Sly, Smug, Worried};
    let view = &question.view;
    let own = &view.members[&view.seat];
    let as_before = question.wears;
    let wins = |it: &Settlement| {
        let awards = it.pots.iter().flat_map(|pot| &pot.awards);
        awards.into_iter().any(|award| award.seat == view.seat)
    };
    let faces = match &view.settlement {
        Some(it) if wins(it) => [Smug, Amused, Smug, AtEase],
        Some(_) if own.stack == 0 => [Furious, Sad, Flustered, Sad],
        Some(_) => [Annoyed, Sad, as_before, AtEase],
        None if own.status == Status::Folded => [Bored, Amused, as_before, AtEase],
        None if view.target > view.blinds.big => [Worried, Sly, Flustered, as_before],
        None => [Amused, AtEase, as_before, as_before],
    };
    faces[chance as usize * faces.len() / 100]
}

fn within(sizes: &Sizes, total: Chips) -> Chips {
    total.clamp(sizes.least.total, sizes.most.total)
}

/// How much a member must like their hand to pay what is asked: more, the more it is against the
/// pot.
fn price(view: &View) -> u32 {
    let own = &view.members[&view.seat];
    let asked = view.target.saturating_sub(own.commitment).min(own.stack);
    40 + 60 * asked / (view.pot.total() + asked).max(1)
}

fn strength(view: &View) -> u32 {
    let help = Help::of(view);
    let Some(made) = &help.made_hand else {
        return view.private_cards.map_or(0, before_the_flop);
    };
    if made.board_alone {
        return 20;
    }
    match made.best_five.category {
        Category::HighCard => 22,
        Category::OnePair => match made.matching_ranks.first().map(|it| it.place) {
            Some(PlaceOnBoard::Highest | PlaceOnBoard::Above) => 62,
            _ => 44,
        },
        Category::TwoPair => 74,
        Category::ThreeOfAKind => 82,
        _ => 92,
    }
}

fn before_the_flop(cards: [Card; 2]) -> u32 {
    // A two counts as 0 and an ace as 12.
    let mut ranks = cards.map(|card| card.rank as u32);
    ranks.sort_unstable();
    let [low, high] = ranks;
    let one_suit = if cards[0].suit == cards[1].suit { 5 } else { 0 };
    match low == high {
        true => 55 + 3 * high,
        false => 24 + 2 * high + low + one_suit,
    }
}
