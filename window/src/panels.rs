//! Where the panels of one side of Help stand, and their outlines: the gap between two of them, the
//! pointer of each at its row in the order of hands, the arm of one whose row is out of reach, and the edge
//! that a piece is torn along. It is a calculation only. Nothing here knows Bevy's layout or draws.
//!
//! Heights are those of the still. Widths are counted from the edge that a panel turns to the order of hands,
//! so that both sides are worked out alike, and [`Beside`] says where they are on the still. Pointers reach to
//! the other side of that edge, below zero.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Rect, Vec2, vec2};

use crate::rows::row;

/// The top and the foot of a side, and its width.
const TOP: f32 = 398.0;
const FOOT: f32 = 1300.0;
pub const WIDTH: f32 = 606.0;

/// Every pointer has this base and this reach, and its base lies so far under its panel.
const BASE: f32 = 72.0;
const REACH: f32 = 58.0;
const UNDER: f32 = 14.0;
/// How far a pointer may lean: its tip can lie so far above or below its base.
const LEAN: f32 = 12.0;
/// How far a tip stays from the lower corner of its row.
const ROUND_THE_ROW: f32 = 14.0;
/// From one tip to the next where two pointers end beside one row, and where three do.
const TWO_TIPS_APART: f32 = 42.0;
const THREE_TIPS_APART: f32 = 34.0;

/// Between two panels.
const APART: f32 = 22.0;
/// An arm, and what it leaves free beside it.
const ARM: f32 = 46.0;
const BESIDE_AN_ARM: f32 = 14.0;
/// How far an arm goes on beyond the tip of its pointer.
const BEYOND_THE_TIP: f32 = 40.0;

/// How round the corners of a panel and of an arm are.
const ROUND: f32 = 22.0;

/// The torn edge from the edge at the order of hands outwards, around the height at which it lies.
const TORN: [Vec2; 10] = [
    vec2(0.0, 4.0),
    vec2(72.0, 22.0),
    vec2(121.0, -8.0),
    vec2(207.0, 22.0),
    vec2(256.0, -13.0),
    vec2(349.0, 17.0),
    vec2(392.0, -18.0),
    vec2(491.0, 6.0),
    vec2(528.0, -28.0),
    vec2(606.0, -3.0),
];

/// On which side of the order of hands something stands.
#[derive(Clone, Copy)]
pub enum Beside {
    Left,
    Right,
}

impl Beside {
    /// The place on the still of one that is counted from the edge at the order of hands.
    fn on_the_still(self, place: Vec2) -> Vec2 {
        match self {
            Beside::Left => vec2(1112.0 - place.x, place.y),
            Beside::Right => vec2(1960.0 + place.x, place.y),
        }
    }

    fn all_on_the_still(self, places: impl IntoIterator<Item = Vec2>) -> Vec<Vec2> {
        let places = places.into_iter();
        places.map(|it| self.on_the_still(it)).collect()
    }

    pub fn area(self, of: Rect) -> Rect {
        Rect::from_corners(self.on_the_still(of.min), self.on_the_still(of.max))
    }

    /// The whole side from the first row to the last, for what is no panel.
    pub fn level_with_the_rows(self) -> Rect {
        self.area(Rect::new(0.0, row(0).min.y, WIDTH, row(8).max.y))
    }

    /// This part from its head to its foot, across the whole side.
    pub fn whole(self, laid: &Laid) -> Rect {
        self.area(Rect::new(0.0, laid.free.min.y, WIDTH, laid.free.max.y))
    }

    /// The outline of this part, and the corners in it from which the edge to the next is torn.
    pub fn outline(self, laid: &Laid) -> (Vec<Vec2>, Vec<usize>) {
        let bends = laid.head.iter().rev().chain(&laid.foot);
        let bends: Vec<Bend> = bends.copied().collect();
        let (mut corners, mut torn) = (Vec::new(), Vec::new());
        for (place, bend) in bends.iter().enumerate() {
            let before = bends[(place + bends.len() - 1) % bends.len()];
            let after = bends[(place + 1) % bends.len()];
            corners.extend(bend.corners(before.at, after.at));
            if !bend.is_round && !after.is_round {
                torn.push(corners.len() - 1);
            }
        }
        (self.all_on_the_still(corners), torn)
    }

    /// The corners of the pointer of this part, its tip first.
    pub fn pointer(self, laid: &Laid) -> Option<Vec<Vec2>> {
        let [tip, base] = laid.pointer?;
        let base = [base, base + BASE].map(|height| vec2(UNDER, height));
        Some(self.all_on_the_still([vec2(-REACH, tip)].into_iter().chain(base)))
    }
}

/// A place where the outline of a part turns. All but those of a torn edge are right angles, and round.
#[derive(Clone, Copy, Debug)]
struct Bend {
    at: Vec2,
    is_round: bool,
}

impl Bend {
    const fn round(x: f32, y: f32) -> Bend {
        Bend {
            at: vec2(x, y),
            is_round: true,
        }
    }

    const fn sharp(at: Vec2) -> Bend {
        Bend {
            at,
            is_round: false,
        }
    }

    /// The corners that it is drawn with, on the way from the one before it to the one after.
    fn corners(self, before: Vec2, after: Vec2) -> Vec<Vec2> {
        const STEPS: u8 = 8;
        if !self.is_round {
            return vec![self.at];
        }
        let [back, on] = [before, after].map(|it| (it - self.at).normalize_or_zero());
        let nearest = before.distance(self.at).min(after.distance(self.at));
        let round = ROUND.min(0.5 * nearest);
        let middle = self.at + round * (back + on);
        let corners = (0..=STEPS).map(|step| {
            let turned = FRAC_PI_2 * f32::from(step) / f32::from(STEPS);
            middle - round * (turned.cos() * on + turned.sin() * back)
        });
        corners.collect()
    }
}

/// What lies between two parts of a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Between {
    /// Two panels, a little apart.
    Panels,
    /// A panel, and the piece torn out at its foot.
    Torn,
}

/// A part of a side: a panel, or the piece torn out of one.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    /// The row that it points at. Without one it has no pointer.
    pub row: Option<usize>,
    /// The least height that its contents take.
    pub needs: f32,
}

/// A part in its place.
#[derive(Clone, Debug)]
pub struct Laid {
    /// Its upper and its lower edge from the order of hands outwards, with the arms that go along it.
    head: Vec<Bend>,
    foot: Vec<Bend>,
    /// The height of its pointer's tip and of the upper end of its base.
    pointer: Option<[f32; 2]>,
    /// What its contents have, without what arms take of its width.
    pub free: Rect,
    /// What the arms take: so much from the order of hands outwards, between these two heights.
    taken: Vec<(f32, [f32; 2])>,
}

impl Laid {
    /// Whether an arm of another part goes past it.
    pub fn is_beside_an_arm(&self) -> bool {
        self.taken.iter().any(|(depth, _)| *depth > 0.0)
    }

    /// How much an arm takes of its width somewhere between these two heights.
    pub fn taken_between(&self, from: f32, to: f32) -> f32 {
        let there = self
            .taken
            .iter()
            .filter(|(_, [top, foot])| *top < to && *foot > from);
        there.map(|it| it.0).fold(0.0, f32::max)
    }
}

/// Whether two panels and a torn piece can all point at this row and none leans too far. At the first row they
/// cannot, because the side begins level with it.
pub fn three_can_point_at(row: usize) -> bool {
    let part = Part {
        row: Some(row),
        needs: 0.0,
    };
    let side = [part; 3];
    let side = Side::new(&side, &[Between::Panels, Between::Torn]);
    side.bases.iter().all(|[highest, lowest]| highest <= lowest)
}

/// The parts of one side from its top down, with what lies between each two of them. Where a line between
/// two can be moved so that both pointers are in reach, it is. Otherwise an arm goes to the row.
pub fn laid(parts: &[Part], between: &[Between]) -> Vec<Laid> {
    let side = Side::new(parts, between);
    // The line between two panels comes before a torn edge, which has what it leaves.
    let panels = side.heights_to_try(Between::Panels, vec![None; between.len()]);
    let all = panels
        .into_iter()
        .flat_map(|panels| side.heights_to_try(Between::Torn, panels));
    let ways = all.map(|heights| side.seams(&heights));
    let best = ways.min_by(|one, other| {
        let [one, other] = [one, other].map(|seams| {
            let arms: f32 = seams.iter().map(|it| it.depth).sum();
            let places: f32 = seams.iter().map(Seam::comes).sum();
            (arms, places)
        });
        one.0.total_cmp(&other.0).then(one.1.total_cmp(&other.1))
    });
    side.outlined(&best.expect("at least one way"))
}

struct Side<'a> {
    parts: &'a [Part],
    between: &'a [Between],
    /// The height of each pointer's tip.
    tips: Vec<Option<f32>>,
    /// The highest and the lowest place of the base of each pointer, by its upper end, where every
    /// pointer has room for its own.
    bases: Vec<[f32; 2]>,
}

/// What lies between two parts, once it has its place.
#[derive(Clone, Copy, Debug)]
struct Seam {
    between: Between,
    /// The height at which it lies.
    height: f32,
    tried: Tried,
    /// Where an arm takes it at the edge at the order of hands, and whether that arm goes up.
    crosses: Option<(f32, bool)>,
    /// How far from that edge the arm goes back to the height.
    depth: f32,
}

/// Why a seam lies at its height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tried {
    /// Both pointers can stand upright there, or nearly so.
    Upright,
    /// Both can still reach their rows.
    InReach,
    /// It has no regard to the rows: in the middle between two panels, and where a torn piece has just the
    /// room that it needs.
    AnyRow,
}

/// The height of a seam that has one.
type Height = Option<(f32, Tried)>;

impl Between {
    /// From the height of a seam to where the upper part ends and the lower one begins at the edge.
    fn at_the_edge(self) -> [f32; 2] {
        match self {
            Between::Panels => [-0.5 * APART, 0.5 * APART],
            Between::Torn => [TORN[0].y; 2],
        }
    }

    /// Half of what it leaves free between the two parts, and the same beside an arm.
    fn half(self) -> [f32; 2] {
        match self {
            Between::Panels => [0.5 * APART, 0.5 * BESIDE_AN_ARM],
            Between::Torn => [0.0; 2],
        }
    }
}

impl<'a> Side<'a> {
    fn new(parts: &'a [Part], between: &'a [Between]) -> Self {
        assert_eq!(parts.len(), between.len() + 1);
        // Pointers at one row end one under another beside it.
        let tips = parts.iter().enumerate().map(|(place, part)| {
            let at_it = |it: &&Part| it.row == part.row;
            let above = parts[..place].iter().filter(at_it).count() as f32;
            let all = parts.iter().filter(at_it).count() as f32;
            let apart = match all > 2.0 {
                true => THREE_TIPS_APART,
                false => TWO_TIPS_APART,
            };
            Some(row(part.row?).center().y + apart * (above - 0.5 * (all - 1.0)))
        });
        let mut tips: Vec<Option<f32>> = tips.collect();
        // Two at the first row end a little lower in it, because the side begins level with that.
        let to_the_other = BASE + BESIDE_AN_ARM;
        let lowest = row(0).max.y - ROUND_THE_ROW;
        if let [Some(one), Some(other), ..] = &mut tips[..]
            && *other <= lowest
        {
            let lower = (TOP + to_the_other - LEAN - *other).clamp(0.0, lowest - *other);
            *one += lower;
            *other += lower;
        }
        // Where no other pointer is in the way.
        let mut bases: Vec<[f32; 2]> = tips
            .iter()
            .map(|tip| match tip {
                Some(tip) => [tip - LEAN - BASE, tip + LEAN],
                None => [TOP, FOOT - BASE],
            })
            .collect();
        let next = |place: usize| BASE + 2.0 * between[place].half()[1];
        for place in 0..bases.len() {
            let above = place.checked_sub(1).map(|it| bases[it][0] + next(it));
            bases[place][0] = bases[place][0].max(above.unwrap_or(TOP));
        }
        for place in (0..bases.len()).rev() {
            let below = bases.get(place + 1).map(|it| it[1] - next(place));
            bases[place][1] = bases[place][1].min(below.unwrap_or(FOOT - BASE));
        }
        Side {
            parts,
            between,
            tips,
            bases,
        }
    }

    /// The heights at which the seams of this kind could lie, each beside those that others have already.
    fn heights_to_try(&self, kind: Between, others: Vec<Height>) -> Vec<Vec<Height>> {
        let mut heights = vec![others];
        for place in 0..self.between.len() {
            if self.between[place] == kind {
                let with = heights.iter().flat_map(|heights| {
                    let tried = self.heights_of(place, heights).into_iter();
                    tried.map(|height| {
                        let mut heights = heights.clone();
                        heights[place] = Some(height);
                        heights
                    })
                });
                heights = with.collect();
            }
        }
        heights
    }

    /// The heights at which one seam could lie, while some others have theirs.
    fn heights_of(&self, place: usize, others: &[Height]) -> [(f32, Tried); 3] {
        // What the parts up to the next seam that has its height need above this one, and below it.
        let half = |it: usize| self.between[it].half()[0];
        let (mut least, mut above) = (half(place), place);
        let from = loop {
            least += self.parts[above].needs;
            let Some(next) = above.checked_sub(1) else {
                break TOP;
            };
            if let Some((height, _)) = others[next] {
                break height + half(next);
            }
            least += 2.0 * half(next);
            above = next;
        };
        let (mut most, mut below) = (half(place), place + 1);
        let to = loop {
            most += self.parts[below].needs;
            let Some(kind) = self.between.get(below) else {
                break FOOT;
            };
            if let Some((height, _)) = others[below] {
                break height - kind.half()[0];
            }
            most += 2.0 * kind.half()[0];
            below += 1;
        };
        let room = [from + least, to - most];
        // If they do not fit, each lacks as much.
        let room = match room[0] <= room[1] {
            true => room,
            false => [0.5 * (room[0] + room[1]); 2],
        };
        let any_row = match self.between[place] {
            Between::Panels => 0.5 * (TOP + FOOT),
            Between::Torn => room[1],
        };
        let [ends, begins] = self.between[place].at_the_edge();
        let (upper, lower) = (self.tips[place], self.tips[place + 1]);
        // Where both pointers stand upright on their bases, or as nearly so as two can that crowd.
        let upright = [
            upper.map_or(TOP, |tip| tip + 0.5 * BASE - ends),
            lower.map_or(FOOT, |tip| tip - 0.5 * BASE - begins),
        ];
        let upright = [upright[0].min(upright[1]), upright[0].max(upright[1])];
        // Where both are in reach.
        let reach = [
            self.bases[place][0] + BASE - ends,
            self.bases[place + 1][1] - begins,
        ];
        let within = |height: f32, [least, most]: [f32; 2]| height.min(most).max(least);
        let any_row = within(any_row, room);
        let near = within(within(any_row, upright), room);
        [
            (near, Tried::Upright),
            (within(within(near, reach), room), Tried::InReach),
            (any_row, Tried::AnyRow),
        ]
    }

    /// The seams at these heights, with an arm wherever a pointer would not reach its row.
    fn seams(&self, heights: &[Height]) -> Vec<Seam> {
        let (heights, tried): (Vec<f32>, Vec<Tried>) = heights.iter().flatten().copied().unzip();
        let at_the_edge = |place: usize| {
            let edge = self.between[place].at_the_edge();
            edge.map(|it| heights[place] + it)
        };
        // Where each part begins at the edge.
        let mut begins = TOP;
        let mut crossings: Vec<Option<(f32, bool)>> = Vec::new();
        for (place, kind) in self.between.iter().enumerate() {
            let [_, half] = kind.half();
            let [least, most] = [
                self.bases[place][0].max(begins) + BASE,
                self.bases[place + 1][1],
            ];
            let [end, next] = at_the_edge(place);
            let crosses = (end < least || next > most).then(|| {
                let (upper, lower) = (self.tips[place], self.tips[place + 1]);
                let goes_up = next > most;
                let wanted = match goes_up {
                    true => lower.map_or(most, |tip| tip - BEYOND_THE_TIP),
                    false => upper.map_or(least, |tip| tip + BEYOND_THE_TIP) + 2.0 * half,
                };
                (wanted.min(most).max(least + 2.0 * half) - half, goes_up)
            });
            begins = crosses.map_or(next, |(it, _)| it + half);
            crossings.push(crosses);
        }
        // Where an arm ends that goes this way.
        let arm = |place: usize, up: bool| {
            let crosses: Option<&Option<(f32, bool)>> = crossings.get(place);
            crosses
                .copied()
                .flatten()
                .filter(|it| it.1 == up)
                .map(|it| it.0)
        };
        let mut depths = vec![0.0; self.between.len()];
        // An arm goes around another that comes from beyond its own part.
        for place in 0..depths.len() {
            if arm(place, false).is_some() {
                let beyond = |&it: &usize| arm(it, false) > Some(heights[place]);
                let inner = place.checked_sub(1).filter(beyond);
                let inner = inner.map(|it| depths[it] + 2.0 * self.between[it].half()[1]);
                depths[place] = ARM + inner.unwrap_or(0.0);
            }
        }
        for place in (0..depths.len()).rev() {
            if arm(place, true).is_some() {
                let beyond = |&it: &usize| arm(it, true).is_some_and(|it| it < heights[place]);
                let inner = Some(place + 1).filter(beyond);
                let inner = inner.map(|it| depths[it] + 2.0 * self.between[it].half()[1]);
                depths[place] = ARM + inner.unwrap_or(0.0);
            }
        }
        let seams = (0..heights.len()).map(|place| Seam {
            between: self.between[place],
            height: heights[place],
            tried: tried[place],
            crosses: crossings[place],
            depth: depths[place],
        });
        seams.collect()
    }

    fn outlined(&self, seams: &[Seam]) -> Vec<Laid> {
        let parts = self.tips.iter().enumerate().map(|(place, tip)| {
            let above = place.checked_sub(1).map(|it| &seams[it]);
            let below = seams.get(place);
            let head = above.map_or_else(|| across(TOP), |it| it.edges()[1].clone());
            let foot = below.map_or_else(|| across(FOOT), |it| it.edges()[0].clone());
            let (begins, ends) = (head[0].at.y, foot[0].at.y);
            let pointer = tip.map(|tip| {
                let base = (tip - 0.5 * BASE).min(ends - BASE).max(begins);
                [tip, base]
            });
            let taken = [
                above.map_or(0.0, |it| it.takes_below()),
                below.map_or(0.0, |it| it.takes_above()),
            ];
            let half = |it: &Seam| it.between.half()[0];
            let free = Rect::from_corners(
                vec2(
                    taken[0].max(taken[1]),
                    above.map_or(TOP, |it| it.height + half(it)),
                ),
                vec2(WIDTH, below.map_or(FOOT, |it| it.height - half(it))),
            );
            Laid {
                head,
                foot,
                pointer,
                free,
                taken: vec![(taken[0], [TOP, begins]), (taken[1], [ends, FOOT])],
            }
        });
        parts.collect()
    }
}

/// A straight edge from the order of hands outwards.
fn across(height: f32) -> Vec<Bend> {
    vec![Bend::round(0.0, height), Bend::round(WIDTH, height)]
}

impl Seam {
    /// Its rank among the heights that take as many arms.
    fn comes(&self) -> f32 {
        match (self.tried, self.crosses) {
            (Tried::Upright, None) | (Tried::AnyRow, Some(_)) => 0.0,
            (Tried::InReach, None) | (Tried::Upright, Some(_)) => 1.0,
            (Tried::AnyRow, None) | (Tried::InReach, Some(_)) => 2.0,
        }
    }

    /// The foot of the upper part and the head of the lower one, from the order of hands outwards.
    fn edges(&self) -> [Vec<Bend>; 2] {
        match self.between {
            Between::Torn => {
                let torn = self.torn();
                [torn.clone(), torn]
            }
            Between::Panels => {
                let [ends, begins] = self.between.at_the_edge();
                let goes_up = self.goes_up();
                let beside = [
                    if goes_up { BESIDE_AN_ARM } else { 0.0 },
                    if goes_up { 0.0 } else { BESIDE_AN_ARM },
                ];
                let half = self.between.half()[1];
                [
                    self.beside_the_gap(ends, -half, beside[0]),
                    self.beside_the_gap(begins, half, beside[1]),
                ]
            }
        }
    }

    fn goes_up(&self) -> bool {
        self.crosses.is_some_and(|(_, goes_up)| goes_up)
    }

    /// One edge of the gap between two panels, which lies so far from the height of the seam where there is
    /// no arm, and so far from where an arm ends.
    fn beside_the_gap(&self, from_the_height: f32, from_the_arm: f32, beside: f32) -> Vec<Bend> {
        let line = self.height + from_the_height;
        let Some((crosses, _)) = self.crosses else {
            return across(line);
        };
        let depth = self.depth + beside;
        let end = crosses + from_the_arm;
        vec![
            Bend::round(0.0, end),
            Bend::round(depth, end),
            Bend::round(depth, line),
            Bend::round(WIDTH, line),
        ]
    }

    fn torn(&self) -> Vec<Bend> {
        let torn = TORN.map(|it| vec2(it.x, self.height + it.y));
        let Some((crosses, _)) = self.crosses else {
            return torn.map(Bend::sharp).to_vec();
        };
        // The first of its teeth that the arm leaves whole.
        let rest = torn.iter().position(|it| it.x > self.depth + 1.0);
        let rest = rest.expect("an arm is narrower than a panel");
        let [before, after] = [torn[rest - 1], torn[rest]];
        let along = (self.depth - before.x) / (after.x - before.x);
        let arm = [
            Bend::round(0.0, crosses),
            Bend::round(self.depth, crosses),
            Bend::sharp(vec2(self.depth, before.lerp(after, along).y)),
        ];
        let rest = torn[rest..].iter().map(|it| Bend::sharp(*it));
        arm.into_iter().chain(rest).collect()
    }

    /// What an arm takes of the width of the part above, which it goes up beside, and of the one below.
    fn takes_above(&self) -> f32 {
        match self.goes_up() {
            true => self.depth + 2.0 * self.between.half()[1],
            false => 0.0,
        }
    }

    fn takes_below(&self) -> f32 {
        match self.crosses.is_some() && !self.goes_up() {
            true => self.depth + 2.0 * self.between.half()[1],
            false => 0.0,
        }
    }
}
