//! Table Talk: what the members say, apart from the public history.
//!
//! One sentence waits at a time, in a balloon beside its speaker, until the owner reads it with
//! Next or Space, sends a reply, or makes a legal move. A reply or a move answers the waiting
//! sentence, if its speech has been on show, and puts the rest of that speech in Table Talk, where
//! everything said stays to be read again. Nothing expires and nothing is replaced while it is on
//! show. A stand-in who would speak while a sentence waits is held, and when the balloon is free
//! the newest of them speaks.
//!
//! Nothing here touches the hand: what is said and typed moves no chip and answers no decision.

use bevy::ecs::message::MessageUpdateSystems;
use bevy::picking::events::PointerScroll;
use bevy::prelude::*;
use poker_unfolded::{Event, Moment, Seat, View};
use poker_words as say;
use staged_hand::{Speech, YOU, prepared_talk};

use crate::art::{Art, CORAL, DEEP_NAVY, GOLD, GREY_LILAC, MINT, NAVY, NEAR_EDGE, WHITE};
use crate::keys::ReplyOnItsWay;
use crate::paint::{Parent, at, centred, glass, placed, set, shape, words};
use crate::play::{Press, Table, pressed};
use crate::report::Control;

/// Past the end of anything said. The layout brings it back to the end.
const THE_END: f32 = 100_000.0;

/// Everything said at the table, and the sentence that waits.
#[derive(Resource, Default)]
pub struct Talk {
    /// The last moment whose talk has been heard.
    heard: Option<Moment>,
    /// What Table Talk holds, oldest first.
    said: Vec<Said>,
    waiting: Option<Waiting>,
    /// A speech that came while a sentence waited. Only the newest is kept.
    held: Option<Speech>,
    /// Counts every sentence put in the balloon, so a press says which one it read.
    shown: u32,
    /// The last of them that the window had drawn when this frame began. One that came later has
    /// not been seen yet.
    drawn: u32,
    /// How far Table Talk is scrolled down.
    pub scrolled: f32,
}

struct Said {
    seat: Seat,
    words: String,
}

#[derive(Clone, Copy)]
struct Waiting {
    speech: Speech,
    /// Which of its lines is on show.
    line: usize,
}

/// The lines of Table Talk, which the owner can scroll.
#[derive(Component)]
pub struct TalkLines;

impl Talk {
    /// Takes in what happened at the moment of `view`: an action of the owner's answers the
    /// waiting sentence, and a stand-in may speak.
    fn hear(&mut self, view: &View) {
        self.heard = Some(view.moment);
        if let Some(Event::Acted { seat: YOU, .. }) = view.history.last() {
            self.answer();
        }
        if let Some(speech) = prepared_talk(view) {
            match self.waiting {
                Some(_) => self.held = Some(speech),
                None => self.start(speech),
            }
        }
    }

    /// Whether a sentence waits in the balloon.
    pub fn waits(&self) -> bool {
        self.waiting.is_some()
    }

    /// The sentence on show now, for a press that reads it.
    pub fn on_show(&self) -> u32 {
        self.shown
    }

    /// Reads the sentence on show into Table Talk and shows the next one, if `shown` is still
    /// the sentence on show. A late press reads nothing.
    pub fn read(&mut self, shown: u32) {
        let Some(Waiting { speech, line }) = self.waiting else {
            return;
        };
        if shown != self.shown {
            return;
        }
        self.say(speech.speaker, speech.lines[line]);
        if line + 1 < speech.lines.len() {
            self.waiting = Some(Waiting {
                speech,
                line: line + 1,
            });
            self.shown += 1;
        } else {
            self.waiting = None;
            self.start_held();
        }
    }

    /// The owner's reply, which is only text. It answers the waiting sentence, if
    /// its speech has been on show.
    pub fn reply(&mut self, words: &str) {
        self.answer();
        self.say(YOU, words);
    }

    /// The sentence on show and the rest of its speech go to Table Talk. A speech that
    /// the window had not drawn when this frame began has not been on show, so it stays.
    fn answer(&mut self) {
        let Some(Waiting { speech, line }) = self.waiting else {
            return;
        };
        let first = self.shown - line as u32;
        if first > self.drawn {
            return;
        }
        self.waiting = None;
        for line in &speech.lines[line..] {
            self.say(speech.speaker, line);
        }
        self.start_held();
    }

    fn start(&mut self, speech: Speech) {
        self.waiting = Some(Waiting { speech, line: 0 });
        self.shown += 1;
    }

    fn start_held(&mut self) {
        if let Some(speech) = self.held.take() {
            self.start(speech);
        }
    }

    fn say(&mut self, seat: Seat, words: &str) {
        let words = words.to_owned();
        self.said.push(Said { seat, words });
        self.scrolled = THE_END;
    }
}

pub fn add(app: &mut App) {
    app.init_resource::<Talk>();
    app.add_systems(First, note_the_drawn.before(MessageUpdateSystems));
    app.add_observer(scroll);
}

/// Notes which sentence is drawn as a frame begins, before any press in it. The Next button of each
/// sentence carries its number.
fn note_the_drawn(controls: Query<&Press>, mut talk: ResMut<Talk>) {
    for press in &controls {
        if let Press::Next(shown) = press {
            // It changes nothing on show, so the table is not drawn again for it.
            talk.bypass_change_detection().drawn = *shown;
        }
    }
}

/// Hears each moment that play has come to since the last one heard, before the table is drawn.
/// Two quick presses can move play on twice in one frame, and the first moment can have a line
/// of its own. An earlier moment on show is not heard again.
///
/// While a reply is on its way, all of it waits for the next frame. The reply is handled at the
/// end of this one, and until then the sentence that it answers is still on show: a new line
/// would take the place of the one held behind it.
pub fn hear(table: Res<Table>, mut talk: ResMut<Talk>, reply: Res<ReplyOnItsWay>) {
    if reply.0 {
        return;
    }
    for view in table.since(talk.heard) {
        talk.hear(&view);
    }
}

// ---- The balloon ----

/// Where a speaker's balloon stands: the top left corner of the picture, and whether its tail
/// points left. The still draws Dorn's alone; the others are placed beside their faces in the
/// same way, clear of every face's eyes and of every control.
fn balloon_place(seat: Seat) -> (f32, f32, bool) {
    match seat {
        Seat::B => (590.0, 250.0, true),
        Seat::C => (730.0, 190.0, false),
        _ => (1800.0, 236.0, false),
    }
}

/// The waiting sentence, its speaker, its place in the speech and Next. While the owner looks
/// back the sentence waits out of sight: it was said later than the moment on show.
pub fn balloon(parent: &mut Parent, art: &Art, table: &Table, talk: &Talk) {
    let Some(waiting) = &talk.waiting else {
        return;
    };
    if table.looking_back().is_some() {
        return;
    }
    let view = table.view();
    let speech = waiting.speech;
    let (x, y, tail_left) = balloon_place(speech.speaker);
    // The speaker's tab stands 20 above the picture, and belongs to the balloon.
    let place = at(x, y - 20.0, 640.0, 440.0);
    parent
        .spawn((place, Control("balloon"), Pickable::IGNORE))
        .with_children(|balloon| {
            balloon.spawn((
                at(0.0, 20.0, 640.0, 420.0),
                ImageNode {
                    image: art.balloon.clone(),
                    flip_x: tail_left,
                    ..default()
                },
                Pickable::IGNORE,
            ));
            // The body of the picture: its tail takes 18 of the 640 on one side.
            let left = if tail_left { 18.0 } else { 0.0 };
            let tab = centred(at(left + 40.0, 0.0, 140.0, 56.0));
            balloon
                .spawn(shape(tab, 28.0, CORAL, 4.0, NAVY))
                .with_children(|tab| {
                    placed(tab, set(32.0, 900, WHITE), say::name(view, speech.speaker));
                });

            let line = speech.lines[waiting.line];
            // The still's sentence of 58 characters fills three lines at its size. A longer
            // one is set smaller, in the same place, so that it ends above the count.
            let (set_, width) = match line.chars().count() {
                ..=60 => (set(46.0, 800, NAVY).line(60.0), 470.0),
                _ => (set(36.0, 800, NAVY).line(46.0), 560.0),
            };
            let node = Node {
                height: Val::Auto,
                ..at(left + 48.0, 66.0, width, 0.0)
            };
            plain(balloon, node, set_, &format!("\u{201c}{line}\u{201d}"));

            let count = speech.lines.len();
            for dot in 0..count {
                let colour = match dot == waiting.line {
                    true => CORAL,
                    false => Color::srgb_u8(0xd6, 0xd0, 0xe8),
                };
                let node = at(left + 50.0 + 30.0 * dot as f32, 306.0, 20.0, 20.0);
                balloon.spawn(shape(node, 10.0, colour, 0.0, colour));
            }
            let after_dots = left + 50.0 + 30.0 * count as f32 - 10.0 + 16.0;
            let counter = format!("{} of {count} \u{b7} waiting", waiting.line + 1);
            words(
                balloon,
                after_dots,
                298.0,
                set(26.0, 700, GREY_LILAC),
                counter,
            );

            // Next, with the key that does the same beside its name.
            let next = Node {
                column_gap: px(10),
                ..centred(at(left + 384.0, 282.0, 212.0, 60.0))
            };
            balloon
                .spawn(shape(next, 30.0, CORAL, 4.0, NAVY))
                .insert(pressed("next", Press::Next(talk.shown)))
                .with_children(|next| {
                    let key = centred(Node {
                        padding: UiRect::axes(px(8), px(2)),
                        ..default()
                    });
                    next.spawn(shape(
                        key,
                        8.0,
                        crate::art::over(CORAL, WHITE, 0.2),
                        2.0,
                        WHITE,
                    ))
                    .with_children(|key| placed(key, set(20.0, 900, WHITE), "Space"));
                    placed(next, set(32.0, 900, WHITE), "Next \u{203a}");
                });
        });
}

/// Words as they were said or typed, wrapped within `node`.
fn plain(parent: &mut Parent, node: Node, set: crate::paint::Type, words: &str) {
    parent.spawn((node, Text::new(words), set.font(), Pickable::IGNORE));
}

// ---- Table Talk ----

/// The panel on the near edge: everything said, and the box behind the reply field. While the
/// owner looks back it shows none of it, for it was said later.
pub fn panel(parent: &mut Parent, table: &Table, talk: &Talk) {
    let view = table.view();
    let panel = at(1400.0, 1516.0, 620.0, 190.0);
    parent
        .spawn(glass(panel, 24.0, (NEAR_EDGE, 0.9), (2.0, 0.2)))
        .with_children(|panel| {
            let heading = set(20.0, 900, MINT).spaced(3.0);
            words(panel, 24.0, 12.0, heading, "TABLE TALK");
            if table.looking_back().is_some() {
                let waits = set(26.0, 600, GREY_LILAC).line(36.0);
                let text = "What is said waits here until you are back at the live moment.";
                let node = Node {
                    height: Val::Auto,
                    ..at(24.0, 44.0, 570.0, 0.0)
                };
                crate::paint::paragraph(panel, node, waits, waits, None, text);
                return;
            } else if talk.said.is_empty() {
                let quiet = set(28.0, 600, GREY_LILAC);
                words(panel, 24.0, 42.0, quiet, "Nobody has spoken yet.");
            } else {
                if talk.said.len() > 2 {
                    let hint = set(20.0, 600, GREY_LILAC);
                    words(panel, 214.0, 13.0, hint, "scroll for earlier lines");
                }
                lines(panel, view, talk);
            }
            // Inside the panel's line of 2: the still's field is at 1420, 1644.
            let field = at(18.0, 126.0, 580.0, 48.0);
            let line = crate::art::over(crate::art::mixed(NEAR_EDGE, NAVY, 0.9), WHITE, 0.2);
            panel.spawn(shape(field, 24.0, DEEP_NAVY, 2.0, line));
        });
}

fn lines(panel: &mut Parent, view: &View, talk: &Talk) {
    let area = Node {
        flex_direction: FlexDirection::Column,
        overflow: Overflow::scroll_y(),
        ..at(24.0, 42.0, 576.0, 76.0)
    };
    panel
        .spawn((
            area,
            ScrollPosition(Vec2::new(0.0, talk.scrolled)),
            Pickable::default(),
            Control("table talk"),
            TalkLines,
        ))
        .with_children(|lines| {
            for said in &talk.said {
                let row = Node {
                    flex_shrink: 0.0,
                    ..default()
                };
                lines.spawn((row, Pickable::IGNORE)).with_children(|row| {
                    let name = Node {
                        width: px(98),
                        flex_shrink: 0.0,
                        ..default()
                    };
                    let who = set(28.0, 800, GOLD).line(38.0);
                    row.spawn((
                        name,
                        Text::new(say::name(view, said.seat)),
                        who.font(),
                        Pickable::IGNORE,
                    ));
                    let words = Node {
                        width: px(476),
                        ..default()
                    };
                    let set_ = set(28.0, 600, WHITE).line(38.0);
                    plain(row, words, set_, &said.words);
                });
            }
        });
}

/// Scrolls Table Talk. It changes nothing that is on show elsewhere.
fn scroll(
    turned: On<PointerScroll>,
    mut panels: Query<(&mut ScrollPosition, &ComputedNode), With<TalkLines>>,
    mut talk: ResMut<Talk>,
) {
    let Ok((mut position, node)) = panels.get_mut(turned.entity) else {
        return;
    };
    position.y = crate::paint::scrolled(position.y, node, &turned, 38.0);
    talk.bypass_change_detection().scrolled = position.y;
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use bevy::camera::NormalizedRenderTarget;
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input_focus::{FocusCause, InputFocus, dispatch_focused_input};
    use bevy::picking::backend::HitData;
    use bevy::picking::hover::{HoverMap, PreviousHoverMap};
    use bevy::picking::pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput};
    use bevy::text::EditableText;
    use bevy::window::{PrimaryWindow, RequestRedraw};
    use bevy::winit::RawWinitWindowEvent;
    use poker_unfolded::Action;
    use staged_hand::{Next, StagedHand};

    use super::*;

    /// The staged hand under the window's own systems for presses, keys, talk and drawing, with
    /// no window around them. Each call of [`Played::frame`] is one frame, and holds as many
    /// clicks as it is given, and what [`Played::enter`] sent. As on a real display, another frame
    /// follows by itself only if the window asks for it.
    struct Played(App);

    impl Played {
        fn dealt() -> Self {
            let mut app = App::new();
            app.add_message::<PointerInput>();
            app.add_message::<KeyboardInput>();
            app.add_message::<RawWinitWindowEvent>();
            app.add_message::<RequestRedraw>();
            app.init_resource::<HoverMap>();
            app.init_resource::<PreviousHoverMap>();
            app.init_resource::<InputFocus>();
            app.init_resource::<crate::Pressing>();
            app.insert_resource(Table::with(Arc::new(StagedHand::start)));
            app.init_resource::<Art>();
            app.add_systems(PreUpdate, crate::pressed);
            app.add_systems(PreUpdate, dispatch_focused_input::<KeyboardInput>);
            app.add_systems(Update, (crate::afresh, hear, crate::draw).chain());
            add(&mut app);
            crate::keys::add(&mut app);
            let world = app.world_mut();
            world.spawn((Window::default(), PrimaryWindow));
            world.spawn((Node::default(), crate::Amount));
            world.spawn((Node::default(), crate::Layer::Table));
            let mut commands = world.commands();
            let mut table = commands.spawn(Node::default());
            table.with_children(crate::keys::reply_field);
            world.flush();
            app.update();
            Played(app)
        }

        /// The flop, once A has bet 20 on it.
        fn bet_on_the_flop() -> Self {
            let mut hand = Played::dealt();
            hand.go_on();
            hand.act(Action::Call);
            hand.go_on();
            hand.act(Action::Bet { to: 20 });
            hand
        }

        /// A frame, as [`Self::next`] runs it, in which a control that does `press` is clicked so
        /// many `times`.
        fn frame(&mut self, press: Press, times: usize) {
            let world = self.0.world_mut();
            let control = world.spawn(press).id();
            let hit = HitData::new(control, 0.0, None, None);
            let hits = [(control, hit)].into_iter().collect();
            let mut hovered = world.resource_mut::<HoverMap>();
            hovered.insert(PointerId::Mouse, hits);
            let nowhere = Location {
                target: NormalizedRenderTarget::None {
                    width: 1,
                    height: 1,
                },
                position: Vec2::ZERO,
            };
            for _ in 0..times {
                for action in [PointerAction::Press, PointerAction::Release] {
                    let action = action(PointerButton::Primary);
                    let input = PointerInput::new(PointerId::Mouse, nowhere.clone(), action);
                    world.write_message(input);
                }
            }
            self.next();
            self.0.world_mut().despawn(control);
        }

        /// Leaves `words` in the reply field and the keyboard with it.
        fn typed(&mut self, words: &str) {
            let world = self.0.world_mut();
            let mut fields = world.query::<(Entity, &mut EditableText)>();
            let (field, mut text) = fields.single_mut(world).expect("the reply field");
            text.editor_mut().set_text(words);
            let mut focus = world.resource_mut::<InputFocus>();
            focus.set(field, FocusCause::Pressed);
        }

        /// Sends Enter, which comes in the next frame with whatever else does.
        fn enter(&mut self) {
            let world = self.0.world_mut();
            let mut windows = world.query_filtered::<Entity, With<PrimaryWindow>>();
            let window = windows.single(world).expect("the window");
            world.write_message(KeyboardInput {
                key_code: KeyCode::Enter,
                logical_key: Key::Enter,
                state: ButtonState::Pressed,
                text: None,
                repeat: false,
                window,
            });
        }

        /// A frame, and the one after it if the window asks for it.
        fn next(&mut self) {
            for _ in 0..2 {
                self.0.update();
                let world = self.0.world_mut();
                let asked = world.resource_mut::<Messages<RequestRedraw>>();
                if asked.into_inner().drain().count() == 0 {
                    return;
                }
            }
        }

        fn table(&self) -> &Table {
            self.0.world().resource()
        }

        fn talk(&self) -> &Talk {
            self.0.world().resource()
        }

        fn act(&mut self, action: Action) {
            let table = self.table();
            let decision = table.view().decision.expect("A decides").moment;
            let decision = table.asked(decision);
            self.frame(Press::Act { decision, action }, 1);
        }

        /// A click on Next.
        fn read(&mut self) {
            self.frame(Press::Next(self.talk().on_show()), 1);
        }

        /// Clicks Continue, one a frame, until A decides or the hand is over.
        fn go_on(&mut self) {
            while self.table().next() == Next::Continue {
                self.frame(Press::Continue, 1);
            }
        }
    }

    /// The sentence on show, and the first line of the speech held behind it.
    fn on_show_and_held(talk: &Talk) -> (Option<&str>, Option<&str>) {
        let shown = talk.waiting.map(|it| it.speech.lines[it.line]);
        (shown, talk.held.map(|speech| speech.lines[0]))
    }

    // What each of them says first after the bet of 20.
    const BRAM_SAYS: Option<&str> = Some("All of it, then.");
    const CALLA_SAYS: Option<&str> = Some("I\u{2019}ll look.");
    const DORN_SAYS: Option<&str> =
        Some("I threw away a six, and now the board shows me its twin.");

    /// #48: a slow frame can hold both clicks of a double click on Continue. Bram goes all-in and
    /// speaks, and Calla calls and speaks. Bram's line was the first, so it waits to be read.
    #[test]
    fn two_clicks_in_one_frame_lose_no_line() {
        let mut hand = Played::bet_on_the_flop();
        hand.frame(Press::Continue, 2);
        assert_eq!(on_show_and_held(hand.talk()), (BRAM_SAYS, CALLA_SAYS));
        assert!(said(hand.talk()).is_empty(), "nothing is read yet");
    }

    /// With Bram's line read, the same two clicks pass Calla's call and Dorn's fold.
    #[test]
    fn two_clicks_show_the_first_line_and_hold_the_next() {
        let mut hand = Played::bet_on_the_flop();
        hand.frame(Press::Continue, 1);
        hand.read();
        assert_eq!(on_show_and_held(hand.talk()), (None, None));
        hand.frame(Press::Continue, 2);
        assert_eq!(on_show_and_held(hand.talk()), (CALLA_SAYS, DORN_SAYS));
        assert_eq!(said(hand.talk()), ["All of it, then."]);
    }

    /// Only the newest line that comes while another waits is held, however the clicks fall into
    /// frames.
    #[test]
    fn three_clicks_leave_the_same_talk_in_one_frame_as_in_three() {
        for frames in [&[3][..], &[1, 1, 1], &[1, 2], &[2, 1]] {
            let mut hand = Played::bet_on_the_flop();
            for clicks in frames {
                hand.frame(Press::Continue, *clicks);
            }
            assert_eq!(
                on_show_and_held(hand.talk()),
                (BRAM_SAYS, DORN_SAYS),
                "{frames:?}"
            );
            assert!(said(hand.talk()).is_empty(), "{frames:?}");
        }
    }

    /// #61: a click on Continue in the frame of a reply brings its line only once the reply has
    /// answered the sentence on show, as it does when they come one at a time.
    #[test]
    fn a_reply_and_a_click_on_continue_in_one_frame_lose_no_line() {
        let mut hand = Played::bet_on_the_flop();
        hand.frame(Press::Continue, 1);
        hand.frame(Press::Continue, 1);
        assert_eq!(on_show_and_held(hand.talk()), (BRAM_SAYS, CALLA_SAYS));
        hand.typed("Well folded.");
        hand.enter();
        hand.frame(Press::Continue, 1);
        assert_eq!(said(hand.talk()), ["All of it, then.", "Well folded."]);
        assert_eq!(on_show_and_held(hand.talk()), (CALLA_SAYS, DORN_SAYS));
    }

    /// The same with nobody waiting: the line that the click brings is not the one answered.
    #[test]
    fn a_reply_does_not_answer_a_line_that_came_with_it() {
        let mut hand = Played::bet_on_the_flop();
        hand.typed("Well folded.");
        hand.enter();
        hand.frame(Press::Continue, 1);
        assert_eq!(said(hand.talk()), ["Well folded."]);
        assert_eq!(on_show_and_held(hand.talk()), (BRAM_SAYS, None));
    }

    /// Enter with nothing to send says nothing, and holds up no line that came with it: the window
    /// asks for the frame that brings it. While the table is out of reach Enter sends nothing.
    #[test]
    fn enter_that_sends_nothing_keeps_no_line_back() {
        for words in ["", "   "] {
            let mut hand = Played::bet_on_the_flop();
            hand.typed(words);
            hand.enter();
            hand.frame(Press::Continue, 1);
            assert!(said(hand.talk()).is_empty(), "{words:?}");
            assert_eq!(
                on_show_and_held(hand.talk()),
                (BRAM_SAYS, None),
                "{words:?}"
            );
        }
        for cover in [Press::Pause, Press::OpenHelp, Press::Earlier] {
            let mut hand = Played::bet_on_the_flop();
            hand.frame(Press::Continue, 1);
            hand.frame(cover, 1);
            hand.typed("Well folded.");
            hand.enter();
            hand.next();
            assert!(said(hand.talk()).is_empty(), "{cover:?}");
            assert_eq!(
                on_show_and_held(hand.talk()),
                (BRAM_SAYS, None),
                "{cover:?}"
            );
        }
    }

    /// #61: a call in the frame of a reply leaves the held speech that the reply brings on show,
    /// for it is not drawn yet.
    #[test]
    fn a_reply_and_a_call_in_one_frame_leave_the_held_speech_on_show() {
        let mut hand = Played::bet_on_the_flop();
        hand.go_on();
        assert_eq!(on_show_and_held(hand.talk()), (BRAM_SAYS, DORN_SAYS));
        hand.typed("Well folded.");
        hand.enter();
        hand.act(Action::Call);
        assert_eq!(hand.table().next(), Next::Continue, "the call is placed");
        assert_eq!(said(hand.talk()), ["All of it, then.", "Well folded."]);
        assert_eq!(on_show_and_held(hand.talk()), (DORN_SAYS, None));
        // Dorn has been on show now, so the next answer takes his whole speech.
        hand.typed("A long one.");
        hand.enter();
        hand.next();
        assert_eq!(said(hand.talk()).len(), 6);
        assert_eq!(on_show_and_held(hand.talk()), (None, None));
    }

    /// Every line of the hand is said once, and a look back and the return from it say nothing.
    #[test]
    fn no_line_is_said_twice() {
        let mut hand = Played::bet_on_the_flop();
        hand.frame(Press::Continue, 2);
        for press in [
            Press::Earlier,
            Press::Earlier,
            Press::Later,
            Press::BackToNow,
        ] {
            hand.frame(press, 1);
            assert_eq!(
                on_show_and_held(hand.talk()),
                (BRAM_SAYS, CALLA_SAYS),
                "{press:?}"
            );
        }
        hand.read();
        hand.read();
        assert_eq!(on_show_and_held(hand.talk()), (None, None));
        hand.frame(Press::Continue, 1);
        assert_eq!(on_show_and_held(hand.talk()), (DORN_SAYS, None));
        hand.act(Action::Call);
        hand.go_on();
        hand.act(Action::Fold);
        let everything = [
            "All of it, then.",
            "I\u{2019}ll look.",
            "I threw away a six, and now the board shows me its twin.",
            "My grandmother always said that whoever folds first gets to tell the longest story \
             afterwards.",
            "So take your time, all of you, because I have nowhere else to be tonight.",
            "Nothing left for me to do now but watch.",
        ];
        assert_eq!(said(hand.talk()), everything);

        hand.go_on();
        assert_eq!(said(hand.talk()), everything, "nobody speaks after that");
    }

    /// Lines that wait and lines that were read both end with the try they were said in.
    #[test]
    fn playing_again_starts_with_nobody_having_spoken() {
        let mut hand = Played::bet_on_the_flop();
        hand.frame(Press::Continue, 1);
        hand.read();
        hand.frame(Press::Continue, 2);
        hand.act(Action::Fold);
        hand.go_on();
        assert!(!said(hand.talk()).is_empty(), "there is talk to forget");
        for press in [Press::PlayAgain, Press::Continue] {
            hand.frame(press, 1);
            assert_eq!(on_show_and_held(hand.talk()), (None, None), "{press:?}");
            assert!(said(hand.talk()).is_empty(), "{press:?}");
        }
    }

    const THREE: Speech = Speech {
        speaker: Seat::D,
        lines: &["One.", "Two.", "Three."],
    };
    const HELD: Speech = Speech {
        speaker: Seat::C,
        lines: &["Later."],
    };

    fn said(talk: &Talk) -> Vec<&str> {
        talk.said.iter().map(|said| said.words.as_str()).collect()
    }

    /// A press carries the sentence it was drawn for, so a second press that comes before the
    /// next sentence is drawn reads nothing, and no sentence is skipped.
    #[test]
    fn a_late_press_reads_nothing() {
        let mut talk = Talk::default();
        talk.start(THREE);
        let first = talk.on_show();
        talk.read(first);
        talk.read(first);
        assert_eq!(said(&talk), ["One."]);
        talk.read(talk.on_show());
        assert_eq!(said(&talk), ["One.", "Two."]);
    }

    /// A reply answers the sentence on show and puts the rest of its speech before the reply.
    /// Only then does a held speech take the balloon.
    #[test]
    fn a_reply_answers_the_rest_of_the_speech() {
        let mut talk = Talk::default();
        talk.start(THREE);
        talk.drawn = talk.on_show();
        talk.read(talk.on_show());
        talk.held = Some(HELD);
        talk.reply("Well folded.");
        assert_eq!(said(&talk), ["One.", "Two.", "Three.", "Well folded."]);
        talk.read(talk.on_show());
        assert_eq!(said(&talk).last(), Some(&"Later."));
        assert!(!talk.waits());
    }

    /// #61: Space or Next can read the sentence on show in the frame of an answer. The speech that
    /// was held behind it then takes the balloon, and no answer takes it before it is drawn.
    #[test]
    fn an_answer_leaves_a_speech_that_is_not_drawn_yet() {
        let mut talk = Talk::default();
        talk.start(HELD);
        talk.drawn = talk.on_show();
        talk.held = Some(THREE);
        talk.read(talk.on_show());
        talk.reply("Now?");
        assert_eq!(said(&talk), ["Later.", "Now?"]);
        assert!(talk.waits(), "the speech waits to be seen");
        talk.drawn = talk.on_show();
        talk.reply("I see.");
        let everything = ["Later.", "Now?", "One.", "Two.", "Three.", "I see."];
        assert_eq!(said(&talk), everything);
    }
}
