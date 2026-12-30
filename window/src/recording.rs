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
use running_evening::Noted;

use crate::art::WHITE;
use crate::paint::{Parent, at, heading, paragraph, set, veil as veiled};
use crate::pieces::{Piece, button, sign};
use crate::play::{Press, pressed};

/// How long it takes until a record that could not be written is tried again.
const AGAIN: Duration = Duration::from_secs(2);

pub struct Recording {
    record: Record,
    /// Why it could not be written, and when it is tried again.
    trouble: Option<(Trouble, Duration)>,
}

impl Recording {
    /// The record of an evening that begins now, in the club's folder, with who plays each member.
    pub fn begins(folder: Folder, played_by: BTreeMap<Seat, String>) -> Self {
        Recording {
            record: Record::of_an_evening(folder, played_by, evening_record::now()),
            trouble: None,
        }
    }

    /// Writes what is new, and what could not be written before once that is due.
    pub fn keep(&mut self, noted: Vec<Noted>, now: Duration) {
        let due = self.due().is_some_and(|due| now >= due);
        if noted.is_empty() && !due {
            return;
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

/// The veil over the whole table while play waits for the record, which no click goes through.
pub fn veil(parent: &mut Parent, why: &Trouble) {
    parent.spawn(veiled()).with_children(|veil| {
        let node = Node {
            height: Val::Auto,
            padding: UiRect::axes(px(56), px(44)),
            flex_direction: FlexDirection::Column,
            row_gap: px(16),
            ..at(1036.0, 604.0, 1000.0, 0.0)
        };
        sign(veil, node).with_children(|sign| {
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
            button(sign, Piece::WideCream, place, 30.0, "End the evening")
                .insert(pressed("end the evening", Press::AskToEnd));
        });
    });
}
