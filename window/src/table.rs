//! The table itself: the room, the members in their places, the board and the pot, where
//! `art/rounds/05-overhaul` has them. The members sit behind the table's edge, with their name plates
//! on it. As in `art/rounds/08-pot-and-movement` their two cards stand beside the plate, on the side of
//! the pot, and under its middle hangs what they have put in during this betting round. Whoever deals
//! has the [`deck`](crate::deck). The owner's two cards and the five shared ones lie in one strip along
//! the near edge, which nothing at the table covers.
//!
//! Once a pot is awarded, it is said above the shared cards who won what, the winning cards are edged
//! in gold, the chips lie before their winner, and the winning hand is named where the owner's own
//! stood. Nothing is cleared away.
//!
//! Between hands the same table is the picture on the sheet. The place of somebody who has left is
//! empty in both.
//!
//! No board draws the table before the first hand. It is the same table with nothing dealt: no
//! deck, no pot, and at the place of whoever has not sat down only their name and how far they
//! have come.

use std::collections::BTreeMap;

use bevy::prelude::*;
use poker_unfolded::{BestFive, Card, Chips, Event, Help, Member, Seat, Status, View};
use poker_words::{self as say, YOU};
use running_evening::{Arrival, Dozing, State};

use crate::art::{self, Art, DEEP_NAVY, GOLD, GREY_LILAC, LILAC, NAVY, PALE_BLUE, WHITE};
use crate::cards::{self, edge};
use crate::chips;
use crate::deck;
use crate::named::Control;
use crate::outlined;
use crate::paint::{
    self, Parent, UPPER_EDGE, at, centred, covering, fitted_shaded_words, fitted_words, heading,
    picture, placed, set, shaded_words, shape, text, words,
};
use crate::pieces::{Piece, painted, painted_at};
use crate::play::{Press, Table, pressed};
use crate::portraits;
use crate::scrolling::{self, LongText, whole};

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
pub fn table(parent: &mut Parent, art: &Art, table: &Table) {
    felt(parent, art, table);
    title(parent, table);
}

/// Everything that lies on the table, and whoever sits at it.
pub fn felt(parent: &mut Parent, art: &Art, table: &Table) {
    let (view, help) = (table.view(), table.help());
    let won = Won::of(view);
    room(parent, art, table);
    for place in &RIVALS {
        let member = view.members.get(&place.seat);
        if let (Some(member), false) = (member, is_seated(table, place.seat)) {
            coming(parent, table, member, place);
            continue;
        }
        if let Some(member) = member.filter(|_| !table.has_left(place.seat)) {
            rival(parent, art, table, member, place, &won);
        } else if let Some(member) = member.or(view.departed.get(&place.seat)) {
            // The cards that they showed lie there until the next hand, as the hand left them: they
            // are part of how it ended.
            revealed(parent, art, member, place, &won);
        }
    }
    let dealt = !table.is_arriving();
    board(parent, art, view, help, &won);
    winners(parent, view);
    if dealt {
        pot(parent, art, view);
        returned(parent, art, view);
    }
    you(parent, art, table, help, &won);
    if dealt {
        // It lies over the end of the dealer's plate.
        deck::deck(parent, art, view);
    }
}

/// What the pots awarded so far have come to. Both are empty until the first of them.
struct Won {
    /// Each winner's chips from them.
    chips: BTreeMap<Seat, Chips>,
    /// The hand that won the last of them. A win by folds has none.
    hand: Option<say::WinningHand>,
}

impl Won {
    fn of(view: &View) -> Won {
        Won {
            chips: say::won(view),
            hand: say::winning_hand(view),
        }
    }

    fn five_of(&self, seat: Seat) -> Option<&BestFive> {
        self.hand.as_ref()?.winners.get(&seat)
    }

    /// Everyone else folded, or nobody else could win the pot, so chips were won and no cards.
    fn by_folds(&self) -> bool {
        self.hand.is_none() && !self.chips.is_empty()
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
    /// Where the chips that they have won stand: the left end of the pile, and its lower edge.
    chips: Vec2,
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
        cards: [Vec2::new(460.0, 1201.0), Vec2::new(577.0, 1201.0)],
        chips: Vec2::new(720.0, 1326.0),
    },
    Place {
        seat: Seat::C,
        plate: Vec2::new(1316.0, 1034.0),
        covered: Vec2::new(1828.0, 1077.0),
        cards: [Vec2::new(1367.0, 1131.0), Vec2::new(1484.0, 1131.0)],
        chips: Vec2::new(1620.0, 1262.0),
    },
    Place {
        seat: Seat::D,
        plate: Vec2::new(2472.0, 1104.0),
        covered: Vec2::new(2400.0, 1147.0),
        cards: [Vec2::new(2528.0, 1196.0), Vec2::new(2645.0, 1196.0)],
        // Lower than the cards under the deck.
        chips: Vec2::new(2768.0, 1298.0),
    },
];

/// How wide and how high a rival's plate is.
pub const PLATE: Vec2 = Vec2::new(440.0, 86.0);

/// The owner's plate, which makes room for the deck while they deal.
const YOUR_PLATE: (f32, f32, f32, f32) = (36.0, 1364.0, 330.0, 86.0);
const YOUR_PLATE_WHILE_DEALING: (f32, f32, f32, f32) = (96.0, 1364.0, 270.0, 86.0);

/// Above the owner's plate their label and their number stand on one line: its top, how wide it may get,
/// and how wide the number.
const ABOVE_YOURS: (f32, f32, f32) = (1300.0, 402.0, 182.0);

/// The owner's two cards: the left edge of each, and their top.
const YOUR_CARDS: ([f32; 2], f32) = ([560.0, 814.0], 1378.0);

/// The left end of the chips that the owner has won, over the shared cards, and their lower edge.
const YOUR_CHIPS: (f32, f32) = (1004.0, 1366.0);

/// How far the words on a plate stay away from its ends, and on the owner's shorter one.
const PLATE_ENDS: f32 = 46.0;
const SHORT_PLATE_ENDS: f32 = 35.0;

/// A plate with a name and, once they have sat down, the chips behind it, which end at its right.
/// The name takes the room that they leave.
fn plate(
    parent: &mut Parent,
    piece: Piece,
    (x, y, width, height): (f32, f32, f32, f32),
    (name, ink): (&str, Color),
    stack: Option<Chips>,
) {
    parent.spawn((at(x, y, width, height), painted(piece)));
    let ends = match width < YOUR_PLATE.2 {
        true => SHORT_PLATE_ENDS,
        false => PLATE_ENDS,
    };
    let room = width - 2.0 * ends;
    let large = set(48.0, 800, ink);
    let top = y + 0.5 * (height - large.line);
    let stack = stack.map(|stack| stack.to_string()).unwrap_or_default();
    // Even when all four stacks end up here, leave room for the name and the gap.
    let gap = if stack.is_empty() { 0.0 } else { 20.0 };
    let gold = set(48.0, 900, GOLD)
        .fitted_to(0.6 * (room - gap), &stack)
        .own_line();
    let taken = gold.width_of(&stack);
    if !stack.is_empty() {
        let stack_top = y + 0.5 * (height - gold.line);
        words(parent, x + ends + room - taken, stack_top, gold, stack);
    }
    fitted_words(parent, x + ends, top, room - taken - gap, large, name);
}

/// The plate of somebody who has not sat down: their name, and how far they have come.
fn coming(parent: &mut Parent, table: &Table, member: &Member, place: &Place) {
    let who = (&*member.name, GREY_LILAC);
    plate(parent, Piece::Plate, place.on_the_edge(), who, None);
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

fn rival(parent: &mut Parent, art: &Art, table: &Table, member: &Member, place: &Place, won: &Won) {
    let looks = table.looks_for_words().map(|it| (it.0, State::Thinking));
    let waited_for = table.waits_for().or(looks);
    let waited_for = waited_for.filter(|(seat, _)| *seat == place.seat);
    let waited_for = waited_for.map(|(_, how)| how);
    let chips = won.chips.get(&place.seat);
    let is_next = table.view().decision;
    let is_next = is_next.is_some_and(|it| it.seat == place.seat);
    // Nobody is asked to decide before the talk is over.
    let deciding = is_next && !table.stops_for_the_talk();
    let (who, stack) = ((&*member.name, WHITE), Some(member.stack));
    plate(parent, Piece::Plate, place.on_the_edge(), who, stack);
    let sleeps = table.dozing(place.seat).is_some();
    let on_the_plate = match waited_for {
        _ if sleeps && !is_out(member) => Some((NOT_PLAYING, "Dozed off")),
        _ if table.comes_back(place.seat) && !is_out(member) => Some((BUSY, "Coming back")),
        // Without a decision in the hand it is about something to say, or about buying in again.
        // Whoever has folded or put everything in keeps that mark. Beside the talk stands who looks
        // for words, and on the sheet who has to buy in.
        Some(State::Thinking) if !deciding && !is_out(member) => Some((BUSY, "Thinking")),
        _ => None,
    };
    labels(parent, table, place, |labels| match on_the_plate {
        Some((piece, text)) => drop(label(labels, piece, text, 0.0)),
        None => mark(labels, member, deciding, (BUSY, "Deciding")),
    });
    not_woken(parent, table, place);
    if let Some(chips) = in_this_round(table.view(), member) {
        let Vec2 { x, y } = place.plate;
        let under = centred(at(x, y + UNDER_THE_PLATE, PLATE.x, NUMBER));
        parent
            .spawn((under, Pickable::IGNORE))
            .with_children(|under| put_in(under, art, (150.0, 300.0), chips));
    }

    if member.revealed_cards.is_some() {
        revealed(parent, art, member, place, won);
    } else if member.holds_concealed_cards && member.status != Status::Folded {
        cards::covered(parent, art, place.covered);
    }
    // While chips are won, what each has put in stands beside them.
    if won.chips.is_empty() {
        return;
    }
    let Vec2 { x, y } = place.chips;
    if let Some(chips) = chips {
        chips::pile(parent, art, (x, y), *chips);
        // Up to the owner's chips, and up to the edge of the window.
        number(
            parent,
            (x + 120.0, y - 32.0),
            152.0,
            60.0,
            format!("+{chips}"),
        );
    }
    if let Some(this_hand) = say::this_hand(member.commitment, member.contribution) {
        // Under the chips that they have won, or in their place.
        let y = if chips.is_some() { y + 4.0 } else { y - 40.0 };
        fitted_words(parent, x, y, 166.0, set(24.0, 600, PALE_BLUE), this_hand);
    }
}

/// What a member has put in during this betting round. The game keeps it until the first pot is awarded,
/// but no round goes on once the cards are shown.
fn in_this_round(view: &View, member: &Member) -> Option<Chips> {
    let shown = |event: &Event| matches!(event, Event::Showdown { .. });
    let goes_on = !view.history.iter().any(shown);
    (goes_on && member.commitment > 0).then_some(member.commitment)
}

/// A number of chips on a label with a chip beside it. The label is at least so wide, and gets wider up
/// to so much before the digits get smaller.
fn put_in(parent: &mut Parent, art: &Art, (least, most): (f32, f32), chips: Chips) {
    const GAP: f32 = 9.0;
    const ENDS: f32 = 8.0;
    let chips = chips.to_string();
    let room = most - 2.0 * ENDS - chips::SIGN - GAP;
    let set = set(36.0, 900, WHITE).fitted_to(room, &chips).own_line();
    let label = Node {
        height: px(NUMBER),
        min_width: px(least),
        padding: UiRect::horizontal(px(ENDS)),
        column_gap: px(GAP),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        flex_shrink: 0.0,
        ..default()
    };
    parent
        .spawn((label, painted(Piece::BlueTag), Control("in this round")))
        .with_children(|label| {
            chips::sign(label, art);
            placed(label, set, chips);
        });
}

/// The cards that a rival has shown.
fn revealed(parent: &mut Parent, art: &Art, member: &Member, place: &Place, won: &Won) {
    let cards = member.revealed_cards.into_iter().flatten();
    for (card, Vec2 { x, y }) in cards.zip(place.cards) {
        let edge = playing(won.five_of(place.seat), card, (3.0, 6.0), 14.0);
        cards::card(parent, art, x, y, &cards::SHOWN, card, edge);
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

/// How high the number of this betting round is, and how far below the top of a rival's plate it hangs.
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

/// A number of chips on the felt, whose digits stand in the middle of this height, as large as this
/// width allows.
fn number(
    parent: &mut Parent,
    (x, middle): (f32, f32),
    width: f32,
    size: f32,
    chips: impl ToString,
) {
    let chips = chips.to_string();
    let set = set(size, 900, WHITE).fitted_to(width, &chips).own_line();
    // The digits stand on the baseline, so their middle lies a little under that of the line.
    let top = middle - 0.5 * set.line - 0.02 * set.size;
    shaded_words(parent, x, top, set, chips);
}

/// Who won what, over the shared cards, where the pot lay. While there is another pot to win it lies
/// there still, and the lines end before it. They are as large as the longest and their number allow.
fn winners(parent: &mut Parent, view: &View) {
    let lines: Vec<String> = say::winners(view)
        .iter()
        .map(|line| say::plain(line))
        .collect();
    let (top, bottom) = (1352.0, 1436.0);
    let right = match view.settlement {
        Some(_) => STRIP_ENDS,
        None => POT.0 - 20.0,
    };
    let line = (bottom - top) / lines.len().max(1) as f32;
    // All of them are in one typeface, whoever has won.
    let tallest = heading((0.93 * line).min(64.0), WHITE, &lines.concat());
    let fitted = lines
        .iter()
        .map(|words| tallest.fitted_to(right - BOARD.0, words));
    let Some(smallest) = fitted.min_by(|one, other| one.size.total_cmp(&other.size)) else {
        return;
    };
    let set = smallest.own_line();
    let height = set.line.min(line);
    for (index, text) in lines.iter().enumerate() {
        let from_the_end = (lines.len() - index) as f32;
        shaded_words(
            parent,
            BOARD.0,
            bottom - height * from_the_end,
            set.line(height),
            text,
        );
    }
}

/// The five shared cards: the left edge of the first, their top, and the way from one to the next.
const BOARD: (f32, f32, f32) = (1124.0, 1444.0, 208.0);

/// The right end of the last of them.
const STRIP_ENDS: f32 = BOARD.0 + 4.0 * BOARD.2 + cards::ON_THE_BOARD.width;

fn board(parent: &mut Parent, art: &Art, view: &View, help: &Help, won: &Won) {
    let yours = help.made_hand.as_ref().map(|made| &made.best_five);
    // Where a pot is shared, the winners can use different cards of the board.
    let fives: Vec<&BestFive> = match &won.hand {
        Some(hand) => hand.winners.values().collect(),
        None => yours.filter(|_| !won.by_folds()).into_iter().collect(),
    };
    let (left, y, step) = BOARD;
    for index in 0..5 {
        let x = left + step * index as f32;
        let Some(card) = view.board.get(index) else {
            empty_place(parent, x, y, &cards::ON_THE_BOARD);
            continue;
        };
        let edge = playing(fives.iter().copied(), *card, (4.0, 8.0), 22.0);
        cards::card(parent, art, x, y, &cards::ON_THE_BOARD, *card, edge);
    }
}

/// The edge of a card: thin gold when it is in one of these best fives, and wide with a glow when
/// it is part of what names the hand.
fn playing<'a>(
    fives: impl IntoIterator<Item = &'a BestFive>,
    card: Card,
    (thin, wide): (f32, f32),
    glow: f32,
) -> cards::Edge {
    let places = fives.into_iter().filter_map(|five| {
        let place = five.cards.iter().position(|playing| *playing == card)?;
        Some(place < say::making(five))
    });
    match places.max() {
        Some(true) => cards::Edge {
            glow,
            ..edge(wide, GOLD)
        },
        Some(false) => edge(thin, GOLD),
        None => cards::PLAIN,
    }
}

/// The left end of the pot's chips and their lower edge.
const POT: (f32, f32) = (1790.0, 1382.0);

/// The pot over the last two shared cards: its chips, and beside them how many they are. Above the
/// number stands each pot by itself once there are several, and under the chips where they came from
/// and what nobody has matched.
fn pot(parent: &mut Parent, art: &Art, view: &View) {
    // It has gone to whoever won it.
    if view.settlement.is_some() {
        return;
    }
    let (x, y) = POT;
    let total = view.pot.total();
    chips::pot(parent, art, POT, total);
    // Up to the line of the action area.
    let (right_of_it, room) = (x + 240.0, STRIP_ENDS + 48.0 - (x + 240.0));
    number(parent, (right_of_it, y - 28.0), room, 74.0, total);
    let small = set(24.0, 600, PALE_BLUE).line(27.0);
    let pots = say::pots(view);
    let mut above = y - 70.0;
    for pot in pots.iter().rev() {
        above -= small.line;
        fitted_words(parent, right_of_it, above, room, small, pot);
    }
    let label = set(24.0, 900, PALE_BLUE).spaced(3.0).line(small.line);
    words(parent, right_of_it, above - small.line, label, "POT");

    let under = [Some(say::pot_sources(view)), say::unmatched(view)];
    let small = small.line(24.0);
    for (index, line) in under.into_iter().flatten().enumerate() {
        let y = y + 13.0 + small.line * index as f32;
        fitted_words(parent, x, y, right_of_it + room - x, small, line);
    }
}

/// An unmatched bet goes back on its own, clear of the numbers that still stand. Only awards have a plus
/// sign.
fn returned(parent: &mut Parent, art: &Art, view: &View) {
    let Some(back) = chips::going_back(view) else {
        return;
    };
    let to = if back.seat == YOU {
        "you".to_owned()
    } else {
        say::name(view, back.seat)
    };
    let (x, y) = (858.0, 1242.0);
    let beside = x + 120.0;
    chips::pile(parent, art, (x, y), back.amount);
    number(parent, (beside, y - 34.0), 206.0, 60.0, back.amount);
    fitted_words(
        parent,
        beside,
        y - 6.0,
        206.0,
        set(24.0, 600, PALE_BLUE),
        format!("back to {to}"),
    );
}

/// The owner's two cards and the five shared ones, or their places, as they lie on the table. Help draws
/// them once more over its veil.
pub fn strip(parent: &mut Parent, art: &Art, table: &Table) {
    let (view, help) = (table.view(), table.help());
    let won = Won::of(view);
    board(parent, art, view, help, &won);
    your_cards(parent, art, view, help, &won);
}

fn you(parent: &mut Parent, art: &Art, table: &Table, help: &Help, won: &Won) {
    let view = table.view();
    let member = &view.members[&YOU];
    let deciding = view.decision.is_some_and(|it| it.seat == YOU);
    let place = match view.button == YOU && !table.is_arriving() {
        true => YOUR_PLATE_WHILE_DEALING,
        false => YOUR_PLATE,
    };
    let (top, room, most) = ABOVE_YOURS;
    let left = place.0 + 0.5 * (place.2 - room);
    let row = Node {
        column_gap: px(BETWEEN_LABELS),
        ..centred(at(left, top, room, NUMBER))
    };
    parent
        .spawn((row, Pickable::IGNORE))
        .with_children(|above| {
            mark(above, member, deciding, (YOURS, "Your decision"));
            if let Some(chips) = in_this_round(view, member) {
                put_in(above, art, (140.0, most), chips);
            }
        });
    let (who, stack) = (("You", WHITE), Some(member.stack));
    plate(parent, Piece::YourPlate, place, who, stack);
    your_chips(parent, art, member, won);
    your_cards(parent, art, view, help, won);
    your_hand(parent, art, table, help, won);
}

fn your_cards(parent: &mut Parent, art: &Art, view: &View, help: &Help, won: &Won) {
    let made = help.made_hand.as_ref().map(|made| &made.best_five);
    let folded = view.members[&YOU].status == Status::Folded && !won.chips.is_empty();
    let (left_edges, y) = YOUR_CARDS;
    for (index, x) in left_edges.into_iter().enumerate() {
        match view.private_cards {
            Some(cards) => {
                let edge = match (&won.hand, made) {
                    // Gold marks the cards that won.
                    _ if folded || won.by_folds() => cards::PLAIN,
                    (Some(_), _) => playing(won.five_of(YOU), cards[index], (5.0, 9.0), 28.0),
                    (None, Some(_)) => playing(made, cards[index], (5.0, 9.0), 28.0),
                    // Before the flop both are all there is of a hand.
                    (None, None) => edge(5.0, GOLD),
                };
                cards::card(parent, art, x, y, &cards::YOURS, cards[index], edge);
                if folded {
                    let dimmed = art::over(art::FELT, DEEP_NAVY, 0.7).with_alpha(0.6);
                    let card = at(x, y, cards::YOURS.width, cards::YOURS.height);
                    parent.spawn(shape(card, cards::YOURS.radius, dimmed, 0.0, Color::NONE));
                }
            }
            None => empty_place(parent, x, y, &cards::YOURS),
        }
    }
}

/// Left of the owner's cards their hand, or the one that won, once a hand has.
fn your_hand(parent: &mut Parent, art: &Art, table: &Table, help: &Help, won: &Won) {
    let made = help.made_hand.as_ref().map(|made| &made.best_five);
    let (name, line, five) = match &won.hand {
        Some(hand) => (hand.name.clone(), hand.line.clone(), Some(&hand.best_five)),
        None if table.is_arriving() => {
            let line = "the first hand is still to come".to_owned();
            (say::hand_name(help), line, made)
        }
        None => (say::hand_name(help), say::hand_line(help), made),
    };
    let (left, room) = (44.0, 488.0);
    let name_set = heading(64.0, WHITE, &name);
    fitted_shaded_words(parent, (left, 1443.0), room, name_set, &name);
    fitted_words(parent, left, 1526.0, room, set(27.0, 600, PALE_BLUE), line);
    match five {
        Some(five) => {
            let making = say::making(five);
            for (index, card) in five.cards.into_iter().enumerate() {
                let edge = if index < making {
                    edge(6.0, GOLD)
                } else {
                    cards::PLAIN
                };
                let x = left + 92.0 * index as f32;
                cards::card(parent, art, x, 1572.0, &cards::BESIDE_YOURS, card, edge);
            }
        }
        None if help.private_cards.is_some() => {
            let words = "A hand of five starts on the flop.";
            let set = set(25.0, 600, LILAC);
            fitted_words(parent, left, 1580.0, room, set, words);
        }
        None => {}
    }
}

/// While chips are won, the owner's over the shared cards, and what they have put in this hand.
fn your_chips(parent: &mut Parent, art: &Art, member: &Member, won: &Won) {
    if won.chips.is_empty() {
        return;
    }
    let (x, y) = YOUR_CHIPS;
    let beside = (x + 118.0, y - 38.0);
    let room = POT.0 - 20.0 - beside.0;
    let small = set(24.0, 600, PALE_BLUE);
    let this_hand = say::this_hand(member.commitment, member.contribution);
    if let Some(chips) = won.chips.get(&YOU) {
        chips::pile(parent, art, (x, y), *chips);
        let chips = format!("+{chips}");
        let taken = set(60.0, 900, WHITE).width_of(&chips);
        number(parent, beside, room, 60.0, chips);
        if let Some(this_hand) = this_hand {
            // Under them it is said who won.
            let x = beside.0 + taken + 16.0;
            fitted_words(
                parent,
                x,
                y - 50.0,
                room - taken - 16.0,
                small,
                format!("yours: {this_hand}"),
            );
        }
    } else if let Some(this_hand) = this_hand {
        words(parent, x, y - 50.0, small, format!("yours: {this_hand}"));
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
