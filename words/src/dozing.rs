//! Whoever has dozed off: why, how waking them goes, and what waits for them meanwhile.

use poker_unfolded::{Seat, View};
use running_evening::{Dozing, TurnedAway};

use super::{all_of, capital, who};

/// Why somebody sleeps or how waking them goes, in the few words that stand under their name.
pub fn asleep(dozing: &Dozing) -> &'static str {
    match dozing {
        Dozing::Silent => "no answer for 2 minutes",
        Dozing::KeptBeingRefused => "three answers refused",
        Dozing::SessionEnded => "their session has ended",
        Dozing::BeingWoken => "being woken",
        Dozing::NotWoken(_) => "couldn\u{2019}t be woken",
    }
}

/// The same of somebody who is awake again and has not said yet that they are back.
pub const COMING_BACK: &str = "coming back to their seat";

/// Why the last attempt to wake somebody came to nothing, and what the owner can do about it. It
/// stands at their place, so it does not name them.
pub fn not_woken(why: Option<&TurnedAway>) -> String {
    match why {
        None => "Two minutes have passed without a sign of them. Wake them again, \
                               and they get two more."
            .to_owned(),
        Some(it) => format!("{} {}", it.why, it.remedy),
    }
}

/// A member whom play waits for, and who has stopped answering.
pub fn dozed_off(view: &View, seat: Seat, dozing: &Dozing) -> String {
    let name = who(view, seat);
    let how = match dozing {
        Dozing::BeingWoken => "is being woken",
        _ => "has dozed off",
    };
    format!("{} {how}. The answer stays with {name}.", capital(&name))
}

/// What follows from that. While they are being woken there is no other attempt to make.
pub fn play_waits(view: &View, seat: Seat, dozing: &Dozing) -> String {
    let can = match dozing {
        Dozing::BeingWoken => "end the evening",
        _ => "wake them, or end the evening",
    };
    format!(
        "Play waits for {}, and nobody answers for them. You can {can}.",
        who(view, seat)
    )
}

/// What the next hand waits for before anybody asks for it, where one of these has to be awake
/// first.
pub fn starts_once_ready(names: &[String]) -> String {
    let are = if names.len() == 1 { "is" } else { "are" };
    format!("starts once {} {are} ready", all_of(names))
}
