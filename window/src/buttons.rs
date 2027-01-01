//! How every button answers the pointer, as `art/rounds/08-pot-and-movement` has it: it lifts under the pointer, goes
//! down when it is pressed and springs back, and a closed one only shakes.
//!
//! A [`Button`] is drawn in two boxes. Its [`Area`] is what the pointer finds, and never moves. The painted [`Cap`]
//! in it does. So a pointer at the lower edge stays on a button that lifts away from it.
//!
//! All buttons are drawn afresh after every change, and some then say or do something else in the same place. What
//! counts here is [`Which`] one it is, so it goes on from where it was. None of this does or delays what a press
//! does: `pressed` in the crate's root does that, and tells of it here.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::picking::hover::HoverMap;
use bevy::prelude::*;
use bevy::window::{RequestRedraw, WindowEvent};
use poker_unfolded::Seat;

use crate::art::{self, NEAR_EDGE};
use crate::by_itself::Clock;
use crate::moving::{in_and_out, ms, part};
use crate::named::Control;
use crate::paint::{Parent, shadow};
use crate::pieces::{Painted, Piece};
use crate::play::Press;
use crate::reacting::Grows;
use crate::softly::Soft;
use crate::{Pressing, under};

/// Which button it is, whatever it says or does now: a name for its place, and whose it is where several have the
/// same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Which(pub &'static str, pub Option<Seat>);

/// What a button is called, and what a press on it does.
#[derive(Clone, Copy)]
pub struct Button {
    name: &'static str,
    press: Option<Press>,
    which: Which,
    soft: Option<Soft>,
    grows: Option<Grows>,
}

/// What can be pressed of a button.
#[derive(Component)]
pub struct Area {
    which: Which,
    is_closed: bool,
}

/// What is seen of a button, and moves: a painted board with the words on it.
#[derive(Component)]
pub struct Cap {
    which: Which,
    is_closed: bool,
}

impl Area {
    pub fn which(&self) -> Which {
        self.which
    }
}

impl Button {
    pub fn new(name: &'static str, press: Press) -> Self {
        Button {
            name,
            press: Some(press),
            which: Which(
                name,
                match press {
                    Press::CallAgain(seat) | Press::Wake(seat) => Some(seat),
                    Press::GoOnWithout { seat, .. } => Some(seat),
                    _ => None,
                },
            ),
            soft: None,
            grows: None,
        }
    }

    /// The closed form of this one, which a press asks for nothing.
    pub fn closes(self, name: &'static str) -> Self {
        Button {
            name,
            press: None,
            ..self
        }
    }

    /// The same button as others that stand in its place at other times, by this name.
    pub fn counts_as(self, name: &'static str) -> Self {
        let Which(_, seat) = self.which;
        Button {
            which: Which(name, seat),
            ..self
        }
    }

    /// A button that is seen only as this comes. It can be pressed from the first moment.
    pub fn softly(self, soft: Soft) -> Self {
        let soft = Some(soft);
        Button { soft, ..self }
    }

    /// The same for one that is seen only as it grows with something else.
    pub fn grows(self, grows: Grows) -> Self {
        let grows = Some(grows);
        Button { grows, ..self }
    }

    /// Draws this button with such a cap, which holds its words.
    pub fn draw<'a>(
        self,
        parent: &'a mut Parent,
        node: Node,
        painted: Painted,
    ) -> EntityCommands<'a> {
        let (around, within) = apart(node);
        let mut area = parent.spawn(around);
        self.presses(&mut area, painted);
        let mut around = area.id();
        let commands = parent.commands_mut();
        let whole = Node {
            width: percent(100),
            height: percent(100),
            ..default()
        };
        if let Some(soft) = self.soft {
            let soft = (soft, Control(self.name), Pickable::IGNORE);
            around = commands.spawn((ChildOf(around), whole.clone(), soft)).id();
        }
        if let Some(grows) = self.grows {
            let grows = (grows, Pickable::IGNORE);
            around = commands.spawn((ChildOf(around), whole, grows)).id();
        }
        let cap = self.cap(within, painted);
        let cap = commands.spawn((ChildOf(around), cap)).id();
        commands.entity(cap)
    }

    /// Makes something else the area of this button, whose [`Self::cap`] stands in it.
    pub fn presses(self, area: &mut EntityCommands, painted: Painted) {
        let (which, is_closed) = (self.which, looks_closed(painted));
        let pressed = (Pickable::default(), Control(self.name));
        area.insert((pressed, Area { which, is_closed }));
        if let Some(press) = self.press {
            area.insert(press);
        }
    }

    /// What is seen of this button, without an area of its own.
    pub fn cap(self, node: Node, painted: Painted) -> impl Bundle {
        let (which, is_closed) = (self.which, looks_closed(painted));
        let node = Node {
            border_radius: painted.piece.round(),
            ..node
        };
        let cap = Cap { which, is_closed };
        let dark = art::over(NEAR_EDGE, Color::BLACK, 0.5).alpha();
        let shadow = High::AT_REST.shadow(dark);
        (node, painted.looks(), shadow, cap)
    }
}

/// A button is closed when it is painted so. Some closed ones have a press all the same, which tells why.
fn looks_closed(painted: Painted) -> bool {
    painted.piece == Piece::ClosedButton
}

/// The box that takes a place among others, and the one that fills it and lays out what it holds.
fn apart(node: Node) -> (Node, Node) {
    let around = Node {
        position_type: node.position_type,
        left: node.left,
        top: node.top,
        width: node.width,
        height: node.height,
        margin: node.margin,
        ..default()
    };
    let within = Node {
        position_type: PositionType::Relative,
        left: Val::Auto,
        top: Val::Auto,
        // One that is as wide as its words makes its area as wide.
        width: match node.width {
            Val::Auto => Val::Auto,
            _ => percent(100),
        },
        height: percent(100),
        margin: UiRect::ZERO,
        ..node
    };
    (around, within)
}

/// How high above its place a cap is, in pixels of the still. Its light, its size and its shadow follow from that.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct High(f32);

const LIFTS: Duration = ms(340);
const GOES_DOWN: Duration = ms(70);

/// How long a closed button shakes, and how far to the right it is after each part of that time.
const SHAKES: Duration = ms(260);
const SHAKEN: [(f32, f32); 5] = [
    (0.0, 0.0),
    (0.25, -7.0),
    (0.6, 6.0),
    (0.85, -3.0),
    (1.0, 0.0),
];

/// How far to the right a button is that has been shaking for so long.
fn shaken(time: Duration) -> f32 {
    let part = part(time, SHAKES);
    let sides = SHAKEN.array_windows().find(|[_, next]| part <= next.0);
    let [before, next] = sides.expect("it ends with the whole");
    let on = (part - before.0) / (next.0 - before.0);
    before.1.lerp(next.1, in_and_out(on))
}

impl High {
    const AT_REST: High = High(0.0);
    const LIFTED: High = High(8.0);
    const DOWN: High = High(-5.0);

    /// Which part of the way up it is, or down.
    fn parts(self) -> (f32, f32) {
        let part = |of: High| (self.0 / of.0).max(0.0);
        (part(High::LIFTED), part(High::DOWN))
    }

    /// Its shadow, which is this dark. At rest the cap hides it.
    fn shadow(self, dark: f32) -> BoxShadow {
        let (up, _) = self.parts();
        let below = shadow(16.0 * up, 10.0 * up, Color::BLACK.with_alpha(dark));
        BoxShadow(vec![ShadowStyle {
            spread_radius: px(-6.0 * (1.0 - up).max(0.0)),
            ..below
        }])
    }

    /// As in the film it gets a little lighter as it lifts, and a little darker and smaller as it goes down.
    fn light(self) -> f32 {
        let (up, down) = self.parts();
        1.0 + 0.05 * (up - down)
    }

    fn size(self) -> f32 {
        let (_, down) = self.parts();
        1.0 - 0.015 * down
    }
}

/// How one button answers.
#[derive(Clone, Copy, Default)]
struct Answer {
    /// Where it goes from and to, and since when.
    from: High,
    to: High,
    since: Duration,
    /// When it was pressed last while it was open, and while it was closed.
    pressed: Option<Duration>,
    shaken: Option<Duration>,
}

impl Answer {
    fn takes(&self) -> Duration {
        match self.to {
            High::DOWN => GOES_DOWN,
            _ => LIFTS,
        }
    }

    fn goes_to(&mut self, to: High, now: Duration) {
        if self.to != to {
            *self = Answer {
                from: self.at(now),
                to,
                since: now,
                ..*self
            };
        }
    }

    fn at(&self, now: Duration) -> High {
        let passed = part(now.saturating_sub(self.since), self.takes());
        High(self.from.0.lerp(self.to.0, springs(passed)))
    }

    fn aside(&self, now: Duration) -> f32 {
        self.shaken.map_or(0.0, |at| shaken(now.saturating_sub(at)))
    }

    /// It goes all the way down for the shortest click, also if that has closed it.
    fn goes_down(&self, now: Duration) -> bool {
        self.pressed.is_some_and(|at| now < at + GOES_DOWN)
    }

    fn moves(&self, now: Duration) -> bool {
        let shakes = self.shaken.is_some_and(|at| now < at + SHAKES);
        let goes = self.from != self.to && now < self.since + self.takes();
        shakes || goes || self.goes_down(now)
    }
}

/// How far something has come after this part of its time, if it goes too far first and springs back: the curve of
/// the chosen film, which CSS writes as `cubic-bezier(0.3, 1.9, 0.5, 1)`.
fn springs(part: f32) -> f32 {
    let curve = |one: f32, two: f32, at: f32| {
        let left = 1.0 - at;
        3.0 * left * left * at * one + 3.0 * left * at * at * two + at.powi(3)
    };
    // How far along the curve this part of the time is, halved closer and closer.
    let (mut before, mut after) = (0.0, 1.0);
    for _ in 0..20 {
        let middle = 0.5 * (before + after);
        match curve(0.3, 0.5, middle) < part {
            true => before = middle,
            false => after = middle,
        }
    }
    match part {
        0.0 | 1.0 => part,
        _ => curve(1.9, 1.0, after),
    }
}

/// What the pointers do to the buttons, and how those on show answer.
#[derive(Resource, Default)]
pub struct Buttons {
    /// Those that a pointer is on, and whether it holds them down, so that letting go there counts.
    under: Vec<(Which, bool)>,
    answers: BTreeMap<Which, Answer>,
    only_move: bool,
}

impl Buttons {
    /// One has been pressed.
    pub fn press(&mut self, area: &Area, now: Duration) {
        let answer = self.answers.entry(area.which).or_default();
        match area.is_closed {
            true => answer.shaken = Some(now),
            false => answer.pressed = Some(now),
        }
    }

    /// Whether another picture has been asked for only because one still moves.
    #[cfg(any(test, feature = "undrawn"))]
    pub fn only_move(&self) -> bool {
        self.only_move
    }
}

/// Notes which buttons the pointers are on by now, and hold down.
pub fn look_under(
    mut buttons: ResMut<Buttons>,
    hovered: Res<HoverMap>,
    pressing: Res<Pressing>,
    areas: Query<(&Area, Option<&Press>)>,
    mut came: MessageReader<WindowEvent>,
    mut has_left: Local<bool>,
) {
    // Bevy has the mouse stay where it was last seen when it leaves the window or another covers that.
    for event in came.read() {
        match event {
            WindowEvent::CursorLeft(_) => *has_left = true,
            WindowEvent::CursorEntered(_) | WindowEvent::CursorMoved(_) => *has_left = false,
            _ => {}
        }
    }
    buttons.under.clear();
    for pointer in hovered.keys() {
        if *has_left && pointer.is_mouse() {
            continue;
        }
        let down = pressing.down.get(pointer);
        for (area, press) in under(&hovered, pointer).filter_map(|it| areas.get(it).ok()) {
            let is_held = press.is_some_and(|it| down.is_some_and(|down| down.contains(it)));
            buttons.under.push((area.which, is_held));
        }
    }
}

type Drawn<'a> = (
    Ref<'a, Cap>,
    &'a mut UiTransform,
    &'a mut BoxShadow,
    &'a mut ImageNode,
);

/// Puts each cap where it is by now, and asks for the next picture while one moves.
pub fn put(
    mut buttons: ResMut<Buttons>,
    clock: Res<Clock>,
    mut caps: Query<Drawn>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    let now = clock.now();
    let Buttons {
        under,
        answers,
        only_move,
    } = &mut *buttons;
    // One that has gone begins at rest if it comes again.
    answers.retain(|which, _| caps.iter().any(|(cap, ..)| cap.which == *which));
    // What a pointer that rests is on now is known in the next picture.
    let (mut are_new, mut one_moves) = (false, false);
    for (cap, mut at, mut below, mut picture) in &mut caps {
        let which = cap.which;
        let is_under = under.iter().any(|it| it.0 == which);
        let is_held = under.contains(&(which, true));
        let answer = answers.entry(which).or_default();
        let to = match cap.is_closed {
            _ if answer.goes_down(now) => High::DOWN,
            false if is_held => High::DOWN,
            false if is_under => High::LIFTED,
            _ => High::AT_REST,
        };
        answer.goes_to(to, now);
        let high = answer.at(now);
        at.set_if_neq(UiTransform {
            translation: Val2::px(answer.aside(now), -high.0),
            scale: Vec2::splat(high.size()),
            ..default()
        });
        // What comes softly is as faint as it has just been made.
        let strong = below.first().map_or(0.0, |it| it.color.alpha());
        below.set_if_neq(high.shadow(strong));
        let light = Color::srgb(high.light(), high.light(), high.light());
        let light = light.with_alpha(picture.color.alpha());
        if picture.color != light {
            picture.color = light;
        }
        one_moves |= answer.moves(now);
        are_new |= cap.is_added();
    }
    *only_move = one_moves && !are_new;
    if one_moves || are_new {
        redraw.write(RequestRedraw);
    }
}
