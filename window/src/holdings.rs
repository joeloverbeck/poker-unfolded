//! The cards on a panel of Help: those to come, and beside them the holdings that make its hand. Two cards
//! that a rival could hold lie on each other like cards in a hand, and "or" stands between any two holdings, as
//! in `art/rounds/10-holdings`. One card that is enough and any pair stand side by side as in
//! `art/rounds/07-warnings`. What belongs together is said in `words/`. Here is where it lies.
//!
//! Everything is placed at its full size, counted from the upper left corner, and gets smaller by one scale
//! when it is drawn.

use bevy::prelude::*;
use poker_unfolded::{Holding, Suit, Unseen};
use poker_words::{Example, FEW, IN_A_ROW, ONE_BY_ONE, Row, ToCome, Way, WayShows};

use crate::art::{Art, WHITE};
use crate::cards::{Form, PlacedCard};
use crate::marks;
use crate::paint::{Parent, Type, at, centred, placed, set};

/// Two cards of a holding as a fan: the room that it takes, how far each card is turned from the middle, and how
/// much of the left one's right the other covers. The same of two tiles.
const FAN: Vec2 = Vec2::new(178.0, 152.0);
const SMALL_FAN: Vec2 = Vec2::new(124.0, 76.0);
const TURNED: f32 = 6.0;
const COVERED: f32 = 37.0;
const COVERED_OF_A_TILE: f32 = 18.0;

/// The room of an "or" between two cards or fans, and between two tiles or small fans.
const OR_WIDTH: f32 = 62.0;
const OR: Type = set(36.0, 700, WHITE);
const OR_WIDTH_OF_TILES: f32 = 38.0;
const OR_OF_TILES: Type = set(27.0, 700, WHITE);
/// The same where a line beside a card has as many tiles as a row can. They would not have room beside an arm
/// otherwise.
const OR_WIDTH_OF_MANY_TILES: f32 = 33.0;
/// From one line of fans to the next, and the same of small ones.
const FANS_APART: f32 = 12.0;
const SMALL_FANS_APART: f32 = 8.0;

/// The room of the "+" behind a card that goes with any one of several, and behind the cards to come.
const PLUS_WIDTH: f32 = 50.0;
const PLUS: Type = set(48.0, 900, WHITE);
const PLUS_WIDTH_TO_COME: f32 = 66.0;
const PLUS_TO_COME: Type = set(60.0, 900, WHITE);

/// Between two cards that come together, and between two tiles without an "or" and two lines of tiles.
const CARDS_APART: f32 = 12.0;
const TILES_APART: f32 = 9.0;
/// Between two rows of a picture.
const ROWS_APART: f32 = 12.0;
/// Between two cards that a sign joins, and how far below their top it lies: on two faces beside their
/// ranks, and on two backs in the middle.
const JOINED_APART: f32 = 26.0;
const BESIDE_THE_RANKS: f32 = 37.0;

/// The words over a way, their room, and what lies between them and its cards.
const CAPTION: Type = set(28.0, 700, WHITE);
const OVER_A_WAY: f32 = 38.0;
const BELOW_THE_WORDS: f32 = 9.0;
/// The room of the "or" between two ways, and between two cards of which either can come.
const OR_WIDTH_OF_WAYS: f32 = 72.0;
/// The most single cards of a way that stand in one line. More of them take another.
const OF_A_WAY_IN_A_LINE: usize = 3;

/// How the holdings of two cards stand on a panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fans {
    /// As cards, with up to so many holdings in a line.
    Cards(usize),
    /// As tiles, with as many in a line as have room.
    Tiles,
}

impl Fans {
    /// How those of an example can stand, the best first. Up to three holdings stand in a row, four and six two
    /// to a row, and five three to a row. Where a panel is too low for that, they stand three to a row, and then
    /// as tiles. Beside a card to come no more than two have room in a row. More than six are tiles from the
    /// start, and so are five on a panel that shares its side: two lines of three would leave the other one
    /// little room.
    pub fn to_try(example: &Example, shares_its_side: bool) -> Vec<Fans> {
        let is_two = |it: &Holding| matches!(it, Holding::Two(..));
        let of = |holdings: &[Holding]| match holdings.iter().any(is_two) {
            true => holdings.len(),
            false => 0,
        };
        let most = example.picture.iter().map(|row| match row {
            Row::Each(holdings) => of(holdings),
            Row::Beside(..) => 0,
            Row::Ways(ways) => {
                let each = ways.iter().map(|way| match &way.shows {
                    WayShows::Each(holdings) => of(holdings),
                    WayShows::AnyTwo(_) | WayShows::Alike(_) => 0,
                });
                each.max().unwrap_or(0)
            }
        });
        match most.max().unwrap_or(0) {
            // It has no holding of two cards to arrange.
            0 => vec![Fans::Cards(1)],
            1 | 2 => vec![Fans::Cards(2), Fans::Tiles],
            5 if shares_its_side => vec![Fans::Tiles],
            many if many > FEW => vec![Fans::Tiles],
            _ if example.to_come != ToCome::Nothing => vec![Fans::Cards(2), Fans::Tiles],
            3 | 5 => vec![Fans::Cards(3), Fans::Tiles],
            _ => vec![Fans::Cards(2), Fans::Cards(3), Fans::Tiles],
        }
    }

    /// The form of the cards in them.
    const fn form(self) -> Form {
        match self {
            Fans::Cards(_) => Form::Card,
            Fans::Tiles => Form::Tile,
        }
    }
}

/// The cards of one panel: those to come, and beside them the holdings, row under row.
pub struct Picture {
    full: Group,
    scale: f32,
    /// The width that it may take on its panel.
    pub inside: f32,
}

/// What the rows of a picture have to go by.
#[derive(Clone, Copy)]
struct Room {
    /// What a row may take of the panel's width, at its full size.
    width: f32,
    fans: Fans,
    /// Whether the panel has only one row.
    is_for_one: bool,
    /// Whether a card to come stands before the rows, so that they are not in the middle of the panel.
    is_beside_a_card: bool,
}

/// Cards that stand together, with what stands among them, from the left end and the top on.
#[derive(Default)]
struct Group {
    size: Vec2,
    cards: Vec<PlacedCard>,
    /// What stands over a way or between two cards, in the middle of its place.
    captions: Vec<Caption>,
    /// The middle of each sign that joins two cards alike.
    joined_at: Vec<Vec2>,
}

struct Caption {
    says: String,
    set: Type,
    place: Rect,
}

/// An "or" as it stands between two that are drawn in this form.
#[derive(Clone, Copy)]
struct Or {
    width: f32,
    set: Type,
}

impl Or {
    const fn between(form: Form) -> Or {
        match form.is_card() {
            true => Or {
                width: OR_WIDTH,
                set: OR,
            },
            false => Or {
                width: OR_WIDTH_OF_TILES,
                set: OR_OF_TILES,
            },
        }
    }
}

impl Group {
    /// Nothing but these cards, none of which is turned.
    fn of(cards: Vec<PlacedCard>) -> Group {
        let ends = cards.iter().map(|it| it.at + it.form.size());
        Group {
            size: ends.fold(Vec2::ZERO, Vec2::max),
            cards,
            ..default()
        }
    }

    /// One card that lies straight.
    fn one(card: Unseen, form: Form) -> Group {
        Group::of(vec![PlacedCard::new(Some(card), form, Vec2::ZERO)])
    }

    /// Two cards that belong together, the first at the left and the other on it.
    fn fan(two: [Unseen; 2], form: Form) -> Group {
        let (size, covered) = match form.is_card() {
            true => (FAN, COVERED),
            false => (SMALL_FAN, COVERED_OF_A_TILE),
        };
        let turned = Vec2::from_angle(TURNED.to_radians());
        let room = form.size().dot(turned);
        let of_each = [
            (0.5 * room, -TURNED, covered),
            (size.x - 0.5 * room, TURNED, 0.0),
        ];
        let cards = two.into_iter().zip(of_each);
        let cards = cards.map(|(card, (middle, turned, covered))| PlacedCard {
            turned,
            covered,
            ..PlacedCard::new(
                Some(card),
                form,
                Vec2::new(middle, 0.5 * size.y) - 0.5 * form.size(),
            )
        });
        Group {
            size,
            cards: cards.collect(),
            ..default()
        }
    }

    /// Takes in another, so far from its own corner. Its size stays.
    fn add(&mut self, other: Group, from: Vec2) {
        self.cards.extend(other.cards.into_iter().map(|mut card| {
            card.at += from;
            card
        }));
        let captions = other.captions.into_iter().map(|caption| Caption {
            place: Rect::from_corners(caption.place.min + from, caption.place.max + from),
            ..caption
        });
        self.captions.extend(captions);
        let joined_at = other.joined_at.into_iter();
        self.joined_at.extend(joined_at.map(|it| it + from));
    }

    /// Takes in another at its right end, so far from it and in the middle of its height.
    fn add_beside(&mut self, other: Group, apart: f32) {
        let size = other.size;
        let high = self.size.y.max(size.y);
        let down = Vec2::new(0.0, 0.5 * (high - self.size.y));
        let own = std::mem::take(self);
        let from = Vec2::new(own.size.x + apart, 0.5 * (high - size.y));
        self.size = Vec2::new(from.x + size.x, high);
        self.add(own, down);
        self.add(other, from);
    }

    /// Takes in another below it, so far from it and from the left end, and says at which height.
    fn add_below(&mut self, other: Group, from_the_left: f32, apart: f32) -> f32 {
        let size = other.size;
        let top = match self.size.y > 0.0 {
            true => self.size.y + apart,
            false => 0.0,
        };
        self.add(other, Vec2::new(from_the_left, top));
        self.size = Vec2::new(self.size.x.max(from_the_left + size.x), top + size.y);
        top
    }

    /// Words in the middle of this place.
    fn say(&mut self, says: &str, set: Type, place: Rect) {
        self.captions.push(Caption {
            says: says.to_owned(),
            set,
            place,
        });
    }

    /// An "or" at the right end, and the room for it.
    fn or_at_the_end(&mut self, or: Or) {
        let Vec2 { x, y } = self.size;
        self.say("or", or.set, Rect::new(x, 0.0, x + or.width, y));
        self.size.x += or.width;
    }

    /// These one beside another, with "or" between them.
    fn line(items: impl IntoIterator<Item = Group>, or: Or) -> Group {
        let mut line = Group::default();
        for item in items {
            if line.size.x > 0.0 {
                line.or_at_the_end(or);
            }
            line.add_beside(item, 0.0);
        }
        line
    }

    /// Lines one under another from the same left end, each with an "or" at its end that goes on in the next.
    /// The last does if `goes_on`.
    fn lines(lines: Vec<Group>, or: Or, goes_on: bool) -> Group {
        let (mut all, last) = (Group::default(), lines.len().saturating_sub(1));
        for (place, mut line) in lines.into_iter().enumerate() {
            if place < last || goes_on {
                line.or_at_the_end(or);
            }
            all.add_below(line, 0.0, TILES_APART);
        }
        all
    }
}

impl Picture {
    pub fn of(example: &Example, inside: f32, scale: f32, fans: Fans) -> Picture {
        let to_come = to_come(&example.to_come, !example.picture.is_empty());
        let room = Room {
            width: inside / scale - to_come.width,
            fans,
            is_for_one: example.picture.len() == 1,
            is_beside_a_card: to_come.width > 0.0,
        };
        let (mut rows, last) = (Group::default(), example.picture.len().saturating_sub(1));
        let groups = example.picture.iter().enumerate();
        let groups = groups.map(|(place, row)| group_of(row, room, place < last));
        let groups: Vec<Group> = groups.collect();
        let widest = groups.iter().map(|it| it.size.x).fold(0.0, f32::max);
        for group in groups {
            let in_the_middle = 0.5 * (widest - group.size.x);
            rows.add_below(group, in_the_middle, ROWS_APART);
        }
        let mut full = to_come.cards;
        if to_come.width > 0.0 {
            let apart = to_come.width - full.size.x;
            full.add_beside(rows, apart);
        } else {
            full = rows;
        }
        Picture {
            full,
            scale,
            inside,
        }
    }

    pub fn size(&self) -> Vec2 {
        self.scale * self.full.size
    }

    /// So far to the right of the middle, and so far above what stands below it.
    pub fn draw(&self, panel: &mut Parent, art: &Art, aside: f32, above: f32) {
        let (size, scale) = (self.size(), self.scale);
        let place = Node {
            width: px(size.x),
            height: px(size.y),
            margin: UiRect::bottom(px(above)).with_left(px(2.0 * aside)),
            flex_shrink: 0.0,
            ..default()
        };
        panel
            .spawn((place, Pickable::IGNORE))
            .with_children(|picture| {
                for caption in &self.full.captions {
                    let (from, size) = (scale * caption.place.min, scale * caption.place.size());
                    let place = centred(at(from.x, from.y, size.x, size.y));
                    let Type {
                        size,
                        weight,
                        colour,
                        ..
                    } = caption.set;
                    picture
                        .spawn((place, Pickable::IGNORE))
                        .with_children(|room| {
                            placed(room, set(scale * size, weight, colour), &caption.says);
                        });
                }
                for card in &self.full.cards {
                    let from = scale * card.at;
                    let place = Rect::from_corners(from, from + scale * card.form.size());
                    card.draw(picture, art, place, scale);
                }
                for at in &self.full.joined_at {
                    marks::equals(picture, scale * *at, scale);
                }
            });
    }
}

// ---- The cards to come ----

/// The cards to come, and how much of a picture's width they take with what stands behind them.
struct CardsToCome {
    cards: Group,
    width: f32,
}

/// `beside` is whether a holding stands beside them.
fn to_come(cards: &ToCome, beside: bool) -> CardsToCome {
    let size = Form::ToCome.size();
    let card = |shows: Unseen, struck: &[Suit], x: f32| PlacedCard {
        struck: struck.to_vec(),
        ..PlacedCard::new(Some(shows), Form::ToCome, Vec2::new(x, 0.0))
    };
    let mut cards = match cards {
        ToCome::Nothing => Group::default(),
        ToCome::Next { shows, struck } => Group::of(vec![card(*shows, struck, 0.0)]),
        ToCome::Either(two) => {
            let two = two.map(|it| Group::of(vec![card(it, &[], 0.0)]));
            let or = Or {
                width: OR_WIDTH_OF_WAYS,
                set: OR,
            };
            Group::line(two, or)
        }
        ToCome::All(all) => {
            let places = (0..all.len()).map(|place| (size.x + CARDS_APART) * place as f32);
            let cards = all.iter().zip(places).map(|(it, x)| card(*it, &[], x));
            Group::of(cards.collect())
        }
    };
    let mut width = cards.size.x;
    if beside && width > 0.0 {
        let plus = Rect::new(width, 0.0, width + PLUS_WIDTH_TO_COME, size.y);
        cards.say("+", PLUS_TO_COME, plus);
        width += PLUS_WIDTH_TO_COME;
    }
    CardsToCome { cards, width }
}

// ---- The holdings ----

/// The cards and tiles of a row. `goes_on` is whether the next row has more, so that an "or" stands at its end.
fn group_of(row: &Row, room: Room, goes_on: bool) -> Group {
    let Room {
        width, is_for_one, ..
    } = room;
    let mut group = match row {
        Row::Each(holdings) => match all_single(holdings) {
            Some(cards) if is_for_one && cards.len() > ONE_BY_ONE => {
                in_lines(&cards, Form::LargeTile, width)
            }
            Some(cards) => {
                let form = if is_for_one { Form::Card } else { Form::Tile };
                one_or_another(&cards, form, Or::between(form))
            }
            None => each(holdings, room),
        },
        Row::Beside(card, lines) => {
            let mut with = Group::one(*card, Form::Card);
            let from = with.size;
            let plus = Rect::new(from.x, 0.0, from.x + PLUS_WIDTH, from.y);
            with.say("+", PLUS, plus);
            let others = match &lines[..] {
                // Nothing is said of the only line, so a long one can take several.
                [only] if is_for_one => in_lines(only, Form::Tile, width - plus.max.x),
                _ => {
                    let mut or = Or::between(Form::Tile);
                    if lines.iter().any(|line| line.len() == IN_A_ROW) {
                        or.width = OR_WIDTH_OF_MANY_TILES;
                    }
                    let lines = lines.iter();
                    let lines = lines.map(|line| one_or_another(line, Form::Tile, or));
                    Group::lines(lines.collect(), or, goes_on)
                }
            };
            with.add_beside(others, PLUS_WIDTH);
            return with;
        }
        Row::Ways(ways) => side_by_side(ways, room),
    };
    if goes_on {
        group.or_at_the_end(Or::between(Form::Tile));
    }
    group
}

/// The cards of these holdings, if one is enough in each.
fn all_single(holdings: &[Holding]) -> Option<Vec<Unseen>> {
    let single = holdings.iter().map(|it| match *it {
        Holding::One(one) => Some(one),
        Holding::Two(..) => None,
    });
    single.collect()
}

/// Cards with "or" between them, in one line.
fn one_or_another(cards: &[Unseen], form: Form, or: Or) -> Group {
    let cards = cards.iter().map(|card| Group::one(*card, form));
    Group::line(cards, or)
}

/// The same in as many lines as they need.
fn in_lines(cards: &[Unseen], form: Form, width: f32) -> Group {
    let or = Or::between(form);
    let in_a_line = with_room(cards.len(), form.size().x, or, width);
    let lines = cards.chunks(in_a_line);
    let lines = lines.map(|line| one_or_another(line, form, or));
    Group::lines(lines.collect(), or, false)
}

/// How many of these stand in one line so that all lines are about as long and have room, also for the "or" at
/// the end of one that goes on in the next. Each takes so much.
fn with_room(many: usize, wide: f32, or: Or, width: f32) -> usize {
    let takes = |line: usize| {
        let goes_on = if line < many { or.width } else { 0.0 };
        (wide + or.width) * line as f32 - or.width + goes_on
    };
    let has_room = (1..=many).rev().find(|line| takes(*line) <= width);
    let lines = many.div_ceil(has_room.unwrap_or(1));
    many.div_ceil(lines)
}

/// Holdings with "or" between them, those of two cards as fans.
fn each(holdings: &[Holding], room: Room) -> Group {
    let Room { width, fans, .. } = room;
    let form = fans.form();
    let or = Or::between(form);
    let (in_a_line, apart) = match fans {
        Fans::Cards(in_a_line) => (in_a_line, FANS_APART),
        Fans::Tiles => {
            let in_a_line = with_room(holdings.len(), SMALL_FAN.x, or, width);
            (in_a_line, SMALL_FANS_APART)
        }
    };
    let group = |holding: &Holding| match *holding {
        Holding::One(one) => Group::one(one, form),
        Holding::Two(one, other) => Group::fan([one, other], form),
    };
    let lines = holdings.chunks(in_a_line);
    let lines: Vec<Group> = lines
        .map(|line| Group::line(line.iter().map(group), or))
        .collect();
    let widest = lines.iter().map(|it| it.size.x).fold(0.0, f32::max);
    // The "or" between two lines stands at the end of the first. Of fans it stands before the second, where it
    // takes less room or keeps the fans of both below each other.
    let is_short = lines
        .iter()
        .skip(1)
        .all(|it| it.size.x + 2.0 * or.width <= widest);
    let before = matches!(fans, Fans::Cards(in_a_line) if in_a_line < 3 || is_short);
    let beside = match before && !is_short && lines.len() > 1 {
        true => or.width,
        false => 0.0,
    };
    let mut all = Group::default();
    let last = lines.len() - 1;
    for (place, line) in lines.into_iter().enumerate() {
        let size = line.size;
        let from = beside + 0.5 * (widest - size.x);
        let top = all.add_below(line, from, apart);
        let level = |x: f32| Rect::new(x, top, x + or.width, top + size.y);
        let (begins, ends) = (level(from - or.width), level(from + size.x));
        if before && place > 0 {
            all.say("or", or.set, begins);
        } else if !before && place < last {
            all.say("or", or.set, ends);
            all.size.x = all.size.x.max(ends.max.x);
        }
    }
    // As much at the other end keeps them in the middle of the panel.
    let at_the_other_end = if room.is_beside_a_card { 0.0 } else { beside };
    all.size.x = all.size.x.max(beside + widest + at_the_other_end);
    all
}

// ---- Ways side by side ----

/// Ways to one hand, each under its words, with "or" between them. Their cards stand around one middle.
fn side_by_side(ways: &[Way], room: Room) -> Group {
    let tile = match room.is_for_one && ways.len() == 1 {
        true => Form::LargeTile,
        false => Form::Tile,
    };
    // Holdings of two cards take what the others leave.
    let takes_the_rest =
        |way: &Way| matches!(&way.shows, WayShows::Each(each) if all_single(each).is_none());
    let of = |way: &Way, width| {
        let cards = match &way.shows {
            WayShows::Each(holdings) => match all_single(holdings) {
                Some(cards) if cards.len() == 1 => Group::one(cards[0], Form::Card),
                Some(cards) => tiles(&cards, tile, OF_A_WAY_IN_A_LINE),
                None => each(holdings, Room { width, ..room }),
            },
            WayShows::AnyTwo(cards) => tiles(cards, tile, cards.len()),
            WayShows::Alike(card) => joined(*card),
        };
        (cards.size.x.max(CAPTION.width_of(&way.says)), cards)
    };
    let others = ways.iter().filter(|way| !takes_the_rest(way));
    let others: f32 = others.map(|way| of(way, room.width).0).sum();
    let left = room.width - others - OR_WIDTH_OF_WAYS * (ways.len() - 1) as f32;
    let ways = ways.iter().map(|way| (way, of(way, left)));
    let ways: Vec<(&Way, (f32, Group))> = ways.collect();

    let highest = ways.iter().map(|(_, (_, cards))| cards.size.y);
    let high = highest.fold(0.0, f32::max);
    let top = OVER_A_WAY + BELOW_THE_WORDS;
    let mut all = Group {
        size: Vec2::new(0.0, top + high),
        ..default()
    };
    for (place, (way, (wide, cards))) in ways.into_iter().enumerate() {
        if place > 0 {
            let or = Rect::new(all.size.x, top, all.size.x + OR_WIDTH_OF_WAYS, top + high);
            all.say("or", OR, or);
            all.size.x += OR_WIDTH_OF_WAYS;
        }
        let from = all.size.x;
        let over_it = Rect::new(from, 0.0, from + wide, OVER_A_WAY);
        all.say(&way.says, CAPTION, over_it);
        let aside = 0.5 * (Vec2::new(wide, high) - cards.size);
        all.add(cards, Vec2::new(from, top) + aside);
        all.size.x += wide;
    }
    all
}

/// Two cards alike with the sign between them. Without a card they are any two, and lie on their faces.
fn joined(card: Option<Unseen>) -> Group {
    let size = Form::Card.size();
    let cards =
        [0.0, size.x + JOINED_APART].map(|x| PlacedCard::new(card, Form::Card, Vec2::new(x, 0.0)));
    let down = match card {
        Some(_) => BESIDE_THE_RANKS,
        None => 0.5 * size.y,
    };
    Group {
        joined_at: vec![Vec2::new(size.x + 0.5 * JOINED_APART, down)],
        ..Group::of(cards.into())
    }
}

/// Tiles under words that say what they have to do with each other, with no more than so many in a line. Lines
/// are of one length, as far as they go.
fn tiles(cards: &[Unseen], form: Form, in_a_line: usize) -> Group {
    let lines = cards.len().div_ceil(in_a_line);
    let in_a_line = cards.len().div_ceil(lines);
    let apart = form.size() + TILES_APART;
    let cards = cards.iter().enumerate().map(|(place, card)| {
        let at = Vec2::new((place % in_a_line) as f32, (place / in_a_line) as f32);
        PlacedCard::new(Some(*card), form, at * apart)
    });
    Group::of(cards.collect())
}
