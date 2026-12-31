//! A single clay chip beside a number, as a sign that it counts chips.

use bevy::prelude::*;

use crate::art::{self, Art};
use crate::paint::Parent;
use crate::play::Table;

const CHIP: &[u8] = include_bytes!("../../art/rounds/05-overhaul/elements/chips/1.png");

/// Brings it out at the first deal.
pub fn unpack(table: Res<Table>, mut art: ResMut<Art>, mut images: ResMut<Assets<Image>>) {
    if !table.is_changed() || table.hall().is_some() || table.is_arriving() {
        return;
    }
    let chip = || art::picture(&mut images, CHIP, "a clay chip");
    art.chip.get_or_insert_with(chip);
}

/// How wide the chip is.
pub const SIGN: f32 = 48.0;

pub fn sign(parent: &mut Parent, art: &Art) {
    let node = Node {
        width: px(SIGN),
        // Seen from as high up as the board of round 8 draws it.
        height: px(0.58 * SIGN),
        flex_shrink: 0.0,
        ..default()
    };
    let chip = art.chip.clone().expect("it is brought out before drawing");
    let image = ImageNode {
        image_mode: NodeImageMode::Stretch,
        ..ImageNode::new(chip)
    };
    parent.spawn((node, image, Pickable::IGNORE));
}
