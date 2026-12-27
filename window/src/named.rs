//! Names on the parts of the window, by which its tests find them.

use bevy::prelude::*;

/// A part of the window that a test names.
#[derive(Component, Clone, Copy)]
pub struct Control(
    #[cfg_attr(
        not(any(test, feature = "undrawn")),
        expect(dead_code, reason = "only the tests read it")
    )]
    pub &'static str,
);

/// A sheet that hides what lies under it.
#[derive(Component)]
pub struct Covers;
