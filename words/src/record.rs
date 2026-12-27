//! The private record of an evening, while it cannot be written.

/// Over the sentence that says why.
pub const NO_RECORD: &str = "The record can\u{2019}t be written";

/// Why play waits for the record, and what becomes of everything meanwhile.
pub fn record_waits(why: &str) -> String {
    format!(
        "Play is paused, because the private record of this evening can\u{2019}t be written: {why}. \
         It is tried again every few seconds. Once it works, play goes on with nothing missing \
         from the record. What you have typed stays as it is."
    )
}

/// The same once the evening is over and only its end is missing.
pub fn record_not_finished(why: &str) -> String {
    format!(
        "The private record of this evening can\u{2019}t be finished: {why}. It is tried again \
         every few seconds while this window is open."
    )
}
