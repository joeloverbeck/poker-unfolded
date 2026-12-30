//! What the rows of the order of hands in Help say of a rival's cards. What each kind of hand would be in a
//! rival's hand now is the game's to say, and so is what a card to come could bring. How the two go together
//! on a row is said here.

use std::collections::BTreeMap;

use poker_unfolded::{Category, Help, InARivalsHand};

use super::could_beat::Plate;
use super::hand::Side;

/// What a row says of its kind of hand, by the cards on the table now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowMark {
    /// A rival could have such a hand and beat the owner with it.
    CouldBeat,
    /// A rival could have one, and the owner would win.
    CouldNotBeat,
    /// Neither. It is the owner's own, or only the next card could bring it.
    Plain,
    /// Nobody can have one.
    Impossible,
}

/// The marks of all rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowMarks {
    pub rows: BTreeMap<Category, RowMark>,
    /// What [`RowMark::CouldBeat`] means, in a few words for the key above the rows.
    pub could_beat: &'static str,
    /// The same for [`RowMark::CouldNotBeat`].
    pub could_not_beat: &'static str,
}

/// How the rows are marked beside these two sides of Help. They are only where a side says what could beat
/// the owner.
pub fn row_marks(help: &Help, sides: &[Side; 2]) -> Option<RowMarks> {
    let folded = sides.iter().find_map(|side| match side {
        Side::CouldBeat { folded, .. } => Some(*folded),
        _ => None,
    })?;
    let now = help.made_hand.as_ref()?.in_a_rivals_hand.as_ref()?;
    let to_come: Vec<Category> = sides.iter().flat_map(to_come).collect();
    let mark = |category: Category, now: InARivalsHand| match now {
        InARivalsHand::Threat => RowMark::CouldBeat,
        _ if help.order_of_hands.current == Some(category) => RowMark::Plain,
        InARivalsHand::NoThreat => RowMark::CouldNotBeat,
        InARivalsHand::Impossible if to_come.contains(&category) => RowMark::Plain,
        InARivalsHand::Impossible => RowMark::Impossible,
    };
    let (could_beat, could_not_beat) = match folded {
        true => ("could beat your cards", "couldn\u{2019}t"),
        false => ("could beat you", "you\u{2019}d win"),
    };
    Some(RowMarks {
        rows: now.iter().map(|(of, now)| (*of, mark(*of, *now))).collect(),
        could_beat,
        could_not_beat,
    })
}

/// The kinds of hand that the next card could bring, by a plate or by the "but" on one.
fn to_come(side: &Side) -> Vec<Category> {
    let Side::NextCard(plates) = side else {
        return Vec::new();
    };
    let kinds = plates.iter().flat_map(|plate| match plate {
        Plate::Rival(example) | Plate::Yours(example) => {
            let but = example.but.as_ref().and_then(|but| but.makes);
            [Some(example.makes), but]
        }
        Plate::Plain(_) => [None, None],
    });
    kinds.flatten().collect()
}
