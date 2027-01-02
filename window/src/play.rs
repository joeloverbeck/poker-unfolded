//! What the owner can do at the window, and what they have on show. The running evening, and the game
//! behind it, decide what follows.
//!
//! Before an evening comes the hall, where the owner sits down. After a hand they go from the table to
//! the sheet and back as they like, while the members see to their chips. The next hand brings them to
//! the table.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::time::Duration;

use bevy::prelude::*;
use poker_files::{EveningOn, Trouble};
use poker_unfolded::{
    Action, BetweenHands, Choice, Choices, Cost, Event, Help, Moment, Preview, Refusal, Seat, Seed,
    Sizes, View,
};
use poker_words::{self as words, YOU};
use running_evening::{
    Arrival, Bell, Dozing, Draft, Face, NotPlaced, RunningEvening, Said, Seats, State, Unsayable,
    WaitsFor,
};

use crate::named::Control;
use crate::portraits::{self, Portrait, Portraits};
use crate::recording::Recording;
use crate::scrolling::LongText;
use crate::tonight::{Door, InTheHall, MEMBERS, Page, Tonight, WayOut};

/// An evening for the window to run, with whoever plays the members.
pub struct Underway {
    pub evening: RunningEvening,
    pub seats: Box<dyn Seats + Send + Sync>,
    /// Gives the seed that shuffles the next hand, or nothing if it could not get one.
    pub seeds: Box<dyn FnMut() -> Option<Seed> + Send + Sync>,
    pub label: Label,
    /// The pictures of whoever brought theirs along.
    pub portraits: BTreeMap<Seat, Portraits>,
    /// Its private record, where one is kept.
    pub record: Option<Recording>,
}

/// What the top of the window says the play is, so that nobody takes it for something else.
pub struct Label {
    pub pill: &'static str,
    pub line: Cow<'static, str>,
}

/// What the window is there for.
enum Play {
    /// The hall, until the owner sits down.
    Hall(Box<InTheHall>),
    /// The evening that is played from then on.
    Evening(Box<Running>),
    /// Neither of them, only while the owner sits down.
    SittingDown,
}

/// An evening that is played, and what goes with it. Its events come on show by themselves.
struct Running {
    underway: Underway,
    /// Help for the moment on show, worked out once for it.
    help: Help,
    /// Holds the turn for an evening that has begun in the hall, until it ends.
    on: Option<EveningOn>,
}

/// Where the owner is in an evening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    /// At the table, where hands are played and end.
    AtTheTable,
    /// At the sheet, which opens once a hand is over.
    AtTheSheet,
    /// At the table again, as the hand left it.
    BackAtTheTable,
}

/// What takes the whole window, and what the largest button on it does. Where that changes, a press
/// that was meant for the one before can still come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scene {
    stands: Stands,
    /// Whether an evening can begin in the hall, and how often the owner was told there that
    /// something went wrong. After that the same button does more than before.
    hall: Option<(bool, u32)>,
    arriving: bool,
    asks_to_end: bool,
    waits_for_the_record: bool,
    ended: bool,
    hand: u32,
    deal_waits: bool,
}

/// The hand on show and everything the owner has set beside it.
#[derive(Resource)]
pub struct Table {
    play: Play,
    /// An earlier moment on show instead of the live one, read-only.
    looking_back: Option<View>,
    /// Where the owner was reading at the live moment, kept while they look back.
    reading_now: Option<Reading>,
    stands: Stands,
    /// The owner is asked whether the evening ends for everyone.
    asks_to_end: bool,
    /// The owner has left: the window closes.
    pub left: bool,
    /// What stands in the amount field: the total to bet or raise to, as it is typed.
    pub amount: String,
    /// What has set the amount, if that wasn't the field, which then has to follow it.
    pub amount_set: Option<AmountSet>,
    /// The line that says why the last press placed nothing.
    pub refusal: Option<String>,
    pub help_open: bool,
    /// What the members wear on Help's page after a hand: the faces of the moment when it was opened.
    pub faces_in_help: BTreeMap<Seat, Portrait>,
    /// "So far" is open at the table. Nothing new comes on show meanwhile, but the owner can speak
    /// and act, which closes it.
    pub so_far_open: bool,
    /// Where the owner is reading at the moment on show.
    pub reading: Reading,
    /// Nothing moves on while the table is paused, and what was set stays as it was.
    pub paused: bool,
}

/// Where the owner is reading: how far each column is scrolled down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    /// Everything done and said so far, at the table and on the sheet.
    so_far: f32,
    so_far_on_the_sheet: f32,
    /// The sentence at the head of Help.
    help: f32,
    not_ready: f32,
    result: f32,
    /// The number of a spoken line, and which of its balloons is on show at the table. Any other
    /// line is at its first.
    balloon: (u32, usize),
    /// How far a spoken line is scrolled where the whole of it stands, as on the sheet, and how far
    /// one of its balloons at the table. Any others are at their top.
    whole_line: (Shown, f32),
    one_balloon: (Shown, f32),
    /// How far a member's introduction is scrolled, and what leaves this computer.
    introduction: f32,
    leaves: f32,
    /// The same for why somebody is unable to come, and at each member's place for why they could
    /// not be woken.
    absence: f32,
    not_woken: [f32; 4],
}

impl Reading {
    /// A moment shown afresh: what was done and said at its end, and Help at its top.
    const AFRESH: Reading = Reading {
        so_far: THE_END,
        so_far_on_the_sheet: THE_END,
        help: 0.0,
        not_ready: 0.0,
        result: 0.0,
        balloon: (0, 0),
        whole_line: (Shown::NOTHING, 0.0),
        one_balloon: (Shown::NOTHING, 0.0),
        introduction: 0.0,
        leaves: 0.0,
        absence: 0.0,
        not_woken: [0.0; 4],
    };

    /// Another page of the hall is open, and begins at its top.
    fn turns_the_page(&mut self) {
        self.introduction = 0.0;
        self.absence = 0.0;
    }

    pub fn place(&self, column: LongText) -> f32 {
        match column {
            LongText::YourHand => self.help,
            LongText::NotReady => self.not_ready,
            LongText::Result => self.result,
            LongText::SoFar => self.so_far,
            LongText::SoFarOnTheSheet => self.so_far_on_the_sheet,
            LongText::Introduction => self.introduction,
            LongText::Leaves => self.leaves,
            LongText::Absence => self.absence,
            LongText::NotWoken(seat) => self.not_woken[seat as usize],
            LongText::Line(shown) => {
                let (scrolled, place) = match shown.balloon {
                    None => self.whole_line,
                    Some(_) => self.one_balloon,
                };
                if scrolled == shown { place } else { 0.0 }
            }
        }
    }

    pub fn place_mut(&mut self, column: LongText) -> &mut f32 {
        match column {
            LongText::YourHand => &mut self.help,
            LongText::NotReady => &mut self.not_ready,
            LongText::Result => &mut self.result,
            LongText::SoFar => &mut self.so_far,
            LongText::SoFarOnTheSheet => &mut self.so_far_on_the_sheet,
            LongText::Introduction => &mut self.introduction,
            LongText::Leaves => &mut self.leaves,
            LongText::Absence => &mut self.absence,
            LongText::NotWoken(seat) => &mut self.not_woken[seat as usize],
            LongText::Line(shown) => {
                let line = match shown.balloon {
                    None => &mut self.whole_line,
                    Some(_) => &mut self.one_balloon,
                };
                line.0 = shown;
                &mut line.1
            }
        }
    }
}

/// What stands on show of a line that waits to be read: the number of the line, and at the table
/// which of its balloons, counted from 0. On the sheet the whole line stands. Lines are counted from
/// 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    pub line: u32,
    pub balloon: Option<usize>,
}

impl Shown {
    /// The default, for a constant.
    const NOTHING: Shown = Shown {
        line: 0,
        balloon: None,
    };
}

/// The latest that was done, and what waits to be read.
pub type Latest = (Moment, Option<Shown>);

/// Past the end of everything done and said. The layout brings it back to the end, and keeps it there
/// when that grows.
pub const THE_END: f32 = 100_000.0;

/// What has set the amount other than typing: a button beside the field, or a new decision.
#[derive(Clone, Copy)]
pub enum AmountSet {
    ByAButton,
    Afresh,
}

/// What a control does when it is pressed. An action carries the decision it was drawn for,
/// so a press that comes late answers no other decision.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    // In the hall.
    /// Opens a page on the board of the hall.
    Open(Page),
    /// Asks the member at this place among everybody who takes this seat to come tonight.
    AskInstead(Seat, usize),
    DrawAgain,
    /// Calls a member once more who is unable to come. The table has it too, while they arrive.
    CallAgain(Seat),
    /// Tries to wake a member who has dozed off, once.
    Wake(Seat),
    SitDown,
    /// Closes the window from the hall.
    NotTonight,
    /// Both ends of the click must meet the same decision and waiting line.
    Place {
        decision: Moment,
        button: ActionButton,
        waiting: Option<u32>,
    },
    /// An action of the owner's while a line waits to be read first. It does nothing.
    ReadFirst,
    /// Puts a total in the amount field.
    Amount(u32),
    OpenHelp,
    CloseHelp,
    /// Opens and closes "So far" at the table.
    OpenSoFar,
    CloseSoFar,
    Pause,
    Resume,
    /// Shows the moment before the one on show, read-only: "Look back" from the live moment,
    /// and "Earlier" from there.
    Earlier,
    Later,
    /// Shows the live moment again, as it was left.
    BackToNow,
    /// Says that the owner leaves once this hand is over, or takes that back.
    LeaveAfter {
        hand: u32,
    },
    /// Closes the window, once the evening is over. It is another press than the one before the end,
    /// so none that was meant for that one leaves.
    Leave,
    // Between two hands of an evening each press has the number of the hand before. One that was
    // made after an earlier hand does nothing.
    /// Goes from the table to the sheet.
    ToTheSheet {
        after: u32,
    },
    /// Goes from the sheet to the table as the hand left it.
    ToTheTable {
        after: u32,
    },
    TopUp {
        after: u32,
    },
    /// Buys in again without any chips.
    BuyIn {
        after: u32,
    },
    /// Deals the next hand, as soon as nobody has to decide anything before it.
    Deal {
        after: u32,
    },
    /// Goes on without a member who has dozed off. They leave with their whole stack.
    GoOnWithout {
        after: u32,
        seat: Seat,
    },
    /// Takes back a deal that still waits for somebody.
    TakeBackTheDeal {
        after: u32,
    },
    /// Asks whether the evening ends for everyone.
    AskToEnd,
    /// Answers that it does.
    EndIt,
    /// Answers that it does not. Everything is as it was.
    Stay,
    /// Says what stands in the field, as Enter there does, and places nothing.
    Say,
    /// Goes on from what waits to be read, if it still stands on show and the table is in reach.
    /// [`Table::read`] does it.
    Next(Shown),
}

impl Press {
    /// An action with no waiting line or amount to take from the field.
    pub fn act(decision: Moment, action: Action) -> Self {
        Self::Place {
            decision,
            button: ActionButton::Fixed(action),
            waiting: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionButton {
    Fixed(Action),
    /// A bet or raise to the total in the amount field when pressed.
    Wager(Wager),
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
    /// The table with this evening.
    pub fn at(underway: Underway) -> Self {
        let help = Help::of(underway.evening.view());
        let on = None;
        Self::showing(Play::Evening(Box::new(Running { underway, help, on })))
    }

    pub fn in_the_hall(tonight: Tonight) -> Self {
        Self::showing(Play::Hall(Box::new(InTheHall::enter(tonight))))
    }

    fn showing(play: Play) -> Self {
        Table {
            play,
            looking_back: None,
            reading_now: None,
            stands: Stands::AtTheTable,
            asks_to_end: false,
            left: false,
            amount: String::new(),
            amount_set: None,
            refusal: None,
            help_open: false,
            faces_in_help: BTreeMap::new(),
            so_far_open: false,
            reading: Reading::AFRESH,
            paused: false,
        }
    }

    /// Whether the table itself is out of reach: behind the hall, paused, waiting for the record,
    /// covered by Help or by the question before the end, or showing an earlier moment. Then
    /// nothing goes on, nothing is placed, and no balloon is read.
    pub fn frozen(&self) -> bool {
        let covered = self.paused || self.help_open || self.asks_to_end;
        let covered = covered || self.waits_for_the_record();
        covered || self.hall().is_some() || self.looking_back.is_some()
    }

    /// The hall, while the owner is there.
    pub fn hall(&self) -> Option<&InTheHall> {
        match &self.play {
            Play::Hall(hall) => Some(hall),
            _ => None,
        }
    }

    /// The same to write on the owner's page, and for a window that comes back to the front.
    pub fn hall_mut(&mut self) -> Option<&mut InTheHall> {
        match &mut self.play {
            Play::Hall(hall) => Some(hall),
            _ => None,
        }
    }

    /// Whoever plays the members of the evening that begins in this hall can ring this bell.
    pub fn rings(&mut self, bell: Bell) {
        if let Some(hall) = self.hall_mut() {
            hall.rings(bell);
        }
    }

    /// How far this member has come, while the first hand is still to be dealt.
    pub fn arrival(&self, seat: Seat) -> Option<Arrival> {
        let evening = self.evening().filter(|it| it.is_arriving())?;
        MEMBERS.contains(&seat).then(|| evening.arrival(seat))
    }

    /// Whether the owner sits at the table and the first hand is still to be dealt.
    pub fn is_arriving(&self) -> bool {
        self.evening().is_some_and(RunningEvening::is_arriving)
    }

    /// Whether the sheet is on show instead of the table.
    pub fn at_the_sheet(&self) -> bool {
        self.stands == Stands::AtTheSheet
    }

    /// Whether the owner has come from the sheet to see the table once more.
    pub fn back_at_the_table(&self) -> bool {
        self.stands == Stands::BackAtTheTable
    }

    /// Whether the owner is asked if the evening ends for everyone.
    pub fn asks_to_end(&self) -> bool {
        self.asks_to_end
    }

    pub fn scene(&self) -> Scene {
        Scene {
            stands: self.stands,
            hall: self.hall().map(|it| (*it.door() == Door::Open, it.told)),
            arriving: self.is_arriving(),
            asks_to_end: self.asks_to_end,
            waits_for_the_record: self.waits_for_the_record(),
            ended: self.has_ended(),
            hand: self.evening().map_or(0, |it| it.view().moment.hand),
            deal_waits: self.evening().is_some_and(RunningEvening::deal_waits),
        }
    }

    /// The moment on show: the live one, or the earlier one the owner is looking back at.
    pub fn view(&self) -> &View {
        self.looking_back.as_ref().unwrap_or(self.live_view())
    }

    /// The live moment, whatever is on show.
    pub fn live_view(&self) -> &View {
        self.underway().evening.view()
    }

    /// What the owner knew at an earlier moment of the hand on show.
    pub fn view_then(&self, moment: Moment) -> Option<View> {
        self.underway().evening.view_then(moment)
    }

    pub fn label(&self) -> &Label {
        &self.underway().label
    }

    /// The evening for whatever only the table and the sheet show. Nothing of that is asked for in
    /// the hall.
    pub fn underway(&self) -> &Underway {
        &self.running().underway
    }

    fn underway_mut(&mut self) -> &mut Underway {
        &mut self.running_mut().underway
    }

    fn running(&self) -> &Running {
        match &self.play {
            Play::Evening(it) => it,
            _ => panic!("the owner has not sat down"),
        }
    }

    fn running_mut(&mut self) -> &mut Running {
        match &mut self.play {
            Play::Evening(it) => it,
            _ => panic!("the owner has not sat down"),
        }
    }

    /// Lets the members arrive and the evening run on up to `now`, unless the table is out of
    /// reach. Says whether that changed anything on show.
    pub fn pass(&mut self, now: Duration) -> bool {
        if let Some(hall) = self.hall_mut() {
            return hall.pass(now);
        }
        let trouble = self.record_trouble().cloned();
        // What the owner has just done comes first.
        self.keep_the_record(now);
        // Under "So far" the table is in reach, and yet nothing new comes on show.
        let held = self.frozen() || self.so_far_open;
        let it = self.underway_mut();
        let unread = |evening: &RunningEvening| evening.unread().map(|line| line.number);
        let shows = |evening: &RunningEvening| {
            let waits_for = (evening.waits_for(), evening.deal_waits());
            let over = (evening.between_hands(), evening.ending().is_some());
            let looks = (evening.looks_for_words(), evening.looks_for_an_answer());
            let talk = (evening.said().len(), unread(evening), looks);
            let come = MEMBERS.map(|seat| evening.arrival(seat));
            let come = (evening.is_arriving(), come);
            let faces = MEMBERS.map(|seat| evening.face(seat));
            let sleep = MEMBERS.map(|seat| (evening.dozing(seat), evening.comes_back(seat)));
            let standings = evening.standings();
            let doing = MEMBERS.map(|seat| standings.get(&seat).map(|it| it.doing));
            let members = (come, faces, sleep, doing);
            (evening.view().moment, waits_for, over, talk, members)
        };
        let (before, unread_before) = (shows(&it.evening), unread(&it.evening));
        it.evening.hold(held);
        it.evening.pass(now, &mut *it.seats);
        let after = shows(&it.evening);
        let another_line = unread(&it.evening) != unread_before;
        if after.0.hand != before.0.hand {
            self.next_hand_is_on();
        } else if after.0 != before.0 {
            self.came_on_show();
        } else if another_line && self.choices().is_some() {
            // Somebody has said something at the owner's decision. Why a press before that placed
            // nothing is not told again once it has been read.
            self.refusal = None;
        }
        if self.has_ended() {
            self.running_mut().on = None;
        }
        self.keep_the_record(now);
        // What only the table shows is drawn once it is in reach again, or "So far" is closed.
        self.record_trouble() != trouble.as_ref() || after != before && !held
    }

    // ---- The record ----

    /// Adds what has happened since the last time to the private record.
    fn keep_the_record(&mut self, now: Duration) {
        let it = self.underway_mut();
        let noted = it.evening.take_notes();
        if let Some(record) = &mut it.record {
            record.keep(noted, now);
        }
    }

    /// Why the private record could not be written the last time.
    pub fn record_trouble(&self) -> Option<&Trouble> {
        match &self.play {
            Play::Evening(it) => it.underway.record.as_ref()?.trouble(),
            _ => None,
        }
    }

    /// Whether play is paused because the private record cannot be written. An evening that is over
    /// has nothing to pause.
    pub fn waits_for_the_record(&self) -> bool {
        self.record_trouble().is_some() && !self.has_ended()
    }

    /// When the evening goes on by itself, or the hall, if nothing else happens before.
    pub fn due(&self) -> Option<Duration> {
        if let Some(hall) = self.hall() {
            return hall.due();
        }
        let it = self.underway();
        let record = it.record.as_ref().and_then(Recording::due);
        let due = [it.evening.due(&*it.seats), record];
        due.into_iter().flatten().min()
    }

    /// What moves comes to rest then. The next event waits for that.
    pub fn moves_until(&mut self, at_rest: Duration) {
        self.underway_mut().evening.moves_until(at_rest);
    }

    /// The member whose answer the live moment waits for, and how it is with them.
    pub fn waits_for(&self) -> Option<(Seat, State)> {
        match self.evening()?.waits_for() {
            WaitsFor::Answer(seat, state) if self.looking_back.is_none() => Some((seat, state)),
            _ => None,
        }
    }

    /// Why this member has dozed off or how waking them goes, at the live moment.
    pub fn dozing(&self, seat: Seat) -> Option<Dozing> {
        let evening = self.evening().filter(|_| self.looking_back.is_none());
        evening?.dozing(seat)
    }

    /// Whether this member has been woken and is on their way back to their seat.
    pub fn comes_back(&self, seat: Seat) -> bool {
        let evening = self.evening().filter(|_| self.looking_back.is_none());
        evening.is_some_and(|it| it.comes_back(seat))
    }

    /// Whether the hand is held up by a member who has dozed off, so that nothing ends it but the
    /// owner.
    pub fn is_held_up(&self) -> bool {
        let asleep = matches!(self.waits_for(), Some((_, State::DozedOff)));
        asleep && !self.is_arriving() && !self.hand_is_over()
    }

    /// The line that the owner has not read yet. While they look back it waits out of
    /// sight: it was said later than the moment on show.
    pub fn unread(&self) -> Option<&Said> {
        let evening = self.evening().filter(|_| self.looking_back.is_none());
        evening?.unread()
    }

    /// The member who looks for something to say, and what the window says of them.
    pub fn looks_for_words(&self) -> Option<(Seat, String)> {
        let evening = self.evening().filter(|_| self.looking_back.is_none())?;
        let seat = evening.looks_for_words()?;
        let name = self.names().remove(&seat)?;
        let thinking = words::looks_for_words(&name, evening.looks_for_an_answer());
        Some((seat, thinking))
    }

    /// Whether play stops for the talk, and nobody is asked to decide anything before it goes on.
    pub fn stops_for_the_talk(&self) -> bool {
        let evening = self.evening().filter(|_| self.looking_back.is_none());
        let waits_for = evening.map(RunningEvening::waits_for);
        matches!(waits_for, Some(WaitsFor::Reading | WaitsFor::Words(_)))
    }

    /// The face of whoever sits here at the moment on show. While the owner looks back everybody is
    /// at ease, since what was said and asked came later than that moment.
    pub fn face(&self, seat: Seat) -> Option<Face> {
        if seat == YOU || self.has_left(seat) {
            return None;
        }
        match self.evening().filter(|_| self.looking_back.is_none()) {
            Some(evening) => evening.face(seat),
            None => Some(Face::AT_EASE),
        }
    }

    /// The face that stands once nothing more of whoever sits here is to come on show.
    pub fn face_to_come(&self, seat: Seat) -> Option<Face> {
        let evening = self.evening().filter(|_| !self.has_left(seat))?;
        Some(Face::With(evening.last_chosen(seat)))
    }

    /// The pictures that whoever sits here has brought along.
    pub fn portraits(&self, seat: Seat) -> Option<&Portraits> {
        self.underway().portraits.get(&seat)
    }

    /// The name of everybody who sat down, also of whoever has left since. The owner is "You" here,
    /// whatever the members call them.
    pub fn names(&self) -> BTreeMap<Seat, String> {
        let standings = self.underway().evening.standings().into_iter();
        let mut names: BTreeMap<Seat, String> =
            standings.map(|(seat, it)| (seat, it.name)).collect();
        names.insert(YOU, "You".to_owned());
        names
    }

    /// What stands on show of the line that waits to be read: at the table one balloon after
    /// another, and on the sheet the whole of it.
    pub fn shown(&self) -> Option<Shown> {
        let line = self.unread()?.number;
        let balloon = match self.reading.balloon {
            (begun, balloon) if begun == line => balloon,
            _ => 0,
        };
        Some(Shown {
            line,
            balloon: (!self.at_the_sheet()).then_some(balloon),
        })
    }

    pub fn latest(&self) -> Latest {
        (self.live_view().moment, self.shown())
    }

    /// The owner has read what stands on show and goes on, to the next balloon or from the whole
    /// line. A press for anything else does nothing.
    pub fn read(&mut self, shown: Shown) {
        if self.shown() != Some(shown) {
            return;
        }
        let balloons = self
            .unread()
            .map(|it| crate::talk::balloons(&it.words).len());
        match shown.balloon {
            Some(balloon) if balloons.is_some_and(|count| balloon + 1 < count) => {
                self.reading.balloon = (shown.line, balloon + 1);
            }
            _ => {
                self.underway_mut().evening.read(shown.line);
            }
        }
        self.so_far_open = false;
    }

    /// The owner says the draft alone, answering only the line they began it on.
    pub fn say(&mut self, draft: Draft<'_>) -> Result<(), Unsayable> {
        self.underway_mut()
            .evening
            .say(draft.words, draft.began_at)?;
        self.so_far_open = false;
        Ok(())
    }

    /// Whether the owner has a field for words at the moment on show: not in the hall, while they look
    /// back, or once nobody is there to hear it.
    pub fn takes_words(&self) -> bool {
        self.evening().is_some() && self.looking_back.is_none() && !self.has_ended()
    }

    /// The evening that is played, if one is.
    pub fn evening(&self) -> Option<&RunningEvening> {
        match &self.play {
            Play::Evening(it) => Some(&it.underway.evening),
            _ => None,
        }
    }

    /// Whether the evening has ended, and only its totals are left.
    pub fn has_ended(&self) -> bool {
        self.evening().is_some_and(|it| it.ending().is_some())
    }

    /// Whether this place stands empty at the moment on show. When the last of the others goes, the
    /// evening ends with that, and no event of the game shows it to the owner.
    pub fn has_left(&self, seat: Seat) -> bool {
        let ending = self.evening().and_then(RunningEvening::ending);
        let at_the_end = ending.is_some_and(|it| it.left.contains_key(&seat));
        !self.view().members.contains_key(&seat) || (at_the_end && self.looking_back.is_none())
    }

    /// The earlier moment on show, while the owner looks back.
    pub fn looking_back(&self) -> Option<&View> {
        self.looking_back.as_ref()
    }

    pub fn help(&self) -> &Help {
        &self.running().help
    }

    /// Whether every pot of the hand has gone to whoever won it, or is on its way there. From then on the owner can go
    /// on from it.
    pub fn hand_is_over(&self) -> bool {
        let is_settled = |it: &RunningEvening| it.view().settlement.is_some();
        self.evening().is_some_and(is_settled) || self.has_ended()
    }

    /// Whether the owner has said that they leave after this hand.
    pub fn leaving(&self) -> bool {
        self.evening().is_some_and(RunningEvening::is_leaving)
    }

    /// Closes the window for an owner who asks for it, as by its title bar. An evening ends for
    /// everyone with that, so they are asked first. In the hall none has begun.
    pub fn close(&mut self) {
        if let Some(hall) = self.hall_mut() {
            self.left = hall.go(WayOut::Close);
        } else if self.has_ended() {
            self.left = true;
        } else {
            self.asks_to_end = true;
        }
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

    /// What the game says of the wager on show, without placing it. Nothing is sized while the
    /// owner looks back.
    pub fn preview(&self) -> Option<Result<Preview, Refusal>> {
        let (wager, _) = self.wager()?;
        let decision = self.view().decision?.moment;
        self.looking_back.is_none().then_some(())?;
        Some(self.preview_of(decision, wager.to(self.total()?)))
    }

    fn preview_of(&self, decision: Moment, action: Action) -> Result<Preview, Refusal> {
        self.underway().evening.preview(decision, action)
    }

    pub fn press(&mut self, press: Press) {
        if let Some(hall) = self.hall_mut() {
            match press {
                Press::Open(page) if page != hall.page => {
                    hall.page = page;
                    self.reading.turns_the_page();
                }
                Press::AskInstead(seat, member) => {
                    hall.ask_instead(seat, member);
                    // It names whoever comes now, from its first line on.
                    self.reading.leaves = 0.0;
                }
                Press::DrawAgain => {
                    hall.draw_again();
                    self.reading.leaves = 0.0;
                }
                Press::CallAgain(seat) => hall.call_again(seat),
                Press::SitDown => {
                    let ready = hall.can_sit_down() && hall.go(WayOut::SitDown);
                    if let Some(seeds) = ready.then(|| hall.first_seeds()).flatten() {
                        self.sit_down(seeds);
                    }
                }
                Press::NotTonight => self.left = hall.go(WayOut::NotTonight),
                // Nothing at the table is in reach from here.
                _ => {}
            }
            return;
        }
        if self.asks_to_end {
            match press {
                Press::EndIt => self.end(),
                Press::Stay => self.asks_to_end = false,
                _ => {}
            }
            return;
        }
        if self.waits_for_the_record() {
            self.asks_to_end = press == Press::AskToEnd;
            return;
        }
        if self.paused && !matches!(press, Press::Resume) {
            return;
        }
        // Nothing goes on, and nothing is placed or sized, while the table is out of reach.
        let plays = matches!(press, Press::Amount(_) | Press::ToTheSheet { .. });
        if self.frozen() && plays {
            return;
        }
        // Of the hand before the one on show, or of the one that is still being played.
        if let Press::ToTheSheet { after }
        | Press::ToTheTable { after }
        | Press::TopUp { after }
        | Press::BuyIn { after }
        | Press::Deal { after }
        | Press::GoOnWithout { after, .. }
        | Press::TakeBackTheDeal { after } = press
            && (after != self.live_view().moment.hand || !self.hand_is_over())
        {
            return;
        }
        match press {
            Press::Place { decision, button, .. } => {
                if let Some(result) = self.place(decision, button, Draft::default()) {
                    self.refusal = result.err();
                }
            }
            Press::Amount(total) => {
                self.amount = total.to_string();
                self.amount_set = Some(AmountSet::ByAButton);
                self.refusal = None;
            }
            Press::OpenHelp => {
                self.faces_in_help = portraits::when_help_opens(self);
                self.help_open = true;
                self.reading.help = Reading::AFRESH.help;
            }
            Press::CloseHelp => self.help_open = false,
            Press::OpenSoFar => {
                self.so_far_open = true;
                // It opens at the latest entry, also at the live moment that an owner who looks
                // back returns to.
                for reading in [Some(&mut self.reading), self.reading_now.as_mut()] {
                    reading.into_iter().for_each(|it| it.so_far = THE_END);
                }
            }
            Press::CloseSoFar => self.so_far_open = false,
            Press::Pause => self.paused = true,
            Press::Resume => self.paused = false,
            Press::Earlier => self.look_back(1),
            Press::Later => self.look_back(-1),
            Press::BackToNow => {
                self.looking_back = None;
                self.reading = self.reading_now.take().unwrap_or(Reading::AFRESH);
                self.help_of_the_moment();
            }
            Press::LeaveAfter { hand }
                if self.live_view().settlement.is_none()
                    && self.live_view().moment.hand == hand
                    && !self.is_arriving() =>
            {
                let evening = &mut self.underway_mut().evening;
                let leaving = !evening.is_leaving();
                evening.leave_after(hand, leaving);
            }
            Press::CallAgain(seat) => {
                self.underway_mut().evening.call_again(seat);
                self.so_far_open = false;
            }
            Press::Wake(seat) => {
                self.underway_mut().evening.wake(seat);
                self.so_far_open = false;
            }
            Press::Leave if self.has_ended() => self.left = true,
            Press::ToTheSheet { after } => {
                self.underway_mut().evening.go_on_from_the_end(after);
                // "Back" leads to the sheet as the owner left it.
                if !self.back_at_the_table() {
                    self.reading.result = 0.0;
                    self.reading.so_far_on_the_sheet = THE_END;
                }
                self.so_far_open = false;
                self.stands = Stands::AtTheSheet;
            }
            Press::ToTheTable { .. } if self.at_the_sheet() => {
                self.stands = Stands::BackAtTheTable;
            }
            Press::TopUp { after } => self.buy(after, BetweenHands::TopUp),
            Press::BuyIn { after } => self.buy(after, BetweenHands::Rebuy),
            Press::Deal { after } => self.deal(after),
            Press::GoOnWithout { after, seat } => {
                let evening = &mut self.underway_mut().evening;
                if evening.go_on_without(after, seat) {
                    self.came_on_show();
                }
            }
            Press::TakeBackTheDeal { after } => {
                self.underway_mut().evening.take_back_deal(after);
            }
            Press::AskToEnd => self.asks_to_end = !self.has_ended(),
            // A press that comes late, or before a line has been read, finds nothing to do.
            Press::ReadFirst
            | Press::Open(_)
            | Press::AskInstead(..)
            | Press::DrawAgain
            | Press::SitDown
            | Press::NotTonight
            | Press::LeaveAfter { .. }
            | Press::Leave
            | Press::ToTheTable { .. }
            | Press::EndIt
            | Press::Stay
            // The field for words and the balloon have a way of their own.
            | Press::Say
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

    /// Goes from the hall to the table with what the owner has written of themselves. Nothing is
    /// dealt there before all the members have come.
    fn sit_down(&mut self, seeds: [Seed; 2]) {
        if let Play::Hall(hall) = std::mem::replace(&mut self.play, Play::SittingDown)
            && let Some((underway, on)) = hall.sit_down(seeds)
        {
            *self = Self::at(underway);
            self.running_mut().on = Some(on);
        }
    }

    /// Deals the next hand, or has it wait for whoever still decides something.
    fn deal(&mut self, after: u32) {
        let it = self.underway_mut();
        let Some(seed) = (it.seeds)() else {
            self.refusal = Some(words::NOT_SHUFFLED.to_owned());
            return;
        };
        let before = it.evening.view().moment;
        if it.evening.deal(after, seed) {
            self.refusal = None;
        }
        if self.live_view().moment.hand != after {
            self.next_hand_is_on();
        } else if self.live_view().moment != before {
            self.came_on_show();
        }
        if self.has_ended() {
            self.running_mut().on = None;
        }
    }

    /// Every hand finds the owner at the table.
    fn next_hand_is_on(&mut self) {
        self.stands = Stands::AtTheTable;
        self.new_moment();
    }

    fn buy(&mut self, after: u32, choice: BetweenHands) {
        let evening = &mut self.underway_mut().evening;
        if evening.choose(after, choice).is_ok() {
            self.came_on_show();
        }
    }

    /// Ends the evening for everyone and shows what it came to, whatever else was on show.
    fn end(&mut self) {
        let it = self.running_mut();
        it.underway.evening.end();
        it.on = None;
        self.asks_to_end = false;
        self.paused = false;
        self.help_open = false;
        self.so_far_open = false;
        self.press(Press::BackToNow);
        self.stands = Stands::AtTheSheet;
    }

    /// Another moment is on show: its Help, from its top, and what was done and said at its end.
    fn shown_afresh(&mut self) {
        self.help_of_the_moment();
        self.reading = Reading {
            whole_line: self.reading.whole_line,
            one_balloon: self.reading.one_balloon,
            ..Reading::AFRESH
        };
    }

    fn help_of_the_moment(&mut self) {
        self.running_mut().help = Help::of(self.view());
    }

    /// The owner typed in the amount field. Nothing is placed.
    pub fn typed(&mut self, amount: String) {
        self.amount = amount;
        self.refusal = None;
    }

    /// Every press on an action comes here, one that is late, out of turn or closed by the rules
    /// included, and the game judges it. What it refuses changes only the line that says so. A press
    /// on a button that is closed while a line waits is [`Press::ReadFirst`], and does not come here.
    /// A frozen table takes no press at all, so there is no result.
    pub fn place(
        &mut self,
        decision: Moment,
        button: ActionButton,
        draft: Draft<'_>,
    ) -> Option<Result<(), String>> {
        if self.frozen() {
            return None;
        }
        let (action, incomplete) = match button {
            ActionButton::Fixed(action) => (action, false),
            ActionButton::Wager(wager) => {
                let pending = self.view().decision.is_some_and(|it| it.moment == decision);
                let total = self.total();
                (wager.to(total.unwrap_or(0)), pending && total.is_none())
            }
        };
        let evening = &mut self.underway_mut().evening;
        let placed = if incomplete {
            evening.check_action_words(decision, draft)
        } else {
            evening
                .submit_with_words(decision, action, draft)
                .map(|_| ())
        };
        Some(match placed {
            Ok(()) if incomplete => Err(words::NO_AMOUNT.to_owned()),
            Ok(()) => {
                self.so_far_open = false;
                self.came_on_show();
                Ok(())
            }
            Err(NotPlaced::LineWaits) => {
                let name = crate::talk::waiting_speaker(self).expect("a line waits");
                Err(words::read_first(&name))
            }
            Err(NotPlaced::Unsayable(why)) => Err(words::not_said(why)),
            Err(NotPlaced::ByTheGame(refusal)) => {
                Err(words::not_placed(self.view(), decision, action, refusal))
            }
        })
    }

    /// Another moment of the evening is on show, by itself or after a press of the owner's.
    /// Where they are reading stays, and an amount starts afresh only at a decision of
    /// theirs, which is new.
    fn came_on_show(&mut self) {
        self.help_of_the_moment();
        self.refusal = None;
        if let Some((_, sizes)) = self.wager() {
            self.amount = sizes.least.total.to_string();
            self.amount_set = Some(AmountSet::Afresh);
        }
    }

    /// A new moment starts with the latest that was done and the least amount on show.
    fn new_moment(&mut self) {
        self.shown_afresh();
        self.refusal = None;
        self.amount = match self.wager() {
            Some((_, sizes)) => sizes.least.total.to_string(),
            None => String::new(),
        };
        self.amount_set = Some(AmountSet::Afresh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evenings::at_your_decision;

    /// Issue #40: "Pause and review freeze public play." Looking back places nothing, and the live
    /// moment is as it was left.
    #[test]
    fn looking_back_freezes_play() {
        let (mut table, decision) = at_your_decision();
        table.press(Press::Amount(10));
        table.press(Press::Earlier);
        let then = table.view().moment;
        assert_eq!(then.position + 1, decision.position, "the moment before");
        assert_eq!(table.live_view().moment, decision);
        let call = Press::act(decision, Action::Call);
        for press in [call, Press::Amount(4)] {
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
    /// reading position". Where "So far" and Help were scrolled waits at the live moment
    /// while the owner looks back.
    #[test]
    fn back_to_now_keeps_the_reading_position() {
        let (mut table, _) = at_your_decision();
        table.press(Press::OpenHelp);
        table.reading.help = 38.0;
        table.press(Press::CloseHelp);
        table.reading.so_far = 66.0;
        let reading = table.reading;
        table.press(Press::Earlier);
        assert_eq!(table.reading.help, 0.0, "an earlier moment starts afresh");
        table.press(Press::Earlier);
        table.press(Press::Later);
        table.press(Press::BackToNow);
        assert_eq!(table.reading, reading);
    }

    /// Issue #40: "Pause and review freeze public play", and #39: Help suppresses Next and
    /// Space. Nothing is placed while the table is out of reach.
    #[test]
    fn nothing_is_placed_while_help_covers_the_table() {
        let (mut table, decision) = at_your_decision();
        let call = Press::act(decision, Action::Call);
        table.press(Press::OpenHelp);
        assert!(table.frozen());
        table.press(call);
        assert_eq!(
            table.view().moment,
            decision,
            "a call under Help did nothing"
        );
        table.press(Press::CloseHelp);
        assert!(!table.frozen());
        table.press(call);
        assert_ne!(table.view().moment, decision);
    }
}
