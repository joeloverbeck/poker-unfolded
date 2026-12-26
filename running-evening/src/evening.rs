use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use poker_unfolded::{
    Action, BetweenHands, Blind, Chips, Cost, Evening, Event, Member, Moment, Preview, Refusal,
    Seat, Seed, Submission, SubmissionBetweenHands, View,
};

use crate::hall::{Arrival, Arrivals};
use crate::introduction::Introduction;
use crate::seats::{Afterwards, Answer, Asks, Happened, Question, Refused, Reply, Seats};
use crate::standing::{self, Doing, Ending, Standing};
use crate::talk::{self, Expression, Face, Floor, Line, Said, To, Unsayable};

/// How long an action stays on show, at the least, before the next public event follows.
const ACTION_STAYS: Duration = Duration::from_secs(1);

/// The same for new cards, wherever they come, and for a pot that is awarded.
const CARDS_STAY: Duration = Duration::from_secs(2);

/// How long a member can be silent before they count as dozed off, and how long they can be on
/// their way before they are unable to come.
pub(crate) const PATIENCE: Duration = Duration::from_secs(120);

/// How many answers to one question can be refused before the member counts as dozed off.
const TRIES: u32 = 3;

/// One evening as it runs, and what the owner has on show of it.
pub struct RunningEvening {
    evening: Evening,
    you: Seat,
    /// Everyone who has sat down, as they were before the first hand.
    sat_down: BTreeMap<Seat, Member>,
    /// What everybody lets the others know about themselves, if they came by the hall.
    introductions: BTreeMap<Seat, Introduction>,
    /// Which faces a member chooses among. Whoever is not in it has those that everybody has.
    faces: BTreeMap<Seat, BTreeSet<Expression>>,
    /// The members on their way to the table, until the first hand is dealt. The evening stands at
    /// the first moment of that hand meanwhile, before the blinds.
    arrivals: Option<Arrivals>,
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
    /// What each member had been told when they were last asked.
    told: BTreeMap<Seat, Told>,
    /// What each member said last about the time after the hand being played.
    meant: BTreeMap<Seat, Afterwards>,
    /// The line of an answer that was taken, until it comes on show.
    coming: Option<Coming>,
    /// Everything that has been said this evening, in the order it was heard.
    said: Vec<Said>,
    /// How many of those lines came before the hand on show was settled, once it is.
    said_before: usize,
    /// The number of the line that the owner has not read yet. There is never a second.
    unread: Option<u32>,
    floor: Floor,
    /// The questions that no longer matter, until whoever plays the members is told.
    withdrawn: Vec<u32>,
    /// Whether the owner leaves after the hand being played.
    leaving: bool,
    /// The deck of a hand that the owner has asked for and that cannot start yet.
    dealing: Option<Seed>,
    /// Whether the owner ended the evening in the middle of the hand on show.
    cut_short: bool,
    /// Whether the owner has left between two hands. Otherwise the evening ends when nobody else
    /// has stayed.
    left: bool,
}

/// A question that has no answer yet.
pub(crate) struct Open {
    pub(crate) question: Question,
    /// Whether they had been spoken to and not been asked since.
    spoken_to: bool,
    asked_at: Duration,
    pub(crate) refused: u32,
}

impl Open {
    pub(crate) fn state(&self, now: Duration) -> State {
        match self.refused >= TRIES || now >= self.asked_at + PATIENCE {
            true => State::DozedOff,
            false => State::Thinking,
        }
    }

    /// When they count as dozed off, if they do not yet.
    pub(crate) fn dozes_off(&self, now: Duration) -> Option<Duration> {
        (self.state(now) == State::Thinking).then(|| self.asked_at + PATIENCE)
    }
}

/// How many public events and how many lines somebody had been told.
#[derive(Clone, Copy, Default)]
struct Told {
    events: usize,
    lines: usize,
}

/// A line that waits to be shown, and what its speaker was asked. Together with an action, a buy-in
/// or going home it comes on show as that does, and otherwise by itself.
struct Coming {
    by: Seat,
    asks: Asks,
    /// Whether it answers somebody, who had spoken to them.
    answers: bool,
    line: Line,
}

/// What the evening waits for at the moment on show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitsFor {
    /// Only time. The next public event follows by itself, or the last one has not had its time
    /// yet and the owner cannot go on.
    Time,
    /// Whoever has not taken their seat. No hand is dealt before that.
    Arrivals,
    /// The answer of this member.
    Answer(Seat, State),
    /// The owner, who has not read the line on show.
    Reading,
    /// Something to say from this member, who may also say nothing.
    Words(Seat),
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
        let view = view.expect("the owner is seated");
        RunningEvening {
            sat_down: view.members.clone(),
            introductions: BTreeMap::new(),
            faces: BTreeMap::new(),
            arrivals: None,
            view,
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
            meant: BTreeMap::new(),
            coming: None,
            said: Vec::new(),
            said_before: 0,
            unread: None,
            floor: Floor::default(),
            withdrawn: Vec::new(),
            leaving: false,
            dealing: None,
            cut_short: false,
            left: false,
        }
    }

    /// The same from the moment that the owner has sat down, with the members still on their way.
    pub(crate) fn from_the_hall(
        evening: Evening,
        you: Seat,
        arrivals: Arrivals,
        introductions: BTreeMap<Seat, Introduction>,
        faces: BTreeMap<Seat, BTreeSet<Expression>>,
    ) -> Self {
        let mut evening = Self::start(evening, you);
        evening.sat_down.retain(|seat, _| *seat == you);
        evening.arrivals = Some(arrivals);
        evening.introductions = introductions;
        evening.faces = faces;
        evening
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
        if self.is_over() {
            return WaitsFor::Nothing;
        }
        match self.view.decision {
            Some(decision) if decision.seat == self.you && self.next_view().is_none() => {
                return WaitsFor::YourDecision;
            }
            _ => {}
        }
        // After the hand the owner can go on whatever is said. Only the hand that they have asked
        // for waits for a line that came since.
        let after_the_hand = self.view.settlement.is_some() && self.next_view().is_none();
        if self.unread.is_some() && (!after_the_hand || self.dealing.is_some()) {
            return WaitsFor::Reading;
        }
        if let Some(seat) = self.looks_for_words().filter(|_| !after_the_hand) {
            return WaitsFor::Words(seat);
        }
        if self.coming.is_none() && !self.everybody_is_there() {
            return WaitsFor::Arrivals;
        }
        if self.coming.is_some() || self.next_view().is_some() {
            return WaitsFor::Time;
        }
        if let Some(open) = &self.open
            && open.question.asks != Asks::Speak
        {
            return WaitsFor::Answer(open.question.seat, open.state(self.now));
        }
        match self.view.decision {
            // Whoever is next is asked as soon as time passes.
            _ if let Some((seat, asks)) = self.to_ask()
                && asks != Asks::Speak =>
            {
                WaitsFor::Answer(seat, State::Thinking)
            }
            // What the owner can press now was not there a moment ago, so it is not there yet: a
            // press that was meant for what stood in its place finds nothing.
            _ if !self.stood || self.meant_next().is_some() => WaitsFor::Time,
            None if self.view.members[&self.you].stack == 0 => WaitsFor::YourBuyIn,
            _ => WaitsFor::Deal,
        }
    }

    /// The hand is over and the owner has had the time to see how it ended. From then on they can
    /// top up, buy in, deal and leave, whoever still has to say something before the next hand.
    pub fn between_hands(&self) -> bool {
        let done_something = matches!(
            self.view.history.last(),
            Some(Event::ToppedUp { .. } | Event::Rebought { .. } | Event::Left { .. })
        );
        self.view.settlement.is_some() && (self.stood || done_something)
    }

    /// Lets time pass up to `now`. It takes the answers that have come, shows the next public
    /// event if that is due, and asks the next member once everything has been on show or, for
    /// words, whoever has just been spoken to. It never answers for anyone.
    pub fn pass(&mut self, now: Duration, seats: &mut dyn Seats) {
        self.now = self.now.max(now);
        let shown_at = *self.shown_at.get_or_insert(self.now);
        if self.is_over() {
            self.withdraw();
            let taking_a_seat = self.arrivals.as_mut().map(Arrivals::withdraw);
            self.withdrawn.extend(taking_a_seat.into_iter().flatten());
        } else if let Some(arrivals) = &mut self.arrivals {
            self.withdrawn.extend(arrivals.pass(self.now, seats));
        }
        self.tell_what_is_withdrawn(seats);
        for answer in seats.answers(self.now) {
            if let Err(why) = self.take(&answer) {
                seats.refuse(&answer, why, self.now);
            }
        }
        // The last to go home ends the evening with that. Their words are heard, and there is
        // nothing left to go on with.
        if self.evening.is_over()
            && !self.left
            && let Some(last) = self.coming.take()
        {
            self.hear(last);
            self.unread = None;
        }
        // Whoever finds nothing to say in all that time has said nothing.
        if self.speaks() == Some(State::DozedOff) {
            self.withdraw();
            self.tell_what_is_withdrawn(seats);
        }
        if self.held || self.is_over() {
            return;
        }
        self.ask_to_the_table(seats);
        let had_its_time = self.now >= shown_at + stays(&self.view);
        if had_its_time && self.next_view().is_none() {
            self.stood = true;
        }
        if had_its_time && self.unread.is_none() {
            if let Some(coming) = self.coming.take_if(|it| it.asks == Asks::Speak) {
                self.hear(coming);
            } else if self.looks_for_words().is_none()
                && self.everybody_is_there()
                && self.show_next()
            {
                self.shown_at = Some(self.now);
            }
        }
        if self.unread.is_some() {
            return;
        }
        if self.leaving || self.looks_for_words().is_none() {
            self.go_on_after_the_hand();
        }
        if self.open.is_none()
            && let Some((seat, asks)) = self.to_ask()
        {
            let now = self.now;
            seats.ask(self.ask(seat, asks), now);
        }
    }

    /// When [`Self::pass`] has something to do without anything else happening before.
    pub fn due(&self, seats: &dyn Seats) -> Option<Duration> {
        let arrivals = self.arrivals.as_ref();
        if self.is_over() {
            // A question that is open can be withdrawn.
            let taking_a_seat = arrivals.is_some_and(Arrivals::has_asked);
            let open = self.open.is_some() || taking_a_seat || !self.withdrawn.is_empty();
            return open.then_some(self.now);
        }
        let next_event = self.next_view().is_some() && self.everybody_is_there();
        let words_alone = matches!(&self.coming, Some(coming) if coming.asks == Asks::Speak);
        let goes_on = words_alone || next_event && self.looks_for_words().is_none();
        // The last event of a hand has something to follow too: what the owner can do then.
        let stands = !next_event && self.view.settlement.is_some() && !self.stood;
        let follows = !self.held && (goes_on && self.unread.is_none() || stands);
        let follows = follows.then(|| self.shown_at.unwrap_or(self.now) + stays(&self.view));
        let to_ask = self.open.is_none() && self.to_ask().is_some();
        let to_ask = to_ask || arrivals.is_some_and(|it| !it.here().is_empty());
        let to_ask = to_ask && !self.held;
        let ask = (to_ask || !self.withdrawn.is_empty()).then_some(self.now);
        let doze = self.open.as_ref();
        let doze = doze.and_then(|open| open.dozes_off(self.now));
        let arrive = arrivals.and_then(Arrivals::due);
        let due = [follows, ask, doze, arrive, seats.next_answer()];
        due.into_iter().flatten().min()
    }

    /// While the evening is held nothing new comes on show and nobody new is asked. An answer that
    /// arrives counts, and comes on show afterwards.
    pub fn hold(&mut self, held: bool) {
        self.held = held;
    }

    // ---- Coming to the table ----

    /// How far this member has come. Whoever has left since had taken their seat.
    pub fn arrival(&self, seat: Seat) -> Arrival {
        let arrivals = self.arrivals.as_ref();
        let arrival = arrivals.and_then(|it| it.arrival(seat));
        arrival.unwrap_or(Arrival::Seated)
    }

    /// Whether the first hand has not been dealt, because the evening came from the hall and
    /// somebody still arrives or may still say something. An evening that ended so had no hand.
    pub fn is_arriving(&self) -> bool {
        self.arrivals.is_some()
    }

    /// Calls a member who is unable to come once more. Says whether they are called.
    pub fn call_again(&mut self, seat: Seat) -> bool {
        let over = self.is_over();
        let arrivals = self.arrivals.as_mut().filter(|_| !over);
        arrivals.is_some_and(|it| it.call_again(seat))
    }

    /// Whether nobody has still to take their seat.
    fn everybody_is_there(&self) -> bool {
        let arrivals = self.arrivals.as_ref();
        arrivals.is_none_or(|it| it.awaited().is_empty())
    }

    /// Asks everybody who has arrived to take their seat, all at once and whatever is being said.
    fn ask_to_the_table(&mut self, seats: &mut dyn Seats) {
        let here = self.arrivals.as_ref().map(Arrivals::here);
        for seat in here.into_iter().flatten() {
            let open = self.question(seat, Asks::TakeSeat);
            let arrivals = self.arrivals.as_mut().expect("somebody has arrived");
            seats.ask(arrivals.asked(open), self.now);
        }
    }

    // ---- What is said ----

    /// The face of a member at the moment on show. The owner has none, and nor has a place where
    /// nobody sits.
    pub fn face(&self, seat: Seat) -> Option<Face> {
        let sits = self.view.members.contains_key(&seat) && self.sat_down.contains_key(&seat);
        if seat == self.you || !sits {
            return None;
        }
        let line = self.unread().filter(|line| line.by == seat);
        if let Some(expression) = line.and_then(|line| line.expression) {
            return Some(Face::With(expression));
        }
        let open = self.open.as_ref();
        let open = open.filter(|open| open.question.seat == seat);
        let state = open.map(|open| open.state(self.now));
        // The window already says of whoever comes next that they are thinking.
        let state = state.or(match self.waits_for() {
            WaitsFor::Answer(who, state) if who == seat => Some(state),
            _ => None,
        });
        Some(match state {
            None => Face::With(Expression::AtEase),
            Some(State::Thinking) => Face::Thinking,
            Some(State::DozedOff) => Face::DozedOff,
        })
    }

    /// Everything that has been said this evening, in the order it was heard.
    pub fn said(&self) -> &[Said] {
        &self.said
    }

    /// What has been said since the hand on show was settled. It is empty until then.
    pub fn said_after_the_hand(&self) -> &[Said] {
        match self.view.settlement {
            Some(_) => &self.said[self.said_before..],
            None => &[],
        }
    }

    /// The line on show that the owner has not read yet.
    pub fn unread(&self) -> Option<&Said> {
        let number = self.unread?;
        self.said.iter().find(|said| said.number == number)
    }

    /// The owner has read the line with this number and goes on. Says whether that line was
    /// waiting to be read.
    pub fn read(&mut self, line: u32) -> bool {
        let waits = self.unread == Some(line);
        if waits {
            self.unread = None;
        }
        waits
    }

    /// The owner says something, and everybody hears it. `read` is the line that was on show when
    /// they began to write, which they have read by now. Any other stays unread.
    ///
    /// One member may answer: whoever the words name, else whoever said the line on show, else
    /// whoever has been silent longest.
    pub fn say(&mut self, words: &str, read: Option<u32>) -> Result<(), Unsayable> {
        talk::may_be_said(words)?;
        let others = || self.others().map(|(seat, member)| (seat, &member.name[..]));
        let named = talk::named(words, others());
        let on_show = self.unread().map(|said| said.by);
        let on_show = on_show.filter(|seat| others().any(|(other, _)| other == *seat));
        let last_said = |seat: Seat| self.said.iter().rposition(|said| said.by == seat);
        let silent = || {
            others()
                .map(|(seat, _)| seat)
                .min_by_key(|seat| last_said(*seat))
        };
        let answers = named.or(on_show).or_else(silent);
        self.said.push(Said {
            number: self.said.len() as u32 + 1,
            at: self.view.moment,
            by: self.you,
            to: named.map_or(To::Table, To::Member),
            words: words.to_owned(),
            expression: None,
        });
        if let Some(seat) = answers {
            let goes_on = self.open.is_some() || self.coming.is_some();
            let goes_on = goes_on || self.speaks_next().is_some();
            self.floor.owner_said(seat, goes_on);
        }
        if let Some(line) = read {
            self.read(line);
        }
        Ok(())
    }

    /// The member who looks for something to say.
    pub fn looks_for_words(&self) -> Option<Seat> {
        match &self.open {
            Some(open) => (open.question.asks == Asks::Speak).then_some(open.question.seat),
            // Whoever is next is asked as soon as time passes.
            None => match self.to_ask() {
                Some((seat, Asks::Speak)) => Some(seat),
                _ => None,
            },
        }
    }

    /// Whether the member who looks for something to say has been spoken to, and so looks for an
    /// answer. After a hand everybody gets a chance to speak, also those to whom nobody has said
    /// anything.
    pub fn looks_for_an_answer(&self) -> bool {
        let spoken_to = |seat| match &self.open {
            Some(open) => open.spoken_to,
            None => self.floor.has_spoken_to(seat),
        };
        self.looks_for_words().is_some_and(spoken_to)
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
    /// game accepts it once, and a refusal changes nothing. Whoever acts has read the line on
    /// show, and nobody looks for an answer to it any more.
    pub fn submit(&mut self, decision: Moment, action: Action) -> Result<Cost, Refusal> {
        self.up_to_date()?;
        let cost = self.evening.submit(self.yours(decision, action))?;
        self.stop_talking();
        self.show_next();
        Ok(cost)
    }

    // ---- The owner between hands ----

    /// What the owner does after the hand with this number, which comes on show at once. It is
    /// refused until they have seen how the hand ended, and a refusal changes nothing.
    pub fn choose(&mut self, after_hand: u32, choice: BetweenHands) -> Result<Chips, Refusal> {
        if !self.is_over() && !self.between_hands() {
            return Err(Refusal::HandBeingPlayed);
        }
        let chips = self.evening.submit_between_hands(SubmissionBetweenHands {
            after_hand,
            seat: self.you,
            choice,
        })?;
        self.left = choice == BetweenHands::Leave;
        // What another member has just done can be on its way, and it takes nothing from this.
        while self.show_next() {}
        Ok(chips)
    }

    /// Starts the hand after the one with this number, with a deck shuffled from `seed`: at once
    /// if the evening waits for nothing else, and otherwise by itself as soon as it does. Says
    /// whether it was taken, which it is not while the owner has no chips. Whoever deals has read
    /// the line on show, and nobody looks for something to say any more.
    pub fn deal(&mut self, after_hand: u32, seed: Seed) -> bool {
        let on_show = after_hand == self.view.moment.hand && self.between_hands();
        if self.is_over() || !on_show || self.view.members[&self.you].stack == 0 {
            return false;
        }
        // What somebody has just found to say is not on show yet. It is heard, and play goes on.
        // What comes with a buy-in is shown together with it.
        if let Some(line) = self.coming.take_if(|it| it.asks == Asks::Speak) {
            self.hear(line);
        }
        self.unread = None;
        self.nobody_looks_for_words();
        match self.waits_for() {
            WaitsFor::Deal => self.start_the_next_hand(seed),
            _ => self.dealing = Some(seed),
        }
        true
    }

    /// Whether the owner has asked for the next hand and it cannot start yet.
    pub fn deal_waits(&self) -> bool {
        self.dealing.is_some() && !self.is_over()
    }

    /// Takes back a deal that waits. It does nothing once that hand has started.
    pub fn take_back_deal(&mut self, after_hand: u32) {
        if after_hand == self.view.moment.hand {
            self.dealing = None;
        }
    }

    // ---- Leaving ----

    /// Has the owner leave after the hand with this number, with their whole stack, or takes that
    /// back. Says whether it was taken, which it is until the end of that hand has had its time.
    pub fn leave_after(&mut self, hand: u32, leaving: bool) -> bool {
        let on_show = hand == self.view.moment.hand && !self.between_hands();
        if self.is_over() || !on_show {
            return false;
        }
        self.leaving = leaving;
        true
    }

    /// Whether the owner leaves after the hand being played.
    pub fn is_leaving(&self) -> bool {
        self.leaving
    }

    /// Ends the evening for everyone. If the owner has not seen the end of the hand on show, that
    /// hand counts for nobody.
    pub fn end(&mut self) {
        if self.is_over() {
            return;
        }
        // A line on show stays among all that was said. There is nothing left to go on with.
        self.unread = None;
        if self.view.settlement.is_some() {
            self.leave();
        } else {
            self.cut_short = true;
        }
    }

    /// How the evening ended, once it has. Whoever never came to the table is not in it.
    pub fn ending(&self) -> Option<Ending> {
        let everyone = || self.sat_down.keys().copied();
        let account = |seat| self.evening.account(seat).expect("they sat down");
        if self.cut_short {
            let before = self.before_the_hand();
            let accounts = everyone().map(|seat| {
                let mut account = account(seat);
                if let Some(member) = before.members.get(&seat) {
                    account.taken_away = Some(member.stack);
                }
                (seat, account)
            });
            return Some(Ending {
                unfinished: (!self.is_arriving()).then_some(self.view.moment.hand),
                accounts: accounts.collect(),
                left: self.gone(),
            });
        }
        self.evening.is_over().then(|| Ending {
            unfinished: None,
            accounts: everyone().map(|seat| (seat, account(seat))).collect(),
            left: self.gone(),
        })
    }

    /// Whoever has gone home so far, with the hand they left after.
    fn gone(&self) -> BTreeMap<Seat, u32> {
        // Somebody can have left since the moment on show.
        let mut latest = self.view.clone();
        while let Some(view) = self.evening.view_at(self.you, after(latest.moment)) {
            latest = view;
        }
        // The one who left the owner alone is in no view: with that the owner has left too.
        let alone = self.evening.is_over() && !self.left;
        let others = self.sat_down.iter().filter(|(seat, _)| **seat != self.you);
        let gone = others.filter(|(seat, _)| alone || !latest.members.contains_key(seat));
        let gone = gone.map(|(&seat, person)| {
            let (_, left_after) = standing::so_far(seat, person.stack, &self.public);
            (seat, left_after.unwrap_or(self.view.moment.hand))
        });
        gone.collect()
    }

    fn is_over(&self) -> bool {
        self.cut_short || self.evening.is_over()
    }

    /// The owner leaves with their whole stack, which ends the evening.
    fn leave(&mut self) {
        let left = self.evening.submit_between_hands(SubmissionBetweenHands {
            after_hand: self.view.moment.hand,
            seat: self.you,
            choice: BetweenHands::Leave,
        });
        left.expect("anybody can leave between hands");
        self.left = true;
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
            _ if self.is_over() => Err(Refusal::EveningOver),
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
        self.evening.view_at(self.you, after(self.view.moment))
    }

    /// Shows the moment after the one on show, if there is one, and says whether it did.
    fn show_next(&mut self) -> bool {
        let Some(view) = self.next_view() else {
            return false;
        };
        let event = view.history.last().expect("what led to it").clone();
        let hand = view.moment.hand;
        self.public.push(Happened { hand, event });
        let settles = view.settlement.is_some() && self.view.settlement.is_none();
        self.put_on_show(view);
        if settles {
            let order = self.chances();
            self.floor.opens_after_a_hand(order);
            self.said_before = self.said.len();
        }
        // The first hand is dealt, so nobody is on the way any more.
        self.arrivals = None;
        if let Some(coming) = self.coming.take() {
            self.hear(coming);
        }
        true
    }

    /// The line comes on show, and waits there to be read.
    fn hear(&mut self, coming: Coming) {
        let Coming {
            by,
            asks,
            answers,
            line,
        } = coming;
        let number = self.said.len() as u32 + 1;
        let spoken_to = match line.to {
            To::Member(seat) if seat != self.you => Some(seat),
            _ => None,
        };
        match asks {
            Asks::Decide(_) => self.floor.begins(spoken_to),
            // What somebody says as they arrive answers nobody, unless they were spoken to.
            Asks::Speak if self.is_arriving() && !answers => self.floor.begins(spoken_to),
            _ => self.floor.follows(spoken_to),
        }
        self.said.push(Said {
            number,
            at: self.view.moment,
            by,
            to: line.to,
            words: line.words,
            expression: Some(line.expression),
        });
        self.unread = Some(number);
    }

    /// The owner goes on with the game, so the line on show is read and nobody else speaks. An
    /// answer that has come and is still unseen is not lost by it.
    fn stop_talking(&mut self) {
        self.unread = None;
        self.floor.closes();
        self.nobody_looks_for_words();
    }

    fn nobody_looks_for_words(&mut self) {
        if self.speaks().is_some() {
            self.withdraw();
        }
    }

    /// Its time begins when time next passes.
    fn put_on_show(&mut self, view: View) {
        self.view = view;
        self.shown_at = None;
        self.stood = false;
    }

    // ---- After the hand ----

    /// What was settled during the hand comes about once its end has had its time: the owner
    /// leaves, or one member does what they said, or the hand starts that the owner asked for.
    /// It comes on show at once, and the next follows when it has had its own time.
    fn go_on_after_the_hand(&mut self) {
        if !self.stood || self.view.settlement.is_none() {
            return;
        }
        if self.leaving {
            self.leave();
        } else if let Some(meant) = self.meant_next() {
            let done = self.evening.submit_between_hands(meant);
            done.expect("the game has just said that it takes this");
            self.show_next();
        } else if self.waits_for() == WaitsFor::Deal
            && let Some(seed) = self.dealing.take()
        {
            self.start_the_next_hand(seed);
        } else {
            return;
        }
        self.shown_at = Some(self.now);
    }

    fn start_the_next_hand(&mut self, seed: Seed) {
        let started = self.evening.next_live_hand(seed);
        started.expect("everybody at the table has chips");
        let opening = Moment {
            hand: self.view.moment.hand + 1,
            position: 0,
        };
        let view = self.evening.view_at(self.you, opening);
        self.put_on_show(view.expect("the owner plays the next hand"));
        self.dealing = None;
        self.meant.clear();
        self.floor.closes();
    }

    /// Who gets their chance to speak after the hand on show: whoever won or lost the most in it,
    /// and then the others clockwise.
    fn chances(&self) -> Vec<Seat> {
        let standings = self.standings();
        let changed = |seat: Seat| standings[&seat].this_hand.map_or(0, i64::abs);
        let mut order: Vec<Seat> = self.others().map(|(seat, _)| seat).collect();
        let most = order.iter().map(|seat| changed(*seat)).max();
        let first = order.iter().position(|seat| Some(changed(*seat)) == most);
        order.rotate_left(first.unwrap_or(0));
        order
    }

    /// What the first member clockwise after the owner said they would do and still has to do,
    /// once the hand is settled. Whoever said to top up does so only where the game lets them.
    fn meant_next(&self) -> Option<SubmissionBetweenHands> {
        self.members_after_you().find_map(|(seat, _)| {
            let meant = SubmissionBetweenHands {
                after_hand: self.view.moment.hand,
                seat,
                choice: match self.meant.get(&seat)? {
                    Afterwards::Leave => BetweenHands::Leave,
                    Afterwards::TopUp => BetweenHands::TopUp,
                    Afterwards::Stay => return None,
                },
            };
            let open = self.evening.check_between_hands(meant).is_ok();
            open.then_some(meant)
        })
    }

    /// Everybody else at the table once the hand is settled, clockwise after the owner, with their
    /// stacks.
    fn members_after_you(&self) -> impl Iterator<Item = (Seat, Chips)> {
        let settled = self.view.settlement.is_some();
        let others = settled.then(|| self.others()).into_iter().flatten();
        others.map(|(seat, member)| (seat, member.stack))
    }

    /// Everybody else who sits at the table, clockwise after the owner.
    fn others(&self) -> impl Iterator<Item = (Seat, &Member)> {
        // Seats are in clockwise order, so those after the owner come first.
        let members = || {
            let there = self.view.members.iter();
            let there = there.filter(|(seat, _)| self.sat_down.contains_key(seat));
            there.map(|(&seat, member)| (seat, member))
        };
        let after = members().filter(|(seat, _)| *seat > self.you);
        after.chain(members().filter(|(seat, _)| *seat < self.you))
    }

    // ---- How everyone stands ----

    /// How everyone who sat down stands after the hand on show, once it is settled, and whoever
    /// has left. It says only what the events on show say.
    pub fn standings(&self) -> BTreeMap<Seat, Standing> {
        let before = self.before_the_hand();
        let closing = self.view.settlement.as_ref().map(|it| &it.closing_stacks);
        let everyone = self.sat_down.iter().map(|(&seat, person)| {
            let (account, left_after) = standing::so_far(seat, person.stack, &self.public);
            let at_the_table = self.view.members.get(&seat).map(|member| member.stack);
            let start = before.members.get(&seat).map(|member| member.stack);
            let end = closing.and_then(|stacks| stacks.get(&seat).copied());
            let standing = Standing {
                name: person.name.clone(),
                chips: at_the_table.or(account.taken_away).unwrap_or(0),
                this_hand: start
                    .zip(end)
                    .map(|(start, end)| i64::from(end) - i64::from(start)),
                account,
                doing: match left_after {
                    Some(after_hand) => Doing::Left { after_hand },
                    None => self.doing(seat),
                },
            };
            (seat, standing)
        });
        everyone.collect()
    }

    /// What somebody at the table does after the hand on show.
    fn doing(&self, seat: Seat) -> Doing {
        if self.view.settlement.is_some() && self.view.members[&seat].stack == 0 {
            let open = self.open.as_ref();
            let asked = open.filter(|open| open.question.seat == seat);
            return Doing::AtZero(asked.map(|open| open.state(self.now)));
        }
        let did = self.view.history.iter().find_map(|event| match event {
            Event::ToppedUp { seat: who, amount } if *who == seat => Some(Doing::ToppedUp(*amount)),
            Event::Rebought { seat: who, amount } if *who == seat => {
                Some(Doing::BoughtInAgain(*amount))
            }
            _ => None,
        });
        did.unwrap_or(Doing::Staying)
    }

    /// The table when the hand on show began.
    fn before_the_hand(&self) -> View {
        let start = Moment {
            position: 0,
            ..self.view.moment
        };
        let view = self.evening.view_at(self.you, start);
        view.expect("the owner plays every hand")
    }

    // ---- Asking and answering ----

    /// Takes back the question that is open.
    fn withdraw(&mut self) {
        let question = self.open.take().map(|open| open.question.number);
        self.withdrawn.extend(question);
    }

    fn tell_what_is_withdrawn(&mut self, seats: &mut dyn Seats) {
        for question in self.withdrawn.drain(..) {
            seats.withdraw(question);
        }
    }

    /// How it is with whoever has been asked for something to say.
    fn speaks(&self) -> Option<State> {
        let open = self.open.as_ref();
        let open = open.filter(|open| open.question.asks == Asks::Speak);
        open.map(|open| open.state(self.now))
    }

    /// The next member to be asked for something to say. Nobody is whose decision comes next: they
    /// can say it with that.
    fn speaks_next(&self) -> Option<Seat> {
        let latest = self.evening.view(self.you)?;
        // Nobody knows yet who that is while the first hand has not been dealt.
        let decides = latest.decision.filter(|_| !self.is_arriving());
        let decides = decides.map(|decision| decision.seat);
        let may = |seat| Some(seat) != decides && self.view.members.contains_key(&seat);
        self.floor.next(may)
    }

    /// Who is to be asked now, if no question is open. During a hand whoever has been spoken to
    /// comes before play goes on. After it the talk comes last.
    fn to_ask(&self) -> Option<(Seat, Asks)> {
        if self.is_over() || self.unread.is_some() || self.coming.is_some() {
            return None;
        }
        let to_speak = || self.speaks_next().map(|seat| (seat, Asks::Speak));
        if self.view.settlement.is_none()
            && let Some(asked) = to_speak()
        {
            return Some(asked);
        }
        if self.next_view().is_some() {
            return None;
        }
        match self.view.decision {
            Some(decision) if decision.seat == self.you => None,
            Some(decision) => Some((decision.seat, Asks::Decide(decision.moment))),
            None => {
                let after_hand = self.view.moment.hand;
                // What was settled during the hand comes first. If the owner leaves, no hand
                // follows.
                if self.leaving || self.meant_next().is_some() {
                    return None;
                }
                let at_zero = self.members_after_you().find(|(_, stack)| *stack == 0);
                match at_zero {
                    Some((seat, _)) => Some((seat, Asks::BuyInOrLeave { after_hand })),
                    // Nobody begins to look for words once the next hand is on its way.
                    None if self.dealing.is_some() => None,
                    None => to_speak(),
                }
            }
        }
    }

    fn ask(&mut self, seat: Seat, asks: Asks) -> &Question {
        let open = self.question(seat, asks);
        &self.open.insert(open).question
    }

    /// The next question of the evening, with all that this member may know now.
    fn question(&mut self, seat: Seat, asks: Asks) -> Open {
        self.asked += 1;
        // What is still to come on show is told to nobody.
        let view = self.evening.view_at(seat, self.view.moment);
        let view = view.expect("whoever is asked is seated");
        let spoken_to = self.floor.has_spoken_to(seat);
        self.floor.asked(seat);
        let now_told = Told {
            events: self.public.len(),
            lines: self.said.len(),
        };
        let before = self.told.insert(seat, now_told);
        // Whoever comes to the table was not there to hear what was said before.
        let told = match asks {
            Asks::TakeSeat => now_told,
            _ => before.unwrap_or_default(),
        };
        let mut awaited = self
            .arrivals
            .as_ref()
            .map_or_else(BTreeSet::new, Arrivals::awaited);
        awaited.remove(&seat);
        Open {
            question: Question {
                number: self.asked,
                seat,
                asks,
                view,
                since: self.public[told.events..].to_vec(),
                said: self.said[told.lines..].to_vec(),
                awaited,
                introductions: match asks {
                    Asks::TakeSeat => self.introductions.clone(),
                    _ => BTreeMap::new(),
                },
            },
            spoken_to,
            asked_at: self.now,
            refused: 0,
        }
    }

    /// This member has taken their seat, and can say something when their turn comes.
    fn is_seated(&mut self, seat: Seat) {
        let member = self.view.members[&seat].clone();
        self.sat_down.insert(seat, member);
        self.floor.takes_a_seat(seat);
    }

    /// Takes an answer whole, or refuses it and changes nothing.
    fn take(&mut self, answer: &Answer) -> Result<(), Refused> {
        let arrivals = self.arrivals.as_mut();
        if let Some(seated) = arrivals.and_then(|it| it.take(answer)) {
            self.is_seated(seated?);
            return Ok(());
        }
        let open = self.open.as_mut().ok_or(Refused::NotOpen)?;
        let question = &open.question;
        if answer.question != question.number {
            return Err(Refused::NotOpen);
        }
        if answer.seat != question.seat {
            return Err(Refused::NotAskedOfYou);
        }
        let (seat, asks) = (question.seat, question.asks);
        // The line comes first, so that an action goes nowhere without its own.
        if let Some(line) = &answer.line
            && let Err(why) = may_say(seat, line, &self.view, &self.sat_down)
                .and_then(|()| has_the_face(self.faces.get(&seat), line.expression))
        {
            open.refused += 1;
            return Err(Refused::Unsayable(why));
        }
        let judged = match (asks, answer.reply) {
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
            (Asks::Speak, Reply::Speak) => Ok(()),
            _ => {
                open.refused += 1;
                return Err(Refused::NotWhatWasAsked);
            }
        };
        match judged {
            Ok(()) => {
                let answers = open.spoken_to;
                self.open = None;
                let line = answer.line.clone();
                self.coming = line.map(|line| Coming {
                    by: seat,
                    asks,
                    answers,
                    line,
                });
                // Between hands the reply itself says what they do.
                if let (Asks::Decide(_) | Asks::Speak, Some(afterwards)) = (asks, answer.afterwards)
                {
                    self.meant.insert(seat, afterwards);
                }
                Ok(())
            }
            Err(refusal) => {
                open.refused += 1;
                Err(Refused::ByTheGame(refusal))
            }
        }
    }
}

/// Whether this member may say this line to whom they say it. Whoever is at the table has sat down
/// and is in `view`.
fn may_say(
    speaker: Seat,
    line: &Line,
    view: &View,
    sat_down: &BTreeMap<Seat, Member>,
) -> Result<(), Unsayable> {
    talk::may_be_said(&line.words)?;
    let hears = |seat| view.members.contains_key(&seat) && sat_down.contains_key(&seat);
    match line.to {
        To::Member(listener) if listener == speaker || !hears(listener) => Err(Unsayable::ToNobody),
        _ => Ok(()),
    }
}

/// Whether whoever chooses among these faces has this one. `None` stands for what everybody has.
fn has_the_face(own: Option<&BTreeSet<Expression>>, chosen: Expression) -> Result<(), Unsayable> {
    let has = match own {
        Some(own) => own.contains(&chosen),
        None => Expression::EVERYBODYS.contains(&chosen),
    };
    if has {
        Ok(())
    } else {
        Err(Unsayable::NotTheirFace(chosen))
    }
}

/// The moment after this one in the same hand.
fn after(moment: Moment) -> Moment {
    Moment {
        position: moment.position + 1,
        ..moment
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
