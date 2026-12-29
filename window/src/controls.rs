//! The owner's action area: Fold, Check or Call, Bet or Raise, and the amount of a wager.
//! Nothing here places a wager but a press of one of the three buttons.
//!
//! The buttons stay where they are for the whole hand. At the owner's decision each one submits
//! its action, a closed raise too. While someone else decides they show which action was placed,
//! and a press on them still goes to the game, which refuses it. So a press that comes twice,
//! late or out of turn is answered where the owner is looking. While a line waits to be read all
//! three are closed, and whose line it is stands above them. The amount can still be set.

use bevy::prelude::*;
use poker_unfolded::{Action, Choice, Choices, Event, Seat, Status};
use poker_words as say;
use running_evening::{Arrival, State};
use staged_hand::{Next, YOU};

use crate::art::{
    self, CORAL, CORAL_WORDS, DEEP_NAVY, FOLDED, GOLD, GREY_LILAC, LILAC, NAVY, NEAR_EDGE, WHITE,
};
use crate::paint::{
    CORAL_BUTTON, Parent, Type, at, centred, glass, glow, large, paragraph, paragraph_width,
    placed, set, shape, text, two_line_paragraph_scale, words,
};
use crate::play::{Asked, Placed, Press, Table, Wager, pressed};
use crate::scrolling::{self, LongText, whole};
use crate::talk::{self, Talk};
use crate::tonight::MEMBERS;

/// The box that the amount field fills. The field itself outlives every redrawing, so that
/// typing in it is never cut off.
pub const FIELD: (f32, f32, f32, f32) = (2302.0, 1650.0, 150.0, 58.0);

pub fn controls(parent: &mut Parent, table: &Table, talk: &Talk) {
    if table.is_arriving() {
        arriving(parent, table);
        return;
    }
    let view = table.view();
    let looking_back = table.looking_back().is_some();
    if table.runs_by_itself() && table.hand_is_over() && !looking_back {
        to_the_sheet(parent, table);
        return;
    }
    let read_first = talk::read_first(table, talk);
    let line_waits = read_first.is_some();
    let (line, ink) = match (read_first, &table.refusal) {
        (Some(why), _) => (why, WHITE),
        // A refusal belongs to the live moment, and waits there.
        (None, Some(why)) if !looking_back => (why.clone(), CORAL_WORDS),
        _ => (situation(table), WHITE),
    };
    let full = set(32.0, 700, ink);
    let full_gold = set(32.0, 900, GOLD);
    let measured = paragraph_width(full, full_gold, &line);
    let scale = if measured > 950.0 {
        950.0 / measured
    } else {
        1.0
    };
    let bold = full.scaled(scale).own_line();
    let gold = full_gold.scaled(scale).own_line();
    let top = 1448.0 + 0.5 * (full.line - bold.line);
    let place = Node {
        position_type: PositionType::Absolute,
        left: px(2068.0),
        top: px(top),
        ..default()
    };
    paragraph(parent, place, bold, gold, &line).insert(TextLayout::no_wrap());

    match (table.next(), table.choices(), view.decision) {
        (Next::Stopped(stopped), ..) => stop(parent, &say::stopped(view, stopped)),
        (Next::HandOver, ..) => watching(parent, table),
        (_, Some(choices), Some(decision)) => {
            let to_decide = ToDecide {
                table,
                choices,
                decision: table.asked(decision.moment),
                line_waits,
            };
            to_decide.draw(parent);
        }
        _ => watching(parent, table),
    }
}

/// Before the first hand: whom it waits for, who has dozed off, why somebody is unable to come, and
/// the way to call that one again. Each member's button has a place of its own, so none moves under
/// the pointer. Whoever has dozed off is woken at their plate.
fn arriving(parent: &mut Parent, table: &Table) {
    let members = MEMBERS.into_iter().filter_map(|seat| {
        let awake = table.dozing(seat).is_none() && !table.comes_back(seat);
        let arrival = table.arrival(seat);
        let arrival = arrival.filter(|it| *it != Arrival::Seated || !awake)?;
        Some((seat, say::name(table.view(), seat), arrival))
    });
    let members: Vec<(Seat, String, Arrival)> = members.collect();
    let names: Vec<String> = members.iter().map(|(_, name, _)| name.clone()).collect();
    let line = match the_talk(table) {
        Some((stops_for, _)) => stops_for,
        None => say::before_the_first_hand(&names),
    };
    // Keep the line within the 950 px column above what follows so long names stay on one line.
    let full = set(32.0, 700, WHITE);
    let bold = full.fitted_to(950.0, &line).own_line();
    let top = 1448.0 + 0.5 * (full.line - bold.line);
    words(parent, 2068.0, top, bold, line);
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
        if members.is_empty() {
            return; // Everybody sits here.
        }
        let quiet = set(26.0, 600, LILAC).line(36.0);
        let place = Node {
            height: Val::Auto,
            ..at(2068.0, 1504.0, 950.0, 0.0)
        };
        text(parent, place, quiet, say::WHILE_THEY_COME);
        return;
    }
    let which = LongText::Settled;
    let (shows, bar) = (
        (2068.0, 1500.0, 950.0, 102.0),
        (3026.0, 1500.0, 12.0, 102.0),
    );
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
        let node = centred(at(2064.0 + 324.0 * place as f32, 1614.0, 308.0, 92.0));
        let title = format!("Call {name} again");
        parent
            .spawn(shape(node, 30.0, WHITE, 4.0, NAVY))
            .insert(pressed("call again", Press::CallAgain(seat)))
            .with_children(|it| placed(it, set(32.0, 900, NAVY).fitted_to(260.0, &title), title));
    }
}

/// Whose decision it is, or what the hand waits for. Once it is over, where to go from here.
fn situation(table: &Table) -> String {
    let view = table.view();
    if table.looking_back().is_some() {
        return say::situation(view, table.next());
    }
    let next = table.next();
    if let Some((stops_for, _)) = the_talk(table) {
        return stops_for;
    }
    if let Some((seat, _)) = table.waits_for()
        && let Some(dozing) = table.dozing(seat)
    {
        return say::dozed_off(view, seat, &dozing);
    }
    match next {
        _ if next != Next::HandOver => say::situation(view, next),
        // It ended by itself, and the owner has a moment to see it.
        _ if table.runs_by_itself() => "The hand is over.".to_owned(),
        _ if table.leaving() => {
            "The hand is over. You are leaving: Leave is at the top right.".to_owned()
        }
        _ if table.practises() => {
            "The hand is over. Play again or go back to the hall, at the top right.".to_owned()
        }
        _ => "The hand is over. Play again or leave, at the top right.".to_owned(),
    }
}

/// What has been settled up to now, in order: chips that went back, and each pot with why it went
/// where it did. That stays to be read while the members see to their chips for the next hand.
fn settling(view: &poker_unfolded::View) -> Vec<String> {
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

/// Why the pots went where they did, from `y` on. A pot between three or four hands can need more
/// lines than its `height` shows.
fn settled(parent: &mut Parent, table: &Table, settled: &[String], (y, height): (f32, f32)) {
    let line = LongText::Settled.line();
    let (set_, gold) = (set(26.0, 600, LILAC).line(line), set(26.0, 900, GOLD));
    let bar = (3026.0, y, 12.0, height);
    let shows = (2068.0, y, 950.0, height);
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

/// The end of a hand in an evening, as `shared-hand-ends` of the second round has it: one large
/// button that goes on to the sheet. Why the pots went where they did stays above it. For an owner
/// who has come back from the sheet the button goes back there.
fn to_the_sheet(parent: &mut Parent, table: &Table) {
    let view = table.view();
    // Three whole lines.
    settled(parent, table, &settling(view), (1454.0, 102.0));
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
    let node = at(2064.0, 1574.0, 952.0, 132.0);
    large(parent, node, &CORAL_BUTTON, title, &note, press);
}

// ---- While the owner decides nothing ----

fn watching(parent: &mut Parent, table: &Table) {
    let view = table.view();
    let so_far = settling(view);
    if !so_far.is_empty() {
        // Each "Continue" of the staged hand waits until one pot has been read. In an
        // evening the next comes by itself, so all of them stay.
        let from = match table.runs_by_itself() {
            true => 0,
            false => so_far.len() - 1,
        };
        settled(parent, table, &so_far[from..], (1500.0, 208.0));
        return;
    }
    let own = &view.members[&YOU];
    let looking_back = table.looking_back().is_some();
    // An action shown as placed belongs to this betting round. A new round starts afresh.
    let last = table.placed().filter(|last| {
        let since = view.history[last.decision.moment.position..].iter();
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
        let x = match last {
            Some(last) => {
                already_placed(parent, 2064.0, &last);
                2436.0
            }
            None => 2068.0,
        };
        let place = Node {
            height: Val::Auto,
            ..at(x, 1504.0, 3030.0 - x, 0.0)
        };
        let (set_, gold) = (set(26.0, 600, LILAC).line(36.0), set(26.0, 900, GOLD));
        let text = match (looking_back, table.runs_by_itself()) {
            (true, _) => done,
            (false, true) => format!("{done} {}", by_itself(table)),
            (false, false) => format!("{done} Continue to watch it."),
        };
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
                already_placed(parent, place.place().0, last);
            }
            _ => {
                // The decision on show is someone else's, or nobody's.
                let decision = view.decision.map_or(view.moment, |it| it.moment);
                let decision = table.asked(decision);
                let press = pressed(place.not_now(), Press::Act { decision, action });
                button(parent, place.place(), &closed(), (title, "not now"), press);
            }
        }
    }
    if looking_back {
        under(parent, LOOKING_BACK);
        return;
    }
    let why = match view.big_blind {
        Some(_) => "This is not your decision.",
        None => "Your choices open at your decision.",
    };
    let then = match table.runs_by_itself() {
        true => by_itself(table),
        false => "Continue to see what happens next.".to_owned(),
    };
    under(parent, &format!("{why} {then}"));
}

/// In an evening nothing has to be pressed to see what the others do. It stops only for a member
/// who has stopped answering.
fn by_itself(table: &Table) -> String {
    let waits_for = table.waits_for().map(|(seat, _)| seat);
    if let Some(seat) = waits_for
        && let Some(dozing) = table.dozing(seat)
    {
        return say::play_waits(table.view(), seat, &dozing);
    }
    match the_talk(table) {
        Some((_, goes_on)) => goes_on.to_owned(),
        None => "Play goes on by itself.".to_owned(),
    }
}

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

/// Under the buttons while the owner looks back at an earlier moment.
const LOOKING_BACK: &str =
    "You are looking back at an earlier moment. Nothing you press here is placed.";

/// The button of an action that the game has taken. It still submits that action for that
/// decision, so the game can say that it counts once.
fn already_placed(parent: &mut Parent, x: f32, last: &Placed) {
    let (_, width) = ButtonPlace::of(last.action).place();
    let look = Look {
        fill: NAVY,
        stroke: 4.0,
        line: GOLD,
        title: WHITE,
        note: set(28.0, 800, GOLD),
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
    button(parent, (x, width), &look, (&title, &note), press);
}

fn stop(parent: &mut Parent, text: &str) {
    let sign = Node {
        padding: UiRect::all(px(20)),
        ..at(2064.0, 1504.0, 952.0, 208.0)
    };
    parent
        .spawn(shape(
            sign,
            30.0,
            art::over(NEAR_EDGE, NAVY, 0.94),
            4.0,
            CORAL,
        ))
        .with_children(|sign| {
            let (set_, gold) = (set(28.0, 600, WHITE).line(38.0), set(28.0, 900, GOLD));
            paragraph(sign, Node::default(), set_, gold, text);
        });
}

// ---- At the owner's decision ----

struct ToDecide<'a> {
    table: &'a Table,
    choices: &'a Choices,
    decision: Asked,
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

    /// While a line waits, and at an earlier moment, nothing pressed is placed. The buttons say what
    /// they say otherwise, in the look of a closed one.
    fn look(&self, look: Look) -> Look {
        match self.line_waits || self.table.looking_back().is_some() {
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
            note: set(28.0, 700, FOLDED),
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
            note: set(28.0, 800, WHITE),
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
        if self.table.looking_back().is_some() {
            self.sizes_then(parent, wager, sizes);
            return;
        }
        // The still draws an open raise nowhere: coral acts, so it has the coral line, and only
        // the call is filled.
        let open = Look {
            fill: NAVY,
            stroke: 4.0,
            line: CORAL,
            title: WHITE,
            note: set(28.0, 800, WHITE),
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
            let node = centred(at(x, y, width, height));
            parent
                .spawn(glass(node, height / 2.0, (NEAR_EDGE, 0.8), (2.0, 0.4)))
                .insert(pressed(name, press))
                .with_children(|pill| placed(pill, set(27.0, 700, WHITE), text));
        };
        let edge = |total: u32| Press::Amount(total);
        pill(
            parent,
            "least",
            2064.0,
            160.0,
            &format!("Least {least}"),
            edge(least),
        );
        pill(
            parent,
            "less",
            2234.0,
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
        pill(parent, "more", 2462.0, 58.0, "+", step(now.checked_add(1)));
        pill(
            parent,
            "most",
            2530.0,
            178.0,
            &format!("Most {most}"),
            edge(most),
        );
        words(parent, 2724.0, y + 12.0, set(25.0, 700, LILAC), told);
    }

    /// A bet or a raise as it was offered at an earlier moment: its range, and nothing to size.
    fn sizes_then(&self, parent: &mut Parent, wager: Wager, sizes: poker_unfolded::Sizes) {
        let (name, title) = match wager {
            Wager::Bet => ("bet", "Bet"),
            Wager::Raise => ("raise", "Raise"),
        };
        let (least, most) = (sizes.least.total, sizes.most.total);
        let note = format!("to {least}\u{2013}{most}");
        let press = Press::Wager {
            decision: self.decision,
            wager,
        };
        let press = pressed(name, press);
        button(
            parent,
            ButtonPlace::Wager.place(),
            &closed(),
            (title, &note),
            press,
        );
        under(parent, LOOKING_BACK);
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
            ButtonPlace::Fold => (2064.0, 270.0),
            ButtonPlace::Middle => (2350.0, 350.0),
            ButtonPlace::Wager => (2716.0, 300.0),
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

fn closed() -> Look {
    let under = art::mixed(NEAR_EDGE, NAVY, 0.6);
    Look {
        fill: art::over(NEAR_EDGE, NAVY, 0.6),
        stroke: 3.0,
        line: art::over(under, WHITE, 0.33),
        title: GREY_LILAC,
        note: set(28.0, 700, GREY_LILAC),
        glows: false,
    }
}

/// At most two lines under the buttons.
fn under(parent: &mut Parent, text: &str) {
    let full = set(25.0, 600, LILAC).line(32.0);
    let full_gold = set(25.0, 900, GOLD);
    // Fit to 930 px inside the 950 px wrapping box so greedy wrapping never adds a third line.
    let scale = two_line_paragraph_scale(full, full_gold, 930.0, text);
    let set_ = full.scaled(scale).line(32.0 * scale);
    let gold = full_gold.scaled(scale);
    let place = Node {
        height: Val::Auto,
        ..at(2068.0, 1652.0, 950.0, 0.0)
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
    let node = at(x, 1504.0, width, 136.0);
    parent
        .spawn((
            shape(node, 30.0, look.fill, look.stroke, look.line),
            BoxShadow(glow),
        ))
        .insert(press)
        .with_children(|button| {
            let inset = 32.0 - look.stroke;
            words(
                button,
                inset,
                8.0 - look.stroke,
                set(56.0, 900, look.title),
                title,
            );
            words(button, inset + 2.0, 84.0 - look.stroke, look.note, note);
        });
}
