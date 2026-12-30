//! The sheet between two hands, direction M of `art/rounds/02-evening`: the table drawn back into a
//! picture, everyone's chips in rows under it, and at the right how the hand came out and
//! everything done and said so far, which [`so_far`](crate::so_far) draws. Once the evening has ended, the same sheet
//! has its totals.

use bevy::prelude::*;
use poker_unfolded::{Choice, Seat, View};
use poker_words::{self as say, YOU};
use running_evening::{Doing, Dozing, Ending, RunningEvening, Standing, State};

use crate::art::{self, Art, CORAL, CORAL_WORDS, FOLDED, GOLD, GREY_LILAC, LILAC, NAVY, WHITE};
use crate::named::{Control, Covers};
use crate::paint::{
    CORAL_BUTTON, Look, Parent, STILL, Type, at, centred, fitted_words, glass, large, paragraph,
    picture, placed, set, shape, text, words,
};
use crate::pause;
use crate::play::{Press, Table, pressed};
use crate::portraits::{self, Worn};
use crate::scrolling::{self, LongText, whole};
use crate::so_far::{self, RIGHT};
use crate::table;
use crate::talk::Talk;

/// The frame around the table, how wide its line is, and how round its corners are.
const FRAME: (f32, f32, f32, f32) = (56.0, 48.0, 1704.0, 964.0);
const RIM: f32 = 6.0;
const ROUND: f32 = 40.0;

/// The rows: their left edge, the top of the first, their width and height, and the way from one to
/// the next.
const ROWS: (f32, f32, f32, f32) = (64.0, 1077.0, 1689.0, 140.0);
const ROW_TO_ROW: f32 = 152.0;

/// Where the three columns of figures end, from the left edge of the rows.
const COLUMNS: [f32; 3] = [729.0, 920.0, 1110.0];

/// The two large buttons at the right: their tops, and their height.
const DEAL: f32 = 1362.0;
const LEAVE: f32 = 1530.0;
const BUTTON: f32 = 145.0;

pub fn sheet(parent: &mut Parent, art: &Art, table: &Table, talk: &Talk) {
    let evening = &table.underway().evening;
    parent
        .spawn((
            at(0.0, 0.0, STILL.x, STILL.y),
            BackgroundColor(NAVY),
            BackgroundGradient::from(ground(0.0)),
            Pickable::default(),
            Covers,
            Control("sheet"),
        ))
        .with_children(|sheet| {
            the_table(sheet, art, table);
            let standings = evening.standings();
            match evening.ending() {
                Some(ending) => {
                    columns(sheet, ["bought in", "taken away", "net"]);
                    for (index, (seat, standing)) in standings.iter().enumerate() {
                        let who = (*seat, standing);
                        total(sheet, art, table, index, who, &ending);
                    }
                    the_end(sheet, table, &ending);
                }
                None => {
                    columns(sheet, ["chips", "this hand", "tonight"]);
                    let looks = table.looks_for_words().map(|(seat, _)| seat);
                    for (index, (seat, standing)) in standings.iter().enumerate() {
                        let looks = looks == Some(*seat);
                        row(sheet, art, table, index, (*seat, standing), looks);
                    }
                    result(sheet, table);
                    pause::on_the_sheet(sheet);
                    go_on(sheet, table, evening);
                }
            }
            so_far::on_the_sheet(sheet, table, talk);
        });
}

// ---- The table as a picture ----

/// The colour behind everything, which darkens from the top of the still down. It is for a box that
/// begins at `top`, and takes the same colour there that the whole sheet has.
fn ground(top: f32) -> LinearGradient {
    let stops = [
        (0.0, Color::srgb_u8(0x2b, 0x17, 0x45)),
        (STILL.y / 2.0, Color::srgb_u8(0x1a, 0x10, 0x33)),
        (STILL.y, art::DEEP_NAVY),
    ];
    let stops = stops.map(|(y, colour)| ColorStop::new(colour, px(y - top)));
    LinearGradient::to_bottom(stops.into())
}

/// The whole table, smaller. It opens the table itself as the hand left it, unless that hand was
/// cut short: then there is only this picture of it.
fn the_table(parent: &mut Parent, art: &Art, table: &Table) {
    let view = table.view();
    let (x, y, width, height) = FRAME;
    let inside = Vec2::new(width, height) - Vec2::splat(2.0 * RIM);
    let frame = Node {
        overflow: Overflow::clip(),
        ..at(x, y, width, height)
    };
    let mut frame = parent.spawn(shape(frame, ROUND, NAVY, RIM, NAVY));
    frame.with_children(|frame| {
        // It is laid out at its own size around the middle of the frame, and drawn smaller.
        let corner = (inside - STILL) / 2.0;
        frame
            .spawn((
                at(corner.x, corner.y, STILL.x, STILL.y),
                UiTransform::from_scale(Vec2::splat(inside.x / STILL.x)),
                Pickable::IGNORE,
                Control("picture"),
            ))
            .with_children(|room| table::felt(room, art, table));
        if view.settlement.is_some() {
            let pill = centred(at(inside.x - 294.0, inside.y - 88.0, 266.0, 60.0));
            frame
                .spawn(glass(pill, 30.0, (NAVY, 0.8), (2.0, 0.4)))
                .with_children(|pill| placed(pill, set(27.0, 700, WHITE), "See the table"));
        }
    });
    if view.settlement.is_some() {
        let after = view.moment.hand;
        frame.insert(pressed("see the table", Press::ToTheTable { after }));
    }
    // A frame cuts what is in it with square corners. So the ground is drawn over them once more,
    // as wide a line as covers them, and the rim lies on its inner edge.
    let wide = 20.0;
    let around = |by: f32| at(x - by, y - by, width + 2.0 * by, height + 2.0 * by);
    parent
        .spawn(shape(
            around(wide - 1.0),
            ROUND + wide - 1.0,
            Color::NONE,
            wide,
            NAVY,
        ))
        .insert(BorderGradient::from(ground(y - wide + 1.0)));
    let honey = Color::srgb_u8(0xc9, 0x82, 0x40);
    parent.spawn(shape(around(0.0), ROUND, Color::NONE, RIM, honey));
}

// ---- Everyone's chips ----

fn columns(parent: &mut Parent, headings: [&str; 3]) {
    for (right, heading) in COLUMNS.into_iter().zip(headings) {
        let place = Vec2::new(ROWS.0 + right, 1030.0);
        figure(parent, place, set(28.0, 700, LILAC), heading);
    }
}

/// One line that ends at this place.
fn figure(parent: &mut Parent, right: Vec2, set: Type, text: impl Into<String>) {
    let node = Node {
        justify_content: JustifyContent::End,
        ..at(right.x - 400.0, right.y, 400.0, set.line)
    };
    parent
        .spawn((node, Pickable::IGNORE))
        .with_children(|column| placed(column, set, text));
}

/// How somebody stands between two hands, and what they do now, such as that they look for
/// something to say.
fn row(
    parent: &mut Parent,
    art: &Art,
    table: &Table,
    index: usize,
    (seat, standing): (Seat, &Standing),
    looks_for_words: bool,
) {
    let dozing = table.dozing(seat);
    let small = match standing.doing {
        _ if seat == YOU => format!("bought in for {}", standing.account.total_buy_ins()),
        _ if let Some(dozing) = &dozing => say::asleep(dozing).to_owned(),
        _ if table.comes_back(seat) => say::COMING_BACK.to_owned(),
        Doing::Staying => "staying".to_owned(),
        Doing::ToppedUp(chips) => format!("topped up {chips}"),
        Doing::BoughtInAgain(chips) => format!("bought in again for {chips}"),
        Doing::AtZero(None) => "no chips left".to_owned(),
        Doing::AtZero(Some(_)) => "buy in again, or go home?".to_owned(),
        Doing::GoingHome => "going home".to_owned(),
        Doing::Left { after_hand } => format!("left after hand {after_hand}"),
    };
    let this_hand = standing.this_hand.map_or(String::new(), say::change);
    let figures = [
        Figure::large(standing.chips.to_string()),
        Figure::plain(this_hand),
        Figure::plain(say::change(standing.tonight())),
    ];
    let gone = matches!(standing.doing, Doing::Left { .. });
    let who = Person {
        seat,
        name: &standing.name,
        portrait: portraits::portrait(table, art, seat),
        gone,
    };
    person(parent, index, who, &small, figures).with_children(|row| match standing.doing {
        _ if seat == YOU => your_chips(row, table.view()),
        _ if let Some(dozing) = &dozing => asleep(row, table, (seat, &standing.name), dozing),
        _ if table.comes_back(seat) => state(row, "THINKING", FOLDED),
        Doing::AtZero(Some(State::Thinking)) => state(row, "DECIDING", CORAL),
        Doing::Left { .. } => state(row, "LEFT", FOLDED),
        _ if looks_for_words => state(row, "THINKING", FOLDED),
        Doing::GoingHome => state(row, "GOING HOME", FOLDED),
        _ => {}
    });
}

/// What somebody bought in for and took away, in chips.
fn total(
    parent: &mut Parent,
    art: &Art,
    table: &Table,
    index: usize,
    (seat, standing): (Seat, &Standing),
    ending: &Ending,
) {
    let small = match ending.left.get(&seat) {
        Some(hand) => format!("left after hand {hand}"),
        None => "stayed to the end".to_owned(),
    };
    let account = &ending.accounts[&seat];
    let figures = [
        Figure::plain(account.total_buy_ins().to_string()),
        Figure::plain(account.taken_away.unwrap_or(0).to_string()),
        Figure {
            size: 50.0,
            ..Figure::large(account.net().map_or(String::new(), say::change))
        },
    ];
    let who = Person {
        seat,
        name: &standing.name,
        portrait: portraits::portrait(table, art, seat),
        gone: false,
    };
    person(parent, index, who, &small, figures);
}

/// Whose row it is, by the name that the members call them, and whether they have gone home.
struct Person<'a> {
    seat: Seat,
    name: &'a str,
    /// Neither the owner nor whoever has left has one.
    portrait: Option<Worn>,
    gone: bool,
}

/// A row with a face, a name, a line under it, and three figures.
fn person<'a>(
    parent: &'a mut Parent,
    index: usize,
    who: Person,
    small: &str,
    figures: [Figure; 3],
) -> EntityCommands<'a> {
    let (x, y, width, height) = ROWS;
    let node = at(x, y + ROW_TO_ROW * index as f32, width, height);
    let stroke = 4.0;
    // The owner's own row is tinted and edged in gold.
    let (fill, line) = match who.seat {
        YOU => (Color::srgb_u8(0x36, 0x28, 0x32), GOLD),
        _ => [Color::srgb_u8(0x26, 0x20, 0x3a); 2].into(),
    };
    let ink = |colour| if who.gone { GREY_LILAC } else { colour };
    let mut row = parent.spawn(shape(node, 28.0, fill, stroke, line));
    row.with_children(|row| {
        // Places inside the row count from inside its line.
        face(row, &who, 14.0 - stroke, 12.0 - stroke);
        let x = 157.0 - stroke;
        let name = if who.seat == YOU { "You" } else { who.name };
        let chips_width = set(figures[0].size, figures[0].weight, ink(figures[0].colour))
            .width_of(&figures[0].text);
        // Keep clear of column 0 (right-aligned at COLUMNS[0]) for any stack width, leaving room
        // even for a 4-digit stack in another row.
        let room = (COLUMNS[0] - 157.0 - chips_width - 24.0).clamp(0.0, 390.0);
        fitted_words(
            row,
            x,
            10.0 - stroke,
            room,
            set(48.0, 800, ink(WHITE)),
            name,
        );
        words(row, x, 78.0 - stroke, set(30.0, 600, LILAC), small);
        for (right, it) in COLUMNS.into_iter().zip(figures) {
            let set = set(it.size, it.weight, ink(it.colour));
            let place = Vec2::new(right, (height - set.line) / 2.0) - Vec2::splat(stroke);
            figure(row, place, set, it.text);
        }
    });
    row
}

/// A number of chips in one of the columns.
struct Figure {
    text: String,
    size: f32,
    weight: u16,
    colour: Color,
}

impl Figure {
    fn plain(text: String) -> Self {
        Figure {
            text,
            size: 44.0,
            weight: 800,
            colour: WHITE,
        }
    }

    /// The one that counts most.
    fn large(text: String) -> Self {
        Figure {
            text,
            size: 66.0,
            weight: 900,
            colour: GOLD,
        }
    }
}

/// A rival's face, or the first letter of the owner's name.
fn face(row: &mut Parent, who: &Person, x: f32, y: f32) {
    let plum = Color::srgb_u8(0x6b, 0x3f, 0x57);
    let fill = if who.seat == YOU { GOLD } else { plum };
    let tile = Node {
        overflow: Overflow::clip(),
        ..centred(at(x, y, 116.0, 116.0))
    };
    row.spawn(shape(tile, 20.0, fill, 0.0, Color::NONE))
        .with_children(|tile| match &who.portrait {
            _ if who.seat == YOU => {
                let letter: String = who.name.chars().take(1).collect();
                placed(tile, set(72.0, 900, NAVY), letter);
            }
            Some(portrait) => {
                picture(
                    tile,
                    portrait.place_earlier(-22.0, -19.0, 160.0),
                    portrait.image.clone(),
                );
            }
            // Whoever has left leaves an empty tile.
            None => {}
        });
}

/// What somebody does now, in a pill.
fn state(row: &mut Parent, text: &str, fill: Color) {
    let pill = Node {
        width: Val::Auto,
        padding: UiRect::horizontal(px(26)),
        ..centred(at(1164.0, 40.0, 0.0, 52.0))
    };
    row.spawn(shape(pill, 26.0, fill, 0.0, Color::NONE))
        .with_children(|pill| placed(pill, set(27.0, 900, WHITE), text));
}

/// Somebody who has dozed off: the way to wake them, as direction M has it, and under that the one
/// to go on without them. Each has a place of its own that nothing else ever takes. After an
/// attempt that failed, why it did stands where the pill was.
fn asleep(row: &mut Parent, table: &Table, (seat, name): (Seat, &str), dozing: &Dozing) {
    match dozing {
        Dozing::NotWoken(why) => {
            let which = LongText::NotWoken(seat);
            let (x, y, height) = (1136.0, 6.0, 4.0 * which.line());
            let (shows, bar) = ((x, y, 242.0, height), (x + 250.0, y, 12.0, height));
            scrolling::column(row, table, which, shows, bar, |column| {
                let set = set(24.0, 700, CORAL_WORDS).line(which.line());
                text(column, whole(), set, &say::not_woken(why.as_ref()));
            });
        }
        _ => state(row, "DOZED OFF", FOLDED),
    }
    let after = table.view().moment.hand;
    match dozing {
        Dozing::BeingWoken => {
            let title = format!("Waking {name}\u{2026}");
            way_on(row, 8.0, GREY_LILAC, GREY_LILAC, &title).insert(Control("waking"));
        }
        _ => {
            let wake = pressed("wake", Press::Wake(seat));
            way_on(row, 8.0, GOLD, WHITE, &format!("Wake {name}")).insert(wake);
        }
    }
    let go_on = pressed("go on without", Press::GoOnWithout { after, seat });
    way_on(row, 70.0, GREY_LILAC, WHITE, "Go on without them").insert(go_on);
}

/// One of the two buttons beside somebody who has dozed off.
fn way_on<'a>(
    row: &'a mut Parent,
    y: f32,
    line: Color,
    ink: Color,
    title: &str,
) -> EntityCommands<'a> {
    let (x, width) = (1410.0, 262.0);
    let node = centred(at(x, y, width, 56.0));
    let set = set(28.0, 800, ink)
        .fitted_to(width - 38.0, title)
        .own_line();
    let mut button = row.spawn(shape(node, 28.0, NAVY, 3.0, line));
    button.with_children(|button| placed(button, set, title));
    button
}

/// What the owner can add to their own stack.
fn your_chips(row: &mut Parent, view: &View) {
    let after = view.moment.hand;
    let Some(choices) = &view.choices_between_hands else {
        return;
    };
    let (name, press, text, note) = match (&choices.top_up, &choices.rebuy) {
        (Choice::Offered(chips), _) => {
            let press = Press::TopUp { after };
            let full = view.members[&YOU].stack + chips;
            let (text, note) = (format!("Top up {chips}"), format!("back to {full}"));
            ("top up", press, text, note)
        }
        (_, Choice::Offered(chips)) => {
            let press = Press::BuyIn { after };
            (
                "buy in",
                press,
                format!("Buy in again for {chips}"),
                String::new(),
            )
        }
        _ => return,
    };
    let line = Node {
        align_items: AlignItems::Center,
        column_gap: px(26),
        ..at(1164.0, 0.0, 510.0, 132.0)
    };
    row.spawn((line, Pickable::IGNORE)).with_children(|line| {
        let pill = Node {
            height: px(70),
            padding: UiRect::horizontal(px(29)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        };
        line.spawn(shape(pill, 35.0, NAVY, 3.0, GOLD))
            .insert(pressed(name, press))
            .with_children(|pill| placed(pill, set(30.0, 800, WHITE), text));
        if !note.is_empty() {
            placed(line, set(30.0, 600, LILAC), note);
        }
    });
}

// ---- At the right ----

/// How the hand came out, in words.
fn result(parent: &mut Parent, table: &Table) {
    let (x, width) = RIGHT;
    let view = table.view();
    let heading = format!("AFTER HAND {}", view.moment.hand);
    words(parent, x, 52.0, set(30.0, 900, GOLD), heading);
    // Two lines show, and three pots can need more.
    let shows = (x, 98.0, width - 36.0, 136.0);
    // It begins a little lower, clear of the Pause pill.
    let bar = (x + width - 12.0, 106.0, 12.0, 128.0);
    let line = LongText::Result.line();
    let white = set(56.0, 900, WHITE).line(line);
    scrolling::column(parent, table, LongText::Result, shows, bar, |column| {
        for won in say::result(view) {
            let whole = Node {
                flex_shrink: 0.0,
                ..default()
            };
            paragraph(column, whole, white, white, &won);
        }
    });
}

/// "Deal", which is all that has to be pressed, and "Leave".
fn go_on(parent: &mut Parent, table: &Table, evening: &RunningEvening) {
    let view = table.view();
    let after = view.moment.hand;
    let sleeps = |seat| table.dozing(seat).is_some() || table.comes_back(seat);
    let standings = evening.standings();
    let others = standings.iter().filter(|(seat, _)| **seat != YOU);
    let wait = others.filter(|(seat, it)| matches!(it.doing, Doing::AtZero(_)) || sleeps(**seat));
    let everyone_going = evening.nobody_else_stays();
    let has_to_wake = wait.clone().any(|(seat, _)| sleeps(*seat));
    let wait: Vec<String> = wait.map(|(_, it)| it.name.clone()).collect();
    let chips = view.members[&YOU].stack;
    let deal = format!("Deal hand {}", after + 1);
    if evening.deal_waits() {
        let look = Look {
            fill: NAVY,
            line: GOLD,
            title: WHITE,
            note: GOLD,
            glows: false,
        };
        let title = format!("Hand {} is next", after + 1);
        let press = pressed("take back", Press::TakeBackTheDeal { after });
        let unread = table.unread().map(|line| standings[&line.by].name.as_str());
        let note = say::deal_waits(&wait, unread);
        button(parent, DEAL, &look, &title, &note, press);
    } else if chips == 0 || everyone_going {
        let look = Look {
            fill: art::mixed(NAVY, WHITE, 0.08),
            line: art::mixed(NAVY, WHITE, 0.33),
            title: GREY_LILAC,
            note: LILAC,
            glows: false,
        };
        let why = if everyone_going {
            "Everybody else is going home."
        } else {
            "You have no chips left. Buy in again, or leave."
        };
        button(parent, DEAL, &look, &deal, why, Control("deal, closed"));
    } else {
        let note = match (&table.refusal, &wait[..]) {
            (Some(why), _) => why.clone(),
            (None, []) => "everyone is ready".to_owned(),
            (None, wait) if has_to_wake => say::starts_once_ready(wait),
            (None, wait) => say::starts_once(wait),
        };
        let press = pressed("deal", Press::Deal { after });
        button(parent, DEAL, &CORAL_BUTTON, &deal, &note, press);
    }
    let press = pressed("leave", Press::AskToEnd);
    let (leave, note) = (
        format!("Leave with {chips}"),
        "ends the evening for everyone",
    );
    button(parent, LEAVE, &WHITE_BUTTON, &leave, note, press);
}

/// How the evening came out for the owner, and the way out of the window.
fn the_end(parent: &mut Parent, table: &Table, ending: &Ending) {
    let (x, width) = RIGHT;
    words(parent, x, 52.0, set(30.0, 900, GOLD), "THE EVENING IS OVER");
    let account = &ending.accounts[&YOU];
    let how = say::how_you_leave(account.taken_away.unwrap_or(0), account.net().unwrap_or(0));
    let mut said = vec![(how, set(56.0, 900, WHITE).line(LongText::Result.line()))];
    let body = set(34.0, 600, LILAC).line(48.0);
    if let Some(hand) = ending.unfinished {
        said.push((say::unfinished(hand), body));
    } else if table.is_arriving() {
        said.push(("No hand was dealt.".to_owned(), body));
    } else if ending.left.len() + 1 == ending.accounts.len() {
        said.push(("Everybody else has gone home.".to_owned(), body));
    }
    if let Some(why) = table.record_trouble() {
        said.push((say::record_not_finished(&why.to_string()), body));
    }
    let shows = (x, 98.0, width - 36.0, 420.0);
    let bar = (x + width - 12.0, 98.0, 12.0, 420.0);
    scrolling::column(parent, table, LongText::Result, shows, bar, |column| {
        for (index, (text, set_)) in said.iter().enumerate() {
            let whole = Node {
                flex_shrink: 0.0,
                margin: UiRect::top(px(if index > 0 { 24 } else { 0 })),
                ..default()
            };
            paragraph(column, whole, *set_, *set_, text);
        }
    });
    let press = pressed("close", Press::Leave);
    let note = "closes the window";
    button(parent, LEAVE, &WHITE_BUTTON, "Good night", note, press);
}

const WHITE_BUTTON: Look = Look {
    fill: WHITE,
    line: NAVY,
    title: NAVY,
    note: FOLDED,
    glows: false,
};

fn button(parent: &mut Parent, y: f32, look: &Look, title: &str, note: &str, press: impl Bundle) {
    let (x, width) = RIGHT;
    large(
        parent,
        at(x, y, width, BUTTON),
        28.0,
        look,
        title,
        note,
        press,
    );
}
