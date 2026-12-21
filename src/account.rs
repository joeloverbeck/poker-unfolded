use crate::table::Chips;

/// What the evening has cost one member and what they took away from it.
///
/// It follows from what everyone at the table can see: the stack each member sat down with,
/// every top-up and rebuy, and the stack each member left with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    /// Every buy-in in order: the stack the member sat down with, then each top-up and rebuy.
    pub buy_ins: Vec<Chips>,
    /// The stack the member left with. Nothing while they are at the table.
    pub taken_away: Option<Chips>,
}

impl Account {
    pub fn total_buy_ins(&self) -> Chips {
        self.buy_ins.iter().sum()
    }

    /// The chips the member took away less all their buy-ins, once they have left.
    pub fn net(&self) -> Option<i64> {
        let taken_away = i64::from(self.taken_away?);
        Some(taken_away - i64::from(self.total_buy_ins()))
    }
}
