//! The wall of `art/rounds/06-wall` has a row of up to eight portraits for each seat.
//! The program hangs each in the frame that is theirs,
//! with its nail, its cord and its shadow. The mirror under them is the owner's. It is painted on the
//! wall already, as the sign is.
//!
//! Light gold around a portrait and a label say that somebody comes tonight. Their frame lights up as they arrive: see
//! [`arriving`]. A pale line goes around whatever has its page open on the board.

use bevy::prelude::*;
use bevy::text::{Justify, LineBreak};
use poker_unfolded::Seat;
use poker_words as say;
use running_evening::Arrival;

use crate::arriving::{self, Painting};
use crate::art::Art;
use crate::hall::{BEHIND_A_PORTRAIT, HEADING, PALE, PALE_LINE, SOFT, TONIGHT, lettered, written};
use crate::named::Control;
use crate::paint::{
    Parent, Type, at, centred, fitted_shaded_words, pictured, placed, shaded, shaded_words, shape,
};
use crate::pieces::{Piece, painted};
use crate::play::{Press, pressed};
use crate::portraits;
use crate::tonight::{Expected, InTheHall, PLACES, Page};

/// The rows from the top down, each with where its heading begins, and the names of its portraits
/// for a test.
const ROWS: [(Seat, f32, [&str; PLACES]); 3] = [
    (
        Seat::B,
        136.0,
        [
            "left 1", "left 2", "left 3", "left 4", "left 5", "left 6", "left 7", "left 8",
        ],
    ),
    (
        Seat::C,
        552.0,
        [
            "across 1", "across 2", "across 3", "across 4", "across 5", "across 6", "across 7",
            "across 8",
        ],
    ),
    (
        Seat::D,
        968.0,
        [
            "right 1", "right 2", "right 3", "right 4", "right 5", "right 6", "right 7", "right 8",
        ],
    ),
];

/// Where a row begins at the left, how far below its heading the frames hang, and the way from one
/// to the next.
const LEFT: f32 = 70.0;
const TO_THE_FRAMES: f32 = 66.0;
const TO_THE_NEXT: f32 = 232.0;

/// A frame, and how far from its edge the picture in it begins.
const FRAME: Vec2 = Vec2::new(200.0, 250.0);
const WOOD: f32 = 18.0;

/// What is pressed of a portrait: as wide as its share of the row, from its nail down to the end of
/// its label. The frame lies so far within.
const PORTRAIT: Vec2 = Vec2::new(TO_THE_NEXT, 374.0);
const IN_THE_PORTRAIT: Vec2 = Vec2::new(0.5 * (TO_THE_NEXT - FRAME.x), 24.0);

/// The nail and what is drawn around things in the study.
const NAIL: Color = Color::srgb_u8(0x8a, 0x70, 0x46);
pub const DARK: Color = Color::srgb_u8(0x1c, 0x14, 0x20);

pub fn rows(parent: &mut Parent, art: &Art, hall: &InTheHall) {
    for (seat, top, names) in ROWS {
        let heading = written(32.0, 800, HEADING).spaced(1.6);
        shaded_words(parent, LEFT, top, heading, say::place(seat).to_uppercase());
        for (index, (member_index, member, count)) in hall.on_the_wall(seat).enumerate() {
            let left = LEFT + TO_THE_NEXT * index as f32;
            let place = Vec2::new(left, top + TO_THE_FRAMES) - IN_THE_PORTRAIT;
            let page = Page::Of(seat, member_index);
            let comes = (member_index == hall.tonight(seat)).then(|| hall.arrival(seat));
            parent
                .spawn(at(place.x, place.y, PORTRAIT.x, PORTRAIT.y))
                .insert(pressed(names[index], Press::Open(page)))
                .with_children(|portrait| {
                    if comes.is_some() {
                        let (place, size) = (IN_THE_PORTRAIT, FRAME);
                        arriving::around(portrait, seat, (place.x, place.y, size.x, size.y));
                    }
                    hang(portrait, art, (seat, member), comes.is_some());
                    lines(portrait, comes.is_some(), hall.page == page);
                    if comes.is_some() {
                        let (gap, stroke, radius) = GOLD_LINE;
                        let (place, size) = (IN_THE_PORTRAIT - gap, FRAME + 2.0 * gap);
                        let line = at(place.x, place.y, size.x, size.y);
                        arriving::on_the_line(portrait, seat, line, (stroke, radius));
                    }
                    let lined = comes.is_some() || hall.page == page;
                    name(portrait, member.introduction.name(), lined);
                    if let Some(count) = count {
                        evenings(portrait, count);
                    }
                    if let Some(arrival) = comes {
                        label(portrait, &arrival, count.is_some());
                    }
                });
        }
    }
}

/// Somebody's picture in their frame, on a cord over a nail.
fn hang(parent: &mut Parent, art: &Art, (seat, member): (Seat, &Expected), tonight: bool) {
    let middle = 0.5 * PORTRAIT.x;
    // Half of the cord on either side, from the frame up to the nail.
    let (run, rise) = (26.0_f32, 21.0_f32);
    for side in [-1.0, 1.0] {
        let long = run.hypot(rise);
        let half = at(
            middle + side * 0.5 * run - 0.5 * long,
            7.0 + 0.5 * rise - 1.5,
            long,
            3.0,
        );
        parent.spawn((
            half,
            UiTransform::from_rotation(Rot2::radians(side * rise.atan2(run))),
            BackgroundColor(DARK),
            Pickable::IGNORE,
        ));
    }
    parent.spawn(shape(
        at(middle - 7.25, 0.0, 14.5, 14.5),
        7.25,
        NAIL,
        2.5,
        DARK,
    ));

    let mut shadows = vec![ShadowStyle {
        color: Color::srgba_u8(8, 6, 20, 190),
        x_offset: px(-5),
        y_offset: px(9),
        spread_radius: px(0),
        blur_radius: px(7),
    }];
    if tonight {
        shadows.push(ShadowStyle {
            color: TONIGHT.with_alpha(0.3),
            x_offset: px(0),
            y_offset: px(0),
            spread_radius: px(18),
            blur_radius: px(32),
        });
    }
    let frame = at(IN_THE_PORTRAIT.x, IN_THE_PORTRAIT.y, FRAME.x, FRAME.y);
    parent
        .spawn((frame, BoxShadow(shadows), Pickable::IGNORE))
        .with_children(|frame| {
            let inside = FRAME - 2.0 * WOOD;
            let opening = Node {
                overflow: Overflow::clip(),
                ..centred(at(WOOD, WOOD, inside.x, inside.y))
            };
            let mut tile = frame.spawn(shape(opening, 0.0, BEHIND_A_PORTRAIT, 0.0, Color::NONE));
            tile.insert(Control("face tile"));
            if tonight {
                tile.insert(Painting(seat));
            }
            tile.with_children(|opening| match portraits::at_ease(art, seat, member) {
                Some(face) => {
                    let place = face.place(-22.3, -10.4, 208.6);
                    let mut drawn = opening.spawn(pictured(place, face.image));
                    if tonight {
                        drawn.insert(Painting(seat));
                    }
                }
                None => {
                    let name = member.introduction.name();
                    let large = lettered(44.0, PALE, name);
                    let small = lettered(26.0, PALE, name);
                    let (set, name) = in_two_lines(name, inside.x - 12.0, (large, 28.0), small);
                    two_lines(opening, set, name);
                }
            });
            let wood = art.frames[member.frame - 1].clone();
            let mut wood = frame.spawn(pictured(at(0.0, 0.0, FRAME.x, FRAME.y), wood));
            wood.insert(Control("frame"));
            if tonight {
                wood.insert(Painting(seat));
            }
        });
}

/// How far the gold line lies around a frame, how wide it is, and how round its corners are.
const GOLD_LINE: (f32, f32, f32) = (8.0, 8.0, 12.0);

/// The gold line of whoever comes `tonight`, and the pale one of whoever has their page `open`. Where
/// somebody has both, the pale one goes around the other.
fn lines(parent: &mut Parent, tonight: bool, open: bool) {
    let mut around = |gap: f32, radius: f32, (stroke, colour): (f32, Color), name| {
        let (place, size) = (IN_THE_PORTRAIT - gap, FRAME + 2.0 * gap);
        let line = at(place.x, place.y, size.x, size.y);
        parent
            .spawn(shape(line, radius, Color::NONE, stroke, colour))
            .insert(Control(name));
    };
    if tonight {
        let (gap, stroke, radius) = GOLD_LINE;
        around(gap, radius, (stroke, TONIGHT), "tonight");
    }
    if open {
        let (gap, radius) = if tonight { (17.0, 16.0) } else { (8.0, 12.0) };
        around(gap, radius, (PALE_LINE, PALE), "open");
    }
}

/// A name under its frame, a little lower where a line goes around that.
fn name(parent: &mut Parent, name: &str, lined: bool) {
    let (large, small) = (
        written(34.0, 800, PALE),
        written(22.0, 800, PALE).line(22.0),
    );
    let (set, name) = in_two_lines(name, TO_THE_NEXT - 8.0, (large, 24.0), small);
    let lower = if lined { 4.0 } else { 0.0 };
    let top = IN_THE_PORTRAIT.y + FRAME.y + 10.0 + lower;
    let place = centred(at(0.0, top, PORTRAIT.x, 44.0));
    parent
        .spawn((place, Pickable::IGNORE))
        .with_children(|place| two_lines(place, set, name));
}

/// A name that may have two lines, each in the middle of its place.
fn two_lines(parent: &mut Parent, set: Type, name: String) {
    parent.spawn((
        Text::new(name),
        TextLayout::new(Justify::Center, LineBreak::NoWrap),
        set.font(),
        shaded(set),
        Pickable::IGNORE,
    ));
}

/// How a name is set in a `width`: in `large`, on one line, while that leaves it at `least` so large.
/// A longer one has two lines in `small`, divided at a space. It is divided in its middle where it has no space, and where the words are so long that
/// they would be too small to read.
fn in_two_lines(
    name: &str,
    width: f32,
    (large, least): (Type, f32),
    small: Type,
) -> (Type, String) {
    const TOO_SMALL: f32 = 18.0;
    let one_line = large.fitted_to(width, name);
    if one_line.size >= least {
        return (one_line, name.to_owned());
    }
    let size = |lines: &str| {
        let sizes = lines.lines().map(|it| small.fitted_to(width, it).size);
        sizes.fold(small.size, f32::min)
    };
    let middle = name.char_indices().nth(name.chars().count() / 2);
    let (first, second) = name.split_at(middle.map_or(0, |(at, _)| at));
    let in_its_middle = format!("{first}-\n{second}");
    let (first, second, _) = small.two_lines(name);
    let at_a_space = format!("{first}\n{second}");
    let readable = TOO_SMALL.min(size(&in_its_middle));
    let two_lines = match !second.is_empty() && size(&at_a_space) >= readable {
        true => at_a_space,
        false => in_its_middle,
    };
    let size = size(&two_lines);
    (Type { size, ..small }, two_lines)
}

fn evenings(parent: &mut Parent, count: u32) {
    let words = say::evenings_together(count);
    let set = if count == 0 {
        written(28.0, 900, Color::srgb_u8(0xff, 0xb9, 0xa8))
    } else {
        written(26.0, 700, SOFT)
    };
    let set = set.fitted_to(PORTRAIT.x - 8.0, &words);
    let top = IN_THE_PORTRAIT.y + FRAME.y + 54.0;
    parent
        .spawn((centred(at(0.0, top, PORTRAIT.x, 40.0)), Pickable::IGNORE))
        .with_children(|place| two_lines(place, set, words));
}

/// Where the count has the line below the name, the label sits at the foot of the picture.
fn label(parent: &mut Parent, arrival: &Arrival, counted: bool) {
    let Some(text) = say::arrival(arrival) else {
        return;
    };
    let piece = match arrival {
        Arrival::UnableToCome(_) => Piece::BlueTag,
        Arrival::OnTheWay => Piece::PlumTag,
        _ => Piece::GreenTag,
    };
    let top = IN_THE_PORTRAIT.y + FRAME.y + if counted { -52.0 } else { 58.0 };
    let place = centred(at(0.0, top, PORTRAIT.x, 42.0));
    parent
        .spawn((place, Pickable::IGNORE))
        .with_children(|place| {
            let tag = Node {
                height: px(42),
                padding: UiRect::horizontal(px(20)),
                align_items: AlignItems::Center,
                ..default()
            };
            place.spawn((tag, painted(piece))).with_children(|tag| {
                let set = written(23.0, 800, piece.ink()).spaced(0.9);
                placed(tag, set, text.to_uppercase());
            });
        });
}

/// What is pressed of the mirror, and the glass with its frame within that.
const MIRROR: (f32, f32, f32, f32) = (58.0, 1412.0, 580.0, 262.0);
const GLASS: (f32, f32, f32, f32) = (12.0, 12.0, 190.0, 238.0);

/// The mirror, where the owner finds the page about themselves.
pub fn mirror(parent: &mut Parent, hall: &InTheHall) {
    let (x, y, width, height) = MIRROR;
    parent
        .spawn(at(x, y, width, height))
        .insert(pressed("your page", Press::Open(Page::Yours)))
        .with_children(|mirror| {
            let (x, y, width, height) = GLASS;
            let glass = centred(at(x, y, width, height));
            mirror
                .spawn((glass, Pickable::IGNORE))
                .with_children(|glass| {
                    if let Some(letter) = hall.draft().name.trim().chars().next() {
                        let letter = letter.to_string();
                        placed(glass, lettered(110.0, IN_THE_GLASS, &letter), letter);
                    }
                });
            if hall.page == Page::Yours {
                let line = at(0.0, 0.0, width + 2.0 * x, height + 2.0 * y);
                mirror
                    .spawn(shape(line, 14.0, Color::NONE, PALE_LINE, PALE))
                    .insert(Control("open"));
            }
            let place = (x + width + 32.0, 66.0);
            let you = lettered(44.0, PALE, "You");
            fitted_shaded_words(mirror, place, 330.0, you, "You");
            let introduction = written(32.0, 600, SOFT);
            shaded_words(mirror, place.0, 124.0, introduction, "your introduction");
        });
}

const IN_THE_GLASS: Color = Color::srgb_u8(0x2a, 0x1f, 0x2e);
