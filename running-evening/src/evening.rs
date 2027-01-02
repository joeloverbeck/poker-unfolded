use std::collections::{BTreeMap, BTreeSet};
use std::iter;
use std::time::Duration;

use poker_unfolded::{
    Action, BetweenHands, Blind, Card, Chips, Cost, Evening, Event, Member, Moment, Preview,
    Refusal, Seat, Seed, Submission, SubmissionBetweenHands, View,
};

use crate::hall::{Arrival, Arrivals, SEATS};
use crate::introduction::Introduction;
use crate::noted::{CameWith, Concealed, Noted, Notes, Seen, Whereabouts};
use crate::open::{Open, State};
use crate::seats::{
    Afterwards, Answer, Asks, GoesWith, Happened, Looked, News, Question, Recalls, Refused, Reply,
    Seats,
};
use crate::so_far::HandSoFar;
use crate::standing::{self, Doing, Ending, Standing};
use crate::talk::{
    self, Expression, Expressions, Face, Floor, Invitation, Line, OwnerLine, Said, To, Unsayable,
};
use crate::waking::{Became, Dozing, Sessions};

/// How long an action stays on show, at the least, before the next public event follows.
const ACTION_STAYS: Duration = Duration::from_secs(1);

/// The same for new cards, wherever they come, and for a pot that is awarded.
const CARDS_STAY: Duration = Duration::from_secs(2);

/// One evening as it runs, and what the owner has on show of it.
pub struct RunningEvening {
    evening: Evening,
    you: Seat,
    /// Everyone who has sat down, as they were before the first hand.
    sat_down: BTreeMap<Seat, Member>,
    /// What everybody lets the others know about themselves, if they came by the hall.
    introductions: BTreeMap<Seat, Introduction>,
    /// The expressions that whoever takes each seat has.
    expressions: BTreeMap<Seat, Expressions>,
    /// The standing expression of each member as it has come on show. Whoever is not in it is at
    /// ease.
    standing_expressions: BTreeMap<Seat, Expression>,
    /// What a member has chosen to wear with an answer, until it comes on show.
    chosen: BTreeMap<Seat, Chosen>,
    /// The expression that everybody saw last on each member, with a line or without one. Whoever is
    /// not in it has been at ease.
    last_seen: BTreeMap<Seat, Expression>,
    /// Every change in how a member looks that has been on show this evening.
    looked: Vec<Looked>,
    /// The members on their way to the table, until the first hand is dealt. The evening stands at
    /// the first moment of that hand meanwhile, before the blinds.
    arrivals: Option<Arrivals>,
    /// The session that plays each member who has taken their seat.
    sessions: Sessions,
    /// The owner's view at the moment on show, which can be earlier than the evening's latest.
    view: View,
    /// Since when that moment is on show. It counts from the next time that passes, so none that
    /// went by unseen is taken from it.
    shown_at: Option<Duration>,
    /// When everything that moves on show has come to rest.
    at_rest: Duration,
    /// Whether it has been there for its time, or the owner has gone on from it.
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
    /// What each member had been told with the question that they last answered.
    heard: BTreeMap<Seat, Told>,
    /// What had been said, and how often a face had changed, when each member came to the table.
    /// They are told none of that, and every event.
    came_after: BTreeMap<Seat, Told>,
    /// What each member said last about the time after the hand being played.
    meant: BTreeMap<Seat, Afterwards>,
    /// Members whose departure after the hand on show is visible, and who still sit at the table
    /// until the talk after the hand ends or the owner deals.
    going: BTreeSet<Seat>,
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
    /// The members whom nobody has to go on waking, until whoever plays them is told.
    not_to_be_woken: Vec<Seat>,
    /// The members of whom whoever plays them has been told that they have gone home.
    gone_home: BTreeSet<Seat>,
    /// Whether the owner leaves after the hand being played.
    leaving: bool,
    /// The deck of a hand that the owner has asked for and that cannot start yet.
    dealing: Option<Seed>,
    /// Whether the owner ended the evening in the middle of the hand on show.
    cut_short: bool,
    /// Whether the owner has left between two hands. Otherwise the evening ends when nobody else
    /// has stayed.
    left: bool,
    notes: Notes,
}

/// How many public events, lines and changes of a face somebody had been told.
#[derive(Clone, Copy, Default)]
struct Told {
    events: usize,
    lines: usize,
    looks: usize,
}

/// A standing expression that waits to be shown, and what it came with.
#[derive(Clone, Copy)]
struct Chosen {
    expression: Expression,
    with: CameWith,
    /// The same of the answer that chose it first, if they have named it again since without a word.
    first_with: CameWith,
    /// The face of the line that came with it.
    spoken_with: Option<Expression>,
}

/// A line that waits to be shown, and what its speaker was asked. Together with an action or a
/// buy-in it comes on show as that does, and otherwise by itself.
struct Coming {
    by: Seat,
    asks: Asks,
    /// Whether it answers a line, including a mention.
    answers: bool,
    /// Whether it comes on show together with a public event of the game.
    with_event: bool,
    line: Line,
}

/// What the evening waits for at the moment on show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitsFor {
    /// Only time. The next public event follows by itself, or the last one has not had its time
    /// yet and the owner has not gone on either.
    Time,
    /// Whoever has not taken their seat. No hand is dealt before that.
    Arrivals,
    /// The answer of this member.
    Answer(Seat, State),
    /// The owner, who has not read the line on show.
    Reading,
    /// Something to say from this member, who may also say nothing.
    Words(Seat),
    /// The owner's own decision. While a line waits this is [`WaitsFor::Reading`] instead,
    /// and the owner can still act with words.
    YourDecision,
    /// The hand is over and the owner has no chips. They buy in again or leave.
    YourBuyIn,
    /// The hand is over, and [`RunningEvening::deal`] starts the next.
    Deal,
    /// The evening is over.
    Nothing,
}

/// What the owner has written and the line, if any, they saw when they began.
#[derive(Clone, Copy, Debug, Default)]
pub struct Draft<'a> {
    pub words: &'a str,
    pub began_at: Option<u32>,
}

/// Why an action of the owner's does not count. It changed nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotPlaced {
    /// The words cannot be said, so the action cannot go with them.
    Unsayable(Unsayable),
    /// The line on show is still to be read or answered.
    LineWaits,
    /// The game does not allow it.
    ByTheGame(Refusal),
}

impl From<Refusal> for NotPlaced {
    fn from(refusal: Refusal) -> Self {
        NotPlaced::ByTheGame(refusal)
    }
}

impl RunningEvening {
    /// Runs this evening from the start of its first hand, with the owner at `you`.
    pub fn start(evening: Evening, you: Seat) -> Self {
        let mut evening = Self::at_the_start(evening, you);
        evening.notes.sat_down(&evening.view, &BTreeMap::new());
        evening.note_the_hand();
        evening
    }

    /// With nothing noted yet.
    fn at_the_start(evening: Evening, you: Seat) -> Self {
        let opening = Moment {
            hand: 1,
            position: 0,
        };
        let view = evening.view_at(you, opening);
        let view = view.expect("the owner is seated");
        RunningEvening {
            sat_down: view.members.clone(),
            introductions: BTreeMap::new(),
            expressions: SEATS.map(|seat| (seat, Expressions::default())).into(),
            standing_expressions: BTreeMap::new(),
            chosen: BTreeMap::new(),
            last_seen: BTreeMap::new(),
            looked: Vec::new(),
            arrivals: None,
            sessions: Sessions::default(),
            view,
            evening,
            you,
            shown_at: None,
            at_rest: Duration::ZERO,
            stood: false,
            now: Duration::ZERO,
            held: false,
            open: None,
            asked: 0,
            public: Vec::new(),
            told: BTreeMap::new(),
            heard: BTreeMap::new(),
            came_after: BTreeMap::new(),
            meant: BTreeMap::new(),
            going: BTreeSet::new(),
            coming: None,
            said: Vec::new(),
            said_before: 0,
            unread: None,
            floor: Floor::default(),
            withdrawn: Vec::new(),
            not_to_be_woken: Vec::new(),
            gone_home: BTreeSet::new(),
            leaving: false,
            dealing: None,
            cut_short: false,
            left: false,
            notes: Notes::default(),
        }
    }

    /// The same from the moment that the owner has sat down, with the members still on their way.
    /// The first button was drawn from the first of these `seeds`, and the first deck is shuffled
    /// from the other.
    pub(crate) fn from_the_hall(
        evening: Evening,
        seeds: [u64; 2],
        you: Seat,
        arrivals: Arrivals,
        introductions: BTreeMap<Seat, Introduction>,
        expressions: BTreeMap<Seat, Expressions>,
    ) -> Self {
        let mut evening = Self::at_the_start(evening, you);
        evening.notes.sat_down(&evening.view, &introductions);
        let [button, deck] = seeds;
        evening.notes.drew_the_button(button);
        evening.notes.shuffles(deck);
        evening.sat_down.retain(|seat, _| *seat == you);
        evening.arrivals = Some(arrivals);
        evening.introductions = introductions;
        evening.expressions.extend(expressions);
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
                return match self.unread {
                    Some(_) => WaitsFor::Reading,
                    None => WaitsFor::YourDecision,
                };
            }
            _ => {}
        }
        // After the hand the owner can go on whatever is said, unless nobody else stays for
        // another hand or the owner has asked for the next hand already.
        let after_the_hand = self.view.settlement.is_some() && self.next_view().is_none();
        let nobody_stays = after_the_hand && self.nobody_else_stays();
        if self.unread.is_some() && (!after_the_hand || self.dealing.is_some() || nobody_stays) {
            return WaitsFor::Reading;
        }
        if let Some(seat) = self
            .looks_for_words()
            .filter(|_| !after_the_hand || nobody_stays)
        {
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
            let seat = open.question.seat;
            return WaitsFor::Answer(seat, self.state(seat));
        }
        match self.view.decision {
            // Whoever is next is asked as soon as time passes, or once they are awake.
            _ if let Some((seat, asks)) = self.next_to_answer()
                && asks != Asks::Speak =>
            {
                WaitsFor::Answer(seat, self.state(seat))
            }
            // What the owner can do then was not there a moment ago, so it is not there yet: a
            // press that was meant for what stood in its place finds nothing.
            _ if !self.stood || self.has_unannounced_meant() || nobody_stays => WaitsFor::Time,
            None if self.view.members[&self.you].stack == 0 => WaitsFor::YourBuyIn,
            // No hand starts without somebody who has to be woken.
            _ => match self.not_awake_staying().first() {
                Some(&seat) => WaitsFor::Answer(seat, self.state(seat)),
                None => WaitsFor::Deal,
            },
        }
    }

    /// The hand is over and the owner has had the time to see how it ended, or has gone on from it. From
    /// then on they can top up, buy in, deal and leave, whoever still has to say something before the next
    /// hand.
    pub fn between_hands(&self) -> bool {
        let done_something = matches!(
            self.view.history.last(),
            Some(Event::ToppedUp { .. } | Event::Rebought { .. } | Event::Left { .. })
        );
        self.view.settlement.is_some() && (self.stood || done_something)
    }

    /// The owner goes on from the end of the hand with this number, so it needs no more time. Says whether that
    /// end is on show.
    pub fn go_on_from_the_end(&mut self, after_hand: u32) -> bool {
        let on_show = after_hand == self.view.moment.hand && self.view.settlement.is_some();
        self.stood |= on_show;
        on_show
    }

    /// Everything that is new in the evening since this was last called, for whoever keeps the
    /// record of it.
    pub fn take_notes(&mut self) -> Vec<Noted> {
        self.notes.take()
    }

    /// Lets time pass up to `now`. It takes the answers that have come, shows the next public
    /// event if that is due, and asks the next member once everything has been on show or, for
    /// words, whoever can answer a line. It never answers for anyone.
    pub fn pass(&mut self, now: Duration, seats: &mut dyn Seats) {
        self.now = self.now.max(now);
        self.go_on(seats);
        for sent in seats.sent() {
            self.notes.concealed(Concealed::Sent(sent));
        }
        self.tell_who_has_gone_home(seats);
        self.note_whereabouts();
        self.note_the_end();
    }

    fn go_on(&mut self, seats: &mut dyn Seats) {
        let shown_at = *self.shown_at.get_or_insert(self.now);
        if self.is_over() {
            self.nobody_is_asked_any_more();
        } else {
            if let Some(arrivals) = &mut self.arrivals {
                arrivals.call(self.now, seats);
            }
            self.sessions.begin(self.now, seats);
        }
        // A slow frame can bring the deadline and a late reply together. Close only
        // the optional question before taking answers. A decision still waits.
        if self.speaks() == Some(State::DozedOff) {
            self.withdraw();
        }
        self.tell_what_is_withdrawn(seats);
        // An answer comes before the news, so that it counts if its session has been replaced or
        // has ended since.
        for answer in seats.answers(self.now) {
            if let Err(why) = self.take(&answer) {
                seats.refuse(&answer, why, self.now);
                self.notes.concealed(Concealed::Refused { answer, why });
            }
        }
        self.tell_what_is_withdrawn(seats);
        if !self.is_over() {
            for (seat, news) in seats.news(self.now) {
                self.hear_of(seat, news);
            }
            if let Some(arrivals) = &mut self.arrivals {
                arrivals.give_up();
            }
            self.sessions.give_up(self.now);
            self.tell_what_is_withdrawn(seats);
        }
        // The last to go home ends the evening with that. Their words are heard, and there is
        // nothing left to go on with.
        if self.evening.is_over()
            && !self.left
            && let Some(last) = self.coming.take()
        {
            self.hear(last);
            self.has_been_read();
        }
        // Three refusals can also end the chance to speak.
        if self.speaks() == Some(State::DozedOff) {
            self.withdraw();
            self.tell_what_is_withdrawn(seats);
        }
        if self.held || self.is_over() {
            return;
        }
        self.ask_to_the_table(seats);
        self.ask_back(seats);
        let had_its_time = self.now >= self.makes_way(shown_at);
        if had_its_time && self.next_view().is_none() {
            self.stood = true;
        }
        if had_its_time && self.unread.is_none() {
            if let Some(coming) = self.coming.take_if(|it| !it.with_event) {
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
        if self.now < self.step_waits() {
            return;
        }
        self.go_on_after_the_hand();
        if self.is_over() {
            return;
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
        let to_tell = !self.withdrawn.is_empty() || !self.not_to_be_woken.is_empty();
        if self.is_over() {
            // A question that is open can be withdrawn.
            let taking_a_seat = arrivals.is_some_and(Arrivals::has_asked);
            let sleeps = !self.sessions.not_awake().is_empty();
            let open = self.open.is_some() || taking_a_seat || sleeps || to_tell;
            return open.then_some(self.now);
        }
        let next_event = self.next_view().is_some() && self.everybody_is_there();
        let words_alone = matches!(&self.coming, Some(coming) if !coming.with_event);
        let goes_on = words_alone || next_event && self.looks_for_words().is_none();
        // The last event of a hand has something to follow too: what the owner can do then.
        let stands = !next_event && self.view.settlement.is_some() && !self.stood;
        let follows = !self.held && (goes_on && self.unread.is_none() || stands);
        let follows = follows.then(|| self.makes_way(self.shown_at.unwrap_or(self.now)));
        let after_hand = self.unread.is_none() && self.after_hand_step().is_some();
        let after_hand = (after_hand && !self.held).then(|| self.now.max(self.step_waits()));
        // Nobody is asked before that.
        let to_ask = after_hand.is_none() && self.open.is_none() && self.to_ask().is_some();
        let to_ask = to_ask || arrivals.is_some_and(|it| !it.here().is_empty());
        let to_ask = to_ask || !self.sessions.here().is_empty();
        let to_ask = to_ask && !self.held;
        let ask = (to_ask || to_tell).then_some(self.now);
        let doze = self.open.as_ref();
        let doze = doze.and_then(|open| open.dozes_off(self.now));
        let arrive = arrivals.and_then(Arrivals::due);
        let wake = self.sessions.due(self.now);
        let due = [
            follows,
            after_hand,
            ask,
            doze,
            arrive,
            wake,
            seats.next_answer(),
        ];
        due.into_iter().flatten().min()
    }

    /// Whoever shows the evening moves something, and it comes to rest then. The next event waits for that, and never
    /// comes sooner because of it. Whoever the moment on show asks is asked at once all the same. Once the next moment
    /// is on show this has to be said anew.
    pub fn moves_until(&mut self, at_rest: Duration) {
        self.at_rest = at_rest;
    }

    /// When the moment that came on show then makes way for the next.
    fn makes_way(&self, shown_at: Duration) -> Duration {
        let stays = match self.stood {
            true => Duration::ZERO,
            false => stays_at_least(&self.view),
        };
        self.at_rest.max(shown_at + stays)
    }

    /// Until when what follows the hand waits. That the owner leaves waits for nothing.
    fn step_waits(&self) -> Duration {
        match self.after_hand_step() {
            None | Some(AfterHand::OwnerLeaves) => Duration::ZERO,
            Some(_) => self.at_rest,
        }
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
        let called = arrivals.is_some_and(|it| it.call_again(seat));
        self.note_whereabouts();
        called
    }

    /// Whether nobody has still to take their seat, or to be woken before the first hand.
    fn everybody_is_there(&self) -> bool {
        let arrivals = self.arrivals.as_ref();
        arrivals.is_none_or(|it| it.awaited().is_empty() && self.sessions.not_awake().is_empty())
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

    // ---- Dozing off, waking and going on without somebody ----

    /// Why this member has dozed off, or how it is with waking them. There is nothing to tell of
    /// anybody who is awake or already going home, and nobody has to be woken once the evening is
    /// over.
    ///
    /// Whoever only looks for something to say never dozes off over that, unless their session has
    /// ended.
    pub fn dozing(&self, seat: Seat) -> Option<Dozing> {
        if self.is_over() || self.is_going_home(seat) {
            return None;
        }
        if !self.sessions.is_awake(seat) {
            return self.sessions.dozing(seat, self.now);
        }
        if let Some(coming) = self.arrivals.as_ref().and_then(|it| it.dozing(seat)) {
            return Some(coming);
        }
        let open = self.open.as_ref()?;
        let asked = open.question.seat == seat && open.question.asks != Asks::Speak;
        asked.then(|| open.dozing(self.now)).flatten()
    }

    /// Whether this member has been woken and is on their way back to their seat. No hand starts
    /// before they are there, and what they had been asked before is asked again then.
    pub fn comes_back(&self, seat: Seat) -> bool {
        !self.is_over()
            && !self.is_going_home(seat)
            && !self.sessions.is_awake(seat)
            && self.dozing(seat).is_none()
    }

    /// The owner tries to wake a member who has dozed off, as soon as time passes. It is one
    /// attempt, and none follows by itself. Says whether it was taken, which it is not while
    /// another runs.
    ///
    /// The first attempt has their session go on, and from then on each takes a fresh one, until
    /// they have answered something else than the question to come back to their seat. Whoever has
    /// dozed off before they took their seat is called again.
    pub fn wake(&mut self, seat: Seat) -> bool {
        if matches!(self.dozing(seat), None | Some(Dozing::BeingWoken)) {
            return false;
        }
        let taking_a_seat = self.arrivals.as_mut().and_then(|it| it.wake(seat));
        match taking_a_seat {
            Some(question) => self.withdrawn.push(question),
            None => self.sessions.wake(seat),
        }
        self.note_whereabouts();
        true
    }

    /// The owner goes on without a member who has dozed off after the hand with this number, which
    /// comes on show at once. That member leaves with their whole stack, as anybody who leaves
    /// does. Says whether it was taken, which it is as long as they sleep and the owner can deal.
    pub fn go_on_without(&mut self, after_hand: u32, seat: Seat) -> bool {
        let on_show = after_hand == self.view.moment.hand && self.between_hands();
        if !on_show || self.dozing(seat).is_none() {
            return false;
        }
        let left = self.choose_for(SubmissionBetweenHands {
            after_hand,
            seat,
            choice: BetweenHands::Leave,
        });
        left.expect("anybody can leave between hands");
        self.meant.remove(&seat);
        self.going.remove(&seat);
        self.chosen.remove(&seat);
        if self.asks(seat) {
            self.withdraw();
        }
        self.floor.leaves(seat);
        self.nobody_wakes(seat);
        while self.show_next() {}
        true
    }

    /// This member has left or the evening is over, so nobody has to wake them any more.
    fn nobody_wakes(&mut self, seat: Seat) {
        if self.sessions.leaves(seat, &mut self.withdrawn) {
            self.not_to_be_woken.push(seat);
        }
    }

    /// How it is with this member if play waits for them.
    fn state(&self, seat: Seat) -> State {
        match self.dozing(seat) {
            Some(_) => State::DozedOff,
            None => State::Thinking,
        }
    }

    /// Whether the open question is for this member.
    fn asks(&self, seat: Seat) -> bool {
        let open = self.open.as_ref();
        open.is_some_and(|open| open.question.seat == seat)
    }

    /// Hears what has become of a member: on their way to the table, or at it.
    fn hear_of(&mut self, seat: Seat, news: News) {
        if self.arrival(seat) != Arrival::Seated {
            let arrivals = self.arrivals.as_mut();
            let question = arrivals.and_then(|it| it.hear(seat, news));
            self.withdrawn.extend(question);
            return;
        }
        // Whoever has gone home need not be woken, even if that has not come on show yet.
        if self.evening.view(seat).is_none() {
            return;
        }
        if self.is_going_home(seat) {
            if let News::Ended { session } = news
                && session == self.sessions.number(seat)
            {
                self.sessions.hear(seat, news, &mut self.withdrawn);
                if self.asks(seat) {
                    self.withdraw();
                }
                self.floor.leaves(seat);
            }
            return;
        }
        match self.sessions.hear(seat, news, &mut self.withdrawn) {
            // They are asked again once they have come back to their seat, if it still matters. What
            // they have not answered since may never have reached them, so they are told it again.
            Some(Became::Awake) => {
                let heard = self.heard.get(&seat).copied();
                self.told.insert(seat, heard.unwrap_or_default());
                if self.asks(seat) {
                    self.withdraw_interrupted();
                }
            }
            // Play does not wait for words. They keep the chance to say something.
            Some(Became::Ended) if self.asks(seat) && self.speaks().is_some() => {
                self.withdraw_interrupted();
            }
            _ => {}
        }
    }

    /// Asks everybody who has been woken to come back to their seat.
    fn ask_back(&mut self, seats: &mut dyn Seats) {
        for seat in self.sessions.here() {
            let open = self.question(seat, Asks::ComeBack);
            seats.ask(self.sessions.asked(open), self.now);
        }
    }

    // ---- What is said ----

    /// The face of a member at the moment on show. The owner has none, and nor has a place where
    /// nobody sits, even if whoever has just left it said something that is still to be read.
    pub fn face(&self, seat: Seat) -> Option<Face> {
        let sits = self.view.members.contains_key(&seat) && self.sat_down.contains_key(&seat);
        // No event shows how the last of the others went home.
        let left = self.ending().is_some_and(|it| it.left.contains_key(&seat));
        if seat == self.you || !sits || left {
            return None;
        }
        let line = self.unread().filter(|line| line.by == seat);
        if let Some(expression) = line.and_then(|line| line.expression) {
            return Some(Face::With(expression));
        }
        Some(match self.dozing(seat) {
            Some(_) => Face::DozedOff,
            None if self.asks(seat) || self.comes_back(seat) => Face::Thinking,
            // Once the evening is over, nothing more comes on show.
            None if self.chosen.contains_key(&seat) && !self.is_over() => Face::Thinking,
            None => Face::With(self.standing_expression(seat)),
        })
    }

    /// The standing expression of this member that is on show, or was before they began to think or
    /// to speak.
    fn standing_expression(&self, seat: Seat) -> Expression {
        let theirs = self.standing_expressions.get(&seat).copied();
        theirs.unwrap_or(Expression::AtEase)
    }

    /// How each of the others looks to this member. Whoever thinks or has dozed off is told of with
    /// the face that was seen last.
    fn faces_for(&self, reader: Seat) -> BTreeMap<Seat, Expression> {
        let others = SEATS.into_iter().filter(|seat| *seat != reader);
        let with_a_face = others.filter(|seat| self.face(*seat).is_some());
        let faces = with_a_face.map(|seat| (seat, self.last_seen(seat)));
        faces.collect()
    }

    fn last_seen(&self, seat: Seat) -> Expression {
        let seen = self.last_seen.get(&seat).copied();
        seen.unwrap_or(Expression::AtEase)
    }

    /// The standing expression that this member chose last. It may still be to come on show, so it
    /// is for getting its picture ready, and [`Self::face`] says what shows.
    pub fn last_chosen(&self, seat: Seat) -> Expression {
        let chosen = self.chosen.get(&seat).map(|it| it.expression);
        chosen.unwrap_or_else(|| self.standing_expression(seat))
    }

    /// This member has given this answer, which comes on show `with` this. From then on they have a
    /// standing expression of their choice.
    fn chooses(&mut self, answer: &Answer, with: CameWith) {
        let seat = answer.seat;
        let waiting = self.chosen.get(&seat).copied();
        let of_the_line = answer.line.as_ref().map(|line| line.expression);
        let can_stand = |it| self.expressions[&seat].can_wear(it).is_ok();
        let expression = match (answer.wears, of_the_line) {
            (Some(it), _) => it,
            (None, Some(it)) if can_stand(it) => it,
            (None, Some(_)) => Expression::AtEase,
            // They choose nothing new, so the one before still comes with what it came with.
            (None, None) if waiting.is_some() => return self.faces_come_on_show(),
            (None, None) => self.standing_expression(seat),
        };
        let named_again = waiting.filter(|it| of_the_line.is_none() && it.expression == expression);
        let chosen = Chosen {
            expression,
            with,
            first_with: named_again.map_or(with, |it| it.first_with),
            spoken_with: of_the_line.or(waiting.and_then(|it| it.spoken_with)),
        };
        self.chosen.insert(seat, chosen);
        self.faces_come_on_show();
    }

    /// Each standing expression comes on show once what was answered with it has done so, and a
    /// line of its member's is read.
    fn faces_come_on_show(&mut self) {
        let chosen: Vec<Seat> = self.chosen.keys().copied().collect();
        for seat in chosen {
            if self.has_more_to_show(seat) {
                continue;
            }
            let Some(chosen) = self.chosen.remove(&seat) else {
                continue;
            };
            let (expression, with) = (chosen.expression, chosen.with);
            let is_another = expression != self.standing_expression(seat);
            let spoke_with_another = chosen.spoken_with.is_some_and(|it| it != expression);
            self.standing_expressions.insert(seat, expression);
            // The members are told where a face is not the one that they saw last. The record also
            // has one that stays from a line on.
            let was_seen = self.last_seen(seat);
            self.last_seen.insert(seat, expression);
            if expression != was_seen {
                self.looked.push(Looked {
                    seat,
                    expression,
                    with: self.goes_with(seat, chosen.first_with),
                    at: self.view.moment,
                    after_line: self.said.len() as u32,
                });
            }
            if is_another || spoke_with_another {
                self.notes.seen(Seen::Looks {
                    seat,
                    expression,
                    with,
                });
            }
        }
    }

    /// The event or the line on show that this member's new face goes with.
    fn goes_with(&self, seat: Seat, with: CameWith) -> GoesWith {
        let goes_with = match with {
            CameWith::TheirLine => {
                let theirs = self.said.iter().rfind(|line| line.by == seat);
                theirs.map(|line| GoesWith::Line(line.number))
            }
            CameWith::WhatTheyDid => {
                let theirs = self.public.iter().rfind(|it| is_done_by(seat, &it.event));
                theirs.map(|it| GoesWith::Event(it.at))
            }
            _ => None,
        };
        goes_with.unwrap_or(GoesWith::Nothing)
    }

    /// Whether something that this member has answered is still to come on show, or a line of
    /// theirs is still to be read.
    fn has_more_to_show(&self, seat: Seat) -> bool {
        let is_unread = self.unread().is_some_and(|line| line.by == seat);
        let comes = self.coming.as_ref().is_some_and(|it| it.by == seat);
        let goes_home =
            self.view.settlement.is_some() && self.meant.get(&seat) == Some(&Afterwards::Leave);
        let to_come = iter::successors(self.next_view(), |view| {
            self.evening.view_at(self.you, after(view.moment))
        });
        let mut to_come = to_come.filter_map(|mut view| view.history.pop());
        is_unread || comes || goes_home || to_come.any(|event| is_done_by(seat, &event))
    }

    /// The line on show is read, or nothing waits for that any more.
    fn has_been_read(&mut self) {
        if self.unread.take().is_some() {
            self.faces_come_on_show();
        }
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

    /// Everything that was done and said up to `moment`, in the order it happened, back to the
    /// beginning of the evening. It tells nothing that has not been on show, and leaves out the
    /// line that the owner has not read yet.
    pub fn so_far(&self, moment: Moment) -> Vec<HandSoFar> {
        // Once everybody has left, nothing waits any more to come on show.
        let everybody_left = self.evening.is_over() && moment >= self.view.moment;
        let latest = match everybody_left {
            true => self.last_view().moment,
            false => moment.min(self.view.moment),
        };
        let hands = (1..=latest.hand).filter_map(|hand| {
            let events = self.public.iter().filter(|it| it.at.hand == hand);
            let position = events.count();
            let until = match hand == latest.hand {
                true => latest,
                false => Moment { hand, position },
            };
            let view = self.evening.view_at(self.you, until)?;
            let lines = self.said.iter().filter(|it| it.at.hand == hand);
            let lines = lines.filter(|it| it.at <= until && Some(it.number) != self.unread);
            Some(HandSoFar::of(view, lines))
        });
        let mut hands: Vec<HandSoFar> = hands.collect();
        if everybody_left && let Some(last) = hands.last_mut() {
            last.everybody_leaves();
        }
        hands
    }

    /// The last that the owner can know from their seat, on show or not. They have no view of the
    /// departure that ends the evening, because it is theirs too.
    fn last_view(&self) -> View {
        let next = |view: &View| self.evening.view_at(self.you, after(view.moment));
        let views = std::iter::successors(Some(self.view.clone()), next);
        views.last().expect("the view on show")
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
            self.has_been_read();
        }
        waits
    }

    /// The owner says something, and everybody hears it. `read` is the line that was on show when
    /// they began to write, which they have read by now. Any other stays unread.
    ///
    /// Whoever is called out by name may answer first, then whoever is mentioned, in the order of their
    /// names. Without a name it is whoever said the line on show, else whoever the latest line
    /// points to (a member who spoke to the owner, to several including the owner, or to the whole
    /// table; or, after a line of the owner's own, whoever was asked first after it), else—or if
    /// that member has dozed off or left—whoever has been silent longest and has not dozed off.
    pub fn say(&mut self, words: &str, read: Option<u32>) -> Result<(), Unsayable> {
        talk::may_be_said(words)?;
        let said = self.owner_line(words, false);
        self.notes.said(&said);
        if let Some(line) = read {
            self.read(line);
        }
        Ok(())
    }

    fn owner_line(&mut self, words: &str, with_action: bool) -> Said {
        let others = self
            .others()
            .map(|(seat, member)| (seat, member.name.as_str()));
        let replies = talk::owner_replies(words, others);
        let to = To::for_seats(&replies.spoken_to);
        let available: Vec<Seat> = self
            .others()
            .map(|(seat, _)| seat)
            .filter(|seat| self.sessions.is_awake(*seat) && self.dozing(*seat).is_none())
            .collect();
        let unread_by = self.unread().map(|said| said.by);
        self.floor.owner_said(OwnerLine {
            you: self.you,
            replies,
            unread_by,
            said: &self.said,
            available: &available,
            coming: self.coming.is_some(),
        });
        let said = Said {
            number: self.said.len() as u32 + 1,
            at: self.view.moment,
            with_action,
            by: self.you,
            to,
            words: words.to_owned(),
            expression: None,
        };
        self.said.push(said.clone());
        said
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
        self.looks_for_words()
            .is_some_and(|seat| self.floor.looks_for_an_answer(seat))
    }

    // ---- The owner's decisions ----

    /// What `action` would cost the owner at this decision and where the betting would stand
    /// after it, or why the game would refuse it.
    pub fn preview(&self, decision: Moment, action: Action) -> Result<Preview, Refusal> {
        self.up_to_date()?;
        self.evening.preview(self.yours(decision, action))
    }

    /// A silent action ends the talk. The owner must read any waiting line first.
    pub fn submit(&mut self, decision: Moment, action: Action) -> Result<Cost, NotPlaced> {
        self.submit_with_words(decision, action, Draft::default())
    }

    /// What stands in the way before the action itself is judged, even for an incomplete wager.
    pub fn check_action_words(&self, decision: Moment, draft: Draft<'_>) -> Result<(), NotPlaced> {
        let words = draft.words.trim();
        if !words.is_empty() {
            talk::may_be_said(words).map_err(NotPlaced::Unsayable)?;
        }
        let is_open = self
            .view
            .decision
            .is_some_and(|it| it.seat == self.you && it.moment == decision);
        if is_open && self.unread.is_some() && (words.is_empty() || self.unread != draft.began_at) {
            return Err(NotPlaced::LineWaits);
        }
        Ok(())
    }

    /// The action and the words come on show together, once. The words can answer the line
    /// that was on show when the owner began to write. A refusal changes nothing.
    pub fn submit_with_words(
        &mut self,
        decision: Moment,
        action: Action,
        draft: Draft<'_>,
    ) -> Result<Cost, NotPlaced> {
        self.check_action_words(decision, draft)?;
        self.up_to_date()?;
        let cost = self.play(self.yours(decision, action))?;
        let words = draft.words.trim();
        if words.is_empty() {
            self.stop_talking();
            self.show_next();
        } else {
            if self.speaks().is_some() {
                self.withdraw_interrupted();
            }
            self.show_next_with(Some(words));
        }
        Ok(cost)
    }

    // ---- The owner between hands ----

    /// What the owner does after the hand with this number, which comes on show at once. It is
    /// refused until they have seen how the hand ended, and a refusal changes nothing.
    pub fn choose(&mut self, after_hand: u32, choice: BetweenHands) -> Result<Chips, Refusal> {
        if !self.is_over() && !self.between_hands() {
            return Err(Refusal::HandBeingPlayed);
        }
        if !self.is_over() && choice == BetweenHands::Leave && after_hand == self.view.moment.hand {
            if let Some(line) = self.coming.take_if(|it| !it.with_event) {
                self.hear(line);
            }
            self.let_going_leave();
            if self.evening.is_over() {
                self.has_been_read();
                self.note_the_end();
                return Ok(self
                    .evening
                    .account(self.you)
                    .and_then(|it| it.taken_away)
                    .unwrap_or(0));
            }
        }
        let chips = self.choose_for(SubmissionBetweenHands {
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
    /// whether it was taken, which it is not while the owner has no chips or nobody else stays.
    /// Whoever deals has read the line on show, nobody looks for something to say any more, and
    /// whoever is going home leaves at once.
    pub fn deal(&mut self, after_hand: u32, seed: Seed) -> bool {
        let on_show = after_hand == self.view.moment.hand && self.between_hands();
        if self.is_over()
            || !on_show
            || self.view.members[&self.you].stack == 0
            || self.nobody_else_stays()
        {
            return false;
        }
        // What somebody has just found to say is not on show yet. It is heard, and play goes on.
        // What comes with a buy-in is shown together with it.
        if let Some(line) = self.coming.take_if(|it| !it.with_event) {
            self.hear(line);
        }
        self.has_been_read();
        self.nobody_looks_for_words();
        let ready = self.ready_to_deal();
        self.let_going_leave();
        if self.evening.is_over() {
            self.note_the_end();
            return true;
        }
        if ready {
            self.start_the_next_hand(seed);
        } else {
            self.dealing = Some(seed);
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
    /// back. Says whether it was taken, which it is until the end of that hand has had its time or the
    /// owner has gone on from it.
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
        self.has_been_read();
        if self.view.settlement.is_some() {
            self.leave();
        } else {
            self.cut_short = true;
        }
        self.note_the_end();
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
        if !self.leaving && self.between_hands() {
            if let Some(line) = self.coming.take_if(|it| !it.with_event) {
                self.hear(line);
            }
            self.let_going_leave();
            if self.evening.is_over() {
                self.has_been_read();
                return;
            }
        }
        let left = self.choose_for(SubmissionBetweenHands {
            after_hand: self.view.moment.hand,
            seat: self.you,
            choice: BetweenHands::Leave,
        });
        left.expect("anybody can leave between hands");
        self.left = true;
        // What another member has just done can be on its way. It happened before the end.
        while self.show_next() {}
        self.has_been_read();
    }

    // ---- What the game takes ----

    /// Has the game judge this action and notes what it takes. A member's answer is judged where it
    /// comes in, because it is noted before what it does.
    fn play(&mut self, submission: Submission) -> Result<Cost, Refusal> {
        let cost = self.evening.submit(submission)?;
        self.notes.concealed(Concealed::Played(submission));
        Ok(cost)
    }

    /// The same for what somebody does between two hands.
    fn choose_for(&mut self, submission: SubmissionBetweenHands) -> Result<Chips, Refusal> {
        let chips = self.evening.submit_between_hands(submission)?;
        self.notes.concealed(Concealed::Chose(submission));
        Ok(chips)
    }

    // ---- What is noted for the record ----

    /// The hand on show begins. The game has dealt its cards already.
    fn note_the_hand(&mut self) {
        let seats = self.view.members.keys();
        let cards = seats.filter_map(|&seat| Some((seat, self.evening.view(seat)?.private_cards?)));
        self.notes.hand_began(&self.view, cards.collect());
    }

    /// Who has dozed off, is being woken or cannot come, if that is new.
    fn note_whereabouts(&mut self) {
        if self.is_over() {
            return;
        }
        let others: Vec<Seat> = self.view.members.keys().copied().collect();
        for seat in others.into_iter().filter(|seat| *seat != self.you) {
            let now = match self.arrival(seat) {
                Arrival::OnTheWay => Whereabouts::Called,
                Arrival::UnableToCome(why) => Whereabouts::Unable(why),
                _ => match self.dozing(seat) {
                    Some(why) => Whereabouts::Asleep(why),
                    None if self.comes_back(seat) => Whereabouts::ComesBack,
                    None => Whereabouts::Here,
                },
            };
            self.notes
                .is_now(seat, now, self.sessions.being_woken(seat));
        }
    }

    fn note_the_end(&mut self) {
        if self.notes.has_ended() {
            return;
        }
        if let Some(ending) = self.ending() {
            // No event shows it to the owner.
            if self.evening.is_over() && !self.left {
                let others: Vec<Seat> = self.others().map(|(seat, _)| seat).collect();
                others
                    .into_iter()
                    .for_each(|seat| self.notes.left_you_alone(seat));
            }
            self.notes.ended(ending);
        }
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
        self.show_next_with(None)
    }

    fn show_next_with(&mut self, owner_words: Option<&str>) -> bool {
        let Some(view) = self.next_view() else {
            return false;
        };
        let event = view.history.last().expect("what led to it").clone();
        self.public.push(Happened {
            at: view.moment,
            event,
        });
        let settles = view.settlement.is_some() && self.view.settlement.is_none();
        // The first hand of an evening that came from the hall is dealt.
        if self.is_arriving() {
            self.note_the_hand();
        }
        self.put_on_show(view);
        if settles {
            let order = self.chances();
            self.floor.opens_after_a_hand(order);
            self.said_before = self.said.len();
        }
        // The first hand is dealt, so nobody is on the way any more.
        self.arrivals = None;
        let with_action = if let Some(words) = owner_words {
            let said = self.owner_line(words, true);
            self.has_been_read();
            Some(said)
        } else if let Some(coming) = self.coming.take_if(|it| it.with_event) {
            debug_assert!(matches!(
                self.view.history.last(),
                Some(Event::Acted { seat, .. } | Event::Rebought { seat, .. })
                    if *seat == coming.by
            ));
            Some(self.accept_coming(coming))
        } else {
            None
        };
        self.notes.happened(&self.view, with_action);
        if let Some(coming) = self.coming.take() {
            self.hear(coming);
        }
        self.faces_come_on_show();
        true
    }

    /// Records a coming line on show and returns it.
    fn accept_coming(&mut self, coming: Coming) -> Said {
        let Coming {
            by,
            asks,
            answers,
            with_event,
            line,
        } = coming;
        let number = self.said.len() as u32 + 1;
        let others = self
            .others()
            .filter(|(seat, _)| *seat != by)
            .map(|(seat, member)| (seat, member.name.as_str()));
        let replies = talk::member_replies(&line, self.you, others);
        match asks {
            Asks::Decide(_) => self.floor.begins(by, replies),
            Asks::Speak if self.is_arriving() && !answers => self.floor.begins(by, replies),
            _ => self.floor.follows(by, replies),
        }
        let said = Said {
            number,
            at: self.view.moment,
            with_action: with_event,
            by,
            to: line.to,
            words: line.words,
            expression: Some(line.expression),
        };
        self.said.push(said.clone());
        self.last_seen.insert(by, line.expression);
        self.unread = Some(number);
        if self.view.settlement.is_some() && self.meant.get(&by) == Some(&Afterwards::Leave) {
            self.announce_going(by);
        }
        said
    }

    /// The line comes on show by itself, and waits there to be read.
    fn hear(&mut self, coming: Coming) {
        let said = self.accept_coming(coming);
        self.notes.said(&said);
    }

    /// The owner goes on with the game, so nobody else speaks. An answer that has come and is still
    /// unseen is not lost by it.
    fn stop_talking(&mut self) {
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
        self.at_rest = Duration::ZERO;
        self.stood = false;
    }

    // ---- After the hand ----

    /// What was settled during the hand comes about once its end has had its time, or the owner has gone
    /// on from it: the owner leaves, or members show that they are going home, or one tops up, or whoever is going home
    /// leaves once the talk has ended, or the hand starts that the owner asked for.
    fn go_on_after_the_hand(&mut self) {
        while let Some(step) = self.after_hand_step() {
            match step {
                AfterHand::OwnerLeaves => {
                    self.leave();
                    self.shown_at = Some(self.now);
                    return;
                }
                AfterHand::AnnounceGoing(seats) => {
                    for seat in seats {
                        self.announce_going(seat);
                    }
                }
                AfterHand::TopUp(meant) => {
                    let done = self.choose_for(meant);
                    done.expect("the game has just said that it takes this");
                    self.show_next();
                    self.shown_at = Some(self.now);
                    return;
                }
                AfterHand::LeaveNow(seat) => {
                    self.leave_seat(seat);
                    self.shown_at = Some(self.now);
                    return;
                }
                AfterHand::GoingLeave => {
                    if self.dealing.is_some() {
                        let ready = self.ready_to_deal();
                        self.let_going_leave();
                        if !self.is_over()
                            && ready
                            && let Some(seed) = self.dealing.take()
                        {
                            self.start_the_next_hand(seed);
                        }
                    } else if let Some(seat) = self.next_going() {
                        self.leave_seat(seat);
                    }
                    self.shown_at = Some(self.now);
                    return;
                }
                AfterHand::Deal => {
                    if let Some(seed) = self.dealing.take() {
                        self.start_the_next_hand(seed);
                        self.shown_at = Some(self.now);
                    }
                    return;
                }
            }
        }
    }

    fn after_hand_step(&self) -> Option<AfterHand> {
        if !self.stood || self.view.settlement.is_none() {
            return None;
        }
        if self.leaving {
            return Some(AfterHand::OwnerLeaves);
        }
        let ready = self.meant_leave_ready();
        if !ready.is_empty() {
            let awake: Vec<Seat> = ready
                .iter()
                .copied()
                .take_while(|seat| self.sessions.is_awake(*seat))
                .collect();
            return if !awake.is_empty() {
                Some(AfterHand::AnnounceGoing(awake))
            } else {
                Some(AfterHand::LeaveNow(ready[0]))
            };
        }
        if let Some(meant) = self.meant_top_up_next() {
            return Some(AfterHand::TopUp(meant));
        }
        if let Some(seat) = self.going_asleep() {
            return Some(AfterHand::LeaveNow(seat));
        }
        if self.ready_for_going_home_to_leave() && !self.going.is_empty() {
            return Some(AfterHand::GoingLeave);
        }
        if self.waits_for() == WaitsFor::Deal && self.dealing.is_some() {
            return Some(AfterHand::Deal);
        }
        None
    }

    fn start_the_next_hand(&mut self, seed: Seed) {
        self.notes.shuffles(seed.number());
        let started = self.evening.next_live_hand(seed);
        started.expect("everybody at the table has chips");
        let opening = Moment {
            hand: self.view.moment.hand + 1,
            position: 0,
        };
        let view = self.evening.view_at(self.you, opening);
        self.put_on_show(view.expect("the owner plays the next hand"));
        self.note_the_hand();
        self.dealing = None;
        self.meant.clear();
        self.going.clear();
        self.floor.closes();
    }

    /// Whether this member is going home after the hand on show.
    fn is_going_home(&self, seat: Seat) -> bool {
        self.going.contains(&seat)
            || (self.view.settlement.is_some() && self.meant.get(&seat) == Some(&Afterwards::Leave))
    }

    /// Whether every other member still at the table is going home after this hand, so no next
    /// hand can follow.
    pub fn nobody_else_stays(&self) -> bool {
        let mut others = self.others().peekable();
        self.view.settlement.is_some()
            && others.peek().is_some()
            && others.all(|(seat, _)| self.going.contains(&seat))
    }

    /// Everybody staying who sleeps or is being woken.
    fn not_awake_staying(&self) -> Vec<Seat> {
        self.sessions
            .not_awake()
            .into_iter()
            .filter(|seat| !self.is_going_home(*seat))
            .collect()
    }

    /// Marks this member as visibly going home after the hand on show, while they stay seated for
    /// goodbyes in their current session.
    fn announce_going(&mut self, seat: Seat) {
        self.meant.remove(&seat);
        self.going.insert(seat);
        if self.nobody_else_stays() {
            self.dealing = None;
        }
        self.faces_come_on_show();
    }

    /// Submits this member's departure to the game and puts it on show.
    fn leave_seat(&mut self, seat: Seat) {
        self.going.remove(&seat);
        self.meant.remove(&seat);
        self.chosen.remove(&seat);
        let left = self.choose_for(SubmissionBetweenHands {
            after_hand: self.view.moment.hand,
            seat,
            choice: BetweenHands::Leave,
        });
        left.expect("anybody can leave between hands");
        self.floor.leaves(seat);
        self.nobody_wakes(seat);
        self.show_next();
        if self.is_over() || self.nobody_else_stays() {
            self.dealing = None;
        }
    }

    /// Lets every member who is going home leave now, clockwise after the owner.
    fn let_going_leave(&mut self) {
        let seats: Vec<Seat> = self
            .members_after_you()
            .map(|(seat, _)| seat)
            .filter(|seat| self.is_going_home(*seat))
            .collect();
        for seat in seats {
            if self.evening.is_over() {
                break;
            }
            self.leave_seat(seat);
        }
    }

    /// The first member clockwise after the owner who is going home.
    fn next_going(&self) -> Option<Seat> {
        self.members_after_you()
            .map(|(seat, _)| seat)
            .find(|seat| self.going.contains(seat))
    }

    /// The first member clockwise after the owner who is going home and has no live session left.
    fn going_asleep(&self) -> Option<Seat> {
        self.members_after_you().map(|(seat, _)| seat).find(|seat| {
            self.going.contains(seat)
                && !self.sessions.is_awake(*seat)
                && self.coming.as_ref().is_none_or(|it| it.by != *seat)
        })
    }

    /// Whether nothing stands before going-home members leaving (talk after the hand has ended or
    /// the owner has asked for the next hand).
    fn ready_for_going_home_to_leave(&self) -> bool {
        self.stood
            && self.view.settlement.is_some()
            && self.next_view().is_none()
            && self.unread.is_none()
            && self.coming.is_none()
            && self.open.is_none()
            && !self.has_unannounced_meant()
            && self.at_zero_to_ask().is_none()
            && (self.dealing.is_some() || self.speaks_next().is_none())
    }

    /// Whether nothing other than going-home members stands before dealing the next hand.
    fn ready_to_deal(&self) -> bool {
        self.stood
            && self.next_view().is_none()
            && self.coming.is_none()
            && self.open.is_none()
            && self.meant_top_up_next().is_none()
            && self.at_zero_to_ask().is_none()
            && self.not_awake_staying().is_empty()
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

    /// What the first member clockwise after the owner said they would top up and still has to,
    /// once the hand is settled. Whoever said to top up does so only where the game lets them.
    fn meant_top_up_next(&self) -> Option<SubmissionBetweenHands> {
        self.members_after_you().find_map(|(seat, _)| {
            if self.meant.get(&seat) != Some(&Afterwards::TopUp) {
                return None;
            }
            let meant = SubmissionBetweenHands {
                after_hand: self.view.moment.hand,
                seat,
                choice: BetweenHands::TopUp,
            };
            let open = self.evening.check_between_hands(meant).is_ok();
            open.then_some(meant)
        })
    }

    /// Members clockwise after the owner who said they leave and are ready to be shown as going
    /// home (not waiting on a line of theirs to come on show).
    fn meant_leave_ready(&self) -> Vec<Seat> {
        self.members_after_you()
            .map(|(seat, _)| seat)
            .filter(|seat| {
                self.meant.get(seat) == Some(&Afterwards::Leave)
                    && self.coming.as_ref().is_none_or(|it| it.by != *seat)
            })
            .collect()
    }

    /// Whether anything settled during the hand has still to come on show before play goes on.
    fn has_unannounced_meant(&self) -> bool {
        self.meant_top_up_next().is_some() || !self.meant_leave_ready().is_empty()
    }

    /// The first member clockwise after the owner who has no chips left and has not already said
    /// they are going home.
    fn at_zero_to_ask(&self) -> Option<Seat> {
        self.members_after_you()
            .find(|(seat, stack)| *stack == 0 && !self.is_going_home(*seat))
            .map(|(seat, _)| seat)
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
        if self.going.contains(&seat) {
            return Doing::GoingHome;
        }
        if self.view.settlement.is_some() && self.view.members[&seat].stack == 0 {
            let asked = self.asks(seat) || !self.sessions.is_awake(seat);
            return Doing::AtZero(asked.then(|| self.state(seat)));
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

    /// Takes back the question that is open, spending any chance it held.
    fn withdraw(&mut self) {
        self.floor.finished();
        self.drop_open();
    }

    /// Takes back the question that is open, keeping its chance at its place on the floor.
    fn withdraw_interrupted(&mut self) {
        self.floor.interrupted();
        self.drop_open();
    }

    fn drop_open(&mut self) {
        let question = self.open.take().map(|open| open.question.number);
        self.withdrawn.extend(question);
    }

    fn tell_what_is_withdrawn(&mut self, seats: &mut dyn Seats) {
        for question in self.withdrawn.drain(..) {
            seats.withdraw(question);
            self.notes.concealed(Concealed::Withdrawn { question });
        }
        for seat in self.not_to_be_woken.drain(..) {
            seats.stop_waking(seat);
        }
    }

    /// The evening is over, so every question is taken back, and nobody has to be woken.
    fn nobody_is_asked_any_more(&mut self) {
        self.withdraw();
        let taking_a_seat = self.arrivals.as_mut().map(Arrivals::withdraw);
        self.withdrawn.extend(taking_a_seat.into_iter().flatten());
        for seat in self.sessions.not_awake() {
            self.nobody_wakes(seat);
        }
    }

    fn tell_who_has_gone_home(&mut self, seats: &mut dyn Seats) {
        for seat in SEATS.into_iter().filter(|seat| *seat != self.you) {
            let came = self.evening.account(seat).is_some();
            let there = !self.is_over() && self.evening.view(seat).is_some();
            if came && !there && self.gone_home.insert(seat) {
                seats.goes_home(seat);
            }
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
        // A decision beyond a new card is too late to answer an action of the owner's.
        // Only a decision already on show can serve as that reply.
        let answering_action = self
            .said
            .iter()
            .rev()
            .take_while(|line| line.at == self.view.moment)
            .any(|line| line.by == self.you && line.with_action);
        let decides = if self.is_arriving() {
            None
        } else if answering_action {
            self.view.decision
        } else {
            self.evening.view(self.you)?.decision
        };
        let decides = decides.map(|decision| decision.seat);
        let there = |seat| self.view.members.contains_key(&seat) && self.sessions.is_awake(seat);
        let may = |seat| Some(seat) != decides && there(seat);
        self.floor.next(may)
    }

    /// Who is to be asked now, if no question is open. Nobody is who has to be woken first.
    fn to_ask(&self) -> Option<(Seat, Asks)> {
        self.next_to_answer()
            .filter(|(seat, _)| self.sessions.is_awake(*seat))
    }

    /// Whose answer comes next, whether or not they are awake. During a hand replies come
    /// before play goes on. After it the talk comes last.
    fn next_to_answer(&self) -> Option<(Seat, Asks)> {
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
                if self.leaving || self.has_unannounced_meant() {
                    return None;
                }
                match self.at_zero_to_ask() {
                    Some(seat) => Some((seat, Asks::BuyInOrLeave { after_hand })),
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
        let why = match asks {
            // Taking a seat and coming back bring no line, so they spend no chance on the floor.
            Asks::TakeSeat | Asks::ComeBack => None,
            Asks::Decide(_) | Asks::BuyInOrLeave { .. } | Asks::Speak => self.floor.ask(seat),
        };
        let now_told = Told {
            events: self.public.len(),
            lines: self.said.len(),
            looks: self.looked.len(),
        };
        let before = self.told.insert(seat, now_told);
        let is_fresh = self.sessions.knows_nothing(seat);
        let told = match asks {
            // Whoever comes to the table was not there to hear what was said before.
            Asks::TakeSeat => {
                self.came_after.insert(seat, now_told);
                now_told
            }
            _ if is_fresh => Told {
                events: 0,
                ..self.came_after.get(&seat).copied().unwrap_or_default()
            },
            _ => before.unwrap_or_default(),
        };
        let mut awaited = self
            .arrivals
            .as_ref()
            .map_or_else(BTreeSet::new, Arrivals::awaited);
        awaited.remove(&seat);
        let open = Open {
            question: Question {
                number: self.asked,
                seat,
                session: self.sessions.number(seat),
                asks,
                view,
                since: self.public[told.events..].to_vec(),
                said: self.said[told.lines..].to_vec(),
                looked: self.looked[told.looks..].to_vec(),
                faces: self.faces_for(seat),
                awaited,
                going_home: self.going.clone(),
                introductions: match asks {
                    Asks::TakeSeat => self.introductions.clone(),
                    _ if is_fresh => self.introductions.clone(),
                    _ => BTreeMap::new(),
                },
                recalls: is_fresh.then(|| Recalls {
                    cards: self.cards_so_far(seat),
                    afterwards: self.meant.get(&seat).copied(),
                }),
                invitation: match (asks, why) {
                    (Asks::Speak, _) | (_, Some(Invitation::MayBeFrom(_))) => why,
                    _ => None,
                },
                wears: self.last_chosen(seat),
            },
            asked_at: self.now,
            refused: 0,
        };
        self.notes.asked(&open.question, self.now);
        open
    }

    /// The private cards of this member in each hand up to the moment on show.
    fn cards_so_far(&self, seat: Seat) -> BTreeMap<u32, [Card; 2]> {
        let on_show = self.view.moment;
        let hands = (1..=on_show.hand).filter_map(|hand| {
            let moments = (0..).map(|position| Moment { hand, position });
            let by_now = moments.take_while(|it| hand < on_show.hand || *it != after(on_show));
            let mut views = by_now.map_while(|moment| self.evening.view_at(seat, moment));
            Some((hand, views.find_map(|view| view.private_cards)?))
        });
        hands.collect()
    }

    /// This member has taken their seat, and can say something when their turn comes.
    fn is_seated(&mut self, seat: Seat) {
        self.heard.insert(seat, self.told[&seat]);
        let member = self.view.members[&seat].clone();
        self.sat_down.insert(seat, member);
        self.floor.takes_a_seat(seat);
    }

    /// This member has answered, to `come_back` to their seat or something else, so they are awake.
    fn has_answered(&mut self, seat: Seat, come_back: bool) {
        self.heard.insert(seat, self.told[&seat]);
        let withdrawn = &mut self.withdrawn;
        if self.sessions.answered(seat, come_back, withdrawn) {
            self.not_to_be_woken.push(seat);
        }
    }

    /// Takes an answer whole, or refuses it and changes nothing.
    fn take(&mut self, answer: &Answer) -> Result<(), Refused> {
        if answer.session != self.sessions.number(answer.seat) {
            return Err(Refused::Replaced);
        }
        let theirs = &self.expressions[&answer.seat];
        let arrivals = self.arrivals.as_mut();
        if let Some(seated) = arrivals.and_then(|it| it.take(answer, theirs)) {
            let seat = seated?;
            self.is_seated(seat);
            let took = self.notes.answered(answer, self.now);
            self.notes.took_their_seat(seat, took);
            self.chooses(answer, CameWith::TakingTheirSeat);
            return Ok(());
        }
        if let Some(back) = self.sessions.take(answer, theirs) {
            let seat = back?;
            self.has_answered(seat, true);
            let took = self.notes.answered(answer, self.now);
            self.notes.woken(seat, answer.question, took);
            self.chooses(answer, CameWith::ComingBack);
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
        if let Reply::Unclear(_) = answer.reply {
            open.refused += 1;
            return Err(Refused::Unclear);
        }
        // The line comes first, so that an action goes nowhere without its own.
        if let Some(line) = &answer.line
            && let Err(why) = may_say(seat, line, &self.view, &self.sat_down)
                .and_then(|()| theirs.can_go_with_a_line(line.expression))
        {
            open.refused += 1;
            return Err(Refused::Unsayable(why));
        }
        if let Some(expression) = answer.wears
            && let Err(why) = theirs.can_wear(expression)
        {
            open.refused += 1;
            return Err(Refused::Unwearable(why));
        }
        enum Taken {
            Event(Concealed),
            GoingHome,
            Spoke,
        }
        let judged = match (asks, answer.reply.clone()) {
            (Asks::Decide(decision), Reply::Act(action)) => {
                let submission = Submission {
                    decision,
                    seat,
                    action,
                };
                self.evening
                    .submit(submission)
                    .map(|_| Taken::Event(Concealed::Played(submission)))
            }
            (Asks::BuyInOrLeave { after_hand }, Reply::BetweenHands(BetweenHands::Leave)) => {
                let submission = SubmissionBetweenHands {
                    after_hand,
                    seat,
                    choice: BetweenHands::Leave,
                };
                self.evening
                    .check_between_hands(submission)
                    .map(|_| Taken::GoingHome)
            }
            (Asks::BuyInOrLeave { after_hand }, Reply::BetweenHands(choice)) => {
                let submission = SubmissionBetweenHands {
                    after_hand,
                    seat,
                    choice,
                };
                let chosen = self.evening.submit_between_hands(submission);
                chosen.map(|_| Taken::Event(Concealed::Chose(submission)))
            }
            (Asks::Speak, Reply::Speak) => Ok(Taken::Spoke),
            _ => {
                open.refused += 1;
                return Err(Refused::NotWhatWasAsked);
            }
        };
        match judged {
            Ok(taken) => {
                let answers = self.floor.finished();
                self.open = None;
                let took = self.notes.answered(answer, self.now);
                self.notes.is_awake(seat);
                let (with_event, with) = match taken {
                    Taken::Event(done) => {
                        self.notes.comes_on_show(seat, took);
                        self.notes.concealed(done);
                        (true, CameWith::WhatTheyDid)
                    }
                    Taken::GoingHome => {
                        self.notes.comes_on_show(seat, took);
                        self.meant.insert(seat, Afterwards::Leave);
                        (false, CameWith::GoingHome)
                    }
                    Taken::Spoke => {
                        match answer.line.is_some() {
                            true => self.notes.comes_on_show(seat, took),
                            false => self.notes.seen(Seen::SaidNothing { seat, took }),
                        }
                        (false, CameWith::NothingToSay)
                    }
                };
                let with = match answer.line {
                    Some(_) => CameWith::TheirLine,
                    None => with,
                };
                let line = answer.line.clone();
                self.coming = line.map(|line| Coming {
                    by: seat,
                    asks,
                    answers,
                    with_event,
                    line,
                });
                // Between hands the reply itself says what they do. Once a member is visibly
                // going home, they stay going home.
                if let (Asks::Decide(_) | Asks::Speak, Some(afterwards)) = (asks, answer.afterwards)
                    && !self.going.contains(&seat)
                {
                    self.meant.insert(seat, afterwards);
                }
                self.has_answered(seat, false);
                self.chooses(answer, with);
                Ok(())
            }
            Err(refusal) => {
                open.refused += 1;
                Err(Refused::ByTheGame(refusal))
            }
        }
    }
}

/// One step that runs after a hand is settled, once its end has had its time or the owner has gone on from it.
enum AfterHand {
    OwnerLeaves,
    AnnounceGoing(Vec<Seat>),
    TopUp(SubmissionBetweenHands),
    LeaveNow(Seat),
    GoingLeave,
    Deal,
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
    if matches!(&line.to, To::Members(listeners) if listeners.is_empty()) {
        return Err(Unsayable::ToNobody);
    }
    if line
        .to
        .seats()
        .iter()
        .any(|listener| *listener == speaker || !hears(*listener))
    {
        return Err(Unsayable::ToNobody);
    }
    Ok(())
}

/// Whether this event is an answer of this member's.
fn is_done_by(seat: Seat, event: &Event) -> bool {
    matches!(event, Event::Acted { seat: who, .. } | Event::Rebought { seat: who, .. }
        if *who == seat)
}

/// The moment after this one in the same hand.
fn after(moment: Moment) -> Moment {
    Moment {
        position: moment.position + 1,
        ..moment
    }
}

/// How long the moment on show stays when nothing moves. A pot that is awarded turns other cards gold.
fn stays_at_least(view: &View) -> Duration {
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
