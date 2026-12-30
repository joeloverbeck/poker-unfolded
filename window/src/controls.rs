//! The owner's action area: Say, Fold, Check or Call, Bet or Raise, and the amount of a wager.
//! Nothing here places a wager but a press of one of the last three buttons.
//!
//! "Say" says what stands in the field for words, as Enter there does, and places nothing. It keeps
//! its place for as long as the owner has that field, also before the first hand and once a hand is
//! over. What else is told or offered in the row of the buttons stands beside it. The field grows
//! upwards with its words. The line above it rises with it, and the buttons stay where they are.
//!
//! The other three stay where they are for the whole hand. At the owner's decision each one submits
//! its action, a closed raise too. While someone else decides they show which action was placed,
//! and a press on them still goes to the game, which refuses it. So a press that comes twice,
//! late or out of turn is answered where the owner is looking. While a line waits to be read these
//! three are closed, and whose line it is stands above them. The amount can still be set.
//!
//! All of it stands at the right of the strip of cards, where `art/rounds/05-overhaul` has it: from
//! the top down the line that says what was done last, the field for words, the buttons, and the
//! amounts or why something is closed. While the owner looks back a panel takes the place of all of
//! it: see `look_back`.

use bevy::prelude::*;
use poker_unfolded::{Action, Choice, Choices, Event, Moment, Seat, Status};
use poker_words::{self as say, YOU};
use running_evening::{Arrival, State};

use crate::art::{
    self, CORAL, CORAL_WORDS, DEEP_NAVY, FOLDED, GOLD, GREY_LILAC, LILAC, NAVY, NEAR_EDGE, PLUM,
    WHITE,
};
use crate::named::Control;
use crate::paint::{
    self, CORAL_BUTTON, Parent, Type, at, centred, fitted_words, glow, large, paragraph,
    paragraph_width, placed, set, shape, text, two_line_paragraph_scale,
};
use crate::play::{Placed, Press, Table, Wager, pressed};
use crate::scrolling::{self, LongText, whole};
use crate::so_far;
use crate::talk::{self, Field, Talk};
use crate::tonight::MEMBERS;

/// The box that the amount field fills. The field itself outlives every redrawing, so that
/// typing in it is never cut off.
pub const FIELD: (f32, f32, f32, f32) = (2622.0, UNDER, 140.0, 58.0);

/// The left edge of everything here, and how wide it is.
pub const AREA: (f32, f32) = (2204.0, 836.0);

/// Where the words here begin, and how wide they may be.
const WORDS: (f32, f32) = (2212.0, 820.0);

/// The left edge of the first action and of the amount row under it.
const FOLD: f32 = 2390.0;

/// The left edge of "Say", which stands before the first of them, and its width.
const SAY: (f32, f32) = (AREA.0, 176.0);

/// The rest of that row: its left edge and its width. Whatever stands there in place of the other
/// three leaves "Say" where it is.
const BESIDE_SAY: (f32, f32) = (FOLD, AREA.0 + AREA.1 - FOLD);

/// The same for words without a box.
const WORDS_BESIDE_SAY: (f32, f32) = (BESIDE_SAY.0 + 14.0, BESIDE_SAY.1 - 14.0);

/// The upper edge of the buttons, and how high they are.
const BUTTONS: (f32, f32) = (1506.0, 132.0);

/// Where what stands under the buttons begins.
const UNDER: f32 = 1650.0;

/// Where the action area ends, as the strip of cards does.
pub const ENDS: f32 = 1714.0;

pub fn controls(parent: &mut Parent, table: &Table, talk: &Talk) {
    if table.looking_back().is_some() {
        return;
    }
    let view = table.view();
    let field = talk.field(table);
    let read_first = talk::read_first(table);
    let line_waits = read_first.is_some();
    // Why something was not done or not said, until something else is done or said.
    let not_said = talk.not_said.as_ref();
    let not_said = not_said.filter(|it| it.then == table.latest());
    let refused = table.refusal.as_ref().filter(|_| !line_waits);
    let refused = refused.or(not_said.map(|it| &it.why));
    match (refused, read_first) {
        (Some(why), _) => over_the_field(parent, field, why, CORAL_WORDS),
        (None, Some(why)) => {
            over_the_field(parent, field, &say::after_the_latest(view, &why), WHITE);
        }
        (None, None) => {
            over_the_field(
                parent,
                field,
                &and_who_thinks(table, situation(table)),
                WHITE,
            );
        }
    }
    say_button(parent, field.has_words);
    if table.is_arriving() {
        arriving(parent, table);
        return;
    }
    if table.hand_is_over() {
        to_the_sheet(parent, table);
        return;
    }
    match (table.choices(), view.decision) {
        (Some(choices), Some(decision)) => {
            let to_decide = ToDecide {
                table,
                choices,
                decision: decision.moment,
                line_waits,
            };
            to_decide.draw(parent);
        }
        _ => watching(parent, table),
    }
}

/// The line above the field, beside the button "So far": its left end, its middle and its width.
const LINE: (f32, f32, f32) = (WORDS.0, 1376.0, 654.0);

/// The line above the field, as far up as the field has grown. There it would lie on the cards of the
/// member at the right, so it has a ground of its own then, which reaches down behind the field.
fn over_the_field(parent: &mut Parent, field: Field, words: &str, ink: Color) {
    let grown = field.grown();
    if grown == 0.0 {
        last_done(parent, LINE, words, ink);
        return;
    }
    let (x, y, width, height) = so_far::FIELD;
    let (left, top, edge) = (x - 14.0, LINE.1 - 40.0 - grown, 3.0);
    let ground = at(left, top, width + 28.0, y + height - top);
    let line = art::over(NAVY, WHITE, 0.2);
    parent
        .spawn(shape(ground, height / 2.0, NAVY, edge, line))
        // Nothing that it covers can be pressed through it.
        .insert((Control("over the field"), Pickable::default()))
        .with_children(|ground| {
            let (x, middle, width) = LINE;
            let line = (x - left - edge, middle - grown - top - edge, width);
            last_done(ground, line, words, ink);
        });
}

/// A line that says what was done last: in one row, or in two where one would be small.
pub fn last_done(
    parent: &mut Parent,
    (x, middle, width): (f32, f32, f32),
    words: &str,
    ink: Color,
) {
    let (large, gold) = (set(32.0, 700, ink), set(32.0, 900, GOLD));
    let scale = (width / paragraph_width(large, gold, words)).min(1.0);
    if scale * large.size >= 27.0 {
        let (one, gold) = (large.scaled(scale).own_line(), gold.scaled(scale));
        let row = Node {
            position_type: PositionType::Absolute,
            left: px(x),
            top: px(middle - 7.0 - 0.5 * one.line),
            ..default()
        };
        paragraph(parent, row, one, gold, words).insert(TextLayout::no_wrap());
        return;
    }
    let (two, gold) = (set(26.0, 700, ink).line(30.0), set(26.0, 900, GOLD));
    // A little less than the box, so that wrapping never adds a third row.
    let scale = two_line_paragraph_scale(two, gold, width - 14.0, words);
    let two = two.scaled_with_its_line(scale);
    let rows = Node {
        height: Val::Auto,
        ..at(x, middle + 3.0 - two.line, width, 0.0)
    };
    paragraph(parent, rows, two, gold.scaled(scale), words);
}

/// This sentence, and who looks for something to say if it does not tell that already.
fn and_who_thinks(table: &Table, sentence: String) -> String {
    match table.looks_for_words() {
        Some((_, thinking)) if !sentence.contains(&thinking) => format!("{sentence} {thinking}"),
        _ => sentence,
    }
}

/// Who has not sat down before the first hand, or has dozed off since, and how far they have come.
fn not_ready(table: &Table) -> Vec<(Seat, String, Arrival)> {
    let members = MEMBERS.into_iter().filter_map(|seat| {
        let awake = table.dozing(seat).is_none() && !table.comes_back(seat);
        let arrival = table.arrival(seat);
        let arrival = arrival.filter(|it| *it != Arrival::Seated || !awake)?;
        Some((seat, say::name(table.view(), seat), arrival))
    });
    members.collect()
}

/// Before the first hand: who has dozed off, why somebody is unable to come, and the way to call
/// that one again. Each member's button has a place of its own, so none moves under the pointer.
/// Whoever has dozed off is woken at their plate.
fn arriving(parent: &mut Parent, table: &Table) {
    let members = not_ready(table);
    let mut whys = Vec::new();
    let mut absent = Vec::new();
    for (seat, name, arrival) in &members {
        match arrival {
            Arrival::UnableToCome(why) => {
                whys.push(say::cannot_come(name, why));
                absent.push((*seat, name));
            }
            Arrival::TakingTheirSeat(State::DozedOff) => whys.push(say::dozes_on_the_way_in(name)),
            Arrival::Seated if table.dozing(*seat).is_some() => {
                whys.push(say::dozes_before_the_first_hand(name));
            }
            _ => {}
        }
    }
    if whys.is_empty() {
        let waits_for = match waits_for_so_far(table) {
            true => AFTER_SO_FAR,
            false if members.is_empty() => return, // Everybody sits here.
            false => say::WHILE_THEY_COME,
        };
        let quiet = set(26.0, 600, LILAC).line(36.0);
        let place = Node {
            height: Val::Auto,
            ..at(WORDS_BESIDE_SAY.0, BUTTONS.0, WORDS_BESIDE_SAY.1, 0.0)
        };
        text(parent, place, quiet, waits_for);
        return;
    }
    let which = LongText::Settled;
    let (shows, bar) = that_scrolls(column(BUTTONS.0, 136.0));
    scrolling::column(parent, table, which, shows, bar, |column| {
        for why in &whys {
            text(
                column,
                whole(),
                set(26.0, 600, LILAC).line(which.line()),
                why,
            );
        }
    });
    for (seat, name) in absent {
        let place = MEMBERS.iter().position(|it| *it == seat).unwrap_or(0);
        let left = AREA.0 + 284.0 * place as f32;
        let node = centred(at(left, UNDER, 268.0, ENDS - UNDER));
        let title = format!("Call {name} again");
        parent
            .spawn(shape(node, 30.0, WHITE, 4.0, NAVY))
            .insert(pressed("call again", Press::CallAgain(seat)))
            .with_children(|it| placed(it, set(32.0, 900, NAVY).fitted_to(224.0, &title), title));
    }
}

/// The last thing that was done, and then whose decision it is or what play waits for.
fn situation(table: &Table) -> String {
    let view = table.view();
    if let Some((stops_for, _)) = the_talk(table) {
        return say::after_the_latest(view, &stops_for);
    }
    if table.is_arriving() {
        let names = not_ready(table).into_iter().map(|(_, name, _)| name);
        return say::before_the_first_hand(&names.collect::<Vec<_>>());
    }
    if let Some((seat, _)) = table.waits_for()
        && let Some(dozing) = table.dozing(seat)
    {
        return say::after_the_latest(view, &say::dozed_off(view, seat, &dozing));
    }
    say::situation(view)
}

/// What has been settled up to now, in order: chips that went back, and each pot with why it went
/// where it did. That stays to be read while the members see to their chips for the next hand.
pub fn settling(view: &poker_unfolded::View) -> Vec<String> {
    let mut settled = Vec::new();
    for event in &view.history {
        match event {
            Event::Returned(back) => settled.push(say::came_back(view, back)),
            Event::PotAwarded(pot) => settled.push(say::awarded(view, pot)),
            Event::ToppedUp { .. } | Event::Rebought { .. } | Event::Left { .. } => {}
            // Chips can also go back before the last cards come, and play goes on from there.
            _ => settled.clear(),
        }
    }
    settled
}

/// A column of words from `y` on beside "Say", with its scrollbar.
const fn column(y: f32, height: f32) -> scrolling::Area {
    (WORDS_BESIDE_SAY.0, y, WORDS_BESIDE_SAY.1, height)
}

/// Where the words of such a column show, and its scrollbar at the right end of it.
fn that_scrolls((x, y, width, height): scrolling::Area) -> (scrolling::Area, scrolling::Area) {
    let bar = 12.0;
    let shows = (x, y, width - 2.0 * bar, height);
    (shows, (x + width - bar, y, bar, height))
}

/// What has been settled, or else is to be known of the moment on show, one after another. Why a pot
/// between three or four hands went where it did can need more lines than this place shows.
pub fn settled(parent: &mut Parent, table: &Table, settled: &[String], place: scrolling::Area) {
    let line = LongText::Settled.line();
    let (set_, gold) = (set(26.0, 600, LILAC).line(line), set(26.0, 900, GOLD));
    let (shows, bar) = that_scrolls(place);
    scrolling::column(parent, table, LongText::Settled, shows, bar, |column| {
        for (index, one) in settled.iter().enumerate() {
            let apart = Node {
                margin: UiRect::top(px(if index > 0 { 12 } else { 0 })),
                ..whole()
            };
            paragraph(column, apart, set_, gold, one);
        }
    });
}

/// The end of a hand, as `shared-hand-ends` of the second round has it: one large
/// button that goes on to the sheet. Why the pots went where they did stays above it. For an owner
/// who has come back from the sheet the button goes back there.
fn to_the_sheet(parent: &mut Parent, table: &Table) {
    let view = table.view();
    // Three whole lines.
    settled(
        parent,
        table,
        &settling(view),
        column(BUTTONS.0 - 2.0, 102.0),
    );
    let after = view.moment.hand;
    let what = match table.has_ended() {
        true => "everyone\u{2019}s totals",
        false => "everyone\u{2019}s chips and the next hand",
    };
    let (name, title, note) = match table.back_at_the_table() {
        true => ("back", "Back", format!("to {what}")),
        false => {
            let note = format!("Hand {after} is over. On to {what}.");
            ("continue", "Continue", note)
        }
    };
    let press = pressed(name, Press::ToTheSheet { after });
    let node = at(BESIDE_SAY.0, 1608.0, BESIDE_SAY.1, ENDS - 1608.0);
    large(parent, node, &CORAL_BUTTON, title, &note, press);
}

// ---- While the owner decides nothing ----

fn watching(parent: &mut Parent, table: &Table) {
    let view = table.view();
    let pots = settling(view);
    if !pots.is_empty() {
        // The next pot comes by itself, so all of them stay.
        let waits = waits_for_so_far(table);
        let height = if waits { 136.0 } else { 208.0 };
        settled(parent, table, &pots, column(BUTTONS.0, height));
        if waits {
            under(parent, AFTER_SO_FAR);
        }
        return;
    }
    let own = &view.members[&YOU];
    // An action shown as placed belongs to this betting round. A new round starts afresh.
    let last = table.placed().filter(|last| {
        let since = view.history[last.decision.position..].iter();
        !since
            .into_iter()
            .any(|event| matches!(event, Event::BoardDealt { .. }))
    });
    let done = match own.status {
        Status::Folded => Some(say::folded(view)),
        Status::AllIn => {
            Some("All your chips are in. You have no more choices in this hand.".to_owned())
        }
        Status::In if say::betting_is_over(view) => {
            Some("There is no more betting, so you have no more choices in this hand.".to_owned())
        }
        Status::In => None,
    };
    if let Some(done) = done {
        let text = format!("{done} {}", by_itself(table));
        if let Some(last) = last {
            already_placed(parent, &last);
            under(parent, &text);
            return;
        }
        let place = Node {
            height: Val::Auto,
            ..at(WORDS_BESIDE_SAY.0, BUTTONS.0, WORDS_BESIDE_SAY.1, 0.0)
        };
        let (set_, gold) = (set(26.0, 600, LILAC).line(36.0), set(26.0, 900, GOLD));
        paragraph(parent, place, set_, gold, &text);
        return;
    }

    // Once the game says that someone has set a target in this round, there is something to
    // call and to raise.
    let wager = not_open(table);
    let not_now = [
        (ButtonPlace::Fold, "Fold", Action::Fold),
        match view.target_set_by {
            Some(_) => (ButtonPlace::Middle, "Call", Action::Call),
            None => (ButtonPlace::Middle, "Check", Action::Check),
        },
        match wager {
            Action::Raise { .. } => (ButtonPlace::Wager, "Raise", wager),
            _ => (ButtonPlace::Wager, "Bet", wager),
        },
    ];
    for (place, title, action) in not_now {
        match &last {
            Some(last) if ButtonPlace::of(last.action) == place => {
                already_placed(parent, last);
            }
            _ => {
                // The decision on show is someone else's, or nobody's.
                let decision = view.decision.map_or(view.moment, |it| it.moment);
                let press = pressed(place.not_now(), Press::Act { decision, action });
                button(parent, place.place(), &closed(), (title, "not now"), press);
            }
        }
    }
    let why = match view.big_blind {
        Some(_) => "This is not your decision.",
        None => "Your choices open at your decision.",
    };
    under(parent, &format!("{why} {}", by_itself(table)));
}

/// Nothing has to be pressed to see what the others do. Play stops only for a member who has stopped
/// answering.
fn by_itself(table: &Table) -> String {
    let waits_for = table.waits_for().map(|(seat, _)| seat);
    if let Some(seat) = waits_for
        && let Some(dozing) = table.dozing(seat)
    {
        return say::play_waits(table.view(), seat, &dozing);
    }
    if waits_for_so_far(table) {
        return AFTER_SO_FAR.to_owned();
    }
    match the_talk(table) {
        Some((_, goes_on)) => goes_on.to_owned(),
        None => "Play goes on by itself.".to_owned(),
    }
}

/// Whether play would go on by itself if "So far" were not open over it.
fn waits_for_so_far(table: &Table) -> bool {
    table.so_far_open && table.unread().is_none()
}

const AFTER_SO_FAR: &str = "Play goes on once you close \u{201c}So far\u{201d}.";

/// What play stops for while the talk holds it up, and how it goes on.
fn the_talk(table: &Table) -> Option<(String, &'static str)> {
    table.stops_for_the_talk().then_some(())?;
    if let Some(line) = table.unread() {
        let name = table.names().remove(&line.by)?;
        return Some((
            say::line_waits(&name),
            "Play goes on once you have read it.",
        ));
    }
    let (_, thinking) = table.looks_for_words()?;
    Some((thinking, "Play goes on by itself."))
}

/// The button of an action that the game has taken. It still submits that action for that
/// decision, so the game can say that it counts once.
fn already_placed(parent: &mut Parent, last: &Placed) {
    let place = ButtonPlace::of(last.action).place();
    let look = Look {
        fill: NAVY,
        stroke: 4.0,
        line: GOLD,
        title: WHITE,
        note: note(800, GOLD),
        glows: false,
    };
    let (title, note) = match last.action {
        Action::Fold => ("Fold".to_owned(), "placed".to_owned()),
        Action::Check => ("Check".to_owned(), "placed".to_owned()),
        Action::Call => (
            format!("Call {}", last.cost.to_add),
            format!("{} in \u{b7} placed", last.cost.total),
        ),
        Action::Bet { to } => ("Bet".to_owned(), format!("to {to} \u{b7} placed")),
        Action::Raise { to } => ("Raise".to_owned(), format!("to {to} \u{b7} placed")),
    };
    let press = Press::Act {
        decision: last.decision,
        action: last.action,
    };
    let press = pressed("placed", press);
    button(parent, place, &look, (&title, &note), press);
}

// ---- At the owner's decision ----

struct ToDecide<'a> {
    table: &'a Table,
    choices: &'a Choices,
    decision: Moment,
    /// Whether a line is to be read first.
    line_waits: bool,
}

impl ToDecide<'_> {
    fn act(&self, action: Action) -> Press {
        self.unless_a_line_waits(Press::Act {
            decision: self.decision,
            action,
        })
    }

    /// A button that is drawn while a line waits does nothing, also if the line has been read by
    /// the time that the press on it is looked at.
    fn unless_a_line_waits(&self, press: Press) -> Press {
        match self.line_waits {
            true => Press::ReadFirst,
            false => press,
        }
    }

    /// While a line waits nothing pressed is placed. The buttons say what they say otherwise, in the
    /// look of a closed one.
    fn look(&self, look: Look) -> Look {
        match self.line_waits {
            true => closed(),
            false => look,
        }
    }

    fn draw(&self, parent: &mut Parent) {
        let fold = Look {
            fill: WHITE,
            stroke: 4.0,
            line: NAVY,
            title: NAVY,
            note: note(700, FOLDED),
            glows: false,
        };
        let keep = format!("keep {}", self.choices.fold.left);
        let press = pressed("fold", self.act(Action::Fold));
        let fold = self.look(fold);
        button(
            parent,
            ButtonPlace::Fold.place(),
            &fold,
            ("Fold", &keep),
            press,
        );

        // One of the two is always open: a member owes something or owes nothing.
        let coral = Look {
            fill: CORAL,
            stroke: 4.0,
            line: WHITE,
            title: WHITE,
            note: note(800, WHITE),
            glows: true,
        };
        let coral = self.look(coral);
        let place = ButtonPlace::Middle.place();
        if let Choice::Offered(call) = &self.choices.call {
            let title = format!("Call {}", call.cost.to_add);
            let note = format!("{} in \u{b7} {} left", call.cost.total, call.cost.left);
            let press = pressed("call", self.act(Action::Call));
            button(parent, place, &coral, (&title, &note), press);
        }
        if let Choice::Offered(cost) = &self.choices.check {
            let note = format!("free \u{b7} {} left", cost.left);
            let press = pressed("check", self.act(Action::Check));
            button(parent, place, &coral, ("Check", &note), press);
        }
        self.wager(parent);
    }

    fn wager(&self, parent: &mut Parent) {
        let Some((wager, sizes)) = self.table.wager() else {
            self.no_raise(parent);
            return;
        };
        // Coral acts, so it has the coral line, and only
        // the call is filled.
        let open = Look {
            fill: NAVY,
            stroke: 4.0,
            line: CORAL,
            title: WHITE,
            note: note(800, WHITE),
            glows: false,
        };
        let open = self.look(open);
        let (name, title) = match wager {
            Wager::Bet => ("bet", "Bet"),
            Wager::Raise => ("raise", "Raise"),
        };
        let (note, told) = match self.table.preview() {
            Some(Ok(preview)) => {
                let cost = preview.cost;
                let adds = format!("adds {}", cost.to_add);
                let told = match (wager, preview.raises_target_by) {
                    (Wager::Raise, Some(by)) => format!("by {by} \u{b7} {adds}"),
                    _ => adds,
                };
                (format!("to {} \u{b7} {} left", cost.total, cost.left), told)
            }
            Some(Err(refusal)) => (
                "not this amount".to_owned(),
                say::plain(&say::judged(self.table.view(), YOU, refusal)),
            ),
            None => ("no amount".to_owned(), "Type whole chips.".to_owned()),
        };
        let press = self.unless_a_line_waits(Press::Wager {
            decision: self.decision,
            wager,
        });
        let press = pressed(name, press);
        button(
            parent,
            ButtonPlace::Wager.place(),
            &open,
            (title, &note),
            press,
        );

        let (least, most) = (sizes.least.total, sizes.most.total);
        let now = self.table.total().unwrap_or(least);
        let step = |to: Option<u32>| Press::Amount(to.unwrap_or(now).clamp(least, most));
        let (y, height) = (FIELD.1, FIELD.3);
        let pill = |parent: &mut Parent, name, x, width, text: &str, press| {
            let area = (x, y, width, height);
            paint::pill(parent, NEAR_EDGE, area, (WHITE, text)).insert(pressed(name, press));
        };
        let edge = |total: u32| Press::Amount(total);
        pill(
            parent,
            "least",
            FOLD,
            154.0,
            &format!("Least {least}"),
            edge(least),
        );
        pill(
            parent,
            "less",
            2554.0,
            58.0,
            "\u{2212}",
            step(now.checked_sub(1)),
        );
        parent.spawn(shape(
            at(FIELD.0, y, FIELD.2, height),
            12.0,
            DEEP_NAVY,
            3.0,
            GOLD,
        ));
        pill(parent, "more", 2772.0, 58.0, "+", step(now.checked_add(1)));
        pill(
            parent,
            "most",
            2840.0,
            200.0,
            &format!("Most {most}"),
            edge(most),
        );
        // Left of them, in at most two lines.
        let width = FOLD - 14.0 - AREA.0;
        let small = set(23.0, 700, LILAC).line(28.0);
        let scale = small.two_line_scale(width - 8.0, &told);
        let node = centred(at(AREA.0, y, width, height));
        parent
            .spawn((node, Pickable::IGNORE))
            .with_children(|beside| {
                let set = small.scaled_with_its_line(scale);
                text(beside, Node::default(), set, &told);
            });
    }

    /// A raise that the rules close, with the reason, or with what a call for the whole stack
    /// is for, which leaves nothing to raise with.
    fn no_raise(&self, parent: &mut Parent) {
        let press = pressed("closed raise", self.act(not_open(self.table)));
        let words = ("Raise", "not open");
        button(parent, ButtonPlace::Wager.place(), &closed(), words, press);
        let view = self.table.view();
        let whole_stack = match &self.choices.call {
            Choice::Offered(call) => call.whole_stack.as_ref(),
            Choice::Closed(_) => None,
        };
        match (whole_stack, &self.choices.raise) {
            (Some(all_in), _) => {
                let text = format!("This call is all-in. {}", say::all_in_for(view, all_in));
                under(parent, &text);
            }
            (None, Choice::Closed(rule)) => {
                under(
                    parent,
                    &format!("No raise. {}", say::why_closed(view, YOU, *rule)),
                );
            }
            (None, Choice::Offered(_)) => {}
        }
    }
}

/// The bet or the raise that a press asks for where none is offered: a raise once the game says
/// that someone has set a target in this round, a bet before. The game refuses it for whose
/// decision it is, or for the rule that closes it, before any amount counts, so it asks for the
/// target as it stands.
fn not_open(table: &Table) -> Action {
    let view = table.view();
    match view.target_set_by {
        Some(_) => Action::Raise { to: view.target },
        None => Action::Bet { to: view.target },
    }
}

// ---- The buttons ----

/// "Say", which says what stands in the field and places nothing. It is closed while there is
/// nothing to say.
fn say_button(parent: &mut Parent, open: bool) {
    let words = ("Say", "no action");
    if !open {
        button(parent, SAY, &closed(), words, Control("say, closed"));
        return;
    }
    let look = Look {
        fill: PLUM,
        stroke: 4.0,
        line: LILAC,
        title: WHITE,
        note: note(800, WHITE),
        glows: false,
    };
    button(parent, SAY, &look, words, pressed("say", Press::Say));
}

/// Where one of the three buttons stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonPlace {
    Fold,
    /// Check or Call.
    Middle,
    /// Bet or Raise.
    Wager,
}

impl ButtonPlace {
    fn of(action: Action) -> Self {
        match action {
            Action::Fold => ButtonPlace::Fold,
            Action::Check | Action::Call => ButtonPlace::Middle,
            Action::Bet { .. } | Action::Raise { .. } => ButtonPlace::Wager,
        }
    }

    /// Its left edge and its width.
    fn place(self) -> (f32, f32) {
        match self {
            ButtonPlace::Fold => (FOLD, 190.0),
            ButtonPlace::Middle => (2590.0, 214.0),
            ButtonPlace::Wager => (2814.0, 226.0),
        }
    }

    fn not_now(self) -> &'static str {
        match self {
            ButtonPlace::Fold => "fold, not now",
            ButtonPlace::Middle => "check or call, not now",
            ButtonPlace::Wager => "bet or raise, not now",
        }
    }
}

/// The look of one of the three buttons.
struct Look {
    fill: Color,
    stroke: f32,
    line: Color,
    title: Color,
    note: Type,
    glows: bool,
}

/// How the line under a button's title is set.
const fn note(weight: u16, ink: Color) -> Type {
    set(24.0, weight, ink)
}

fn closed() -> Look {
    let under = art::mixed(NEAR_EDGE, NAVY, 0.6);
    Look {
        fill: art::over(NEAR_EDGE, NAVY, 0.6),
        stroke: 3.0,
        line: art::over(under, WHITE, 0.33),
        title: GREY_LILAC,
        note: note(700, GREY_LILAC),
        glows: false,
    }
}

/// At most two lines under the buttons.
fn under(parent: &mut Parent, text: &str) {
    let full = set(25.0, 600, LILAC).line(32.0);
    let full_gold = set(25.0, 900, GOLD);
    // A little less than the box, so that wrapping never adds a third line.
    let scale = two_line_paragraph_scale(full, full_gold, WORDS.1 - 20.0, text);
    let set_ = full.scaled_with_its_line(scale);
    let gold = full_gold.scaled(scale);
    let place = Node {
        height: Val::Auto,
        ..at(WORDS.0, UNDER, WORDS.1, 0.0)
    };
    paragraph(parent, place, set_, gold, text);
}

fn button(
    parent: &mut Parent,
    (x, width): (f32, f32),
    look: &Look,
    (title, note): (&str, &str),
    press: impl Bundle,
) {
    let glow = match look.glows {
        true => vec![glow(28.0, CORAL)],
        false => Vec::new(),
    };
    let node = at(x, BUTTONS.0, width, BUTTONS.1);
    parent
        .spawn((
            shape(node, 30.0, look.fill, look.stroke, look.line),
            BoxShadow(glow),
        ))
        .insert(press)
        .with_children(|button| {
            let (x, room) = (22.0, width - 2.0 * 22.0);
            let (large, inset) = (set(46.0, 900, look.title), Vec2::splat(look.stroke));
            let [above, below] =
                [Vec2::new(x, 15.0), Vec2::new(x + 1.0, 78.0)].map(|it| it - inset);
            fitted_words(button, above.x, above.y, room, large, title);
            fitted_words(button, below.x, below.y, room, look.note, note);
        });
}
