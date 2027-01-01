//! The private record of an evening while it is played, and the sign over the table while it cannot
//! be written.
//!
//! Nothing moves on meanwhile, as in a pause, and the owner cannot take that away. They can end the
//! evening. The record is tried again by itself, and play goes on once everything is in it.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::prelude::*;
use evening_record::Record;
use poker_files::{Folder, Trouble};
use poker_unfolded::Seat;
use poker_words as say;
use running_evening::{Noted, Seen};

use crate::art::WHITE;
use crate::buttons::Button;
use crate::opening::{self, Sheet};
use crate::paint::{Parent, at, heading, paragraph, set};
use crate::pieces::{Piece, button, sign};
use crate::play::Press;
use crate::tonight::FirstHand;

/// How long it takes until a record that could not be written is tried again.
const AGAIN: Duration = Duration::from_secs(2);

pub struct Recording {
    record: Record,
    first_hand: Option<FirstHand>,
    /// Why it could not be written, and when it is tried again.
    trouble: Option<(Trouble, Duration)>,
}

impl Recording {
    /// The record of an evening that begins now, in the club's folder, with who plays each member.
    pub fn begins(
        folder: Folder,
        played_by: BTreeMap<Seat, String>,
        first_hand: Option<FirstHand>,
    ) -> Self {
        Recording {
            record: Record::of_an_evening(folder, played_by, evening_record::now()),
            first_hand,
            trouble: None,
        }
    }

    /// Writes what is new, and what could not be written before once that is due.
    pub fn keep(&mut self, noted: Vec<Noted>, now: Duration) {
        let due = self.due().is_some_and(|due| now >= due);
        if noted.is_empty() && !due {
            return;
        }
        // The settlement includes anyone who folded or is about to leave. A hand cut short
        // never settles. Retrying the record must not count the evening a second time.
        if self.first_hand.is_some() {
            for note in &noted {
                if let Noted::Seen(Seen::Happened { view, .. }) = note
                    && view.moment.hand == 1
                    && let Some(settled) = &view.settlement
                    && let Some(count) = self.first_hand.take()
                {
                    let played = settled
                        .closing_stacks
                        .keys()
                        .filter(|seat| **seat != view.seat);
                    let names: Vec<_> = played
                        .map(|seat| view.members[seat].name.as_str())
                        .collect();
                    count(&names);
                    break;
                }
            }
        }
        let kept = self.record.keep(noted, evening_record::now());
        self.trouble = kept.err().map(|why| (why, now + AGAIN));
    }

    pub fn trouble(&self) -> Option<&Trouble> {
        self.trouble.as_ref().map(|(why, _)| why)
    }

    /// When it is tried again.
    pub fn due(&self) -> Option<Duration> {
        self.trouble.as_ref().map(|(_, due)| *due)
    }
}

/// The sheet over the whole table while play waits for the record. No click goes through its veil.
pub fn sheet(parent: &mut Parent, why: &Trouble) {
    opening::sheet(
        parent,
        Sheet::NoRecord,
        |_| {},
        |paper| {
            let node = Node {
                height: Val::Auto,
                padding: UiRect::axes(px(56), px(44)),
                flex_direction: FlexDirection::Column,
                row_gap: px(16),
                ..at(1036.0, 604.0, 1000.0, 0.0)
            };
            sign(paper, node).with_children(|sign| {
                let title = heading(53.0, WHITE, say::NO_RECORD).line(60.0);
                paragraph(sign, Node::default(), title, title, say::NO_RECORD);
                let body = set(30.0, 600, WHITE).line(42.0);
                let why = say::record_waits(&why.to_string());
                paragraph(sign, Node::default(), body, body, &why);
                let place = Node {
                    margin: UiRect::top(px(12)),
                    position_type: PositionType::Relative,
                    ..at(0.0, 0.0, 340.0, 80.0)
                };
                // The table can have one of this name too, behind the veil.
                let end = Button::new("end the evening", Press::AskToEnd).counts_as("end it here");
                button(
                    sign,
                    Piece::WideCream,
                    place,
                    (30.0, "End the evening"),
                    end,
                );
            });
        },
    );
}
