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

use crate::art::{self, DEEP_NAVY, LILAC, NAVY, WHITE};
use crate::named::Covers;
use crate::paint::{Parent, STILL, at, centred, paragraph, placed, set, shape};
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
    parent
        .spawn((
            at(0.0, 0.0, STILL.x, STILL.y),
            BackgroundColor(art::over(art::FELT, DEEP_NAVY, 0.78)),
            Pickable::default(),
            Covers,
        ))
        .with_children(|veil| {
            let sign = Node {
                height: Val::Auto,
                padding: UiRect::all(px(40)),
                flex_direction: FlexDirection::Column,
                row_gap: px(16),
                ..at(1036.0, 604.0, 1000.0, 0.0)
            };
            veil.spawn(shape(sign, 40.0, NAVY, 3.0, WHITE))
                .with_children(|sign| {
                    let title = set(48.0, 900, WHITE).line(60.0);
                    paragraph(sign, Node::default(), title, title, None, say::NO_RECORD);
                    let body = set(30.0, 600, LILAC).line(42.0);
                    let why = say::record_waits(&why.to_string());
                    paragraph(sign, Node::default(), body, body, None, &why);
                    let pill = Node {
                        margin: UiRect::top(px(12)),
                        position_type: PositionType::Relative,
                        ..centred(at(0.0, 0.0, 320.0, 72.0))
                    };
                    sign.spawn(shape(pill, 36.0, NAVY, 3.0, WHITE))
                        .insert(pressed("end the evening", Press::AskToEnd))
                        .with_children(|pill| {
                            placed(pill, set(27.0, 700, WHITE), "End the evening");
                        });
                });
        });
}
