//! What stands on the sheet between two hands and at the end of the evening, and the question
//! before it.

use poker_unfolded::Chips;

use super::all_of;

/// A change of somebody's chips with its sign: "+118", "−54", or "0".
pub fn change(chips: i64) -> String {
    match chips {
        0 => "0".to_owned(),
        gain if gain > 0 => format!("+{gain}"),
        loss => format!("\u{2212}{}", loss.unsigned_abs()),
    }
}

/// What the next hand waits for before anybody asks for it.
pub fn starts_once(names: &[String]) -> String {
    let have = if names.len() == 1 { "has" } else { "have" };
    format!("starts once {} {have} decided", all_of(names))
}

/// What it waits for once the owner has asked for it: first that they read what somebody said, then
/// whoever still decides. With nobody left to decide, only what they decided still has to be seen.
pub fn deal_waits(names: &[String], unread: Option<&str>) -> String {
    let what = match (unread, names) {
        (Some(name), _) => format!("waits until you have read what {name} said"),
        (None, []) => "starts in a moment".to_owned(),
        (None, names) => format!("waits for {}", all_of(names)),
    };
    format!("{what}. Press to take it back.")
}

/// Under the question whether the evening ends for everyone. `unfinished` is the hand being
/// played, if one is.
pub fn before_the_end(unfinished: Option<u32>, chips: Chips) -> String {
    match unfinished {
        Some(hand) => format!(
            "Hand {hand} is not over. If the evening ends now, it will count for nobody, and \
             everybody takes home what they had before it."
        ),
        None => format!("You leave with *{chips}*, and everybody else takes their chips home."),
    }
}

/// What the owner takes away, and how that compares with all they have bought in for.
pub fn how_you_leave(taken_away: Chips, net: i64) -> String {
    let chips = match taken_away {
        0 => "nothing".to_owned(),
        chips => format!("*{chips}*"),
    };
    let against = match net {
        0 => "as much as you bought in for".to_owned(),
        gain if gain > 0 => format!("which is *{gain}* up"),
        loss => format!("which is *{}* down", loss.unsigned_abs()),
    };
    format!("You leave with {chips}, {against}.")
}

/// Why the last hand changes nobody's chips.
pub fn unfinished(hand: u32) -> String {
    format!(
        "Hand {hand} was not finished. It counts for nobody, so everybody takes home what they had \
         before it."
    )
}
