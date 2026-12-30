//! Everything that was done and said this evening, in the order it happened.

use poker_unfolded::{Event, View};

use crate::talk::Said;

/// What was done and said in one hand, and after it up to the next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandSoFar {
    /// The owner's view of the hand at the latest moment that is told of.
    pub view: View,
    pub entries: Vec<Entry>,
}

/// One thing that was done or said, or that a hand ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// A public event, with the words that came with it once the owner has read them.
    Done { event: Event, words: Option<Said> },
    /// Words that came with nothing that was done.
    Said(Said),
    /// The hand was settled with what stands before this.
    Ended,
}

impl HandSoFar {
    /// The hand of this view, with these lines from it in the order they were heard.
    pub(crate) fn of<'a>(view: View, said: impl Iterator<Item = &'a Said>) -> Self {
        let settled_by = |event: &Event| matches!(event, Event::PotAwarded(_));
        let ended = view.settlement.as_ref();
        let ended = ended.and_then(|_| view.history.iter().rposition(settled_by));
        let mut said = said.peekable();
        let mut entries = Vec::new();
        for position in 0..=view.moment.position {
            // An event leads to the moment after it.
            if let Some(index) = position.checked_sub(1) {
                let came_with_it = |it: &&Said| it.at.position == position && it.with_action;
                entries.push(Entry::Done {
                    event: view.history[index].clone(),
                    words: said.next_if(came_with_it).cloned(),
                });
                if ended == Some(index) {
                    entries.push(Entry::Ended);
                }
            }
            while let Some(line) = said.next_if(|it| it.at.position == position) {
                entries.push(Entry::Said(line.clone()));
            }
        }
        HandSoFar { view, entries }
    }

    /// Whoever is still there leaves with their whole stack, which ends the evening.
    pub(crate) fn everybody_leaves(&mut self) {
        let members = self.view.members.iter();
        let taken_away = members
            .map(|(seat, member)| (*seat, member.stack))
            .collect();
        self.entries.push(Entry::Done {
            event: Event::Left { taken_away },
            words: None,
        });
    }
}
