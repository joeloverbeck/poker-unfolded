//! The table itself: the room, the members in their places and the board, where
//! `art/rounds/05-overhaul` has them. The members sit behind the table's edge, with their name plates
//! on it. As in `art/rounds/08-pot-and-movement` their two cards stand beside the plate, on the side of
//! the main [`pot`](crate::pot) in the middle, which has the pan of each side pot beside it, and under the
//! plate hangs what they have put in during this betting round. Whoever deals has the
//! [`deck`](crate::deck). The owner's two cards and the five shared ones lie in one strip along the near
//! edge, which nothing at the table covers.
//!
//! At the end the rivals' cards lie face up beside their names, each pot stands at whoever won it, and the
//! cards that won the last one are edged in gold. Once the middle is empty, a headline there says the result. Nothing is
//! cleared away.
//!
//! While cards are [on their way](crate::moving), their places are empty, and what tells of them is as it was
//! before. While chips are, the numbers of whoever they come from or go to count them.
//!
//! Between hands the same table is the picture on the sheet. The place of somebody who has left is
//! empty in both.
//!
//! No board draws the table before the first hand. It is the same table with nothing dealt: no
//! deck, no pot, and at the place of whoever has not sat down only their name and how far they
//! have come.

use bevy::prelude::*;
use poker_unfolded::{Chips, Event, Help, Member, Seat, Status, View};
use poker_words::{self as say, YOU};
use running_evening::{Arrival, Dozing, State};

use crate::art::{self, Art, GOLD, GREY_LILAC, LILAC, NAVY, PALE_BLUE, WHITE};
use crate::cards::{self, Pose, edge};
use crate::chips;
use crate::deck;
use crate::gold::Gold;
use crate::lying::{Is, Laid, Looks};
use crate::named::Control;
use crate::outlined;
use crate::paint::{
    self, Parent, UPPER_EDGE, at, centred, covering, fitted_shaded_words, fitted_words, heading,
    picture, placed, set, shaded_words, shape, text,
};
use crate::pieces::{Piece, painted, painted_at};
use crate::play::{Press, Table, pressed};
use crate::portraits;
use crate::pot;
use crate::scrolling::{self, LongText, whole};
use crate::tossed::{Counts, GoesWith};
use crate::tossing::Counted;

/// The room and whoever sits in it, behind the table, which covers the lower edge of every portrait.
fn room(parent: &mut Parent, art: &Art, table: &Table) {
    let whole = || at(0.0, 0.0, paint::STILL.x, paint::STILL.y);
    picture(parent, whole(), art.room.clone());
    for (seat, (left, top, width)) in [
        (Seat::B, (-70.0, 98.0, 850.0)),
        (Seat::C, (1176.0, 186.0, 720.0)),
        (Seat::D, (2292.0, 98.0, 850.0)),
    ] {
        if let Some(portrait) = portraits::portrait(table, art, seat) {
            picture(parent, portrait.place(left, top, width), portrait.image);
        }
    }
    picture(parent, whole(), art.table.clone());
}

/// Whether this member has come to the table, if they still have to.
fn is_seated(table: &Table, seat: Seat) -> bool {
    table.arrival(seat).is_none_or(|it| it == Arrival::Seated)
}

/// The table as it is at the moment on show, with the words around it.
pub fn table(parent: &mut Parent, art: &Art, table: &Table, laid: &mut Laid) {
    felt(parent, art, table, laid);
    title(parent, table);
}

/// Everything that lies on the table, and whoever sits at it.
pub fn felt(parent: &mut Parent, art: &Art, table: &Table, laid: &mut Laid) {
    let (view, help) = (table.view(), table.help());
    // What tells of a card that is still on its way waits for it.
    let known = laid.before();
    let gold = match known {
        Some(before) => &before.gold,
        None => &Gold::on_the_table(view, help),
    };
    room(parent, art, table);
    let dealt = !table.is_arriving();
    if dealt {
        // Chips beside a pot pass behind the plates, the numbers and the cards.
        pot::draw(parent, art, table, laid);
    }
    for place in &RIVALS {
        let member = view.members.get(&place.seat);
        if let (Some(member), false) = (member, is_seated(table, place.seat)) {
            coming(parent, table, member, place);
            continue;
        }
        if let Some(member) = member.filter(|_| !table.has_left(place.seat)) {
            rival(parent, art, table, member, place, gold, laid);
        } else if let Some(member) = member.or(view.departed.get(&place.seat)) {
            // The cards that they showed lie there until the next hand, as the hand left them: they
            // are part of how it ended.
            revealed(parent, art, member, place, gold, laid);
        }
    }
    board(parent, art, view, gold, laid);
    // Help says the same in its rows. While chips fly back, the pot still stands where it goes.
    if !(table.help_open && help.outcome.is_some()) && laid.tossing().is_none() {
        headline(parent, view);
    }
    let help = known.map_or(help, |before| &before.help);
    you(parent, art, table, help, gold, laid);
    if dealt {
        // It lies over the end of the dealer's plate.
        deck::deck(parent, art, view, laid);
    }
}

fn title(parent: &mut Parent, table: &Table) {
    let (view, label) = (table.view(), table.label());
    let name = "The Side Pot";
    shaded_words(parent, 44.0, 19.0, heading(54.0, WHITE, name), name);
    let hand = match table.is_arriving() {
        true => "before the first hand".to_owned(),
        false => format!("Hand {}", view.moment.hand),
    };
    let blinds = &view.blinds;
    let blinds = format!("Blinds {} / {} \u{b7} {hand}", blinds.small, blinds.big);
    shaded_words(parent, 46.0, 86.0, set(28.0, 600, WHITE), blinds);
    // The boards have no such label. It is one of those at the right.
    let label_box = Node {
        width: Val::Auto,
        min_width: px(226),
        padding: UiRect::horizontal(px(28)),
        ..centred(at(376.0, UPPER_EDGE.0, 0.0, UPPER_EDGE.1))
    };
    parent
        .spawn((label_box, painted(Piece::BlueTag)))
        .with_children(|it| placed(it, set(27.0, 700, WHITE), label.pill));
    shaded_words(parent, 46.0, 124.0, set(24.0, 600, WHITE), &*label.line);
}

/// Where a rival's things lie.
struct Place {
    seat: Seat,
    /// The top left corner of their plate.
    plate: Vec2,
    /// The middle of their two cards face down.
    covered: Vec2,
    /// The two cards once they are shown.
    cards: [Vec2; 2],
}

impl Place {
    /// Where their plate lies.
    fn on_the_edge(&self) -> (f32, f32, f32, f32) {
        (self.plate.x, self.plate.y, PLATE.x, PLATE.y)
    }

    /// How it is with whoever sits here once they have dozed off. The picture on the sheet has none
    /// of it, because their row there has.
    fn dozing(&self, table: &Table) -> Option<Dozing> {
        table.dozing(self.seat).filter(|_| !table.at_the_sheet())
    }
}

const RIVALS: [Place; 3] = [
    Place {
        seat: Seat::B,
        plate: Vec2::new(160.0, 1104.0),
        covered: Vec2::new(672.0, 1147.0),
        cards: [Vec2::new(622.0, 1092.0), Vec2::new(743.0, 1092.0)],
    },
    Place {
        seat: Seat::C,
        plate: Vec2::new(1316.0, 1034.0),
        covered: Vec2::new(1828.0, 1077.0),
        cards: [Vec2::new(1778.0, 1046.0), Vec2::new(1899.0, 1046.0)],
    },
    Place {
        seat: Seat::D,
        plate: Vec2::new(2472.0, 1104.0),
        covered: Vec2::new(2400.0, 1147.0),
        cards: [Vec2::new(2224.0, 1092.0), Vec2::new(2345.0, 1092.0)],
    },
];

/// How wide and how high a rival's plate is.
pub const PLATE: Vec2 = Vec2::new(440.0, 86.0);

/// Where the two cards of whoever sits here lie while they hold them.
pub fn held_by(seat: Seat) -> [Pose; 2] {
    if let Some(place) = RIVALS.iter().find(|it| it.seat == seat) {
        return cards::covered(place.covered);
    }
    let (left_edges, top) = YOUR_CARDS;
    left_edges.map(|left| cards::YOURS.pose(Vec2::new(left, top)))
}

/// The owner's plate, which makes room for the deck while they deal.
const YOUR_PLATE: (f32, f32, f32, f32) = (36.0, 1364.0, 330.0, 86.0);
const YOUR_PLATE_WHILE_DEALING: (f32, f32, f32, f32) = (96.0, 1364.0, 270.0, 86.0);

/// Above the owner's plate their label and their commitment stand on one line: its top, and how wide it
/// may get.
const ABOVE_YOURS: (f32, f32) = (1300.0, 402.0);

/// The owner's two cards: the left edge of each, and their top.
const YOUR_CARDS: ([f32; 2], f32) = ([560.0, 814.0], 1378.0);

/// How far the words on a plate stay away from its ends, and on the owner's shorter one.
const PLATE_ENDS: f32 = 46.0;
const SHORT_PLATE_ENDS: f32 = 35.0;

/// A number of chips at a member's place.
#[derive(Clone, Copy)]
struct Number {
    chips: Chips,
    /// The most that it says while chips are on their way. It has room for that.
    most: Chips,
    /// What it counts meanwhile.
    counts: Option<Counts>,
}

impl Number {
    /// This many chips at rest, if they are what this member has of these.
    fn of(laid: &Laid, seat: Seat, what: Counted, chips: Chips) -> Self {
        let counting = laid.tossing().filter(|it| it.whose() == seat);
        Number {
            chips,
            most: counting.map_or(chips, |it| it.most(what)),
            counts: counting.map(|_| Counts(what)),
        }
    }

    /// Its words, in a parent that places them.
    fn placed(self, parent: &mut Parent, set: paint::Type) {
        let node = Node {
            flex_shrink: 0.0,
            ..default()
        };
        let words = (Text::new(self.chips.to_string()), TextLayout::no_wrap());
        let mut text = parent.spawn((node, words, set.font(), Pickable::IGNORE));
        if let Some(counts) = self.counts {
            text.insert(counts);
        }
    }
}

/// A plate with a name and, once they have sat down, the chips behind it, which end at its right.
/// The name takes the room that they leave.
fn plate(
    parent: &mut Parent,
    piece: Piece,
    (x, y, width, height): (f32, f32, f32, f32),
    ends: f32,
    (name, ink): (&str, Color),
    stack: Option<Number>,
) {
    parent.spawn((at(x, y, width, height), painted(piece)));
    let room = width - 2.0 * ends;
    let large = set(48.0, 800, ink);
    let top = y + 0.5 * (height - large.line);
    let most = stack.map(|stack| stack.most.to_string());
    let most = most.unwrap_or_default();
    // Even when all four stacks end up here, leave room for the name and the gap.
    let gap = if stack.is_none() { 0.0 } else { 20.0 };
    let gold = set(48.0, 900, GOLD)
        .fitted_to(0.6 * (room - gap), &most)
        .own_line();
    let taken = gold.width_of(&most);
    if let Some(stack) = stack {
        let stack_top = y + 0.5 * (height - gold.line);
        let to_the_right = Node {
            justify_content: JustifyContent::End,
            ..at(x + ends + room - taken, stack_top, taken, gold.line)
        };
        let mut line = parent.spawn((to_the_right, Pickable::IGNORE));
        line.with_children(|line| stack.placed(line, gold));
    }
    fitted_words(parent, x + ends, top, room - taken - gap, large, name);
}

/// The plate of somebody who has not sat down: their name, and how far they have come.
fn coming(parent: &mut Parent, table: &Table, member: &Member, place: &Place) {
    let who = (&*member.name, GREY_LILAC);
    plate(
        parent,
        Piece::Plate,
        place.on_the_edge(),
        PLATE_ENDS,
        who,
        None,
    );
    let arrival = table.arrival(place.seat);
    let Some(text) = arrival.as_ref().and_then(say::arrival) else {
        return;
    };
    let piece = match arrival {
        Some(Arrival::UnableToCome(_)) => NOT_PLAYING,
        _ => BUSY,
    };
    labels(parent, table, place, |labels| {
        label(labels, piece, text, 0.0);
    });
}

/// The way to wake whoever sits here, beside the label that they have dozed off, or that they have
/// folded or are all-in, which whoever is out of the hand keeps. An attempt that runs
/// is on show in its place, and one that has failed says why above the plate.
fn wake(labels: &mut Parent, dozing: &Dozing, seat: Seat) {
    match dozing {
        Dozing::BeingWoken => label(labels, BUSY, "Waking\u{2026}", 0.0).insert(Control("waking")),
        _ => label(labels, YOURS, "Wake", 0.0).insert(pressed("wake", Press::Wake(seat))),
    };
}

/// Why whoever sits here could not be woken, above their label.
fn not_woken(parent: &mut Parent, table: &Table, place: &Place) {
    let Some(Dozing::NotWoken(why)) = place.dozing(table) else {
        return;
    };
    let which = LongText::NotWoken(place.seat);
    let Vec2 { x, y } = place.plate - Vec2::new(0.0, ABOVE_THE_PLATE + 128.0);
    // Its frame is thin, so that three lines have room in it.
    parent.spawn((at(x, y, PLATE.x, 120.0), painted_at(Piece::Sheet, 0.26)));
    let (shows, bar) = (
        (x + 28.0, y + 15.0, PLATE.x - 70.0, 3.0 * which.line()),
        (x + PLATE.x - 34.0, y + 15.0, 12.0, 3.0 * which.line()),
    );
    scrolling::column(parent, table, which, shows, bar, |column| {
        let set = set(24.0, 700, WHITE).line(which.line());
        text(column, whole(), set, &say::not_woken(why.as_ref()));
    });
}

fn rival(
    parent: &mut Parent,
    art: &Art,
    table: &Table,
    member: &Member,
    place: &Place,
    gold: &Gold,
    laid: &mut Laid,
) {
    let looks = table.looks_for_words().map(|it| (it.0, State::Thinking));
    let waited_for = table.waits_for().or(looks);
    let waited_for = waited_for.filter(|(seat, _)| *seat == place.seat);
    let waited_for = waited_for.map(|(_, how)| how);
    let is_next = table.view().decision;
    let is_next = is_next.is_some_and(|it| it.seat == place.seat);
    // Nobody is asked to decide before the talk is over.
    let deciding = is_next && !table.stops_for_the_talk();
    let stack = Number::of(laid, place.seat, Counted::Stack, member.stack);
    let (who, stack) = ((&*member.name, WHITE), Some(stack));
    plate(
        parent,
        Piece::Plate,
        place.on_the_edge(),
        PLATE_ENDS,
        who,
        stack,
    );
    let sleeps = table.dozing(place.seat).is_some();
    let bought = bought_in(table, place.seat).map(|chips| format!("BOUGHT IN {chips}"));
    let on_the_plate = match waited_for {
        // Whoever has just bought in, folded or put everything in keeps that mark.
        _ if bought.is_some() => None,
        _ if is_out(member) => None,
        _ if sleeps => Some((NOT_PLAYING, "Dozed off")),
        _ if table.comes_back(place.seat) => Some((BUSY, "Coming back")),
        // Without a decision in the hand it is about something to say, or about buying in again.
        // Beside the talk stands who looks for words, and on the sheet who has to buy in.
        Some(State::Thinking) if !deciding => Some((BUSY, "Thinking")),
        _ => None,
    };
    labels(parent, table, place, |labels| {
        match (on_the_plate, &bought) {
            (Some((piece, text)), _) => drop(label(labels, piece, text, 0.0)),
            (None, Some(bought)) => drop(label(labels, BUSY, bought, 1.0)),
            (None, None) => mark(labels, member, deciding, (BUSY, "Deciding")),
        }
    });
    not_woken(parent, table, place);
    if let Some(chips) = commitment_on_show(table.view(), place.seat, laid) {
        let Vec2 { x, y } = place.plate;
        let under = centred(at(x, y + UNDER_THE_PLATE, PLATE.x, NUMBER));
        parent
            .spawn((under, Pickable::IGNORE))
            .with_children(|under| commitment(under, art, (150.0, 300.0), chips));
    }

    // Whoever wins because everybody else folded has no cards beside their name either.
    let is_won = table.view().settlement.is_some();
    if member.revealed_cards.is_some() {
        revealed(parent, art, member, place, gold, laid);
    } else if member.holds_concealed_cards && member.status != Status::Folded && !is_won {
        for (index, pose) in cards::covered(place.covered).into_iter().enumerate() {
            laid.lay(
                parent,
                art,
                Is::Rivals(place.seat, index),
                Looks::Back(pose),
            );
        }
    }
}

/// How many chips somebody who had lost everything has bought since, until the owner goes on to the sheet.
fn bought_in(table: &Table, seat: Seat) -> Option<Chips> {
    if table.at_the_sheet() || table.back_at_the_table() {
        return None;
    }
    let history = table.view().history.iter();
    history.rev().find_map(|event| match event {
        Event::Rebought { seat: who, amount } if *who == seat => Some(*amount),
        _ => None,
    })
}

/// A member's commitment, if there is one to show. The game keeps it until the first pot is awarded, but
/// no betting round goes on once the cards are shown.
fn commitment_on_show(view: &View, seat: Seat, laid: &Laid) -> Option<Number> {
    let shown = |event: &Event| matches!(event, Event::Showdown { .. });
    let goes_on = !view.history.iter().any(shown);
    let chips = view.members[&seat].commitment;
    let number = Number::of(laid, seat, Counted::Commitment, chips);
    (goes_on && number.most > 0).then_some(number)
}

/// The label with a commitment and a chip beside it. It is at least so wide, and gets wider up to so much
/// before the digits get smaller.
fn commitment(parent: &mut Parent, art: &Art, (least, most): (f32, f32), chips: Number) {
    const GAP: f32 = 9.0;
    const ENDS: f32 = 8.0;
    let room = most - 2.0 * ENDS - chips::SIGN - GAP;
    let set = set(36.0, 900, WHITE).fitted_to(room, &chips.most.to_string());
    let label = Node {
        height: px(NUMBER),
        min_width: px(least),
        padding: UiRect::horizontal(px(ENDS)),
        column_gap: px(GAP),
        flex_shrink: 0.0,
        ..of_a_label()
    };
    let mut label = parent.spawn((label, painted(Piece::BlueTag), Control("commitment")));
    if let Some(Counts(what)) = chips.counts {
        label.insert(GoesWith(what));
    }
    label.with_children(|label| {
        chips::sign(label, art);
        chips.placed(label, set.own_line());
    });
}

/// The cards that a rival has shown.
fn revealed(
    parent: &mut Parent,
    art: &Art,
    member: &Member,
    place: &Place,
    gold: &Gold,
    laid: &mut Laid,
) {
    let cards = member.revealed_cards.into_iter().flatten();
    for (index, (card, corner)) in cards.zip(place.cards).enumerate() {
        let is = Is::Rivals(place.seat, index);
        let looks = Looks::Card {
            corner,
            face: &cards::SHOWN,
            card,
            edge: gold.edge(is),
            dimmed: false,
        };
        laid.lay(parent, art, is, looks);
    }
}

/// Whether somebody has folded or has no chips left to play with. A member who has won or got chips
/// back since going all-in has chips again.
fn is_out(member: &Member) -> bool {
    match member.status {
        Status::Folded => true,
        Status::AllIn => member.stack == 0,
        Status::In => false,
    }
}

/// The label on a plate: folded, all-in, or as given for whoever decides.
fn mark(labels: &mut Parent, member: &Member, deciding: bool, decides: (Piece, &str)) {
    let ((piece, text), spacing) = match member.status {
        Status::Folded => ((NOT_PLAYING, "FOLDED"), 1.0),
        Status::AllIn if is_out(member) => ((Piece::PlumTag, "ALL-IN"), 1.0),
        Status::AllIn => return,
        Status::In if deciding => (decides, 0.0),
        Status::In => return,
    };
    label(labels, piece, text, spacing);
}

/// The labels of somebody who is doing something, of somebody who takes no part, and of what is the
/// owner's to do. Each says so in words as well.
const BUSY: Piece = Piece::GreenTag;
const NOT_PLAYING: Piece = Piece::BlueTag;
const YOURS: Piece = Piece::GoldTag;

/// How high a label is, how far it stands out above the plate that it sits on, and how far apart two on
/// one plate are.
const LABEL: f32 = 48.0;
const ABOVE_THE_PLATE: f32 = 32.0;
const BETWEEN_LABELS: f32 = 14.0;

/// How high the label with a commitment is, and how far below the top of a rival's plate it hangs.
const NUMBER: f32 = 58.0;
const UNDER_THE_PLATE: f32 = 68.0;

/// The labels in the middle of the upper edge of a rival's plate: how it is with them, and beside that
/// the way to wake them if they sleep.
fn labels(parent: &mut Parent, table: &Table, place: &Place, how_it_is: impl FnOnce(&mut Parent)) {
    let dozing = place.dozing(table);
    let Vec2 { x, y } = place.plate;
    let row = Node {
        column_gap: px(BETWEEN_LABELS),
        ..centred(at(x, y - ABOVE_THE_PLATE, PLATE.x, LABEL))
    };
    parent
        .spawn((row, Pickable::IGNORE))
        .with_children(|labels| {
            how_it_is(labels);
            if let Some(dozing) = &dozing {
                wake(labels, dozing, place.seat);
            }
        });
}

fn of_a_label() -> Node {
    Node {
        height: px(LABEL),
        padding: UiRect::horizontal(px(20)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn label<'a>(labels: &'a mut Parent, piece: Piece, text: &str, spacing: f32) -> EntityCommands<'a> {
    let set = set(26.0, 900, piece.ink()).spaced(spacing);
    let mut label = labels.spawn((of_a_label(), painted(piece)));
    label.with_children(|label| placed(label, set, text));
    label
}

/// The middle of the headline, how wide it may get, and how high its middle is with one line and with more. The
/// boards give the upper edge of each line, which is a quarter higher than its letters are large.
const HEADLINE: (f32, f32) = (1636.0, 1010.0);
const ONE_LINE: f32 = 1360.0;
const MORE_LINES: f32 = 1352.0;

/// Who won what, in the middle once it is empty. One line is as large as fits. Several share the height that two
/// have, and where names are so long that two lines for each win are larger, each has two.
fn headline(parent: &mut Parent, view: &View) {
    let wins = say::headline(view);
    if wins.is_empty() {
        return;
    }
    let Headline { size, apart, lines } = Headline::of(&wins);
    let set = heading(size, WHITE, &wins.concat()).own_line();
    let height = if lines.len() == 1 {
        ONE_LINE
    } else {
        MORE_LINES
    };
    let first = height - 0.5 * (apart * (lines.len() - 1) as f32 + set.line);
    for (index, line) in lines.into_iter().enumerate() {
        let left = HEADLINE.0 - 0.5 * set.width_of(line);
        shaded_words(parent, left, first + apart * index as f32, set, line);
    }
}

/// How many lines the headline has on the table.
pub fn lines_of_the_headline(view: &View) -> usize {
    match &say::headline(view)[..] {
        [] => 0,
        wins => Headline::of(wins).lines.len(),
    }
}

/// The lines of the headline, how large they are and how far it is from one to the next.
struct Headline<'a> {
    size: f32,
    apart: f32,
    lines: Vec<&'a str>,
}

impl<'a> Headline<'a> {
    fn of(wins: &'a [String]) -> Self {
        // All of them are in one typeface, whoever has won.
        let every = &wins.concat();
        let one = Self::in_lines(every, wins.iter().map(|win| &**win).collect());
        let halves = wins.iter().flat_map(|win| {
            let (first, second, _) = heading(56.0, WHITE, every).two_lines(win);
            [first, second]
        });
        let two = Self::in_lines(every, halves.collect());
        if two.size > one.size { two } else { one }
    }

    /// These lines as large as they can be. `every` has all the letters in it.
    fn in_lines(every: &str, lines: Vec<&'a str>) -> Self {
        let (largest, apart) = match lines.len() {
            1 => (112.0, 0.0),
            2 => (56.0, 74.0),
            many => (120.0 / many as f32, 160.0 / many as f32),
        };
        let set = heading(largest, WHITE, every);
        let sizes = lines
            .iter()
            .map(|line| set.fitted_to(HEADLINE.1, line).size);
        Headline {
            size: sizes.fold(largest, f32::min),
            apart,
            lines,
        }
    }
}

/// The five shared cards: the left edge of the first, their top, and the way from one to the next.
const BOARD: (f32, f32, f32) = (1124.0, 1444.0, 208.0);

/// Where the card at this place on the board lies.
pub fn on_the_board(index: usize) -> Pose {
    cards::ON_THE_BOARD.pose(corner_on_the_board(index))
}

fn corner_on_the_board(index: usize) -> Vec2 {
    let (left, top, step) = BOARD;
    Vec2::new(left + step * index as f32, top)
}

fn board(parent: &mut Parent, art: &Art, view: &View, gold: &Gold, laid: &mut Laid) {
    for index in 0..5 {
        let is = Is::Board(index);
        let corner = corner_on_the_board(index);
        let card = view.board.get(index);
        if card.is_none() || laid.is_to_come(is) {
            empty_place(parent, corner.x, corner.y, &cards::ON_THE_BOARD);
        }
        let Some(card) = card else {
            continue;
        };
        let looks = Looks::Card {
            corner,
            face: &cards::ON_THE_BOARD,
            card: *card,
            edge: gold.edge(is),
            dimmed: false,
        };
        laid.lay(parent, art, is, looks);
    }
}

/// The owner's two cards and the five shared ones, or their places, as they lie on the table. Help draws
/// them once more over its veil, where nothing moves.
pub fn strip(parent: &mut Parent, art: &Art, table: &Table) {
    let view = table.view();
    let gold = &Gold::on_the_table(view, table.help());
    let laid = &mut Laid::default();
    board(parent, art, view, gold, laid);
    your_cards(parent, art, view, gold, laid);
}

fn you(parent: &mut Parent, art: &Art, table: &Table, help: &Help, gold: &Gold, laid: &mut Laid) {
    let view = table.view();
    let member = &view.members[&YOU];
    let deciding = view.decision.is_some_and(|it| it.seat == YOU);
    let (place, ends) = match view.button == YOU && !table.is_arriving() {
        true => (YOUR_PLATE_WHILE_DEALING, SHORT_PLATE_ENDS),
        false => (YOUR_PLATE, PLATE_ENDS),
    };
    let (top, room) = ABOVE_YOURS;
    let left = place.0 + 0.5 * (place.2 - room);
    let mut row = Node {
        column_gap: px(BETWEEN_LABELS),
        ..centred(at(left, top, room, NUMBER))
    };
    if pot::is_at(view, Seat::B) {
        // It reaches over the middle of your plate, and by then only "ALL-IN" can stand there.
        row.left = px(place.0 + 8.0);
        row.justify_content = JustifyContent::Start;
    }
    parent
        .spawn((row, Pickable::IGNORE))
        .with_children(|above| {
            // That the owner folded stands where their hand is named.
            if member.status != Status::Folded {
                mark(above, member, deciding, (YOURS, "Your decision"));
            }
            if let Some(chips) = commitment_on_show(view, YOU, laid) {
                commitment(above, art, (140.0, 182.0), chips);
            }
        });
    let stack = Number::of(laid, YOU, Counted::Stack, member.stack);
    let (who, stack) = (("You", WHITE), Some(stack));
    plate(parent, Piece::YourPlate, place, ends, who, stack);
    your_cards(parent, art, view, gold, laid);
    if you_folded(view) {
        your_fold(parent, art, laid);
    } else {
        your_hand(parent, art, table, help);
    }
}

pub fn you_folded(view: &View) -> bool {
    view.members[&YOU].status == Status::Folded
}

fn your_cards(parent: &mut Parent, art: &Art, view: &View, gold: &Gold, laid: &mut Laid) {
    let (left_edges, y) = YOUR_CARDS;
    for (index, x) in left_edges.into_iter().enumerate() {
        let is = Is::Yours(index);
        if view.private_cards.is_none() || laid.is_to_come(is) {
            empty_place(parent, x, y, &cards::YOURS);
        }
        let Some(cards) = view.private_cards else {
            continue;
        };
        let looks = Looks::Card {
            corner: Vec2::new(x, y),
            face: &cards::YOURS,
            card: cards[index],
            edge: gold.edge(is),
            dimmed: you_folded(view),
        };
        laid.lay(parent, art, is, looks);
    }
}

/// Where the name of the owner's hand stands, left of their cards: its left edge, its top, and how wide it may
/// get.
const YOUR_HAND: (f32, f32, f32) = (44.0, 1443.0, 488.0);

/// Left of the owner's cards that they have folded, and two cards face down below it.
fn your_fold(parent: &mut Parent, art: &Art, laid: &mut Laid) {
    let (left, top, _) = YOUR_HAND;
    let words = "Folded";
    shaded_words(parent, left, top, heading(64.0, WHITE, words), words);
    let lie = [((168.0, 1634.4), -26.0), ((302.0, 1628.4), 12.0)];
    for (index, (middle, turned)) in lie.into_iter().enumerate() {
        let pose = Pose {
            middle: middle.into(),
            width: 112.0,
            turned,
        };
        laid.lay(parent, art, Is::Folded(index), Looks::Back(pose));
    }
}

/// Left of the owner's cards their hand, by what this help knows of it.
fn your_hand(parent: &mut Parent, art: &Art, table: &Table, help: &Help) {
    let view = table.view();
    if view.private_cards.is_some() && help.private_cards.is_none() {
        // They are on their way.
        return;
    }
    let is_over = view.settlement.is_some();
    let line = match table.is_arriving() {
        true => "the first hand is still to come".to_owned(),
        // What the last card changed no longer matters.
        false if is_over => String::new(),
        false => say::hand_line(help),
    };
    let name = say::hand_name(help);
    let (left, top, room) = YOUR_HAND;
    let name_set = heading(64.0, WHITE, &name);
    fitted_shaded_words(parent, (left, top), room, name_set, &name);
    fitted_words(parent, left, 1526.0, room, set(27.0, 600, PALE_BLUE), line);
    if let Some(made) = &help.made_hand {
        let five = &made.best_five;
        // Once a pot is won, gold marks only cards that won.
        let making = match say::winning_fives(view) {
            Some(winners) if !winners.contains_key(&YOU) => 0,
            _ => say::making(five),
        };
        for (index, card) in five.cards.into_iter().enumerate() {
            let edge = if index < making {
                edge(6.0, GOLD)
            } else {
                cards::PLAIN
            };
            let x = left + 92.0 * index as f32;
            cards::card(parent, art, x, 1572.0, &cards::BESIDE_YOURS, card, edge);
        }
    } else if help.private_cards.is_some() && !is_over {
        let words = "A hand of five starts on the flop.";
        let set = set(25.0, 600, LILAC);
        fitted_words(parent, left, 1580.0, room, set, words);
    }
}

/// A place on the felt where a card of this size is still to come.
fn empty_place(parent: &mut Parent, x: f32, y: f32, face: &cards::Face) {
    let area = Rect::new(x, y, x + face.width, y + face.height);
    let shade = art::over(art::NEAR_EDGE, NAVY, 0.25);
    parent.spawn(shape(covering(area), face.radius, shade, 0.0, Color::NONE));
    let line = art::mixed(art::NEAR_EDGE, WHITE, 0.55);
    outlined::dashes(parent, area, face.radius, 4.0, line);
}
