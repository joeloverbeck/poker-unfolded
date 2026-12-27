//! What the owner can do at the window, and what they have on show. The staged hand or the running
//! evening, and the game behind both, decide what follows.
//!
//! Before an evening comes the hall. From there the owner sits down, or plays the practice hand and
//! comes back. After a hand they go from the table to the sheet and back as they like, while the
//! members see to their chips. The next hand brings them to the table.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use bevy::prelude::*;
use poker_files::{EveningOn, Trouble};
use poker_unfolded::{
    Action, BetweenHands, Chips, Choice, Choices, Cost, Event, Help, Moment, Preview, Refusal,
    Seat, Seed, Sizes, View,
};
use poker_words as words;
use running_evening::{
    Arrival, Bell, Dozing, Face, NotPlaced, RunningEvening, Said, Seats, State, Unsayable, WaitsFor,
};
use staged_hand::{Next, StagedHand, YOU};

use crate::named::Control;
use crate::portraits::Portraits;
use crate::recording::Recording;
use crate::scrolling::LongText;
use crate::tonight::{Door, InTheHall, MEMBERS, Page, Tonight, WayOut};

/// Deals the staged hand afresh, from the opening stacks and blinds.
pub type Deal = Arc<dyn Fn() -> StagedHand + Send + Sync>;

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

/// Where the owner is in an evening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    /// In the club's hall, before they sit down.
    InTheHall,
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
    /// In the hall it is the practice hand, which lies ready.
    play: Play,
    /// The hall, while the owner is there or plays the practice hand.
    hall: Option<Box<InTheHall>>,
    /// Holds the turn for an evening that has begun in the hall, until it ends.
    on: Option<EveningOn>,
    /// Which try at the hand this is, counted from 0. Playing again starts the next.
    pub tries: u32,
    /// An earlier moment on show instead of the live one, read-only.
    looking_back: Option<View>,
    /// Help for the moment on show, worked out once for it.
    help: Help,
    /// Where the owner was reading at the live moment, kept while they look back.
    reading_now: Option<Reading>,
    /// The owner means to leave once the staged hand is over.
    leaving: bool,
    stands: Stands,
    /// The owner is asked whether the evening ends for everyone.
    asks_to_end: bool,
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
    result: f32,
    talk: f32,
    talk_on_the_sheet: f32,
    /// The number of a spoken line, and which of its sentences is on show at the table. Any other
    /// line is at its first.
    sentence: (u32, usize),
    /// How far a spoken line is scrolled where the whole of it stands, as on the sheet, and how far
    /// one of its sentences at the table. Any others are at their top.
    whole_line: (Shown, f32),
    one_sentence: (Shown, f32),
    /// How far a member's introduction is scrolled, and what leaves this computer.
    introduction: f32,
    leaves: f32,
    /// The same for why somebody is unable to come, and at each member's place for why they could
    /// not be woken.
    absence: f32,
    not_woken: [f32; 4],
}

impl Reading {
    /// A moment shown afresh: the history at its end, Help at its top and first example.
    const AFRESH: Reading = Reading {
        history: THE_END,
        example: 0,
        help: 0.0,
        settled: 0.0,
        result: 0.0,
        talk: THE_END,
        talk_on_the_sheet: THE_END,
        sentence: (0, 0),
        whole_line: (Shown::NOTHING, 0.0),
        one_sentence: (Shown::NOTHING, 0.0),
        introduction: 0.0,
        leaves: 0.0,
        absence: 0.0,
        not_woken: [0.0; 4],
    };

    pub fn place(&self, column: LongText) -> f32 {
        match column {
            LongText::Help => self.help,
            LongText::Settled => self.settled,
            LongText::Result => self.result,
            LongText::Talk => self.talk,
            LongText::TalkOnTheSheet => self.talk_on_the_sheet,
            LongText::Introduction => self.introduction,
            LongText::Leaves => self.leaves,
            LongText::Absence => self.absence,
            LongText::NotWoken(seat) => self.not_woken[seat as usize],
            LongText::Line(shown) => {
                let (scrolled, place) = match shown.sentence {
                    None => self.whole_line,
                    Some(_) => self.one_sentence,
                };
                if scrolled == shown { place } else { 0.0 }
            }
        }
    }

    pub fn place_mut(&mut self, column: LongText) -> &mut f32 {
        match column {
            LongText::Help => &mut self.help,
            LongText::Settled => &mut self.settled,
            LongText::Result => &mut self.result,
            LongText::Talk => &mut self.talk,
            LongText::TalkOnTheSheet => &mut self.talk_on_the_sheet,
            LongText::Introduction => &mut self.introduction,
            LongText::Leaves => &mut self.leaves,
            LongText::Absence => &mut self.absence,
            LongText::NotWoken(seat) => &mut self.not_woken[seat as usize],
            LongText::Line(shown) => {
                let line = match shown.sentence {
                    None => &mut self.whole_line,
                    Some(_) => &mut self.one_sentence,
                };
                line.0 = shown;
                &mut line.1
            }
        }
    }
}

/// What stands on show of a line that waits to be read: the number of the line, and at the table
/// of an evening which of its sentences, counted from 0. On the sheet the whole line stands. The
/// staged hand counts each of its sentences as a line. Lines are counted from 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    pub line: u32,
    pub sentence: Option<usize>,
}

impl Shown {
    /// The default, for a constant.
    const NOTHING: Shown = Shown {
        line: 0,
        sentence: None,
    };
}

/// Past the end of any history or talk. The layout brings it back to the end, and keeps it there
/// when that grows.
pub const THE_END: f32 = 100_000.0;

/// What a control does when it is pressed. An action carries the decision it was drawn for,
/// so a press that comes late answers no other decision.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    // In the hall.
    /// Opens a page of the sheet.
    Open(Page),
    /// Calls a member once more who is unable to come. The table has it too, while they arrive.
    CallAgain(Seat),
    /// Tries to wake a member who has dozed off, once.
    Wake(Seat),
    SitDown,
    PracticeHand,
    /// Closes the window from the hall.
    NotTonight,
    /// Goes from the practice hand to the hall.
    ToTheHall,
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
    /// An action of the owner's while a line waits to be read first. It does nothing.
    ReadFirst,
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
    /// Closes the window, once the staged hand or the evening is over. It is another press than
    /// the one before the end, so none that was meant for that one leaves.
    Leave,
    /// Deals the same hand afresh, once it is over.
    PlayAgain,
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
    /// Goes on from what waits to be read, if it still stands on show. Table Talk does it, while
    /// the table is in reach.
    Next(Shown),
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

    /// The hall, with the practice hand behind it.
    pub fn in_the_hall(tonight: Tonight) -> Self {
        let (hall, practice) = InTheHall::enter(tonight);
        Table {
            hall: Some(Box::new(hall)),
            stands: Stands::InTheHall,
            ..Self::with(practice)
        }
    }

    fn showing(help: Help, play: Play) -> Self {
        Table {
            help,
            play,
            hall: None,
            on: None,
            tries: 0,
            looking_back: None,
            reading_now: None,
            leaving: false,
            stands: Stands::AtTheTable,
            asks_to_end: false,
            left: false,
            amount: String::new(),
            amount_set: false,
            refusal: None,
            help_open: false,
            reading: Reading::AFRESH,
            paused: false,
        }
    }

    /// Whether the table itself is out of reach: behind the hall, paused, waiting for the record,
    /// covered by Help or by the question before the end, or showing an earlier moment. Then
    /// nothing goes on, nothing is placed, and no sentence is read.
    pub fn frozen(&self) -> bool {
        let covered = self.paused || self.help_open || self.asks_to_end;
        let covered = covered || self.waits_for_the_record();
        covered || self.hall().is_some() || self.looking_back.is_some()
    }

    /// The hall, while the owner is there.
    pub fn hall(&self) -> Option<&InTheHall> {
        let there = self.stands == Stands::InTheHall;
        self.hall.as_deref().filter(|_| there)
    }

    /// The same to write on the owner's page, and for a window that comes back to the front.
    pub fn hall_mut(&mut self) -> Option<&mut InTheHall> {
        let there = self.stands == Stands::InTheHall;
        self.hall.as_deref_mut().filter(|_| there)
    }

    /// Whoever plays the members of the evening that begins in this hall can ring this bell.
    pub fn rings(&mut self, bell: Bell) {
        if let Some(hall) = &mut self.hall {
            hall.rings(bell);
        }
    }

    /// Whether the hand at the table is played for practice, and leads back to the hall.
    pub fn practises(&self) -> bool {
        self.hall.is_some() && self.hall().is_none()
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
            hand: self.live_view().moment.hand,
            deal_waits: self.evening().is_some_and(RunningEvening::deal_waits),
        }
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

    /// Lets the members arrive and the evening run on up to `now`, unless the table is out of
    /// reach. Says whether that changed anything on show.
    pub fn pass(&mut self, now: Duration) -> bool {
        if let Some(hall) = &mut self.hall {
            // They go on arriving while the owner practises.
            let changed = hall.pass(now);
            return changed && self.hall().is_some();
        }
        let trouble = self.record_trouble().cloned();
        // What the owner has just done comes first.
        self.keep_the_record(now);
        let frozen = self.frozen();
        let Play::Evening(it) = &mut self.play else {
            return false;
        };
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
        it.evening.hold(frozen);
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
            self.on = None;
        }
        self.keep_the_record(now);
        // What only the table shows is drawn once it is in reach again.
        self.record_trouble() != trouble.as_ref() || after != before && !frozen
    }

    // ---- The record ----

    /// Adds what has happened since the last time to the private record.
    fn keep_the_record(&mut self, now: Duration) {
        if let Play::Evening(it) = &mut self.play {
            let noted = it.evening.take_notes();
            if let Some(record) = &mut it.record {
                record.keep(noted, now);
            }
        }
    }

    /// Why the private record could not be written the last time.
    pub fn record_trouble(&self) -> Option<&Trouble> {
        match &self.play {
            Play::Staged { .. } => None,
            Play::Evening(it) => it.record.as_ref()?.trouble(),
        }
    }

    /// Whether play is paused because the private record cannot be written. An evening that is over
    /// has nothing to pause.
    pub fn waits_for_the_record(&self) -> bool {
        self.record_trouble().is_some() && !self.has_ended()
    }

    /// When the evening goes on by itself, if nothing else happens before.
    pub fn due(&self) -> Option<Duration> {
        match (&self.play, &self.hall) {
            (_, Some(hall)) => hall.due(),
            (Play::Staged { .. }, None) => None,
            (Play::Evening(it), None) => {
                let record = it.record.as_ref().and_then(Recording::due);
                let due = [it.evening.due(&*it.seats), record];
                due.into_iter().flatten().min()
            }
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

    /// The line of an evening that the owner has not read yet. While they look back it waits out of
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
    /// at ease, since what was said and asked came later than that moment. So they are in the
    /// staged hand.
    pub fn face(&self, seat: Seat) -> Option<Face> {
        if seat == YOU || self.has_left(seat) {
            return None;
        }
        match self.evening().filter(|_| self.looking_back.is_none()) {
            Some(evening) => evening.face(seat),
            None => Some(Face::AT_EASE),
        }
    }

    /// The pictures that whoever sits here has brought along.
    pub fn portraits(&self, seat: Seat) -> Option<&Portraits> {
        match &self.play {
            Play::Staged { .. } => None,
            Play::Evening(it) => it.portraits.get(&seat),
        }
    }

    /// The name of everybody who sat down, also of whoever has left since. The owner is "You" here,
    /// whatever the members call them.
    pub fn names(&self) -> BTreeMap<Seat, String> {
        let mut names: BTreeMap<Seat, String> = match self.evening() {
            Some(evening) => {
                let standings = evening.standings().into_iter();
                standings.map(|(seat, it)| (seat, it.name)).collect()
            }
            None => {
                let members = self.view().members.iter();
                members.map(|(&seat, it)| (seat, it.name.clone())).collect()
            }
        };
        names.insert(YOU, "You".to_owned());
        names
    }

    /// What stands on show of the line that waits to be read: at the table one sentence after
    /// another, and on the sheet the whole of it.
    pub fn shown(&self) -> Option<Shown> {
        let line = self.unread()?.number;
        let sentence = match self.reading.sentence {
            (begun, sentence) if begun == line => sentence,
            _ => 0,
        };
        Some(Shown {
            line,
            sentence: (!self.at_the_sheet()).then_some(sentence),
        })
    }

    /// The owner has read what stands on show and goes on, to the next sentence or from the whole
    /// line. A press for anything else does nothing.
    pub fn read(&mut self, shown: Shown) {
        if self.shown() != Some(shown) {
            return;
        }
        let line = self.unread().map(|it| words::sentences(&it.words).len());
        match (shown.sentence, &mut self.play) {
            (Some(sentence), _) if line.is_some_and(|count| sentence + 1 < count) => {
                self.reading.sentence = (shown.line, sentence + 1);
            }
            (_, Play::Evening(it)) => {
                it.evening.read(shown.line);
            }
            (_, Play::Staged { .. }) => {}
        }
    }

    /// The owner says something in an evening. `read` is the line that was on show when they began
    /// to write.
    pub fn say(&mut self, words: &str, read: Option<u32>) -> Result<(), Unsayable> {
        match &mut self.play {
            Play::Staged { .. } => Ok(()),
            Play::Evening(it) => it.evening.say(words, read),
        }
    }

    /// The evening that is played, if one is.
    pub fn evening(&self) -> Option<&RunningEvening> {
        match &self.play {
            Play::Staged { .. } => None,
            Play::Evening(it) => Some(&it.evening),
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

    /// Whether the staged hand can be dealt once more.
    pub fn plays_again(&self) -> bool {
        !self.runs_by_itself() && !self.leaving && self.hand_is_over()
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
                // It is theirs all the same while a line waits to be read first.
                WaitsFor::Reading if it.evening.view().choices.is_some() => Next::YourDecision,
                _ if it.evening.view().settlement.is_some() => Next::HandOver,
                _ => Next::Continue,
            },
        }
    }

    /// Whether the owner has seen how the hand ended and can go on from it. In an evening it ends
    /// by itself, so that comes a moment later than the end.
    pub fn hand_is_over(&self) -> bool {
        match &self.play {
            Play::Staged { .. } => self.next_live() == Next::HandOver,
            Play::Evening(it) => it.evening.between_hands() || self.has_ended(),
        }
    }

    /// Whether the owner has said that they leave after this hand.
    pub fn leaving(&self) -> bool {
        match &self.play {
            Play::Staged { .. } => self.leaving,
            Play::Evening(it) => it.evening.is_leaving(),
        }
    }

    /// Closes the window for an owner who asks for it, as by its title bar. An evening ends for
    /// everyone with that, so they are asked first. In the hall none has begun.
    pub fn close(&mut self) {
        match self.runs_by_itself() && !self.has_ended() {
            true => self.asks_to_end = true,
            false => self.left = self.goes(WayOut::Close),
        }
    }

    /// Whether the owner can go this way, which they can from everywhere but the hall.
    fn goes(&mut self, way: WayOut) -> bool {
        self.hall_mut().is_none_or(|hall| hall.go(way))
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
        if let Some(hall) = self.hall_mut() {
            match press {
                Press::Open(page) if page != hall.page => {
                    hall.page = page;
                    self.reading.introduction = 0.0;
                    self.reading.absence = 0.0;
                }
                Press::CallAgain(seat) => hall.call_again(seat),
                Press::SitDown => self.sit_down(),
                Press::PracticeHand if self.goes(WayOut::Practice) => {
                    self.deal_afresh(Stands::AtTheTable);
                }
                Press::NotTonight => self.left = self.goes(WayOut::NotTonight),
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
        let plays = matches!(
            press,
            Press::Continue
                | Press::Act { .. }
                | Press::Wager { .. }
                | Press::Amount(_)
                | Press::ToTheSheet { .. }
        );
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
                if self.next_live() != Next::HandOver
                    && self.live_view().moment.hand == hand
                    && !self.is_arriving()
                    && !self.practises() =>
            {
                match &mut self.play {
                    Play::Staged { .. } => self.leaving = !self.leaving,
                    Play::Evening(it) => {
                        let leaving = !it.evening.is_leaving();
                        it.evening.leave_after(hand, leaving);
                    }
                }
            }
            Press::ToTheHall if self.practises() => {
                self.deal_afresh(Stands::InTheHall);
                if let Some(hall) = self.hall_mut() {
                    hall.look_again();
                }
            }
            Press::CallAgain(seat) => {
                if let Play::Evening(it) = &mut self.play {
                    it.evening.call_again(seat);
                }
            }
            Press::Wake(seat) => {
                if let Play::Evening(it) = &mut self.play {
                    it.evening.wake(seat);
                }
            }
            Press::Leave if self.hand_is_over() => self.close(),
            Press::PlayAgain if self.plays_again() => self.play_again(),
            Press::ToTheSheet { .. } => {
                // "Back" leads to the sheet as the owner left it.
                if !self.back_at_the_table() {
                    self.reading.result = 0.0;
                    self.reading.talk_on_the_sheet = THE_END;
                }
                self.stands = Stands::AtTheSheet;
            }
            Press::ToTheTable { .. } if self.at_the_sheet() => {
                self.stands = Stands::BackAtTheTable;
            }
            Press::TopUp { after } => self.buy(after, BetweenHands::TopUp),
            Press::BuyIn { after } => self.buy(after, BetweenHands::Rebuy),
            Press::Deal { after } => self.deal(after),
            Press::GoOnWithout { after, seat } => {
                if let Play::Evening(it) = &mut self.play
                    && it.evening.go_on_without(after, seat)
                {
                    self.came_on_show();
                }
            }
            Press::TakeBackTheDeal { after } => {
                if let Play::Evening(it) = &mut self.play {
                    it.evening.take_back_deal(after);
                }
            }
            Press::AskToEnd => self.asks_to_end = self.runs_by_itself() && !self.has_ended(),
            // A press that comes late, or before a line has been read, finds nothing to do.
            Press::ReadFirst
            | Press::Open(_)
            | Press::SitDown
            | Press::PracticeHand
            | Press::NotTonight
            | Press::ToTheHall
            | Press::LeaveAfter { .. }
            | Press::Leave
            | Press::PlayAgain
            | Press::ToTheTable { .. }
            | Press::EndIt
            | Press::Stay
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
        self.deal_afresh(Stands::AtTheTable);
    }

    /// The staged hand dealt afresh, for an owner who now stands here. The hall stays as it is.
    fn deal_afresh(&mut self, stands: Stands) {
        let Play::Staged { deal, .. } = &self.play else {
            return;
        };
        *self = Table {
            tries: self.tries + 1,
            hall: self.hall.take(),
            stands,
            ..Table::with(deal.clone())
        };
    }

    /// Goes from the hall to the table with what the owner has written of themselves. Nothing is
    /// dealt there before all the members have come.
    fn sit_down(&mut self) {
        let Some(mut hall) = self.hall.take() else {
            return;
        };
        let ready = hall.can_sit_down() && hall.go(WayOut::SitDown);
        let Some(seeds) = ready.then(|| hall.first_seeds()).flatten() else {
            self.hall = Some(hall);
            return;
        };
        if let Some((underway, on)) = hall.sit_down(seeds) {
            *self = Table {
                tries: self.tries + 1,
                on: Some(on),
                ..Table::at(underway)
            };
        }
    }

    /// Deals the next hand, or has it wait for whoever still decides something.
    fn deal(&mut self, after: u32) {
        let Play::Evening(it) = &mut self.play else {
            return;
        };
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
            self.on = None;
        }
    }

    /// Every hand finds the owner at the table.
    fn next_hand_is_on(&mut self) {
        self.stands = Stands::AtTheTable;
        self.new_moment();
    }

    fn buy(&mut self, after: u32, choice: BetweenHands) {
        if let Play::Evening(it) = &mut self.play
            && it.evening.choose(after, choice).is_ok()
        {
            self.came_on_show();
        }
    }

    /// Ends the evening for everyone and shows what it came to, whatever else was on show.
    fn end(&mut self) {
        if let Play::Evening(it) = &mut self.play {
            it.evening.end();
        }
        self.on = None;
        self.asks_to_end = false;
        self.paused = false;
        self.help_open = false;
        self.press(Press::BackToNow);
        self.stands = Stands::AtTheSheet;
    }

    /// Another moment is on show: its Help, the history at its end, and Help at its top and
    /// first example. The talk goes on from hand to hand, so its place stays.
    fn shown_afresh(&mut self) {
        self.help = Help::of(self.view());
        self.reading = Reading {
            talk: self.reading.talk,
            whole_line: self.reading.whole_line,
            one_sentence: self.reading.one_sentence,
            ..Reading::AFRESH
        };
    }

    /// The owner typed in the amount field. Nothing is placed.
    pub fn typed(&mut self, amount: String) {
        self.amount = amount;
        self.refusal = None;
    }

    /// Every press on an action comes here, one that is late, out of turn or closed by the rules
    /// included, and the game judges it. What it refuses changes only the line that says so. A press
    /// on a button that is closed while a line waits is [`Press::ReadFirst`], and does not come here.
    fn submit(&mut self, decision: Moment, action: Action) {
        let judged = match &mut self.play {
            Play::Staged { hand, .. } => hand.submit(decision, action).map_err(NotPlaced::from),
            Play::Evening(it) => it.evening.submit(decision, action),
        };
        match judged {
            Ok(_) if self.runs_by_itself() => self.came_on_show(),
            Ok(_) => self.new_moment(),
            // Whose line it is stands above the buttons for as long as it waits.
            Err(NotPlaced::LineWaits) => {}
            Err(NotPlaced::ByTheGame(refusal)) => {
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
