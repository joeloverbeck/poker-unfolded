//! What the owner can do at the window, and what they have on show. The staged hand and the
//! game behind it decide what follows.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::prelude::*;
use poker_unfolded::{
    Action, Chips, Choice, Choices, Cost, Event, Help, Moment, Preview, Refusal, Seat, Sizes, View,
};
use poker_words as words;
use staged_hand::{Next, StagedHand, YOU};

use crate::report::Control;

/// Deals the staged hand afresh, from the opening stacks and blinds.
pub type Deal = Arc<dyn Fn() -> StagedHand + Send + Sync>;

/// The hand on show and everything the owner has set beside it.
#[derive(Resource)]
pub struct Table {
    hand: StagedHand,
    deal: Deal,
    /// Which try at the hand this is, counted from 0. Playing again starts the next.
    pub tries: u32,
    /// An earlier moment on show instead of the live one, read-only.
    looking_back: Option<View>,
    /// Help for the moment on show, worked out once for it.
    help: Help,
    /// Where the owner was reading at the live moment, kept while they look back.
    reading_now: Option<Reading>,
    /// The owner means to leave once this hand is over.
    pub leaving: bool,
    /// The owner has left: the window closes.
    pub left: bool,
    /// What stands in the amount field: the total to bet or raise to, as it is typed.
    pub amount: String,
    /// The amount was set by a control, so the field has to follow it.
    pub amount_set: bool,
    /// The line that says why the last press placed nothing.
    pub refusal: Option<String>,
    pub help_open: bool,
    /// Where the owner is reading at the moment on show.
    pub reading: Reading,
    /// Nothing moves on while the table is paused, and what was set stays as it was.
    pub paused: bool,
}

/// Where the owner is reading: how far the public history and Help's left column are scrolled
/// down, and which of Help's examples is on show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub history: f32,
    /// Which of Help's examples is on show, counted from the first.
    pub example: usize,
    pub help: f32,
}

impl Reading {
    /// A moment shown afresh: the history at its end, Help at its top and first example.
    const AFRESH: Reading = Reading {
        history: THE_END,
        example: 0,
        help: 0.0,
    };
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
        decision: Asked,
        action: Action,
    },
    /// Submits a bet or a raise to the total in the amount field.
    Wager {
        decision: Asked,
        wager: Wager,
    },
    /// Puts a total in the amount field.
    Amount(u32),
    OpenHelp,
    CloseHelp,
    /// Shows Help's next example.
    AnotherExample,
    Pause,
    Resume,
    /// Shows the moment before the one on show, read-only: "Look back" from the live moment,
    /// and the earlier arrow from there.
    Earlier,
    Later,
    /// Shows the live moment again, as it was left.
    BackToNow,
    /// Leaves once the hand is over, or now if it is. Before then a second press changes the
    /// owner's mind.
    Leave,
    /// Deals the same hand afresh, once it is over.
    PlayAgain,
    /// Reads the waiting sentence into Table Talk, if it is still the one counted here. Table
    /// Talk does it, while the table is in reach.
    Next(u32),
}

/// A decision in one try at the hand. A press drawn in an earlier try answers no decision of
/// a later one, even where the two look the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asked {
    pub tries: u32,
    pub moment: Moment,
}

/// What makes a shape a control: the pointer finds it, it does `press`, and a test can name it.
pub fn pressed(name: &'static str, press: Press) -> impl Bundle {
    (Pickable::default(), Control(name), press)
}

/// An action of the owner's that the game has taken, and the decision it answered.
pub struct Placed {
    pub decision: Asked,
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
    /// The table with the first try at the hand that `deal` deals.
    pub fn with(deal: Deal) -> Self {
        let hand = deal();
        Table {
            help: Help::of(hand.view()),
            hand,
            deal,
            tries: 0,
            looking_back: None,
            reading_now: None,
            leaving: false,
            left: false,
            amount: String::new(),
            amount_set: false,
            refusal: None,
            help_open: false,
            reading: Reading::AFRESH,
            paused: false,
        }
    }

    /// Whether the table itself is out of reach: paused, covered by Help, or showing an earlier
    /// moment. Then nothing goes on, nothing is placed, and no sentence is read.
    pub fn frozen(&self) -> bool {
        self.paused || self.help_open || self.looking_back.is_some()
    }

    /// The moment on show: the live one, or the earlier one the owner is looking back at.
    pub fn view(&self) -> &View {
        self.looking_back.as_ref().unwrap_or(self.hand.view())
    }

    /// The live moment, whatever is on show.
    pub fn live_view(&self) -> &View {
        self.hand.view()
    }

    /// What the owner knew at each moment after `heard`, a moment of this try, in order and up to
    /// the live one. Without `heard`, it starts with the hand.
    pub fn since(&self, heard: Option<Moment>) -> impl Iterator<Item = View> {
        let live = self.live_view().moment;
        let next = heard.map_or(0, |heard| heard.position + 1);
        let moments = (next..=live.position).map(move |position| Moment { position, ..live });
        moments.map(|moment| self.hand.view_then(moment).expect("a moment play came to"))
    }

    /// The earlier moment on show, while the owner looks back.
    pub fn looking_back(&self) -> Option<&View> {
        self.looking_back.as_ref()
    }

    pub fn help(&self) -> &Help {
        &self.help
    }

    /// What the moment on show waits for. An earlier moment waits for nothing but the owner's
    /// decision, if it was theirs.
    pub fn next(&self) -> Next {
        match &self.looking_back {
            Some(then) if then.choices.is_some() => Next::YourDecision,
            Some(_) => Next::Continue,
            None => self.hand.next(),
        }
    }

    /// What the live moment waits for, whatever is on show.
    pub fn next_live(&self) -> Next {
        self.hand.next()
    }

    /// A decision on show, in this try.
    pub fn asked(&self, moment: Moment) -> Asked {
        Asked {
            tries: self.tries,
            moment,
        }
    }

    /// Everyone's stack before the blinds of this hand.
    pub fn opening(&self) -> BTreeMap<Seat, Chips> {
        let start = Moment {
            position: 0,
            ..self.live_view().moment
        };
        let start = self.hand.view_then(start).expect("the start of the hand");
        let stacks = start.members.iter();
        stacks.map(|(seat, member)| (*seat, member.stack)).collect()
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
                decision: self.asked(Moment {
                    position,
                    ..view.moment
                }),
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

    /// What the game says of the wager on show, without placing it. Nothing is sized while the
    /// owner looks back.
    pub fn preview(&self) -> Option<Result<Preview, Refusal>> {
        let (wager, _) = self.wager()?;
        let decision = self.view().decision?.moment;
        self.looking_back.is_none().then_some(())?;
        Some(self.hand.preview(decision, wager.to(self.total()?)))
    }

    /// The total of a bet or a raise that Help works with: the one on show, or at an earlier
    /// moment the least, as it stood when the decision came.
    pub fn sizing(&self) -> Option<u32> {
        match self.looking_back {
            Some(_) => self.wager().map(|(_, sizes)| sizes.least.total),
            None => self.total(),
        }
    }

    /// What the owner's `action` at the decision on show would cost, and where the betting
    /// would stand after it, as the game previews it, also at an earlier decision. Nothing while
    /// the decision is not theirs or the game would refuse it.
    pub fn then(&self, action: Action) -> Option<Preview> {
        let decision = self.choices().and(self.view().decision)?.moment;
        let preview = match self.looking_back {
            Some(_) => self.hand.preview_then(decision, action),
            None => self.hand.preview(decision, action),
        };
        preview.ok()
    }

    pub fn press(&mut self, press: Press) {
        if self.paused && !matches!(press, Press::Resume) {
            return;
        }
        // Nothing goes on, and nothing is placed or sized, while the table is out of reach.
        let plays = matches!(
            press,
            Press::Continue | Press::Act { .. } | Press::Wager { .. } | Press::Amount(_)
        );
        if self.frozen() && plays {
            return;
        }
        // A press drawn in an earlier try answers nothing in this one.
        if let Press::Act { decision, .. } | Press::Wager { decision, .. } = press
            && decision.tries != self.tries
        {
            return;
        }
        match press {
            Press::Continue => {
                self.hand.go_on();
                self.new_moment();
            }
            Press::Act { decision, action } => self.submit(decision.moment, action),
            Press::Wager { decision, wager } => {
                let decision = decision.moment;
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
                self.reading.example = 0;
                self.reading.help = 0.0;
            }
            Press::CloseHelp => self.help_open = false,
            Press::AnotherExample => self.reading.example += 1,
            Press::Pause => self.paused = true,
            Press::Resume => self.paused = false,
            Press::Earlier => self.look_back(1),
            Press::Later => self.look_back(-1),
            Press::BackToNow => {
                self.looking_back = None;
                self.reading = self.reading_now.take().unwrap_or(Reading::AFRESH);
                self.help = Help::of(self.view());
            }
            Press::Leave if self.next_live() == Next::HandOver => self.left = true,
            Press::Leave => self.leaving = !self.leaving,
            Press::PlayAgain if self.next_live() == Next::HandOver && !self.leaving => {
                self.play_again();
            }
            Press::PlayAgain | Press::Next(_) => {}
        }
    }

    /// Shows the moment `by` before the one on show, or after it, as long as it is earlier than
    /// the live one. What the owner has set at the live moment waits as it is.
    fn look_back(&mut self, by: isize) {
        let live = self.live_view().moment;
        let shown = self.view().moment.position;
        let Some(position) = shown.checked_add_signed(-by) else {
            return;
        };
        if position >= live.position {
            return;
        }
        let moment = Moment { position, ..live };
        if self.looking_back.is_none() {
            self.reading_now = Some(self.reading);
        }
        self.looking_back = self.hand.view_then(moment);
        self.shown_afresh();
    }

    /// The same hand dealt afresh, with nothing carried over from this try.
    pub fn play_again(&mut self) {
        let tries = self.tries + 1;
        *self = Table {
            tries,
            ..Table::with(self.deal.clone())
        };
    }

    /// Another moment is on show: its Help, the history at its end, and Help at its top and
    /// first example.
    fn shown_afresh(&mut self) {
        self.help = Help::of(self.view());
        self.reading = Reading::AFRESH;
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
        self.shown_afresh();
        self.refusal = None;
        self.amount = match self.wager() {
            Some((_, sizes)) => sizes.least.total.to_string(),
            None => String::new(),
        };
        self.amount_set = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worked() -> Table {
        Table::with(Arc::new(StagedHand::start))
    }

    /// Continues past the blinds and the two calls to A's first decision.
    fn to_your_decision(table: &mut Table) -> Moment {
        while table.next() == Next::Continue {
            table.press(Press::Continue);
        }
        table.view().decision.expect("A decides").moment
    }

    /// Spec #36: "Replay starts a fresh instance [...] Discard input from the old instance even
    /// if a decision looks identical."
    #[test]
    fn a_press_from_an_earlier_try_answers_nothing() {
        let mut table = worked();
        let decision = to_your_decision(&mut table);
        let call = Press::Act {
            decision: table.asked(decision),
            action: Action::Call,
        };
        let fold = Press::Act {
            decision: table.asked(decision),
            action: Action::Fold,
        };
        table.press(fold);
        while table.next() == Next::Continue {
            table.press(Press::Continue);
        }
        assert_eq!(table.next(), Next::HandOver);
        table.press(Press::PlayAgain);
        assert_eq!(table.tries, 1);
        let again = to_your_decision(&mut table);
        assert_eq!(again, decision, "the decision looks the same");

        table.press(call);
        assert_eq!(table.view().moment, again, "the old press placed nothing");
        assert_eq!(table.refusal, None, "and was not even refused");
        let call = Press::Act {
            decision: table.asked(again),
            action: Action::Call,
        };
        table.press(call);
        assert!(
            table.view().moment.position > again.position,
            "a fresh one is"
        );
    }

    /// Issue #40: "Pause and review freeze public play." Looking back goes on with nothing and
    /// places nothing, and the live moment is as it was left.
    #[test]
    fn looking_back_freezes_play() {
        let mut table = worked();
        let decision = to_your_decision(&mut table);
        table.press(Press::Amount(10));
        table.press(Press::Earlier);
        let then = table.view().moment;
        assert_eq!(then.position + 1, decision.position, "the moment before");
        assert_eq!(table.live_view().moment, decision);
        let call = Press::Act {
            decision: table.asked(decision),
            action: Action::Call,
        };
        for press in [Press::Continue, call, Press::Amount(4)] {
            table.press(press);
            assert_eq!(table.view().moment, then, "{press:?} changed nothing");
        }
        table.press(Press::Later);
        assert_eq!(table.view().moment, then, "no later than the live one");
        table.press(Press::Earlier);
        assert_eq!(table.view().moment.position + 2, decision.position);
        table.press(Press::BackToNow);
        assert_eq!(table.view().moment, decision);
        assert_eq!(table.amount, "10", "what was set waits");
    }

    /// Spec #36, story 42: "review earlier moments read-only and return to the same decision and
    /// reading position". Where the history and Help were scrolled, and Help's example, wait
    /// at the live moment while the owner looks back.
    #[test]
    fn back_to_now_keeps_the_reading_position() {
        let mut table = worked();
        to_your_decision(&mut table);
        table.press(Press::OpenHelp);
        table.press(Press::AnotherExample);
        table.press(Press::AnotherExample);
        table.reading.help = 120.0;
        table.press(Press::CloseHelp);
        table.reading.history = 66.0;
        let reading = table.reading;
        table.press(Press::Earlier);
        assert_eq!(table.reading.example, 0, "an earlier moment starts afresh");
        table.press(Press::Earlier);
        table.press(Press::Later);
        table.press(Press::BackToNow);
        assert_eq!(table.reading, reading);
    }

    /// Issue #40: "Pause and review freeze public play", and #39: Help suppresses Next and
    /// Space. Nothing goes on or is placed while the table is out of reach.
    #[test]
    fn nothing_goes_on_while_help_covers_the_table() {
        let mut table = worked();
        table.press(Press::OpenHelp);
        assert!(table.frozen());
        let before = table.view().moment;
        table.press(Press::Continue);
        assert_eq!(
            table.view().moment,
            before,
            "Continue under Help did nothing"
        );
        table.press(Press::CloseHelp);
        assert!(!table.frozen());
        table.press(Press::Continue);
        assert_ne!(table.view().moment, before);
    }
}
