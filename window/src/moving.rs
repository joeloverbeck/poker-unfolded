//! What moves on the table, as `art/rounds/08-pot-and-movement` has it. The picture at rest is always complete,
//! and a movement leads to it from the picture before: until then some of what lies there is seen on its way,
//! and what tells of a card waits for that card. It is worked out from what has come on show and from the time
//! since then, so a slow picture skips ahead. The game knows nothing of it.
//!
//! [`tossing`](crate::tossing) has the chips of an event. How they fall takes some pictures to work out, and until
//! that is done the movement stands at its beginning. [`softly`](crate::softly) has the labels, the numbers under
//! the names and the headline.
//!
//! When the next hand begins, all cards that lay on the table go to the deck of whoever deals it, and that deck
//! comes over from where it was. Before the first hand there was none, so it comes softly with the first blind.
//!
//! Where the owner comes back to the table from the sheet, it begins once the table has come near: see
//! [`going`](crate::going).
//!
//! Any press of a button or a key finishes it, and does what it would do anyway. Nothing moves where the table
//! is out of reach. The next event waits until everything has come to rest.

use std::f32::consts::PI;
use std::sync::Arc;
use std::time::Duration;

use bevy::input::mouse::MouseButtonInput;
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::window::{Ime, RequestRedraw};
use poker_unfolded::{Action, Blind, Event, Help, Moment, Seat, View};
use poker_words::YOU;

use crate::arrivals::Keyed;
use crate::arriving::Arriving;
use crate::art::Art;
use crate::by_itself::Clock;
use crate::cards::{self, Edge, Gilding, Pose, Slant, Stance};
use crate::deciding::Deciding;
use crate::deck;
use crate::fading::There;
use crate::gliding::Gliding;
use crate::going::Going;
use crate::gold::Gold;
use crate::growing::Growing;
use crate::lying::{Is, Lies, Looks};
use crate::opening::Sheets;
use crate::play::Table;
use crate::reacting::Reacting;
use crate::rolling::Roll;
use crate::softly::{Comes, Soft, Softly};
use crate::table;
use crate::tossing::{COMES, Tossing};
use crate::warning::Warnings;
use crate::writing::Read;

/// The movement to the moment on show, until it has come to rest. It counts as changed when something has to
/// be drawn that was not there before, or no longer.
#[derive(Resource, Default)]
pub struct Moving {
    /// What the table showed live in the last picture.
    seen: Option<Box<View>>,
    movement: Option<Movement>,
    /// How often that has still to be done.
    to_draw: usize,
}

pub struct Movement {
    /// When its event came on show, and when it could begin.
    came: Duration,
    began: Duration,
    /// How long after that this picture is.
    time: Duration,
    /// The chips that the event moves.
    tossing: Option<Arc<Tossing>>,
    /// Whether it is known by now how long they take.
    is_known: bool,
    /// The cards on their way. Of two in the air the later one is in front.
    ways: Vec<Way>,
    /// What the owner saw before.
    was: Box<View>,
    /// What was known of the cards then, if that changes.
    before: Option<Box<Before>>,
    /// Whether a pot goes to whoever won it, or the last chips go back. That is told once the middle is free of it.
    pot_goes: bool,
    /// How long after it has begun everything is there that the event tells of.
    told: Duration,
    /// The gold edges that come then, one after the other, each with how it was before.
    edges: Vec<(Is, Edge)>,
    /// What comes or goes softly.
    soft: Vec<Comes>,
    /// The cards of the last hand.
    gathered: Vec<Looks>,
    deck: Option<DeckComes>,
}

/// How the deck comes to where it lies.
enum DeckComes {
    /// From so far away, where it lay in the last hand.
    Over(Vec2),
    /// Out of nothing. No hand has been played yet.
    Softly,
}

/// What the owner knew of their hand before the last event, and which cards had a gold edge.
pub struct Before {
    pub help: Help,
    pub gold: Gold,
}

/// How a card comes to where it lies at rest.
struct Way {
    card: Is,
    from: Pose,
    path: Path,
    /// How long after the movement has begun the card leaves, and how long it is on its way.
    leaves: Duration,
    takes: Duration,
    /// How long after it has left it begins to turn over, and how long that takes.
    turns: Option<(Duration, Duration)>,
}

enum Path {
    /// Under the deck, from whoever held it. It is seen among the cards there from the first moment.
    Folded,
    /// Off the deck to a place beside it, and from there under it.
    Burned { beside: Pose },
    /// Over beside the name of whoever shows it, where it lay face down.
    Shown,
    /// To the deck of the next hand, face down.
    Gathered { to: Pose },
    /// From the deck through the air, where it is after so long. It spins by so many degrees on the way.
    Dealt {
        arrives: Duration,
        spins: f32,
        /// The cards of the flop arrive here together, and after so long each goes to its own place.
        spreads: Option<(Pose, Duration)>,
    },
}

/// What can be seen of a card.
#[derive(PartialEq)]
pub enum Seen {
    /// Nothing: it is in the deck.
    Nothing,
    /// Its back or its face, in the air.
    Back,
    Face,
    /// All of it among what lies on the table.
    Lies,
}

pub const fn ms(milliseconds: u64) -> Duration {
    Duration::from_millis(milliseconds)
}

/// The next event waits so much longer than anything moves. One picture shows everything at rest.
pub const AT_REST: Duration = ms(20);

/// It waits for so long at most until it is known how the chips fall, which takes far less.
const UNTIL_KNOWN: Duration = Duration::from_secs(60);

/// The two cards of whoever folds leave one so long after the other, and each is so long on its way.
const FOLDED_APART: Duration = ms(120);
const FOLDED: Duration = ms(800);

/// The same for cards that are dealt. The owner's take longer and turn over meanwhile.
const DEALT_APART: Duration = ms(340);
const DEALT: Duration = ms(920);
const DEALT_TO_YOU: Duration = ms(1100);
const YOURS_TURN: (Duration, Duration) = (ms(462), ms(550));

/// How long a burned card is on its way, and how long after it has left the first card for the board does so.
const BURNED: Duration = ms(600);
const AFTER_A_BURNED_CARD: Duration = ms(550);

/// The flop from when its first card has left the deck: when the others follow, how long each takes to arrive, when
/// all three turn over and how long that takes, when they spread, and when they lie there.
const FLOP_APART: Duration = ms(50);
const FLOP_ARRIVES: Duration = ms(850);
const FLOP_TURNS: (Duration, Duration) = (ms(900), ms(420));
const FLOP_SPREADS: Duration = ms(1400);
const FLOP: Duration = ms(2100);

/// The turn and the river, from when each has left the deck. They wait a moment before they turn over.
const ONE_ARRIVES: Duration = ms(950);
const ONE_TURNS: Duration = ms(1050);
const TURN: Duration = ms(1600);
const RIVER: Duration = ms(1950);

/// The cards at a showdown turn over so long after one another, and each takes so long to do so and to grow.
const SHOWN_APART: Duration = ms(300);
const SHOWN: Duration = ms(950);
const SHOWN_TURNS: (Duration, Duration) = (ms(48), ms(760));

/// For the next hand the cards leave one so long after the other, and each is so long on its way. By then the deck
/// has come over too. A card turns over as it rises.
const GATHERED_APART: Duration = ms(100);
const GATHERED: Duration = ms(1000);
const GATHERED_TURNS: (Duration, Duration) = (ms(0), ms(500));

/// The first deck of an evening takes as long to come as the first pot.
const FIRST_DECK: Duration = Duration::from_millis((1000.0 * COMES) as u64);

/// So long after one another gold edges come, and so long each takes.
const EDGES_APART: Duration = ms(90);
const EDGE: Duration = ms(750);

/// The two cards of whoever has folded. They are the last two that have come under the deck.
fn folded(view: &View, seat: Seat) -> Vec<Way> {
    let lay = deck::under_the_deck(view).count() - 2;
    let cards = table::held_by(seat).into_iter().enumerate();
    let ways = cards.map(|(index, from)| Way {
        card: Is::UnderTheDeck(lay + index),
        from,
        path: Path::Folded,
        leaves: FOLDED_APART * index as u32,
        takes: FOLDED,
        turns: None,
    });
    ways.collect()
}

/// Two cards for everybody, one at a time clockwise from the button.
fn dealt(view: &View) -> Vec<Way> {
    let holds = |seat: &&Seat| view.members[*seat].holds_concealed_cards;
    let seats = view.members.keys().filter(holds);
    let (up_to_the_button, after): (Vec<Seat>, _) = seats.partition(|it| **it <= view.button);
    let round = [after, up_to_the_button].concat();
    let both = [0, 1].into_iter();
    let both = both.flat_map(|index| round.iter().map(move |seat| (*seat, index)));
    let ways = both.enumerate().map(|(count, (seat, index))| {
        let takes = if seat == YOU { DEALT_TO_YOU } else { DEALT };
        Way {
            card: Is::held_by(seat, index),
            from: deck::top(view.button),
            path: Path::Dealt {
                arrives: takes,
                // Each one a little differently.
                spins: 70.0 + 7.0 * (count % 4) as f32,
                spreads: None,
            },
            leaves: DEALT_APART * count as u32,
            takes,
            turns: (seat == YOU).then_some(YOURS_TURN),
        }
    });
    ways.collect()
}

/// A burned card, and so many new ones for the board.
fn to_the_board(view: &View, new: usize) -> Vec<Way> {
    let from = deck::top(view.button);
    let burned = Way {
        card: Is::UnderTheDeck(deck::under_the_deck(view).count() - 1),
        from,
        path: Path::Burned {
            beside: deck::beside(view.button),
        },
        leaves: Duration::ZERO,
        takes: BURNED,
        turns: None,
    };
    let lie = view.board.len();
    let of_the_flop = |index: usize| {
        // The first lies on top. Those below it show a little.
        let below = index as f32;
        let place = table::on_the_board(0);
        let off = Vec2::new(5.0 - 5.0 * below, 4.0 * below - 8.0);
        let together = Pose {
            middle: place.middle + off,
            ..place
        };
        let later = FLOP_APART * (new - 1 - index) as u32;
        let (turns, for_so_long) = FLOP_TURNS;
        Way {
            card: Is::Board(index),
            from,
            path: Path::Dealt {
                arrives: FLOP_ARRIVES,
                spins: 55.0,
                spreads: Some((together, FLOP_SPREADS - later)),
            },
            leaves: AFTER_A_BURNED_CARD + later,
            takes: FLOP - later,
            turns: Some((turns - later, for_so_long)),
        }
    };
    let alone = |takes: Duration| Way {
        card: Is::Board(lie - 1),
        from,
        path: Path::Dealt {
            arrives: ONE_ARRIVES,
            spins: 70.0,
            spreads: None,
        },
        leaves: AFTER_A_BURNED_CARD,
        takes,
        turns: Some((ONE_TURNS, takes - ONE_TURNS)),
    };
    let mut ways = vec![burned];
    match lie {
        3 => ways.extend((0..new).rev().map(of_the_flop)),
        4 => ways.push(alone(TURN)),
        _ => ways.push(alone(RIVER)),
    }
    ways
}

/// The cards that the rivals show, one after the other.
fn shown<'a>(seats: impl Iterator<Item = &'a Seat>) -> Vec<Way> {
    let cards = seats.filter(|seat| **seat != YOU).flat_map(|seat| {
        let lay = table::held_by(*seat).into_iter().enumerate();
        lay.map(|(index, from)| (Is::Rivals(*seat, index), from))
    });
    let ways = cards.enumerate().map(|(count, (card, from))| Way {
        card,
        from,
        path: Path::Shown,
        leaves: SHOWN_APART * count as u32,
        takes: SHOWN,
        turns: Some(SHOWN_TURNS),
    });
    ways.collect()
}

/// What lay on the table as the last hand ended, and its way to the deck of whoever deals this one. Of those under
/// the last deck the uppermost leaves first.
fn gathered(was: &View, view: &View) -> (Vec<Looks>, Vec<Way>) {
    let gold = Gold::on_the_table(was, &Help::of(was));
    let cards = table::cards_at_the_end(was, &gold);
    let others = cards.len() - deck::under_the_deck(was).count();
    let ways = cards.iter().enumerate().map(|(index, looks)| {
        let leaves = match index.checked_sub(others) {
            Some(under_the_deck) => cards.len() - 1 - under_the_deck,
            None => index,
        };
        Way {
            card: Is::Gathered(index),
            from: looks.pose().expect("a card"),
            path: Path::Gathered {
                to: deck::top(view.button),
            },
            leaves: GATHERED_APART * leaves as u32,
            takes: GATHERED,
            turns: matches!(looks, Looks::Card { .. }).then_some(GATHERED_TURNS),
        }
    });
    let ways = ways.collect();
    (cards, ways)
}

impl Movement {
    /// What moves once the live moment has come on show, after what was there before, and its chips. Nothing
    /// does for an event that changes nothing on the table.
    fn to(
        table: &Table,
        seen: Box<View>,
        (now, begins): (Duration, Duration),
        tossing: Option<Arc<Tossing>>,
    ) -> Option<Movement> {
        let view = table.live_view();
        let last = view.history.last();
        // A slow picture can have missed an event.
        let position = view.moment.position.checked_sub(1);
        let then = position.and_then(|position| {
            table.view_then(Moment {
                position,
                ..view.moment
            })
        });
        let was = then.map_or(seen, Box::new);
        let (mut cards, mut deck) = (Vec::new(), None);
        let ways = match last {
            None if was.settlement.is_some() => {
                let (lay, ways) = gathered(&was, view);
                let comes_from = deck::top(was.button).middle - deck::top(view.button).middle;
                (cards, deck) = (lay, Some(DeckComes::Over(comes_from)));
                ways
            }
            None => Vec::new(),
            Some(event) => Self::ways(event, view),
        };
        if table::nothing_is_dealt(&was) && last.is_some() {
            deck = Some(DeckComes::Softly);
        }
        let changes_the_cards = matches!(
            last,
            Some(
                Event::BlindPosted {
                    blind: Blind::Big,
                    ..
                } | Event::BoardDealt { .. }
                    | Event::Showdown { .. }
                    | Event::PotAwarded(_)
            )
        );
        let before = changes_the_cards.then(|| Before::of(&was));
        let gold = Gold::on_the_table(view, table.help());
        let edges = before.iter().flat_map(|it| gold.new_since(&it.gold));
        let is_awarded = matches!(last, Some(Event::PotAwarded(_)));
        let mut movement = Movement {
            came: now,
            began: begins,
            time: Duration::ZERO,
            is_known: tossing.is_none(),
            tossing,
            ways,
            edges: edges.collect(),
            before: before.map(Box::new),
            pot_goes: is_awarded || (view.settlement.is_some() && was.settlement.is_none()),
            told: Duration::ZERO,
            soft: Comes::with(&was, view),
            was,
            gathered: cards,
            deck,
        };
        if movement.is_known {
            movement.follow_the_chips();
        }
        let moves = !movement.is_known || movement.takes() > Duration::ZERO;
        moves.then_some(movement)
    }

    /// The ways of the cards that this event moves, which is the last one.
    fn ways(event: &Event, view: &View) -> Vec<Way> {
        match event {
            Event::Acted {
                seat,
                action: Action::Fold,
                ..
            } => folded(view, *seat),
            Event::BlindPosted {
                blind: Blind::Big, ..
            } => dealt(view),
            Event::BoardDealt { cards, .. } => to_the_board(view, cards.len()),
            Event::Showdown { private_cards } => shown(private_cards.keys()),
            _ => Vec::new(),
        }
    }

    /// Has what waits for the chips follow them, once it is known how long they take.
    fn follow_the_chips(&mut self) {
        let chips_take = self.chips_take();
        let waits = |way: &&mut Way| !matches!(way.path, Path::Gathered { .. });
        let ways = self.ways.iter_mut().filter(waits);
        ways.for_each(|it| it.leaves += chips_take);
        let goes = self.tossing.as_ref().filter(|_| self.pot_goes);
        self.told = match goes {
            Some(tossing) => tossing
                .has_gone()
                .map_or(chips_take, Duration::from_secs_f32),
            None => self.cards_take(),
        };
        for comes in &mut self.soft {
            comes.wait(self.told, self.tossing.as_deref());
        }
    }

    /// Goes on to now, or stays at its beginning while it isn't known how the chips fall, and until the table has come
    /// near. Says whether it has just become known.
    fn go_on(&mut self, now: Duration, begins: Duration) -> bool {
        let chips_take = self.tossing.as_ref().and_then(|it| it.takes());
        let is_news = !self.is_known && chips_take.is_some();
        if is_news {
            self.is_known = true;
            self.follow_the_chips();
        }
        if is_news || !self.is_known {
            self.began = begins;
        }
        self.time = now.saturating_sub(self.began);
        is_news
    }

    /// How long the next event waits for it, from when its own came on show.
    fn is_waited_for(&self) -> Duration {
        match self.is_known {
            true => self.began - self.came + self.takes() + AT_REST,
            false => UNTIL_KNOWN,
        }
    }

    /// How long the chips are on their way, once that is known.
    pub fn chips_take(&self) -> Duration {
        let takes = self.tossing.as_ref().and_then(|it| it.takes());
        Duration::from_secs_f32(takes.unwrap_or_default())
    }

    /// The chips on their way, until they lie still.
    pub fn tossing(&self) -> Option<&Arc<Tossing>> {
        let lie = self.is_known && self.time >= self.chips_take();
        self.tossing.as_ref().filter(|_| !lie)
    }

    /// How long it takes until every card lies where it belongs.
    fn cards_take(&self) -> Duration {
        let ends = self.ways.iter().map(|it| it.leaves + it.takes);
        ends.max().unwrap_or_default()
    }

    fn takes(&self) -> Duration {
        let last = self.edges.len().checked_sub(1);
        let edges = last.map(|it| self.told + EDGES_APART * it as u32 + EDGE);
        let soft = self.soft.iter().map(Comes::ends).max();
        let deck = self.deck.as_ref().map(DeckComes::takes);
        let all = [edges, soft, deck, Some(self.chips_take())];
        all.into_iter()
            .flatten()
            .fold(self.cards_take(), Duration::max)
    }

    fn is_over(&self) -> bool {
        self.is_known && self.time >= self.takes()
    }

    /// How often something has still to be drawn that was not there before, or no longer.
    fn to_draw(&self) -> usize {
        let changes = self.ways.iter().flat_map(Way::changes);
        let cards = changes.filter(|it| *it > self.time).count();
        // The pots are drawn in another way once their chips lie still, and what was known before goes.
        cards + usize::from(self.tossing().is_some()) + usize::from(self.before().is_some())
    }

    pub fn was(&self) -> &View {
        &self.was
    }

    /// The cards of the last hand, as they lay there.
    pub fn gathered(&self) -> &[Looks] {
        &self.gathered
    }

    /// How something is seen by now that comes or goes softly.
    pub fn softly(&self, what: Soft) -> Softly {
        Comes::seen(&self.soft, what, self.time)
    }

    /// How far from its place the deck is, and how much can be seen of it.
    fn deck(&self) -> (Vec2, f32) {
        match &self.deck {
            None => (Vec2::ZERO, 1.0),
            Some(it) => {
                let far = in_and_out(part(self.time, it.takes()));
                match it {
                    DeckComes::Over(from) => (*from * (1.0 - far), 1.0),
                    DeckComes::Softly => (Vec2::ZERO, far),
                }
            }
        }
    }

    fn way(&self, card: Is) -> Option<&Way> {
        self.ways.iter().find(|it| it.card == card)
    }

    pub fn seen(&self, card: Is) -> Seen {
        self.way(card).map_or(Seen::Lies, |it| it.seen(self.time))
    }

    /// How far in front of everything else in the window this is now, from 0 up, or `None` where it lies as it does
    /// at rest. Whatever is in the air is in front. So is the deck while folded cards go under it, in front of them,
    /// and while it comes over to whoever deals next. The cards of the last hand go on top of it then.
    pub fn in_front(&self, thing: Is) -> Option<usize> {
        let is_in_the_air = |way: &Way| match way.path {
            Path::Folded => self.time < way.leaves + way.takes,
            _ => matches!(way.seen(self.time), Seen::Back | Seen::Face),
        };
        let folds = |way: &Way| matches!(way.path, Path::Folded) && is_in_the_air(way);
        if thing == Is::Deck && self.ways.iter().any(folds) {
            return Some(self.ways.len() + 1);
        }
        // A pot that comes back passes below the cards.
        let pots = if self.gathered.is_empty() {
            0
        } else {
            MOST_POTS
        };
        if thing == Is::Deck && matches!(self.deck, Some(DeckComes::Over(_))) {
            return Some(pots);
        }
        let is_it = |way: &Way| way.card == thing && is_in_the_air(way);
        self.ways.iter().position(is_it).map(|it| pots + 1 + it)
    }

    /// What was known before, for as long as a card or a pot is on its way that changes it.
    pub fn before(&self) -> Option<&Before> {
        let comes = !self.is_known || self.time < self.told;
        self.before.as_deref().filter(|_| comes)
    }

    /// How far the edge of this card has come. While something is on its way that changes it, it is as it was.
    fn gilding(&self, card: Is) -> Gilding {
        let index = self.edges.iter().position(|it| it.0 == card);
        let passed = self.time.checked_sub(self.told);
        let (Some(index), Some(passed)) = (index, passed) else {
            return Gilding::DONE;
        };
        let part = part(passed.saturating_sub(EDGES_APART * index as u32), EDGE);
        Gilding {
            from: self.edges[index].1,
            far: 1.0 - (1.0 - part).powi(4),
            light: arc(part),
        }
    }
}

impl DeckComes {
    fn takes(&self) -> Duration {
        match self {
            // The first card arrives then.
            DeckComes::Over(_) => GATHERED,
            DeckComes::Softly => FIRST_DECK,
        }
    }
}

impl Before {
    fn of(was: &View) -> Self {
        let help = Help::of(was);
        let gold = Gold::on_the_table(was, &help);
        Before { help, gold }
    }
}

/// So many pots stand on the table at most: the main one and two side pots.
const MOST_POTS: usize = 3;

/// How far a card rises on its way, in pixels of the still, and how many degrees whichever goes under the deck or
/// on it turns back meanwhile.
const RISES: f32 = 38.0;
const TURNS_BACK: f32 = 26.0;

/// How far something has come after this part of its time, if it starts and stops gently.
pub fn in_and_out(part: f32) -> f32 {
    part * part * (3.0 - 2.0 * part)
}

/// The same for a card that arrives, with a soft start and a long landing.
fn settles(part: f32) -> f32 {
    (1.0 - (1.0 - part).powi(4)) * in_and_out((part / 0.24).min(1.0))
}

/// Up and down again.
fn arc(part: f32) -> f32 {
    (PI * part).sin()
}

/// Which part of this time has passed.
pub fn part(passed: Duration, takes: Duration) -> f32 {
    passed.div_duration_f32(takes).min(1.0)
}

impl Pose {
    /// So far on the way to another.
    fn towards(&self, to: &Pose, far: f32) -> Pose {
        Pose {
            middle: self.middle.lerp(to.middle, far),
            width: self.width.lerp(to.width, far),
            turned: self.turned.lerp(to.turned, far),
        }
    }

    /// As high in the air as this, from 0 to 1.
    fn raised(self, lifted: f32) -> Pose {
        let middle = self.middle - Vec2::new(0.0, RISES * lifted);
        Pose { middle, ..self }
    }

    fn turned_on(self, by: f32) -> Pose {
        let turned = self.turned + by;
        Pose { turned, ..self }
    }
}

impl Way {
    /// From when on the card is seen how, counted from when it leaves. At each of these times it is drawn anew.
    fn stages(&self) -> Vec<(Duration, Seen)> {
        let leaves = Duration::ZERO;
        match self.path {
            // It lies among the others there all the while, and passes in front until it has arrived.
            Path::Folded => vec![(leaves, Seen::Lies), (self.takes, Seen::Lies)],
            Path::Burned { .. } => vec![(leaves, Seen::Back), (self.takes / 2, Seen::Lies)],
            Path::Gathered { .. } => {
                let turned = self.turns.map(|(begins, takes)| begins + takes / 2);
                let mut stages = vec![(leaves, turned.map_or(Seen::Back, |_| Seen::Face))];
                stages.extend(turned.map(|it| (it, Seen::Back)));
                stages.push((self.takes, Seen::Nothing));
                stages
            }
            Path::Shown | Path::Dealt { .. } => {
                // Halfway through its turn it is seen from its edge.
                let turned = self.turns.map(|(begins, takes)| begins + takes / 2);
                let mut stages = vec![(leaves, Seen::Back)];
                stages.extend(turned.map(|it| (it, Seen::Face)));
                stages.push((self.takes, Seen::Lies));
                stages
            }
        }
    }

    /// What of the card is seen so long after the movement has begun.
    fn seen(&self, time: Duration) -> Seen {
        let Some(passed) = time.checked_sub(self.leaves) else {
            return match self.path {
                Path::Folded | Path::Gathered { .. } => Seen::Lies,
                Path::Shown => Seen::Back,
                Path::Burned { .. } | Path::Dealt { .. } => Seen::Nothing,
            };
        };
        let so_far = self.stages().into_iter().take_while(|it| it.0 <= passed);
        so_far.last().expect("it has left").1
    }

    /// When it has to be drawn in another way than before, counted from the beginning of the movement.
    fn changes(&self) -> impl Iterator<Item = Duration> + use<> {
        let leaves = self.leaves;
        self.stages().into_iter().map(move |it| leaves + it.0)
    }

    /// How the card is seen so long after the movement has begun, on its way to where it lies at rest.
    fn at(&self, time: Duration, rest: &Pose) -> Stance {
        let passed = time.saturating_sub(self.leaves);
        if passed >= self.takes {
            return Stance::at_rest(*rest);
        }
        let on_its_way = part(passed, self.takes);
        let turning = self.turns.map_or(0.0, |(begins, takes)| {
            part(passed.saturating_sub(begins), takes)
        });
        let (pose, lifted) = match &self.path {
            Path::Folded | Path::Gathered { .. } => {
                let to = match &self.path {
                    Path::Gathered { to } => to,
                    _ => rest,
                };
                let pose = self.from.towards(to, in_and_out(on_its_way));
                let lifted = arc(on_its_way);
                (pose.turned_on(-TURNS_BACK * lifted).raised(lifted), lifted)
            }
            Path::Burned { beside } => {
                let pose = match on_its_way {
                    it if it < 0.5 => self.from.towards(beside, in_and_out(2.0 * it)),
                    it => beside.towards(rest, in_and_out(2.0 * it - 1.0)),
                };
                // It comes down again beside the deck.
                (pose, arc(2.0 * on_its_way).max(0.0))
            }
            Path::Shown => {
                let lifted = arc(on_its_way);
                let pose = self.from.towards(rest, settles(on_its_way));
                (pose.raised(lifted), lifted)
            }
            Path::Dealt {
                arrives,
                spins,
                spreads,
            } => {
                let arriving = part(passed, *arrives);
                let far = settles(arriving);
                let (first, own) = match spreads {
                    Some((first, begins)) => {
                        let spreading = passed.saturating_sub(*begins);
                        (first, part(spreading, self.takes - *begins))
                    }
                    None => (rest, 0.0),
                };
                let pose = self
                    .from
                    .towards(first, far)
                    .turned_on(-spins * (1.0 - far));
                let lifted = arc(arriving);
                let pose = pose.towards(rest, in_and_out(own)).raised(lifted);
                // It is lifted once more to be turned over.
                (pose, lifted.max(0.7 * arc(turning)))
            }
        };
        Stance {
            pose,
            lifted,
            over: in_and_out(turning),
        }
    }
}

impl Moving {
    /// How long what moves has been moving by now.
    #[cfg(any(test, feature = "undrawn"))]
    pub fn moved_for(&self) -> Option<Duration> {
        self.movement.as_ref().map(|it| it.time)
    }

    /// How long it still moves.
    #[cfg(any(test, feature = "undrawn"))]
    pub fn still_moves_for(&self) -> Option<Duration> {
        let movement = self.movement.as_ref()?;
        Some(movement.takes().saturating_sub(movement.time))
    }

    pub fn movement(&self) -> Option<&Movement> {
        self.movement.as_ref()
    }

    /// The chips on their way, and for how many seconds they have been.
    pub fn tossing(&self) -> Option<(&Tossing, f32)> {
        let movement = self.movement.as_ref()?;
        let tossing = movement.tossing()?;
        Some((tossing, movement.time.as_secs_f32()))
    }

    /// Waits until it is known how the chips fall, if it isn't. Says whether it had to.
    #[cfg(any(test, feature = "undrawn"))]
    pub fn waits_for_the_fall(&self) -> bool {
        let movement = self.movement.as_ref().filter(|it| !it.is_known);
        let tossing = movement.and_then(|it| it.tossing.as_ref());
        tossing.map(|it| it.wait()).is_some()
    }

    fn finish(&mut self, table: &mut ResMut<Table>) {
        if self.movement.take().is_some() {
            table.bypass_change_detection().moves_for(Duration::ZERO);
        }
    }
}

/// How long something has moved by now that set out then and takes so long, and how long it still does, if it does.
pub fn still_moves(
    since: Duration,
    takes: Duration,
    now: Duration,
) -> Option<(Duration, Duration)> {
    let moved = now.saturating_sub(since);
    (moved < takes).then(|| (moved, takes - moved))
}

/// Finishes what moves at the press of any button or key. A key that is held down is pressed only once. What keys
/// bring about themselves, as they fill the field and scroll, goes on until a click. So does the light around whoever
/// arrives in the hall while the owner writes there.
pub fn finish_at_a_press(
    (mut buttons, mut touches): (MessageReader<MouseButtonInput>, MessageReader<TouchInput>),
    (mut keys, mut composed): (MessageReader<Keyed>, MessageReader<Ime>),
    (mut moving, mut roll): (ResMut<Moving>, ResMut<Roll>),
    (mut arriving, mut reacting, mut deciding): (
        ResMut<Arriving>,
        ResMut<Reacting>,
        ResMut<Deciding>,
    ),
    (mut sheets, mut warnings): (ResMut<Sheets>, ResMut<Warnings>),
    (mut growing, mut gliding, mut read): (ResMut<Growing>, ResMut<Gliding>, ResMut<Read>),
    (mut going, mut table): (ResMut<Going>, ResMut<Table>),
) {
    let buttons = buttons.read().filter(|it| it.state.is_pressed());
    let touches = touches.read();
    let touches = touches.filter(|it| it.phase == TouchPhase::Started);
    let keys = keys.read().filter(|key| {
        let Keyed { input, made_up, .. } = key;
        !made_up && !input.repeat && input.state.is_pressed()
    });
    // An input method can keep the keys to itself, and tells only what it makes of them.
    let composed = composed.read().filter(|it| match it {
        Ime::Preedit { value, .. } | Ime::Commit { value, .. } => !value.is_empty(),
        _ => false,
    });
    let clicks = buttons.count() + touches.count();
    if clicks > 0 {
        growing.finish();
        gliding.finish();
        read.finish();
        arriving.finish();
    }
    if clicks + keys.count() + composed.count() > 0 {
        moving.bypass_change_detection().finish(&mut table);
        going.finish(&mut table);
        roll.finish();
        reacting.finish();
        sheets.finish();
        deciding.finish();
        warnings.finish();
    }
}

/// Begins what moves for an event that has just come on show, in place of what still did, and lets the time go
/// on for it.
pub fn go_on(
    mut table: ResMut<Table>,
    (clock, going): (Res<Clock>, Res<Going>),
    mut moving: ResMut<Moving>,
    mut art: ResMut<Art>,
) {
    if table.hall().is_some() {
        return;
    }
    let now = clock.now();
    let begins = going.arrives().map_or(now, |it| it.max(now));
    let it = moving.bypass_change_detection();
    let view = table.live_view();
    let is_seen = it.seen.as_ref().map(|it| it.moment) == Some(view.moment);
    let seen = match is_seen {
        true => None,
        false => it.seen.replace(Box::new(view.clone())),
    };
    if table.frozen() || table.at_the_sheet() {
        it.finish(&mut table);
    } else if let Some(seen) = seen {
        it.finish(&mut table);
        let tossing = art.pots.tossing(&table, &seen);
        it.movement = Movement::to(&table, seen, (now, begins), tossing);
        if let Some(movement) = &it.movement {
            let waits = movement.is_waited_for();
            table.bypass_change_detection().moves_for(waits);
        }
    } else if let Some(movement) = &mut it.movement
        && movement.go_on(now, begins)
    {
        let waits = movement.is_waited_for();
        table.bypass_change_detection().moves_for(waits);
    }
    it.movement.take_if(|it| it.is_over());
    let to_draw = it.movement.as_ref().map_or(0, Movement::to_draw);
    if it.to_draw != to_draw {
        moving.to_draw = to_draw;
    }
}

type Lying<'a> = (
    &'a Lies,
    &'a mut Node,
    &'a mut UiTransform,
    &'a mut BoxShadow,
    &'a mut Slant,
    Option<(&'a mut Outline, &'a mut BorderColor)>,
);

/// Puts what moves where it is by now, and everything else where it lies. Asks for the next picture until all
/// has come to rest.
pub fn put(
    moving: Res<Moving>,
    mut lying: Query<Lying>,
    mut decks: Query<(&Lies, &mut UiTransform, &mut There), Without<Slant>>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let movement = moving.movement();
    for (_, mut at, mut there) in decks.iter_mut().filter(|it| it.0.is == Is::Deck) {
        let (off, seen) = movement.map_or((Vec2::ZERO, 1.0), Movement::deck);
        at.set_if_neq(UiTransform::from_translation(Val2::px(off.x, off.y)));
        there.set_if_neq(There(seen));
    }
    for (lies, mut node, mut turn, mut shadow, mut slant, line) in &mut lying {
        let Some(rest) = lies.looks.pose() else {
            continue;
        };
        let way = movement.and_then(|it| Some(it.way(lies.is)?.at(it.time, &rest)));
        let stance = way.unwrap_or(Stance::at_rest(rest));
        let around = match &lies.looks {
            Looks::Card { face, edge, .. } => {
                let gilding = movement.map_or(Gilding::DONE, |it| it.gilding(lies.is));
                if let Some((mut outline, mut border)) = line {
                    let (its_outline, its_border) = cards::line(face, *edge, gilding);
                    outline.set_if_neq(its_outline);
                    border.set_if_neq(its_border);
                }
                stance.face(&rest, face, *edge, gilding)
            }
            _ => {
                node.set_if_neq(stance.node_of_a_back());
                stance.back()
            }
        };
        turn.set_if_neq(around.0);
        shadow.set_if_neq(around.1);
        slant.set_if_neq(stance.slant());
    }
    if movement.is_some() {
        redraw.write(RequestRedraw);
    }
}
