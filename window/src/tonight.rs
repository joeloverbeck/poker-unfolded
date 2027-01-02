//! The time in the club's hall, before the owner sits down: whose page is open, what they have
//! written of themselves, and whether an evening can begin here at all.
//!
//! An evening is on in one window at a time. So the hall takes the turn for it first, and calls the
//! members only then. A window that finds another evening on calls nobody.
//!
//! What the owner has written is kept whenever they go through a door: to the table or home. If it
//! cannot be kept they are told, and stay in the hall with all that they wrote. The same door then
//! takes them through without keeping it.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::prelude::*;
use bevy::window::{CursorMoved, WindowFocused};
use poker_files::{Draft, EveningOn, Folder, NotNow, Trouble};
use poker_unfolded::{Seat, Seed};
use poker_words::{self as say, YOU};
use running_evening::{Arrival, Bell, Hall, Introduction, NotAnIntroduction, Seats};

use crate::play::{Label, Table, Underway};
use crate::portraits::Portraits;
use crate::recording::Recording;

/// The members' seats, clockwise from the owner's left.
pub const MEMBERS: [Seat; 3] = [Seat::B, Seat::C, Seat::D];

/// So many can hang side by side in the row of one seat.
pub const PLACES: usize = 8;

/// Gives the seed that shuffles the next hand, or nothing if it could not get one.
pub type Seeds = Box<dyn FnMut() -> Option<Seed> + Send + Sync>;

/// Which member comes to each seat, clockwise from the owner's left: their place, counted from 0,
/// among everybody who takes it.
pub type Lineup = [usize; 3];

/// A member who can be expected tonight.
pub struct Expected {
    pub introduction: Introduction,
    /// Who plays them, as a sentence.
    pub played_by: String,
    /// The pictures of their faces. Without any, their place has none.
    pub portraits: Option<Portraits>,
    /// The frame that is theirs on the wall, from 1 to 8 as `art/rounds/06-wall/elements/frames`
    /// counts them.
    pub frame: usize,
}

/// What the window says of an evening with one lineup.
pub struct Notice {
    /// All that leaves this computer, and for whom. It stands in sight on every page.
    pub leaves: String,
    /// What stands at the table.
    pub label: Label,
}

/// What a program that opens in the hall brings along for the evening.
pub struct Tonight {
    /// Everybody who takes each seat, at least one for each, clockwise from the owner's left.
    pub members: [Vec<Expected>; 3],
    /// Whoever plays them.
    pub seats: Box<dyn Seats + Send + Sync>,
    pub seeds: Seeds,
    /// Gives the notice of an evening with this lineup.
    pub notice: Notices,
    /// Where the owner's introduction and the record of each evening are kept. Without one no
    /// evening can begin.
    pub folder: Option<Folder>,
    /// Draws who comes tonight and sets the wall once, when this window takes the turn for
    /// an evening and before anybody is called.
    pub draws: Draws,
    /// Told once the owner has sat down, with whom, before any member is asked anything.
    pub sits_down: SitsDown,
    /// Told once, when the first hand settles, which members played it with the owner.
    pub first_hand: Option<FirstHand>,
}

/// Gives the notice of an evening with a lineup.
pub type Notices = Box<dyn Fn(Lineup) -> Notice + Send + Sync>;

/// A member's place in the club's list for their seat stays the same as their portrait moves.
#[derive(Clone, Copy)]
pub struct WallMember {
    pub member: usize,
    pub evenings: u32,
}

/// The wall for this evening, in reading order.
pub struct Wall {
    pub rows: [Vec<WallMember>; 3],
    /// Another lineup for these same faces, if there is one.
    pub again: Box<dyn Fn(Lineup) -> Option<Lineup> + Send + Sync>,
}

/// Draws a lineup when the hall opens. Scripted members have no count or order of their own.
pub type Draws = Box<dyn Fn() -> (Lineup, Option<Wall>) + Send + Sync>;

/// Hears once with whom the owner has sat down.
pub type SitsDown = Box<dyn FnOnce(Lineup) + Send + Sync>;

pub type FirstHand = Box<dyn FnOnce(&[&str]) + Send + Sync>;

/// Which page is open on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Yours,
    /// That of the member with this place among everybody who takes the seat.
    Of(Seat, usize),
}

/// How the owner leaves the hall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WayOut {
    SitDown,
    NotTonight,
    /// By the title bar, or the keys that close a window.
    Close,
}

impl WayOut {
    /// What the owner does to go this way once more.
    fn again(self) -> &'static str {
        match self {
            WayOut::SitDown => "Press Sit down again",
            WayOut::NotTonight => "Press Not tonight again",
            WayOut::Close => "Close the window again",
        }
    }
}

/// Whether an evening can begin here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Door {
    Open,
    /// One is on in another window.
    AlreadyOn,
    /// It cannot be told, because of this.
    CannotTell(String),
}

/// What has gone wrong, until the owner writes on.
enum Wrong {
    /// What they wrote before could not be read.
    Reading(Trouble),
    /// It could not be kept when they wanted to go this way.
    Keeping(Trouble, WayOut),
    /// The first hand has no seed to be shuffled with.
    Shuffling,
}

pub struct InTheHall {
    seats: Box<dyn Seats + Send + Sync>,
    seeds: Seeds,
    folder: Option<Folder>,
    draws: Draws,
    wall: Option<Wall>,
    another: Option<Lineup>,
    sits_down: SitsDown,
    first_hand: Option<FirstHand>,
    /// Everybody who takes each seat.
    members: BTreeMap<Seat, Vec<Expected>>,
    notices: Notices,
    /// The notice of an evening with the lineup on show.
    pub notice: Notice,
    /// The members on their way, and the turn for the evening, while the door is open.
    open: Option<(Hall, EveningOn)>,
    door: Door,
    pub page: Page,
    draft: Draft,
    /// The fields have to follow the draft.
    pub draft_set: bool,
    /// What the file is known to hold. Nothing is as good as an empty introduction.
    kept: Draft,
    wrong: Option<Wrong>,
    /// How often they were told that something went wrong.
    pub told: u32,
}

impl InTheHall {
    pub fn enter(tonight: Tonight) -> Self {
        let Tonight {
            members,
            seats,
            seeds,
            notice: notices,
            folder,
            draws,
            sits_down,
            first_hand,
        } = tonight;
        let mut hall = InTheHall {
            seats,
            seeds,
            folder,
            draws,
            wall: None,
            another: None,
            sits_down,
            first_hand,
            members: MEMBERS.into_iter().zip(members).collect(),
            notice: notices([0; 3]),
            notices,
            open: None,
            door: Door::AlreadyOn,
            page: Page::Yours,
            draft: Draft::default(),
            draft_set: false,
            kept: Draft::default(),
            wrong: None,
            told: 0,
        };
        hall.look_again();
        hall
    }

    /// Takes the turn for an evening, unless this window has it. It reads what the owner wrote here
    /// before, and has the members called whom the club draws. Says whether the door is now another.
    pub fn look_again(&mut self) -> bool {
        if self.open.is_some() {
            return false;
        }
        let turn = match &self.folder {
            Some(folder) => folder.begin_evening(),
            None => Err(NotNow::Trouble(Trouble::Other(
                "no folder is named for what the club keeps".to_owned(),
            ))),
        };
        let door = match turn {
            Ok(on) => {
                let introductions = MEMBERS.map(|seat| {
                    let there = self.members[&seat].iter();
                    there.map(|it| it.introduction.clone()).collect()
                });
                let own = self.members.iter().flat_map(|(seat, there)| {
                    there.iter().enumerate().filter_map(|(place, member)| {
                        let portraits = member.portraits.as_ref()?;
                        Some(((*seat, place), portraits.expressions()))
                    })
                });
                let mut hall = Hall::open(YOU, introductions).with_expressions(own.collect());
                // Nobody has been called yet, so only those who come ever are.
                let (lineup, wall) = (self.draws)();
                self.wall = wall;
                for (seat, drawn) in MEMBERS.into_iter().zip(lineup) {
                    hall.ask_instead(seat, drawn);
                }
                self.open = Some((hall, on));
                self.lineup_changed();
                self.read_what_was_kept();
                Door::Open
            }
            Err(NotNow::AlreadyOn) => Door::AlreadyOn,
            Err(NotNow::Trouble(why)) => Door::CannotTell(why.to_string()),
        };
        let another = door != self.door;
        self.door = door;
        another
    }

    pub fn rings(&mut self, bell: Bell) {
        self.seats.rings(bell);
    }

    fn read_what_was_kept(&mut self) {
        let Some(folder) = &self.folder else {
            return;
        };
        match folder.introduction() {
            Ok(kept) => {
                self.kept = kept.unwrap_or_default();
                self.draft = self.kept.clone();
                self.draft_set = true;
            }
            Err(why) => self.wrong = Some(Wrong::Reading(why)),
        }
    }

    pub fn door(&self) -> &Door {
        &self.door
    }

    pub fn folder(&self) -> Option<&Folder> {
        self.folder.as_ref()
    }

    // ---- The members ----

    /// Lets time pass up to `now`. Says whether that changed how far anybody has come.
    pub fn pass(&mut self, now: Duration) -> bool {
        let Some((hall, _)) = &mut self.open else {
            return false;
        };
        let come = |hall: &Hall| MEMBERS.map(|seat| hall.arrival(seat));
        let before = come(hall);
        hall.pass(now, &mut *self.seats);
        come(hall) != before
    }

    /// When the hall has something to do, if nothing else happens before.
    pub fn due(&self) -> Option<Duration> {
        let (hall, _) = self.open.as_ref()?;
        hall.due(&*self.seats)
    }

    /// Everybody who takes this seat, in their order.
    pub fn everybody(&self, seat: Seat) -> &[Expected] {
        self.members.get(&seat).map_or(&[], Vec::as_slice)
    }

    /// Those of them who hang on the wall, where a row has eight places. While the door is closed
    /// nobody does.
    pub fn on_the_wall(&self, seat: Seat) -> impl Iterator<Item = (usize, &Expected, Option<u32>)> {
        let there = match self.door {
            Door::Open => self.everybody(seat),
            _ => &[],
        };
        let row = self.wall.as_ref().map(|wall| {
            let at = MEMBERS.iter().position(|&it| it == seat).expect("a seat");
            &wall.rows[at]
        });
        let places = row.map_or(there.len(), Vec::len).min(PLACES);
        (0..places).map(move |place| {
            let (member, count) = match row {
                Some(row) => (row[place].member, Some(row[place].evenings)),
                None => (place, None),
            };
            (member, &there[member], count)
        })
    }

    /// Who comes tonight, by their place among everybody who takes this seat.
    pub fn tonight(&self, seat: Seat) -> usize {
        let hall = self.open.as_ref();
        hall.map_or(0, |(hall, _)| hall.tonight(seat))
    }

    fn lineup(&self) -> Lineup {
        MEMBERS.map(|seat| self.tonight(seat))
    }

    /// Have the next draw ready whenever the button is offered, without calling anybody yet.
    fn lineup_changed(&mut self) {
        let lineup = self.lineup();
        self.notice = (self.notices)(lineup);
        self.another = self.wall.as_ref().and_then(|wall| (wall.again)(lineup));
    }

    pub fn can_draw_again(&self) -> bool {
        self.another.is_some()
    }

    pub fn draw_again(&mut self) {
        if let (Some((hall, _)), Some(lineup)) = (&mut self.open, self.another) {
            for (seat, member) in MEMBERS.into_iter().zip(lineup) {
                hall.ask_instead(seat, member);
            }
            self.lineup_changed();
        }
    }

    /// Each member who comes tonight with how far they have come, clockwise from the owner's left.
    pub fn members(&self) -> impl Iterator<Item = (Seat, &Expected, Arrival)> {
        let members = self.members.iter();
        members.map(|(&seat, there)| (seat, &there[self.tonight(seat)], self.arrival(seat)))
    }

    /// How far whoever comes to this seat tonight has come.
    pub fn arrival(&self, seat: Seat) -> Arrival {
        let hall = self.open.as_ref();
        hall.map_or(Arrival::OnTheWay, |(hall, _)| hall.arrival(seat))
    }

    /// The owner asks this member to come tonight instead of whoever would have.
    pub fn ask_instead(&mut self, seat: Seat, member: usize) {
        if let Some((hall, _)) = &mut self.open
            && hall.ask_instead(seat, member)
        {
            self.lineup_changed();
        }
    }

    pub fn call_again(&mut self, seat: Seat) {
        if let Some((hall, _)) = &mut self.open {
            hall.call_again(seat);
        }
    }

    // ---- The owner's page ----

    pub fn draft(&self) -> &Draft {
        &self.draft
    }

    /// The owner has written this.
    pub fn write(&mut self, draft: Draft) {
        self.draft = draft;
        self.wrong = None;
    }

    pub fn introduction(&self) -> Result<Introduction, NotAnIntroduction> {
        Introduction::new(&self.draft.name, &self.draft.words)
    }

    /// What has gone wrong, in plain words.
    pub fn wrong(&self) -> Option<String> {
        self.wrong.as_ref().map(|wrong| match wrong {
            Wrong::Reading(why) => say::not_read(&why.to_string()),
            Wrong::Keeping(why, way) => say::not_kept(&why.to_string(), way.again()),
            Wrong::Shuffling => say::NOT_SHUFFLED.to_owned(),
        })
    }

    /// It stands on the owner's own page.
    fn tell(&mut self, wrong: Wrong) {
        self.wrong = Some(wrong);
        self.told += 1;
        self.page = Page::Yours;
    }

    /// Keeps what the owner has written, if it is not what the file holds. Says whether they can go
    /// this way: where it cannot be kept, only the second time.
    pub fn go(&mut self, way: WayOut) -> bool {
        let (Some(folder), Some(_)) = (&self.folder, &self.open) else {
            return true; // Without an evening there is no page to write on.
        };
        if self.draft == self.kept {
            return true;
        }
        match folder.keep(&self.draft) {
            Ok(()) => {
                self.kept = self.draft.clone();
                self.wrong = None;
                true
            }
            Err(why) => {
                let told = matches!(self.wrong, Some(Wrong::Keeping(_, before)) if before == way);
                match told {
                    true => self.wrong = None,
                    false => self.tell(Wrong::Keeping(why, way)),
                }
                told
            }
        }
    }

    /// Whether the owner can sit down now. Where they cannot, their own page is open and says why.
    pub fn can_sit_down(&mut self) -> bool {
        let can = self.open.is_some() && self.introduction().is_ok();
        if !can {
            self.page = Page::Yours;
        }
        can
    }

    /// The seeds that pick the first button and shuffle the first hand. Where there are none the
    /// page says so.
    pub fn first_seeds(&mut self) -> Option<[Seed; 2]> {
        let seeds = (self.seeds)().zip((self.seeds)());
        if seeds.is_none() {
            self.tell(Wrong::Shuffling);
        }
        seeds.map(|(button, deck)| [button, deck])
    }

    /// The owner sits down with what they have written, if they can.
    pub fn sit_down(self, [button, deck]: [Seed; 2]) -> Option<(Underway, EveningOn)> {
        let yours = self.introduction().ok()?;
        let lineup = self.lineup();
        let (hall, on) = self.open?;
        let members = self.members.into_iter().zip(lineup);
        let members = members.map(|((seat, mut there), comes)| (seat, there.swap_remove(comes)));
        let members: BTreeMap<Seat, Expected> = members.collect();
        let played_by = members.iter();
        let played_by = played_by.map(|(&seat, member)| (seat, member.played_by.clone()));
        let played_by = played_by.collect();
        let record = self
            .folder
            .map(|it| Recording::begins(it, played_by, self.first_hand));
        let brought = members.into_iter();
        let brought = brought.map(|(seat, member)| (seat, member.portraits));
        (self.sits_down)(lineup);
        let underway = Underway {
            evening: hall.sit_down(yours, button, deck),
            seats: self.seats,
            seeds: self.seeds,
            label: self.notice.label,
            portraits: brought.filter_map(|(seat, it)| Some((seat, it?))).collect(),
            record,
        };
        Some((underway, on))
    }
}

/// The evening in another window can have ended in the meantime. So where no evening could begin,
/// the hall looks again once this window has the keyboard back, and when the owner moves the mouse
/// over it. It never looks by itself: a window that nobody is at would take the turn from the one
/// that the owner opens next.
pub fn look_again(
    mut focused: MessageReader<WindowFocused>,
    mut moved: MessageReader<CursorMoved>,
    mut table: ResMut<Table>,
) {
    let back = focused.read().filter(|it| it.focused).count() > 0;
    if moved.read().count() == 0 && !back {
        return;
    }
    let hall = table.bypass_change_detection().hall_mut();
    if hall.is_some_and(InTheHall::look_again) {
        table.set_changed();
    }
}
