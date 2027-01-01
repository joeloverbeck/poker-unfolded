//! The sheet between two hands, in the look of `art/rounds/05-overhaul` and the arrangement of
//! direction M of `art/rounds/02-evening`: the table drawn back into a picture, everyone's chips in
//! rows under it, and at the right how the hand came out and everything done and said so far, which
//! [`so_far`](crate::so_far) draws. Once the evening has ended, the same sheet has its totals.

use bevy::prelude::*;
use poker_unfolded::{Choice, Seat, View};
use poker_words::{self as say, YOU};
use running_evening::{Doing, Dozing, Ending, RunningEvening, Standing, State};

use crate::art::{Art, BEHIND_A_FACE, GOLD, LILAC, NAVY, ON_CLOSED, SHEET, WHITE};
use crate::buttons::Button;
use crate::lying::Laid;
use crate::named::{Control, Covers};
use crate::paint::{
    Parent, STILL, Type, at, centred, fitted_words, heading, paragraph, picture, placed, set,
    shaded, shaded_words, shape, text, words,
};
use crate::pause;
use crate::pieces::{Painted, Piece, large, mark, on_a_tag, painted, painted_at};
use crate::play::{Press, Table};
use crate::portraits::{self, Worn};
use crate::scrolling::{self, LongText, whole};
use crate::so_far::{self, RIGHT};
use crate::table;
use crate::talk::Talk;
use crate::warning::{Warning, warning, warns};

/// The frame around the table, how wide it is, and how round the corners of the picture in it are.
const FRAME: (f32, f32, f32, f32) = (56.0, 48.0, 1704.0, 964.0);
const RIM: f32 = 30.0;
const ROUND: f32 = 10.0;

/// What the picture lies in, and how large that is.
const INSIDE: Vec2 = Vec2::new(FRAME.2 - 2.0 * RIM, FRAME.3 - 2.0 * RIM);

/// How the whole table is drawn so that it is the picture.
pub struct Drawn {
    /// How far its middle is from that of the window, and how large it is drawn.
    pub off: Vec2,
    pub large: f32,
    /// How much of its height is in the picture. The rest is cut off above and below.
    pub high: f32,
}

pub const PICTURE: Drawn = {
    let large = INSIDE.x / STILL.x;
    Drawn {
        off: Vec2::new(
            FRAME.0 + RIM + 0.5 * (INSIDE.x - STILL.x),
            FRAME.1 + RIM + 0.5 * (INSIDE.y - STILL.y),
        ),
        large,
        high: INSIDE.y / (STILL.y * large),
    }
};

impl Drawn {
    /// Draws the whole table so far on its way to the picture.
    pub fn towards(&self, far: f32) -> UiTransform {
        let off = far * self.off;
        UiTransform {
            translation: Val2::px(off.x, off.y),
            scale: Vec2::splat(1.0.lerp(self.large, far)),
            ..default()
        }
    }

    /// Cuts the table off above and below so far on its way to the picture, and has what it holds keep its shape.
    pub fn cut_off(&self, far: f32) -> [UiTransform; 2] {
        let high = 1.0.lerp(self.high, far);
        [high, high.recip()].map(|high| UiTransform::from_scale(Vec2::new(1.0, high)))
    }

    /// Draws something on the table as large as in the window, and where it is there, once the table is the picture.
    pub fn undone(&self) -> UiTransform {
        let off = -self.off / self.large;
        UiTransform {
            translation: Val2::px(off.x, off.y),
            scale: Vec2::splat(self.large.recip()),
            ..default()
        }
    }
}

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
    let room = ImageNode {
        image_mode: NodeImageMode::Stretch,
        ..ImageNode::new(art.dim_room.clone())
    };
    parent
        .spawn((
            at(0.0, 0.0, STILL.x, STILL.y),
            room,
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

/// Whether the picture opens the table itself, as the hand left it. Of a hand that was cut short there is only the
/// picture.
pub fn opens_the_table(table: &Table) -> bool {
    table.view().settlement.is_some()
}

/// The whole table, smaller, in its frame.
fn the_table(parent: &mut Parent, art: &Art, table: &Table) {
    let (x, y, width, height) = FRAME;
    parent.spawn((at(x, y, width, height), painted_at(Piece::Sheet, 0.45)));
    // It is laid out as the whole table is in the window, and cut off and drawn smaller as on the way here. So both
    // are exactly the same picture.
    let whole = || at(0.0, 0.0, STILL.x, STILL.y);
    let cuts = Node {
        overflow: Overflow::clip(),
        ..whole()
    };
    let [cut, uncut] = PICTURE.cut_off(1.0);
    parent
        .spawn((
            whole(),
            PICTURE.towards(1.0),
            Pickable::IGNORE,
            Control("picture"),
        ))
        .with_children(|picture| {
            picture
                .spawn((cuts, cut, Pickable::IGNORE))
                .with_children(|inside| {
                    inside
                        .spawn((whole(), uncut, Pickable::IGNORE))
                        .with_children(|room| table::felt(room, art, table, &mut Laid::default()));
                });
        });
    on_the_picture(parent, table, opens_the_table(table));
}

/// What lies on the picture and its frame: its round corners, and what it is pressed for if it can be. It lies on the
/// table too that becomes the picture or comes out of it.
pub fn on_the_picture(parent: &mut Parent, table: &Table, can_be_pressed: bool) {
    let (x, y, width, height) = FRAME;
    let after = table.view().moment.hand;
    let see_it = Button::new("see the table", Press::ToTheTable { after });
    let looks = Painted::with(Piece::BlueTag);
    let mut frame = parent.spawn((at(x, y, width, height), Pickable::IGNORE));
    frame.with_children(|frame| {
        // It is cut with square corners. A line in the colour of the board covers them.
        let covers = ROUND - 1.0;
        let around = at(
            RIM - covers,
            RIM - covers,
            INSIDE.x + 2.0 * covers,
            INSIDE.y + 2.0 * covers,
        );
        let line = shape(around, ROUND + covers, Color::NONE, covers, SHEET);
        frame.spawn((line, Control("round corners")));
        if can_be_pressed {
            let node = centred(at(width - 330.0, height - 118.0, 266.0, 62.0));
            frame
                .spawn(see_it.cap(node, looks))
                .with_children(|label| placed(label, on_a_tag(Piece::BlueTag), "See the table"));
        }
    });
    if can_be_pressed {
        see_it.presses(&mut frame, looks);
    }
}

// ---- Everyone's chips ----

fn columns(parent: &mut Parent, headings: [&str; 3]) {
    for (right, heading) in COLUMNS.into_iter().zip(headings) {
        let place = Vec2::new(ROWS.0 + right, 1030.0);
        figure(parent, place, set(28.0, 700, WHITE), heading);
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
        _ if table.comes_back(seat) => state(row, Piece::BlueTag, "THINKING"),
        Doing::AtZero(Some(State::Thinking)) => state(row, Piece::BlueTag, "DECIDING"),
        Doing::Left { .. } => state(row, Piece::BlueTag, "LEFT"),
        _ if looks_for_words => state(row, Piece::BlueTag, "THINKING"),
        Doing::GoingHome => state(row, Piece::BlueTag, "GOING HOME"),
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
    // The owner's own has a gold line.
    let piece = if who.seat == YOU {
        Piece::GoldRow
    } else {
        Piece::Row
    };
    let ink = |colour| if who.gone { ON_CLOSED } else { colour };
    let mut row = parent.spawn((node, painted(piece)));
    row.with_children(|row| {
        face(row, &who);
        let x = 157.0;
        let name = if who.seat == YOU { "You" } else { who.name };
        let chips_width = set(figures[0].size, figures[0].weight, ink(figures[0].colour))
            .width_of(&figures[0].text);
        // Keep clear of column 0 (right-aligned at COLUMNS[0]) for any stack width, leaving room
        // even for a 4-digit stack in another row.
        let room = (COLUMNS[0] - x - chips_width - 24.0).clamp(0.0, 390.0);
        fitted_words(row, x, 12.0, room, heading(50.0, ink(WHITE), name), name);
        words(row, x, 76.0, set(28.0, 600, LILAC), small);
        for (right, it) in COLUMNS.into_iter().zip(figures) {
            let set = set(it.size, it.weight, ink(it.colour));
            figure(
                row,
                Vec2::new(right, (height - set.line) / 2.0),
                set,
                it.text,
            );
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
            size: 58.0,
            weight: 900,
            colour: GOLD,
        }
    }
}

/// A rival's face, or the first letter of the owner's name.
fn face(row: &mut Parent, who: &Person) {
    let fill = if who.seat == YOU { GOLD } else { BEHIND_A_FACE };
    let tile = Node {
        overflow: Overflow::clip(),
        ..centred(at(22.0, 16.0, 108.0, 108.0))
    };
    row.spawn(shape(tile, 14.0, fill, 0.0, Color::NONE))
        .insert(Control("face tile"))
        .with_children(|tile| match &who.portrait {
            _ if who.seat == YOU => {
                let letter: String = who.name.chars().take(1).collect();
                placed(tile, heading(72.0, NAVY, &letter), letter);
            }
            Some(portrait) => {
                picture(tile, portrait.on_a_tile(108.0), portrait.image.clone());
            }
            // Whoever has left leaves an empty tile.
            None => {}
        });
}

/// What somebody does now.
fn state(row: &mut Parent, piece: Piece, text: &str) {
    mark(row, piece, (1164.0, 43.0), text);
}

/// Somebody who has dozed off: the way to wake them, and under that the one to go on without them.
/// Each has a place of its own that nothing else ever takes. After an attempt that failed, why it did
/// stands where the label was.
fn asleep(row: &mut Parent, table: &Table, (seat, name): (Seat, &str), dozing: &Dozing) {
    match dozing {
        Dozing::NotWoken(why) => {
            let which = LongText::NotWoken(seat);
            let (x, y, height) = (1136.0, 10.0, 4.0 * which.line());
            let (shows, bar) = ((x, y, 236.0, height), (x + 244.0, y, 12.0, height));
            let says = say::not_woken(why.as_ref());
            let middle = Vec2::new(x + 0.5 * shows.2, y + 0.5 * height);
            warning(row, Warning::NotWoken(seat), &says, middle, |row| {
                scrolling::column(row, table, which, shows, bar, |column| {
                    let set = set(24.0, 700, WHITE).line(which.line());
                    text(column, whole(), set, &says);
                });
            });
        }
        _ => state(row, Piece::PlumTag, "DOZED OFF"),
    }
    let after = table.view().moment.hand;
    let wake = Button::new("wake", Press::Wake(seat));
    match dozing {
        Dozing::BeingWoken => {
            let title = format!("Waking {name}\u{2026}");
            way_on(
                row,
                13.0,
                Piece::ClosedButton,
                &title,
                wake.closes("waking"),
            );
        }
        _ => way_on(row, 13.0, Piece::GoldTag, &format!("Wake {name}"), wake),
    }
    let go_on = Button::new("go on without", Press::GoOnWithout { after, seat });
    way_on(row, 71.0, Piece::BlueTag, "Go on without them", go_on);
}

/// One of the two buttons beside somebody who has dozed off.
fn way_on(row: &mut Parent, y: f32, piece: Piece, title: &str, button: Button) {
    let (x, width) = (1400.0, 274.0);
    let set = set(27.0, 800, piece.ink())
        .fitted_to(width - 44.0, title)
        .own_line();
    button
        .draw(row, centred(at(x, y, width, 56.0)), Painted::with(piece))
        .with_children(|button| placed(button, set, title));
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
        ..at(1164.0, 0.0, 510.0, 140.0)
    };
    row.spawn((line, Pickable::IGNORE)).with_children(|line| {
        let label = Node {
            height: px(64),
            padding: UiRect::horizontal(px(36)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        };
        let gold = Piece::GoldTag;
        Button::new(name, press)
            .draw(line, label, Painted::with(gold))
            .with_children(|label| placed(label, set(29.0, 800, gold.ink()), text));
        if !note.is_empty() {
            placed(line, set(28.0, 600, LILAC), note);
        }
    });
}

// ---- At the right ----

/// How the hand came out, in words.
fn result(parent: &mut Parent, table: &Table) {
    let (x, width) = RIGHT;
    let view = table.view();
    let after = format!("AFTER HAND {}", view.moment.hand);
    shaded_words(parent, x, 52.0, set(30.0, 900, GOLD), after);
    // Two lines show, and three pots can need more.
    let shows = (x, 98.0, width - 36.0, 136.0);
    // It begins a little lower, clear of Pause.
    let bar = (x + width - 12.0, 106.0, 12.0, 128.0);
    scrolling::column(parent, table, LongText::Result, shows, bar, |column| {
        for won in say::result(view) {
            let whole = Node {
                flex_shrink: 0.0,
                ..default()
            };
            let set = how_it_came_out(&won);
            paragraph(column, whole, set, set, &won).insert(shaded(set));
        }
    });
}

/// How what came out of a hand or of the evening is set.
fn how_it_came_out(words: &str) -> Type {
    heading(60.0, WHITE, words).line(LongText::Result.line())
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
    let deals = Button::new("deal", Press::Deal { after });
    if evening.deal_waits() {
        let title = format!("Hand {} is next", after + 1);
        let press = Button::new("take back", Press::TakeBackTheDeal { after }).counts_as("deal");
        let unread = table.unread().map(|line| standings[&line.by].name.as_str());
        let note = say::deal_waits(&wait, unread);
        // It has the gold line of what the owner has chosen.
        button(parent, DEAL, Piece::GoldRow, (&title, &note), press);
    } else if chips == 0 || everyone_going {
        let why = if everyone_going {
            "Everybody else is going home."
        } else {
            "You have no chips left. Buy in again, or leave."
        };
        let closed = deals.closes("deal, closed");
        button(parent, DEAL, Piece::ClosedButton, (&deal, why), closed);
    } else {
        let note = match (&table.refusal, &wait[..]) {
            (Some(why), _) => why.clone(),
            (None, []) => "everyone is ready".to_owned(),
            (None, wait) if has_to_wake => say::starts_once_ready(wait),
            (None, wait) => say::starts_once(wait),
        };
        let note_of_it = button(parent, DEAL, Piece::WideCoral, (&deal, &note), deals);
        if table.refusal.is_some() {
            let warns = warns(Warning::NotDealt, &note);
            parent.commands().entity(note_of_it).insert(warns);
        }
    }
    let press = Button::new("leave", Press::AskToEnd);
    let (leave, note) = (
        format!("Leave with {chips}"),
        "ends the evening for everyone",
    );
    button(parent, LEAVE, Piece::WideCream, (&leave, note), press);
}

/// How the evening came out for the owner, and the way out of the window.
fn the_end(parent: &mut Parent, table: &Table, ending: &Ending) {
    let (x, width) = RIGHT;
    shaded_words(parent, x, 52.0, set(30.0, 900, GOLD), "THE EVENING IS OVER");
    let account = &ending.accounts[&YOU];
    let how = say::how_you_leave(account.taken_away.unwrap_or(0), account.net().unwrap_or(0));
    let title = how_it_came_out(&how);
    let mut said = vec![(how, title)];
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
            paragraph(column, whole, *set_, *set_, text).insert(shaded(*set_));
        }
    });
    let press = Button::new("close", Press::Leave);
    let note = "closes the window";
    button(parent, LEAVE, Piece::WideCream, ("Good night", note), press);
}

/// A button at the right, and its note.
fn button(parent: &mut Parent, y: f32, piece: Piece, words: (&str, &str), press: Button) -> Entity {
    let (x, width) = RIGHT;
    let place = ((x, y, width, BUTTON), 58.0, 1.0);
    large(parent, piece, place, words, press)
}
