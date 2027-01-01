//! Issues #132 to #135, #216 and #271: what stands where on the Help sheet at each moment of a hand, and that
//! all of it can be read. What the sentences and the plates say is tested in `words/`.

use bevy::color::Color;
use bevy::math::{Rect, Vec2};
use poker_unfolded::{Category, StagedMember};
use poker_words::{self as say, Example, Plate, RowMark, Side};

use super::*;
use crate::answers::calls;
use crate::cards::BACK;
use crate::marks::{EQUALS, FAINT, GREEN_DISC, RED_DISC};
use crate::outlined::Paint;
use crate::pieces::Piece;
use crate::played::{LaidCard, LaidPlate};
use crate::scrolling::LongText;

const NOTHING_WRONG: Vec<String> = Vec::new();

/// The column that scrolls: the sentence beside your five cards.
const SENTENCE: &str = "your hand in help";

const BEATS_YOU: &str = "WHAT COULD BEAT YOU NOW";
const BEATS_YOUR_CARDS: &str = "WHAT COULD BEAT YOUR CARDS NOW";
const NEXT_CARD: &str = "WHAT THE NEXT CARD COULD DO";
const THE_BOARD: &str = "WHAT THE BOARD COULD GIVE YOU";
const HEADINGS: [&str; 4] = [BEATS_YOU, BEATS_YOUR_CARDS, NEXT_CARD, THE_BOARD];

/// What a plate calls a card that is still to come.
const TO_COME: &str = "card to come on a plate";

/// Everything that a plate in the window says, from its top down. What stands over the ways of one is not
/// among it, and neither are the signs between cards.
fn all_of(plate: &Plate) -> Vec<String> {
    let (whose, example) = match plate {
        Plate::Rival(example) => ("a rival", example),
        Plate::Yours(example) => ("you", example),
        Plate::Plain(said) => return vec![said.clone()],
    };
    let first = [whose, &example.name].into_iter().map(str::to_owned);
    let but = example.but.iter().flat_map(|it| &it.said);
    let more = example.reason.iter().chain(but).cloned();
    first.chain(more).collect()
}

/// What a plate says, without the signs between its cards.
fn without_signs(plate: &LaidPlate) -> Vec<String> {
    let words = plate.words.iter().filter(|it| !SIGNS.contains(&&***it));
    words.cloned().collect()
}

/// What stands between two holdings, or between the cards that go together.
const SIGNS: [&str; 2] = ["or", "+"];

impl LaidPlate {
    /// Where this sign stands between its cards.
    fn signs(&self, sign: &str) -> Vec<Rect> {
        let said = self.lines.iter().zip(&self.words);
        let signs = said.filter(|(_, words)| *words == sign);
        signs.map(|(area, _)| *area).collect()
    }

    /// Its cards as they lie, those on each other together: "K 4", "9".
    fn holdings(&self) -> Vec<String> {
        let mut holdings: Vec<String> = Vec::new();
        for card in &self.cards {
            match holdings.last_mut() {
                Some(on) if card.turned > 1.0 => *on = format!("{on} {}", card.mark),
                _ => holdings.push(card.mark.clone()),
            }
        }
        holdings
    }

    /// The same, with those of one line together.
    fn lines_of_holdings(&self) -> Vec<Vec<String>> {
        let first = self.cards.iter().filter(|it| it.turned < 1.0);
        let mut lines: Vec<(f32, Vec<String>)> = Vec::new();
        for (card, holding) in first.zip(self.holdings()) {
            let middle = card.area.center().y;
            match lines.last_mut() {
                Some((level, line)) if (*level - middle).abs() < 2.0 => line.push(holding),
                _ => lines.push((middle, vec![holding])),
            }
        }
        lines.into_iter().map(|it| it.1).collect()
    }

    /// Fails unless just the two cards of a holding lie on each other, turned away from each other, with both
    /// marks in sight, and no sign lies on a card. In a line a sign stands between them and whatever is next to
    /// them, and there are enough of "or" for those that go on in another line.
    #[track_caller]
    fn cards_lie_in_their_holdings(&self) {
        let meet = |one: &Rect, other: &Rect| !one.intersect(*other).inflate(-1.0).is_empty();
        let is_first = |card: &LaidCard| card.turned < -1.0;
        let signs = SIGNS.into_iter().flat_map(|it| self.signs(it));
        let signs: Vec<Rect> = signs.collect();
        // What each holding takes, and whether it has two cards.
        let mut holdings: Vec<(Rect, bool)> = Vec::new();
        for (place, card) in self.cards.iter().enumerate() {
            let after = self.cards.get(place + 1);
            if is_first(card) {
                let other = after.expect("the other card of a holding");
                assert!((card.turned + other.turned).abs() < 0.1, "{self:#?}");
                assert!(card.form == other.form && meet(&card.area, &other.area));
                let [left, right] = [card, other].map(|it| it.area.center());
                assert!(right.x - left.x > 0.6 * card.width, "{self:#?}");
                assert!((right.y - left.y).abs() <= 1.0, "{self:#?}");
                holdings.push((card.area.union(other.area), true));
            } else if card.turned < 1.0 {
                holdings.push((card.area, false));
            }
            let others = self
                .cards
                .iter()
                .skip(place + if is_first(card) { 2 } else { 1 });
            for other in others {
                assert!(!meet(&card.area, &other.area), "{card:?}, {other:?}");
            }
            for sign in &signs {
                assert!(!meet(&card.area, sign), "{card:?}, {sign:?}: {self:#?}");
            }
        }
        for two in holdings.windows(2) {
            let [(one, _), (other, _)] = [two[0], two[1]];
            let in_a_line = (one.center().y - other.center().y).abs() <= 1.0;
            if in_a_line && two.iter().any(|it| it.1) {
                let between = |it: &Rect| one.max.x < it.center().x && it.center().x < other.min.x;
                let level =
                    |it: &Rect| (it.center().y - one.center().y).abs() < 0.25 * one.height();
                let has_one = signs.iter().any(|it| between(it) && level(it));
                assert!(has_one, "{one:?}, {other:?}: {self:#?}");
            }
        }
        let of_two = holdings.iter().filter(|it| it.1).count();
        assert!(self.signs("or").len() + 1 >= of_two, "{self:#?}");
    }
}

impl Played {
    fn opens_help(&mut self) {
        self.presses(Press::OpenHelp);
        assert!(self.on_show("help sheet"), "{:#?}", self.words());
    }

    /// The headings on show, from the left to the right.
    fn headings(&mut self) -> Vec<String> {
        self.left_to_right(&HEADINGS)
    }

    /// Every line of the sentence beside your five cards.
    fn told(&mut self) -> Vec<String> {
        self.lines_in(SENTENCE)
    }

    /// Fails unless that sentence can be read down to its last line, beside a scrollbar if it takes one. Says
    /// whether it does.
    #[track_caller]
    fn reads_to_the_end(&mut self) -> bool {
        let column = SENTENCE;
        let (sheet, shows) = (self.area_of("help sheet"), self.area_of(column));
        assert!(sheet.contains(shows.min) && sheet.contains(shows.max));
        let texts = self.texts_in(column);
        let (first, words) = texts.first().expect("a line");
        assert!(first.min.y >= shows.min.y - 1.0, "{words:?} begins above");
        for (line, words) in &texts {
            let inside = line.min.x >= shows.min.x - 1.0 && line.max.x <= shows.max.x + 1.0;
            assert!(inside, "{words:?} at {line:?} leaves {shows:?}");
        }
        let (last, words) = texts.last().expect("a line").clone();
        let scrolls = last.max.y > shows.max.y + 1.0;
        let [_, bar] = LongText::YourHand.names();
        assert_eq!(self.on_show(bar), scrolls, "{column}: {bar}");
        self.turn_the_wheel(column, 1000.0);
        let (last, _) = self.texts_in(column).pop().expect("the last line");
        assert!(
            last.max.y <= shows.max.y + 1.0,
            "{words:?} is cut: {last:?}"
        );
        self.turn_the_wheel(column, -1000.0);
        scrolls
    }
}

/// Where a panel can lie on each side of the boards of round 5.
const PANELS: [Rect; 2] = [
    Rect {
        min: Vec2::new(506.0, 398.0),
        max: Vec2::new(1112.0, 1300.0),
    },
    Rect {
        min: Vec2::new(1960.0, 398.0),
        max: Vec2::new(2566.0, 1300.0),
    },
];

/// The sides of the order of hands, on the still.
const SIDES: [Rect; 2] = [
    Rect {
        min: Vec2::new(506.0, 400.0),
        max: Vec2::new(1112.0, 1297.0),
    },
    Rect {
        min: Vec2::new(1960.0, 400.0),
        max: Vec2::new(2566.0, 1297.0),
    },
];

impl Played {
    /// Opens Help on two private cards, on the flop, the turn and the river of this hand, and after a fold
    /// on the flop if the owner folds. Nothing may leave its plate.
    fn looks_at_every_board(&mut self, folds: bool) {
        while self.table().help().private_cards.is_none() {
            self.goes_on(calls);
        }
        self.opens_help();
        assert_eq!(self.headings(), [THE_BOARD; 2]);
        self.plates_hold_everything();
        self.presses(Press::CloseHelp);
        for cards in [3, 4, 5] {
            while self.table().view().board.len() < cards {
                self.goes_on(calls);
            }
            self.opens_help();
            self.plates_hold_everything();
            self.presses(Press::CloseHelp);
            if folds && cards == 3 {
                to_the_flop(self);
                self.act(Action::Fold);
                self.opens_help();
                assert_eq!(self.headings(), [BEATS_YOUR_CARDS; 2]);
                self.plates_hold_everything();
                self.presses(Press::CloseHelp);
            }
        }
    }

    /// Fails unless each plate lies on its side with everything that stands on it. "Cards and tiles get
    /// smaller together, to two thirds at the least", so all on a side have one part of their full
    /// size.
    #[track_caller]
    fn plates_hold_everything(&mut self) {
        self.panels_point_and_keep_apart();
        self.climbs_to_where_the_next_card_leads();
        self.marks_every_row();
        let plates = self.plates();
        // The least and the most that a card can have been scaled by. Its edges lie on whole pixels, so
        // its width can be off by one.
        let mut scales: Vec<(usize, [f32; 2])> = Vec::new();
        for plate in &plates {
            let lies = match plate.is_plain {
                true => plate.area,
                false => {
                    let torn = plate.torn.iter().flat_map(|it| &it.0);
                    let corners: Vec<Vec2> = plate.outline.iter().chain(torn).copied().collect();
                    around(&corners)
                }
            };
            let on_it = |side: &Rect| side.contains(lies.min) && side.contains(lies.max);
            let side = PANELS.iter().position(on_it);
            let side = side.unwrap_or_else(|| panic!("{lies:?} is on neither side: {plate:#?}"));
            plate.cards_lie_in_their_holdings();
            for card in &plate.cards {
                let scale = [-1.0, 1.0].map(|off| (card.width + off) / full_width(card));
                scales.push((side, scale));
            }
        }
        let said: Vec<_> = plates.iter().map(|plate| &plate.words).collect();
        // A card on its face has no mark, and the sign between two alike lies over both.
        for back in self.areas_of(BACK) {
            let corners = [back.min, back.max];
            let on = plates.iter().find(|plate| {
                let holds = |corner| !plate.is_plain && inside(&plate.outline, corner).0;
                corners.into_iter().all(holds)
            });
            let on = on.unwrap_or_else(|| panic!("{back:?} is on no plate: {said:?}"));
            let others = on.cards.iter().map(|it| it.area);
            let mut others = others.chain(on.lines.iter().copied());
            let covers = others.find(|it| !back.intersect(*it).inflate(-0.5).is_empty());
            assert_eq!(covers, None, "{back:?} of {:?}", on.words);
            let side = SIDES.iter().position(|it| it.contains(back.center()));
            let scale = [-1.0, 1.0].map(|off| (back.width() + off) / 98.0);
            scales.push((side.expect("a side"), scale));
        }
        for side in 0..SIDES.len() {
            let on_it = scales.iter().filter(|it| it.0 == side).map(|it| it.1);
            let [least, most] = on_it.fold([2.0_f32 / 3.0, 1.0_f32], |[least, most], scale| {
                [least.max(scale[0]), most.min(scale[1])]
            });
            assert!(least <= most, "no one scale: {scales:?}, {said:?}");
        }
        assert_eq!(self.unreadable(), NOTHING_WRONG, "{said:?}");
    }
}

/// The rows of the order of hands on the boards of round 5, the strongest first.
fn row(place: usize) -> Rect {
    let top = 400.0 + 101.0 * place as f32;
    Rect::new(1176.0, top, 1896.0, top + 89.0)
}

/// Whether a place lies inside an outline, and how far it is from it.
fn inside(outline: &[Vec2], place: Vec2) -> (bool, f32) {
    let edges = outline.iter().zip(outline.iter().cycle().skip(1));
    let (mut is_inside, mut nearest) = (false, f32::MAX);
    for (&from, &to) in edges {
        let edge = to - from;
        let along = (place - from).dot(edge) / edge.length_squared().max(f32::MIN_POSITIVE);
        nearest = nearest.min(place.distance(from + along.clamp(0.0, 1.0) * edge));
        let crosses = from.x + edge.x * (place.y - from.y) / edge.y;
        is_inside ^= (from.y > place.y) != (to.y > place.y) && place.x < crosses;
    }
    (is_inside, nearest)
}

/// Whether two outlines go around some of the same paper. Two pieces can share an edge.
fn overlap(one: &[Vec2], other: &[Vec2]) -> bool {
    // Every edge in short steps, so that one edge across another is found as well.
    let lies_in = |one: &[Vec2], other: &[Vec2]| {
        let mut edges = one.iter().zip(one.iter().cycle().skip(1));
        edges.any(|(from, to)| {
            let steps = (from.distance(*to) / 4.0).ceil().max(1.0) as u16;
            let mut along = (0..steps).map(|step| f32::from(step) / f32::from(steps));
            along.any(
                |along| matches!(inside(other, from.lerp(*to, along)), (true, off) if off > 0.5),
            )
        })
    };
    lies_in(one, other) || lies_in(other, one)
}

/// Where a pointer ends, and the ends of its base.
#[derive(Clone, Copy, Debug)]
struct Pointer {
    tip: Vec2,
    base: [f32; 2],
}

/// Which of these pointers belongs to a panel with this outline. Its tip lies between the two sides, and its
/// base under the board, whose corners are round.
fn pointer(outline: &[Vec2], pointers: &[Vec<Vec2>]) -> Option<Pointer> {
    let on_it = |base: &Vec2| {
        let (is_inside, off) = inside(outline, *base);
        is_inside || off < 5.0
    };
    let of_it = pointers.iter().filter_map(|corners| {
        let [tip, one, other] = corners[..] else {
            panic!("{corners:?} is no pointer");
        };
        assert!(SIDES[0].max.x < tip.x && tip.x < SIDES[1].min.x, "{tip}");
        let base = [one.y.min(other.y), one.y.max(other.y)];
        [one, other]
            .iter()
            .all(on_it)
            .then_some(Pointer { tip, base })
    });
    let of_it: Vec<Pointer> = of_it.collect();
    assert!(of_it.len() < 2, "{of_it:?} on {outline:?}");
    of_it.first().copied()
}

/// The place of an outline, from its corner at the top left to the one at the bottom right.
fn around(outline: &[Vec2]) -> Rect {
    let corners = || outline.iter().copied();
    Rect::from_corners(
        corners().fold(Vec2::MAX, Vec2::min),
        corners().fold(Vec2::MIN, Vec2::max),
    )
}

impl Played {
    /// Fails unless every row of the order of hands has the plate and the disc of what `words/` says of it.
    /// Issue #216: a red plate and a disc with "!", a blue plate and one with a tick, or no plate and faint
    /// lettering, and on the owner's own row the gold line, with the "!" too. "The discs lie above the
    /// pointers." By round 7 a disc on a row has a radius of 25, with its middle 2 inside the left edge, and
    /// one in the key 17, with its middle at 363.
    #[track_caller]
    fn marks_every_row(&mut self) {
        let help = self.table().help();
        let marks = say::row_marks(help, &say::sides(help));
        let (order, own) = (
            help.order_of_hands.strongest_first,
            help.order_of_hands.current,
        );
        let pieces = self.pieces();
        let discs = [RED_DISC, GREEN_DISC].map(|name| self.areas_of(name));
        let faint = self.areas_of(FAINT);
        for (place, category) in order.into_iter().enumerate() {
            let row = row(place);
            let mark = marks.as_ref().map(|it| it.rows[&category]);
            let plate = match mark {
                _ if own == Some(category) => Some(Piece::GoldRow),
                Some(RowMark::CouldBeat) => Some(Piece::RedRow),
                Some(RowMark::Impossible) => None,
                _ => Some(Piece::Row),
            };
            let there = pieces.iter().find(|it| it.area == row);
            assert_eq!(there.map(|it| it.piece), plate, "{category:?}: {marks:?}");
            assert_eq!(faint.contains(&row), plate.is_none(), "{category:?}");
            let middle = Vec2::new(1178.0, row.center().y);
            let disc = Rect::from_center_half_size(middle, Vec2::splat(25.0));
            // Its edges lie on whole pixels.
            let is_there = |it: &Rect| {
                let off = (it.min - disc.min).abs().max((it.max - disc.max).abs());
                off.max_element() <= 1.0
            };
            let on_it = discs.each_ref().map(|discs| discs.iter().any(is_there));
            let expected = [RowMark::CouldBeat, RowMark::CouldNotBeat].map(|it| mark == Some(it));
            assert_eq!(on_it, expected, "{category:?}: {discs:?}");
        }

        assert_eq!(self.says("strongest first"), marks.is_none());
        let Some(marks) = marks else {
            assert_eq!(discs, [Vec::new(), Vec::new()]);
            return;
        };
        let of = |wanted| marks.rows.values().filter(|it| **it == wanted).count();
        let on_rows = [RowMark::CouldBeat, RowMark::CouldNotBeat].map(of);
        // One of each is in the key.
        assert_eq!(discs.each_ref().map(Vec::len), on_rows.map(|it| it + 1));
        let key = [marks.could_beat, marks.could_not_beat];
        for (said, discs) in key.into_iter().zip(&discs) {
            let words = self.place_of(said).unwrap_or_else(|| panic!("no {said:?}"));
            let explains = discs.iter().any(|it| {
                let beside = words.min.x - it.max.x;
                (it.center().y - 363.0).abs() < 1.0
                    && (it.width() - 34.0).abs() <= 1.0
                    && (0.0..15.0).contains(&beside)
            });
            assert!(explains, "{said:?} at {words:?}: {discs:?}");
        }
        let pointers = self.depths_of("pointer of a plate").into_iter().max();
        let red = self.depths_of(RED_DISC);
        // The first is in the key, which is drawn with the title.
        let mut on_rows = red.into_iter().skip(1);
        assert!(on_rows.all(|depth| Some(depth) > pointers), "{pointers:?}");
    }
}

/// The lane of the climb on the boards. Its star is 49 wide on each side of 1856.
const LANE: [f32; 2] = [1807.0, 1905.0];

impl Played {
    /// Fails unless "the climb goes from the owner's row to the row that the next card could reach, in a
    /// lane of its own that covers no words", or is not there where no card leads to a higher row. A card
    /// that could let a rival win with a hand in a still higher row tears the order open from that row down
    /// to where the owner would be, by the drawing that the owner chose on 28 December 2026.
    #[track_caller]
    fn climbs_to_where_the_next_card_leads(&mut self) {
        let help = self.table().help();
        let order = help.order_of_hands.strongest_first;
        let place = |of| order.iter().position(|it| *it == of).expect("a row");
        let now = help.order_of_hands.current.map(place);
        let [_, right] = say::sides(help);
        let gold = match right {
            Side::NextCard(plates) => plates.into_iter().find_map(|plate| match plate {
                Plate::Yours(example) => Some(example),
                _ => None,
            }),
            _ => None,
        };
        let leads_to = gold.as_ref().map(|it| place(it.makes));
        let but = gold
            .and_then(|it| it.but)
            .and_then(|it| it.makes)
            .map(place);
        let climbs = leads_to.filter(|to| Some(*to) < now);
        let torn = but.filter(|but| Some(*but) < leads_to);

        // "The row of the owner's hand has a gold line and its label."
        let pieces = self.pieces().into_iter();
        let gold = pieces.filter(|it| it.piece == Piece::GoldRow);
        let gold: Vec<Rect> = gold.map(|it| it.area).collect();
        assert_eq!(gold, now.map(row).into_iter().collect::<Vec<_>>());
        assert_eq!(self.says("your hand now"), now.is_some());
        if let Some(now) = now {
            assert_eq!(self.piece_under("your hand now"), Piece::GoldTag);
            let label = self.place_of("your hand now").expect("the label");
            assert!(
                (label.center().y - row(now).min.y).abs() < 10.0,
                "{label:?}"
            );
        }

        let words = self.lines_on(row(0).union(row(8)));
        assert_eq!(
            words.len(),
            18,
            "a name and a definition in each row: {words:?}"
        );
        let covers_no_words = |outline: &[Vec2]| {
            let place = around(outline);
            for (area, line) in &words {
                assert!(
                    place.intersect(*area).is_empty(),
                    "{place:?} covers {line:?} at {area:?}"
                );
            }
        };
        let (stars, dashed) = (self.outlines_of("star"), self.outlines_of("row to reach"));
        let chevrons = self.outlines_of("chevron");
        assert_eq!(
            (stars.len(), dashed.len()),
            (climbs.iter().count(), climbs.iter().count())
        );
        assert_eq!(chevrons.is_empty(), climbs.is_none());
        if let (Some(to), Some(now)) = (climbs, now) {
            let star = around(&stars[0]);
            assert_eq!(star.center(), Vec2::new(1856.0, row(to).center().y));
            assert_eq!(around(&dashed[0]), row(to).inflate(-6.0));
            covers_no_words(&stars[0]);
            let mut above = star.max.y;
            for chevron in &chevrons {
                let place = around(chevron);
                assert!(
                    place.min.x >= LANE[0] && place.max.x <= LANE[1],
                    "{place:?}"
                );
                assert!(
                    place.min.y > star.center().y && place.max.y < row(now).max.y,
                    "{place:?}"
                );
                assert!(place.max.y > above, "{place:?} hides one");
                above = place.max.y;
                covers_no_words(chevron);
            }
            let lowest = around(chevrons.last().expect("a chevron"));
            assert!(
                row(now).contains(lowest.center()),
                "{lowest:?} is not in row {now}"
            );
        }

        let tears = self.outlines_of("tear in the order");
        assert_eq!(tears.len(), torn.iter().count());
        assert_eq!(self.says("a rival, same card"), torn.is_some());
        if let (Some(from), Some(to)) = (torn, leads_to) {
            let tear = around(&tears[0]);
            let ends = [row(from).min.y, row(to).min.y - 6.0];
            assert_eq!([tear.min.y, tear.max.y], ends);
            assert!(tear.max.x <= 1896.0, "{tear:?} leaves the rows");
            covers_no_words(&tears[0]);
            // Its tag stands on the edge of its row, a little lower where the heading is above it.
            let tag = self.area_of("tag of the tear");
            let above = if from == 0 { 14.0 } else { 22.0 };
            assert_eq!(tag.min, Vec2::new(1162.0, row(from).min.y - above));
            covers_no_words(&[tag.min, tag.max]);
        }
    }

    /// Fails unless each panel "has the same base and reach, and ends beside the row of the hand that its
    /// panel names", and "no two panels, pointers or arms overlap, and all content stays inside its panel".
    /// On the boards a base is 72 long, and a pointer ends 6 before the rows. "No pointer is stretched": none
    /// ends more than 12 above or below its base. A torn piece points only at the row that its panel points
    /// at. By the owner's decision of 28 December 2026 it has no pointer where the rival's panel points at
    /// that row too and three have no room, which is so at the first row.
    #[track_caller]
    fn panels_point_and_keep_apart(&mut self) {
        let help = self.table().help();
        let order = help.order_of_hands.strongest_first;
        let sides = say::sides(help);
        let plates = sides.iter().flat_map(|side| match side {
            Side::CouldBeat { plates, .. } => &plates[..],
            Side::NextCard(plates) | Side::BoardCouldGive(plates) => &plates[..],
            _ => &[],
        });
        let examples = plates.map(|plate| match plate {
            Plate::Rival(example) | Plate::Yours(example) => Some(example.clone()),
            Plate::Plain(_) => None,
        });
        let examples: Vec<Option<Example>> = examples.collect();
        let shown = self.plates();
        assert_eq!(shown.len(), examples.len(), "{shown:#?}");
        let at_the_top = |plate: &Plate| match plate {
            Plate::Rival(example) | Plate::Yours(example) => example.makes == order[0],
            Plate::Plain(_) => false,
        };
        let pointers = self.outlines_of("pointer of a plate");
        let mut points_at_all = 0;
        let two_at_the_top = matches!(&sides[1], Side::NextCard(plates)
            if plates.iter().filter(|it| at_the_top(it)).count() == 2);
        let mut outlines: Vec<Vec<Vec2>> = Vec::new();
        for (plate, example) in shown.iter().zip(examples) {
            assert_eq!(plate.outline.is_empty(), example.is_none(), "{plate:#?}");
            let Some(example) = example else {
                continue;
            };
            let named = [
                Some(example.makes),
                example.but.as_ref().and_then(|it| it.makes),
            ];
            let points = |it: &Category| Some(*it) == named[0] && !two_at_the_top;
            let named = [named[0], named[1].filter(points)];
            let cards = plate.cards.iter().map(|it| it.area);
            let on_it = cards.chain(plate.lines.iter().copied()).collect();
            assert_eq!(plate.torn.is_some(), example.but.is_some(), "{plate:#?}");
            let pieces = [Some((plate.outline.clone(), on_it)), plate.torn.clone()];
            for ((outline, on_it), named) in pieces.into_iter().flatten().zip(named) {
                for it in on_it {
                    let others = [Vec2::new(it.min.x, it.max.y), Vec2::new(it.max.x, it.min.y)];
                    for corner in [it.min, it.max].into_iter().chain(others) {
                        let holds = inside(&outline, corner).0;
                        assert!(holds, "{corner} of {it:?} leaves {outline:?} of {plate:#?}");
                    }
                }
                let points = pointer(&outline, &pointers);
                points_at_all += points.iter().count();
                assert_eq!(
                    points.is_some(),
                    named.is_some(),
                    "{outline:?} of {plate:#?}"
                );
                if let (Some(Pointer { tip, base }), Some(named)) = (points, named) {
                    let place = order.iter().position(|it| *it == named).expect("a row");
                    let row = row(place);
                    let beside = tip.x == row.min.x - 6.0 || tip.x == row.max.x + 6.0;
                    let beside = beside && (row.min.y..=row.max.y).contains(&tip.y);
                    assert!(beside, "{tip} is not at {named:?}, {row:?}: {plate:#?}");
                    let long = base[1] - base[0];
                    assert!((long - 72.0).abs() < 0.1, "{base:?} of {plate:#?}");
                    let leans = (base[0] - tip.y).max(tip.y - base[1]);
                    assert!(leans < 12.1, "{leans} beyond {base:?}: {plate:#?}");
                }
                let meets = outlines.iter().find(|it| overlap(it, &outline));
                assert!(meets.is_none(), "{outline:?} lies on {meets:?}");
                outlines.push(outline);
            }
        }
        assert_eq!(points_at_all, pointers.len(), "{pointers:?}");
        // What of each shows beside its board.
        let shows = |points: &Vec<Vec2>| {
            let [left, right] = SIDES;
            let edge = match points[1].x < left.max.x {
                true => left.max.x,
                false => right.min.x,
            };
            let along = (edge - points[0].x) / (points[1].x - points[0].x);
            let ends = [1, 2].map(|end: usize| points[0].lerp(points[end], along));
            vec![points[0], ends[0], ends[1]]
        };
        let whole = pointers.iter();
        let pointers: Vec<Vec<Vec2>> = whole.clone().map(shows).collect();
        for (place, (points, whole)) in pointers.iter().zip(whole).enumerate() {
            let own =
                |outline: &&Vec<Vec2>| pointer(outline, std::slice::from_ref(whole)).is_some();
            let mut others = outlines.iter().filter(|it| !own(it));
            let on_another = others.find(|it| overlap(it, points));
            assert!(on_another.is_none(), "{points:?} lies on {on_another:?}");
            let on_another = pointers[..place].iter().find(|it| overlap(it, points));
            assert!(on_another.is_none(), "{points:?} lies on {on_another:?}");
        }
    }
}

/// The name of the hand on a plate, or all that a plain one says. Only names begin with a capital: whose the
/// hand is, the words over a way and the reason do not.
fn name_of(plate: &LaidPlate) -> String {
    let mut words = plate.words.iter();
    let name = words.find(|it| it.starts_with(char::is_uppercase));
    name.expect("a name").clone()
}

/// How wide a card or a tile of this form is on a plate with room, in a still of the table.
fn full_width(card: &LaidCard) -> f32 {
    match card.form {
        "card on a plate" | TO_COME => 98.0,
        "tile on a plate" => 65.0,
        "large tile on a plate" => 78.0,
        other => panic!("{other}"),
    }
}

/// A hand of the owner's with these cards and this board, which nobody else has a card of. Everyone
/// checks or calls.
fn up_against(own: &str, board: &str) -> Played {
    let suits = "\u{2663}\u{2666}\u{2665}\u{2660}";
    let deck = "23456789TJQKA".chars();
    let deck = deck.flat_map(|rank| suits.chars().map(move |suit| format!("{rank}{suit}")));
    let unused = deck.filter(|card| !own.contains(card) && !board.contains(card));
    let unused: Vec<String> = unused.collect();
    let [b, c, d] = [0, 2, 4].map(|place| unused[place..place + 2].join(" "));
    dealt(cards([own, &b, &c, &d], board), slowly)
}

/// Help on such a hand once so many cards of its board lie open.
fn help_on(own: &str, board: &str, cards: usize) -> Played {
    let mut hand = up_against(own, board);
    while hand.table().view().board.len() < cards {
        hand.goes_on(calls);
    }
    hand.opens_help();
    hand
}

/// The hands of the boards of issue #135: an easy one, one with long examples, the river, and a row far from its panel.
const WORKED: [(&str, &str, usize); 4] = [
    ("A♣ 9♦", "A♥ J♠ 6♣ K♦ 4♠", 4),
    ("T♠ 3♠", "T♦ 8♠ 2♠ K♥ 5♦", 3),
    ("A♣ 9♦", "A♥ J♠ 6♣ K♦ 4♠", 5),
    ("8♦ 9♦", "8♠ A♥ 3♣ A♦ K♣", 4),
];

/// The owner calls up to their first decision on the flop.
fn to_the_flop(hand: &mut Played) {
    while hand.table().view().board.is_empty() || hand.table().choices().is_none() {
        hand.goes_on(calls);
    }
}

/// Issue #133: each example "says that this is a rival's hand, draws every holding that makes it, names
/// the made hand and gives the reason". On the key's flop two aces, jacks or sixes make three of a kind,
/// and an ace with a king, a queen or a ten beats A's pair. Beside them are the plates of issue #134.
#[test]
fn every_example_is_on_the_sheet_when_it_opens() {
    let mut hand = known(slowly);
    to_the_flop(&mut hand);
    hand.opens_help();
    assert_eq!(hand.headings(), [BEATS_YOU, NEXT_CARD]);
    let shown = hand.plates();
    let [three, aces, next @ ..] = &shown[..] else {
        panic!("two plates on the left: {shown:#?}");
    };
    let marks = |plate: &LaidPlate| plate.cards.iter().map(|it| it.mark.clone()).collect();
    let (on_three, on_aces): (Vec<String>, Vec<String>) = (marks(three), marks(aces));
    assert_eq!(on_three, ["A", "A", "J", "J", "6", "6"]);
    assert_eq!(on_aces, ["A", "K", "A", "Q", "A", "10"]);
    assert!(three.area.min.y < aces.area.min.y, "the stronger is on top");
    assert!(
        next.iter()
            .all(|plate| SIDES[1].contains(plate.area.center()))
    );

    let sides = say::sides(hand.table().help());
    let [Side::CouldBeat { plates: now, .. }, Side::NextCard(to_come)] = &sides else {
        panic!("{sides:?}");
    };
    let words: Vec<_> = shown.iter().map(without_signs).collect();
    let said: Vec<_> = now.iter().chain(to_come).map(all_of).collect();
    assert_eq!(words, said);
    hand.plates_hold_everything();
}

/// Issue #134: "A suit that doesn't count is struck." Issue #189: "A card still to come has a dashed blue
/// edge", and a rival's cards beside it have none. 10♠3♠ on 10♦8♠2♠ has any spade on a gold plate, and below it any nine but
/// the spade with a queen and a jack.
#[test]
fn the_next_card_stands_apart_from_the_cards_of_a_rival() {
    let mut hand = up_against("T♠ 3♠", "T♦ 8♠ 2♠ K♥ 5♦");
    to_the_flop(&mut hand);
    hand.opens_help();
    let shown = hand.plates();
    let [.., yours, rivals] = &shown[..] else {
        panic!("two plates on the right: {shown:#?}");
    };
    assert!(yours.is_yours && !rivals.is_yours);
    let cards = |plate: &LaidPlate| -> Vec<(String, &str)> {
        let cards = plate.cards.iter();
        cards.map(|it| (it.mark.clone(), it.form)).collect()
    };
    let there = |mark: &str, form| (mark.to_owned(), form);
    assert_eq!(cards(yours), [there("any", TO_COME)]);
    let card = "card on a plate";
    let beside = [there("9", TO_COME), there("Q", card), there("J", card)];
    assert_eq!(cards(rivals), beside);
    let [to_come, holding @ ..] = &rivals.cards[..] else {
        panic!("{rivals:#?}");
    };
    assert_eq!(rivals.holdings(), ["9", "Q J"]);
    let plus = rivals.signs("+")[0];
    assert!(to_come.area.max.x <= plus.min.x, "{rivals:#?}");
    assert!(holding.iter().all(|it| plus.max.x <= it.area.min.x));
    let dashed = hand.areas_of("edge of a card to come");
    // All around it, and nowhere further than 9 from it.
    let has_it = |card: &LaidCard| {
        let around = |it: &&Rect| {
            let apart = [card.area.min - it.min, it.max - card.area.max];
            let mut apart = apart.iter().flat_map(|it| [it.x, it.y]);
            apart.all(|it| (5.0..=10.0).contains(&it))
        };
        dashed.iter().filter(around).count() == 1
    };
    let all = shown.iter().flat_map(|it| &it.cards);
    let to_come = all.clone().filter(|it| it.form == TO_COME).count();
    assert_eq!((to_come, dashed.len()), (2, 2));
    assert!(
        all.clone().all(|it| has_it(it) == (it.form == TO_COME)),
        "{dashed:?}: {shown:#?}"
    );
    assert_eq!(hand.how_many("a suit that does not count"), 1);
    hand.plates_hold_everything();
}

/// "Before the flop a gold plate on the left shows the pair that either card could make, [...] one on the
/// right shows a flush for two cards of one suit [...]. No row is marked."
#[test]
fn before_the_flop_the_board_could_give_you_a_pair_or_a_flush() {
    let mut hand = up_against("Q♥ 6♥", "T♦ 8♠ 2♠ K♥ 5♦");
    while hand.table().help().private_cards.is_none() {
        hand.goes_on(calls);
    }
    hand.opens_help();
    let shown = hand.plates();
    let marks = |plate: &LaidPlate| -> Vec<String> {
        assert!(plate.is_yours && plate.cards.iter().all(|it| it.form == TO_COME));
        plate.cards.iter().map(|it| it.mark.clone()).collect()
    };
    let [pair, flush] = &shown[..] else {
        panic!("one plate on each side: {shown:#?}");
    };
    fills_a_side(pair);
    fills_a_side(flush);
    assert_eq!(marks(pair), ["Q", "6"]);
    assert_eq!(marks(flush), ["any"; 3]);
    let said = say::sides(hand.table().help()).map(|side| match side {
        Side::BoardCouldGive(plates) => all_of(&plates[0]),
        other => panic!("{other:?}"),
    });
    assert_eq!([pair, flush].map(without_signs), said);
    assert_eq!((pair.signs("or").len(), flush.signs("or").len()), (1, 0));
    assert!(!hand.says("your hand now"));
    hand.plates_hold_everything();
}

/// "On the river the four are read across", "one example on a side fills it", and "a side with none has
/// a plain [...] plate with one true sentence". After a fold the heading speaks of the owner's cards.
/// Three kinds beat A's pair of aces on the key's flop. Nothing beats A♠ K♠ on Q♠ J♠ T♠, now or later.
#[test]
fn both_sides_fill_with_what_beats_you_once_no_card_can_change_it() {
    let names = |hand: &mut Played| -> Vec<String> {
        let plates = hand.plates().into_iter();
        plates.map(|plate| name_of(&plate)).collect()
    };
    let mut hand = help_on("A♣ 9♦", "A♥ J♠ 6♣ K♦ 4♠", 5);
    assert_eq!(hand.headings(), [BEATS_YOU; 2]);
    let left = ["Ace-high straight", "Two pair"];
    let right = ["Three of a kind", "Pair of aces, like yours"];
    assert_eq!(names(&mut hand), [left, right].concat());
    hand.plates_hold_everything();

    let mut hand = known(slowly);
    to_the_flop(&mut hand);
    hand.act(Action::Fold);
    hand.opens_help();
    assert_eq!(hand.headings(), [BEATS_YOUR_CARDS; 2]);
    let three = ["Three of a kind", "Pair of aces, like yours", "Two pair"];
    assert_eq!(names(&mut hand), three);
    fills_a_side(&hand.plates().pop().expect("a plate on the right"));
    hand.plates_hold_everything();

    let mut hand = up_against("A♠ K♠", "Q♠ J♠ T♠ 2♦ 3♦");
    to_the_flop(&mut hand);
    hand.opens_help();
    let nothing = "Nothing that a rival could hold would beat you now.";
    let no_next = "No next card would improve your hand or let another rival win.";
    assert_eq!(names(&mut hand), [nothing, no_next]);
    for (plate, side) in hand.plates().iter().zip(SIDES) {
        assert!(plate.is_plain && plate.area == side);
    }
    hand.plates_hold_everything();
}

/// Fails unless a panel goes from the top of its side to the foot, which on the boards lie at 398 and 1300.
#[track_caller]
fn fills_a_side(plate: &LaidPlate) {
    let heights = || plate.outline.iter().map(|corner| corner.y);
    let (top, foot) = (
        heights().fold(f32::MAX, f32::min),
        heights().fold(0.0, f32::max),
    );
    assert_eq!((top, foot), (398.0, 1300.0), "{plate:#?}");
}

/// Issue #135: "Every pointer has the same base and reach, and ends beside the row of the hand that its
/// panel names." The middle of a row lies at 444.5 and then every 101, and two at one row end 21 above it
/// and below it. The torn piece's comes last. On the far row the rival's hand stands on top, as answer 7 of
/// #131 has it, and on the board the owner's does.
#[test]
fn the_worked_hands_point_at_their_rows() {
    let heights = [
        vec![848.5, 1151.5, 848.5, 949.5],
        vec![949.5, 1151.5, 726.5, 848.5, 768.5],
        vec![848.5, 1050.5, 949.5, 1151.5],
        vec![545.5, 1050.5, 625.5, 667.5],
    ];
    for ((own, board, cards), heights) in WORKED.into_iter().zip(heights) {
        let mut hand = help_on(own, board, cards);
        let plates = hand.plates();
        let panels = plates.iter().map(|plate| &plate.outline);
        let torn = plates
            .iter()
            .filter_map(|plate| plate.torn.as_ref())
            .map(|it| &it.0);
        let pointers = hand.outlines_of("pointer of a plate");
        let tips = panels
            .chain(torn)
            .map(|outline| pointer(outline, &pointers).expect("a pointer").tip.y);
        assert_eq!(tips.collect::<Vec<_>>(), heights, "{own} on {board}");
        hand.plates_hold_everything();
    }
}

/// Issue #189: "A rival's panels are plum and the owner's gold". Round 5 draws the plum of a rival's panel
/// and of a "but" exactly as wide as the gold: from 1956 to 2571 on the right side.
#[test]
fn plum_and_gold_end_at_one_line() {
    let (own, board, cards) = WORKED[1];
    let mut hand = help_on(own, board, cards);
    // The lighter shade is at the top.
    let gold = [(0xc8, 0x90, 0x2f), (0xb0, 0x7a, 0x24)];
    let gold = gold.map(|(red, green, blue)| Color::srgb_u8(red, green, blue));
    let yours = hand.paints_of("a hand of yours");
    assert!(yours.iter().all(|it| it.piece.is_none() && it.fill == gold));
    for name in ["a rival's hand", "but on a plate"] {
        let paints = hand.paints_of(name);
        let is_plum = |it: &Paint| it.piece == Some(Piece::PlumButton);
        assert!(paints.iter().all(is_plum), "{name}");
    }
    for name in ["a hand of yours", "a rival's hand", "but on a plate"] {
        let areas = hand.areas_of(name);
        let area = areas.iter().find(|it| it.min.x > 1900.0);
        let area = area.unwrap_or_else(|| panic!("{name} on the right"));
        // The box of a panel is up to two pixels larger, for its edges to end softly in.
        let (left, right) = (area.min.x - 1956.0, area.max.x - 2571.0);
        assert!(
            (-2.0..=0.0).contains(&left),
            "{name} begins at {}",
            area.min.x
        );
        assert!(
            (0.0..=2.0).contains(&right),
            "{name} ends at {}",
            area.max.x
        );
    }
}

/// "No pointer is stretched." A rival's panel, the owner's and the "but" on that can all name one row. By the
/// owner's decision of 28 December 2026 the "but" has no pointer there where three would not fit, as at the
/// first row. On 4♥ 5♥ 6♥ the seven of hearts makes the owner's straight flush of 2♥ 3♥ a higher one, and a
/// rival with the eight has one that is higher still. The side begins level with that row, so for two that lean no more than 12
/// they end 6.5 lower than at others. At four of a kind, the next row, three fit.
#[test]
fn a_but_has_no_pointer_where_three_would_be_stretched() {
    let (first, second) = (Category::StraightFlush, Category::FourOfAKind);
    let hands = [
        ("2♥ 3♥", "4♥ 5♥ 6♥ Q♠ 8♣", 3, first, vec![430.0, 472.0]),
        ("7♥ 9♥", "T♥ J♥ 4♣ 8♥ 8♠", 4, first, vec![430.0, 472.0]),
        (
            "J♣ J♦",
            "K♠ K♦ 4♦ K♥ Q♣",
            4,
            second,
            vec![511.5, 545.5, 579.5],
        ),
    ];
    for (own, board, cards, makes, heights) in hands {
        let mut hand = help_on(own, board, cards);
        let [_, right] = say::sides(hand.table().help());
        let Side::NextCard(plates) = &right else {
            panic!("{right:?}");
        };
        let [Plate::Rival(rivals), Plate::Yours(yours)] = &plates[..] else {
            panic!("{plates:?}");
        };
        let but = yours.but.as_ref().and_then(|it| it.makes);
        assert_eq!(
            [Some(rivals.makes), Some(yours.makes), but],
            [Some(makes); 3]
        );
        assert!(!hand.says("a rival, same card"), "{own} on {board}");
        let shown = hand.plates();
        let on_the_right = shown
            .iter()
            .filter(|plate| SIDES[1].contains(plate.area.center()));
        let outlines = on_the_right.flat_map(|plate| {
            let torn = plate.torn.iter().map(|it| &it.0);
            [&plate.outline].into_iter().chain(torn)
        });
        let outlines: Vec<_> = outlines.collect();
        assert_eq!(outlines.len(), 3, "{own} on {board}");
        let pointers = hand.outlines_of("pointer of a plate");
        let tips = outlines
            .into_iter()
            .filter_map(|it| pointer(it, &pointers))
            .map(|it| it.tip.y);
        assert_eq!(tips.collect::<Vec<_>>(), heights, "{own} on {board}");
        hand.plates_hold_everything();
    }
}

/// "Otherwise an arm goes to the row." Of the worked hands the last has a row that is so far from its panel, as
/// on the boards of round 3, and the second has too little room below its row, as on those of round 10.
#[test]
fn a_panel_far_from_its_row_has_an_arm() {
    for ((own, board, cards), beside_an_arm) in WORKED.into_iter().zip([0, 2, 0, 2]) {
        let mut hand = help_on(own, board, cards);
        let plates = hand.plates();
        // An arm is 46 wide, and lies at the edge by the order of hands.
        let arms = plates.iter().filter(|plate| {
            let from_the_edge = |it: &Vec2| (1112.0 - it.x).max(it.x - 1960.0);
            let mut corners = plate.outline.iter().map(from_the_edge);
            corners.any(|it| (40.0..70.0).contains(&it))
        });
        assert_eq!(arms.count(), beside_an_arm, "{own} on {board}");
    }
}

/// Issue #189: "The same visible facts give the same Help, whatever the concealed cards are." The rivals
/// hold other cards here, and everybody calls. It holds until they are shown.
#[test]
fn help_is_the_same_whatever_the_rivals_hold() {
    let board = "J♠ 8♠ 6♣ K♦ 4♠";
    let mut hands = [
        ["A♣ 9♦", "2♥ 3♦", "7♣ T♦", "5♥ 9♣"],
        ["A♣ 9♦", "A♠ Q♠", "J♥ J♦", "K♣ K♥"],
    ]
    .map(|dealt_to| dealt(cards(dealt_to, board), slowly));
    let mut compared = 0;
    let is_covered = |hand: &Played| {
        let mut members = hand.table().view().members.values();
        members.all(|it| it.revealed_cards.is_none())
    };
    while is_covered(&hands[0]) {
        let seen = hands.each_mut().map(|hand| {
            hand.opens_help();
            let seen = (hand.headings(), hand.told(), hand.plates(), hand.words());
            hand.presses(Press::CloseHelp);
            hand.goes_on(calls);
            seen
        });
        assert_eq!(seen[0], seen[1]);
        compared += usize::from(!seen[0].2.is_empty());
    }
    assert!(compared > 10, "{compared}");
}

/// Issue #271: "Three or more single cards that are each enough are tiles with or between them." Two are whole
/// cards, and never lie on each other as the two of one holding do. On 4♣ 3♦ 6♥ 5♥ a seven or a two makes
/// five in a row by itself. Two queens on Q♠ Q♦ 8♥ need only a third.
#[test]
fn cards_that_each_do_it_alone_are_not_drawn_as_one_holding() {
    let looks = |own: &str, board: &str, cards: usize, name: &str| {
        let plate = panel_of(own, board, cards, name);
        let on_it = plate.cards.iter();
        let looks: Vec<(String, &str)> = on_it.map(|it| (it.mark.clone(), it.form)).collect();
        assert!(plate.cards.iter().all(|it| it.turned == 0.0), "{plate:#?}");
        assert_eq!(plate.signs("or").len(), looks.len() - 1);
        looks
    };
    let card = |mark: &str| (mark.to_owned(), "card on a plate");
    let tile = |mark: &str| (mark.to_owned(), "large tile on a plate");
    let straight = looks("5♦ 6♠", "4♣ 3♦ 6♥ 5♥ J♠", 4, "Straight");
    assert_eq!(straight, [card("7"), card("2")]);
    let queens = looks("A♣ K♦", "Q♠ Q♦ 8♥ 2♣ 3♣", 5, "At least three queens");
    assert_eq!(queens, [card("Q")]);
    let higher = looks("5♠ 6♥", "7♦ 7♠ 8♠ 2♣ 2♦", 3, "At least your pair of sevens");
    assert_eq!(higher, ["A", "K", "Q", "J", "10", "9"].map(tile));
}

/// A panel of Help on the owner's two cards and so many of the board's.
#[track_caller]
fn panel_of(own: &str, board: &str, cards: usize, name: &str) -> LaidPlate {
    let mut hand = help_on(own, board, cards);
    hand.plates_hold_everything();
    let mut plates = hand.plates().into_iter();
    let plate = plates.find(|it| name_of(it) == name);
    plate.unwrap_or_else(|| panic!("no {name:?} on {own}, {board}"))
}

/// Issue #271, "Hands to check": what lies together on each panel, and in which lines. An "or" stands between
/// any two, and a sentence only where it compares with the owner's cards.
#[test]
fn two_cards_that_belong_together_lie_on_each_other() {
    let turn = ("J♦ 4♠", "4♥ K♠ 9♠ 4♦ 6♣");
    let long_list = ("T♠ 3♠", "T♦ 8♠ 2♠ K♥ 5♦");
    let nine = ("3♦ 5♦", "5♥ T♦ 3♥ 8♣ K♥");
    let five_pairs = ("A♥ 7♦", "2♥ T♠ K♥ 9♦ Q♥");
    let without_room = ("9♣ 3♦", "2♥ 5♦ 9♥ K♠ 7♣");
    let (cards, tiles) = ("card on a plate", "tile on a plate");
    let panels = [
        (turn, 4, "Full house", cards, "K K, K 4 / 9 9, 9 4"),
        (turn, 4, "Three fours, like yours", cards, "A 4, Q 4"),
        (
            turn,
            5,
            "Full house",
            cards,
            "K K, K 4 / 9 9, 9 4 / 6 6, 6 4",
        ),
        (long_list, 3, "Three of a kind", cards, "10 10, 8 8, 2 2"),
        (
            nine,
            5,
            "Three of a kind",
            cards,
            "K K, 10 10, 8 8 / 5 5, 3 3",
        ),
        (
            five_pairs,
            5,
            "Three of a kind",
            tiles,
            "K K, Q Q, 10 10 / 9 9, 2 2",
        ),
        (without_room, 3, "Three of a kind", cards, "9 9, 5 5, 2 2"),
        (
            nine,
            5,
            "At least two pair",
            tiles,
            "K 10, K 8, K 5 / K 3, 10 8, 10 5 / 10 3, 8 5, 8 3",
        ),
    ];
    for ((own, board), open, name, form, lines) in panels {
        let plate = panel_of(own, board, open, name);
        assert!(plate.cards.iter().all(|it| it.form == form), "{plate:#?}");
        let there = plate.lines_of_holdings().into_iter();
        let there: Vec<String> = there.map(|line| line.join(", ")).collect();
        assert_eq!(there.join(" / "), lines, "{own} on {board}");
        assert_eq!(plate.signs("or").len() + 1, plate.holdings().len());
        let compares = ["Three fours, like yours", "At least two pair"].contains(&name);
        assert_eq!(without_signs(&plate).len() > 2, compares, "{plate:#?}");
    }
}

/// Issue #271: "The panels for the next card follow the same rules." A heart to come makes a flush that beats A's
/// for an ace, a king or a queen with any other heart. Three have no room in one line beside the card to come.
#[test]
fn a_rivals_two_cards_lie_on_each_other_beside_a_card_to_come_too() {
    let plate = panel_of("J♥ 9♥", "J♣ 9♠ 5♥ 2♥ 3♣", 4, "At least a flush");
    let [to_come, holdings @ ..] = &plate.cards[..] else {
        panic!("{plate:#?}");
    };
    assert_eq!(to_come.form, TO_COME);
    assert!(holdings.iter().all(|it| it.form == "card on a plate"));
    let lines = [vec!["any"], vec!["A any", "K any"], vec!["Q any"]];
    assert_eq!(plate.lines_of_holdings(), lines);
    assert_eq!((plate.signs("+").len(), plate.signs("or").len()), (1, 2));
}

/// Issue #271: "One card with any of a long list is that card, a plus, and the others as tiles with or between
/// them", and "each row still holds just the cards that it speaks of". On the second hand eight cards beat one
/// of the owner's and have no room in one row, so they take two.
#[test]
fn a_card_that_goes_with_many_stands_before_them() {
    let panels = [
        (
            ("T♠ 3♠", "T♦ 8♠ 2♠ K♥ 5♦"),
            "Pair of tens, like yours",
            "A K Q J 9 / 7 6 5 4",
        ),
        (
            ("9♣ 3♦", "2♥ 5♦ 9♥ K♠ 7♣"),
            "Pair of nines, like yours",
            "A K Q J / 10 8 7 6 / 4",
        ),
        (
            ("7♦ 5♣", "7♠ 3♥ A♠ Q♦ 2♣"),
            "Pair of sevens, like yours",
            "K Q J 10 / 9 8 6",
        ),
    ];
    for ((own, board), name, lines) in panels {
        let plate = panel_of(own, board, 3, name);
        let is_card = |it: &&LaidCard| it.form == "card on a plate";
        let (cards, tiles): (Vec<&LaidCard>, Vec<&LaidCard>) =
            plate.cards.iter().partition(is_card);
        let [shared] = cards[..] else {
            panic!("one card before them: {plate:#?}");
        };
        let plus = plate.signs("+")[0];
        assert!(shared.area.max.x <= plus.min.x, "{plate:#?}");
        assert!(tiles.iter().all(|it| plus.max.x <= it.area.min.x));
        let there = plate.lines_of_holdings().into_iter();
        let mut there: Vec<String> = there.map(|line| line.join(" ")).collect();
        // The card that they all go with has a middle of its own.
        there.retain(|it| *it != shared.mark);
        assert_eq!(there.join(" / "), lines, "{own} on {board}");
        assert_eq!(plate.signs("or").len() + 1, tiles.len());
    }
}

/// Issue #216: "Where one card is enough and two alike are too, the two ways stand side by side with or between
/// them", and the pairs that all beat the owner are "two card backs joined by an equals sign, under any
/// pair". On the first hand the lowest pair that does is a pair of tens, so its cards show their ranks.
#[test]
fn two_ways_to_one_hand_stand_side_by_side() {
    let hands = [
        (
            ("8♦ 4♠", "8♣ Q♥ A♦ 9♣ 2♥"),
            "a pair, 10s or higher",
            vec!["A", "Q", "9", "10", "10"],
            3,
        ),
        (
            ("K♥ Q♦", "A♣ T♣ 6♣ 5♦ 3♠"),
            "any pair",
            vec!["A", "10", "6", "5", "3"],
            5,
        ),
    ];
    for ((own, board), says, marks, singles) in hands {
        let mut hand = help_on(own, board, 5);
        let plates = hand.plates();
        let plate = plates
            .iter()
            .find(|it| it.words[..].contains(&says.to_owned()));
        let plate = plate.unwrap_or_else(|| panic!("no {says:?}: {plates:#?}"));
        for words in ["one of these", "or", "At least a pair"] {
            assert!(plate.words.iter().any(|it| it == words), "{plate:#?}");
        }
        let on_it: Vec<&str> = plate.cards.iter().map(|it| &*it.mark).collect();
        assert_eq!(on_it, marks);
        let is_tile = |it: &&LaidCard| it.form == "tile on a plate";
        assert_eq!(plate.cards.iter().filter(is_tile).count(), singles);

        let whole = plate.cards.iter().filter(|it| !is_tile(it));
        let mut two: Vec<Rect> = whole.map(|it| it.area).collect();
        two.extend(hand.areas_of(BACK));
        two.sort_by(|one, other| one.min.x.total_cmp(&other.min.x));
        let [one, other] = two[..] else {
            panic!("two cards: {two:?}");
        };
        assert_eq!(hand.how_many(EQUALS), 1);
        let sign = hand.area_of(EQUALS);
        let between = 0.5 * (one.max.x + other.min.x);
        assert!(
            (sign.center().x - between).abs() <= 1.0,
            "{sign:?}: {two:?}"
        );
        assert!(one.contains(sign.center() - Vec2::X * 20.0));
        assert!(other.contains(sign.center() + Vec2::X * 20.0));
        let mut lines = plate.lines.iter().zip(&plate.words);
        let (or, _) = lines.find(|(_, words)| *words == "or").expect("the or");
        let mut tiles = plate.cards.iter().filter(is_tile);
        assert!(tiles.all(|it| it.area.max.x < or.min.x) && or.max.x < one.min.x);
        hand.plates_hold_everything();
    }
}

/// "Nothing leaves its plate", on the hands with the most lines, the most pairs, the longest line of
/// tiles and the longest names that 6,000 random deals had. In the first a line is too wide for its plate,
/// and in the second two lines beat one card. The last seven have the most lines and the most tiles beside
/// a next card.
#[test]
fn the_fullest_plates_hold_everything() {
    let hands = [
        ("5♣ 3♠", "2♥ 6♦ 5♥ K♠ J♣"),
        ("8♣ 2♦", "5♠ 4♥ 3♦ 4♣ J♠"),
        ("2♦ 3♦", "5♦ 3♠ 5♣ 9♥ K♣"),
        ("2♣ 7♣", "5♥ 7♦ 7♥ K♠ J♦"),
        ("A♠ 3♠", "7♣ T♠ Q♦ 2♥ 5♥"),
        ("6♠ 9♦", "3♥ 8♥ 3♦ 8♦ 2♠"),
        ("5♣ 2♣", "6♠ K♦ 2♥ A♣ 5♦"),
        ("7♥ 8♠", "T♥ 8♣ 5♥ 9♣ 7♦"),
        ("Q♦ 2♠", "A♥ 3♠ 3♥ 9♣ 7♦"),
        ("K♥ Q♣", "9♦ A♥ 9♠ 2♣ 5♦"),
        ("2♥ 4♣", "T♦ T♠ T♣ 8♥ J♠"),
        ("Q♥ K♣", "A♦ 9♦ 2♥ 7♣ 4♠"),
        ("K♥ 4♠", "8♥ 3♦ A♥ J♦ 2♣"),
        ("2♣ 4♥", "9♥ 9♠ K♦ 7♣ J♦"),
        ("4♦ 2♥", "9♠ 7♥ A♣ J♦ Q♠"),
        ("4♦ 2♦", "T♣ A♥ 7♠ J♠ 8♥"),
        ("6♥ 2♠", "A♣ J♦ 9♦ 4♠ T♥"),
        ("3♣ 3♠", "8♦ 8♥ 3♥ 8♠ 8♣"),
        ("8♥ 7♣", "6♦ 5♥ 4♠ J♣ J♦"),
        ("Q♥ 7♥", "T♥ 2♥ 8♥ 3♣ K♦"),
        ("8♣ 6♦", "7♦ J♦ T♦ 2♠ 3♣"),
        ("6♠ J♠", "9♣ 9♠ K♣ K♠ 2♦"),
        ("5♠ 7♣", "8♣ 3♣ A♣ 2♠ K♦"),
        ("5♠ 9♥", "Q♥ K♥ 9♠ T♥ 2♦"),
        ("4♦ 8♠", "K♠ 5♦ 7♦ 3♦ J♣"),
        ("8♣ T♥", "K♦ K♥ K♣ 8♠ 2♦"),
        ("Q♦ 8♦", "Q♠ 7♠ 7♦ 7♣ 2♥"),
        // Issue #216, "Hands to check".
        ("T♦ 4♦", "4♣ J♦ 7♠ J♣ Q♥"),
        ("8♦ 4♠", "8♣ Q♥ A♦ 9♣ 2♥"),
        ("K♥ Q♦", "A♣ T♣ 6♣ 5♦ 3♠"),
        ("K♠ 6♠", "8♥ J♥ A♠ 2♦ 2♣"),
        // Three ways, and the most single cards and pairs beside each other.
        ("Q♦ T♠", "Q♣ 2♦ 6♦ 2♥ K♠"),
        ("6♥ 5♠", "5♥ 3♣ Q♦ 4♦ 3♥"),
        ("2♣ 3♥", "3♦ 3♣ J♠ 4♥ 4♠"),
        ("7♥ 9♠", "T♠ T♥ Q♣ T♦ 9♥"),
        ("8♠ T♠", "9♥ 9♣ 6♦ 2♠ 9♦"),
        ("7♦ 4♦", "3♦ 2♠ 2♣ 5♥ 7♠"),
        ("6♥ A♣", "5♥ 2♠ 6♠ 2♦ K♣"),
        // Issue #271, "Hands to check".
        ("J♦ 4♠", "4♥ K♠ 9♠ 4♦ 6♣"),
        ("A♥ 7♦", "2♥ T♠ K♥ 9♦ Q♥"),
        ("2♦ 6♥", "7♠ 9♥ A♠ 5♣ T♣"),
        ("9♣ 3♦", "2♥ 5♦ 9♥ K♠ 7♣"),
    ];
    for (own, board) in hands {
        up_against(own, board).looks_at_every_board(true);
    }
}

/// The same for shuffled hands, of which the owner plays every other one to its end.
#[test]
fn the_plates_of_many_shuffled_hands_hold_everything() {
    let mut evening = Played::evening(shuffled(200, slowly));
    for hand in 1..=72_u32 {
        evening.looks_at_every_board(hand.is_multiple_of(2));
        evening.play_to_the_end(calls);
        while evening.table().live_view().moment.hand == hand {
            evening.plays_on();
        }
        // The table that has just come up takes no press yet.
        evening.later(SECOND / 2);
    }
}

/// The table of moments, on a hand that the owner plays up to the showdown, where another page takes over. The five
/// cards and the row of the owner's hand come with the flop.
#[test]
fn the_sheet_follows_the_hand() {
    let mut hand = known(slowly);
    let mut moments: Vec<(Vec<String>, usize, bool)> = Vec::new();
    while hand.table().help().outcome.is_none() {
        hand.opens_help();
        let cards = hand.cards_in_help().len();
        moments.push((hand.headings(), cards, hand.says("your hand now")));
        assert!(hand.says("none of these: the highest cards"));
        hand.marks_every_row();
        assert_eq!(hand.unreadable(), NOTHING_WRONG);
        hand.presses(Press::CloseHelp);
        hand.goes_on(calls);
    }
    moments.dedup();
    let there = |headings: &[&str], cards, row| {
        let headings = headings.iter().map(|&it| it.to_owned()).collect();
        (headings, cards, row)
    };
    assert_eq!(
        moments,
        [
            there(&[], 0, false),
            there(&[THE_BOARD; 2], 2, false),
            there(&[BEATS_YOU, NEXT_CARD], 5, true),
            there(&[BEATS_YOU; 2], 5, true),
        ]
    );
}

impl Played {
    /// Fails unless the owner's two cards and the five shared ones, or their places, are in sight beneath
    /// the sheet just as they were at the table.
    #[track_caller]
    fn keeps_the_cards_in_sight(&mut self, when: &str) {
        let before = self.in_the_strip();
        self.opens_help();
        assert!(before.iter().all(|it| !it.is_empty()), "{when}: {before:?}");
        assert_eq!(self.in_the_strip(), before, "{when}");
        assert_eq!(self.on_the_strip(), NOTHING_WRONG, "{when}");
        let sheet = self.area_of("help sheet");
        for card in self.strip() {
            assert!(card.min.y > sheet.max.y, "{when}: {card:?} under {sheet:?}");
        }
        self.presses(Press::CloseHelp);
    }
}

/// Issue #189: "All seven cards can be seen beneath it at every moment of a hand." The sheet has the place
/// of round 5, above the strip of cards.
#[test]
fn the_seven_cards_stay_in_sight_beneath_the_sheet() {
    let mut hand = known(slowly);
    while !hand.table().hand_is_over() {
        let moment = hand.table().view().moment;
        hand.keeps_the_cards_in_sight(&format!("{moment:?}"));
        hand.goes_on(calls);
    }
    hand.keeps_the_cards_in_sight("at the end of the hand");

    let mut hand = known(slowly);
    to_the_flop(&mut hand);
    hand.act(Action::Fold);
    hand.keeps_the_cards_in_sight("after a fold");
    hand.play_to_the_end(calls);
    hand.keeps_the_cards_in_sight("at the end of a hand that the owner folded");
    hand.opens_help();
    assert_eq!(
        hand.area_of("help sheet"),
        Rect::new(438.0, 14.0, 2634.0, 1364.0)
    );
}

/// "The head has the name, the five cards with the ones that make the hand edged in gold and "yours"
/// or "board" under each". Key, "The hand as each member can see it": on the flop A plays
/// A♣ A♥ J♠ 9♦ 6♣, of which A♣ and 9♦ are A's own.
#[test]
fn the_head_shows_which_cards_make_your_hand_and_whose_they_are() {
    let mut hand = known(slowly);
    to_the_flop(&mut hand);
    hand.opens_help();
    assert_eq!(hand.cards_in_help(), [true, true, false, false, false]);
    let under = ["yours", "board", "board", "yours", "board"];
    assert_eq!(hand.left_to_right(&["yours", "board"]), under);
}

/// Lets the others play on until the board is complete, after the owner has folded.
fn to_the_river(hand: &mut Played) {
    while hand.table().view().board.len() < 5 {
        hand.until_due();
    }
}

/// "A sentence too long for its place scrolls beside a visible scrollbar." On the key's flop the
/// sentence has room. After the fold at 88, it also has the fold to tell.
#[test]
fn a_long_sentence_in_the_head_scrolls_to_its_end() {
    let mut hand = known(slowly);
    to_the_flop(&mut hand);
    hand.opens_help();
    assert!(!hand.reads_to_the_end(), "a short one fits");
    hand.presses(Press::CloseHelp);
    hand.act(Action::Fold);
    to_the_river(&mut hand);
    hand.opens_help();
    assert!(hand.reads_to_the_end());
}

/// "The longest name fits." Two cards of the owner's and a flop for each of the longest: they stand on
/// one line or two in their place. Author-derived from the categories in `house-rules.md`: each name
/// is the best five of those cards.
#[test]
fn the_longest_names_fit_in_the_head() {
    let hands = [
        ("Q♣ Q♦", "Q♥ 7♣ 7♦", "Full house,\nqueens and sevens"),
        ("7♣ 7♦", "7♥ Q♣ Q♦", "Full house,\nsevens and queens"),
        ("Q♣ 8♦", "Q♥ 8♣ 2♦", "Two pair,\nqueens and eights"),
        ("Q♥ J♥", "T♥ 9♥ 8♥", "Queen-high straight flush"),
        ("7♥ 6♥", "5♥ 4♥ 3♥", "Seven-high straight flush"),
        ("Q♥ J♣", "T♥ 9♥ 8♥", "Queen-high straight"),
        ("Q♥ 9♥", "T♥ 2♥ 8♥", "Queen-high flush"),
        ("Q♥ Q♣", "T♥ 2♥ 8♥", "Pair of queens"),
    ];
    for (own, flop, name) in hands {
        let deal = cards([own, "2♣ 3♦", "2♠ 4♦", "3♠ 4♠"], &format!("{flop} K♠ A♠"));
        let mut hand = dealt(deal, slowly);
        to_the_flop(&mut hand);
        hand.opens_help();
        let room = Rect::new(512.0, 158.0, 1130.0, 326.0);
        // The same hand name can also stand beside the owner's cards under Help.
        let lies = hand
            .all_places_of(name)
            .into_iter()
            .find(|area| room.contains(area.center()))
            .expect("the name at the head of Help");
        assert!(
            room.contains(lies.min) && room.contains(lies.max),
            "{name:?} at {lies:?}"
        );
        assert_eq!(hand.unreadable(), NOTHING_WRONG, "{name:?}");
    }
    // Before the flop the two ranks stand there, up to the longest.
    let deal = cards(["Q♣ 7♦", "2♣ 3♦", "2♠ 4♦", "3♠ 4♠"], "5♥ 9♥ J♥ K♠ A♠");
    let mut hand = dealt(deal, slowly);
    hand.watch();
    hand.opens_help();
    assert_eq!(hand.cards_in_help(), [false, false]);
    assert!(hand.says("Queen and seven"));
    assert_eq!(hand.unreadable(), NOTHING_WRONG);
}

/// Over whole evenings of shuffled hands, with side pots, splits and folds, nothing on the sheet is
/// cut or runs into something else, and the sentence can be read to its end.
#[test]
fn help_can_be_read_at_every_moment_of_shuffled_hands() {
    for number in 0..2 {
        let mut hand = Played::evening(who_mean(number, plays_anything, means_anything));
        let mut read = None;
        while hand.table().view().moment.hand < 6 && !hand.table().has_ended() {
            let moment = hand.table().view().moment;
            if !hand.table().at_the_sheet() && read != Some(moment) {
                read = Some(moment);
                hand.opens_help();
                assert_eq!(hand.unreadable(), NOTHING_WRONG, "{number}: {moment:?}");
                match hand.table().help().outcome {
                    Some(_) => {
                        for row in hand.rows_in_help() {
                            row.holds_everything(&format!("{number}: {moment:?}"));
                        }
                    }
                    None => {
                        hand.plates_hold_everything();
                        hand.reads_to_the_end();
                    }
                }
                hand.presses(Press::CloseHelp);
            }
            let at_the_sheet = hand.table().at_the_sheet();
            hand.plays_on();
            if at_the_sheet && !hand.table().at_the_sheet() {
                // The table that has just come up takes no press yet.
                hand.later(SECOND / 2);
            }
        }
    }
}

/// "Help works the same when looking back [...]. Opening, scrolling and closing it changes nothing at
/// the table".
#[test]
fn help_says_the_same_when_you_look_back_and_changes_nothing() {
    let mut hand = known(slowly);
    to_the_flop(&mut hand);
    hand.fill("amount", "35");
    hand.next();
    let (before, position) = (hand.words(), hand.position());
    hand.opens_help();
    let (told, plates) = (hand.told(), hand.plates());
    assert!(!told.is_empty() && plates.len() == 4);
    hand.presses(Press::CloseHelp);
    assert_eq!((hand.words(), hand.position()), (before, position));
    assert_eq!(hand.typed_in("amount"), "35");
    hand.act(Action::Fold);
    to_the_river(&mut hand);
    // Now the sentence is longer than its place.
    let (before, now) = (hand.words(), hand.position());
    hand.opens_help();
    hand.turn_the_wheel(SENTENCE, 3.0);
    assert!(hand.scrolled(SENTENCE) > 0.0);
    // Before Bram has thought for a second.
    hand.does(Press::CloseHelp);
    assert_eq!((hand.words(), hand.position()), (before, now));
    while hand.table().view().moment.position > position {
        hand.presses(Press::Earlier);
    }
    assert!(hand.table().looking_back().is_some());
    hand.opens_help();
    assert_eq!(hand.scrolled(SENTENCE), 0.0, "it opens at its top");
    assert_eq!((hand.told(), hand.plates()), (told, plates));
}

/// The table left behind the sheet between hands still explains how the hand ended.
#[test]
fn between_hands_help_tells_how_the_hand_ended() {
    let mut hand = known(all_in);
    hand.watch();
    hand.act(Action::Fold);
    hand.watch();
    let after = hand.table().view().moment.hand;
    hand.later(3 * SECOND);
    hand.opens_help();
    let rows = hand.rows_in_help();
    assert_eq!(rows.len(), 4);
    hand.presses(Press::CloseHelp);
    hand.presses(Press::ToTheSheet { after });
    hand.presses(Press::ToTheTable { after });
    hand.opens_help();
    assert_eq!(hand.rows_in_help(), rows);
}

// ---- What stays beside the buttons ----

/// Issue #132: "What each choice costs, why a raise is closed, and which pots an all-in call can win
/// still stand beside the buttons." Key, "Turn order and amounts": at 88 "A may call 10 more, leaving
/// 168, or fold", for 30 in the round, and "cannot raise".
#[test]
fn each_choice_has_its_cost_and_a_closed_raise_its_reason_beside_the_buttons() {
    // The key's line on the flop: Bram goes all-in to 30 over the bet of 20, Calla calls and Dorn folds.
    let as_in_the_key: Sends = |question, _| {
        let plays = |view: &View| match view.seat {
            Seat::B if view.target == 20 => Action::Raise { to: 30 },
            Seat::D if view.target == 30 => Action::Fold,
            _ => calls(view),
        };
        vec![(SECOND, reply(question, plays))]
    };
    let mut hand = three_pots(Answers::of(as_in_the_key, |_| None));
    hand.watch();
    hand.act(Action::Call);
    hand.watch();
    hand.act(Action::Bet { to: 20 });
    hand.watch();
    for line in [
        "keep 178",
        "Call 10",
        "30 in \u{b7} 168 left",
        "No raise. The bet rose by only 10 since you acted. A full raise adds at least 20.",
    ] {
        assert!(hand.says(line), "{line:?}: {:#?}", hand.words());
    }
}

/// `house-rules.md`: "If calling costs the entire remaining stack, identify the resulting pots the
/// caller can win." Author-derived: Calla and Dorn go all-in for 200 each. A's 50 make the main pot 50
/// from each of three and Bram's 2, which is 152, and Bram can still add to it.
#[test]
fn an_all_in_call_has_its_pots_beside_the_buttons() {
    let mut table = staged_hand::table();
    let member = |name: &str, stack| StagedMember {
        name: name.to_owned(),
        stack,
    };
    table.members.insert(Seat::A, member("You", 50));
    table.members.insert(Seat::C, member("Calla", 200));
    let members = Answers::of(all_in, |_| None);
    let mut hand = at_the_table(table, staged_hand::cards(), members);
    hand.watch();
    let said = "This call is all-in. You could win a pot of 152. Bram can still add to that.";
    assert!(hand.says(said), "{:#?}", hand.words());
}
