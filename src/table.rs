/// Whole chips. The game counts nothing smaller and gives a chip no value of its own.
pub type Chips = u32;

/// The chips each member sits down with, and the most that a buy-in brings a stack to.
pub(crate) const BUY_IN: Chips = 200;

/// One of the four positions at the table, in clockwise order.
///
/// Nobody changes seat during an evening, so a seat also says which member is meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Seat {
    A,
    B,
    C,
    D,
}

impl Seat {
    pub(crate) const ALL: [Seat; 4] = [Seat::A, Seat::B, Seat::C, Seat::D];

    /// The four seats clockwise, starting after this one and ending with it.
    pub(crate) fn clockwise(self) -> [Seat; 4] {
        match self {
            Seat::A => [Seat::B, Seat::C, Seat::D, Seat::A],
            Seat::B => [Seat::C, Seat::D, Seat::A, Seat::B],
            Seat::C => [Seat::D, Seat::A, Seat::B, Seat::C],
            Seat::D => [Seat::A, Seat::B, Seat::C, Seat::D],
        }
    }
}

/// The amounts of the two blinds, fixed for the evening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blinds {
    pub small: Chips,
    pub big: Chips,
}

impl Blinds {
    pub(crate) const HOUSE: Blinds = Blinds { small: 1, big: 2 };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blind {
    Small,
    Big,
}

/// One turn of wagering around the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BettingRound {
    BeforeTheFlop,
    Flop,
    Turn,
    River,
}

impl BettingRound {
    /// The betting rounds that board cards open, in order.
    pub(crate) const ON_THE_BOARD: [BettingRound; 3] =
        [BettingRound::Flop, BettingRound::Turn, BettingRound::River];

    /// How many cards the board has in this betting round.
    pub(crate) const fn board_size(self) -> usize {
        match self {
            BettingRound::BeforeTheFlop => 0,
            BettingRound::Flop => 3,
            BettingRound::Turn => 4,
            BettingRound::River => 5,
        }
    }
}

/// One position in a hand's public history.
///
/// Position 0 is the hand before anything has happened. Position `n` is the hand after the
/// first `n` entries of its public history.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Moment {
    /// The hand's number in the evening, counted from 1.
    pub hand: u32,
    pub position: usize,
}
