//! Table Talk: what the members say, apart from the public history.
//!
//! One sentence waits at a time, in a balloon beside its speaker, until the owner reads it with
//! Next or Space, sends a reply, or makes a legal move. A reply or a move answers the waiting
//! sentence and puts the rest of that speech in Table Talk, where everything said stays to be
//! read again. Nothing expires and nothing is replaced while it is on show. A stand-in who would
//! speak while a sentence waits is held, and when the balloon is free the newest of them speaks.
//!
//! Nothing here touches the hand: what is said and typed moves no chip and answers no decision.

use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::events::{PointerClick, PointerScroll};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use poker_unfolded::{Event, Moment, Seat, View};
use staged_hand::{Speech, YOU, prepared_talk};

use crate::art::{Art, CORAL, DEEP_NAVY, GOLD, GREY_LILAC, MINT, NAVY, NEAR_EDGE, WHITE};
use crate::paint::{Parent, at, centred, glass, placed, set, shape, words};
use crate::play::Table;
use crate::report::Control;
use crate::words as say;

/// Past the end of anything said. The layout brings it back to the end.
const THE_END: f32 = 100_000.0;

/// Everything said at the table, and the sentence that waits.
#[derive(Resource, Default)]
pub struct Talk {
    /// The moment whose talk has been heard.
    heard: Option<Moment>,
    /// What Table Talk holds, oldest first.
    said: Vec<Said>,
    waiting: Option<Waiting>,
    /// A speech that came while a sentence waited. Only the newest is kept.
    held: Option<Speech>,
    /// Counts every sentence put in the balloon, so a press says which one it read.
    shown: u32,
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

/// Next, carrying the sentence it was drawn for.
#[derive(Component, Clone, Copy)]
pub struct NextSentence(u32);

/// The lines of Table Talk, which the owner can scroll.
#[derive(Component)]
pub struct TalkLines;

impl Talk {
    /// Takes in what happened at the moment on show: an action of the owner's answers the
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

    /// The owner's reply, which is only text. It answers the waiting sentence.
    pub fn reply(&mut self, words: &str) {
        self.answer();
        self.say(YOU, words);
    }

    /// The sentence on show and the rest of its speech go to Table Talk.
    fn answer(&mut self) {
        if let Some(waiting) = self.waiting.take() {
            for line in &waiting.speech.lines[waiting.line..] {
                self.say(waiting.speech.speaker, line);
            }
            self.start_held();
        }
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
    app.add_observer(next_pressed);
    app.add_observer(scroll);
}

/// Hears the live moment once, before the table is drawn. An earlier moment on show is not
/// heard again.
pub fn hear(table: Res<Table>, mut talk: ResMut<Talk>) {
    let moment = table.live_view().moment;
    if talk.heard != Some(moment) {
        talk.hear(table.live_view());
    }
}

fn next_pressed(
    click: On<PointerClick>,
    nexts: Query<&NextSentence>,
    table: Res<Table>,
    mut talk: ResMut<Talk>,
) {
    if click.button == PointerButton::Primary
        && !table.paused
        && table.looking_back().is_none()
        && let Ok(NextSentence(shown)) = nexts.get(click.entity)
    {
        talk.read(*shown);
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
                .insert((
                    Pickable::default(),
                    Control("next"),
                    NextSentence(talk.shown),
                ))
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
    let line = match turned.unit {
        MouseScrollUnit::Line => 38.0,
        MouseScrollUnit::Pixel => 1.0,
    };
    let hidden = (node.content_size().y - node.size().y).max(0.0) * node.inverse_scale_factor();
    position.y = (position.y.min(hidden) - turned.y * line).clamp(0.0, hidden);
    talk.bypass_change_detection().scrolled = position.y;
}

#[cfg(test)]
mod tests {
    use super::*;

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
        talk.read(talk.on_show());
        talk.held = Some(HELD);
        talk.reply("Well folded.");
        assert_eq!(said(&talk), ["One.", "Two.", "Three.", "Well folded."]);
        talk.read(talk.on_show());
        assert_eq!(said(&talk).last(), Some(&"Later."));
        assert!(!talk.waits());
    }
}
