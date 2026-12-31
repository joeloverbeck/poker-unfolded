//! Help once a hand has come out, as in the boards of Help in `art/rounds/08-pot-and-movement`. It takes the
//! place of the ordinary page from the moment that the cards are shown or that everybody else has folded.
//!
//! Whoever showed a hand has a row, the best one on top, with their face, their hand, the pots that they have won
//! and what they gained or lost. Between two rows a gold label says what decided. Below stands whoever folded.
//! Without a showdown the winner has one large row, and whoever folded stands beneath it.
//!
//! The game says how the hands rank and what everybody gained or lost, and the words are those of
//! [`poker_words`]. All that is decided here is where things stand.

use bevy::prelude::*;
use poker_unfolded::{Folded, Outcome, Seat, ShownHand, StillIn};
use poker_words::{self as say, YOU};

use crate::art::{self, Art, GOLD, PALE_BLUE, WHITE};
use crate::cards::{self, edge};
use crate::named::Control;
use crate::paint::{
    Parent, Type, at, centred, covering, fitted_words, heading, placed, set, words,
};
use crate::pieces::{Piece, painted};
use crate::play::Table;
use crate::portraits;
use crate::pot::{self, Faces};
use crate::vessel::Place;

/// The rows on the still: their left edge, how wide they are, the top of the first, and where whoever folded ends.
const LEFT: f32 = 490.0;
const WIDTH: f32 = 2092.0;
const TOP: f32 = 128.0;
const FOOT: f32 = 1310.0;
const RIGHT: f32 = LEFT + WIDTH;

/// How the rows of the shown hands are arranged, by how many they are.
struct Rows {
    height: f32,
    gap: f32,
    card: &'static cards::Face,
    /// How large the name of a hand is, and how high its line.
    name: (f32, f32),
    portrait: f32,
    /// How large the words of a label are, and how high it is.
    label: (f32, f32),
    /// The width of a pot that stands alone, and how much of the row's end the gain or loss takes.
    pot: f32,
    net: f32,
    net_size: f32,
}

/// For two, three and four hands.
static ROWS: [Rows; 3] = [
    Rows {
        height: 404.0,
        gap: 78.0,
        card: &cards::OF_TWO_HANDS,
        name: (58.0, 88.0),
        portrait: 380.0,
        label: (38.0, 62.0),
        pot: 300.0,
        net: 240.0,
        net_size: 100.0,
    },
    Rows {
        height: 292.0,
        gap: 50.0,
        card: &cards::OF_THREE_HANDS,
        name: (46.0, 66.0),
        portrait: 290.0,
        label: (31.0, 52.0),
        pot: 270.0,
        net: 210.0,
        net_size: 84.0,
    },
    Rows {
        height: 266.0,
        gap: 34.0,
        card: &cards::OF_FOUR_HANDS,
        name: (42.0, 58.0),
        portrait: 250.0,
        label: (31.0, 44.0),
        pot: 270.0,
        net: 210.0,
        net_size: 84.0,
    },
];

/// From one card to the next there is so much more than a card's width.
const BETWEEN_CARDS: f32 = 18.0;

impl Rows {
    fn of(hands: usize) -> &'static Rows {
        &ROWS[hands.clamp(2, 4) - 2]
    }

    /// Where the cards of every row begin.
    fn cards(&self) -> f32 {
        LEFT + self.portrait + 52.0
    }

    fn step(&self) -> f32 {
        self.card.width + BETWEEN_CARDS
    }

    /// Where the pots begin, and how much room they have beside the gain or loss.
    fn pots(&self) -> (f32, f32) {
        let begins = self.cards() + 5.0 * self.step() + 10.0;
        (begins, RIGHT - 40.0 - self.net - begins)
    }

    /// The height that so many rows take.
    fn all(&self, hands: usize) -> f32 {
        let hands = hands as f32;
        hands * self.height + (hands - 1.0) * self.gap
    }

    /// The row at this place from the top. Where nobody folded, the rows stand in the middle of the page, which
    /// four of them fill.
    fn row(&self, place: usize, outcome: &Outcome) -> Rect {
        let first = match outcome.folded.is_empty() {
            true => TOP + 0.5 * (ROWS[2].all(4) - self.all(outcome.still_in.len())),
            false => TOP,
        };
        let top = first + place as f32 * (self.height + self.gap);
        Rect::new(LEFT, top, RIGHT, top + self.height)
    }
}

/// The large row of a winner without a showdown.
const WINNER: Rect = Rect {
    min: Vec2::new(LEFT, TOP),
    max: Vec2::new(RIGHT, TOP + 560.0),
};
const THEIR_POT: Place = Place {
    left: LEFT + 1130.0,
    foot: 540.0,
    width: 480.0,
};

/// Whether nobody showed a hand, because everybody else folded.
fn won_by_folds(outcome: &Outcome) -> bool {
    outcome.still_in.iter().all(|it| it.hand.is_none())
}

// ---- The pots in a row ----

/// The width of a pot or a pan by which everything beside it is measured, and that of a face beside a pan with
/// what parts it from the next.
const POT: f32 = 270.0;
const FACE: (f32, f32) = (54.0, 64.0);
/// How far a pan and the faces beside it stand from where its room begins.
const PAN: (f32, f32) = (10.0, 214.0);

/// Where this member's pots stand in their row, each counted from the main pot and with so many faces beside it.
pub fn stands(outcome: &Outcome, seat: Seat, pots: &[(usize, usize)]) -> Vec<(Place, Faces)> {
    let place = outcome.still_in.iter().position(|it| it.seat == seat);
    let place = place.expect("whoever won a pot has not folded");
    if won_by_folds(outcome) {
        return pots.iter().map(|_| (THEIR_POT, beside(0.0, 1.0))).collect();
    }
    let hands = outcome.still_in.len();
    let rows = Rows::of(hands);
    let row = rows.row(place, outcome);
    let (begins, room) = rows.pots();
    // So far they can reach towards the gain or loss.
    let ends = room - 20.0;
    let width = |&(index, faces): &(usize, usize)| match index {
        0 => POT,
        _ => (PAN.0 + POT).max(PAN.1 + FACE.1 * faces as f32 - (FACE.1 - FACE.0)),
    };
    let stand = |&(index, _): &(usize, usize), left: f32, foot: f32, scale: f32| {
        let aside = if index == 0 { 0.0 } else { PAN.0 * scale };
        let place = Place {
            left: left + aside,
            foot,
            width: POT * scale,
        };
        (place, beside(foot, scale))
    };
    // Two rows are so high that two pots stand one over the other.
    if hands == 2 && pots.len() == 2 {
        let widest = pots.iter().map(width).fold(0.0, f32::max);
        let scale = (0.93_f32).min(ends / widest);
        let left = begins + 0.5 * (ends - scale * widest);
        let feet = [0.47, 0.93].map(|share| row.min.y + share * row.height());
        let pots = pots.iter().zip(feet);
        return pots
            .map(|(pot, foot)| stand(pot, left, foot, scale))
            .collect();
    }
    let apart = 24.0;
    let all: f32 = pots.iter().map(|pot| width(pot) + apart).sum::<f32>() - apart;
    let scale = (rows.pot / POT).min(ends / all);
    let foot = row.center().y + 0.29 * POT * scale;
    // One alone stands under or over those of the other rows, whatever is beside it.
    let middle = if pots.len() == 1 { POT } else { all };
    let left = (0.5 * (room - scale * middle)).min(ends - scale * all);
    let mut left = begins + left;
    let stands = pots.iter().map(|pot| {
        let it = stand(pot, left, foot, scale);
        left += scale * (width(pot) + apart);
        it
    });
    stands.collect()
}

/// The faces beside a pan with its foot here.
fn beside(foot: f32, scale: f32) -> Faces {
    Faces {
        beside: scale * (PAN.1 - PAN.0),
        top: foot - scale * 66.0,
        width: scale * FACE.0,
        step: scale * FACE.1,
    }
}

// ---- The page ----

fn name(table: &Table, seat: Seat) -> String {
    table.names().remove(&seat).expect("they sat down")
}

pub fn page(parent: &mut Parent, art: &Art, table: &Table, outcome: &Outcome) {
    if won_by_folds(outcome) {
        without_a_showdown(parent, art, table, outcome);
    } else {
        shown_hands(parent, art, table, outcome);
    }
    pot::in_help(parent, art, table);
}

/// A row for each hand, with the labels between them, and whoever folded below.
fn shown_hands(parent: &mut Parent, art: &Art, table: &Table, outcome: &Outcome) {
    let hands = outcome.still_in.len();
    let rows = Rows::of(hands);
    let labels = say::between(table.view(), outcome);
    for (place, member) in outcome.still_in.iter().enumerate() {
        let area = rows.row(place, outcome);
        row(parent, area, pot::has_won(table.view(), member.seat));
        let over = place.checked_sub(1).map(|over| &labels[over]);
        let under = labels.get(place);
        // A label that is so wide that it begins over somebody's face leaves their head no room above the row.
        let rises = over.is_none_or(|it| label_area(rows, area, &it.said).min.x >= rows.cards());
        portrait(
            parent,
            art,
            table,
            member.seat,
            Bust {
                left: area.min.x + 14.0,
                foot: area.max.y - 9.0,
                width: rows.portrait.min(1.02 * rows.height),
                rises: if rises { 26.0 } else { 0.0 },
                height: rows.height,
                ends: rows.cards() - 12.0,
                dim: false,
            },
        );
        let counts = [over.and_then(|it| it.below), under.and_then(|it| it.above)];
        if let Some(hand) = &member.hand {
            shown(parent, art, table, rows, area, (member.seat, hand), counts);
        }
        if let Some(net) = member.net {
            let set = set(rows.net_size, 900, WHITE);
            gained(
                parent,
                set,
                area.max.x - 40.0,
                area.center().y,
                rows.net - 8.0,
                net,
            );
        }
    }
    for (place, between) in labels.iter().enumerate() {
        let below = rows.row(place + 1, outcome);
        label(
            parent,
            label_area(rows, below, &between.said),
            rows.label.0,
            &between.said,
        );
    }
    folded_below(
        parent,
        art,
        table,
        outcome,
        rows.row(hands - 1, outcome).max.y + 24.0,
    );
}

fn row(parent: &mut Parent, area: Rect, won: bool) {
    let piece = if won { Piece::GoldRow } else { Piece::Row };
    parent.spawn((covering(area), painted(piece), Control("row in help")));
}

/// Whose hand it is, what it is called, and its five cards. Those that name it have a wide gold edge, and those
/// that a label speaks of a narrow one.
fn shown(
    parent: &mut Parent,
    art: &Art,
    table: &Table,
    rows: &Rows,
    area: Rect,
    (seat, hand): (Seat, &ShownHand),
    counts: [Option<usize>; 2],
) {
    let (size, line) = rows.name;
    let left = rows.cards();
    let above = 0.5 * (rows.height - line - rows.card.height);
    let middle = area.min.y + above - 4.0 + 0.5 * line;

    let who = &name(table, seat);
    let title = say::title(&hand.best_five);
    let (who_set, title_set) = (
        set(0.76 * size, 800, PALE_BLUE),
        heading(size, WHITE, &title),
    );
    let apart = 26.0;
    let all = who_set.width_of(who) + title_set.width_of(&title);
    let scale = ((5.0 * rows.step() - apart) / all).min(1.0);
    let line_at = |parent: &mut Parent, x: f32, middle: f32, set: Type, said: &str| {
        let set = set.scaled(scale).own_line();
        words(parent, x, middle - 0.5 * set.line, set, said);
        x + set.width_of(said)
    };
    let ends = line_at(parent, left, middle + 0.06 * scale * size, who_set, who);
    line_at(parent, ends + apart, middle, title_set, &title);

    let naming = say::making(&hand.best_five);
    let width = rows.card.width;
    for (index, card) in hand.best_five.cards.into_iter().enumerate() {
        let edge = match index {
            _ if index < naming => edge((0.037 * width).max(4.0), GOLD),
            _ if counts.contains(&Some(index)) => edge((0.02 * width).max(2.5), GOLD),
            _ => cards::PLAIN,
        };
        let x = left + rows.step() * index as f32;
        let y = area.min.y + above + line - 2.0;
        cards::card(parent, art, x, y, rows.card, card, edge);
    }
}

/// What somebody gained or lost, which ends here and has its middle at this height.
fn gained(parent: &mut Parent, set: Type, ends: f32, middle: f32, room: f32, net: i64) {
    let said = say::net(net);
    let colour = if net > 0 { GOLD } else { set.colour };
    let set = Type { colour, ..set }.fitted_to(room, &said).own_line();
    words(
        parent,
        ends - set.width_of(&said),
        middle - 0.5 * set.line,
        set,
        said,
    );
}

const fn label_words(size: f32) -> Type {
    set(size, 900, art::NAVY)
}

/// Where the label over this row stands: over the middle of its cards, and never beyond the row.
fn label_area(rows: &Rows, below: Rect, said: &str) -> Rect {
    let (size, height) = rows.label;
    let middle = rows.cards() + 0.5 * (4.0 * rows.step() + rows.card.width);
    let width = (label_words(size).width_of(said) + 76.0).min(WIDTH);
    let left = (middle - 0.5 * width).clamp(LEFT, RIGHT - width);
    let top = below.min.y - 0.5 * (rows.gap + height);
    Rect::new(left, top, left + width, top + height)
}

fn label(parent: &mut Parent, area: Rect, size: f32, said: &str) {
    let set = label_words(size).fitted_to(area.width() - 60.0, said);
    parent
        .spawn((
            centred(covering(area)),
            painted(Piece::GoldTag),
            Control("label in help"),
        ))
        .with_children(|label| placed(label, set, said));
}

// ---- Whoever folded ----

/// What stands in the row of somebody who folded is fainter.
fn faint(colour: Color) -> Color {
    art::over(art::ROW, colour, 0.82)
}

/// Side by side from here down to the foot of the page.
fn folded_below(parent: &mut Parent, art: &Art, table: &Table, outcome: &Outcome, top: f32) {
    let (height, apart) = (FOOT - top, 20.0);
    let cells = outcome.folded.len() as f32;
    let width = (WIDTH - apart * (cells - 1.0)) / cells;
    for (place, folded) in outcome.folded.iter().enumerate() {
        let left = LEFT + place as f32 * (width + apart);
        let area = Rect::new(left, top, left + width, FOOT);
        row(parent, area, false);
        let face = (0.98 * height).min(250.0);
        portrait(
            parent,
            art,
            table,
            folded.seat,
            Bust {
                left: left + 14.0,
                foot: area.max.y - 9.0,
                width: face,
                rises: 14.0,
                height,
                ends: left + face + 42.0,
                dim: true,
            },
        );
        let (large, net_size) = if height > 150.0 {
            (44.0, 68.0)
        } else {
            (40.0, 60.0)
        };
        let (ends, middle) = (area.max.x - 40.0, area.center().y);
        let net = say::net(folded.net);
        let net_set = set(net_size, 900, faint(WHITE));
        gained(parent, net_set, ends, middle, 0.35 * width, folded.net);
        let words_begin = left + face + 54.0;
        let taken = net_set.fitted_to(0.35 * width, &net).width_of(&net);
        let room = ends - taken - 20.0 - words_begin;
        let (name, when) = (name(table, folded.seat), say::folded_when(folded.round));
        let name_set = set(large, 800, faint(WHITE));
        fitted_words(parent, words_begin, middle - 54.0, room, name_set, name);
        let when_set = set(30.0, 600, faint(PALE_BLUE));
        fitted_words(parent, words_begin, middle + 4.0, room, when_set, when);
    }
}

/// The winner in a large row, and everybody else beneath it, with a label between them.
fn without_a_showdown(parent: &mut Parent, art: &Art, table: &Table, outcome: &Outcome) {
    let [StillIn { seat, net, .. }] = outcome.still_in[..] else {
        return;
    };
    row(parent, WINNER, true);
    portrait(
        parent,
        art,
        table,
        seat,
        Bust {
            left: LEFT + 30.0,
            foot: WINNER.max.y - 9.0,
            width: 560.0,
            rises: 26.0,
            height: WINNER.height(),
            ends: LEFT + 660.0,
            dim: false,
        },
    );
    let middle = WINNER.center().y;
    winners_name(parent, &name(table, seat), middle);
    if let Some(net) = net {
        let room = WINNER.max.x - 50.0 - (THEIR_POT.left + THEIR_POT.width) - 20.0;
        gained(
            parent,
            set(120.0, 900, WHITE),
            WINNER.max.x - 50.0,
            middle,
            room,
            net,
        );
    }
    let said = say::EVERYONE_ELSE_FOLDED;
    let width = label_words(38.0).width_of(said) + 76.0;
    let area = Rect::from_center_size(
        Vec2::new(LEFT.midpoint(RIGHT), 727.0),
        Vec2::new(width, 62.0),
    );
    label(parent, area, 38.0, said);

    // As wide as each of three, however many there are, and in the middle.
    let (top, apart) = (766.0, 20.0);
    let width = (WIDTH - 2.0 * apart) / 3.0;
    let cells = outcome.folded.len() as f32;
    let first = LEFT + 0.5 * (WIDTH - cells * width - (cells - 1.0) * apart);
    for (place, folded) in outcome.folded.iter().enumerate() {
        let left = first + place as f32 * (width + apart);
        folded_beneath(
            parent,
            art,
            table,
            folded,
            Rect::new(left, top, left + width, 1306.0),
        );
    }
}

/// The winner's name beside their pot, on two lines where it would be small on one.
fn winners_name(parent: &mut Parent, name: &str, middle: f32) {
    let left = LEFT + 680.0;
    let room = THEIR_POT.left - 24.0 - left;
    let full = heading(120.0, WHITE, name);
    let one = full.fitted_to(room, name);
    let (first, second, widest) = full.two_lines(name);
    let two = full.scaled((room / widest).min(1.0));
    let (set, lines) = match one.size < 70.0 && two.size > one.size {
        true => (two, vec![first, second]),
        false => (one, vec![name]),
    };
    let set = set.line(1.1 * set.size);
    let top = middle - 0.5 * lines.len() as f32 * set.line;
    for (index, line) in lines.into_iter().enumerate() {
        words(parent, left, top + index as f32 * set.line, set, line);
    }
}

fn folded_beneath(parent: &mut Parent, art: &Art, table: &Table, folded: &Folded, area: Rect) {
    row(parent, area, false);
    let face = 300.0;
    portrait(
        parent,
        art,
        table,
        folded.seat,
        Bust {
            left: area.center().x - 0.5 * face,
            foot: area.min.y + 311.0,
            width: face,
            rises: 8.0,
            height: 311.0,
            ends: area.max.x - 14.0,
            dim: true,
        },
    );
    let mut line = |top: f32, set: Type, said: &str| {
        let set = set.fitted_to(area.width() - 60.0, said);
        let line = at(area.min.x, area.min.y + top, area.width(), set.line);
        parent
            .spawn((centred(line), Pickable::IGNORE))
            .with_children(|line| placed(line, set, said));
    };
    let name = name(table, folded.seat);
    line(330.0, set(44.0, 800, faint(WHITE)), &name);
    line(
        388.0,
        set(30.0, 600, faint(PALE_BLUE)),
        &say::folded_when(folded.round),
    );
    line(428.0, set(72.0, 900, faint(WHITE)), &say::net(folded.net));
}

// ---- Faces ----

/// Where somebody's portrait stands: its left edge, where it is cut at the foot, how wide it is, how far a head
/// may rise above a row of this height, and where a wide portrait has to end.
struct Bust {
    left: f32,
    foot: f32,
    width: f32,
    rises: f32,
    height: f32,
    ends: f32,
    /// Whoever folded is darker.
    dim: bool,
}

/// How much of the width of a portrait lies above what the row shows, the owner's and a member's. There is
/// nothing there in any of them.
const ABOVE: [f32; 2] = [0.15, 0.03];

/// The face that somebody had when Help was opened, or the owner behind two cards.
fn portrait(parent: &mut Parent, art: &Art, table: &Table, seat: Seat, bust: Bust) {
    let Bust {
        left, foot, width, ..
    } = bust;
    let shows = (bust.height + bust.rises - 9.0).min(1.1 * width);
    let area = Rect::new(left - 5.0, foot - shows, bust.ends, foot);
    let [yours, theirs] = ABOVE;
    let above = if seat == YOU { yours } else { theirs };
    let Some((image, place)) = portraits::in_a_row(table, art, seat, 5.0, -above * width, width)
    else {
        let middle = Vec2::new(left + 0.5 * width, foot - 0.5 * bust.height);
        let area = Rect::from_center_size(middle, Vec2::splat(0.6 * width));
        return portraits::round(parent, table, art, seat, None, area);
    };
    let clipped = Node {
        overflow: Overflow::clip(),
        ..covering(area)
    };
    let tint = if bust.dim {
        Color::srgb(0.70, 0.71, 0.76)
    } else {
        WHITE
    };
    let image = ImageNode::new(image).with_color(tint);
    parent
        .spawn((clipped, Control("face in help"), Pickable::IGNORE))
        .with_children(|clipped| {
            clipped.spawn((covering(place), image, Pickable::IGNORE));
        });
}
