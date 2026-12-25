//! What the owner can do at the window, and what they have on show. The staged hand or the running
//! evening, and the game behind both, decide what follows.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use bevy::prelude::*;
use poker_unfolded::{
    Action, BetweenHands, Chips, Choice, Choices, Cost, Event, Help, Moment, Preview, Refusal,
    Seat, Seed, Sizes, View,
};
use poker_words as words;
use running_evening::{RunningEvening, Seats, State, WaitsFor};
use staged_hand::{Next, StagedHand, YOU};

use crate::scrolling::LongText;

use crate::report::Control;

/// Deals the staged hand afresh, from the opening stacks and blinds.
pub type Deal = Arc<dyn Fn() -> StagedHand + Send + Sync>;

/// An evening for the window to run, with whoever plays the members.
pub struct Underway {
    pub evening: RunningEvening,
    pub seats: Box<dyn Seats + Send + Sync>,
    /// Gives the seed that shuffles the next hand, or nothing if it could not get one.
    pub seeds: Box<dyn FnMut() -> Option<Seed> + Send + Sync>,
    pub label: Label,
}

/// What the top of the window says the play is, so that nobody takes it for something else.
#[derive(Clone, Copy)]
pub struct Label {
    pub pill: &'static str,
    pub line: &'static str,
}

const STAGED: Label = Label {
    pill: "Staged hand",
    line: "the cards and the others\u{2019} answers are prepared",
};

/// What is played at the table.
enum Play {
    /// The staged hand. Each public event waits for the owner to continue.
    Staged { hand: Box<StagedHand>, deal: Deal },
    /// An evening. Its events come on show by themselves.
    Evening(Box<Underway>),
}

/// What the owner can do once the hand is over, beside leaving.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Afterwards {
    /// The staged hand once more.
    PlayAgain,
    /// The next hand after the one with this number.
    Deal { after: u32 },
    /// So many chips after losing everything in the hand with this number.
    BuyIn { after: u32, chips: Chips },
}

/// The hand on show and everything the owner has set beside it.
#[derive(Resource)]
pub struct Table {
    play: Play,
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

/// Where the owner is reading: how far the public history and each column are scrolled down, and
/// which of Help's examples is on show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub history: f32,
    /// Which of Help's examples is on show, counted from the first.
    pub example: usize,
    help: f32,
    settled: f32,
}

impl Reading {
    /// A moment shown afresh: the history at its end, Help at its top and first example.
    const AFRESH: Reading = Reading {
        history: THE_END,
        example: 0,
        help: 0.0,
        settled: 0.0,
    };

    pub fn place(&self, column: LongText) -> f32 {
        match column {
            LongText::Help => self.help,
            LongText::Settled => self.settled,
        }
    }

    pub fn place_mut(&mut self, column: LongText) -> &mut f32 {
        match column {
            LongText::Help => &mut self.help,
            LongText::Settled => &mut self.settled,
        }
    }
}

/// Past the end of any history. The layout brings it back to the end, and keeps it there when
/// the history grows.
pub const THE_END: f32 = 100_000.0;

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
    /// Says that the owner leaves once this hand is over, or takes that back.
    LeaveAfter {
        hand: u32,
    },
    /// Leaves now that the hand is over. It is another press than the one before the end,
    /// so none that was meant for that one leaves.
    Leave,
    /// Deals the same hand afresh, once it is over.
    PlayAgain,
    /// Deals the next hand of the evening after the one with this number.
    Deal {
        after: u32,
    },
    /// Buys in again after the hand with this number.
    BuyIn {
        after: u32,
    },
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
        let hand = Box::new(deal());
        Self::showing(Help::of(hand.view()), Play::Staged { hand, deal })
    }

    /// The table with this evening.
    pub fn at(underway: Underway) -> Self {
        let help = Help::of(underway.evening.view());
        Self::showing(help, Play::Evening(Box::new(underway)))
    }

    fn showing(help: Help, play: Play) -> Self {
        Table {
            help,
            play,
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
        self.looking_back.as_ref().unwrap_or(self.live_view())
    }

    /// The live moment, whatever is on show.
    pub fn live_view(&self) -> &View {
        match &self.play {
            Play::Staged { hand, .. } => hand.view(),
            Play::Evening(it) => it.evening.view(),
        }
    }

    /// What the owner knew at an earlier moment of the hand on show.
    fn view_then(&self, moment: Moment) -> Option<View> {
        match &self.play {
            Play::Staged { hand, .. } => hand.view_then(moment),
            Play::Evening(it) => it.evening.view_then(moment),
        }
    }

    /// Whether public events come on show by themselves, as in an evening. In the staged hand
    /// each one waits for the owner.
    pub fn runs_by_itself(&self) -> bool {
        matches!(self.play, Play::Evening(_))
    }

    pub fn label(&self) -> Label {
        match &self.play {
            Play::Staged { .. } => STAGED,
            Play::Evening(it) => it.label,
        }
    }

    /// Lets the evening run on up to `now`, unless the table is out of reach. Says whether
    /// that changed anything on show.
    pub fn pass(&mut self, now: Duration) -> bool {
        let frozen = self.frozen();
        let Play::Evening(it) = &mut self.play else {
            return false;
        };
        let shows = |evening: &RunningEvening| {
            let waits_for = (evening.waits_for(), evening.between_hands());
            (evening.view().moment, waits_for)
        };
        let before = shows(&it.evening);
        it.evening.hold(frozen);
        it.evening.pass(now, &mut *it.seats);
        let after = shows(&it.evening);
        if after.0 != before.0 {
            self.came_on_show();
        }
        // What only the table shows is drawn once it is in reach again.
        after != before && !frozen
    }

    /// When the evening goes on by itself, if nothing else happens before.
    pub fn due(&self) -> Option<Duration> {
        match &self.play {
            Play::Staged { .. } => None,
            Play::Evening(it) => it.evening.due(&*it.seats),
        }
    }

    /// The member whose answer the live moment waits for, and how it is with them.
    pub fn waits_for(&self) -> Option<(Seat, State)> {
        let Play::Evening(it) = &self.play else {
            return None;
        };
        match it.evening.waits_for() {
            WaitsFor::Answer(seat, state) if self.looking_back.is_none() => Some((seat, state)),
            _ => None,
        }
    }

    /// What the owner can do now that the hand is over. Nothing while it is not, or while a
    /// member still has to answer.
    pub fn afterwards(&self) -> Option<Afterwards> {
        let view = self.live_view();
        let after = view.moment.hand;
        match &self.play {
            _ if self.leaving => None,
            Play::Staged { hand, .. } => {
                (hand.next() == Next::HandOver).then_some(Afterwards::PlayAgain)
            }
            Play::Evening(it) => match it.evening.waits_for() {
                _ if self.looking_back.is_some() => None,
                WaitsFor::Deal => Some(Afterwards::Deal { after }),
                WaitsFor::YourBuyIn => match view.choices_between_hands.as_ref()?.rebuy {
                    Choice::Offered(chips) => Some(Afterwards::BuyIn { after, chips }),
                    Choice::Closed(_) => None,
                },
                _ => None,
            },
        }
    }

    /// What the owner knew at each moment after `heard`, a moment of this try, in order and up to
    /// the live one. Without `heard`, it starts with the hand.
    pub fn since(&self, heard: Option<Moment>) -> impl Iterator<Item = View> {
        let live = self.live_view().moment;
        let next = heard.map_or(0, |heard| heard.position + 1);
        let moments = (next..=live.position).map(move |position| Moment { position, ..live });
        moments.map(|moment| self.view_then(moment).expect("a moment play came to"))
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
            None => self.next_live(),
        }
    }

    /// What the live moment waits for, whatever is on show. In an evening that runs by itself,
    /// what is said to continue needs no press.
    pub fn next_live(&self) -> Next {
        match &self.play {
            Play::Staged { hand, .. } => hand.next(),
            Play::Evening(it) => match it.evening.waits_for() {
                WaitsFor::YourDecision => Next::YourDecision,
                _ if it.evening.view().settlement.is_some() => Next::HandOver,
                _ => Next::Continue,
            },
        }
    }

    /// Whether the owner can leave now. In an evening the hand ends by itself, so that
    /// comes a moment later than the end.
    pub fn can_leave(&self) -> bool {
        match &self.play {
            Play::Staged { .. } => self.next_live() == Next::HandOver,
            Play::Evening(it) => it.evening.between_hands(),
        }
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
        let start = self.view_then(start).expect("the start of the hand");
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
        Some(self.preview_of(decision, wager.to(self.total()?)))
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
            Some(_) => match &self.play {
                Play::Staged { hand, .. } => hand.preview_then(decision, action),
                Play::Evening(it) => it.evening.preview_then(decision, action),
            },
            None => self.preview_of(decision, action),
        };
        preview.ok()
    }

    fn preview_of(&self, decision: Moment, action: Action) -> Result<Preview, Refusal> {
        match &self.play {
            Play::Staged { hand, .. } => hand.preview(decision, action),
            Play::Evening(it) => it.evening.preview(decision, action),
        }
    }

    pub fn press(&mut self, press: Press) {
        if self.paused && !matches!(press, Press::Resume) {
            return;
        }
        // Nothing goes on, and nothing is placed or sized, while the table is out of reach.
        let plays = matches!(
            press,
            Press::Continue
                | Press::Act { .. }
                | Press::Wager { .. }
                | Press::Amount(_)
                | Press::Deal { .. }
                | Press::BuyIn { .. }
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
                if let Play::Staged { hand, .. } = &mut self.play {
                    hand.go_on();
                    self.new_moment();
                }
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
            Press::LeaveAfter { hand }
                if self.next_live() != Next::HandOver && self.live_view().moment.hand == hand =>
            {
                self.leaving = !self.leaving;
            }
            Press::Leave if self.can_leave() => self.left = true,
            Press::PlayAgain if self.afterwards() == Some(Afterwards::PlayAgain) => {
                self.play_again();
            }
            Press::Deal { after } if self.afterwards() == Some(Afterwards::Deal { after }) => {
                self.next_hand();
            }
            Press::BuyIn { after } if matches!(self.afterwards(), Some(Afterwards::BuyIn { after: now, .. }) if now == after) =>
            {
                self.buy_in(after);
            }
            // A press that comes late finds nothing to do.
            Press::LeaveAfter { .. }
            | Press::Leave
            | Press::PlayAgain
            | Press::Deal { .. }
            | Press::BuyIn { .. }
            | Press::Next(_) => {}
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
        self.looking_back = self.view_then(moment);
        self.shown_afresh();
    }

    /// The same hand dealt afresh, with nothing carried over from this try.
    pub fn play_again(&mut self) {
        let Play::Staged { deal, .. } = &self.play else {
            return;
        };
        let tries = self.tries + 1;
        *self = Table {
            tries,
            ..Table::with(deal.clone())
        };
    }

    fn next_hand(&mut self) {
        let Play::Evening(it) = &mut self.play else {
            return;
        };
        match (it.seeds)() {
            Some(seed) => {
                let hand = it.evening.view().moment.hand;
                if it.evening.deal(hand, seed) {
                    self.new_moment();
                }
            }
            None => self.refusal = Some(words::NOT_SHUFFLED.to_owned()),
        }
    }

    fn buy_in(&mut self, after: u32) {
        if let Play::Evening(it) = &mut self.play
            && it.evening.choose(after, BetweenHands::Rebuy).is_ok()
        {
            self.came_on_show();
        }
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
        let judged = match &mut self.play {
            Play::Staged { hand, .. } => hand.submit(decision, action),
            Play::Evening(it) => it.evening.submit(decision, action),
        };
        match judged {
            Ok(_) if self.runs_by_itself() => self.came_on_show(),
            Ok(_) => self.new_moment(),
            Err(refusal) => {
                let said = words::not_placed(self.view(), decision, action, refusal);
                self.refusal = Some(said);
            }
        }
    }

    /// Another moment of the evening is on show, by itself or after a press of the owner's.
    /// Where they are reading stays, and an amount starts afresh only at a decision of
    /// theirs, which is new.
    fn came_on_show(&mut self) {
        self.help = Help::of(self.view());
        self.refusal = None;
        if let Some((_, sizes)) = self.wager() {
            self.amount = sizes.least.total.to_string();
            self.amount_set = true;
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
