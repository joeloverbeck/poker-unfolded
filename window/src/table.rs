//! The table itself: the room, the members in their places, the board and the pot.
//!
//! Once a pot is awarded, what stands on it follows direction M of `art/rounds/02-evening`: who won
//! what above the board, the winning cards edged in gold, the chips before their winner, and the
//! winning hand named where the owner's own stood. Nothing is cleared away.
//!
//! Between hands the same table is the picture on the sheet. The place of somebody who has left is
//! empty in both.
//!
//! No board draws the table before the first hand. It is the same table with nothing dealt: no
//! button, no pot, and at the place of whoever has not sat down only their name and how far they
//! have come.

use std::collections::BTreeMap;

use bevy::picking::events::PointerScroll;
use bevy::prelude::*;
use poker_unfolded::{BestFive, Card, Chips, Help, Member, Seat, Status, View};
use poker_words as say;
use running_evening::{Arrival, Dozing, State};
use staged_hand::{Next, YOU};

use crate::art::{self, Art, CORAL, DEEP_NAVY, GOLD, GREY_LILAC, LILAC, MINT, NAVY, WHITE};
use crate::look_back;
use crate::named::Control;
use crate::paint::{
    self, Parent, at, centred, edge, empty_place, glass, picture, placed, set, shape, text, words,
};
use crate::play::{Press, THE_END, Table, pressed};
use crate::portraits;
use crate::scrolling::{self, LongText, whole};

/// The room and whoever sits in it, behind the table. The portrait places follow direction W of
/// `art/rounds/04-lineup`.
fn room(parent: &mut Parent, art: &Art, table: &Table) {
    let whole = || at(0.0, 0.0, paint::STILL.x, paint::STILL.y);
    picture(parent, whole(), art.wall.clone());
    for (seat, node) in [
        (Seat::B, at(-70.0, 140.0, 850.0, 1020.0)),
        (Seat::C, at(1176.0, 30.0, 720.0, 864.0)),
        (Seat::D, at(2292.0, 140.0, 850.0, 1020.0)),
    ] {
        if let Some(portrait) = portraits::portrait(table, art, seat) {
            picture(parent, node, portrait);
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
    so_far(parent, table);
}

/// Everything that lies on the table, and whoever sits at it.
pub fn felt(parent: &mut Parent, art: &Art, table: &Table) {
    let (view, help) = (table.view(), table.help());
    let won = Won {
        chips: say::won(view),
        hand: say::winning_hand(view),
    };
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
    if dealt {
        button(parent, art, view.button);
    }
    board(parent, art, view, help, &won);
    winners(parent, view);
    if dealt {
        pot(parent, art, view);
    }
    you(parent, art, table, help, &won);
}

/// What the pots awarded so far have come to. Both are empty until the first of them.
struct Won {
    /// Each winner's chips from them.
    chips: BTreeMap<Seat, Chips>,
    /// The hand that won the last of them. A win by folds has none.
    hand: Option<say::WinningHand>,
}

impl Won {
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
    words(parent, 64.0, 36.0, set(48.0, 900, WHITE), "The Side Pot");
    let hand = match table.is_arriving() {
        true => "before the first hand".to_owned(),
        false => format!("Hand {}", view.moment.hand),
    };
    let blinds = &view.blinds;
    let blinds = format!("Blinds {} / {} \u{b7} {hand}", blinds.small, blinds.big);
    words(parent, 66.0, 100.0, set(28.0, 600, LILAC), blinds);
    // The still has no such label. It takes the shape of the still's pills.
    let pill = Node {
        width: Val::Auto,
        min_width: px(226),
        padding: UiRect::horizontal(px(28)),
        ..centred(at(386.0, 40.0, 0.0, 60.0))
    };
    parent
        .spawn(glass(pill, 30.0, (art::WALL, 0.8), (2.0, 0.4)))
        .with_children(|pill| placed(pill, set(27.0, 700, WHITE), label.pill));
    words(parent, 66.0, 140.0, set(24.0, 600, LILAC), &*label.line);
}

/// The dealer button beside whoever has it. The still draws it at Dorn's place alone. The others
/// are as near to their plates, clear of every card and chip.
fn button(parent: &mut Parent, art: &Art, seat: Seat) {
    let (x, y) = match seat {
        Seat::A => (600.0, 1286.0),
        Seat::B => (690.0, 990.0),
        Seat::C => (1252.0, 902.0),
        Seat::D => (2290.0, 1010.0),
    };
    picture(parent, at(x, y, 92.0, 92.0), art.button.clone());
    words(parent, x + 30.0, y + 14.0, set(46.0, 900, NAVY), "D");
}

/// Where a rival's things lie.
struct Place {
    seat: Seat,
    plate: Vec2,
    mark: Vec2,
    cards: [Vec2; 2],
    /// The lowest chip of the commitment.
    chips: Vec2,
    committed: Vec2,
    /// The line with their chips from the whole hand, under the chips of this round.
    this_hand: Vec2,
}

/// Bram's and Calla's places are the still's. It shows Dorn folded, with nothing before him, so
/// his cards and chips have places of their own, under his plate and clear of the button.
const RIVALS: [Place; 3] = [
    Place {
        seat: Seat::B,
        plate: Vec2::new(150.0, 944.0),
        mark: Vec2::new(300.0, 1014.0),
        cards: [Vec2::new(610.0, 1092.0), Vec2::new(708.0, 1092.0)],
        chips: Vec2::new(838.0, 1142.0),
        committed: Vec2::new(948.0, 1112.0),
        this_hand: Vec2::new(838.0, 1200.0),
    },
    Place {
        seat: Seat::C,
        plate: Vec2::new(1306.0, 768.0),
        mark: Vec2::new(1580.0, 836.0),
        cards: [Vec2::new(1366.0, 884.0), Vec2::new(1464.0, 884.0)],
        chips: Vec2::new(1596.0, 938.0),
        committed: Vec2::new(1706.0, 910.0),
        this_hand: Vec2::new(1596.0, 996.0),
    },
    Place {
        seat: Seat::D,
        plate: Vec2::new(2462.0, 944.0),
        mark: Vec2::new(2500.0, 1014.0),
        cards: [Vec2::new(2408.0, 1080.0), Vec2::new(2506.0, 1080.0)],
        chips: Vec2::new(2636.0, 1130.0),
        committed: Vec2::new(2746.0, 1100.0),
        this_hand: Vec2::new(2636.0, 1184.0),
    },
];

/// The plate of somebody who has not sat down: their name, and how far they have come.
fn coming(parent: &mut Parent, table: &Table, member: &Member, place: &Place) {
    let Vec2 { x, y } = place.plate;
    let fill = art::over(art::RAIL, NAVY, 0.94);
    parent.spawn(shape(at(x, y, 460.0, 84.0), 42.0, fill, 3.0, GREY_LILAC));
    let large = set(48.0, 800, GREY_LILAC);
    let name = large.fitted_to(384.0, &member.name).own_line();
    let top = y + 8.0 + 0.5 * (large.line - name.line);
    words(parent, x + 36.0, top, name, member.name.clone());
    let arrival = table.arrival(place.seat);
    let Some(text) = arrival.as_ref().and_then(say::arrival) else {
        return;
    };
    let (fill, ink) = match arrival {
        Some(Arrival::UnableToCome(_)) => (CORAL, WHITE),
        _ => (GREY_LILAC, NAVY),
    };
    tags(parent, place.mark, |tags| {
        tag(tags, text, fill, ink, 0.0);
        wake(tags, table, place.seat);
    });
}

/// The way to wake whoever sits here, beside the tag that they have dozed off, or that they have
/// folded or are all-in, which whoever is out of the hand keeps. An attempt that runs
/// is on show in its place, and one that has failed says why above the plate. The picture on the
/// sheet has none of it, because their row there has.
fn wake(tags: &mut Parent, table: &Table, seat: Seat) {
    let Some(dozing) = table.dozing(seat).filter(|_| !table.at_the_sheet()) else {
        return;
    };
    match dozing {
        Dozing::BeingWoken => {
            pill(tags, "Waking\u{2026}", GREY_LILAC, GREY_LILAC).insert(Control("waking"))
        }
        _ => pill(tags, "Wake", GOLD, WHITE).insert(pressed("wake", Press::Wake(seat))),
    };
}

fn pill<'a>(tags: &'a mut Parent, text: &str, line: Color, ink: Color) -> EntityCommands<'a> {
    let node = Node {
        height: px(52),
        padding: UiRect::horizontal(px(24)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let mut pill = tags.spawn(shape(node, 26.0, NAVY, 3.0, line));
    pill.with_children(|pill| placed(pill, set(28.0, 900, ink), text));
    pill
}

/// Why whoever sits here could not be woken, above their plate.
fn not_woken(parent: &mut Parent, table: &Table, place: &Place) {
    let dozing = table.dozing(place.seat).filter(|_| !table.at_the_sheet());
    let Some(Dozing::NotWoken(why)) = dozing else {
        return;
    };
    let which = LongText::NotWoken(place.seat);
    let Vec2 { x, y } = place.plate - Vec2::new(0.0, 130.0);
    let sign = shape(
        at(x, y, 460.0, 120.0),
        24.0,
        art::over(art::RAIL, NAVY, 0.94),
        3.0,
        CORAL,
    );
    parent.spawn(sign);
    let (shows, bar) = (
        (x + 22.0, y + 15.0, 400.0, 3.0 * which.line()),
        (x + 432.0, y + 15.0, 12.0, 3.0 * which.line()),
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
    let Vec2 { x, y } = place.plate;
    let (stroke, line) = match (chips, deciding) {
        (Some(_), _) => (4.0, GOLD),
        (None, true) => (4.0, CORAL),
        (None, false) => (3.0, WHITE),
    };
    parent.spawn(shape(
        at(x, y, 460.0, 84.0),
        42.0,
        art::over(art::RAIL, NAVY, 0.94),
        stroke,
        line,
    ));
    // Keep the name clear of the chip at x + 264, with the same 12 px gap that separates the chip
    // from the stack. A shrunk name takes its own line height, centred in the full line's band, so
    // its box stays clear of any tag below the plate.
    let large = set(48.0, 800, WHITE);
    let name = large.fitted_to(216.0, &member.name).own_line();
    let top = y + 8.0 + 0.5 * (large.line - name.line);
    words(parent, x + 36.0, top, name, member.name.clone());
    let chip = art.chips.cream.clone();
    picture(parent, at(x + 264.0, y + 22.0, 60.0, 45.0), chip);
    let stack = member.stack.to_string();
    words(parent, x + 336.0, y + 8.0, set(48.0, 900, GOLD), stack);
    let sleeps = table.dozing(place.seat).is_some();
    let on_the_plate = match waited_for {
        _ if sleeps && !is_out(member) => Some(("Dozed off", GREY_LILAC, NAVY)),
        _ if table.comes_back(place.seat) && !is_out(member) => {
            Some(("Coming back", GREY_LILAC, NAVY))
        }
        // Without a decision in the hand it is about something to say, or about buying in again.
        // Whoever has folded or put everything in keeps that mark. Beside the talk stands who looks
        // for words, and on the sheet who has to buy in.
        Some(State::Thinking) if !deciding && !is_out(member) => {
            Some(("Thinking", GREY_LILAC, NAVY))
        }
        _ => None,
    };
    tags(parent, place.mark, |tags| {
        match on_the_plate {
            Some((text, fill, ink)) => tag(tags, text, fill, ink, 0.0),
            None => mark(tags, member, deciding, "Deciding", CORAL, WHITE),
        }
        wake(tags, table, place.seat);
    });
    not_woken(parent, table, place);

    if member.revealed_cards.is_some() {
        revealed(parent, art, member, place, won);
    } else if member.holds_concealed_cards && member.status != Status::Folded {
        for Vec2 { x, y } in place.cards {
            picture(parent, at(x, y, 90.0, 126.0), art.card_back.clone());
        }
    }
    if member.commitment > 0 {
        let Vec2 { x, y } = place.chips;
        paint::chips(parent, art, x, y, member.commitment);
        let Vec2 { x, y } = place.committed;
        // Four figures as large would reach the board from Bram's place.
        let size = if member.commitment < 1000 { 60.0 } else { 44.0 };
        number(parent, x, y, size, member.commitment);
    }
    if let Some(chips) = chips {
        let Vec2 { x, y } = place.chips;
        paint::chips(parent, art, x, y, *chips);
        let Vec2 { x, y } = place.committed;
        let size = if *chips < 1000 { 54.0 } else { 40.0 };
        number(parent, x - 8.0, y + 4.0, size, format!("+{chips}"));
    }
    if let Some(this_hand) = say::this_hand(member.commitment, member.contribution) {
        // Where the chips of this round would stand, when there are none.
        let Vec2 { x, y } = match (member.commitment, chips) {
            (0, None) => place.chips + Vec2::new(0.0, 6.0),
            _ => place.this_hand,
        };
        words(parent, x, y, set(24.0, 600, MINT), this_hand);
    }
}

/// The cards that a rival has shown.
fn revealed(parent: &mut Parent, art: &Art, member: &Member, place: &Place, won: &Won) {
    let cards = member.revealed_cards.into_iter().flatten();
    for (card, Vec2 { x, y }) in cards.zip(place.cards) {
        let edge = playing(won.five_of(place.seat), card, (3.0, 6.0), 14.0);
        paint::card(parent, art, x, y, &paint::SHOWN, card, edge);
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

/// The tag under a plate: folded, all-in, or whose decision it is.
fn mark(
    tags: &mut Parent,
    member: &Member,
    deciding: bool,
    decides: &str,
    fill: Color,
    ink: Color,
) {
    let (text, fill, ink, spacing) = match member.status {
        Status::Folded => ("FOLDED", art::FOLDED, WHITE, 1.0),
        Status::AllIn if is_out(member) => ("ALL-IN", CORAL, WHITE, 1.0),
        Status::AllIn => return,
        Status::In if deciding => (decides, fill, ink, 0.0),
        Status::In => return,
    };
    tag(tags, text, fill, ink, spacing);
}

/// What stands beside each other from `place` on, under a plate.
fn tags(parent: &mut Parent, place: Vec2, fill: impl FnOnce(&mut Parent)) {
    let row = Node {
        width: Val::Auto,
        column_gap: px(12),
        ..at(place.x, place.y, 0.0, 52.0)
    };
    parent.spawn((row, Pickable::IGNORE)).with_children(fill);
}

fn tag(tags: &mut Parent, text: &str, fill: Color, ink: Color, spacing: f32) {
    let tag = Node {
        height: px(52),
        padding: UiRect::horizontal(px(21)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    tags.spawn(shape(tag, 26.0, fill, 4.0, NAVY))
        .with_children(|tag| placed(tag, set(28.0, 900, ink).spaced(spacing), text));
}

/// A number of chips on the felt.
fn number(parent: &mut Parent, x: f32, y: f32, size: f32, chips: impl ToString) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(x),
            top: px(y),
            ..default()
        },
        Text::new(chips.to_string()),
        TextLayout::no_wrap(),
        set(size, 900, WHITE).font(),
        TextShadow {
            offset: Vec2::new(0.0, size / 20.0),
            color: Color::BLACK.with_alpha(0.5),
        },
        Pickable::IGNORE,
    ));
}

/// Who won what, in the felt between Calla's cards and the board. It is as large as the longest
/// line and the number of lines allow.
fn winners(parent: &mut Parent, view: &View) {
    let lines: Vec<String> = say::winners(view)
        .iter()
        .map(|line| say::plain(line))
        .collect();
    let Some(longest) = lines.iter().max_by_key(|line| line.chars().count()) else {
        return;
    };
    let (_, _, width, height) = WINNERS;
    let tallest = (0.78 * height / lines.len() as f32).min(60.0);
    // The longest line leaves some felt at both ends.
    let largest = set(tallest, 900, WHITE).fitted(0.92 * width, longest);
    let (x, y, ..) = WINNERS;
    let column = Node {
        flex_direction: FlexDirection::Column,
        ..centred(at(x, y, width, height))
    };
    parent
        .spawn((column, Pickable::IGNORE))
        .with_children(|column| {
            for line in &lines {
                placed(column, largest, line);
            }
        });
}

/// Where the winners are named.
const WINNERS: (f32, f32, f32, f32) = (1101.0, 1036.0, 870.0, 124.0);

fn board(parent: &mut Parent, art: &Art, view: &View, help: &Help, won: &Won) {
    let yours = help.made_hand.as_ref().map(|made| &made.best_five);
    // Where a pot is shared, the winners can use different cards of the board.
    let fives: Vec<&BestFive> = match &won.hand {
        Some(hand) => hand.winners.values().collect(),
        None => yours.filter(|_| !won.by_folds()).into_iter().collect(),
    };
    for (index, x) in [1071.0, 1261.0, 1451.0, 1641.0, 1831.0]
        .into_iter()
        .enumerate()
    {
        let Some(card) = view.board.get(index) else {
            parent.spawn(empty_place(at(x, 1166.0, 170.0, 238.0), 20.0));
            continue;
        };
        let edge = playing(fives.iter().copied(), *card, (4.0, 8.0), 22.0);
        paint::card(parent, art, x, 1166.0, &paint::ON_THE_BOARD, *card, edge);
    }
}

/// The edge of a card: thin gold when it is in one of these best fives, and wide with a glow when
/// it is part of what names the hand.
fn playing<'a>(
    fives: impl IntoIterator<Item = &'a BestFive>,
    card: Card,
    (thin, wide): (f32, f32),
    glow: f32,
) -> paint::Edge {
    let places = fives.into_iter().filter_map(|five| {
        let place = five.cards.iter().position(|playing| *playing == card)?;
        Some(place < say::making(five))
    });
    match places.max() {
        Some(true) => paint::Edge {
            glow,
            ..edge(wide, GOLD)
        },
        Some(false) => edge(thin, GOLD),
        None => edge(3.0, NAVY),
    }
}

fn pot(parent: &mut Parent, art: &Art, view: &View) {
    // It has gone to whoever won it.
    if view.settlement.is_some() {
        return;
    }
    // More than one pot is named beside the label. Two lines of them begin higher, for Dorn's cards
    // leave no room at the right and the number of chips none below.
    let small = set(24.0, 600, MINT);
    let pots = say::pots(view).unwrap_or_default();
    let higher = small.line * pots.matches('\n').count() as f32;
    let label = set(30.0, 900, MINT).spaced(3.0);
    words(parent, 2060.0, 1176.0 - higher, label, "POT");
    if !pots.is_empty() {
        words(parent, 2150.0, 1181.0 - higher, small, pots);
    }
    let total = view.pot.total();
    paint::pot_chips(parent, art, total);
    // Four figures as large would reach the public history.
    let (size, lower) = if total < 1000 {
        (92.0, 0.0)
    } else {
        (72.0, 13.0)
    };
    number(parent, 2242.0, 1220.0 + lower, size, total);
    words(parent, 2060.0, 1372.0, small, say::pot_sources(view));
    if let Some(unmatched) = say::unmatched(view) {
        // Keep a 12 px gap before the SO FAR panel at x = 2420.
        let fitted = small.fitted_to(348.0, &unmatched).own_line();
        let top = 1404.0 + 0.5 * (small.line - fitted.line);
        words(parent, 2060.0, top, fitted, unmatched);
    }
}

fn you(parent: &mut Parent, art: &Art, table: &Table, help: &Help, won: &Won) {
    let view = table.view();
    let member = &view.members[&YOU];
    let deciding = view.decision.is_some_and(|it| it.seat == YOU);
    let tag = Vec2::new(100.0, 1232.0);
    tags(parent, tag, |tags| {
        mark(tags, member, deciding, "Your decision", GOLD, NAVY);
    });
    let plate = at(100.0, 1296.0, 476.0, 72.0);
    parent.spawn(shape(
        plate,
        36.0,
        art::over(art::FELT, NAVY, 0.94),
        4.0,
        GOLD,
    ));
    words(parent, 134.0, 1302.0, set(44.0, 800, WHITE), "You");
    let chip = art.chips.cream.clone();
    picture(parent, at(256.0, 1312.0, 58.0, 44.0), chip);
    let stack = member.stack.to_string();
    words(parent, 328.0, 1300.0, set(46.0, 900, GOLD), stack);
    let mint = set(26.0, 600, MINT);
    let this_hand = say::this_hand(member.commitment, member.contribution);
    if let Some(chips) = won.chips.get(&YOU) {
        paint::chips(parent, art, 1404.0, 1436.0, *chips);
        let chips = format!("+{chips}");
        let x = 1530.0 + 35.0 * chips.len() as f32;
        number(parent, 1514.0, 1416.0, 60.0, chips);
        if let Some(this_hand) = this_hand {
            words(parent, x, 1440.0, mint, format!("yours: {this_hand}"));
        }
    } else if member.commitment > 0 {
        let earlier = this_hand.map(|this_hand| format!(" \u{b7} {this_hand}"));
        let earlier = earlier.unwrap_or_default();
        paint::chips(parent, art, 1404.0, 1436.0, member.commitment);
        number(parent, 1514.0, 1416.0, 60.0, member.commitment);
        let digits = member.commitment.to_string().len() as f32;
        let x = 1526.0 + 35.0 * digits;
        words(
            parent,
            x,
            1440.0,
            mint,
            format!("yours, this round{earlier}"),
        );
    } else if let Some(this_hand) = this_hand {
        words(parent, 1404.0, 1440.0, mint, format!("yours: {this_hand}"));
    }

    let made = help.made_hand.as_ref().map(|made| &made.best_five);
    let folded = member.status == Status::Folded && !won.chips.is_empty();
    for (index, x) in [100.0, 346.0].into_iter().enumerate() {
        match view.private_cards {
            Some(cards) => {
                let edge = match (&won.hand, made) {
                    // Gold marks the cards that won.
                    _ if folded || won.by_folds() => edge(3.0, NAVY),
                    (Some(_), _) => playing(won.five_of(YOU), cards[index], (5.0, 9.0), 28.0),
                    (None, Some(_)) => playing(made, cards[index], (5.0, 9.0), 28.0),
                    // Before the flop both are all there is of a hand.
                    (None, None) => edge(5.0, GOLD),
                };
                paint::card(parent, art, x, 1384.0, &paint::YOURS, cards[index], edge);
                if folded {
                    let dimmed = art::over(art::FELT, DEEP_NAVY, 0.7).with_alpha(0.6);
                    let card = at(x, 1384.0, 230.0, 322.0);
                    parent.spawn(shape(card, 26.0, dimmed, 0.0, Color::NONE));
                }
            }
            None => {
                parent.spawn(empty_place(at(x, 1384.0, 230.0, 322.0), 26.0));
            }
        }
    }
    // The hand that won, once a hand has.
    let (name, line, five) = match &won.hand {
        Some(hand) => (hand.name.clone(), hand.line.clone(), Some(&hand.best_five)),
        None if table.is_arriving() => {
            let line = "the first hand is still to come".to_owned();
            (say::hand_name(help), line, made)
        }
        None => (say::hand_name(help), say::hand_line(help), made),
    };
    // Up to the chips and Table Talk on the right.
    let name_set = set(62.0, 900, WHITE).fitted(745.0, &name);
    let line_set = set(30.0, 600, MINT).fitted(745.0, &line);
    words(parent, 620.0, 1425.0, name_set, name);
    words(parent, 622.0, 1505.0, line_set, line);
    match five {
        Some(five) => {
            let making = say::making(five);
            for (index, card) in five.cards.into_iter().enumerate() {
                let edge = if index < making {
                    edge(6.0, GOLD)
                } else {
                    edge(3.0, NAVY)
                };
                let x = 620.0 + 86.0 * index as f32;
                paint::card(parent, art, x, 1560.0, &paint::SMALL, card, edge);
            }
        }
        None if help.private_cards.is_some() => {
            let words = "A hand of five starts on the flop.";
            let set = set(25.0, 600, LILAC).line(34.0);
            let place = Node {
                height: Val::Auto,
                ..at(622.0, 1580.0, 400.0, 0.0)
            };
            paint::paragraph(parent, place, set, set, words);
        }
        None => {}
    }
}

/// The public history, apart from Table Talk, and the control that goes on with it. The still
/// has no place for either. They take the empty felt at the right, in the panel's look.
fn so_far(parent: &mut Parent, table: &Table) {
    let panel = Node {
        overflow: Overflow::clip(),
        ..at(2420.0, 1222.0, 596.0, 214.0)
    };
    parent
        .spawn((
            glass(panel, 24.0, (art::FELT, 0.9), (2.0, 0.2)),
            Control("so far"),
        ))
        .with_children(|panel| {
            let heading = set(20.0, 900, MINT).spaced(3.0);
            let view = table.view();
            let looking_back = table.looking_back().is_some();
            if looking_back {
                words(panel, 24.0, 22.0, heading, "LOOKING BACK");
                let live = table.live_view().moment.position;
                let at = format!("moment {} of {live}", view.moment.position);
                words(panel, 236.0, 22.0, set(20.0, 600, GREY_LILAC), at);
                look_back::steps(panel, view.moment.position, live);
            } else {
                words(panel, 24.0, 22.0, heading, "SO FAR");
            }
            if view.history.len() > 3 && !looking_back {
                let hint = set(20.0, 600, GREY_LILAC);
                words(panel, 130.0, 22.0, hint, "scroll for the start");
            }
            panel
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        overflow: Overflow::scroll_y(),
                        ..at(24.0, 70.0, 548.0, 132.0)
                    },
                    ScrollPosition(Vec2::new(0.0, table.reading.history)),
                    Pickable::default(),
                    Control("history"),
                    History,
                ))
                .with_children(|entries| {
                    let last = view.history.len().saturating_sub(1);
                    if table.is_arriving() {
                        let set = set(24.0, 600, GREY_LILAC).line(33.0);
                        placed(entries, set, "Nothing has been dealt yet.");
                    }
                    for (index, event) in view.history.iter().enumerate() {
                        let ink = if index == last { WHITE } else { GREY_LILAC };
                        let set = set(24.0, 600, ink).line(33.0);
                        let node = Node {
                            flex_shrink: 0.0,
                            ..default()
                        };
                        let entry = say::happened(view, event);
                        let gold = paint::set(24.0, 900, if index == last { GOLD } else { ink });
                        paint::paragraph(entries, node, set, gold, &entry);
                    }
                });
            if table.next() == Next::Continue && !looking_back && !table.runs_by_itself() {
                let pill = centred(at(366.0, 10.0, 214.0, 54.0));
                panel
                    .spawn(shape(pill, 27.0, NAVY, 4.0, GOLD))
                    .insert(pressed("continue", Press::Continue))
                    .with_children(|pill| {
                        placed(pill, set(28.0, 900, WHITE), "Continue \u{203a}");
                    });
            }
        });
}

/// The entries of the public history, which the owner can scroll.
#[derive(Component)]
pub struct History;

/// Scrolls the public history. It changes nothing that is on show elsewhere.
pub fn scroll(
    turned: On<PointerScroll>,
    mut histories: Query<(&mut ScrollPosition, &ComputedNode), With<History>>,
    mut table: ResMut<Table>,
) {
    let Ok((mut position, node)) = histories.get_mut(turned.entity) else {
        return;
    };
    let hidden = paint::hidden(node).y;
    position.y = paint::scrolled(position.y, hidden, turned.unit, turned.y, 33.0);
    // It is on show already, so nothing has to be drawn again. Whoever reads the last entry goes on
    // reading the last one when play adds more.
    let at_the_end = position.y >= hidden;
    let place = if at_the_end { THE_END } else { position.y };
    table.bypass_change_detection().reading.history = place;
}
