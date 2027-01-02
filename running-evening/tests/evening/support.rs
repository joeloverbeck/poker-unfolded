//! Members who arrive and answer as a test tells them, and the owner at seat A.

use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

use poker_unfolded::{
    Action, BetweenHands, Choice, Choices, Evening, Seat, Seed, StagedDeal, StagedTable, View,
};
use running_evening::{
    Afterwards, Answer, Asks, Expression, Hall, Introduction, Line, News, Question, Refused, Reply,
    RunningEvening, Seats, Sent, To, TurnedAway, WaitsFor, Wake,
};

pub const YOU: Seat = Seat::A;

pub const SEATS: [Seat; 4] = [Seat::A, Seat::B, Seat::C, Seat::D];

pub fn seconds(seconds: f32) -> Duration {
    Duration::from_millis((seconds * 1000.0) as u64)
}

pub fn names() -> [String; 4] {
    ["You", "Bram", "Calla", "Dorn"].map(str::to_owned)
}

/// What somebody at this seat tells about themselves.
pub fn introduction(seat: Seat) -> Introduction {
    let name = &names()[seat as usize];
    let words = format!("{name} plays here on most evenings,\nand brings their own chalk.");
    Introduction::new(name, &words).expect("an introduction")
}

/// The hall with three members who are expected.
pub fn the_hall() -> Hall {
    Hall::open(
        YOU,
        [Seat::B, Seat::C, Seat::D].map(|seat| vec![introduction(seat)]),
    )
}

pub fn deck(number: u64) -> Seed {
    Seed::recorded(number)
}

/// The owner sits down, with the button at D and a deck that is always the same.
pub fn sit_down(hall: Hall) -> RunningEvening {
    hall.sit_down(introduction(YOU), evening_seed_for(Seat::D), deck(0))
}

/// The seed of an evening whose first button is at this seat.
pub fn evening_seed_for(button: Seat) -> Seed {
    let mut numbers = (0..).filter(|number| {
        let evening = Evening::live(names(), YOU, Seed::recorded(*number), Seed::recorded(0));
        evening.view(YOU).expect("the owner is seated").button == button
    });
    Seed::recorded(numbers.next().expect("each seat comes up"))
}

/// A live evening with the button at this seat, whose first deck is shuffled from `deck`.
pub fn evening(button: Seat, deck: u64) -> RunningEvening {
    let (first_button, deck) = (evening_seed_for(button), Seed::recorded(deck));
    RunningEvening::start(Evening::live(names(), YOU, first_button, deck), YOU)
}

/// The cards of the complete diagnostic deal in `docs/rules/worked-answers.md`. When all four go
/// all-in for the same stack, B wins with three sixes.
pub fn diagnostic_deal() -> StagedDeal {
    let two = |cards: &str| {
        let (first, second) = cards.split_once(' ').expect("two cards");
        [first, second].map(|card| card.parse().expect("a card"))
    };
    StagedDeal {
        private_cards: [
            (Seat::A, two("A♣ 9♦")),
            (Seat::B, two("6♥ 5♥")),
            (Seat::C, two("A♦ 8♣")),
            (Seat::D, two("7♣ 2♠")),
        ]
        .into(),
        board: ["A♥", "J♠", "6♣", "K♦", "6♠"].map(|card| card.parse().expect("a card")),
    }
}

/// An evening that starts with these cards, with 200 for everyone and the button at D.
pub fn dealt(deal: StagedDeal) -> RunningEvening {
    let table = StagedTable::for_a_new_evening(names(), YOU, Seat::D);
    let evening = Evening::staged(table, deal).expect("a legal deal");
    RunningEvening::start(evening, YOU)
}

/// How a scripted member answers, from their own view.
pub type Plays = fn(&View) -> Reply;

/// What a scripted member says with an answer about the time after the hand.
pub type Means = fn(&View) -> Option<Afterwards>;

/// What a scripted member says to the others with an answer.
pub type Says = fn(&Question) -> Option<Line>;

/// The face that a scripted member wears from an answer on, if they say so.
pub type Wears = fn(&Question) -> Option<Expression>;

/// How a scripted member comes to the club each time that they are called.
#[derive(Clone)]
pub enum Arrives {
    AtOnce,
    After(Duration),
    TurnedAway(TurnedAway),
    /// They are turned away the first time, and at once here the next.
    WhenCalledAgain(TurnedAway),
    Never,
}

/// Three scripted members. Each answers after the same wait, and everything that reaches them is
/// kept.
pub struct Scripted {
    /// `None` for members who never answer.
    pub wait: Option<Duration>,
    pub plays: Plays,
    pub means: Means,
    pub says: Says,
    pub wears: Wears,
    pub asked: Vec<Question>,
    pub refused: Vec<(Answer, Refused)>,
    pub withdrawn: Vec<u32>,
    /// The answers on their way, by when they come. A test can add its own.
    pub coming: Vec<(Duration, Answer)>,
    /// How they come to the club. Whoever is not in it arrives at once.
    pub arrives: BTreeMap<Seat, Arrives>,
    /// Who was called, by their seat and their place among everybody who sits there.
    pub called: Vec<(Seat, usize)>,
    /// What there is to hear of the members, and when. A test can add its own.
    pub news: Vec<(Duration, Seat, News)>,
    /// The sessions that no longer answer what they are asked.
    pub ended: Vec<(Seat, u32)>,
    /// What comes of each attempt to wake somebody, in their order, and after how many seconds.
    /// `None` for one of which nothing is heard. Whoever has no more of them is awake at once.
    pub wakings: VecDeque<Option<(f32, News)>>,
    pub woken: Vec<(Seat, Wake)>,
    pub no_longer_woken: Vec<Seat>,
    pub gone_home: Vec<Seat>,
    /// The words that whoever plays the members has sent and not told of.
    pub sent: Vec<Sent>,
}

impl Scripted {
    pub fn new(wait: f32, plays: Plays) -> Self {
        Scripted {
            wait: Some(seconds(wait)),
            plays,
            means: |_| None,
            says: |_| None,
            wears: |_| None,
            asked: Vec::new(),
            refused: Vec::new(),
            withdrawn: Vec::new(),
            coming: Vec::new(),
            arrives: BTreeMap::new(),
            called: Vec::new(),
            news: Vec::new(),
            ended: Vec::new(),
            wakings: VecDeque::new(),
            woken: Vec::new(),
            no_longer_woken: Vec::new(),
            gone_home: Vec::new(),
            sent: Vec::new(),
        }
    }

    /// This session of a member's ends now, with every answer that it had under way.
    pub fn ends(&mut self, seat: Seat, session: u32, now: Duration) {
        self.ended.push((seat, session));
        self.coming
            .retain(|(_, answer)| (answer.seat, answer.session) != (seat, session));
        self.news.push((now, seat, News::Ended { session }));
    }

    /// What a member was asked, without what the others were.
    pub fn asked_of(&self, seat: Seat) -> Vec<&Question> {
        let asked = self.asked.iter();
        asked.filter(|question| question.seat == seat).collect()
    }

    pub fn last(&self) -> &Question {
        self.asked.last().expect("somebody has been asked")
    }
}

impl Seats for Scripted {
    fn call(&mut self, seat: Seat, member: usize, now: Duration) {
        let before = self.called.iter().any(|(called, _)| *called == seat);
        self.called.push((seat, member));
        self.news.retain(|(_, of, _)| *of != seat);
        let arrives = self.arrives.get(&seat).unwrap_or(&Arrives::AtOnce);
        let news = match arrives.clone() {
            Arrives::AtOnce => (now, seat, News::Here),
            Arrives::After(wait) => (now + wait, seat, News::Here),
            Arrives::WhenCalledAgain(_) if before => (now, seat, News::Here),
            Arrives::TurnedAway(why) | Arrives::WhenCalledAgain(why) => {
                (now, seat, News::TurnedAway(why))
            }
            Arrives::Never => return,
        };
        self.news.push(news);
    }

    fn wake(&mut self, seat: Seat, how: Wake, now: Duration) {
        self.woken.push((seat, how));
        let what_comes = self.wakings.pop_front();
        let Some((takes, news)) = what_comes.unwrap_or(Some((0.0, News::Here))) else {
            return;
        };
        if let (Wake::SameSession, News::Here) = (how, &news) {
            self.ended.retain(|(other, _)| *other != seat);
        }
        self.news.push((now + seconds(takes), seat, news));
    }

    fn stop_waking(&mut self, seat: Seat) {
        self.no_longer_woken.push(seat);
        self.news.retain(|(_, of, _)| *of != seat);
    }

    fn news(&mut self, now: Duration) -> Vec<(Seat, News)> {
        let news = std::mem::take(&mut self.news);
        let (come, news): (Vec<_>, Vec<_>) = news.into_iter().partition(|(at, ..)| *at <= now);
        self.news = news;
        come.into_iter()
            .map(|(_, seat, news)| (seat, news))
            .collect()
    }

    fn ask(&mut self, question: &Question, now: Duration) {
        let reply = match question.asks {
            Asks::TakeSeat | Asks::ComeBack => Reply::TakeSeat,
            Asks::Speak => Reply::Speak,
            _ => (self.plays)(&question.view),
        };
        let answer = Answer {
            afterwards: (self.means)(&question.view),
            line: match question.asks {
                Asks::ComeBack => None,
                _ => (self.says)(question),
            },
            wears: (self.wears)(question),
            ..to(question, reply)
        };
        self.asked.push(question.clone());
        let ended = self.ended.contains(&(question.seat, question.session));
        if let Some(wait) = self.wait.filter(|_| !ended) {
            self.coming.push((now + wait, answer));
        }
    }

    fn withdraw(&mut self, question: u32) {
        self.withdrawn.push(question);
    }

    fn answers(&mut self, now: Duration) -> Vec<Answer> {
        let coming = std::mem::take(&mut self.coming);
        let (come, coming): (Vec<_>, Vec<_>) = coming.into_iter().partition(|(at, _)| *at <= now);
        self.coming = coming;
        come.into_iter().map(|(_, answer)| answer).collect()
    }

    fn refuse(&mut self, answer: &Answer, why: Refused, _now: Duration) {
        self.refused.push((answer.clone(), why));
    }

    fn goes_home(&mut self, seat: Seat) {
        self.gone_home.push(seat);
    }

    fn sent(&mut self) -> Vec<Sent> {
        std::mem::take(&mut self.sent)
    }

    fn next_answer(&self) -> Option<Duration> {
        let answers = self.coming.iter().map(|(at, _)| *at);
        answers.chain(self.news.iter().map(|(at, ..)| *at)).min()
    }
}

/// Each says something to the next of the three with whatever they answer.
pub fn everybody_always_talks(question: &Question) -> Option<Line> {
    let there = |seat: &Seat| question.view.members.contains_key(seat) && *seat != YOU;
    let round = [Seat::B, Seat::C, Seat::D, Seat::B, Seat::C, Seat::D];
    let after = round.into_iter().skip_while(|seat| *seat != question.seat);
    let listener = after
        .skip(1)
        .find(|seat| there(seat) && *seat != question.seat);
    let listener = listener.map_or(To::Table, To::Member);
    Some(Line {
        to: listener,
        words: "And you?".to_owned(),
        expression: Expression::Smug,
    })
}

/// The answer to this question by the member it is for.
pub fn to(question: &Question, reply: Reply) -> Answer {
    Answer {
        question: question.number,
        seat: question.seat,
        session: question.session,
        reply,
        line: None,
        wears: None,
        afterwards: None,
    }
}

/// Checks when it is free and calls otherwise. Buys in again at zero.
pub fn calls(view: &View) -> Reply {
    match &view.choices {
        Some(choices) if is_free(choices) => Reply::Act(Action::Check),
        Some(_) => Reply::Act(Action::Call),
        None => Reply::BetweenHands(BetweenHands::Rebuy),
    }
}

/// Checks when it is free and folds otherwise. Buys in again at zero.
pub fn folds(view: &View) -> Reply {
    match &view.choices {
        Some(choices) if is_free(choices) => Reply::Act(Action::Check),
        Some(_) => Reply::Act(Action::Fold),
        None => Reply::BetweenHands(BetweenHands::Rebuy),
    }
}

/// Raises everything, or checks or calls where that is closed. Buys in again at zero.
pub fn all_in(view: &View) -> Reply {
    match &view.choices {
        Some(Choices {
            raise: Choice::Offered(sizes),
            ..
        }) => Reply::Act(Action::Raise {
            to: sizes.most.total,
        }),
        _ => calls(view),
    }
}

/// Folds, calls, bets, raises and goes all-in by turns. What it does follows from the moment, the
/// seat and the choices, which are all public. Buys in again at zero.
pub fn varies(view: &View) -> Reply {
    let Some(choices) = &view.choices else {
        return Reply::BetweenHands(BetweenHands::Rebuy);
    };
    let turn = view.moment.hand as usize * 5 + view.moment.position * 3 + view.seat as usize;
    let sizes = match (&choices.bet, &choices.raise) {
        (Choice::Offered(sizes), _) => Some((sizes, false)),
        (_, Choice::Offered(sizes)) => Some((sizes, true)),
        _ => None,
    };
    let wager = |to, raises| match raises {
        true => Action::Raise { to },
        false => Action::Bet { to },
    };
    let action = match (turn % 11, sizes) {
        (0 | 5, _) if !is_free(choices) => Action::Fold,
        (2 | 7, Some((sizes, raises))) => wager(sizes.least.total, raises),
        (9, Some((sizes, raises))) => wager(sizes.most.total, raises),
        _ if is_free(choices) => Action::Check,
        _ => Action::Call,
    };
    Reply::Act(action)
}

pub fn is_free(choices: &Choices) -> bool {
    matches!(choices.check, Choice::Offered(_))
}

/// Does as this scripted member would, at the owner's decision on show.
pub fn act(evening: &mut RunningEvening, plays: Plays) {
    let decision = evening.view().decision.expect("a decision").moment;
    let Reply::Act(action) = plays(evening.view()) else {
        panic!("no action at {decision:?}");
    };
    evening.submit(decision, action).expect("a legal action");
}

/// Plays to the end of the hand, with the owner doing as this scripted member would. Gives each
/// moment that came on show by itself.
pub fn to_the_end(
    evening: &mut RunningEvening,
    seats: &mut Scripted,
    now: &mut Duration,
    you: Plays,
) -> Vec<(Duration, View)> {
    let mut shown = until_you(evening, seats, now);
    while evening.waits_for() == WaitsFor::YourDecision {
        act(evening, you);
        shown.extend(until_you(evening, seats, now));
    }
    shown
}

/// The owner buys in after the hand on show, and sees it.
pub fn buy_in(evening: &mut RunningEvening, seats: &mut Scripted, now: &mut Duration) {
    let hand = evening.view().moment.hand;
    assert_eq!(evening.choose(hand, BetweenHands::Rebuy), Ok(200));
    until_you(evening, seats, now);
}

/// Passes time until everybody has had their chance to say something after the hand on show.
pub fn let_them_talk(evening: &mut RunningEvening, seats: &mut Scripted, now: &mut Duration) {
    assert_eq!(evening.waits_for(), WaitsFor::Deal);
    until(evening, seats, now, |evening, _| {
        assert_eq!(evening.unread(), None);
        evening.looks_for_words().is_none()
    });
}

/// Whether nothing was refused but what somebody still looked for when the owner went on.
pub fn only_words_came_late(seats: &Scripted) -> bool {
    let mut refused = seats.refused.iter();
    refused.all(|(answer, why)| {
        let withdrawn = seats.withdrawn.contains(&answer.question);
        withdrawn && answer.reply == Reply::Speak && *why == Refused::NotOpen
    })
}

/// Passes time in tenths of a second until `done`, for less than an hour.
pub fn until(
    evening: &mut RunningEvening,
    seats: &mut Scripted,
    now: &mut Duration,
    done: impl Fn(&RunningEvening, &Scripted) -> bool,
) {
    for _ in 0..20_000 {
        evening.pass(*now, seats);
        if done(evening, seats) {
            return;
        }
        *now += Duration::from_millis(100);
    }
    panic!("it never came, at {:?}", evening.view().moment);
}

/// Passes time in tenths of a second until play waits for the owner. Gives each moment that came
/// on show, and when.
pub fn until_you(
    evening: &mut RunningEvening,
    seats: &mut Scripted,
    now: &mut Duration,
) -> Vec<(Duration, View)> {
    let mut shown = Vec::new();
    let mut last = evening.view().moment;
    for _ in 0..20_000 {
        evening.pass(*now, seats);
        if evening.view().moment != last {
            last = evening.view().moment;
            shown.push((*now, evening.view().clone()));
        }
        match evening.waits_for() {
            WaitsFor::Time | WaitsFor::Answer(..) | WaitsFor::Words(_) => {
                *now += Duration::from_millis(100)
            }
            _ => return shown,
        }
    }
    panic!("play never came back to the owner, at {last:?}");
}
