//! No member is sent what they could not know.

use std::collections::BTreeMap;

use poker_unfolded::{Seat, Seed, StagedDeal};
use running_evening::WaitsFor;
use serde_json::{Value, json};

use crate::stand_ins::{Plays, calls, folds, number};
use crate::support::{MEMBERS, cards, dealt, diagnostic_deal, table};

/// Everything that each member's sessions were sent in the first hand, up to its showdown if it has
/// one, and in the second up to the first decision there. Each member's client crashes over their
/// first decision. It does not start again, so the owner's second press brings a fresh session.
fn sent(deal: StagedDeal, plays: Plays) -> BTreeMap<Seat, Vec<String>> {
    let mut table = table(plays);
    for window in ["lucian-1", "hedvig-1", "casimir-1"] {
        table.is_to_be_quiet(window);
    }
    let mut evening = dealt(&mut table, deal);
    let mut fresh = 0;
    loop {
        table.until(&mut evening, |evening, table| {
            MEMBERS.into_iter().any(|seat| table.is_quiet(seat))
                || evening.waits_for() == WaitsFor::Deal
                || evening.view().moment.hand == 2 && evening.view().decision.is_some()
        });
        if let Some(seat) = MEMBERS.into_iter().find(|seat| table.is_quiet(*seat)) {
            table.takes_a_fresh_session(&mut evening, seat);
            fresh += 1;
        } else if evening.waits_for() == WaitsFor::Deal {
            assert!(evening.deal(1, Seed::recorded(77)));
        } else {
            break;
        }
    }
    assert_eq!(fresh, 3);
    let mut sent = BTreeMap::new();
    for it in &table.sent {
        let words: &mut Vec<String> = sent.entry(it.seat).or_default();
        words.push(it.words.clone());
    }
    for words in sent.values_mut() {
        let revealed = words.iter().position(|it| it.contains(" shows "));
        words.truncate(revealed.unwrap_or(words.len()));
        words.sort();
    }
    sent
}

/// Issue #99: "The same evening with different concealed cards sends every other seat the same
/// texts until a showdown reveals the difference, across a wake with a fresh start too." Issue #277:
/// so it does where everybody's faces change, "word for word".
#[test]
fn concealed_cards_change_nothing_that_the_others_are_sent() {
    // These lie nowhere in the deal, and the board and everybody else's cards stay the same.
    let other = cards(["Q♥", "4♥"]);
    let ways: [(&str, Plays); 4] = [
        ("by folds", folds),
        ("to a showdown", calls),
        ("talking with actions and alone", calls_and_talks),
        ("with faces that change", calls_and_looks_about),
    ];
    for (how, plays) in ways {
        // Each evening is on by itself, so they can all be on at once.
        let evenings = [
            None,
            Some(Seat::A),
            Some(Seat::B),
            Some(Seat::C),
            Some(Seat::D),
        ];
        let evenings = evenings.map(|differs| {
            let mut deal = diagnostic_deal();
            if let Some(seat) = differs {
                deal.private_cards.insert(seat, other);
            }
            std::thread::spawn(move || sent(deal, plays))
        });
        let [as_it_was, others @ ..] = evenings.map(|it| it.join().expect("an evening"));
        let mut words = as_it_was.values().flatten();
        let changes = words.any(|it| it.contains("\u{201d} Face now: bored."));
        assert_eq!(changes, how == "with faces that change");
        for (seat, otherwise) in [Seat::A, Seat::B, Seat::C, Seat::D].into_iter().zip(others) {
            for reader in MEMBERS {
                assert!(as_it_was[&reader].len() > 3, "{how}, {reader:?}");
                if reader == seat {
                    assert_ne!(as_it_was[&reader], otherwise[&reader]);
                } else {
                    assert_eq!(as_it_was[&reader], otherwise[&reader], "{how}, {seat:?}");
                }
            }
        }
    }
}

/// Checks or calls like `calls`, while speaking both with actions and when spoken to.
fn calls_and_talks(told: &str) -> Option<Value> {
    let mut answer = calls(told)?;
    let is_hedvig = told.contains("Casimir Roth, at your left");
    let is_lucian = told.contains("Hedvig Storm, at your left");
    if is_hedvig && told.contains("It is your turn.") && !told.contains("On the board:") {
        answer["say"] = json!("Let us see the flop, Lucian.");
        answer["to"] = json!("Lucian Vale");
        answer["face"] = json!("sly");
    } else if is_lucian
        && told.contains("\u{201c}speak\u{201d}")
        && told.contains("Let us see the flop, Lucian.")
    {
        return Some(json!({
            "question": number(told),
            "action": "speak",
            "say": "Gladly.",
            "to": "Hedvig Storm",
            "face": "at ease",
        }));
    }
    Some(answer)
}

/// The same with another face after every answer, which follows from nothing but the number of its
/// question.
fn calls_and_looks_about(told: &str) -> Option<Value> {
    let mut answer = calls_and_talks(told)?;
    let face = ["bored", "sly", "at ease"][number(told) as usize % 3];
    answer["face_from_then_on"] = json!(if answer["face"] == "sly" {
        "bored"
    } else {
        face
    });
    Some(answer)
}
