//! What the owner can do at the window, and what they have on show. The staged hand and the
//! game behind it decide what follows.

use bevy::prelude::*;
use poker_unfolded::{
    Action, Betting, Choice, Choices, Cost, Event, Help, Moment, Refusal, Sizes, View,
};
use staged_hand::{Next, StagedHand, YOU};

use crate::report::Control;
use crate::words;

/// The hand on show and everything the owner has set beside it.
#[derive(Resource)]
pub struct Table {
    hand: StagedHand,
    /// What stands in the amount field: the total to bet or raise to, as it is typed.
    pub amount: String,
    /// The amount was set by a control, so the field has to follow it.
    pub amount_set: bool,
    /// The line that says why the last press placed nothing.
    pub refusal: Option<String>,
    pub help_open: bool,
    /// How far the public history is scrolled down.
    pub scrolled: f32,
    /// Which of Help's examples of what could change is on show, counted from the first.
    pub example: usize,
    /// How far Help's left column is scrolled down.
    pub help_scrolled: f32,
    /// Nothing moves on while the table is paused, and what was set stays as it was.
    pub paused: bool,
}

/// Past the end of any history. The layout brings it back to the end.
const THE_END: f32 = 100_000.0;

/// What a control does when it is pressed. An action carries the decision it was drawn for,
/// so a press that comes late answers no other decision.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Shows the next public moment.
    Continue,
    /// Submits an action.
    Act {
        decision: Moment,
        action: Action,
    },
    /// Submits a bet or a raise to the total in the amount field.
    Wager {
        decision: Moment,
        wager: Wager,
    },
    /// Puts a total in the amount field.
    Amount(u32),
    OpenHelp,
    CloseHelp,
    /// Shows Help's next example of what could change.
    AnotherExample,
    Pause,
    Resume,
}

/// What makes a shape a control: the pointer finds it, it does `press`, and a test can name it.
pub fn pressed(name: &'static str, press: Press) -> impl Bundle {
    (Pickable::default(), Control(name), press)
}

/// An action of the owner's that the game has taken, and the decision it answered.
pub struct Placed {
    pub decision: Moment,
    pub action: Action,
    pub cost: Cost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wager {
    Bet,
    Raise,
}

impl Wager {
    pub fn to(self, to: u32) -> Action {
        match self {
            Wager::Bet => Action::Bet { to },
            Wager::Raise => Action::Raise { to },
        }
    }
}

impl Table {
    pub fn with(hand: StagedHand) -> Self {
        Table {
            hand,
            amount: String::new(),
            amount_set: false,
            refusal: None,
            help_open: false,
            scrolled: THE_END,
            example: 0,
            help_scrolled: 0.0,
            paused: false,
        }
    }

    pub fn view(&self) -> &View {
        self.hand.view()
    }

    pub fn help(&self) -> Help {
        Help::of(self.hand.view())
    }

    pub fn next(&self) -> Next {
        self.hand.next()
    }

    /// The owner's choices, while the decision on show is theirs.
    pub fn choices(&self) -> Option<&Choices> {
        self.view().choices.as_ref()
    }

    /// The owner's last action, once they have made one in this hand.
    pub fn placed(&self) -> Option<Placed> {
        let view = self.view();
        let mut events = view.history.iter().enumerate().rev();
        events.find_map(|(position, event)| match event {
            // An event follows the moment of the decision it answers.
            Event::Acted {
                seat: YOU,
                action,
                cost,
            } => Some(Placed {
                decision: Moment {
                    position,
                    ..view.moment
                },
                action: *action,
                cost: *cost,
            }),
            _ => None,
        })
    }

    /// The bet or the raise that is open to the owner, whichever it is, with its sizes.
    pub fn wager(&self) -> Option<(Wager, Sizes)> {
        let choices = self.choices()?;
        match (&choices.bet, &choices.raise) {
            (Choice::Offered(sizes), _) => Some((Wager::Bet, *sizes)),
            (_, Choice::Offered(sizes)) => Some((Wager::Raise, *sizes)),
            _ => None,
        }
    }

    /// The amount field as a whole number of chips.
    pub fn total(&self) -> Option<u32> {
        self.amount.trim().parse().ok()
    }

    /// What the game says of the wager on show, without placing it.
    pub fn preview(&self) -> Option<Result<Cost, Refusal>> {
        let (wager, _) = self.wager()?;
        let decision = self.view().decision?.moment;
        Some(self.hand.check(decision, wager.to(self.total()?)))
    }

    /// Where the betting would stand after the owner's `action` at the decision on show, as the
    /// game previews it. Nothing while the decision is not theirs or the game would refuse it.
    pub fn then(&self, action: Action) -> Option<Betting> {
        let decision = self.choices().and(self.view().decision)?.moment;
        let preview = self.hand.preview(decision, action).ok()?;
        Some(preview.betting)
    }

    pub fn press(&mut self, press: Press) {
        if self.paused && !matches!(press, Press::Resume) {
            return;
        }
        match press {
            Press::Continue => {
                self.hand.go_on();
                self.new_moment();
            }
            Press::Act { decision, action } => self.submit(decision, action),
            Press::Wager { decision, wager } => {
                let pending = self.view().decision.is_some_and(|it| it.moment == decision);
                match self.total() {
                    None if pending => self.refusal = Some(words::NO_AMOUNT.to_owned()),
                    total => self.submit(decision, wager.to(total.unwrap_or(0))),
                }
            }
            Press::Amount(total) => {
                self.amount = total.to_string();
                self.amount_set = true;
                self.refusal = None;
            }
            Press::OpenHelp => {
                self.help_open = true;
                self.example = 0;
                self.help_scrolled = 0.0;
            }
            Press::CloseHelp => self.help_open = false,
            Press::AnotherExample => self.example += 1,
            Press::Pause => self.paused = true,
            Press::Resume => self.paused = false,
        }
    }

    /// The owner typed in the amount field. Nothing is placed.
    pub fn typed(&mut self, amount: String) {
        self.amount = amount;
        self.refusal = None;
    }

    /// Every press on an action comes here, one that is late, out of turn or closed included,
    /// and the game judges it. What it refuses changes only the line that says so.
    fn submit(&mut self, decision: Moment, action: Action) {
        match self.hand.submit(decision, action) {
            Ok(_) => self.new_moment(),
            Err(refusal) => {
                let said = words::not_placed(self.view(), decision, action, refusal);
                self.refusal = Some(said);
            }
        }
    }

    /// A new moment starts with the latest of the history and the least amount on show.
    fn new_moment(&mut self) {
        self.scrolled = THE_END;
        self.example = 0;
        self.help_scrolled = 0.0;
        self.refusal = None;
        self.amount = match self.wager() {
            Some((_, sizes)) => sizes.least.total.to_string(),
            None => String::new(),
        };
        self.amount_set = true;
    }
}
