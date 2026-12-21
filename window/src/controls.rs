//! The owner's action area: Fold, Check or Call, Bet or Raise, and the amount of a wager.
//! Nothing here places a wager but a press of one of the three buttons.

use bevy::prelude::*;
use poker_unfolded::{Action, Choice, Choices, Moment, Status};
use staged_hand::{Next, YOU};

use crate::art::{
    self, CORAL, CORAL_WORDS, DEEP_NAVY, FOLDED, GOLD, GREY_LILAC, LILAC, NAVY, NEAR_EDGE, WHITE,
};
use crate::paint::{Parent, Type, at, centred, glass, glow, paragraph, placed, set, shape, words};
use crate::play::{Press, Table, Wager, pressed};
use crate::words as say;

/// The box that the amount field fills. The field itself outlives every redrawing, so that
/// typing in it is never cut off.
pub const FIELD: (f32, f32, f32, f32) = (2302.0, 1650.0, 150.0, 58.0);

pub fn controls(parent: &mut Parent, table: &Table) {
    let view = table.view();
    let (line, ink) = match &table.refusal {
        Some(why) => (format!("Not placed. {why} Nothing changed."), CORAL_WORDS),
        None => (say::situation(view, table.next()), WHITE),
    };
    let bold = set(32.0, 700, ink);
    let gold = set(32.0, 900, GOLD);
    let place = Node {
        height: Val::Auto,
        ..at(2068.0, 1448.0, 980.0, 0.0)
    };
    paragraph(parent, place, bold, gold, None, &line);

    match (table.next(), table.choices(), view.decision) {
        (Next::Stopped(stopped), ..) => stop(parent, &say::stopped(view, stopped)),
        (_, Some(choices), Some(decision)) => {
            let to_decide = ToDecide {
                table,
                choices,
                decision: decision.moment,
            };
            to_decide.draw(parent);
        }
        (next, ..) => aside(parent, &watching(table, next)),
    }
}

/// What the owner is told while they have nothing to decide.
fn watching(table: &Table, next: Next) -> String {
    let you = &table.view().members[&YOU];
    if next == Next::HandOver {
        return "Close the window to leave. Opening it again deals the same hand afresh."
            .to_owned();
    }
    match you.status {
        Status::Folded => format!(
            "You have folded. You keep *{}*, and the *{}* you put in stays in the pot. Continue \
             to watch the hand.",
            you.stack, you.contribution
        ),
        _ => {
            "Your choices come here at your decision. Continue to see what happens next.".to_owned()
        }
    }
}

fn aside(parent: &mut Parent, text: &str) {
    let place = Node {
        height: Val::Auto,
        ..at(2068.0, 1512.0, 900.0, 0.0)
    };
    let (set_, gold) = (set(28.0, 600, LILAC).line(40.0), set(28.0, 900, GOLD));
    paragraph(parent, place, set_, gold, None, text);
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
            paragraph(sign, Node::default(), set_, gold, None, text);
        });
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

struct ToDecide<'a> {
    table: &'a Table,
    choices: &'a Choices,
    decision: Moment,
}

impl ToDecide<'_> {
    fn draw(&self, parent: &mut Parent) {
        let act = |action| Press::Act {
            decision: self.decision,
            action,
        };
        let fold = Look {
            fill: WHITE,
            stroke: 4.0,
            line: NAVY,
            title: NAVY,
            note: set(28.0, 700, FOLDED),
            glows: false,
        };
        let keep = format!("keep {}", self.choices.fold.left);
        let press = Some(act(Action::Fold));
        button(parent, "fold", 2064.0, 270.0, &fold, ("Fold", &keep), press);

        let coral = Look {
            fill: CORAL,
            stroke: 4.0,
            line: WHITE,
            title: WHITE,
            note: set(28.0, 800, WHITE),
            glows: true,
        };
        let (name, title, note, press) = match (&self.choices.call, &self.choices.check) {
            (Choice::Offered(call), _) => (
                "call",
                format!("Call {}", call.cost.to_add),
                format!("{} in \u{b7} {} left", call.cost.total, call.cost.left),
                Some(act(Action::Call)),
            ),
            (_, Choice::Offered(cost)) => (
                "check",
                "Check".to_owned(),
                format!("free \u{b7} {} left", cost.left),
                Some(act(Action::Check)),
            ),
            _ => ("call", "Call".to_owned(), "not open".to_owned(), None),
        };
        let look = if press.is_some() { coral } else { closed() };
        button(parent, name, 2350.0, 350.0, &look, (&title, &note), press);
        self.wager(parent);
    }

    fn wager(&self, parent: &mut Parent) {
        let Some((wager, sizes)) = self.table.wager() else {
            let not_open = ("Raise", "not open");
            button(parent, "raise", 2716.0, 300.0, &closed(), not_open, None);
            if let Choice::Closed(rule) = &self.choices.raise {
                let place = Node {
                    height: Val::Auto,
                    ..at(2068.0, 1652.0, 950.0, 0.0)
                };
                let set_ = set(25.0, 600, LILAC).line(32.0);
                let gold = set(25.0, 900, GOLD);
                let why = format!("No raise. {}", say::why_closed(self.table.view(), *rule));
                paragraph(parent, place, set_, gold, None, &why);
            }
            return;
        };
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
        let (name, title) = match wager {
            Wager::Bet => ("bet", "Bet"),
            Wager::Raise => ("raise", "Raise"),
        };
        let target = self.table.view().target;
        let (note, told) = match self.table.preview() {
            Some(Ok(cost)) => {
                let adds = format!("adds {}", cost.to_add);
                let told = match wager {
                    Wager::Bet => adds,
                    Wager::Raise => format!("by {} \u{b7} {adds}", cost.total - target),
                };
                (format!("to {} \u{b7} {} left", cost.total, cost.left), told)
            }
            Some(Err(refusal)) => (
                "not this amount".to_owned(),
                crate::paint::plain(&say::refused(self.table.view(), refusal)),
            ),
            None => ("no amount".to_owned(), "Type whole chips.".to_owned()),
        };
        let press = Some(Press::Wager {
            decision: self.decision,
            wager,
        });
        button(parent, name, 2716.0, 300.0, &open, (title, &note), press);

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

fn button(
    parent: &mut Parent,
    name: &'static str,
    x: f32,
    width: f32,
    look: &Look,
    (title, note): (&str, &str),
    press: Option<Press>,
) {
    let glow = match look.glows {
        true => vec![glow(28.0, CORAL)],
        false => Vec::new(),
    };
    let node = at(x, 1504.0, width, 136.0);
    let mut button = parent.spawn((
        shape(node, 30.0, look.fill, look.stroke, look.line),
        BoxShadow(glow),
    ));
    if let Some(press) = press {
        button.insert(pressed(name, press));
    }
    button.with_children(|button| {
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
