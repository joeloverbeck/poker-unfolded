//! The window's own app for its tests: an evening from its hall or its table on, whose clock the test
//! sets. Bevy lays everything out, finds what is under the pointer
//! and fills the fields as it does on a display, but nothing is drawn and no display is there. What
//! the mouse and the keyboard send is written where Bevy hands on winit's events. Winit's own key
//! events cannot be made here, so no test holds a key while the window gets the keyboard, or
//! presses a modified Space.

use std::collections::BTreeSet;
use std::time::Duration;

use bevy::app::{PluginsState, TerminalCtrlCHandlerPlugin};
use bevy::ecs::system::SystemState;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseButtonInput;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::log::LogPlugin;
use bevy::picking::PickingSettings;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::WgpuSettings;
use bevy::text::{EditableText, TextEdit, TextElement};
use bevy::time::TimeUpdateStrategy;
use bevy::ui::UiGlobalTransform;
use bevy::window::{
    CursorMoved, Ime, PrimaryWindow, RequestRedraw, WindowCloseRequested, WindowEvent,
    WindowFocused,
};
use bevy::winit::{RawWinitWindowEvent, WinitPlugin};
use poker_unfolded::Action;
#[cfg(feature = "undrawn")]
use running_evening::Bell;

mod layout;

#[cfg(test)]
pub use layout::{LaidCard, LaidChip, LaidPlate, LaidPot, LaidRow, LaidSheet, LineOnItsWay};

use crate::arrivals::Arrivals;
use crate::arriving::Arriving;
use crate::buttons::{Buttons, Cap};
use crate::by_itself::Clock;
use crate::deciding::Deciding;
use crate::gliding::Gliding;
use crate::going::Going;
use crate::growing::Growing;
use crate::moving::Moving;
use crate::named::Control;
use crate::opening::Sheets;
use crate::pieces::{Painted, Piece};
use crate::play::{Press, Table, Underway};
use crate::reacting::Reacting;
use crate::rolling::Roll;
use crate::tonight::Tonight;
use crate::warning::Warnings;
use crate::writing::Read;

/// More frames than the window ever asks for after one frame's input while nothing moves.
const TOO_MANY: usize = 200;

pub struct Played {
    app: App,
    window: Entity,
    /// Where the pointer is once all that is coming has come.
    pointer: Vec2,
    /// What comes in the next frame, in this order.
    pub coming: Vec<WindowEvent>,
    /// How long something has to have moved for the clock to stop. It counts for what moves now or next.
    stop: Option<Duration>,
    /// The same for the way to another place. What else moves waits for that.
    stop_on_the_way: Option<Duration>,
}

impl Played {
    #[cfg(test)]
    pub fn speakers(&self) -> crate::room::Mixer {
        self.app.world().resource::<crate::room::Room>().mixer(289)
    }

    #[cfg(test)]
    pub fn focus(&mut self, focused: bool) {
        let window = self.window;
        self.app
            .world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .focused = focused;
        self.coming.push(WindowEvent::WindowFocused(WindowFocused {
            window,
            focused,
        }));
        self.next();
    }

    /// An evening, whose clock stands still until [`Self::later`], and goes on with the frames only while
    /// something moves.
    pub fn evening(underway: Underway) -> Self {
        Self::at(Table::at(underway))
    }

    /// The club's hall, on the same clock.
    pub fn in_the_hall(tonight: Tonight) -> Self {
        Self::at(Table::in_the_hall(tonight))
    }

    /// Lets this much time pass at once, and then shows what the window shows. What moves then takes more time.
    pub fn later(&mut self, time: Duration) {
        self.pass(time);
        self.next();
    }

    pub fn now(&self) -> Duration {
        self.app.world().resource::<Clock>().now()
    }

    /// The same, and shows nothing of it yet, as when the last picture took that long.
    pub fn pass(&mut self, time: Duration) {
        let now = self.now() + time;
        self.app.world_mut().insert_resource(Clock::at(now));
    }

    /// Whether anything on the table still moves.
    #[cfg(test)]
    pub fn moves(&self) -> bool {
        let moving = self.app.world().resource::<Moving>();
        moving.moved_for().is_some()
    }

    /// How long after what moves has begun the cards come, which wait for the chips of the same event.
    #[cfg(test)]
    pub fn cards_wait(&self) -> Duration {
        let movement = self.app.world().resource::<Moving>().movement();
        movement.map_or(Duration::ZERO, |it| it.chips_take())
    }

    /// Has the frames stop once what moves then has moved for so long. The next ones go on from there.
    pub fn stop_within(&mut self, time: Duration) {
        self.stop = Some(time);
    }

    /// The same for the next way from one place to another, and for the one that the window is on.
    #[cfg(test)]
    pub fn stop_on_the_way(&mut self, time: Duration) {
        self.stop_on_the_way = Some(time);
    }

    /// Whoever plays the members rings this in place of what wakes a window on a display.
    #[cfg(feature = "undrawn")]
    pub fn rings(&mut self, bell: Bell) {
        self.app.world_mut().resource_mut::<Table>().rings(bell);
    }

    /// Lets time pass up to when the evening goes on by itself, and until what moves then has come to rest.
    pub fn until_due(&mut self) {
        let due = self.table().due().expect("something is due");
        self.later(due.saturating_sub(self.now()));
        assert_ne!(self.table().due(), Some(due), "it is still due");
    }

    fn at(table: Table) -> Self {
        let mut app = App::new();
        let nothing_drawn = RenderPlugin {
            render_creation: WgpuSettings {
                backends: None,
                ..default()
            }
            .into(),
            ..default()
        };
        let plugins = DefaultPlugins.set(crate::own_window()).set(nothing_drawn);
        // It takes a stop signal for a wish to quit, which no test looks at, so that `timeout`
        // would leave a test running that hangs.
        let plugins = plugins.disable::<TerminalCtrlCHandlerPlugin>();
        app.add_plugins(plugins.disable::<WinitPlugin>().disable::<LogPlugin>());
        // The tests click faster than a hand does. Two quick clicks on a field would select a word.
        app.insert_resource(PickingSettings {
            multi_click_interval: Duration::ZERO,
            ..default()
        });
        app.add_message::<RawWinitWindowEvent>();
        crate::set_up(&mut app, table);
        app.add_plugins(crate::orders::StatedOrders);
        app.insert_resource(Clock::at(Duration::ZERO));
        // Bevy's own time goes on by the frame, so that nothing here is waited out.
        let frame = TimeUpdateStrategy::ManualDuration(Duration::from_millis(10));
        app.insert_resource(frame);
        while app.plugins_state() == PluginsState::Adding {
            std::thread::yield_now();
        }
        app.finish();
        app.cleanup();
        let world = app.world_mut();
        let mut windows = world.query_filtered::<Entity, With<PrimaryWindow>>();
        let window = windows.single(world).expect("the window");
        let mut hand = Played {
            app,
            window,
            pointer: Vec2::ZERO,
            coming: Vec::new(),
            stop: None,
            stop_on_the_way: None,
        };
        hand.next();
        hand.next();
        hand
    }

    // ---- What comes in the next frame ----

    /// The pointer moves to the middle of what `is` finds, unless it is there already.
    pub fn point_at(&mut self, what: &str, is: impl Fn(&Control, Option<&Press>) -> bool) {
        let world = self.app.world_mut();
        let mut controls = world.query::<(
            &Control,
            Option<&Press>,
            &ComputedNode,
            &UiGlobalTransform,
            &InheritedVisibility,
        )>();
        let mut found = controls
            .iter(world)
            .filter(|(control, press, _, _, seen)| seen.get() && is(control, *press));
        let (_, _, _, place, _) = found
            .next()
            .unwrap_or_else(|| panic!("{what} is not on show"));
        let place = place.translation;
        let window = world.get::<Window>(self.window).expect("the window");
        let position = place / window.scale_factor();
        if position != self.pointer {
            self.move_to(position);
        }
    }

    pub fn move_to(&mut self, position: Vec2) {
        self.pointer = position;
        self.coming.push(WindowEvent::CursorMoved(CursorMoved {
            window: self.window,
            position,
            delta: None,
        }));
    }

    /// The pointer leaves the window, and nothing tells where it has gone.
    #[cfg(test)]
    pub fn leaves_the_window(&mut self) {
        let window = self.window;
        let left = WindowEvent::CursorLeft(bevy::window::CursorLeft { window });
        self.coming.push(left);
        self.next();
    }

    pub fn point(&mut self, control: &str) {
        self.point_at(control, |it, _| it.0 == control);
    }

    /// The pointer moves by less than any control is wide.
    pub fn move_a_little(&mut self) {
        self.move_to(self.pointer + Vec2::ONE);
    }

    /// The left button goes down, or up, where the pointer is.
    pub fn button(&mut self, state: ButtonState) {
        let button = MouseButtonInput {
            button: MouseButton::Left,
            state,
            window: self.window,
        };
        self.coming.push(WindowEvent::MouseButtonInput(button));
    }

    /// The pointer moves onto a control, and clicks it.
    pub fn click(&mut self, control: &str) {
        self.point(control);
        self.button(ButtonState::Pressed);
        self.button(ButtonState::Released);
    }

    pub fn click_at(&mut self, place: Vec2) {
        self.move_to(place);
        self.button(ButtonState::Pressed);
        self.button(ButtonState::Released);
    }

    /// The owner comes back to this window from another one.
    pub fn gets_the_keyboard_back(&mut self) {
        for focused in [false, true] {
            let window = self.window;
            let focused = WindowFocused { window, focused };
            self.coming.push(WindowEvent::WindowFocused(focused));
        }
        self.next();
    }

    pub fn key(&mut self, key_code: KeyCode, logical_key: Key, state: ButtonState) {
        let text = match &logical_key {
            Key::Character(text) => Some(text.clone()),
            Key::Space => Some(" ".into()),
            _ => None,
        };
        let key = KeyboardInput {
            key_code,
            logical_key,
            state,
            text: text.filter(|_| state.is_pressed()),
            repeat: false,
            window: self.window,
        };
        self.coming.push(WindowEvent::KeyboardInput(key));
    }

    /// Words that an input method or a dead key composes.
    pub fn compose(&mut self, words: &str) {
        self.coming.push(WindowEvent::Ime(Ime::Commit {
            window: self.window,
            value: words.into(),
        }));
    }

    /// Taps the keys that type `words`, with Shift around a capital, as a hand does.
    pub fn keys(&mut self, words: &str) {
        use ButtonState::{Pressed, Released};
        for letter in words.chars() {
            let (code, key) = match letter {
                ' ' => (KeyCode::Space, Key::Space),
                '\n' => (KeyCode::Enter, Key::Enter),
                _ => (KeyCode::KeyA, Key::Character(letter.to_string().into())),
            };
            if letter.is_uppercase() {
                self.key(KeyCode::ShiftLeft, Key::Shift, Pressed);
            }
            self.key(code, key.clone(), Pressed);
            self.key(code, key, Released);
            if letter.is_uppercase() {
                self.key(KeyCode::ShiftLeft, Key::Shift, Released);
            }
        }
    }

    pub fn enter(&mut self) {
        self.keys("\n");
    }

    // ---- Frames ----

    /// Whether another picture is asked for now, also for a button that moves.
    #[cfg(test)]
    pub fn draws_on(&mut self) -> bool {
        self.frame() || self.asked_by_buttons() > 0
    }

    /// How many pictures are asked for only because a button or the amount still moves. None of that goes on
    /// before a test moves the clock, and nothing else waits for it.
    fn asked_by_buttons(&self) -> usize {
        let world = self.app.world();
        let buttons = world.resource::<Buttons>().only_move();
        usize::from(buttons)
            + usize::from(world.resource::<Roll>().goes_on())
            + usize::from(world.resource::<crate::horn::Horn>().moving)
    }

    /// One frame, with all that comes in it. Says whether the window asks for another, leaving out what it only
    /// needs for its buttons.
    pub fn frame(&mut self) -> bool {
        // As Bevy hands on winit's events: each by its kind, and all of them in their order.
        let world = self.app.world_mut();
        for event in self.coming.drain(..) {
            match event.clone() {
                WindowEvent::CursorMoved(it) => drop(world.write_message(it)),
                WindowEvent::CursorLeft(it) => drop(world.write_message(it)),
                WindowEvent::MouseButtonInput(it) => drop(world.write_message(it)),
                WindowEvent::KeyboardInput(it) => drop(world.write_message(it)),
                WindowEvent::MouseWheel(it) => drop(world.write_message(it)),
                WindowEvent::Ime(it) => drop(world.write_message(it)),
                WindowEvent::WindowCloseRequested(it) => drop(world.write_message(it)),
                WindowEvent::WindowFocused(it) => drop(world.write_message(it)),
                other => panic!("the tests send no {other:?}"),
            }
            world.write_message(event);
        }
        self.app.update();
        let world = self.app.world_mut();
        let asked = world.resource_mut::<Messages<RequestRedraw>>();
        let asked = asked.into_inner().drain().count();
        asked > self.asked_by_buttons()
    }

    /// A frame, and those after it for as long as the window asks for another, as on a display. While
    /// something moves the clock goes on from one to the next, as far as to the end or to where they shall stop.
    pub fn next(&mut self) {
        let mut still = 0;
        while self.frame() {
            let moving = self.app.world().resource::<Moving>();
            // The time for that differs, so none passes.
            if moving.waits_for_the_fall() {
                continue;
            }
            // Nor does any between two presses that came at once.
            if self.app.world().resource::<Arrivals>().wait() {
                continue;
            }
            let going = self.app.world().resource::<Going>();
            if let Some((moved_for, left)) = going.moves(self.now()) {
                let stop = self.stop_on_the_way.map(|it| it.saturating_sub(moved_for));
                if stop == Some(Duration::ZERO) {
                    self.stop_on_the_way = None;
                    return;
                }
                self.pass(stop.map_or(left, |it| it.min(left)));
                continue;
            }
            let on_the_table = moving.moved_for().zip(moving.still_moves_for());
            let reacting = self.app.world().resource::<Reacting>();
            let sheets = self.app.world().resource::<Sheets>();
            let moves = reacting.moves(self.now()).chain(on_the_table);
            let deciding = self.app.world().resource::<Deciding>();
            let moves = moves.chain(sheets.moves(self.now()));
            let warnings = self.app.world().resource::<Warnings>();
            let moves = moves.chain(deciding.moves(self.now()));
            let moves = moves.chain(warnings.moves(self.now()));
            let growing = self.app.world().resource::<Growing>();
            let moves = moves.chain(growing.moves(self.now()));
            let gliding = self.app.world().resource::<Gliding>();
            let moves = moves.chain(gliding.moves(self.now()));
            let read = self.app.world().resource::<Read>();
            let moves = moves.chain(read.moves(self.now()));
            let arriving = self.app.world().resource::<Arriving>();
            let moves = moves.chain(arriving.moves(self.now()));
            let longest = moves.reduce(|one, other| (one.0.max(other.0), one.1.max(other.1)));
            let Some((moved_for, at_rest_in)) = longest else {
                still += 1;
                assert!(still < TOO_MANY, "the window asks for frame after frame");
                continue;
            };
            let left = self.stop.map(|it| it.saturating_sub(moved_for));
            if left == Some(Duration::ZERO) {
                self.stop = None;
                return;
            }
            // It stands where it would with more frames in between, and they take long to lay out.
            self.pass(left.map_or(at_rest_in, |left| left.min(at_rest_in)));
        }
    }

    /// Resizes the window to this logical size and display scale, and lays everything out again.
    #[cfg(test)]
    pub fn resize(&mut self, width: f32, height: f32, scale_factor: f32) {
        let world = self.app.world_mut();
        let mut window = world.get_mut::<Window>(self.window).expect("the window");
        window
            .resolution
            .set_scale_factor_override(Some(scale_factor));
        window.resolution.set(width, height);
        world.write_message(bevy::window::WindowResized {
            window: self.window,
            width,
            height,
        });
        // One frame lets `fit` update `UiScale`; the next lays out UI at that scale.
        self.frame();
        self.next();
    }

    /// Clicks the control that does `press` so many `times` in one frame, as a hand does that
    /// presses again in one place.
    pub fn clicks(&mut self, press: Press, times: usize) {
        self.point_at(&format!("{press:?}"), |_, it| it == Some(&press));
        for _ in 0..times {
            self.button(ButtonState::Pressed);
            self.button(ButtonState::Released);
        }
        self.next();
    }

    /// Has the table do what this press does, without the pointer and what a click takes with it. A sheet opens or
    /// closes in no time, and so does the window go to another place.
    #[cfg(test)]
    pub fn does(&mut self, press: Press) {
        self.app.world_mut().resource_mut::<Table>().press(press);
        self.frame();
        let world = self.app.world_mut();
        world.resource_mut::<Sheets>().finish();
        world.resource_scope(|world, mut going: Mut<Going>| {
            going.finish(&mut world.resource_mut::<Table>());
        });
        self.next();
    }

    // ---- What a player does ----

    /// Lets the rest of the time pass in which another click would still count for what was there at that one. On the
    /// way to another place some of it has passed.
    pub fn until_it_counts(&mut self, clicked: Duration) {
        let passed = self.now() - clicked;
        self.later(crate::JUST_NOW.saturating_sub(passed));
    }

    /// Closes the window by its title bar.
    pub fn asks_to_close(&mut self) {
        self.presses_the_title_bar();
        self.later(crate::JUST_NOW);
    }

    /// The same, before the time has passed in which a second click would come.
    pub fn presses_the_title_bar(&mut self) {
        let asks = WindowCloseRequested {
            window: self.window,
        };
        self.coming.push(WindowEvent::WindowCloseRequested(asks));
        self.next();
    }

    /// Leaves `words` in a field and the keyboard with it.
    pub fn fill(&mut self, field: &str, words: &str) {
        // Through the field's own edits, in order with any key still on its way.
        let insert = TextEdit::Insert(words.into());
        self.edits(field, [TextEdit::SelectAll, TextEdit::Delete, insert]);
    }

    /// Gives a field the keyboard and these edits, as keys and the clipboard do.
    pub fn edits(&mut self, field: &str, edits: impl IntoIterator<Item = TextEdit>) {
        let world = self.app.world_mut();
        let mut fields = world.query::<(Entity, &Control, &mut EditableText)>();
        let mut fields = fields.iter_mut(world);
        let (field, _, mut text) = fields.find(|it| it.1.0 == field).expect("the field");
        edits.into_iter().for_each(|edit| text.queue_edit(edit));
        let mut focus = world.resource_mut::<InputFocus>();
        focus.set(field, FocusCause::Pressed);
    }

    /// A click on this action, which has to be taken.
    pub fn act(&mut self, action: Action) {
        let control = match action {
            Action::Fold => "fold",
            Action::Check => "check",
            Action::Call => "call",
            Action::Bet { .. } => "bet",
            Action::Raise { .. } => "raise",
        };
        if let Action::Bet { to } | Action::Raise { to } = action {
            self.fill("amount", &to.to_string());
            self.next();
        }
        let before = self.table().live_view().moment;
        self.click(control);
        self.next();
        assert_ne!(self.table().live_view().moment, before, "{action:?}");
    }

    /// A click on Next, which has to go on.
    pub fn read(&mut self) {
        let shown = self.table().shown();
        self.click("next");
        self.next();
        let now = self.table().shown();
        assert!(shown.is_none() || now != shown, "{shown:?} is still there");
    }

    /// The controls on show that a click does something to.
    pub fn offered(&mut self) -> Vec<&'static str> {
        type Clicked = Or<(With<Press>, With<EditableText>)>;
        let world = self.app.world_mut();
        let mut controls =
            world.query_filtered::<(&Control, &ComputedNode, &InheritedVisibility), Clicked>();
        // One that is put away has no size, and still counts as visible.
        let on_show = controls
            .iter(world)
            .filter(|(_, node, seen)| seen.get() && node.size() != Vec2::ZERO);
        let names: BTreeSet<_> = on_show.map(|(control, _, _)| control.0).collect();
        names.into_iter().collect()
    }

    // ---- What came of it ----

    pub fn table(&self) -> &Table {
        self.app.world().resource()
    }

    /// Whether a named part of the window is on show.
    pub fn on_show(&mut self, name: &str) -> bool {
        self.how_many(name) > 0
    }

    /// How many controls of this name are on show.
    pub fn how_many(&mut self, name: &str) -> usize {
        let world = self.app.world_mut();
        let mut controls = world.query::<(&Control, &ComputedNode, &InheritedVisibility)>();
        let of_it = controls
            .iter(world)
            .filter(|(it, node, seen)| it.0 == name && seen.get() && node.size() != Vec2::ZERO);
        of_it.count()
    }

    /// Whether Fold, Check or Call, and Bet or Raise all have the look of a closed choice. Open ones
    /// have a look of their own: Check and Call are coral, and the others cream.
    pub fn buttons_are_closed(&mut self) -> bool {
        let world = self.app.world_mut();
        let mut boards = world.query_filtered::<(Entity, &Painted), With<Cap>>();
        let actions = ["fold", "check", "call", "bet", "raise", "closed raise"];
        let looks = boards.iter(world).filter(|(board, _)| {
            layout::button_around(world, *board).is_some_and(|it| actions.contains(&it))
        });
        let looks: Vec<_> = looks.map(|(_, painted)| painted.piece).collect();
        assert_eq!(looks.len(), 3, "the owner decides");
        looks.iter().all(|piece| *piece == Piece::ClosedButton)
    }

    /// Every line of words on show, wherever it stands.
    pub fn words(&mut self) -> Vec<String> {
        let world = self.app.world_mut();
        type Laid<'a> = (Entity, &'a ComputedNode, &'a InheritedVisibility);
        let mut texts = world.query_filtered::<Laid, With<Text>>();
        let on_show = |(_, node, seen): &(_, &ComputedNode, &InheritedVisibility)| {
            seen.get() && node.size() != Vec2::ZERO
        };
        let seen = texts.iter(world).filter(on_show);
        let seen: Vec<Entity> = seen.map(|(text, ..)| text).collect();
        // Bevy finds them in an order that can change while they stay where they are.
        let mut words = self.read_whole(seen);
        words.sort();
        words
    }

    /// What each of these texts says, with every part that is set in a type of its own.
    fn read_whole(&mut self, texts: Vec<Entity>) -> Vec<String> {
        let world = self.app.world_mut();
        let mut spans = SystemState::<TextUiReader>::new(world);
        let mut spans = spans.get_mut(world).expect("the texts");
        let whole = |text| {
            let parts = spans.iter(text).map(|(_, _, part)| match part {
                TextElement::Text { text, .. } => text.to_owned(),
                _ => String::new(),
            });
            parts.collect()
        };
        texts.into_iter().map(whole).collect()
    }

    /// The field that has the keyboard.
    pub fn has_the_keyboard(&self) -> Option<&'static str> {
        let world = self.app.world();
        let field = world.resource::<InputFocus>().get()?;
        world.get::<Control>(field).map(|control| control.0)
    }

    /// What stands in a field.
    pub fn typed_in(&mut self, field: &str) -> String {
        let world = self.app.world_mut();
        let mut fields = world.query::<(&Control, &EditableText)>();
        let mut fields = fields.iter(world);
        let (_, text) = fields.find(|it| it.0.0 == field).expect("the field");
        text.value().to_string()
    }
}
