use std::collections::BTreeMap;
use std::time::Duration;

use poker_unfolded::{
    Action, BetweenHands, Blind, Chips, Cost, Evening, Event, Moment, Preview, Refusal, Seat, Seed,
    Submission, SubmissionBetweenHands, View,
};

use crate::seats::{Answer, Asks, Happened, Question, Refused, Reply, Seats};

/// How long an action stays on show, at the least, before the next public event follows.
const ACTION_STAYS: Duration = Duration::from_secs(1);

/// The same for new cards, wherever they come, and for a pot that is awarded.
const CARDS_STAY: Duration = Duration::from_secs(2);

/// How long a member can be silent before they count as dozed off.
const PATIENCE: Duration = Duration::from_secs(120);

/// How many answers to one question can be refused before the member counts as dozed off.
const TRIES: u32 = 3;

/// One evening as it runs, and what the owner has on show of it.
pub struct RunningEvening {
    evening: Evening,
    you: Seat,
    /// The owner's view at the moment on show, which can be earlier than the evening's latest.
    view: View,
    /// Since when that moment is on show. It counts from the next time that passes, so none that
    /// went by unseen is taken from it.
    shown_at: Option<Duration>,
    /// Whether it has been there for its time.
    stood: bool,
    now: Duration,
    held: bool,
    open: Option<Open>,
    /// How many questions there have been.
    asked: u32,
    /// Every public event that has been on show this evening.
    public: Vec<Happened>,
    /// How many of them each member had been told when they were last asked.
    told: BTreeMap<Seat, usize>,
}

/// The question that has no answer yet.
struct Open {
    question: Question,
    asked_at: Duration,
    refused: u32,
}

/// What the evening waits for at the moment on show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitsFor {
    /// Only time. The next public event follows by itself, or the last one has not had its time
    /// yet and the owner cannot go on.
    Time,
    /// The answer of this member.
    Answer(Seat, State),
    /// The owner's own decision, which only [`RunningEvening::submit`] answers.
    YourDecision,
    /// The hand is over and the owner has no chips. They buy in again or leave.
    YourBuyIn,
    /// The hand is over, and [`RunningEvening::deal`] starts the next.
    Deal,
    /// The evening is over.
    Nothing,
}

/// How it is with a member who has been asked something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Thinking,
    /// They have been silent for two minutes, or three answers to this question were refused.
    /// Nothing is decided for them, and an answer that still comes counts.
    DozedOff,
}

impl RunningEvening {
    /// Runs this evening from the start of its first hand, with the owner at `you`.
    pub fn start(evening: Evening, you: Seat) -> Self {
        let opening = Moment {
            hand: 1,
            position: 0,
        };
        let view = evening.view_at(you, opening);
        RunningEvening {
            view: view.expect("the owner is seated"),
            evening,
            you,
            shown_at: None,
            stood: false,
            now: Duration::ZERO,
            held: false,
            open: None,
            asked: 0,
            public: Vec::new(),
            told: BTreeMap::new(),
        }
    }

    /// What the owner may know at the moment on show, and nothing from any later one.
    pub fn view(&self) -> &View {
        &self.view
    }

    /// What the owner knew at `moment`, if it is the moment on show or an earlier one of this
    /// hand. Nothing later is told, even where the game has already reached it.
    pub fn view_then(&self, moment: Moment) -> Option<View> {
        self.shown_by_now(moment)
            .then(|| self.evening.view_at(self.you, moment))
            .flatten()
    }

    pub fn waits_for(&self) -> WaitsFor {
        if self.next_view().is_some() {
            return WaitsFor::Time;
        }
        if let Some(open) = &self.open {
            return WaitsFor::Answer(open.question.seat, self.state(open));
        }
        match self.view.decision {
            Some(decision) if decision.seat == self.you => WaitsFor::YourDecision,
            None if self.evening.is_over() => WaitsFor::Nothing,
            // Whoever is next is asked as soon as time passes.
            _ if let Some((seat, _)) = self.to_ask() => WaitsFor::Answer(seat, State::Thinking),
            // What the owner can press now was not there a moment ago, so it is not there yet: a
            // press that was meant for what stood in its place finds nothing.
            _ if !self.stood => WaitsFor::Time,
            None if self.view.members[&self.you].stack == 0 => WaitsFor::YourBuyIn,
            _ => WaitsFor::Deal,
        }
    }

    /// The hand is over and the owner has had the time to see how it ended. From then on they can
    /// leave, whoever still has to say something before the next hand.
    pub fn can_leave(&self) -> bool {
        let between_hands = matches!(
            self.view.history.last(),
            Some(Event::ToppedUp { .. } | Event::Rebought { .. } | Event::Left { .. })
        );
        self.view.settlement.is_some() && (self.stood || between_hands)
    }

    /// Lets time pass up to `now`. It takes the answers that have come, shows the next public
    /// event if that is due, and asks the next member once everything has been on show. It never
    /// answers for anyone.
    pub fn pass(&mut self, now: Duration, seats: &mut dyn Seats) {
        self.now = self.now.max(now);
        let shown_at = *self.shown_at.get_or_insert(self.now);
        for answer in seats.answers(self.now) {
            if let Err(why) = self.take(&answer) {
                seats.refuse(&answer, why, self.now);
            }
        }
        if self.evening.is_over()
            && let Some(open) = self.open.take()
        {
            seats.withdraw(open.question.number);
        }
        if self.held {
            return;
        }
        if self.now >= shown_at + stays(&self.view) {
            match self.show_next() {
                true => self.shown_at = Some(self.now),
                false => self.stood = true,
            }
        }
        if self.next_view().is_none()
            && self.open.is_none()
            && let Some((seat, asks)) = self.to_ask()
        {
            let now = self.now;
            seats.ask(self.ask(seat, asks), now);
        }
    }

    /// When [`Self::pass`] has something to do without anything else happening before.
    pub fn due(&self, seats: &dyn Seats) -> Option<Duration> {
        let next_event = self.next_view().is_some();
        // The last event of a hand has something to follow too: what the owner can do then.
        let follows = next_event || self.view.settlement.is_some() && !self.stood;
        let follows =
            (follows && !self.held).then(|| self.shown_at.unwrap_or(self.now) + stays(&self.view));
        let to_ask = self.open.is_none() && !self.held && !next_event;
        let ask = (to_ask && self.to_ask().is_some()).then_some(self.now);
        let thinking = self.open.as_ref();
        let thinking = thinking.filter(|open| self.state(open) == State::Thinking);
        let doze = thinking.map(|open| open.asked_at + PATIENCE);
        let due = [follows, ask, doze, seats.next_answer()];
        due.into_iter().flatten().min()
    }

    /// While the evening is held nothing new comes on show and nobody new is asked. An answer that
    /// arrives counts, and comes on show afterwards.
    pub fn hold(&mut self, held: bool) {
        self.held = held;
    }

    // ---- The owner's decisions ----

    /// What `action` would cost the owner at this decision and where the betting would stand
    /// after it, or why the game would refuse it.
    pub fn preview(&self, decision: Moment, action: Action) -> Result<Preview, Refusal> {
        self.up_to_date()?;
        self.evening.preview(self.yours(decision, action))
    }

    /// The same for a decision on show or an earlier one of this hand, as it stood then. It
    /// places nothing.
    pub fn preview_then(&self, decision: Moment, action: Action) -> Result<Preview, Refusal> {
        if !self.shown_by_now(decision) {
            return Err(Refusal::NotThePendingDecision);
        }
        self.evening.preview_at(self.yours(decision, action))
    }

    /// The owner's action for the decision they were shown, which comes on show at once. The
    /// game accepts it once, and a refusal changes nothing.
    pub fn submit(&mut self, decision: Moment, action: Action) -> Result<Cost, Refusal> {
        self.up_to_date()?;
        let cost = self.evening.submit(self.yours(decision, action))?;
        self.show_next();
        Ok(cost)
    }

    /// What the owner does after the hand with this number, which comes on show at once. It is
    /// refused until they have seen how the hand ended, and a refusal changes nothing.
    pub fn choose(&mut self, after_hand: u32, choice: BetweenHands) -> Result<Chips, Refusal> {
        self.up_to_date()?;
        if !self.can_leave() {
            return Err(Refusal::HandBeingPlayed);
        }
        let chips = self.evening.submit_between_hands(SubmissionBetweenHands {
            after_hand,
            seat: self.you,
            choice,
        })?;
        self.show_next();
        Ok(chips)
    }

    /// Starts the next hand with a deck shuffled from `seed`, if the evening waits for it. Says
    /// whether it did.
    pub fn deal(&mut self, seed: Seed) -> bool {
        if self.waits_for() != WaitsFor::Deal || self.evening.next_live_hand(seed).is_err() {
            return false;
        }
        let opening = Moment {
            hand: self.view.moment.hand + 1,
            position: 0,
        };
        let view = self.evening.view_at(self.you, opening);
        self.put_on_show(view.expect("the owner plays the next hand"));
        true
    }

    fn yours(&self, decision: Moment, action: Action) -> Submission {
        Submission {
            decision,
            seat: self.you,
            action,
        }
    }

    /// The evening can already wait for the owner's next decision while an earlier moment is on
    /// show. Nobody answers a decision they have not been shown, so it is not pending yet.
    fn up_to_date(&self) -> Result<(), Refusal> {
        match self.next_view() {
            None => Ok(()),
            Some(_) => Err(Refusal::NotThePendingDecision),
        }
    }

    // ---- What is on show ----

    fn shown_by_now(&self, moment: Moment) -> bool {
        let shown = self.view.moment;
        moment.hand == shown.hand && moment.position <= shown.position
    }

    /// The moment after the one on show, if the evening has come to it.
    fn next_view(&self) -> Option<View> {
        let shown = self.view.moment;
        let next = Moment {
            position: shown.position + 1,
            ..shown
        };
        self.evening.view_at(self.you, next)
    }

    /// Shows the moment after the one on show, if there is one, and says whether it did.
    fn show_next(&mut self) -> bool {
        let Some(view) = self.next_view() else {
            return false;
        };
        let event = view.history.last().expect("what led to it").clone();
        let hand = view.moment.hand;
        self.public.push(Happened { hand, event });
        self.put_on_show(view);
        true
    }

    /// Its time begins when time next passes.
    fn put_on_show(&mut self, view: View) {
        self.view = view;
        self.shown_at = None;
        self.stood = false;
    }

    // ---- Asking and answering ----

    fn state(&self, open: &Open) -> State {
        match open.refused >= TRIES || self.now >= open.asked_at + PATIENCE {
            true => State::DozedOff,
            false => State::Thinking,
        }
    }

    /// Who is to be asked now, with everything on show and no question open.
    fn to_ask(&self) -> Option<(Seat, Asks)> {
        if self.evening.is_over() {
            return None;
        }
        match self.view.decision {
            Some(decision) if decision.seat == self.you => None,
            Some(decision) => Some((decision.seat, Asks::Decide(decision.moment))),
            None => {
                let after_hand = self.view.moment.hand;
                let seat = self.without_chips()?;
                Some((seat, Asks::BuyInOrLeave { after_hand }))
            }
        }
    }

    /// The first member clockwise after the owner who has no chips, once the hand is settled.
    fn without_chips(&self) -> Option<Seat> {
        self.view.choices_between_hands.as_ref()?;
        let others = self.view.members.iter();
        let mut broke = others
            .filter(|(seat, member)| **seat != self.you && member.stack == 0)
            .map(|(seat, _)| *seat);
        let first = broke.clone().find(|seat| *seat > self.you);
        first.or_else(|| broke.next())
    }

    fn ask(&mut self, seat: Seat, asks: Asks) -> &Question {
        self.asked += 1;
        let view = self.evening.view(seat).expect("whoever is asked is seated");
        let told = self.told.insert(seat, self.public.len()).unwrap_or(0);
        let open = self.open.insert(Open {
            question: Question {
                number: self.asked,
                seat,
                asks,
                view,
                since: self.public[told..].to_vec(),
            },
            asked_at: self.now,
            refused: 0,
        });
        &open.question
    }

    /// Takes an answer whole, or refuses it and changes nothing.
    fn take(&mut self, answer: &Answer) -> Result<(), Refused> {
        let open = self.open.as_mut().ok_or(Refused::NotOpen)?;
        let question = &open.question;
        if answer.question != question.number {
            return Err(Refused::NotOpen);
        }
        if answer.seat != question.seat {
            return Err(Refused::NotAskedOfYou);
        }
        let seat = question.seat;
        let judged = match (question.asks, answer.reply) {
            (Asks::Decide(decision), Reply::Act(action)) => {
                let submission = Submission {
                    decision,
                    seat,
                    action,
                };
                self.evening.submit(submission).map(drop)
            }
            (Asks::BuyInOrLeave { after_hand }, Reply::BetweenHands(choice)) => {
                let submission = SubmissionBetweenHands {
                    after_hand,
                    seat,
                    choice,
                };
                self.evening.submit_between_hands(submission).map(drop)
            }
            _ => {
                open.refused += 1;
                return Err(Refused::NotWhatWasAsked);
            }
        };
        match judged {
            Ok(()) => {
                self.open = None;
                Ok(())
            }
            Err(refusal) => {
                open.refused += 1;
                Err(Refused::ByTheGame(refusal))
            }
        }
    }
}

/// How long the moment on show stays before the next. A pot that is awarded turns other cards gold.
fn stays(view: &View) -> Duration {
    match view.history.last() {
        Some(Event::BoardDealt { .. } | Event::Showdown { .. } | Event::PotAwarded(_)) => {
            CARDS_STAY
        }
        // The private cards come with the big blind.
        Some(Event::BlindPosted {
            blind: Blind::Big, ..
        }) => CARDS_STAY,
        _ => ACTION_STAYS,
    }
}
