//! The owner's action area: Say, Fold, Check or Call, Bet or Raise, and the amount of a wager.
//! Nothing here places a wager but a press of one of the last three buttons.
//!
//! "Say" says what stands in the field for words, as Enter there does, and places nothing. It keeps
//! its place for as long as the owner has that field, also before the first hand and once a hand is
//! over. What else is told or offered in the row of the buttons stands beside it. The field grows
//! upwards with its words. The line above it rises with it, and the buttons stay where they are.
//! Every button and amount is a painted board: coral goes on with play, plum only says something,
//! the amount in gold is the owner's own, and what is closed is grey.
//!
//! The other three stay where they are for the whole hand. At the owner's decision each one submits
//! its action, a closed raise too. While someone else decides they show which action was placed,
//! and a press on them still goes to the game, which refuses it. So a press that comes twice,
//! late or out of turn is answered where the owner is looking. While a line waits to be read these
//! three are closed until the owner writes an answer. Then a quote marks each action that can
//! take the words along. The amount can still be set.
//!
//! All of it stands at the right of the strip of cards, where `art/rounds/05-overhaul` has it: from
//! the top down the line that says what was done last, the field for words, the buttons, and the
//! amounts or why something is closed. While the owner looks back a panel takes the place of all of
//! it: see `look_back`.

use bevy::prelude::*;
use poker_unfolded::{Action, Betting, Choice, Choices, Event, Moment, Seat, Status, View};
use poker_words::{self as say, YOU};
use running_evening::{Arrival, State};

use crate::art::{GOLD, LILAC, NAVY, ON_CLOSED, WHITE};
use crate::buttons::Button;
use crate::growing::{ComesAlong, GivesWay};
use crate::named::Control;
use crate::paint::{
    Parent, Type, at, centred, fitted_words, paragraph, paragraph_width, placed, set, text,
    two_line_paragraph_scale,
};
use crate::pieces::{Painted, Piece, button_tag, large, painted, painted_at};
use crate::play::{ActionButton, Placed, Press, Table, Wager};
use crate::scrolling::{self, LongText, whole};
use crate::so_far;
use crate::softly::Soft;
use crate::talk::{self, ReplyField, Talk};
use crate::tonight::MEMBERS;
use crate::warning::{Warning, warning};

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
    let field = talk.reply_field(table);
    let read_first = talk::waiting_speaker(table)
        .map(|name| format!("{name}’s line waits. Read it, or answer."));
    let line_waits = read_first.is_some();
    // Why something was not done or not said, until something else is done or said.
    let not_said = talk.not_said.as_ref();
    let not_said = not_said.filter(|it| it.then == table.latest());
    let refused = table.refusal.as_ref().filter(|_| !line_waits);
    let refused = refused.or(not_said.map(|it| &it.why));
    let words = match (refused, read_first) {
        (Some(why), _) => why.clone(),
        (None, Some(why)) => say::after_the_latest(view, &why),
        (None, None) => and_who_thinks(table, situation(table)),
    };
    // What the member at the right has won stands down to 1356. The line stays that far below it.
    let lower = if view.settlement.is_some() { 8.0 } else { 0.0 };
    over_the_field(parent, field, lower, &words, refused.is_some());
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
                must_read_first: line_waits && !field.has_words,
                with_words: field.has_words,
            };
            to_decide.draw(parent);
        }
        _ => watching(parent, table),
    }
}

/// The line above the field, beside the button "So far": its left end, its middle and its width.
const LINE: (f32, f32, f32) = (WORDS.0, 1376.0, 654.0);

/// The line above the field, as far up as the field has grown. There it would lie on the cards of the
/// member at the right, so it has a board of its own then, which reaches down behind the field.
fn over_the_field(parent: &mut Parent, field: ReplyField, lower: f32, words: &str, warns: bool) {
    let line = |parent: &mut Parent, place: (f32, f32, f32)| {
        let says = |parent: &mut Parent| last_done(parent, place, words);
        let (x, middle, width) = place;
        let middle = Vec2::new(x + 0.5 * width, middle);
        match warns {
            true => warning(parent, Warning::OverTheField, words, middle, says),
            false => says(parent),
        }
    };
    let grown = field.grown();
    if grown == 0.0 {
        let (x, middle, width) = LINE;
        let all = (at(0.0, 0.0, 0.0, 0.0), GivesWay::rises(0.0));
        parent
            .spawn((all, Pickable::IGNORE))
            .with_children(|parent| line(parent, (x, middle + lower, width)));
        return;
    }
    let (x, y, width, height) = so_far::FIELD;
    let (left, top) = (x - 18.0, LINE.1 - 44.0 - grown);
    // It ends behind the field, and only its upper part shows.
    let (width, height) = (width + 36.0, y + 0.5 * height - grown - top);
    let all = (at(left, top, width, height), GivesWay::rises(top));
    parent
        // Nothing that it covers can be pressed through it.
        .spawn((all, Control("over the field"), Pickable::default()))
        .with_children(|ground| {
            let board = at(0.0, 0.0, width, height);
            ground.spawn((board, painted_at(Piece::Sheet, 0.3), ComesAlong));
            let (x, middle, width) = LINE;
            line(ground, (x - left, middle - grown - top, width));
        });
}

/// A line that says what was done last: in one row, or in two where one would be small.
pub fn last_done(parent: &mut Parent, (x, middle, width): (f32, f32, f32), words: &str) {
    let (large, gold) = (set(32.0, 700, WHITE), set(32.0, 900, GOLD));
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
    let (two, gold) = (set(26.0, 700, WHITE).line(30.0), set(26.0, 900, GOLD));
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
        Some((_, thinking)) if sentence.is_empty() => thinking,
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

/// How wide the scrollbar is beside the words on why play has not begun.
const BAR: f32 = 12.0;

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
    let which = LongText::NotReady;
    let (left, width, height) = (WORDS_BESIDE_SAY.0, WORDS_BESIDE_SAY.1 - 2.0 * BAR, 136.0);
    let shows = (left, BUTTONS.0, width, height);
    let bar = (left + width + BAR, BUTTONS.0, BAR, height);
    let middle = Vec2::new(left + 0.5 * width, BUTTONS.0 + 0.5 * height);
    let says = whys.join("\n");
    warning(parent, Warning::NotReady, &says, middle, |parent| {
        scrolling::column(parent, table, which, shows, bar, |column| {
            for why in &whys {
                // The longest name is wider than the column.
                let small = set(26.0, 600, LILAC).fitted_words_to(shows.2, why);
                text(column, whole(), small.line(which.line()), why);
            }
        });
    });
    for (seat, name) in absent {
        let place = MEMBERS.iter().position(|it| *it == seat).unwrap_or(0);
        let left = AREA.0 + 284.0 * place as f32;
        let node = centred(at(left, UNDER, 268.0, ENDS - UNDER));
        let title = format!("Call {name} again");
        Button::new("call again", Press::CallAgain(seat))
            .draw(parent, node, Painted::with(Piece::CreamButton))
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
    if only_the_end_is_left(view) && !table.hand_is_over() && waits_for_so_far(table) {
        return say::after_the_latest(view, AFTER_SO_FAR);
    }
    // Then the headline has said it.
    if view.settlement.is_some() {
        return String::new();
    }
    say::situation(view)
}

/// Whether nobody has anything left to do in this hand but see who wins: the cards are shown, or everybody but
/// one has folded.
fn only_the_end_is_left(view: &View) -> bool {
    let is_shown = |event: &Event| matches!(event, Event::Showdown { .. });
    matches!(view.betting, Some(Betting::Uncontested { .. })) || view.history.iter().any(is_shown)
}

/// The end of a hand: one large button in place of the actions that goes on to the sheet. For an owner who has
/// come back from the sheet it goes back there.
fn to_the_sheet(parent: &mut Parent, table: &Table) {
    let after = table.view().moment.hand;
    let (name, title) = match table.back_at_the_table() {
        true => ("back", "Back"),
        false => ("continue", "Continue"),
    };
    let note = match table.has_ended() || table.leaving() {
        true => "Everyone\u{2019}s totals",
        false => "Everyone\u{2019}s chips and the next hand",
    };
    let place = (BESIDE_SAY.0, BUTTONS.0, BESIDE_SAY.1, ENDS - BUTTONS.0);
    // Its title is as large as on the boards.
    let look = (place, 44.0, 60.0 / 52.0);
    // It can be pressed before anything is seen of it.
    let button = Button::new(name, Press::ToTheSheet { after }).softly(Soft::WayOn);
    large(parent, Piece::WideCoral, look, (title, note), button);
}

// ---- While the owner decides nothing ----

fn watching(parent: &mut Parent, table: &Table) {
    let view = table.view();
    if only_the_end_is_left(view) {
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
                let press = (place.not_now(), Press::act(decision, action));
                place.draw(parent, &closed(), (title, "not now"), press);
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
    let place = ButtonPlace::of(last.action);
    // Gold, as what the owner has chosen.
    let look = Look {
        quoted: false,
        piece: Piece::ClosedButton,
        title: WHITE,
        note: note(800, GOLD),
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
    let press = ("placed", Press::act(last.decision, last.action));
    place.draw(parent, &look, (&title, &note), press);
}

// ---- At the owner's decision ----

struct ToDecide<'a> {
    table: &'a Table,
    choices: &'a Choices,
    decision: Moment,
    /// Whether a line is to be read first.
    must_read_first: bool,
    with_words: bool,
}

impl ToDecide<'_> {
    fn act(&self, action: Action) -> Press {
        self.press(ActionButton::Fixed(action))
    }

    /// A press made before reading a line cannot turn into a press made afterwards.
    fn press(&self, button: ActionButton) -> Press {
        match self.must_read_first {
            true => Press::ReadFirst,
            false => Press::Place {
                decision: self.decision,
                button,
                waiting: self.table.unread().map(|line| line.number),
            },
        }
    }

    /// A waiting line closes silent actions.
    fn look(&self, look: Look) -> Look {
        match self.must_read_first {
            true => closed(),
            false => Look {
                quoted: self.with_words,
                ..look
            },
        }
    }

    fn draw(&self, parent: &mut Parent) {
        let keep = format!("keep {}", self.choices.fold.left);
        let press = ("fold", self.act(Action::Fold));
        let fold = self.look(light());
        ButtonPlace::Fold.draw(parent, &fold, ("Fold", &keep), press);

        // One of the two is always open: a member owes something or owes nothing.
        let coral = self.look(Look {
            quoted: false,
            piece: Piece::CoralButton,
            title: WHITE,
            note: note(800, WHITE),
        });
        let place = ButtonPlace::Middle;
        if let Choice::Offered(call) = &self.choices.call {
            let title = format!("Call {}", call.cost.to_add);
            let note = format!("{} in \u{b7} {} left", call.cost.total, call.cost.left);
            let press = ("call", self.act(Action::Call));
            place.draw(parent, &coral, (&title, &note), press);
        }
        if let Choice::Offered(cost) = &self.choices.check {
            let note = format!("free \u{b7} {} left", cost.left);
            let press = ("check", self.act(Action::Check));
            place.draw(parent, &coral, ("Check", &note), press);
        }
        self.wager(parent);
    }

    fn wager(&self, parent: &mut Parent) {
        let Some((wager, sizes)) = self.table.wager() else {
            self.no_raise(parent);
            return;
        };
        let open = self.look(light());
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
        let press = (name, self.press(ActionButton::Wager(wager)));
        ButtonPlace::Wager.draw(parent, &open, (title, &note), press);

        let (least, most) = (sizes.least.total, sizes.most.total);
        let now = self.table.total().unwrap_or(least);
        let step = |to: Option<u32>| Press::Amount(to.unwrap_or(now).clamp(least, most));
        let (y, height) = (FIELD.1, FIELD.3);
        let amount = |parent: &mut Parent, name, x, width, text: &str, press| {
            let area = (x, y, width, height);
            button_tag(parent, Piece::BlueTag, area, text, Button::new(name, press));
        };
        let edge = |total: u32| Press::Amount(total);
        amount(
            parent,
            "least",
            FOLD,
            154.0,
            &format!("Least {least}"),
            edge(least),
        );
        amount(
            parent,
            "less",
            2554.0,
            58.0,
            "\u{2212}",
            step(now.checked_sub(1)),
        );
        parent.spawn((
            at(FIELD.0, y, FIELD.2, height),
            painted(Piece::GoldTag),
            Control("amount board"),
        ));
        amount(parent, "more", 2772.0, 58.0, "+", step(now.checked_add(1)));
        amount(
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
        let press = ("closed raise", self.act(not_open(self.table)));
        ButtonPlace::Wager.draw(parent, &closed(), ("Raise", "not open"), press);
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
    let say = Button::new("say", Press::Say);
    let words = ("Say", "no action");
    if !open {
        button(parent, SAY, &closed(), words, say.closes("say, closed"));
        return;
    }
    let look = Look {
        quoted: false,
        piece: Piece::PlumButton,
        title: WHITE,
        note: note(800, WHITE),
    };
    button(parent, SAY, &look, words, say);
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

    /// Draws the button that stands here, which has this name and does this now. It counts as the same one
    /// whatever it does.
    fn draw(
        self,
        parent: &mut Parent,
        look: &Look,
        words: (&str, &str),
        (name, press): (&'static str, Press),
    ) {
        let same = Button::new(name, press).counts_as(self.not_now());
        button(parent, self.place(), look, words, same);
    }

    fn not_now(self) -> &'static str {
        match self {
            ButtonPlace::Fold => "fold, not now",
            ButtonPlace::Middle => "check or call, not now",
            ButtonPlace::Wager => "bet or raise, not now",
        }
    }
}

/// The look of one of the buttons.
struct Look {
    quoted: bool,
    piece: Piece,
    title: Color,
    note: Type,
}

/// How the line under a button's title is set.
const fn note(weight: u16, ink: Color) -> Type {
    set(24.0, weight, ink)
}

fn closed() -> Look {
    Look {
        quoted: false,
        piece: Piece::ClosedButton,
        title: ON_CLOSED,
        note: note(700, ON_CLOSED),
    }
}

/// What the owner can do besides what goes on with play.
fn light() -> Look {
    Look {
        quoted: false,
        piece: Piece::CreamButton,
        title: NAVY,
        note: note(700, NAVY),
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
    button: Button,
) {
    let node = at(x, BUTTONS.0, width, BUTTONS.1);
    button
        .draw(parent, node, Painted::with(look.piece))
        .with_children(|button| {
            // Clear of the line that is painted around them.
            let (x, room) = (25.0, width - 2.0 * 25.0);
            let large = set(42.0, 900, look.title);
            let title_room = if look.quoted {
                let mark = set(46.0, 900, look.title.with_alpha(0.65));
                fitted_words(button, width - 46.0, 13.0, 24.0, mark, "“");
                room - 24.0
            } else {
                room
            };
            fitted_words(button, x, 19.0, title_room, large, title);
            fitted_words(button, x + 1.0, 74.0, room, look.note, note);
        });
}
