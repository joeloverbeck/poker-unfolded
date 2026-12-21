//! Table Talk: what the members say, apart from the public history. Nobody has anything to say
//! in the staged hand yet, and the panel says so.

use crate::art::{GREY_LILAC, MINT, NEAR_EDGE};
use crate::paint::{Parent, at, glass, set, words};

/// The panel on the near edge.
pub fn panel(parent: &mut Parent) {
    let panel = at(1400.0, 1516.0, 620.0, 190.0);
    parent
        .spawn(glass(panel, 24.0, (NEAR_EDGE, 0.9), (2.0, 0.2)))
        .with_children(|panel| {
            let heading = set(20.0, 900, MINT).spaced(3.0);
            words(panel, 24.0, 12.0, heading, "TABLE TALK");
            words(
                panel,
                24.0,
                42.0,
                set(28.0, 600, GREY_LILAC),
                "Nobody has spoken yet.",
            );
        });
}
