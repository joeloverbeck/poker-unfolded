//! What moves on the table, as `art/rounds/08-pot-and-movement` has it. The picture at rest is always complete,
//! and a movement leads to it from the picture before: until then some of what lies there is seen on its way,
//! and what tells of a card waits for that card. It is worked out from what has come on show and from the time
//! since then, so a slow picture skips ahead. The game knows nothing of it.
//!
//! [`tossing`](crate::tossing) has the chips of an event. How they fall takes some pictures to work out, and until
//! that is done the movement stands at its beginning. [`softly`](crate::softly) has the labels, the numbers under
//! the names and the headline.
//!
//! For the cards that go under it the dealer's deck rises, and comes down on them, as `art/rounds/09-under-the-deck`
//! has it.
//!
//! When the next hand begins, all cards that lay on the table go to the deck of whoever deals it, and that deck
//! is carried over from where it was. None of them leaves while that deck is over it. Before the first hand there
//! was none, so it comes softly with the first blind.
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
    /// Keep a fall through the picture in which it settles. A press that
    /// finishes a movement early never brings its remaining chips down.
    landed: Option<Arc<Tossing>>,
    /// Card movements starting in this picture, in order even on a slow frame.
    pub card_moves: Vec<(Duration, CardMove)>,
    pub cards_cut_short: bool,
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
    cards_through: Option<Duration>,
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
    deck: Option<DeckMoves>,
}

/// What just moved and where, without the faces of the cards.
#[derive(Clone, Copy)]
pub enum CardMove {
    Deal(f32),
    Under(f32),
    Settle(f32),
    Turn(f32),
    Spread,
    Gather(f32),
}

/// What the deck does meanwhile.
enum DeckMoves {
    /// It rises, and comes down on what has gone under it.
    Lifts(Lift),
    /// It is carried over from so far away, where it lay in the last hand.
    Over(Vec2),
    /// Out of nothing. No hand has been played yet.
    Softly,
}

/// When the deck begins to rise and how long that takes, and the same for when it comes down again.
struct Lift {
    rises: (Duration, Duration),
    sinks: (Duration, Duration),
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
    /// Under the deck, from whoever held it. It is seen among the cards there from the first moment. After so long
    /// it lies on the table, and slides the rest of the way.
    Folded { lands: Duration },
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

/// A folded card lies on the table so long before it gets to the deck, but is in the air for at least so long.
const LANDS_BEFORE: Duration = ms(24);
const IN_THE_AIR: Duration = ms(240);

/// A card gets to the deck once its middle is so near, as a part of its width. Its edge is there then.
const AT_THE_DECK: f32 = 0.56;

/// The deck begins to rise so long before the first of them gets there, and that takes so long. It begins to come down
/// so long after the second has got there, but not before so much time has passed, and that takes so long.
const RISES_BEFORE: Duration = ms(360);
const RISES_FOR: Duration = ms(330);
const SINKS_AFTER: Duration = ms(90);
const SINKS_FROM: Duration = ms(800);
const SINKS: Duration = ms(300);

/// Cards that are dealt leave one so long after the other, and each is so long on its way. The owner's take longer and
/// turn over meanwhile.
const DEALT_APART: Duration = ms(340);
const DEALT: Duration = ms(920);
const DEALT_TO_YOU: Duration = ms(1100);
const YOURS_TURN: (Duration, Duration) = (ms(462), ms(550));

/// How long a burned card is on its way, how the deck rises for it, and how long after it has left the first card for
/// the board does so.
const BURNED: Duration = ms(660);
const FOR_A_BURNED_CARD: Lift = Lift {
    rises: (ms(60), ms(270)),
    sinks: (ms(540), ms(260)),
};
const AFTER_A_BURNED_CARD: Duration = ms(740);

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

/// For the next hand the deck rises, sets out so long after it has begun to, is on its way for so long, and comes down
/// meanwhile.
const CARRIED_OVER: Lift = Lift {
    rises: (ms(0), ms(260)),
    sinks: (ms(940), ms(260)),
};
const CROSSES: (Duration, Duration) = (ms(120), ms(1000));

/// The first card leaves after so long, and arrives as the deck comes down there. The others leave one so long after
/// the other, and each is so long on its way. It turns over as it rises. None leaves before the deck has been gone from
/// over it for so long, which is longer than a picture.
const GATHERED_FROM: Duration = ms(200);
const GATHERED_APART: Duration = ms(100);
const GATHERED: Duration = ms(1000);
const GATHERED_TURNS: (Duration, Duration) = (ms(0), ms(500));
const UNCOVERED_FOR: Duration = ms(20);

/// The first deck of an evening takes as long to come as the first pot.
const FIRST_DECK: Duration = Duration::from_millis((1000.0 * COMES) as u64);

/// So long after one another gold edges come, and so long each takes.
const EDGES_APART: Duration = ms(90);
const EDGE: Duration = ms(750);

/// The two cards of whoever has folded, for which the deck rises. They are the last two that have come under it.
fn folded(view: &View, seat: Seat) -> (Vec<Way>, Lift) {
    let lay = deck::under_the_deck(view).count() - 2;
    let rest = deck::under_the_deck(view).skip(lay);
    let deck = deck::area(view.button);
    let cards = table::held_by(seat).into_iter().zip(rest).enumerate();
    let cards = cards.map(|(index, (from, rest))| {
        let way_that_lands = |lands| Way {
            card: Is::UnderTheDeck(lay + index),
            from,
            path: Path::Folded { lands },
            leaves: FOLDED_APART * index as u32,
            takes: FOLDED,
            turns: None,
        };
        let in_the_air = way_that_lands(FOLDED);
        let before = in_the_air.gets_to(deck, &rest) - in_the_air.leaves;
        let way = way_that_lands(before.saturating_sub(LANDS_BEFORE).max(IN_THE_AIR));
        let gets_there = way.gets_to(deck, &rest);
        (way, gets_there)
    });
    let (ways, get_there): (Vec<Way>, Vec<Duration>) = cards.unzip();
    let sinks = (get_there[1] + SINKS_AFTER).max(SINKS_FROM);
    let lift = Lift {
        rises: (get_there[0] - RISES_BEFORE, RISES_FOR),
        sinks: (sinks, SINKS),
    };
    (ways, lift)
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

/// A burned card, for which the deck rises, and so many new ones for the board.
fn to_the_board(view: &View, new: usize) -> (Vec<Way>, Lift) {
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
    (ways, FOR_A_BURNED_CARD)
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

/// What lay on the table as the last hand ended, and its way to the deck of whoever deals this one, which is carried
/// over from there. Those under the last deck leave after all others, the uppermost first. One that the deck is over
/// lets the next one go before it.
fn gathered(was: &View, view: &View) -> (Vec<Looks>, Vec<Way>, DeckMoves) {
    let gold = Gold::on_the_table(was, &Help::of(was));
    let cards = table::cards_at_the_end(was, &gold);
    let others = cards.len() - deck::under_the_deck(was).count();
    let to = deck::top(view.button);
    let deck = DeckMoves::Over(deck::top(was.button).middle - to.middle);
    let lies = |index: usize| cards[index].pose().expect("a card");
    let covers = |time: Duration, index: usize| {
        let over = deck.at(time).area(deck::area(view.button));
        !over.intersect(lies(index).room()).is_empty()
    };
    let mut left: Vec<usize> = (0..others).chain((others..cards.len()).rev()).collect();
    let mut leaves = GATHERED_FROM;
    let mut ways = Vec::new();
    while !left.is_empty() {
        // Of those under the deck only the uppermost can leave.
        let under_the_deck = left.iter().filter(|it| **it >= others).count();
        let can_leave = left.len() - under_the_deck.saturating_sub(1);
        let whose_turn = |time: Duration| {
            let just_before = time.saturating_sub(UNCOVERED_FOR);
            let mut those = left[..can_leave].iter();
            those.position(|it| !covers(just_before, *it) && !covers(time, *it))
        };
        leaves = first_time(leaves, deck.takes(), |it| whose_turn(it).is_some());
        let index = left.remove(whose_turn(leaves).unwrap_or(0));
        ways.push(Way {
            card: Is::Gathered(index),
            from: lies(index),
            path: Path::Gathered { to },
            leaves,
            takes: GATHERED,
            turns: matches!(cards[index], Looks::Card { .. }).then_some(GATHERED_TURNS),
        });
        leaves += GATHERED_APART;
    }
    (cards, ways, deck)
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
                let (lay, ways, moves) = gathered(&was, view);
                (cards, deck) = (lay, Some(moves));
                ways
            }
            None => Vec::new(),
            Some(event) => {
                let (ways, lift) = Self::ways(event, view);
                deck = lift.map(DeckMoves::Lifts);
                ways
            }
        };
        if table::nothing_is_dealt(&was) && last.is_some() {
            deck = Some(DeckMoves::Softly);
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
            cards_through: None,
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

    /// The ways of the cards that this event moves, which is the last one, and how the deck rises for them.
    fn ways(event: &Event, view: &View) -> (Vec<Way>, Option<Lift>) {
        let (ways, lift) = match event {
            Event::Acted {
                seat,
                action: Action::Fold,
                ..
            } => folded(view, *seat),
            Event::BoardDealt { cards, .. } => to_the_board(view, cards.len()),
            Event::BlindPosted {
                blind: Blind::Big, ..
            } => return (dealt(view), None),
            Event::Showdown { private_cards } => return (shown(private_cards.keys()), None),
            _ => return (Vec::new(), None),
        };
        (ways, Some(lift))
    }

    /// Has what waits for the chips follow them, once it is known how long they take.
    fn follow_the_chips(&mut self) {
        let chips_take = self.chips_take();
        let waits = |way: &&mut Way| !matches!(way.path, Path::Gathered { .. });
        let ways = self.ways.iter_mut().filter(waits);
        ways.for_each(|it| it.leaves += chips_take);
        if let Some(DeckMoves::Lifts(lift)) = &mut self.deck {
            lift.wait(chips_take);
        }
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

    fn note_cards(&mut self, button: Seat, moves: &mut Vec<(Duration, CardMove)>) {
        if self.ways.is_empty() {
            return;
        }
        let through = self.cards_through.replace(self.time);
        let mut start = |at, what| {
            if through.is_none_or(|last| last < at) && at <= self.time {
                moves.push((self.began + at, what));
            }
        };
        let dealer = deck::top(button).middle.x;
        match &self.deck {
            Some(DeckMoves::Lifts(lift)) => start(lift.ends(), CardMove::Settle(dealer)),
            Some(DeckMoves::Over(_)) => {
                if self.time < self.cards_take() {
                    start(self.ways[0].leaves, CardMove::Gather(dealer));
                }
                start(CARRIED_OVER.ends(), CardMove::Settle(dealer));
                return;
            }
            _ => {}
        }
        for way in &self.ways {
            // A slow frame can show two moving cards at once, or skip a
            // movement altogether. Only the former has two starts.
            if self.time >= way.leaves + way.takes {
                continue;
            }
            let x = match way.path {
                Path::Folded { .. } | Path::Burned { .. } => {
                    start(way.leaves, CardMove::Under(way.from.middle.x));
                    continue;
                }
                Path::Shown => way.from.middle.x,
                Path::Gathered { .. } => continue,
                Path::Dealt { spreads, .. } => match way.card {
                    Is::Board(index) => {
                        // The three turn together on the first place.
                        if let Some((_, begins)) = spreads {
                            if index != 0 {
                                continue;
                            }
                            start(way.leaves + begins, CardMove::Spread);
                        }
                        table::on_the_board(index).middle.x
                    }
                    Is::Rivals(seat, index) => {
                        start(
                            way.leaves,
                            CardMove::Deal(table::held_by(seat)[index].middle.x),
                        );
                        continue;
                    }
                    Is::Yours(index) => {
                        let x = table::held_by(YOU)[index].middle.x;
                        start(way.leaves, CardMove::Deal(x));
                        x
                    }
                    _ => continue,
                },
            };
            if let Some((begins, duration)) = way.turns
                && self.time < way.leaves + begins + duration
            {
                start(way.leaves + begins, CardMove::Turn(x));
            }
        }
        moves.sort_by_key(|&(at, _)| at);
    }

    /// Until when the next event waits for it.
    fn is_waited_for(&self) -> Duration {
        match self.is_known {
            true => self.began + self.takes() + AT_REST,
            false => self.came + UNTIL_KNOWN,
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
        let deck = self.deck.as_ref().map(DeckMoves::takes);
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
        let deck = self.deck.iter().flat_map(DeckMoves::changes);
        let changes = changes.chain(deck).filter(|it| *it > self.time).count();
        // The pots are drawn in another way once their chips lie still, and what was known before goes.
        changes + usize::from(self.tossing().is_some()) + usize::from(self.before().is_some())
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

    /// How the deck is seen by now.
    fn deck(&self) -> deck::Stance {
        let moves = self.deck.as_ref();
        moves.map_or(deck::Stance::AT_REST, |it| it.at(self.time))
    }

    fn way(&self, card: Is) -> Option<&Way> {
        self.ways.iter().find(|it| it.card == card)
    }

    pub fn seen(&self, card: Is) -> Seen {
        self.way(card).map_or(Seen::Lies, |it| it.seen(self.time))
    }

    /// How far in front of everything else in the window this is now, from 0 up, or `None` where it lies as it does
    /// at rest. Whatever is in the air is in front. So is the deck until it has come down on folded cards, in front of
    /// them. Cards that leave its top pass in front of it while it is up. It is in front too while it comes over to
    /// whoever deals next, and the cards of the last hand go on top of it then.
    pub fn in_front(&self, thing: Is) -> Option<usize> {
        let is_in_the_air = |way: &Way| match way.path {
            Path::Folded { .. } => self.time < way.leaves + way.takes,
            _ => matches!(way.seen(self.time), Seen::Back | Seen::Face),
        };
        // A pot that comes back passes below the cards.
        let pots = if self.gathered.is_empty() {
            0
        } else {
            MOST_POTS
        };
        if thing == Is::Deck {
            let folds = |way: &Way| matches!(way.path, Path::Folded { .. });
            return match self.deck.as_ref()? {
                DeckMoves::Lifts(lift) if self.ways.iter().any(folds) => {
                    (self.time < lift.ends()).then_some(self.ways.len() + 1)
                }
                DeckMoves::Lifts(lift) => lift.is_up(self.time).then_some(0),
                DeckMoves::Over(_) => Some(pots),
                DeckMoves::Softly => None,
            };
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

impl DeckMoves {
    fn takes(&self) -> Duration {
        match self {
            DeckMoves::Lifts(lift) => lift.ends(),
            DeckMoves::Over(_) => CARRIED_OVER.ends(),
            DeckMoves::Softly => FIRST_DECK,
        }
    }

    /// When it has to be drawn in another way than before.
    fn changes(&self) -> Vec<Duration> {
        match self {
            DeckMoves::Lifts(lift) => vec![lift.begins(), lift.ends()],
            _ => Vec::new(),
        }
    }

    /// How the deck is seen so long after the movement has begun.
    fn at(&self, time: Duration) -> deck::Stance {
        let rest = deck::Stance::AT_REST;
        let far = |begins, takes| in_and_out(part(time.saturating_sub(begins), takes));
        match self {
            DeckMoves::Lifts(lift) => deck::Stance {
                lifted: lift.height(time),
                ..rest
            },
            DeckMoves::Over(from) => deck::Stance {
                off: *from * (1.0 - far(CROSSES.0, CROSSES.1)),
                lifted: CARRIED_OVER.height(time),
                ..rest
            },
            DeckMoves::Softly => deck::Stance {
                there: far(Duration::ZERO, FIRST_DECK),
                ..rest
            },
        }
    }
}

impl Lift {
    /// How high the deck is after so long, from 0 to 1.
    fn height(&self, time: Duration) -> f32 {
        let [up, down] = [self.rises, self.sinks]
            .map(|(begins, takes)| in_and_out(part(time.saturating_sub(begins), takes)));
        up - down
    }

    fn begins(&self) -> Duration {
        self.rises.0
    }

    fn ends(&self) -> Duration {
        let (begins, takes) = self.sinks;
        begins + takes
    }

    fn is_up(&self, time: Duration) -> bool {
        (self.begins()..self.ends()).contains(&time)
    }

    /// Does all of it so much later.
    fn wait(&mut self, longer: Duration) {
        self.rises.0 += longer;
        self.sinks.0 += longer;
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

/// Up like that, and gently down onto the table in the second half.
fn up_and_onto_the_table(part: f32) -> f32 {
    match part {
        it if it < 0.5 => arc(it),
        it => 1.0 - in_and_out(2.0 * it - 1.0),
    }
}

/// The first time from the one on at which this is so, until the other at most.
fn first_time(from: Duration, until: Duration, is_so: impl Fn(Duration) -> bool) -> Duration {
    const STEP: Duration = ms(4);
    let mut time = from;
    while time < until && !is_so(time) {
        time += STEP;
    }
    time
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
            Path::Folded { .. } => vec![(leaves, Seen::Lies), (self.takes, Seen::Lies)],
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
                Path::Folded { .. } | Path::Gathered { .. } => Seen::Lies,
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

    /// How long after the movement has begun the card gets to the deck that lies here.
    fn gets_to(&self, deck: Rect, rest: &Pose) -> Duration {
        first_time(self.leaves, self.leaves + self.takes, |time| {
            let Pose { middle, width, .. } = self.at(time, rest).pose;
            middle.distance(middle.clamp(deck.min, deck.max)) < AT_THE_DECK * width
        })
    }

    /// So far on its way to the deck and so high in the air. It turns back a little meanwhile.
    fn to_the_deck(&self, to: &Pose, on_its_way: f32, lifted: f32) -> (Pose, f32) {
        let pose = self.from.towards(to, in_and_out(on_its_way));
        let pose = pose.turned_on(-TURNS_BACK * arc(on_its_way));
        (pose.raised(lifted), lifted)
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
            Path::Folded { lands } => {
                let lifted = up_and_onto_the_table(part(passed, *lands));
                self.to_the_deck(rest, on_its_way, lifted)
            }
            Path::Gathered { to } => self.to_the_deck(to, on_its_way, arc(on_its_way)),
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

    /// The table can already be laid out while it is still coming near or
    /// the falls are being worked out. The first sound waits for the motion.
    pub fn underway(&self, now: Duration) -> Option<(&Tossing, f32)> {
        let movement = self.movement()?;
        if !movement.is_known || now < movement.began {
            return None;
        }
        self.tossing()
    }

    pub fn just_landed(&self) -> Option<&Tossing> {
        self.landed.as_deref()
    }

    /// Waits until it is known how the chips fall, if it isn't. Says whether it had to.
    #[cfg(any(test, feature = "undrawn"))]
    pub fn waits_for_the_fall(&self) -> bool {
        let movement = self.movement.as_ref().filter(|it| !it.is_known);
        let tossing = movement.and_then(|it| it.tossing.as_ref());
        tossing.map(|it| it.wait()).is_some()
    }

    fn finish(&mut self, table: &mut ResMut<Table>) {
        if let Some(movement) = self.movement.take() {
            self.cards_cut_short |= !movement.ways.is_empty();
            table.bypass_change_detection().moves_until(Duration::ZERO);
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
    let moving = moving.bypass_change_detection();
    moving.cards_cut_short = false;
    moving.card_moves.clear();
    if clicks + keys.count() + composed.count() > 0 {
        moving.finish(&mut table);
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
    it.landed = None;
    let view = table.live_view();
    let is_seen = it.seen.as_ref().map(|it| it.moment) == Some(view.moment);
    let seen = match is_seen {
        true => None,
        false => it.seen.replace(Box::new(view.clone())),
    };
    if table.frozen() || table.at_the_sheet() {
        it.finish(&mut table);
    } else if let Some(seen) = seen {
        // The deck can land between the last picture of a fold and the
        // first of the next event. A press already took the movement away.
        if let Some(mut previous) = it
            .movement
            .take_if(|m| m.is_known && now >= m.began + m.takes())
        {
            previous.time = now - previous.began;
            previous.note_cards(seen.button, &mut it.card_moves);
        } else {
            it.finish(&mut table);
        }
        let tossing = art.pots.tossing(&table, &seen);
        it.movement = Movement::to(&table, seen, (now, begins), tossing);
        if let Some(movement) = &it.movement {
            let at_rest = movement.is_waited_for();
            table.bypass_change_detection().moves_until(at_rest);
        }
    } else if let Some(movement) = &mut it.movement {
        let flying = movement.tossing().is_some();
        if movement.go_on(now, begins) {
            let at_rest = movement.is_waited_for();
            table.bypass_change_detection().moves_until(at_rest);
        }
        if flying && movement.tossing().is_none() {
            it.landed = movement.tossing.clone();
        }
    }
    if let Some(movement) = &mut it.movement
        && movement.is_known
        && now >= movement.began
    {
        movement.note_cards(table.live_view().button, &mut it.card_moves);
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
    mut lowest: Query<&mut BoxShadow, (With<deck::Lowest>, Without<Slant>)>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let movement = moving.movement();
    let deck = movement.map_or(deck::Stance::AT_REST, Movement::deck);
    let (turn, below) = deck.seen();
    for (_, mut at, mut there) in decks.iter_mut().filter(|it| it.0.is == Is::Deck) {
        at.set_if_neq(turn);
        there.set_if_neq(There(deck.there));
    }
    for mut shadow in &mut lowest {
        shadow.set_if_neq(below.clone());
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
