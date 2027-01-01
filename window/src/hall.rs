//! The club's hall before the owner sits down, as `art/rounds/06-wall` shows it: the wall with
//! everybody who can come, which [`wall`] draws, and at the right the board with the page that is
//! open. What leaves this computer, "Sit down" and "Not tonight" stay where they are whichever page
//! that is.
//!
//! What the owner writes stands in the two fields of [`writing`], over the paper that is drawn here.
//!
//! The boards of that round show nobody who is unable to come. Why they are has a board of its own at
//! the foot of their page, where the others of their seat have the way to ask them.

use bevy::prelude::*;
use poker_unfolded::Seat;
use poker_words as say;
use running_evening::{Absence, Arrival, LONGEST_INTRODUCTION, LONGEST_NAME, Who};

use crate::art::{Art, NAVY};
use crate::buttons::Button;
use crate::named::Control;
use crate::paint::{
    Parent, STILL, Type, at, centred, fitted_shaded_words, fitted_words, heading, picture, placed,
    set, shadow, shape, text, words,
};
use crate::pieces::{Painted, Piece, button, large, painted, painted_at};
use crate::play::{Press, Table};
use crate::portraits;
use crate::scrolling::{self, LongText, whole};
use crate::tonight::{Door, InTheHall, Page};
use crate::{wall, writing};

/// The colours of the round: what is read, what is said by the way, the headings of rows and
/// boards, and whoever comes tonight. The last one stands over what is asked of the owner too.
pub const PALE: Color = Color::srgb_u8(0xff, 0xf4, 0xe2);
pub const SOFT: Color = Color::srgb_u8(0xc9, 0xd2, 0xf0);
pub const HEADING: Color = Color::srgb_u8(0xa9, 0xc3, 0xff);
pub const TONIGHT: Color = Color::srgb_u8(0xff, 0xdc, 0x70);
/// What lies behind a face here.
pub const BEHIND_A_PORTRAIT: Color = Color::srgb_u8(0x6a, 0x4b, 0x78);

/// How wide the pale line is that goes around whatever has its page open, there and on the board.
pub const PALE_LINE: f32 = 7.0;

/// Words as the round sets them, with its distance from one line to the next.
pub const fn written(size: f32, weight: u16, colour: Color) -> Type {
    set(size, weight, colour).line(1.3 * size)
}

/// The same in the club's lettering.
pub fn lettered(size: f32, colour: Color, words: &str) -> Type {
    heading(size, colour, words).line(1.05 * size)
}

pub fn hall(parent: &mut Parent, art: &Art, table: &Table, hall: &InTheHall) {
    picture(parent, at(0.0, 0.0, STILL.x, STILL.y), art.wall.clone());
    let sign = centred(at(2118.0, 44.0, 600.0, 170.0));
    parent
        .spawn((sign, Pickable::IGNORE))
        .with_children(|sign| {
            let gold = Color::srgb_u8(0xf4, 0xdf, 0xae);
            sign.spawn((
                Text::new("The Side Pot"),
                TextLayout::no_wrap(),
                lettered(88.0, gold, "The Side Pot").font(),
                TextShadow {
                    offset: Vec2::new(0.0, 4.0),
                    color: wall::DARK,
                },
                Pickable::IGNORE,
            ));
        });
    let label = at(2794.0, 46.0, 232.0, 68.0);
    let not_tonight = Button::new("not tonight", Press::NotTonight);
    button(
        parent,
        Piece::BlueTag,
        label,
        (32.0, "Not tonight"),
        not_tonight,
    );
    let cannot_tell;
    let [title, why] = match hall.door() {
        Door::Open => {
            let come: Vec<Arrival> = hall.members().map(|(_, _, arrival)| arrival).collect();
            headline(parent, &say::who_is_here(&come));
            if hall.can_draw_again() {
                let place = at(1530.0, 30.0, 364.0, 82.0);
                let again = Button::new("draw again", Press::DrawAgain);
                button(
                    parent,
                    Piece::CreamButton,
                    place,
                    (36.0, "Draw again"),
                    again,
                );
            }
            wall::rows(parent, art, hall);
            wall::mirror(parent, hall);
            what_leaves(parent, table, &hall.notice.leaves);
            board(parent);
            match hall.page {
                Page::Yours => your_page(parent, hall),
                Page::Of(seat, open) => page_of(parent, art, table, hall, (seat, open)),
            }
            sit_down(parent, hall);
            return;
        }
        Door::AlreadyOn => say::ALREADY_ON,
        Door::CannotTell(why) => {
            cannot_tell = say::cannot_tell_if_one_is_on(why);
            ["No evening can begin here", &cannot_tell]
        }
    };
    // Nobody hangs on the wall then, and the board says why.
    headline(parent, title);
    board(parent);
    let place = Node {
        height: Val::Auto,
        ..at(ON_THE_BOARD.0, 290.0, ON_THE_BOARD.1, 0.0)
    };
    text(parent, place, set(42.0, 600, PALE).line(60.0), why);
}

/// Over the rows. Nothing else has its place beside it, up to the button that round 6 has there.
fn headline(parent: &mut Parent, title: &str) {
    let set = lettered(66.0, PALE, title);
    fitted_shaded_words(parent, (70.0, 34.0), 1420.0, set, title);
}

// ---- What stays where it is on every page ----

fn what_leaves(parent: &mut Parent, table: &Table, leaves: &str) {
    parent
        .spawn((at(660.0, 1412.0, 1244.0, 268.0), painted(Piece::Row)))
        .insert(Control("notice"));
    let title = written(30.0, 800, HEADING).spaced(1.5);
    words(parent, 706.0, 1438.0, title, "WHAT LEAVES THIS COMPUTER");
    let line = LongText::Leaves.line();
    let shows = (706.0, 1484.0, 1120.0, 4.0 * line);
    let bar = (1850.0, 1484.0, 12.0, 4.0 * line);
    scrolling::column(parent, table, LongText::Leaves, shows, bar, |column| {
        let set = set(32.0, 600, PALE).line(line);
        text(column, whole(), set, leaves);
    });
}

fn sit_down(parent: &mut Parent, hall: &InTheHall) {
    let on_the_way = hall
        .members()
        .filter(|(_, _, arrival)| *arrival != Arrival::Here);
    let names: Vec<String> = on_the_way
        .map(|(_, member, _)| member.introduction.name().to_owned())
        .collect();
    let (piece, note) = match hall.introduction() {
        Ok(_) => (Piece::WideCoral, say::first_hand_waits(&names)),
        // The page says it in full, unless it has something else to tell.
        Err(why) => (Piece::ClosedButton, say::not_yet(&why).to_owned()),
    };
    let press = Button::new("sit down", Press::SitDown);
    let place = (2260.0, 1430.0, 758.0, 230.0);
    large(
        parent,
        piece,
        (place, 48.0, 1.15),
        ("Sit down", &note),
        press,
    );
}

// ---- The board ----

/// What stands on the board: its left edge and its width.
const ON_THE_BOARD: (f32, f32) = (2036.0, 922.0);
/// Its last line ends here at the latest.
const FOOT: f32 = 1352.0;

fn board(parent: &mut Parent) {
    let board = Node {
        // Its painted corners are as round as this.
        border_radius: BorderRadius::all(px(40)),
        ..at(1968.0, 226.0, 1050.0, 1162.0)
    };
    parent
        .spawn((board, painted_at(Piece::Sheet, 0.5625)))
        .insert(Control("board"))
        .insert(BoxShadow(vec![shadow(
            12.0,
            24.0,
            Color::BLACK.with_alpha(0.5),
        )]));
}

/// The small gold heading of a part of a page.
fn title(parent: &mut Parent, x: f32, y: f32, title: &str) {
    let set = written(34.0, 800, TONIGHT).spaced(1.7);
    words(parent, x, y, set, title);
}

// ---- The owner's page ----

fn your_page(parent: &mut Parent, hall: &InTheHall) {
    let draft = hall.draft();
    let (x, width) = ON_THE_BOARD;
    let long = |words: &str| words.chars().count();
    title(parent, x, 286.0, "YOUR NAME");
    against(parent, 292.0, long(draft.name.trim()), LONGEST_NAME);
    title(parent, x, 460.0, "YOUR INTRODUCTION");
    against(parent, 466.0, long(&draft.words), LONGEST_INTRODUCTION);
    // The paper behind the two fields.
    for (x, y, width, height) in [writing::NAME, writing::WORDS] {
        parent.spawn((at(x, y, width, height), painted_at(Piece::Paper, 0.46)));
    }
    let top = writing::WORDS.1 + writing::WORDS.3 + 12.0;
    let below = Node {
        flex_direction: FlexDirection::Column,
        ..at(x, top, width, FOOT - top)
    };
    parent
        .spawn((below, Pickable::IGNORE))
        .with_children(|below| {
            let small = |colour| set(27.0, 600, colour).line(35.0);
            if let Some(wrong) = hall.wrong() {
                text(below, whole(), small(TONIGHT), &wrong);
                return;
            }
            let hint = "Write how you look, and what the others would know of you, or leave it empty. \
                        They get your name and exactly these words when you sit down.";
            text(below, whole(), small(PALE), hint);
            if let Err(why) = hall.introduction() {
                text(below, whole(), small(TONIGHT), &say::cannot_sit_down(&why));
            }
        });
}

/// How long something is against the most that it may be, at the right end of its heading.
fn against(parent: &mut Parent, y: f32, characters: usize, most: usize) {
    let (x, width) = ON_THE_BOARD;
    let ink = if characters > most { TONIGHT } else { SOFT };
    let set = written(27.0, 600, ink);
    let node = Node {
        justify_content: JustifyContent::End,
        ..at(x, y, width, set.line)
    };
    parent
        .spawn((node, Pickable::IGNORE))
        .with_children(|line| placed(line, set, say::length(characters, most)));
}

// ---- A member's page ----

/// The page of a member, whether they come tonight or not.
fn page_of(parent: &mut Parent, art: &Art, table: &Table, hall: &InTheHall, (seat, open): Who) {
    let (x, width) = ON_THE_BOARD;
    let there = hall.everybody(seat);
    let (member, comes) = (&there[open], hall.tonight(seat));
    let name = member.introduction.name();
    // The pale line goes around the picture. Places inside it count from its inner corner.
    let line = PALE_LINE;
    let portrait = Node {
        overflow: Overflow::clip(),
        ..at(
            x - line,
            290.0 - line,
            290.0 + 2.0 * line,
            363.0 + 2.0 * line,
        )
    };
    parent
        .spawn(shape(portrait, 14.0, BEHIND_A_PORTRAIT, line, PALE))
        .insert(Control("portrait"))
        .with_children(|frame| {
            if let Some(face) = portraits::at_ease(art, seat, member) {
                let place = face.place(-31.9, -17.6, 353.8);
                picture(frame, place, face.image);
            }
        });
    let right = x + 332.0;
    let wide = x + width - right;
    title(parent, right, 288.0, "INTRODUCTION");
    fitted_words(parent, right, 332.0, wide, lettered(96.0, PALE, name), name);
    let facts = Node {
        height: Val::Auto,
        ..at(right, 466.0, wide, 0.0)
    };
    let sits = say::sits(seat, open == comes);
    let facts_set = set(36.0, 600, SOFT).line(51.0);
    text(
        parent,
        facts,
        facts_set,
        &format!("{sits}\n{}", member.played_by),
    );

    // What stands at the foot of the page takes some of the introduction's lines.
    let lines = if open != comes {
        ask(parent, (seat, open), name, there[comes].introduction.name());
        10.0
    } else if let Arrival::UnableToCome(absence) = hall.arrival(seat) {
        cannot_come(parent, table, seat, name, &absence);
        7.0
    } else {
        12.0
    };
    let which = LongText::Introduction;
    let shows = (x, 690.0, width - 28.0, lines * which.line());
    let bar = (x + width - 12.0, 694.0, 12.0, lines * which.line() - 8.0);
    scrolling::column(parent, table, which, shows, bar, |column| {
        let set = set(37.0, 600, PALE).line(which.line());
        text(column, whole(), set, member.introduction.words());
    });
}

/// The way to have this member come tonight, and beside it what becomes of whoever would have.
fn ask(parent: &mut Parent, (seat, member): Who, asked: &str, instead_of: &str) {
    let (x, width) = ON_THE_BOARD;
    let (top, wide, high) = (1262.0, 490.0, 88.0);
    let ask = say::ask_tonight(asked);
    let room = wide - 60.0;
    let one_line = set(37.0, 900, NAVY).fitted_to(room, &ask);
    let node = centred(at(x, top, wide, high));
    Button::new("ask tonight", Press::AskInstead(seat, member))
        .draw(parent, node, Painted::at(Piece::WideCream, 0.4))
        .with_children(|button| match one_line.size >= 28.0 {
            true => placed(button, one_line, &ask),
            false => two_lines(button, set(28.0, 900, NAVY).line(33.0), room, &ask),
        });
    let left = x + wide + 30.0;
    let room = x + width - left;
    let beside = Node {
        align_items: AlignItems::Center,
        ..at(left, top, room, high)
    };
    parent
        .spawn((beside, Pickable::IGNORE))
        .with_children(|beside| {
            let other = say::another_evening(instead_of);
            two_lines(beside, set(32.0, 600, SOFT).line(41.0), room, &other);
        });
}

/// Words in two lines that are as short as they can be, and smaller where the longer one would be
/// wider than `room`.
fn two_lines(parent: &mut Parent, set: Type, room: f32, words: &str) {
    let set = set.scaled(set.two_line_scale(room, words));
    let (.., width) = set.two_lines(words);
    let width = width.ceil() + 1.0;
    let place = Node {
        max_width: px(width.min(room)),
        ..default()
    };
    text(parent, place, set, words);
}

/// Why a member is unable to come and what the owner can do, with the way to call them again.
fn cannot_come(parent: &mut Parent, table: &Table, seat: Seat, name: &str, absence: &Absence) {
    let (x, width) = ON_THE_BOARD;
    let high = 270.0;
    let foot = at(x - 12.0, FOOT - 6.0 - high, width + 24.0, high);
    parent
        .spawn((foot, painted_at(Piece::Sheet, 0.4)))
        .with_children(|foot| {
            let line = LongText::Absence.line();
            let shows = (34.0, 26.0, 580.0, 5.0 * line);
            let bar = (628.0, 30.0, 12.0, 5.0 * line - 8.0);
            let why = say::cannot_come(name, absence);
            scrolling::column(foot, table, LongText::Absence, shows, bar, |column| {
                let set = set(32.0, 600, PALE).line(line);
                text(column, whole(), set, &why);
            });
            let again = at(664.0, 85.0, 250.0, 100.0);
            let call = Button::new("call again", Press::CallAgain(seat));
            button(foot, Piece::CreamButton, again, (36.0, "Call again"), call);
        });
}
