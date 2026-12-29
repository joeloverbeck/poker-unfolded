//! What somebody says, beside their face, until the owner has read it.
//!
//! One line waits at a time, in a balloon, until the owner reads it with Next or Space, or sends a
//! reply. Then [`table_talk`](crate::table_talk) has it, where everything said stays to be read
//! again. Nothing expires and nothing is replaced while it is on show. At the owner's decision it
//! closes their actions until then ([`read_first`]).
//!
//! The balloon shows one sentence at a time, and counts them. In an evening the running evening
//! knows what was said and which line waits, and [`Table`] which of its sentences the owner has
//! come to. The line is read with its last sentence, or at once by a reply. On the sheet between
//! hands the whole line stands.
//!
//! The staged hand has prepared speeches, and [`Talk`] goes through their sentences. A reply answers
//! the waiting sentence, if its speech has been on show, and puts the rest of that speech in Table
//! Talk. A stand-in who would speak while a sentence waits is held, and when the balloon is free the
//! newest of them speaks.
//!
//! Nothing here touches the hand: what is said and typed moves no chip and answers no decision.

use bevy::ecs::message::MessageUpdateSystems;
use bevy::prelude::*;
use poker_unfolded::{Moment, Seat, View};
use poker_words as say;
use running_evening::Unsayable;
use staged_hand::{Speech, YOU, prepared_talk};

use crate::arrivals;
use crate::art::{Art, CORAL, GREY_LILAC, NAVY, WHITE};
use crate::keys::ReplyOnItsWay;
use crate::named::Control;
use crate::paint::{Parent, Type, at, centred, fitted_words, placed, set, shape, text, words};
use crate::play::{Press, Shown, Table, pressed};
use crate::scrolling::{self, LongText};

/// Everything said at the staged hand and the sentence that waits there, and at any table which
/// words the presses are for.
#[derive(Resource, Default)]
pub struct Talk {
    /// The last moment whose talk has been heard.
    heard: Option<Moment>,
    /// What Table Talk holds, oldest first.
    said: Vec<Said>,
    waiting: Option<Waiting>,
    /// A speech that came while a sentence waited. Only the newest is kept.
    held: Option<Speech>,
    /// Counts every sentence of the staged hand put in the balloon, so a press says which one it
    /// read.
    shown: u32,
    /// What waited to be read in the last frame that the window had drawn when this one began.
    drawn: Shown,
    /// The same when the presses of this frame were made. What came later has not been seen yet.
    seen: Shown,
    pub not_said: Option<NotSaid>,
}

/// What the owner could not say.
pub struct NotSaid {
    /// The words as they typed them.
    pub words: String,
    /// The reason, as the window says it.
    pub why: String,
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

impl Talk {
    /// Takes in what happened at the moment of `view`: a stand-in may speak.
    fn hear(&mut self, view: &View) {
        self.heard = Some(view.moment);
        if let Some(speech) = prepared_talk(view) {
            match self.waiting {
                Some(_) => self.held = Some(speech),
                None => self.start(speech),
            }
        }
    }

    /// Whether a sentence of the staged hand waits in the balloon.
    pub fn waits(&self) -> bool {
        self.waiting.is_some()
    }

    /// Who said what at the staged hand and has been read, oldest first.
    pub fn said(&self) -> impl Iterator<Item = (Seat, &str)> {
        self.said.iter().map(|said| (said.seat, &said.words[..]))
    }

    /// The sentence on show now.
    #[cfg(test)]
    pub fn on_show(&self) -> u32 {
        self.shown
    }

    pub fn drawn(&self) -> Shown {
        self.drawn
    }

    /// Notes the sentence that was on show when the presses of this frame were made.
    pub fn presses_are_for(&mut self, shown: Shown) {
        self.seen = shown;
    }

    /// The sentence that was on show when the presses of this frame were made. They read no other.
    pub fn seen(&self) -> Shown {
        self.seen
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

    /// What Table Talk holds, the sentence on show, and the first one of the speech held behind it.
    #[cfg(test)]
    pub fn told(&self) -> (Vec<&str>, Option<&str>, Option<&str>) {
        let said = self.said.iter().map(|said| said.words.as_str()).collect();
        let shown = self.waiting.map(|it| it.speech.lines[it.line]);
        (said, shown, self.held.map(|speech| speech.lines[0]))
    }

    /// The owner's reply, which is only text. It answers the waiting sentence, if
    /// its speech has been on show.
    pub fn reply(&mut self, words: &str) {
        self.answer();
        self.say(YOU, words);
    }

    /// The sentence on show and the rest of its speech go to Table Talk. A speech that was
    /// not on show when the presses of this frame were made stays.
    fn answer(&mut self) {
        let Some(Waiting { speech, line }) = self.waiting else {
            return;
        };
        let first = self.shown - line as u32;
        if first > self.seen.line {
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
    }
}

pub fn add(app: &mut App) {
    app.init_resource::<Talk>();
    let note = note_the_drawn.before(MessageUpdateSystems);
    app.add_systems(First, note.before(arrivals::hand_on));
}

/// Whether a line waits to be read.
pub fn waits(table: &Table, talk: &Talk) -> bool {
    talk.waits() || table.unread().is_some()
}

/// Why the owner cannot act at their decision yet, if a line waits to be read there. An evening
/// refuses their action by itself, but the staged hand knows nothing of what is said at it.
pub fn read_first(table: &Table, talk: &Talk) -> Option<String> {
    table.choices()?;
    let line = on_show(table, talk)?;
    Some(say::read_first(&line.name))
}

/// The owner says something. `began_at` is the line that was on show when they began to write, and
/// in an evening their words read no other. It says why, if they cannot be said.
pub fn reply(
    table: &mut Table,
    talk: &mut Talk,
    words: &str,
    began_at: u32,
) -> Result<(), Unsayable> {
    match table.runs_by_itself() {
        true => table.say(words, Some(began_at)),
        false => {
            talk.reply(words);
            Ok(())
        }
    }
}

/// Goes on from what waits to be read, if it still stands on show.
pub fn read(table: &mut Table, talk: &mut Talk, shown: Shown) {
    match table.runs_by_itself() {
        true => table.read(shown),
        false => talk.read(shown.line),
    }
}

/// Notes which sentence is drawn as a frame begins, before any press in it. The Next button carries
/// it.
fn note_the_drawn(controls: Query<&Press>, mut talk: ResMut<Talk>) {
    for press in &controls {
        if let Press::Next(shown) = press {
            // It changes nothing on show, so the table is not drawn again for it.
            talk.bypass_change_detection().drawn = *shown;
        }
    }
}

/// Hears each moment that play has come to since the last one heard, before the table is drawn.
/// Each can have a line of its own. An earlier moment on show is not heard again.
///
/// While a reply is on its way, all of it waits for the next frame. The reply is handled at the
/// end of this one, and until then the sentence that it answers is still on show: a new line
/// would take the place of the one held behind it.
///
/// Only the staged hand has prepared lines. In an evening nobody says any of them.
pub fn hear(table: Res<Table>, mut talk: ResMut<Talk>, reply: Res<ReplyOnItsWay>) {
    if reply.0 || table.runs_by_itself() {
        return;
    }
    for view in table.since(talk.heard) {
        talk.hear(&view);
    }
}

// ---- The balloon ----

/// Where a speaker's balloon stands: the top left corner of the picture, and whether its tail
/// points left. The still draws Dorn's alone; the others are placed beside their faces in the
/// same way, clear of every face's eyes and of every control. The one at the left is clear of
/// Petronella's hair, too.
fn balloon_place(seat: Seat) -> (f32, f32, bool) {
    match seat {
        Seat::B => (602.0, 250.0, true),
        Seat::C => (730.0, 190.0, false),
        _ => (1800.0, 236.0, false),
    }
}

/// What waits to be read, as it stands on show, and what a press on Next has to name to go on.
pub struct OnShow {
    pub shown: Shown,
    speaker: Seat,
    pub name: String,
    pub words: String,
    /// Which sentence of the line this is, counted from 0, and how many there are.
    count: Option<(usize, usize)>,
    /// The speaker's face and their listener. The staged hand has neither.
    pub manner: String,
}

/// The line that waits to be read. While the owner looks back it waits out of sight: it was said
/// later than the moment on show.
pub fn on_show(table: &Table, talk: &Talk) -> Option<OnShow> {
    if table.looking_back().is_some() {
        return None;
    }
    if let Some((said, shown)) = table.unread().zip(table.shown()) {
        let names = table.names();
        let sentences = say::sentences(&said.words);
        let sentence = shown.sentence;
        return Some(OnShow {
            shown,
            speaker: said.by,
            name: names[&said.by].clone(),
            words: sentence.map_or(&*said.words, |it| sentences[it]).to_owned(),
            count: sentence.map(|it| (it, sentences.len())),
            manner: say::manner(said, YOU, |seat| names[&seat].clone()),
        });
    }
    let Waiting { speech, line } = talk.waiting?;
    Some(OnShow {
        shown: Shown {
            line: talk.shown,
            sentence: None,
        },
        speaker: speech.speaker,
        name: say::name(table.view(), speech.speaker),
        words: speech.lines[line].to_owned(),
        count: Some((line, speech.lines.len())),
        manner: String::new(),
    })
}

/// The sentence on show, its speaker, its place in the line, how the line is said, and Next.
pub fn balloon(parent: &mut Parent, art: &Art, table: &Table, talk: &Talk) {
    let Some(line) = on_show(table, talk) else {
        return;
    };
    let (x, y, tail_left) = balloon_place(line.speaker);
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
            // Grow with the speaker's name up to the balloon body's width, then fit inside it.
            let tab = Node {
                width: Val::Auto,
                min_width: px(140),
                max_width: px(540),
                padding: UiRect::horizontal(px(20)),
                ..centred(at(left + 40.0, 0.0, 0.0, 56.0))
            };
            let name = set(32.0, 900, WHITE)
                .fitted_to(488.0, &line.name)
                .own_line();
            balloon
                .spawn(shape(tab, 28.0, CORAL, 4.0, NAVY))
                .with_children(|tab| {
                    placed(tab, name, &*line.name);
                });

            // The still's sentence of 58 characters fills three lines at its size. One of more than
            // 60 is set smaller, four lines at a time, and the rest scrolls there.
            let (set_, wraps) = match line.words.chars().count() {
                ..=60 => (set(46.0, 800, NAVY).line(60.0), 470.0),
                _ => (set(36.0, 800, NAVY).line(46.0), 530.0),
            };
            let shows = (left + 48.0, 66.0, wraps, 184.0);
            let bar = (left + 590.0, 70.0, 12.0, 176.0);
            let which = LongText::Line(line.shown);
            scrolling::column(balloon, table, which, shows, bar, |column| {
                quoted(column, set_, &line.words);
            });

            // Room to the left of Next (which stands at left + 384): 320 px keeps a 14 px gap.
            // Short manners sit on one line beside Next; longer ones wrap onto two inside the
            // balloon's white body, nudging the sentence count up to make room.
            let small = set(26.0, 700, GREY_LILAC);
            let one_line = small.fitted_to(320.0, &line.manner).own_line();
            let two_lines = !line.manner.is_empty() && one_line.size < 22.0;
            let counts = match (line.manner.is_empty(), two_lines) {
                (true, _) => 298.0,
                (false, false) => 278.0,
                (false, true) => 262.0,
            };
            if let Some(count) = line.count {
                counted(balloon, left + 50.0, counts, small, count);
            }
            if !line.manner.is_empty() {
                if two_lines {
                    let base = set(22.0, small.weight, small.colour);
                    let scale = base.two_line_scale(312.0, &line.manner);
                    let fitted = base.scaled(scale).line(28.0 * scale);
                    let top = 296.0 + 0.5 * (56.0 - 2.0 * fitted.line);
                    let place = Node {
                        height: Val::Auto,
                        ..at(left + 50.0, top, 320.0, 0.0)
                    };
                    text(balloon, place, fitted, &line.manner);
                } else {
                    fitted_words(balloon, left + 50.0, 312.0, 320.0, small, line.manner);
                }
            }
            next(balloon, left + 384.0, 282.0, line.shown);
        });
}

/// Which sentence of how many this is: a dot for each, and the count in words. More than four dots
/// would leave the words no room before Next, and then there are none.
fn counted(balloon: &mut Parent, x: f32, y: f32, set: Type, (sentence, count): (usize, usize)) {
    let dots = if count <= 4 { count } else { 0 };
    for dot in 0..dots {
        let colour = match dot == sentence {
            true => CORAL,
            false => Color::srgb_u8(0xd6, 0xd0, 0xe8),
        };
        let node = at(x + 30.0 * dot as f32, y + 8.0, 20.0, 20.0);
        balloon.spawn(shape(node, 10.0, colour, 0.0, colour));
    }
    let after_dots = if dots > 0 {
        30.0 * dots as f32 + 6.0
    } else {
        0.0
    };
    let counter = format!("{} of {count} \u{b7} waiting", sentence + 1);
    words(balloon, x + after_dots, y, set, counter);
}

/// The words on show, as they were said.
pub fn quoted(column: &mut Parent, set: Type, words: &str) {
    let whole = Node {
        flex_shrink: 0.0,
        ..default()
    };
    column.spawn((
        whole,
        Text::new(format!("\u{201c}{words}\u{201d}")),
        set.font(),
        Pickable::IGNORE,
    ));
}

/// Next, with the key that does the same beside its name.
pub fn next(parent: &mut Parent, x: f32, y: f32, shown: Shown) {
    let next = Node {
        column_gap: px(10),
        ..centred(at(x, y, 212.0, 60.0))
    };
    parent
        .spawn(shape(next, 30.0, CORAL, 4.0, NAVY))
        .insert(pressed("next", Press::Next(shown)))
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
}

#[cfg(test)]
mod tests {
    use poker_unfolded::Action;
    use staged_hand::Next;

    use crate::played::{BRAM, CALLA, DORN, Played};

    use super::*;

    /// The sentence on show, and the first line of the speech held behind it.
    fn on_show_and_held(talk: &Talk) -> (Option<&str>, Option<&str>) {
        let (_, shown, held) = talk.told();
        (shown, held)
    }

    // What each of them says first after the bet of 20.
    const BRAM_SAYS: Option<&str> = Some(BRAM);
    const CALLA_SAYS: Option<&str> = Some(CALLA);
    const DORN_SAYS: Option<&str> = Some(DORN);

    /// #48: a slow frame can hold both clicks of a double click on Continue. Bram goes all-in and
    /// speaks, and Calla calls and speaks. Bram's line was the first, so it waits to be read.
    #[test]
    fn two_clicks_in_one_frame_lose_no_line() {
        let mut hand = Played::bet_on_the_flop();
        hand.clicks(Press::Continue, 2);
        assert_eq!(on_show_and_held(hand.talk()), (BRAM_SAYS, CALLA_SAYS));
        assert!(said(hand.talk()).is_empty(), "nothing is read yet");
    }

    /// With Bram's line read, the same two clicks pass Calla's call and Dorn's fold.
    #[test]
    fn two_clicks_show_the_first_line_and_hold_the_next() {
        let mut hand = Played::bet_on_the_flop();
        hand.clicks(Press::Continue, 1);
        hand.read();
        assert_eq!(on_show_and_held(hand.talk()), (None, None));
        hand.clicks(Press::Continue, 2);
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
                hand.clicks(Press::Continue, *clicks);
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
        hand.clicks(Press::Continue, 1);
        hand.clicks(Press::Continue, 1);
        assert_eq!(on_show_and_held(hand.talk()), (BRAM_SAYS, CALLA_SAYS));
        hand.fill("reply", "Well folded.");
        hand.enter();
        hand.clicks(Press::Continue, 1);
        assert_eq!(said(hand.talk()), ["All of it, then.", "Well folded."]);
        assert_eq!(on_show_and_held(hand.talk()), (CALLA_SAYS, DORN_SAYS));
    }

    /// The same with nobody waiting: the line that the click brings is not the one answered.
    #[test]
    fn a_reply_does_not_answer_a_line_that_came_with_it() {
        let mut hand = Played::bet_on_the_flop();
        hand.fill("reply", "Well folded.");
        hand.enter();
        hand.clicks(Press::Continue, 1);
        assert_eq!(said(hand.talk()), ["Well folded."]);
        assert_eq!(on_show_and_held(hand.talk()), (BRAM_SAYS, None));
    }

    /// Enter with nothing to send says nothing, and holds up no line that came with it: the window
    /// asks for the frame that brings it. While the table is out of reach Enter sends nothing.
    #[test]
    fn enter_that_sends_nothing_keeps_no_line_back() {
        for words in ["", "   "] {
            let mut hand = Played::bet_on_the_flop();
            hand.fill("reply", words);
            hand.enter();
            hand.clicks(Press::Continue, 1);
            assert!(said(hand.talk()).is_empty(), "{words:?}");
            assert_eq!(
                on_show_and_held(hand.talk()),
                (BRAM_SAYS, None),
                "{words:?}"
            );
        }
        for cover in [Press::Pause, Press::OpenHelp, Press::Earlier] {
            let mut hand = Played::bet_on_the_flop();
            hand.clicks(Press::Continue, 1);
            hand.clicks(cover, 1);
            hand.fill("reply", "Well folded.");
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

    /// Issue #118: "The practice hand follows the same rule." Nothing is placed before the whole
    /// speech has been read.
    #[test]
    fn a_speech_is_read_before_the_owner_acts() {
        let mut hand = Played::bet_on_the_flop();
        for _ in [BRAM, CALLA] {
            hand.clicks(Press::Continue, 1);
            hand.read();
        }
        hand.clicks(Press::Continue, 1);
        let decision = hand.table().view().clone();
        let first = "Dorn\u{2019}s line waits. Read it first, then choose.".to_owned();
        for _ in 0..3 {
            let (so_far, on_show) = (said(hand.talk()).len(), on_show_and_held(hand.talk()).0);
            let on_show = on_show.map(str::to_owned);
            assert!(hand.words().contains(&first) && hand.buttons_are_closed());
            for control in ["fold", "call", "closed raise"] {
                hand.click(control);
                hand.next();
                assert_eq!(hand.table().view(), &decision, "{control}");
                assert_eq!(on_show_and_held(hand.talk()).0, on_show.as_deref());
                assert_eq!(said(hand.talk()).len(), so_far, "{control}");
                assert!(hand.words().contains(&first), "{control}");
            }
            hand.read();
        }
        assert!(!hand.words().contains(&first) && !hand.buttons_are_closed());
        assert_eq!(hand.table().refusal, None);
        hand.act(Action::Call);
    }

    /// #61: a call in the frame of a reply leaves the held speech that the reply brings on show,
    /// for it is not drawn yet. Issue #118: "A line that arrives just as the owner presses a button
    /// costs them nothing". Here the call does nothing, since a sentence waited when it came.
    #[test]
    fn a_reply_and_a_call_in_one_frame_leave_the_held_speech_on_show() {
        let mut hand = Played::bet_on_the_flop();
        hand.go_on();
        assert_eq!(on_show_and_held(hand.talk()), (BRAM_SAYS, DORN_SAYS));
        hand.fill("reply", "Well folded.");
        hand.enter();
        hand.click("call");
        hand.next();
        assert_eq!(hand.table().next(), Next::YourDecision, "nothing is placed");
        assert_eq!(said(hand.talk()), ["All of it, then.", "Well folded."]);
        assert_eq!(on_show_and_held(hand.talk()), (DORN_SAYS, None));
        // Dorn has been on show now, so the next answer takes his whole speech.
        hand.fill("reply", "A long one.");
        hand.enter();
        hand.next();
        assert_eq!(said(hand.talk()).len(), 6);
        assert_eq!(on_show_and_held(hand.talk()), (None, None));
    }

    /// Every line of the hand is said once, and a look back and the return from it say nothing.
    #[test]
    fn no_line_is_said_twice() {
        let mut hand = Played::bet_on_the_flop();
        hand.clicks(Press::Continue, 2);
        for press in [
            Press::Earlier,
            Press::Earlier,
            Press::Later,
            Press::BackToNow,
        ] {
            hand.clicks(press, 1);
            assert_eq!(
                on_show_and_held(hand.talk()),
                (BRAM_SAYS, CALLA_SAYS),
                "{press:?}"
            );
        }
        hand.read();
        hand.read();
        assert_eq!(on_show_and_held(hand.talk()), (None, None));
        hand.clicks(Press::Continue, 1);
        assert_eq!(on_show_and_held(hand.talk()), (DORN_SAYS, None));
        hand.read_everything();
        hand.act(Action::Call);
        hand.go_on();
        hand.read_everything();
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
        hand.clicks(Press::Continue, 1);
        hand.read();
        hand.clicks(Press::Continue, 2);
        hand.read_everything();
        hand.act(Action::Fold);
        hand.go_on();
        assert!(!said(hand.talk()).is_empty(), "there is talk to forget");
        for press in [Press::PlayAgain, Press::Continue] {
            hand.clicks(press, 1);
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
        talk.told().0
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
        talk.seen.line = talk.on_show();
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
        talk.seen.line = talk.on_show();
        talk.held = Some(THREE);
        talk.read(talk.on_show());
        talk.reply("Now?");
        assert_eq!(said(&talk), ["Later.", "Now?"]);
        assert!(talk.waits(), "the speech waits to be seen");
        talk.seen.line = talk.on_show();
        talk.reply("I see.");
        let everything = ["Later.", "Now?", "One.", "Two.", "Three.", "I see."];
        assert_eq!(said(&talk), everything);
    }
}
